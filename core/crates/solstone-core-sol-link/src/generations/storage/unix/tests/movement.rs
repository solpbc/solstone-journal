// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{Phase, tests::B};
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use io::whole_journal_restore::begin_target_use_bound;
use rcgen::{CertificateParams, KeyPair};
use spl_core::{
    ca::sha256,
    movement::{MoveRequest, Moved, Receipt},
    proof::{Auth, Pending, ProofKind},
};

struct Run {
    f: Fixture,
    files: HomeFiles,
    root: Arc<JournalRoot>,
    view: tx::ProofView,
}
fn cid(raw: &[u8; 32]) -> String {
    format!(
        "sha256:{}",
        raw.iter().map(|n| format!("{n:02x}")).collect::<String>()
    )
}
impl Run {
    fn new() -> Self {
        let f = Fixture::new();
        let files = f.initialized();
        let root = Arc::new(retained(&f.journal, false).unwrap());
        let identity = load_committed_identity_bound(&root).unwrap();
        let mut ledger = AuthorizationLedger::new(&f.journal);
        for x in [X, Y] {
            ledger
                .add(ClientEntry::new(
                    cid(&x),
                    "Device",
                    "2026-12-12",
                    identity.instance_id(),
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        mode(&f.journal.join("link/authorized_clients.json"), 0o600);
        let view = files
            .with_lock(false, |s| {
                for (id, x, k) in [(A, X, 10), (B, Y, 20)] {
                    tx::migrate(s, id, x, keys(k), 2).unwrap();
                    tx::promote(s, id, 3).unwrap();
                }
                tx::start_view(s, 4).unwrap()
            })
            .unwrap();
        Self {
            f,
            files,
            root,
            view,
        }
    }
    fn lock(&self) -> AdmissionLedger<'_> {
        self.files
            .admission_ledger(begin_target_use_bound(self.root.clone()).unwrap())
            .unwrap()
    }
    fn issue(&self, r: &MoveRequest, now: u64) -> Result<Receipt> {
        self.lock().move_at(&self.view, A, r, &|| true, || Ok(now))
    }
    fn restart(&mut self, now: u64) {
        self.view = self
            .files
            .with_lock(false, |s| tx::start_view(s, now).unwrap())
            .unwrap();
    }
    fn screen(&self, id: Id, key: &[u8; 32]) {
        let (_, wire) = Pending::begin(ProofKind::Traffic, id, [4; 32], key).unwrap();
        let auth = Auth::decode(&wire, [4; 32]).unwrap();
        assert!(self.files.screen(&self.view, 10, &auth).is_ok());
    }
    fn stored(&self, r: &MoveRequest, now: u64) -> Result<Vec<u8>> {
        self.files.with_lock(false, |s| {
            tx::inspect(s, now, |home, now| {
                let rec = home.retry(A, r, now)?.ok_or(BAD)?;
                rec.response_for(A, r).and_then(Moved::wire).ok_or(BAD)
            })
        })?
    }
}

fn csr(key: &KeyPair) -> Vec<u8> {
    CertificateParams::new(vec!["fixture.invalid".into()])
        .unwrap()
        .serialize_request(key)
        .unwrap()
        .der()
        .to_vec()
}
fn req(op: u8, n: u8, csr: &[u8]) -> MoveRequest {
    MoveRequest::decode(&MoveRequest::encode(&[op; 16], &[n; 32], csr).unwrap()).unwrap()
}
fn reply(r: &MoveRequest, rec: Receipt) -> Moved {
    let bytes = rec.response_for(A, r).unwrap().wire().unwrap();
    Moved::decode(&bytes).unwrap()
}
fn same(a: &Moved, b: &Moved) {
    assert!(a.wire().unwrap() == b.wire().unwrap());
}

#[test]
fn issue_and_replay_without_reopening_or_losing_a_proof_view() {
    let run = Run::new();
    let key = KeyPair::generate().unwrap();
    let bytes = csr(&key);
    let request = req(1, 2, &bytes);
    let moved = reply(&request, run.issue(&request, 10).unwrap());
    let ([], cert) = x509_parser::parse_x509_certificate(moved.leaf()).unwrap() else {
        panic!()
    };
    let identity = load_committed_identity_bound(&run.root).unwrap();
    let (_, ca) = x509_parser::parse_x509_certificate(identity.certificate_der()).unwrap();
    assert_eq!(cert.issuer(), ca.subject());
    ring::signature::UnparsedPublicKey::new(
        &ring::signature::ECDSA_P256_SHA256_ASN1,
        ca.public_key().subject_public_key.data.as_ref(),
    )
    .verify(
        cert.tbs_certificate.as_ref(),
        cert.signature_value.data.as_ref(),
    )
    .unwrap();
    assert!(cert.public_key().raw == key.public_key_der());
    assert!(cert.subject_alternative_name().unwrap().is_none());
    assert!(!cert.is_ca());
    let eku = cert.extended_key_usage().unwrap().unwrap();
    assert!(eku.value.client_auth && !eku.value.server_auth);
    let id = moved.successor();
    assert!(id != A && id != B);
    let digest = sha256(moved.leaf());
    assert!(!run.lock().permits(digest).unwrap());
    let parents = moved.parents(&request, &keys(10).mig, &run.f.jid).unwrap();
    let altered = csr(&key);
    assert!(bytes != altered);
    let mut bad = bytes.clone();
    *bad.last_mut().unwrap() ^= 1;
    let mut extra = bytes.clone();
    extra.push(0);
    // Include a fourth field inside the declared sequence length.
    let mut surplus = bytes.clone();
    let n = usize::from(surplus[1] & 0x7f);
    assert!((1..=2).contains(&n));
    let len = surplus.len() - 2 - n;
    surplus[2..2 + n].copy_from_slice(&(len + 2).to_be_bytes()[size_of::<usize>() - n..]);
    surplus.extend([5, 0]);
    let wrong = csr(&KeyPair::generate_for(&rcgen::PKCS_ECDSA_P384_SHA384).unwrap());
    for r in [
        req(1, 3, &bytes),
        req(1, 2, &altered),
        req(3, 4, &bad),
        req(3, 4, &extra),
        req(3, 4, &surplus),
        req(3, 4, &bytes[1..]),
        req(3, 4, &wrong),
    ] {
        assert!(run.issue(&r, 11).is_err());
        run.screen(A, &keys(10).dev);
        run.screen(B, &keys(20).dev);
        run.screen(id, &parents.dev);
        same(&moved, &reply(&request, run.issue(&request, 12).unwrap()));
    }
    let history = fs::read(run.f.lineage().join(HISTORY)).unwrap();
    let protected = fs::read(run.f.keys()).unwrap();
    for wire in [request.wire().unwrap(), moved.wire().unwrap()] {
        let encoded = serde_json::to_vec(&wire).unwrap();
        assert!(protected.windows(encoded.len()).any(|s| s == encoded));
        assert!(!history.windows(encoded.len()).any(|s| s == encoded));
    }
    run.files
        .with_lock(false, |s| {
            tx::inspect(s, 13, |home, _| {
                assert!(!home.permits_legacy(digest));
                assert_eq!(home.history.rows.len(), 3);
                assert!(matches!(home.history.rows[&id].phase, Phase::Moving(910)));
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
}

#[test]
fn interrupted_supersession_uses_only_the_protected_survivor() {
    for survives in [false, true] {
        let mut run = Run::new();
        let a = req(1, 1, &csr(&KeyPair::generate().unwrap()));
        let b = req(2, 2, &csr(&KeyPair::generate().unwrap()));
        let first = reply(&a, run.issue(&a, 10).unwrap());
        *run.files.interrupt_protected.lock().unwrap() = Some(survives);
        assert!(run.issue(&b, 15).is_err());
        run.restart(20);
        let current = if survives { &b } else { &a };
        let stored = run.stored(current, 21).unwrap();
        let replay = reply(current, run.issue(current, 22).unwrap());
        assert!(replay.wire().unwrap() == stored);
        if survives {
            assert!(run.issue(&a, 23).is_err());
            assert!(run.issue(&b, 914).is_ok());
            assert!(run.issue(&b, 915).is_err());
        } else {
            same(&first, &replay);
            assert!(run.issue(&a, 910).is_err());
        }
    }
}

#[test]
fn retry_expiry_after_ledger_work_cannot_be_rewound() {
    for fail in [true, false] {
        let mut run = Run::new();
        let a = req(1, 1, &csr(&KeyPair::generate().unwrap()));
        run.issue(&a, 10).unwrap();
        if fail {
            run.files
                .fail_history
                .store(true, std::sync::atomic::Ordering::Release);
        }
        let mut time = [909, 909, 910].into_iter();
        assert!(
            run.lock()
                .move_at(&run.view, A, &a, &|| true, || Ok(time
                    .next()
                    .unwrap_or(910)))
                .is_err()
        );
        assert_eq!(time.len(), 0);
        if fail {
            run.restart(11);
        }
        assert!(run.issue(&a, 11).is_err());
        run.screen(A, &keys(10).dev);
    }
}

#[test]
fn overlapping_retries_sign_once_and_publish_one_successor() {
    use crate::ca::MOVE_SIGNATURES;
    use std::sync::mpsc::sync_channel;
    let run = Run::new();
    let r = req(1, 1, &csr(&KeyPair::generate().unwrap()));
    let (entered, waiting) = sync_channel(0);

    std::thread::scope(|scope| {
        let guard = run.lock();
        let other = &run;
        let request = &r;
        let second = scope.spawn(move || {
            let file = fs::OpenOptions::new()
                .write(true)
                .open(other.f.journal.join("link/authorized_clients.json.lock"))
                .unwrap();
            assert!(matches!(
                file.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            entered.send(()).unwrap();
            let receipt = other.issue(request, 11).unwrap();

            (reply(request, receipt), MOVE_SIGNATURES.get())
        });
        waiting.recv_timeout(Duration::from_secs(5)).unwrap();

        let count = MOVE_SIGNATURES.get();
        let first = reply(
            &r,
            guard
                .move_at(&run.view, A, &r, &|| true, || Ok(10))
                .unwrap(),
        );
        let inode = fs::metadata(run.f.keys()).unwrap().ino();
        drop(guard);
        let (retry, signs) = second.join().unwrap();
        same(&first, &retry);
        assert_eq!(MOVE_SIGNATURES.get() - count, 1);
        assert_eq!(signs, 0);
        assert_eq!(fs::metadata(run.f.keys()).unwrap().ino(), inode);
        run.files
            .with_lock(false, |s| {
                tx::inspect(s, 12, |home, _| {
                    assert_eq!(home.history.rows.len(), 3);
                    assert!(matches!(
                        home.history.rows[&first.successor()].phase,
                        Phase::Moving(910)
                    ));
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    });
}

#[test]
fn stop_before_commit_and_lost_reply_after_publication() {
    let mut run = Run::new();
    let r = req(1, 1, &csr(&KeyPair::generate().unwrap()));
    assert!(
        run.lock()
            .move_at(&run.view, A, &r, &|| false, || Ok(10))
            .is_err()
    );
    assert!(run.stored(&r, 10).is_err());
    let inode = fs::metadata(run.f.keys()).unwrap().ino();
    let active = || fs::metadata(run.f.keys()).unwrap().ino() == inode;
    assert!(
        run.lock()
            .move_at(&run.view, A, &r, &active, || Ok(11))
            .is_err()
    );
    assert!(!active());
    let stored = run.stored(&r, 12).unwrap();
    run.restart(13);
    let replay = reply(&r, run.issue(&r, 14).unwrap());
    assert!(stored == replay.wire().unwrap());
    assert!(run.issue(&r, 911).is_err());
}

#[test]
fn bound_view_and_ledger_required_on_issue_and_retry() {
    let run = Run::new();
    let other = Run::new();
    let r = req(1, 1, &csr(&KeyPair::generate().unwrap()));
    assert!(
        run.files
            .admission_ledger(begin_target_use_bound(other.root.clone()).unwrap())
            .is_err()
    );
    assert!(
        run.lock()
            .move_at(&other.view, A, &r, &|| true, || Ok(10))
            .is_err()
    );
    let view = run
        .files
        .with_lock(false, |s| tx::start_view(s, 11).unwrap())
        .unwrap();
    assert!(run.issue(&r, 12).is_err());
    assert!(run.stored(&r, 12).is_err());
    let issue = || run.lock().move_at(&view, A, &r, &|| true, || Ok(13));
    let first = reply(&r, issue().unwrap());
    assert!(run.issue(&r, 14).is_err());
    let path = run.f.journal.join("link/authorized_clients.json");
    let original = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert!(issue().is_err());
    fs::write(&path, b"{").unwrap();
    mode(&path, 0o600);
    assert!(issue().is_err());
    fs::write(&path, &original).unwrap();
    same(&first, &reply(&r, issue().unwrap()));
    AuthorizationLedger::new(&run.f.journal)
        .remove(&cid(&X))
        .unwrap();
    assert!(issue().is_err());
    fs::write(&path, original).unwrap();
    mode(&path, 0o600);
    run.files
        .with_lock(false, |s| tx::revoke(s, X, 15).unwrap())
        .unwrap();
    assert!(issue().is_err());
    assert!(
        run.lock()
            .move_at(&view, A, &req(2, 1, r.csr()), &|| true, || Ok(16))
            .is_err()
    );
}

#[test]
fn cancellation_during_expiry_cleanup_keeps_the_pending_move() {
    let run = Run::new();
    run.files
        .with_lock(false, |s| {
            let ticket = tx::issue(s, [55; 16], [55; 32], 5).unwrap();
            tx::commit(s, ticket, keys(55), 5).unwrap();
        })
        .unwrap();
    let a = req(1, 1, &csr(&KeyPair::generate().unwrap()));
    let b = req(2, 2, &csr(&KeyPair::generate().unwrap()));
    let first = reply(&a, run.issue(&a, 10).unwrap());
    let inode = fs::metadata(run.f.keys()).unwrap().ino();
    let active = || fs::metadata(run.f.keys()).unwrap().ino() == inode;
    let mut times = [904, 904, 905].into_iter();
    assert!(
        run.lock()
            .move_at(&run.view, A, &b, &active, || Ok(times
                .next()
                .unwrap_or(905)))
            .is_err()
    );
    assert!(!active());
    same(&first, &reply(&a, run.issue(&a, 906).unwrap()));
}

#[test]
fn final_identity_check_observes_advancing_screen_clock() {
    let run = Run::new();
    let request = req(1, 1, &csr(&KeyPair::generate().unwrap()));
    run.issue(&request, 10).unwrap();
    let checks = std::cell::Cell::new(0);
    // Retry checks at entry, authorization, receipt validation and the
    // final journal identity check. A concurrent screen sees expiry there.
    let active = || {
        checks.set(checks.get() + 1);
        if checks.get() == 4 {
            run.files.watermark.advance(910);
        }
        true
    };
    assert!(
        run.lock()
            .move_at(&run.view, A, &request, &active, || Ok(909))
            .is_err()
    );
    assert_eq!(checks.get(), 4);
    assert!(run.issue(&request, 11).is_err());
}

#[test]
fn visible_projection_needs_a_durable_checkpoint_on_every_retry() {
    use tx::admission::{Candidate, Identity, Status};
    let run = Run::new();
    let request = req(8, 9, &csr(&KeyPair::generate().unwrap()));
    let moved = reply(&request, run.issue(&request, 10).unwrap());
    let id = moved.successor();
    let cid = sha256(moved.leaf());
    let mut candidate = Candidate {
        identity: Identity { id, cid },
        predecessor: Some(Identity { id: A, cid: X }),
        kind: ProofKind::Traffic,
        status: Status::Moving,
    };
    let lock = run.lock();
    let path = run.f.journal.join("link/authorized_clients.json");
    run.files
        .with_lock(false, |store| {
            lock.check_successor(candidate, &Default::default())
                .unwrap();
            tx::promote(store, id, 11).unwrap();
            assert!(lock.project_with(candidate, |_| Err(BAD)).is_err());
            assert!(lock.permits(cid).unwrap() && !lock.permits(X).unwrap());
            let visible = std::fs::metadata(&path).unwrap().ino();
            candidate.status = Status::Active;
            assert!(lock.project_with(candidate, |_| Err(BAD)).is_err());
            lock.project_with(candidate, sync).unwrap();
            assert_eq!(std::fs::metadata(&path).unwrap().ino(), visible);
            tx::inspect(store, 12, |home, _| {
                assert_eq!(home.moved_parents().collect::<Vec<_>>(), [X]);
                assert!(matches!(
                    home.keys.get(&id),
                    Some(crate::generations::Secret::Live(_, None))
                ));
                assert!(!home.permits_legacy(X) && !home.permits_legacy(cid));
                Ok(())
            })
            .unwrap();
        })
        .unwrap();
}

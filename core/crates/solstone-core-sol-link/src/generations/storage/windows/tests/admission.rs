// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{Phase, tests::B};
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use io::whole_journal_restore::begin_target_use;
use rcgen::{CertificateParams, KeyPair};
use spl_core::movement::MoveRequest;

fn fingerprint(cid: [u8; 32]) -> String {
    format!(
        "sha256:{}",
        cid.iter().map(|n| format!("{n:02x}")).collect::<String>()
    )
}

fn add(f: &Fixture, cid: [u8; 32]) {
    let identity = load_committed_identity_bound(&root(&f.journal).unwrap()).unwrap();
    AuthorizationLedger::new(&f.journal)
        .add(ClientEntry::new(
            fingerprint(cid),
            "Device",
            "2026-12-12",
            identity.instance_id(),
            ClientRole::Roleless,
        ))
        .unwrap();
}

fn lock(files: &HomeFiles) -> AdmissionLedger<'_> {
    files
        .admission_ledger(begin_target_use(files.root.canonical_path()).unwrap())
        .unwrap()
}

#[test]
fn first_pair_is_provisional_without_a_ledger_row() {
    let f = Fixture::new();
    let files = f.initialized();
    let ledger = lock(&files);
    assert!(!ledger.permits(X).unwrap());
    let ticket = files
        .with_lock(false, |s| tx::tests::exclude_first_pair(s))
        .unwrap();
    drop(ledger);
    let reopened = f.home();
    let ledger = lock(&reopened);
    assert!(!ledger.permits(X).unwrap());
    reopened
        .with_lock(false, |s| {
            tx::inspect(s, 6, |h, _| {
                assert!(!h.permits_legacy(X));
                assert!(matches!(h.history.rows[&A].phase, Phase::Issued));
                Ok(())
            })
            .unwrap();
            tx::tests::commit_first_pair(s, ticket);
        })
        .unwrap();
    drop(ledger);
    let reopened = f.home();
    let ledger = lock(&reopened);
    reopened
        .with_lock(false, |s| {
            tx::inspect(s, 7, |h, _| {
                assert!(!h.permits_legacy(X));
                assert!(matches!(h.history.rows[&A].phase, Phase::Provisional(_)));
                assert!(h.active(A).is_err());
                assert_eq!(h.staged[&A].label, "Device");
                assert_eq!(h.staged[&A].at, 6);
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
    assert!(!ledger.permits(X).unwrap());
    assert!(
        !f.journal
            .join("link/authorized_clients.json")
            .try_exists()
            .unwrap()
    );
}

#[test]
fn admission_uses_the_writer_lock_and_bound_home() {
    let f = Fixture::new();
    let files = f.initialized();
    let other = Fixture::new();
    for name in ["link/ca/cert.pem", "link/ca/private.pem", "link/state.json"] {
        fs::copy(f.journal.join(name), other.journal.join(name)).unwrap();
    }
    assert!(HomeFiles::open(&other.journal, &other.account, f.jid).is_ok());
    assert!(
        files
            .admission_ledger(begin_target_use(&other.journal).unwrap())
            .is_err()
    );
    let path = f.journal.join("link/authorized_clients.json");
    let ledger = lock(&files);
    let attempt = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                matches!(
                    io::hold_lock(
                        &path,
                        io::LockOptions {
                            timeout: Duration::ZERO,
                            ..Default::default()
                        }
                    ),
                    Err(io::LockError::Timeout(_))
                )
            })
            .join()
            .unwrap()
    });
    assert!(attempt);
    drop(ledger);
    add(&f, X);
    assert!(lock(&files).permits(X).unwrap());
    let alias = f.journal.join("alias");
    fs::hard_link(&path, &alias).unwrap();
    assert!(lock(&files).permits(X).is_err());
    fs::remove_file(alias).unwrap();
    assert!(lock(&files).permits(X).unwrap());
    fs::write(&path, b"[").unwrap();
    assert!(lock(&files).permits(X).is_err());
}

fn request(op: u8) -> MoveRequest {
    let csr = CertificateParams::new(vec!["fixture.invalid".into()])
        .unwrap()
        .serialize_request(&KeyPair::generate().unwrap())
        .unwrap();
    MoveRequest::decode(&MoveRequest::encode(&[op; 16], &[8; 32], csr.der()).unwrap()).unwrap()
}

fn issue(
    files: &HomeFiles,
    view: &tx::ProofView,
    parent: Id,
    request: &MoveRequest,
) -> Result<Vec<u8>> {
    let receipt = lock(files).move_at(view, parent, request, &|| true, || Ok(10))?;
    receipt
        .response_for(parent, request)
        .and_then(|r| r.wire())
        .ok_or(BAD)
}

fn view(files: &HomeFiles) -> tx::ProofView {
    let _ledger = lock(files);
    files
        .with_lock(false, |s| tx::start_view(s, 10))
        .unwrap()
        .unwrap()
}

#[test]
fn move_requires_both_live_generation_and_current_membership() {
    let f = Fixture::new();
    let files = f.initialized();
    add(&f, X);
    add(&f, Y);
    {
        let ledger = lock(&files);
        assert!(ledger.move_signer().is_ok());
        files
            .with_lock(false, |s| {
                for (id, cid, n) in [(A, X, 10), (B, Y, 20)] {
                    assert!(ledger.permits(cid).unwrap());
                    tx::migrate(s, id, cid, keys(n), 2).unwrap();
                    tx::promote(s, id, 3).unwrap();
                }
            })
            .unwrap();
    }
    let current = view(&files);
    let r = request(1);
    let (failed, _, moves) = faults([("ntfs-writable", 4, 5)], || issue(&files, &current, A, &r));
    assert!(failed.is_err());
    assert_eq!(moves, 2);
    assert_eq!(
        io::atomic::take_failed_ntfs_flush(),
        Some(io::windows_file_identity(&File::open(f.keys()).unwrap()).unwrap())
    );
    let files = f.home();
    let current = view(&files);
    let stored = files
        .with_lock(false, |s| {
            tx::inspect(s, 10, |h, now| {
                h.retry(A, &r, now)?
                    .ok_or(BAD)?
                    .response_for(A, &r)
                    .and_then(|r| r.wire())
                    .ok_or(BAD)
            })
        })
        .unwrap()
        .unwrap();
    assert!(issue(&files, &current, A, &r).unwrap() == stored);
    let files = f.home();
    let current = view(&files);
    assert!(issue(&files, &current, A, &r).unwrap() == stored);
    assert!(
        AuthorizationLedger::new(&f.journal)
            .remove(&fingerprint(X))
            .unwrap()
            .authorized_removed
    );
    assert!(!lock(&files).permits(X).unwrap());
    assert!(issue(&files, &current, A, &r).is_err());
    assert!(issue(&files, &current, A, &request(2)).is_err());
    let sibling = request(3);
    assert!(issue(&files, &current, B, &sibling).is_ok());
    let ledger = lock(&files);
    files
        .with_lock(false, |s| tx::revoke(s, Y, 11))
        .unwrap()
        .unwrap();
    assert!(ledger.permits(Y).unwrap());
    drop(ledger);
    assert!(issue(&files, &current, B, &sibling).is_err());
}

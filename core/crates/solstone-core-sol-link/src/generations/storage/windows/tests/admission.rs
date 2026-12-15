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

async fn traffic(
    f: &Fixture,
    id: Id,
    parents: &spl_core::generation::Parents,
    fault: Option<&'static str>,
    status: u8,
) {
    let files = f.home();
    let current = view(&files);
    tx::tests::decisions::windows_traffic(
        &files,
        || lock(&files),
        &current,
        id,
        parents,
        fault,
        status,
    )
    .await;
}

fn rows(path: &Path) -> Vec<serde_json::Value> {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[tokio::test]
async fn interrupted_pair_and_move_require_confirmed_membership_before_access() {
    use spl_core::{ca::sha256, movement::Moved};
    for sibling in [false, true] {
        let f = Fixture::new();
        let files = f.initialized();
        if sibling {
            add(&f, Y);
        }
        let path = f.journal.join("link/authorized_clients.json");
        let original = fs::read(&path).ok();
        {
            let _ledger = lock(&files);
            files
                .with_lock(false, |s| {
                    let ticket = tx::tests::exclude_first_pair(s);
                    tx::tests::commit_first_pair(s, ticket);
                })
                .unwrap();
        }
        traffic(&f, A, &keys(7), Some("fsync-file"), 3).await;
        assert_eq!(fs::read(&path).ok(), original);
        let identity = || io::windows_file_identity(&File::open(&path).unwrap()).unwrap();
        let mut stable = None;
        for _ in 0..2 {
            traffic(&f, A, &keys(7), Some("ntfs-writable"), 3).await;
            assert_eq!(io::atomic::take_failed_ntfs_flush(), Some(identity()));
            assert_eq!(*stable.get_or_insert_with(identity), identity());
        }
        traffic(&f, A, &keys(7), None, 0).await;
        assert_eq!(stable, Some(identity()));
        let mut expected = rows(&path);
        assert_eq!(expected.len(), 1 + usize::from(sibling));
        let paired = expected.last_mut().unwrap();
        assert_eq!(paired["fingerprint"], fingerprint(X));
        if !sibling {
            assert!(
                AuthorizationLedger::new(&f.journal)
                    .remove(&fingerprint(X))
                    .unwrap()
                    .authorized_removed
            );
            traffic(&f, A, &keys(7), None, 2).await;
            assert!(!lock(&files).permits(X).unwrap());
            continue;
        }
        assert_eq!(paired["label_ordinal"], 2);
        paired["extra"] = serde_json::json!({"keep":true});
        fs::write(&path, serde_json::to_vec(&expected).unwrap()).unwrap();
        let (request, leaf) = crate::generations::storage::tests::signed(14);
        let nonce = [32; 32];
        let moved = Moved::issue(&request, B, nonce, &leaf).unwrap();
        let parents = moved.parents(&request, &keys(7).mig, &f.jid).unwrap();
        {
            let _ledger = lock(&files);
            files
                .with_lock(false, |s| {
                    tx::stage_move(s, A, request, B, nonce, &leaf, 10)
                })
                .unwrap()
                .unwrap();
        }
        traffic(&f, B, &parents, Some("fsync-file"), 3).await;
        assert_eq!(rows(&path), expected);
        assert_eq!(stable, Some(identity()));
        expected.last_mut().unwrap()["fingerprint"] = fingerprint(sha256(&leaf)).into();
        let mut moved_id = None;
        for _ in 0..2 {
            traffic(&f, B, &parents, Some("ntfs-writable"), 3).await;
            assert_eq!(io::atomic::take_failed_ntfs_flush(), Some(identity()));
            assert_ne!(stable, Some(identity()));
            assert_eq!(*moved_id.get_or_insert_with(identity), identity());
            assert_eq!(rows(&path), expected);
        }
        traffic(&f, B, &parents, None, 0).await;
        assert_eq!(moved_id, Some(identity()));
        assert_eq!(rows(&path), expected);
        let ledger = lock(&files);
        assert!(ledger.permits(Y).unwrap());
        assert!(!ledger.permits(X).unwrap());
        assert!(ledger.permits(sha256(&leaf)).unwrap());
    }
}

#[tokio::test]
async fn refs_ledger_with_ntfs_account_never_advances_pair_or_move() {
    use spl_core::movement::Moved;
    let Some(root) = std::env::var_os("SOLSTONE_JOURNAL_WIN_REFS_ROOT") else {
        return;
    };
    for moving in [false, true] {
        let tmp = tempfile::tempdir_in(&root).unwrap();
        let mut f = Fixture::new();
        let journal = tmp.path().canonicalize().unwrap().join("journal");
        fs::create_dir_all(journal.join("link/ca")).unwrap();
        for name in ["link/ca/cert.pem", "link/ca/private.pem", "link/state.json"] {
            fs::copy(f.journal.join(name), journal.join(name)).unwrap();
        }
        f.journal = journal;
        let files = f.initialized();
        let (id, parents) = if moving {
            add(&f, X);
            let (request, leaf) = crate::generations::storage::tests::signed(14);
            let nonce = [32; 32];
            let moved = Moved::issue(&request, B, nonce, &leaf).unwrap();
            let parents = moved.parents(&request, &keys(7).mig, &f.jid).unwrap();
            let _ledger = lock(&files);
            files
                .with_lock(false, |s| {
                    tx::migrate(s, A, X, keys(7), 2).unwrap();
                    tx::promote(s, A, 3).unwrap();
                    tx::stage_move(s, A, request, B, nonce, &leaf, 10).unwrap();
                })
                .unwrap();
            (B, parents)
        } else {
            let _ledger = lock(&files);
            files
                .with_lock(false, |s| {
                    let ticket = tx::tests::exclude_first_pair(s);
                    tx::tests::commit_first_pair(s, ticket);
                })
                .unwrap();
            (A, keys(7))
        };
        let _current = view(&files);
        let before = fs::read(f.keys()).unwrap();
        traffic(&f, id, &parents, None, 3).await;
        assert!(fs::read(f.keys()).unwrap() == before);
        let ledger = lock(&files);
        assert_eq!(ledger.permits(X).unwrap(), moving);
        files
            .with_lock(false, |s| {
                tx::inspect(s, 10, |h, _| {
                    if moving {
                        assert!(h.active(A).is_ok());
                        assert!(matches!(h.history.rows[&B].phase, Phase::Moving(_)));
                    } else {
                        assert!(matches!(h.history.rows[&A].phase, Phase::Provisional(_)));
                    }
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

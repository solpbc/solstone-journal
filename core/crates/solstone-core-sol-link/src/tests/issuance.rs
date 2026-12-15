// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    HomeFiles,
    publication::{self, ProofView},
};
use solstone_core_journal_io::whole_journal_restore::{TargetUse, begin_target_use};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{cell::RefCell, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Event {
    Signed,
    BeforeRecord,
    BeforeAdd,
    AfterAdd,
    Confirmed,
    #[cfg(unix)]
    Barrier,
    #[cfg(unix)]
    Discard,
    #[cfg(unix)]
    Independent,
    #[cfg(unix)]
    Streams,
    #[cfg(unix)]
    Ledger,
    #[cfg(unix)]
    Push,
}

type Hook = Box<dyn FnOnce() -> Result<(), MigrationError>>;
thread_local! {
    static HOOK:RefCell<Option<(Event,Hook)>>=const{RefCell::new(None)};
}
fn on(event: Event, hook: impl FnOnce() -> Result<(), MigrationError> + 'static) {
    HOOK.with(|h| assert!(h.replace(Some((event, Box::new(hook)))).is_none()));
}
pub(in super::super) fn event(event: Event) -> Result<(), MigrationError> {
    let selected = HOOK.with(|h| {
        let mut hook = h.borrow_mut();
        if hook.as_ref().is_some_and(|(e, _)| *e == event) {
            hook.take()
        } else {
            None
        }
    });
    if let Some((_, run)) = selected {
        run()?;
    }
    Ok(())
}
fn fail(at: Event) {
    on(at, || {
        Err(MigrationError::new(Code::MigrationStateUnavailable))
    });
}

struct Home {
    journal: Journal,
    _account: Journal,
    issuer: String,
    spki: Vec<u8>,
    raw: Vec<u8>,
    files: HomeFiles,
    target: TargetUse,
}
fn seed_pending_rekeys(
    target: &TargetUse,
    _sidecar: &solstone_core_journal_io::FileLock,
    store: &mut impl publication::LockedRecords,
) -> Result<(), MigrationError> {
    let root = target.root();
    let link = crate::ledger::authorization_guard::open_link(&root).unwrap();
    for (parent, child) in pending_rekeys(target, store.jid(), &link)? {
        publication::legacy_issue(store, parent, child, 3).unwrap();
    }
    Ok(())
}

fn dig(s: &str) -> [u8; 32] {
    certificate_digest(s).unwrap()
}
impl Home {
    fn new() -> Self {
        #[cfg(unix)]
        let fixture = Journal::new;
        #[cfg(windows)]
        let fixture = || {
            let mut dir = Journal(tempfile::tempdir().unwrap().keep());
            dir.0 = dir.path().canonicalize().unwrap();
            dir
        };
        let journal = fixture();
        let account = fixture();
        for dir in ["streams", "config"] {
            fs::create_dir_all(journal.path().join(dir)).unwrap();
        }
        let (ca, id) = identity(journal.path());
        #[cfg(unix)]
        for path in [journal.path(), account.path(), &journal.path().join("link")] {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let leaf = sign_csr(&ca, &csr().1, "Issuer").unwrap();
        let issuer = leaf.cid().to_string();
        let spki = leaf_spki(leaf.pem());
        AuthorizationLedger::new(journal.path())
            .add(ClientEntry::new(
                &issuer,
                "Issuer",
                "2026-01-01T00:00:00Z",
                &id,
                ClientRole::Roleless,
            ))
            .unwrap();
        let raw = serde_json::to_vec(&RekeyRequest {
            protocol_version: 1,
            operation_id: "123e4567-e89b-42d3-a456-426614174050".into(),
            csr: csr().1,
            device_label: "Phone".into(),
            client_label: "New".into(),
            platform: "ios".into(),
        })
        .unwrap();
        let id = id.replace('-', "");
        let jid = std::array::from_fn(|i| u8::from_str_radix(&id[2 * i..2 * i + 2], 16).unwrap());
        let target = begin_target_use(journal.path()).unwrap();
        let files = HomeFiles::open(
            &journal.path().canonicalize().unwrap(),
            &account.path().canonicalize().unwrap(),
            jid,
        )
        .unwrap();
        files
            .with_lock(true, |s| publication::initialize(s, 1))
            .unwrap()
            .unwrap();
        Self {
            journal,
            _account: account,
            issuer,
            spki,
            raw,
            files,
            target,
        }
    }
    fn view(&self) -> ProofView {
        self.files
            .with_lock(false, |s| publication::start_view(s, 2))
            .unwrap()
            .unwrap()
    }
    fn run(&self, view: Option<&ProofView>) -> Result<RekeyOutcome, MigrationError> {
        let access = view.map(|v| RekeyAccess {
            files: &self.files,
            view: v,
            target: &self.target,
            active: &|| true,
        });
        rekey_inner(
            self.target.root().canonical_path(),
            &self.issuer,
            &self.spki,
            &self.raw,
            &Default::default(),
            access.as_ref(),
        )
    }
    fn stored(&self) -> OperationRecord {
        read_migration_records(self.journal.path())
            .unwrap()
            .operations
            .pop()
            .unwrap()
    }
    fn rows(&self) -> usize {
        entries(self.journal.path()).len()
    }
    fn removed(&self, cid: &str) {
        let mut ledger = AuthorizationLedger::new(self.journal.path());
        self.files
            .with_lock(false, |s| publication::revoke(s, dig(cid), 10))
            .unwrap()
            .unwrap();
        ledger.remove(cid).unwrap();
    }
    fn assert_edge(&self, child: &str, exists: bool) {
        self.files
            .with_lock(false, |s| {
                publication::inspect(s, 11, |home, _| {
                    assert_eq!(
                        home.eligible_replay(dig(&self.issuer), dig(child), true),
                        exists
                    );
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

#[test]
fn superseded_view_withholds_fresh_and_replayed_child() {
    for event in [Event::AfterAdd, Event::Confirmed] {
        let h = Arc::new(Home::new());
        let view = h.view();
        if event == Event::Confirmed {
            h.run(Some(&view)).unwrap();
        }
        let other = h.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        on(event, move || {
            tx.send(other.view()).unwrap();
            Ok(())
        });
        assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 503);
        let current = rx.try_recv().unwrap();
        let op = h.stored();
        let replay = h.run(Some(&current)).unwrap();
        assert!(!replay.created && replay.response == rekey_response(&op).unwrap());
        assert_eq!(h.rows(), 2);
        h.assert_edge(&replay.response.cid, true);
    }
}

#[test]
fn interrupted_operation_restarts_preserve_the_exact_child() {
    for cut in [Event::BeforeRecord, Event::BeforeAdd, Event::AfterAdd] {
        let h = Home::new();
        let view = h.view();
        fail(cut);
        assert_eq!(
            h.run(Some(&view)).unwrap_err().reason,
            Code::MigrationStateUnavailable
        );
        let op = h.stored();
        assert_eq!(h.rows(), if cut == Event::AfterAdd { 2 } else { 1 });
        if cut == Event::BeforeRecord {
            assert_eq!(op.checkpoint, OperationCheckpoint::Reserved);
        } else {
            assert_eq!(op.checkpoint, OperationCheckpoint::CertRecorded);
            h.assert_edge(op.issued_cid.as_deref().unwrap(), true);
        }
        let view = h.view();
        let response = h.run(Some(&view)).unwrap();
        if cut != Event::BeforeRecord {
            assert!(!response.created);
            assert_eq!(response.response, rekey_response(&op).unwrap());
        }
        assert_eq!(h.rows(), 2);
        h.assert_edge(&response.response.cid, true);
        assert_eq!(h.run(Some(&view)).unwrap().response, response.response);
        assert_eq!(h.rows(), 2);
    }
}

#[test]
fn losing_signer_repairs_the_interrupted_winner_under_lock() {
    let h = Arc::new(Home::new());
    let view = Arc::new(h.view());
    let (other, same) = (h.clone(), view.clone());
    on(Event::Signed, move || {
        fail(Event::BeforeAdd);
        assert_eq!(
            other.run(Some(&same)).unwrap_err().reason,
            Code::MigrationStateUnavailable
        );
        assert_eq!(other.stored().checkpoint, OperationCheckpoint::CertRecorded);
        assert_eq!(other.rows(), 1);
        Ok(())
    });
    let result = h.run(Some(&view)).unwrap();
    assert!(!result.created);
    assert_eq!(h.rows(), 2);
    assert_eq!(h.stored().checkpoint, OperationCheckpoint::Issued);
    assert_eq!(result.response, rekey_response(&h.stored()).unwrap());
    h.assert_edge(&result.response.cid, true);
}

#[test]
fn enforcement_while_signing_prevents_any_publication_or_retry() {
    let h = Arc::new(Home::new());
    let view = h.view();
    let other = h.clone();
    on(Event::Signed, move || {
        let _sidecar =
            hold_lock(authorization_path(other.journal.path()), Default::default()).unwrap();
        other
            .files
            .with_lock(false, |s| {
                publication::migrate(
                    s,
                    [1; 16],
                    dig(&other.issuer),
                    spl_core::generation::Parents {
                        dev: [1; 32],
                        mig: [2; 32],
                    },
                    4,
                )
                .unwrap();
                publication::promote(s, [1; 16], 5).unwrap();
            })
            .unwrap();
        Ok(())
    });
    for _ in 0..2 {
        assert_eq!(
            h.run(Some(&view)).unwrap_err().reason,
            Code::MigrationForbidden
        );
        assert_eq!(h.stored().checkpoint, OperationCheckpoint::Reserved);
        assert_eq!(h.rows(), 1);
    }
}

#[test]
fn removal_or_missing_issued_row_never_returns_a_pairing() {
    for cut in [None, Some(Event::BeforeAdd), Some(Event::AfterAdd)] {
        for parent in [false, true] {
            let h = Home::new();
            let view = h.view();
            if let Some(event) = cut {
                fail(event);
            }
            assert_eq!(h.run(Some(&view)).is_err(), cut.is_some());
            let child = h.stored().issued_cid.unwrap();
            h.removed(if parent { &h.issuer } else { &child });
            let rows = h.rows();
            assert_eq!(
                h.run(Some(&view)).unwrap_err().reason,
                Code::MigrationForbidden
            );
            assert_eq!(h.rows(), rows);
        }
    }
    let h = Home::new();
    let view = h.view();
    let result = h.run(Some(&view)).unwrap();
    AuthorizationLedger::new(h.journal.path())
        .remove(&result.response.cid)
        .unwrap();
    assert_eq!(
        h.run(Some(&view)).unwrap_err().reason,
        Code::MigrationForbidden
    );
    assert_eq!(h.rows(), 1);
}

#[test]
fn preupgrade_completed_replay_stays_unrelated_and_interrupted_repair_needs_seed() {
    for cut in [false, true] {
        let h = Home::new();
        if cut {
            fail(Event::BeforeAdd);
        }
        assert_eq!(h.run(None).is_err(), cut);
        let op = h.stored();
        let child = op.issued_cid.as_deref().unwrap();
        h.assert_edge(child, false);
        let sidecar = hold_lock(authorization_path(h.journal.path()), Default::default()).unwrap();
        h.files
            .with_lock(false, |s| seed_pending_rekeys(&h.target, &sidecar, s))
            .unwrap()
            .unwrap();
        drop(sidecar);
        let view = h.view();
        let replay = h.run(Some(&view)).unwrap();
        assert_eq!(replay.response, rekey_response(&op).unwrap());
        h.assert_edge(child, cut);
        assert_eq!(h.rows(), 2);
    }
    let h = Home::new();
    fail(Event::BeforeAdd);
    h.run(None).unwrap_err();
    let view = h.view();
    assert_eq!(
        h.run(Some(&view)).unwrap_err().reason,
        Code::MigrationForbidden
    );
    assert_eq!(h.rows(), 1);
}

#[test]
fn replaced_and_enforced_children_are_forbidden_even_to_an_eligible_issuer() {
    for repair in [false, true] {
        for replace in [false, true] {
            let h = Home::new();
            let view = h.view();
            if repair {
                fail(Event::AfterAdd);
            }
            assert_eq!(h.run(Some(&view)).is_err(), repair);
            let child = dig(&h.stored().issued_cid.unwrap());
            h.files
                .with_lock(false, |s| {
                    if replace {
                        publication::legacy_choice(s, [61; 32], Some(child), 9).unwrap();
                    } else {
                        publication::migrate(
                            s,
                            [2; 16],
                            child,
                            spl_core::generation::Parents {
                                dev: [3; 32],
                                mig: [4; 32],
                            },
                            10,
                        )
                        .unwrap();
                        publication::promote(s, [2; 16], 11).unwrap();
                    }
                })
                .unwrap();
            let error = h.run(Some(&view)).unwrap_err();
            assert_eq!(error.reason, Code::MigrationForbidden);
            assert_eq!(error.status_code(), 403);
        }
    }
}

#[test]
fn lost_lineage_after_signing_leaves_only_the_reservation() {
    let h = Arc::new(Home::new());
    let view = h.view();
    let other = h.clone();
    on(Event::Signed, move || {
        let base = fs::read_dir(other._account.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        fs::rename(base.join("history"), base.join("unavailable")).unwrap();
        Ok(())
    });
    assert_eq!(
        h.run(Some(&view)).unwrap_err().reason,
        Code::MigrationStateUnavailable
    );
    assert_eq!(h.stored().checkpoint, OperationCheckpoint::Reserved);
    assert_eq!(h.rows(), 1);
}

#[test]
fn changed_bytes_cannot_reuse_the_winning_operation() {
    let mut h = Home::new();
    let view = h.view();
    let first = h.run(Some(&view)).unwrap();
    h.raw.push(b' ');
    assert_eq!(
        h.run(Some(&view)).unwrap_err().reason,
        Code::MigrationOperationConflict
    );
    assert_eq!(h.rows(), 2);
    h.assert_edge(&first.response.cid, true);
}

#[test]
fn prepared_retirement_with_a_missing_target_is_never_seeded() {
    let h = Home::new();
    fail(Event::AfterAdd);
    h.run(None).unwrap_err();
    let child = h.stored().issued_cid.unwrap();
    let home = load_committed_identity(h.journal.path()).unwrap();
    AuthorizationLedger::new(h.journal.path())
        .add(ClientEntry::new(
            OTHER,
            "Other",
            "2026-09-01T00:00:00Z",
            home.instance_id(),
            ClientRole::Roleless,
        ))
        .unwrap();
    let raw = body(
        Choice::ReplaceDevice,
        "123e4567-e89b-42d3-a456-426614174051",
        Some(&child),
    );
    decide(h.journal.path(), OTHER, &raw, &mut direct_boundary).unwrap();
    let mut record = read_migration_records(h.journal.path())
        .unwrap()
        .decisions
        .pop()
        .unwrap();
    assert!(record.response.is_some());
    record.checkpoint = DecisionCheckpoint::Prepared;
    let sidecar = hold_lock(authorization_path(h.journal.path()), Default::default()).unwrap();
    write_decision(h.journal.path(), &record).unwrap();
    h.files
        .with_lock(false, |s| seed_pending_rekeys(&h.target, &sidecar, s))
        .unwrap()
        .unwrap();
    drop(sidecar);
    let view = h.view();
    h.assert_edge(&child, false);
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 403);
    assert!(!AuthorizationLedger::new(h.journal.path()).is_authorized(&child));
}

#[test]
fn older_signer_cannot_replay_the_winner_after_issuer_enforcement() {
    let h = Arc::new(Home::new());
    let view = Arc::new(h.view());
    let (other, same) = (h.clone(), view.clone());
    let (send, recv) = std::sync::mpsc::channel();
    on(Event::Signed, move || {
        let result = other.run(Some(&same)).unwrap();
        assert!(result.created);
        assert_eq!(other.stored().checkpoint, OperationCheckpoint::Issued);
        let _lock =
            hold_lock(authorization_path(other.journal.path()), Default::default()).unwrap();
        other
            .files
            .with_lock(false, |s| {
                publication::migrate(
                    s,
                    [12; 16],
                    dig(&other.issuer),
                    spl_core::generation::Parents {
                        dev: [9; 32],
                        mig: [8; 32],
                    },
                    4,
                )
                .unwrap();
                publication::promote(s, [12; 16], 5).unwrap();
            })
            .unwrap();
        send.send(result.response).unwrap();
        Ok(())
    });
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 403);
    let winner = recv.try_recv().unwrap();
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 403);
    assert_eq!(h.rows(), 2);
    assert_eq!(winner, rekey_response(&h.stored()).unwrap());
    assert!(AuthorizationLedger::new(h.journal.path()).is_authorized(&winner.cid));
}

#[cfg(unix)]
#[test]
fn failed_edge_publication_cannot_commit_or_return_the_signed_child() {
    let h = Home::new();
    let view = h.view();
    h.files.fail_history.store(true, Ordering::Release);
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 503);
    assert!(!h.files.fail_history.load(Ordering::Acquire));
    let op = h.stored();
    assert_eq!(op.checkpoint, OperationCheckpoint::Reserved);
    assert!(op.pairing.is_none() && op.issued_cid.is_none() && op.issued_pem.is_none());
    assert_eq!(h.rows(), 1);
    let view = h.view();
    let result = h.run(Some(&view)).unwrap();
    h.assert_edge(&result.response.cid, true);
    assert_eq!(h.rows(), 2);
}

#[test]
fn interrupted_repair_requires_the_original_signed_request() {
    let h = Home::new();
    let view = h.view();
    fail(Event::BeforeAdd);
    h.run(Some(&view)).unwrap_err();
    let mut record = h.stored();
    let mut request: RekeyRequest = serde_json::from_slice(&record.raw_body).unwrap();
    request.csr = csr().1;
    record.raw_body = serde_json::to_vec(&request).unwrap();
    write_operation(h.journal.path(), &record).unwrap();
    let mut h = h;
    h.raw = record.raw_body;
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 503);
    assert_eq!(h.rows(), 1);
}

#[test]
fn stale_service_before_ledger_add_withholds_the_child() {
    let h = Arc::new(Home::new());
    let view = h.view();
    let other = h.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    on(Event::BeforeAdd, move || {
        tx.send(other.view()).unwrap();
        Ok(())
    });
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 503);
    assert_eq!(h.rows(), 1);
    assert_eq!(h.stored().checkpoint, OperationCheckpoint::CertRecorded);
    let current = rx.try_recv().unwrap();
    assert!(!h.run(Some(&current)).unwrap().created);
    assert_eq!(h.rows(), 2);
}

#[cfg(all(unix, feature = "test-hooks"))]
#[test]
fn failed_directory_sync_never_advances_the_next_checkpoint() {
    use solstone_core_journal_io::{
        BoundPublicationPrimitive::ParentSync, run_with_bound_publication_faults,
    };
    // Reservation, three lineage writes, CertRecorded, ledger, Issued.
    for (n, expected, rows) in [
        (5, OperationCheckpoint::CertRecorded, 1),
        (6, OperationCheckpoint::CertRecorded, 2),
        (7, OperationCheckpoint::Issued, 2),
    ] {
        let h = Home::new();
        let view = h.view();
        let (result, hits) =
            run_with_bound_publication_faults([(ParentSync, n, libc::EIO)], || h.run(Some(&view)));
        assert_eq!(hits, 1);
        assert_eq!(result.unwrap_err().status_code(), 503);
        let op = h.stored();
        assert_eq!(op.checkpoint, expected);
        assert_eq!(h.rows(), rows);
        let next = h.view();
        let replay = h.run(Some(&next)).unwrap();
        assert!(!replay.created);
        assert_eq!(replay.response, rekey_response(&op).unwrap());
        assert_eq!(h.stored().checkpoint, OperationCheckpoint::Issued);
        assert_eq!(h.rows(), 2);
    }
}

#[test]
fn partial_candidate_is_ignored_but_invalid_published_record_blocks_repair() {
    let h = Home::new();
    let view = h.view();
    fail(Event::BeforeAdd);
    h.run(Some(&view)).unwrap_err();
    let op = h.stored();
    let dir = h
        .journal
        .path()
        .join("link")
        .join(RECORD_DIR)
        .join(OPERATION_DIR);
    fs::write(dir.join(".tmp_123_1.tmp"), b"{").unwrap();
    let bad = dir.join("broken.json");
    fs::write(&bad, b"{").unwrap();
    let next = h.view();
    assert_eq!(h.run(Some(&next)).unwrap_err().status_code(), 503);
    assert_eq!(h.rows(), 1);
    fs::remove_file(bad).unwrap();
    let replay = h.run(Some(&next)).unwrap();
    assert_eq!(replay.response, rekey_response(&op).unwrap());
    assert_eq!(h.rows(), 2);
}

#[cfg(unix)]
mod choices;
#[cfg(windows)]
mod windows;

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    Generations, RETENTION,
    restore_import::{Backup, Binding, History, Row, Snapshot},
    sha256,
    storage::{HistoryFile, KeyFile, parse},
    tests::{B, check},
};
use io::whole_journal_restore::{TargetRestoreHold, begin_target_use_bound};
use restore::{Action, Destination, Intent, Plan, Prior, Source};
use spl_core::proof::{Outcome, ProofKind};
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

const OP: [u8; 32] = [42; 32];

fn time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
struct Installed {
    _f: Fixture,
    root: Arc<JournalRoot>,
    profile: JournalRoot,
    home: HomeFiles,
}

impl Installed {
    fn new() -> Self {
        let f = Fixture::new();
        fs::create_dir_all(f.journal.join("config")).unwrap();
        fs::write(
            f.journal.join("config/journal.json"),
            br#"{"spl_backup_version":1}"#,
        )
        .unwrap();
        let root = Arc::new(retained(&f.journal, false).unwrap());
        let profile = retained(&f.account, true).unwrap();
        let make = |name: &str| {
            let path = f.account.join(name);
            fs::create_dir(&path).unwrap();
            mode(&path, 0o700);
            retained(&path, true).unwrap()
        };
        let outer = make("spl-lineage");
        let witness = make("spl-witness");
        let home = HomeFiles::open(&f.journal, outer.canonical_path(), f.jid).unwrap();
        let use_root = begin_target_use_bound(root.clone()).unwrap();
        let _auth = crate::ledger::AuthorizationGuard::acquire(&use_root).unwrap();
        home.with_lock(true, |s| tx::initialize(s, time()))
            .unwrap()
            .unwrap();
        for (path, label) in [
            (witness.canonical_path().join(&home.name), "installed"),
            (
                outer
                    .canonical_path()
                    .join(&home.name)
                    .join(installation::UPGRADE),
                "upgrade",
            ),
        ] {
            fs::write(&path, format!("spl-{label}-v1/{}\n", home.name)).unwrap();
            mode(&path, 0o600);
        }
        drop(use_root);
        Self {
            _f: f,
            root,
            profile,
            home,
        }
    }

    fn hold(&self) -> TargetRestoreHold {
        TargetRestoreHold::acquire(self.root.clone()).unwrap()
    }
    fn destination(&self) -> Destination<'_> {
        Destination {
            profile: &self.profile,
            journal: &self.root,
            expected_target: restore::target(&self.root),
            retained: &[],
            authorized: &|_| true,
        }
    }
    fn plan(&self, source: Source) -> Plan {
        Plan {
            incoming: Binding {
                jid: self.home.jid,
                operation: OP,
                snapshot: [28; 32],
                revision: [9; 32],
            },
            history: History::Surviving {
                target: restore::target(&self.root),
                committed: source.committed,
            },
            outgoing: Some(source),
        }
    }
    fn history(&self) -> PathBuf {
        self.home
            .external
            .canonical_path()
            .join(&self.home.name)
            .join(HISTORY)
    }
    fn witness(&self) -> PathBuf {
        self.profile
            .canonical_path()
            .join("spl-witness")
            .join(&self.home.name)
    }
    fn oracle(&self) -> [u8; 32] {
        #[derive(serde::Deserialize)]
        enum Oracle {
            Committed(HistoryFile),
        }
        let bytes = fs::read(self.history()).unwrap();
        let (_, Oracle::Committed(h)): ([u8; 32], Oracle) = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(h.digest, sha256(&fs::read(self._f.keys()).unwrap()));
        sha256(&h.checked_bytes().unwrap())
    }
    fn enroll(&self) {
        self.home
            .with_lock(false, |s| {
                tx::migrate(s, A, X, keys(12), time()).unwrap();
                tx::promote(s, A, time()).unwrap();
                tx::migrate(s, B, Y, keys(16), time()).unwrap();
            })
            .unwrap();
    }
    fn remove(&self) {
        self.home
            .with_lock(false, |s| tx::revoke(s, X, time()).unwrap())
            .unwrap();
    }
}

#[test]
fn capture_recovers_both_committed_survivors_with_exact_inner_digest() {
    for survives in [false, true] {
        let f = Installed::new();
        f.enroll();
        let backup = fs::read(f._f.keys()).unwrap();
        *f.home.interrupt_protected.lock().unwrap() = Some(survives);
        f.home
            .with_lock(false, |s| {
                assert!(matches!(
                    tx::revoke(s, X, time()),
                    Err(tx::Failure::Uncertain)
                ))
            })
            .unwrap();
        let hold = f.hold();
        hold.wait_for_admitted_use().unwrap();
        assert!(begin_target_use_bound(f.root.clone()).is_err());
        let mut copy = f.destination().begin(Prior::First, OP).unwrap();
        let source = copy.identify_source(&f.home, &hold).unwrap();
        assert_eq!(source.committed, f.oracle());
        assert!(copy.identify_source(&f.home, &hold).unwrap() == source);
        let plan = f.plan(source);
        copy.prepare_existing(plan, &f.home, &hold).unwrap();
        assert!(copy.copy_permitted(plan));
        drop(copy.helper_hold().unwrap());
        let saved = copy.for_reconciliation(plan).unwrap().unwrap();
        let protected: KeyFile = parse(&saved.records.protected).unwrap();
        assert_eq!(protected.entries.len(), usize::from(survives));
        let ledger = [X, Y].map(|cid| Row { cid, digest: cid });
        let snapshot = Snapshot {
            binding: plan.incoming,
            history: plan.history,
            ledger: &ledger,
            backup: Backup::Protected(&backup),
            attested: &|_| true,
        };
        let result = saved.reconcile(&snapshot, time()).unwrap();
        let home = Generations::load_records(f.home.jid, &result.records, time()).unwrap();
        assert_eq!(result.authorized.contains(&X), !survives);
        assert!(result.authorized.contains(&Y));
        assert!(home.permits_legacy(Y) && !home.permits_legacy(X));
        check(
            &home,
            A,
            &keys(12),
            ProofKind::Traffic,
            time(),
            if survives {
                Outcome::Revoked(A)
            } else {
                Outcome::Traffic(A)
            },
        );
        check(
            &home,
            B,
            &keys(16),
            ProofKind::Traffic,
            time(),
            Outcome::Traffic(B),
        );
    }
}

#[test]
fn stale_history_between_discovery_stage_and_copy_refuses_even_after_restart() {
    for moment in 0..3 {
        let f = Installed::new();
        f.enroll();
        let hold = f.hold();
        let d = f.destination();
        let mut copy = d.begin(Prior::First, OP).unwrap();
        let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
        if moment == 0 {
            f.remove();
            assert!(copy.prepare_existing(plan, &f.home, &hold).is_err());
        } else {
            copy.prepare_existing(plan, &f.home, &hold).unwrap();
            if moment == 2 {
                drop(copy);
                f.remove();
                copy = d.resume(OP).unwrap();
                assert!(!copy.copy_permitted(plan) && copy.helper_hold().is_err());
                assert!(copy.prepare_existing(plan, &f.home, &hold).is_err());
            } else {
                f.remove();
            }
        }
        assert!(!copy.copy_permitted(plan) && copy.helper_hold().is_err());
        assert!(!copy.current());
    }
}

#[test]
fn copy_grant_once_refused_requires_new_lease_and_source_check() {
    let f = Installed::new();
    let hold = f.hold();
    let allow = Cell::new(false);
    let d = Destination {
        authorized: &|i| !matches!(i, Intent::Stage(Action::Copy, _)) || allow.get(),
        ..f.destination()
    };
    let mut copy = d.begin(Prior::First, OP).unwrap();
    let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
    copy.prepare_existing(plan, &f.home, &hold).unwrap();
    assert!(!copy.copy_permitted(plan));
    allow.set(true);
    assert!(!copy.copy_permitted(plan) && copy.helper_hold().is_err());
    drop(copy);
    let mut resumed = d.resume(OP).unwrap();
    assert!(resumed.helper_hold().is_err() && !resumed.copy_permitted(plan));
    resumed.prepare_existing(plan, &f.home, &hold).unwrap();
    assert!(resumed.copy_permitted(plan));
    drop(resumed.helper_hold().unwrap());
}

#[test]
fn capture_requires_correct_drained_hold_markers_and_inner_lock() {
    for fault in 0..6 {
        let f = Installed::new();
        let foreign = Installed::new();
        let admitted = (fault == 0).then(|| begin_target_use_bound(f.root.clone()).unwrap());
        let hold = if fault == 1 { foreign.hold() } else { f.hold() };
        let d = f.destination();
        let lease = d.begin(Prior::First, OP).unwrap();
        let refuses = || assert!(lease.identify_source(&f.home, &hold).is_err());
        match fault {
            2 => fs::remove_file(f.witness()).unwrap(),
            3 => fs::write(f.witness(), b"uninstalled").unwrap(),
            4 => {
                fs::remove_file(f.history().parent().unwrap().join(installation::UPGRADE)).unwrap()
            }
            5 => {
                f.home.with_lock(false, |_| refuses()).unwrap();
                continue;
            }
            _ => {}
        }
        refuses();
        drop(admitted);
        drop(lease);
        if fault == 0 {
            hold.wait_for_admitted_use().unwrap();
            assert!(
                d.resume(OP)
                    .unwrap()
                    .identify_source(&f.home, &hold)
                    .is_ok()
            );
        }
    }
}

#[test]
fn capture_retains_high_water_from_either_clock_on_rewind() {
    for target_clock in [false, true] {
        let f = Installed::new();
        f.enroll();
        f.remove();
        let d = f.destination();
        let high = time() + RETENTION + 5;
        if target_clock {
            restore::test_time(d.expected_target, high);
        } else {
            f.home.watermark.advance(high);
        }
        let hold = f.hold();
        let mut lease = d.begin(Prior::First, OP).unwrap();
        let plan = f.plan(lease.identify_source(&f.home, &hold).unwrap());
        assert!(restore::test_time(d.expected_target, 0) >= high);
        #[derive(serde::Deserialize)]
        enum Oracle {
            Committed(HistoryFile),
        }
        let bytes = fs::read(f.history()).unwrap();
        let (_, Oracle::Committed(committed)): ([u8; 32], Oracle) =
            serde_json::from_slice(&bytes).unwrap();
        assert!(committed.observed >= high);
        let protected_file: KeyFile = parse(&fs::read(f._f.keys()).unwrap()).unwrap();
        assert!(protected_file.entries.iter().all(|(id, _)| *id != A));
        lease.prepare_existing(plan, &f.home, &hold).unwrap();
        let base = f.profile.canonical_path().join("spl-restore-v1");
        let dir = fs::read_dir(base).unwrap().next().unwrap().unwrap().path();
        let receipt = fs::read(dir.join("receipt")).unwrap();
        let archive: serde_json::Value =
            serde_json::from_slice(&receipt["spl-restore-v1".len() + 97..receipt.len() - 32])
                .unwrap();
        assert!(archive["observed"].as_u64().unwrap() >= high);
        let saved = lease.for_reconciliation(plan).unwrap().unwrap();
        let h = HistoryFile::read(f.home.jid, &saved.records.history).unwrap();
        assert!(h.observed >= high);
        let home = Generations::load_records(f.home.jid, &saved.records, time()).unwrap();
        check(&home, A, &keys(12), ProofKind::Move, time(), Outcome::Retry);
        assert!(!home.permits_legacy(X));
        assert!(
            parse::<KeyFile>(&saved.records.protected)
                .unwrap()
                .entries
                .is_empty()
        );
    }
}

#[test]
fn last_copy_check_does_not_accept_replaced_files_with_identical_bytes() {
    for i in 0..3 {
        let f = Installed::new();
        let hold = f.hold();
        let state = Cell::new(0);
        let path = [f.witness(), f.history(), f._f.keys()][i].clone();
        let d = Destination {
            authorized: &|intent| {
                if matches!(intent, Intent::Stage(Action::Copy, _)) {
                    state.set(state.get() + 1);
                    if state.get() == 2 {
                        let replacement = path.with_extension("other");
                        fs::copy(&path, &replacement).unwrap();
                        fs::rename(replacement, &path).unwrap();
                    }
                }
                true
            },
            ..f.destination()
        };
        let mut copy = d.begin(Prior::First, OP).unwrap();
        let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
        copy.prepare_existing(plan, &f.home, &hold).unwrap();
        assert!(copy.helper_hold().is_err());
        assert_eq!(state.get(), 2);
        assert!(!copy.current() && !copy.copy_permitted(plan));
    }
}

#[test]
fn lost_source_at_stage_rename_never_grants_copy() {
    let f = Installed::new();
    let hold = f.hold();
    let base = f.profile.canonical_path().join("spl-restore-v1");
    let replaced = Cell::new(false);
    let d = Destination {
        authorized: &|intent| {
            if matches!(intent, Intent::Stage(Action::Prepare, _)) && !replaced.get() {
                let folder = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
                if fs::read(folder.join("receipt")).unwrap().len() > "spl-restore-v1".len() + 97 {
                    replaced.set(true);
                    fs::remove_file(f.witness()).unwrap();
                }
            }
            true
        },
        ..f.destination()
    };
    let mut copy = d.begin(Prior::First, OP).unwrap();
    let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
    assert!(copy.prepare_existing(plan, &f.home, &hold).is_err());
    assert!(replaced.get());
    assert!(!copy.current() && !copy.copy_permitted(plan));
    drop(copy);
    let mut resumed = d.resume(OP).unwrap();
    assert!(resumed.prepare_existing(plan, &f.home, &hold).is_err());
    assert!(resumed.helper_hold().is_err());
}

#[test]
fn final_source_inspection_cannot_lose_the_protected_receipt() {
    for helper in [false, true] {
        let f = Installed::new();
        let hold = f.hold();
        let grants = Cell::new(0);
        let replaced = Cell::new(false);
        let base = f.profile.canonical_path().join("spl-restore-v1");
        let d = Destination {
            authorized: &|intent| {
                match intent {
                    Intent::Stage(Action::Copy, _) => grants.set(grants.get() + 1),
                    Intent::InspectSource(..) if grants.get() == 2 && !replaced.get() => {
                        let dir = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
                        let file = dir.join("receipt");
                        let saved = dir.join("other");
                        fs::copy(&file, &saved).unwrap();
                        fs::rename(saved, file).unwrap();
                        replaced.set(true);
                    }
                    _ => {}
                }
                true
            },
            ..f.destination()
        };
        let mut copy = d.begin(Prior::First, OP).unwrap();
        let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
        copy.prepare_existing(plan, &f.home, &hold).unwrap();
        let permission = if helper {
            copy.helper_hold().is_ok()
        } else {
            copy.copy_permitted(plan)
        };
        assert!(replaced.get());
        assert!(!permission);
        assert!(!copy.current() && !copy.copy_permitted(plan) && copy.helper_hold().is_err());
    }
}

#[test]
fn restore_cannot_create_or_repair_authorization_lock() {
    for missing in [true, false] {
        let f = Installed::new();
        let path = f._f.journal.join("link/authorized_clients.json.lock");
        let hold = f.hold();
        let grants = Cell::new(0);
        let d = Destination {
            authorized: &|intent| {
                if matches!(intent, Intent::Stage(Action::Copy, _)) {
                    grants.set(grants.get() + 1);
                    if grants.get() == 2 {
                        mode(&path, 0o644);
                    }
                }
                true
            },
            ..f.destination()
        };
        let mut lease = d.begin(Prior::First, OP).unwrap();
        if missing {
            fs::remove_file(&path).unwrap();
            assert!(lease.identify_source(&f.home, &hold).is_err());
            assert!(!path.exists());
        } else {
            let plan = f.plan(lease.identify_source(&f.home, &hold).unwrap());
            lease.prepare_existing(plan, &f.home, &hold).unwrap();
            assert!(lease.helper_hold().is_err());
            assert!(!lease.copy_permitted(plan));
            assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o644);
        }
    }
}

#[test]
fn receipt_replaced_at_publish_checkpoint_is_not_overwritten() {
    let f = Installed::new();
    let hold = f.hold();
    let base = f.profile.canonical_path().join("spl-restore-v1");
    let copy = f.destination().begin(Prior::First, OP).unwrap();
    let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
    drop(copy);
    let dir = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
    let file = dir.join("receipt");
    let prior = fs::read(&file).unwrap();
    let replaced = Cell::new(false);
    let dest = Destination {
        authorized: &|i| {
            if matches!(i, Intent::InspectSource(..))
                && !replaced.get()
                && fs::read_dir(&dir)
                    .unwrap()
                    .any(|e| candidate(e.unwrap().file_name().to_str().unwrap()))
            {
                let next = dir.join("replacement");
                fs::copy(&file, &next).unwrap();
                fs::rename(next, &file).unwrap();
                replaced.set(true);
            }
            true
        },
        ..f.destination()
    };
    let mut copy = dest.resume(OP).unwrap();
    let result = copy.prepare_existing(plan, &f.home, &hold);
    assert!(replaced.get());
    assert!(result.is_err());
    assert_eq!(fs::read(&file).unwrap(), prior);
    assert!(!copy.current() && !copy.copy_permitted(plan) && copy.helper_hold().is_err());
}

#[test]
fn copied_retry_purges_at_the_latest_journal_time() {
    for before_resume in [true, false] {
        let f = Installed::new();
        f.enroll();
        f.remove();
        let hold = f.hold();
        let dest = f.destination();
        let mut copy = dest.begin(Prior::First, OP).unwrap();
        let plan = f.plan(copy.identify_source(&f.home, &hold).unwrap());
        copy.prepare_existing(plan, &f.home, &hold).unwrap();
        let initial = copy.for_reconciliation(plan).unwrap().unwrap();
        assert_eq!(
            parse::<KeyFile>(&initial.records.protected)
                .unwrap()
                .entries
                .len(),
            1
        );
        drop(copy);
        let high = time() + RETENTION + 5;
        if before_resume {
            f.home.watermark.advance(high);
        }
        let mut retry = dest.resume(OP).unwrap();
        let base = f.profile.canonical_path().join("spl-restore-v1");
        let dir = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
        let durable = || {
            let receipt = fs::read(dir.join("receipt")).unwrap();
            let archive: serde_json::Value =
                serde_json::from_slice(&receipt["spl-restore-v1".len() + 97..receipt.len() - 32])
                    .unwrap();
            assert!(archive["observed"].as_u64().unwrap() >= high);
            let keys: Vec<u8> =
                serde_json::from_value(archive["retained"][0]["protected"].clone()).unwrap();
            assert!(parse::<KeyFile>(&keys).unwrap().entries.is_empty());
        };
        if before_resume {
            durable();
        } else {
            f.home.watermark.advance(high);
        }
        let saved = retry.for_reconciliation(plan).unwrap().unwrap();
        durable();
        assert!(
            parse::<KeyFile>(&saved.records.protected)
                .unwrap()
                .entries
                .is_empty()
        );
        let home = Generations::load_records(f.home.jid, &saved.records, time()).unwrap();
        check(&home, A, &keys(12), ProofKind::Move, time(), Outcome::Retry);
        assert!(!home.permits_legacy(X));
        assert!(!retry.copy_permitted(plan));
    }
}

mod publish;

mod fresh;

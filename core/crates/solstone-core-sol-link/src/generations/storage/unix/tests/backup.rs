// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    sha256,
    storage::{HistoryFile, KeyFile, parse},
    tests::B,
};
use io::whole_journal_restore::begin_target_use_bound;
use spl_core::proof::ProofKind;
use std::{
    cell::Cell,
    time::{SystemTime, UNIX_EPOCH},
};
const OP: [u8; 32] = [42; 32];

fn time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

struct Installed {
    _f: Fixture,
    home: HomeFiles,
    root: Arc<JournalRoot>,
}

impl Installed {
    fn new() -> Self {
        let f = Fixture::new();
        let root = Arc::new(retained(&f.journal, false).unwrap());
        let home = f.initialized();
        Self { _f: f, root, home }
    }
    fn history(&self) -> PathBuf {
        self._f.lineage().join(HISTORY)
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
}

use crate::generations::restore_import::ledger::backup::{Artifacts, Selected};
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use spl_core::proof::{Auth, Pending};
use std::os::unix::fs::MetadataExt;

const SETTINGS: &[u8] = br#"{"spl_backup_version":1}"#;

fn setup() -> Installed {
    let f = Installed::new();
    fs::create_dir_all(f._f.journal.join("config")).unwrap();
    fs::write(f._f.journal.join("config/journal.json"), SETTINGS).unwrap();
    f.enroll();
    let mut entries = AuthorizationLedger::new(&f._f.journal);
    let identity = load_committed_identity_bound(&f.root).unwrap();
    for id in [X, Y] {
        let cid = format!(
            "sha256:{}",
            id.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
        entries
            .add(ClientEntry::new(
                cid,
                "fixture",
                "2026-12-13",
                identity.instance_id(),
                ClientRole::Roleless,
            ))
            .unwrap();
    }
    f
}

fn record(f: &Installed) -> PathBuf {
    f._f.keys().with_file_name("consistency")
}

fn ledger(f: &Installed) -> PathBuf {
    f._f.journal.join("link/authorized_clients.json")
}

#[tokio::test]
async fn durable_cut_preserves_running_proofs_and_refuses_stale_removal() {
    let f = setup();
    let target = begin_target_use_bound(f.root.clone()).unwrap();
    let start = || {
        f.home
            .with_lock(false, |s| tx::start_view(s, time()).unwrap())
            .unwrap()
    };
    let stale = start();
    let live = start();
    f.home.prepare_device_backup(&target, &|| true).unwrap();
    let path = record(&f);
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777, 0o600);
    let old = fs::read(&path).unwrap();
    let protected = fs::read(f._f.keys()).unwrap();
    let raw = fs::read(ledger(&f)).unwrap();
    let selected = Selected {
        snapshot: OP,
        jid: f.home.jid,
        settings: SETTINGS,
        ledger: Some(&raw),
        artifacts: Artifacts::Present {
            protected: &protected,
            consistency: &old,
        },
    };
    assert!(selected.verify(&|_| true).is_ok());
    let (_, wire) = Pending::begin(ProofKind::Traffic, A, [91; 32], &keys(12).dev).unwrap();
    let proof = Auth::decode(&wire, [91; 32]).unwrap();
    assert!(f.home.screen(&stale, time(), &proof).is_err());
    assert!(f.home.screen(&live, time(), &proof).is_ok());
    f.home
        .with_lock(false, |s| {
            assert!(tx::inspect_legacy(s, &stale, time(), |_| ()).is_err());
            tx::inspect_legacy(s, &live, time(), |_| ()).unwrap();
        })
        .unwrap();
    tx::tests::decisions::backup_admission(&f.home, &stale, &live).await;
    f.home
        .with_lock(false, |s| tx::revoke(s, Y, time()).unwrap())
        .unwrap();
    assert!(f.home.prepare_device_backup(&target, &|| true).is_err());
    tx::tests::decisions::backup_admission(&f.home, &stale, &live).await;
    assert_eq!(fs::read(&path).unwrap(), old);
    let other = fs::read(f._f.keys()).unwrap();
    let changed = Selected {
        artifacts: Artifacts::Present {
            protected: &other,
            consistency: &old,
        },
        ..selected
    };
    assert!(changed.verify(&|_| true).is_err());
}

fn staging(f: &Installed) -> bool {
    fs::read_dir(record(f).parent().unwrap())
        .unwrap()
        .any(|e| candidate(e.unwrap().file_name().to_str().unwrap()))
}

#[test]
fn refusal_precedes_recovery_sweep_and_generation_contention_prevents_publication() {
    let f = setup();
    let target = begin_target_use_bound(f.root.clone()).unwrap();
    f.home.prepare_device_backup(&target, &|| true).unwrap();
    let before = fs::read(record(&f)).unwrap();
    *f.home.interrupt_protected.lock().unwrap() = Some(false);
    f.home
        .with_lock(false, |s| assert!(tx::revoke(s, X, time()).is_err()))
        .unwrap();
    let h = fs::read(f.history()).unwrap();
    let p = fs::read(f._f.keys()).unwrap();
    let orphan = record(&f).with_file_name(".tmp_3_24.tmp");
    fs::write(&orphan, b"dropped").unwrap();
    mode(&orphan, 0o600);
    assert!(f.home.prepare_device_backup(&target, &|| false).is_err());
    let settings = f._f.journal.join("config/journal.json");
    fs::write(&settings, b"{}").unwrap();
    assert!(f.home.prepare_device_backup(&target, &|| true).is_err());
    fs::write(&settings, SETTINGS).unwrap();
    f.home
        .with_lock(false, |_| {
            assert!(f.home.prepare_device_backup(&target, &|| true).is_err());
        })
        .unwrap();
    assert_eq!(fs::read(&orphan).unwrap(), b"dropped");
    assert_eq!(fs::read(record(&f)).unwrap(), before);
    assert_eq!(fs::read(f.history()).unwrap(), h);
    assert_eq!(fs::read(f._f.keys()).unwrap(), p);
    f.home.prepare_device_backup(&target, &|| true).unwrap();
    assert!(!orphan.exists());
    assert_ne!(fs::read(f.history()).unwrap(), h);
}

#[test]
fn recheck_inputs_before_rename_and_durable_success() {
    for fault in 0..5 {
        let f = setup();
        let target = begin_target_use_bound(f.root.clone()).unwrap();
        let path = record(&f);
        let fired = Cell::new(false);
        let marker = f._f.journal.join("config/journal.json");
        let ledger = ledger(&f);
        let raw = fs::read(&ledger).unwrap();
        let keys = fs::read(f._f.keys()).unwrap();
        let grant = || {
            if (if fault == 4 {
                path.is_file()
            } else {
                staging(&f)
            }) && !fired.replace(true)
            {
                match fault {
                    0 | 4 => return false,
                    1 => fs::write(&ledger, b"[]").unwrap(),
                    2 => fs::write(&marker, b"{}").unwrap(),
                    _ => fs::write(f._f.keys(), b"replaced").unwrap(),
                }
            }
            true
        };
        assert!(f.home.prepare_device_backup(&target, &grant).is_err());
        assert!(fired.get());
        assert_eq!(path.exists(), fault == 4);
        fs::write(&ledger, &raw).unwrap();
        fs::write(&marker, SETTINGS).unwrap();
        fs::write(f._f.keys(), &keys).unwrap();
        f.home.prepare_device_backup(&target, &|| true).unwrap();
        let saved = path.with_extension("saved");
        fs::hard_link(&path, &saved).unwrap();
        assert!(f.home.prepare_device_backup(&target, &|| true).is_err());
        fs::remove_file(saved).unwrap();
        mode(&path, 0o644);
        assert!(f.home.prepare_device_backup(&target, &|| true).is_err());
    }
}

fn child_proof(f: &Installed, op: &spl_core::movement::MoveRequest, leaf: &[u8]) -> Auth {
    use crate::generations::tests::C;
    let moved = spl_core::movement::Moved::issue(op, C, [81; 32], leaf).unwrap();
    let parents = moved.parents(op, &keys(12).mig, &f.home.jid).unwrap();
    let (_, wire) = Pending::begin(ProofKind::Traffic, C, [91; 32], &parents.dev).unwrap();
    Auth::decode(&wire, [91; 32]).unwrap()
}

#[test]
fn late_expiry_of_move_requires_clean_cut_after_cold_restart() {
    use crate::generations::{storage::tests::signed, tests::C};
    for fail in [false, true] {
        let f = setup();
        let target = begin_target_use_bound(f.root.clone()).unwrap();
        let (op, leaf) = signed(5);
        let proof = child_proof(&f, &op, &leaf);
        f.home
            .with_lock(false, |s| {
                tx::stage_move(s, A, op, C, [81; 32], &leaf, time()).unwrap()
            })
            .unwrap();
        f.home.prepare_device_backup(&target, &|| true).unwrap();
        let before = fs::read(record(&f)).unwrap();
        let view = f
            .home
            .with_lock(false, |s| tx::start_view(s, time()).unwrap())
            .unwrap();
        assert!(f.home.screen(&view, time(), &proof).is_ok());
        let high = time() + 2000;
        let fired = Cell::new(false);
        assert!(
            f.home
                .prepare_device_backup(&target, &|| {
                    if staging(&f) && !fired.replace(true) {
                        f.home.watermark.advance(high);
                        f.home
                            .fail_history
                            .store(fail, std::sync::atomic::Ordering::Release);
                    }
                    true
                })
                .is_err()
        );
        assert!(fired.get());
        assert_eq!(fs::read(record(&f)).unwrap(), before);
        if fail {
            assert!(
                !f.home
                    .fail_history
                    .load(std::sync::atomic::Ordering::Acquire)
            );
            assert!(matches!(
                f.home.screen(&view, 1, &proof),
                Err(spl_core::proof::Refusal::Unknown)
            ));
            assert!(
                parse::<KeyFile>(&fs::read(f._f.keys()).unwrap())
                    .unwrap()
                    .entries
                    .iter()
                    .any(|(id, _)| *id == C)
            );
            f.home.prepare_device_backup(&target, &|| true).unwrap();
        }
        assert!(
            !parse::<KeyFile>(&fs::read(f._f.keys()).unwrap())
                .unwrap()
                .entries
                .iter()
                .any(|(id, _)| *id == C)
        );
        CLOCKS.get().unwrap().lock().unwrap().remove(&f._f.jid);
        let restarted =
            HomeFiles::open(&f._f.journal, f.home.external.canonical_path(), f._f.jid).unwrap();
        restarted.prepare_device_backup(&target, &|| true).unwrap();
        assert_ne!(fs::read(record(&f)).unwrap(), before);
        restarted
            .with_lock(false, |s| {
                tx::inspect(s, 1, |home, now| {
                    assert!(now >= high && !home.permits_legacy(sha256(&leaf)));
                    Ok(())
                })
                .unwrap();
            })
            .unwrap();
    }
}

#[test]
fn expired_during_withdrawal_stays_blocked_without_cleanup_until_authorized() {
    use crate::generations::{storage::tests::signed, tests::C};
    for remove_marker in [false, true] {
        let f = setup();
        let target = begin_target_use_bound(f.root.clone()).unwrap();
        let (op, leaf) = signed(4);
        let auth = child_proof(&f, &op, &leaf);
        let t = time();
        let view = f
            .home
            .with_lock(false, |s| {
                tx::stage_move(s, A, op, C, [81; 32], &leaf, t).unwrap();
                tx::start_view(s, t).unwrap()
            })
            .unwrap();
        assert!(f.home.screen(&view, t, &auth).is_ok());
        let h = fs::read(f.history()).unwrap();
        let p = fs::read(f._f.keys()).unwrap();
        let path = f._f.journal.join("config/journal.json");
        let revoked = Cell::new(false);
        let grant = || {
            if staging(&f) && !revoked.replace(true) {
                f.home.watermark.advance(t + 1000);
                if remove_marker {
                    fs::write(&path, b"{}").unwrap();
                }
            }
            remove_marker || !revoked.get()
        };
        assert!(
            f.home
                .prepare_backup_at(&target, &grant, &|| Ok(t))
                .is_err()
        );
        assert!(revoked.get() && !record(&f).exists());
        assert_eq!(fs::read(f.history()).unwrap(), h);
        assert_eq!(fs::read(f._f.keys()).unwrap(), p);
        assert!(matches!(
            f.home.screen(&view, 1, &auth),
            Err(spl_core::proof::Refusal::Unknown)
        ));
        fs::write(&path, SETTINGS).unwrap();
        f.home.prepare_device_backup(&target, &|| true).unwrap();
        assert_ne!(fs::read(f._f.keys()).unwrap(), p);
        assert!(
            !parse::<KeyFile>(&fs::read(f._f.keys()).unwrap())
                .unwrap()
                .entries
                .iter()
                .any(|(id, _)| *id == C)
        );
    }
}

#[test]
fn wall_time_crosses_expiry_during_second_recovery_without_screen() {
    use crate::generations::{storage::tests::signed, tests::C};
    let f = setup();
    let target = begin_target_use_bound(f.root.clone()).unwrap();
    let (op, leaf) = signed(5);
    let t = time();
    f.home
        .with_lock(false, |s| {
            tx::stage_move(s, A, op, C, [81; 32], &leaf, t).unwrap()
        })
        .unwrap();
    let n = Cell::new(0usize);
    let clock = || {
        let i = n.get();
        n.set(i + 1);
        #[derive(serde::Deserialize)]
        enum Oracle {
            Committed(HistoryFile),
        }
        let bytes = fs::read(f.history()).unwrap();
        let (_, Oracle::Committed(h)): ([u8; 32], Oracle) = serde_json::from_slice(&bytes).unwrap();
        Ok(if h.observed >= t + 899 {
            t + 900
        } else if i == 0 {
            t + 898
        } else {
            t + 899
        })
    };
    assert!(f.home.prepare_backup_at(&target, &|| true, &clock).is_err());
    assert!(n.get() >= 3);
    assert!(
        !parse::<KeyFile>(&fs::read(f._f.keys()).unwrap())
            .unwrap()
            .entries
            .iter()
            .any(|(id, _)| *id == C)
    );
    f.home.prepare_device_backup(&target, &|| true).unwrap();
}

#[test]
fn late_clock_grant_cannot_remove_or_replace_published_record() {
    for replace in [false, true] {
        let f = setup();
        let target = begin_target_use_bound(f.root.clone()).unwrap();
        let path = record(&f);
        let t = time();
        let reads = Cell::new(0);
        let changed = Cell::new(false);
        let clock = || {
            reads.set(reads.get() + 1);
            Ok(if reads.get() > 1 { t + 1 } else { t })
        };
        let grant = || {
            if reads.get() >= 2 && !changed.replace(true) {
                let saved = path.with_extension("saved");
                fs::rename(&path, &saved).unwrap();
                if replace {
                    fs::copy(&saved, &path).unwrap();
                }
            }
            true
        };
        assert!(f.home.prepare_backup_at(&target, &grant, &clock).is_err());
        assert!(changed.get());
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::carriers::Registry;
use spl_core::generation::Parents;

const FIRST: &str = "123e4567-e89b-42d3-a456-426614174060";
const SECOND: &str = "123e4567-e89b-42d3-a456-426614174061";

impl Home {
    fn access<'a>(
        &'a self,
        view: &'a ProofView,
        live: &'a Registry,
        keyed: bool,
    ) -> ChoiceAccess<'a> {
        ChoiceAccess {
            link: RekeyAccess {
                files: &self.files,
                view,
                target: &self.target,
                active: &|| true,
            },
            keyed,
            live,
            drain: Default::default(),
        }
    }
    fn enforce(&self, cid: &str) {
        self.files
            .with_lock(|store| {
                publication::migrate(
                    store,
                    [1; 16],
                    dig(cid),
                    Parents {
                        dev: [2; 32],
                        mig: [3; 32],
                    },
                    10,
                )
                .unwrap();
                publication::promote(store, [1; 16], 11).unwrap();
            })
            .unwrap();
    }
    fn choose(
        &self,
        cid: &str,
        bytes: &[u8],
        access: &ChoiceAccess<'_>,
    ) -> Result<DecisionResponse, MigrationError> {
        decide_checked(
            self.target.root().canonical_path(),
            cid,
            bytes,
            &mut direct_boundary,
            Some(access),
        )
    }
    fn migrating(&self, seed: u8, cid: &str) {
        self.files
            .with_lock(|store| {
                publication::migrate(
                    store,
                    [seed; 16],
                    dig(cid),
                    Parents {
                        dev: [seed.wrapping_add(1); 32],
                        mig: [seed.wrapping_add(2); 32],
                    },
                    10,
                )
                .unwrap();
            })
            .unwrap();
    }
    fn remove_set(&self, cid: &str) -> std::collections::BTreeSet<[u8; 32]> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.files
            .with_lock(|store| publication::revoke(store, dig(cid), now))
            .unwrap()
            .unwrap()
            .certificates
    }
}

#[test]
fn active_chooser_preserves_or_ends_the_original_succession() {
    for same in [true, false] {
        let h = Home::new();
        let live = Registry::default();
        let v = h.view();
        let child = h.run(Some(&v)).unwrap().response.cid;
        h.enforce(&child);
        let raw = body(
            if same {
                Choice::SameDevice
            } else {
                Choice::NewDevice
            },
            FIRST,
            None,
        );
        assert_eq!(
            h.choose(&child, &raw, &h.access(&v, &live, false))
                .unwrap_err()
                .status_code(),
            403
        );
        let access = h.access(&v, &live, true);
        let first = h.choose(&child, &raw, &access).unwrap();
        let replay = h.choose(&child, &raw, &access).unwrap();
        assert_eq!(first, replay);
        assert_eq!(first.replaced_cid.as_ref(), same.then_some(&h.issuer));
        assert_eq!(h.rows(), if same { 1 } else { 2 });
        let set = h.remove_set(&h.issuer);
        assert_eq!(set, [dig(&h.issuer)].into());
    }
}

#[test]
fn prepared_choice_losing_to_enforcement_releases_ingest_on_retry() {
    let h = Home::new();
    let live = Registry::default();
    let v = h.view();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    fail(Event::Barrier);
    assert_eq!(
        h.choose(&child, &raw, &h.access(&v, &live, false))
            .unwrap_err()
            .status_code(),
        503
    );
    assert!(ingest_blocked(h.journal.path(), &child).unwrap());
    #[cfg(windows)]
    let lost = read_migration_records(h.journal.path())
        .unwrap()
        .decisions
        .pop()
        .unwrap();
    let v = h.view();
    h.enforce(&h.issuer);
    let access = h.access(&v, &live, false);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        403
    );
    for cid in [&child, &h.issuer] {
        assert!(!ingest_blocked(h.journal.path(), cid).unwrap());
        migration_state(h.journal.path(), cid).unwrap();
    }
    assert_eq!(h.rows(), 2);
    assert_eq!(
        h.choose(
            &child,
            &body(Choice::ReplaceDevice, SECOND, Some(&h.issuer)),
            &access
        )
        .unwrap_err()
        .status_code(),
        403
    );
    assert!(
        read_migration_records(h.journal.path())
            .unwrap()
            .decisions
            .is_empty()
    );
    #[cfg(windows)]
    let v = {
        write_decision(h.journal.path(), &lost).unwrap();
        let v = reopen(&h).unwrap();
        assert!(!ingest_blocked(h.journal.path(), &child).unwrap());
        assert!(!ingest_blocked(h.journal.path(), &h.issuer).unwrap());
        assert!(
            h.files
                .with_lock(|s| publication::inspect_legacy(s, &v, 11, |home| {
                    home.may_choose(dig(&h.issuer), true)
                }))
                .unwrap()
                .unwrap()
        );
        v
    };
    #[cfg(windows)]
    let access = h.access(&v, &live, false);
    h.choose(&child, &body(Choice::NewDevice, SECOND, None), &access)
        .unwrap();
}

#[test]
fn interrupted_transfer_freezes_the_first_plan_until_local_publication() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let access = h.access(&v, &live, false);
    let child = h.run(Some(&v)).unwrap().response.cid;
    let mut ledger = AuthorizationLedger::new(h.journal.path());
    let mut third = ledger.get(&h.issuer).unwrap();
    third.fingerprint = OTHER.to_owned();
    third.device_label = "Third".to_owned();
    ledger.add(third).unwrap();
    let raw = body(Choice::SameDevice, FIRST, None);
    let next = body(Choice::ReplaceDevice, SECOND, Some(OTHER));
    let root = h.target.root();
    let path = root.canonical_path();
    let mut interrupt = |_: &str, _: &str, _: Option<&Value>, apply: &mut DecisionApply<'_>| {
        apply(json!({"sequence":1}), &mut |_| {
            Err(MigrationError::new(Code::MigrationStateUnavailable))
        })
    };
    assert_eq!(
        decide_checked(path, &child, &raw, &mut interrupt, Some(&access))
            .unwrap_err()
            .status_code(),
        503
    );
    assert!(ingest_blocked(path, &child).unwrap());
    assert_eq!(
        h.choose(&child, &next, &access).unwrap_err().status_code(),
        503
    );
    ledger.update_label(&h.issuer, "Later label").unwrap();
    let mut resume = |_: &str, _: &str, stored: Option<&Value>, apply: &mut DecisionApply<'_>| {
        assert_eq!(stored.unwrap()["sequence"], 1);
        apply(json!({"sequence":2}), &mut |plan| {
            assert_eq!(plan["sequence"], 1);
            Ok(())
        })
    };
    let first = decide_checked(path, &child, &raw, &mut resume, Some(&access)).unwrap();
    assert_eq!(first.display_label, "Issuer");
    let labels = read_descriptions(path).unwrap();
    assert_eq!(
        current_display_label(&ledger.get(&child).unwrap(), labels.get(&child)),
        "Issuer"
    );
    assert_eq!(
        record_push_result(path, &child, FIRST, false)
            .unwrap_err()
            .status_code(),
        503
    );
    assert_eq!(
        record_push_result(path, &child, FIRST, true).unwrap(),
        first
    );
    let second = h.choose(&child, &next, &access).unwrap();
    assert_eq!(second.display_label, "Third");
    assert_eq!(
        record_push_result(path, &child, SECOND, true).unwrap(),
        second
    );
    assert_eq!(h.choose(&child, &raw, &access).unwrap(), first);
    assert_eq!(h.rows(), 1);
    assert_eq!(
        migration_state(path, &child)
            .unwrap()
            .replaced_cid
            .as_deref(),
        Some(OTHER)
    );
}

#[test]
fn prepared_choice_requires_live_target_or_proven_retirement() {
    for wrong_home in [false, true] {
        let h = Home::new();
        let live = Registry::default();
        let v = h.view();
        let child = h.run(Some(&v)).unwrap().response.cid;
        let raw = body(Choice::SameDevice, FIRST, None);
        let access = h.access(&v, &live, false);
        fail(Event::Barrier);
        assert_eq!(
            h.choose(&child, &raw, &access).unwrap_err().status_code(),
            503
        );
        assert!(access.drain.borrow().is_none());
        let mut ledger = AuthorizationLedger::new(h.journal.path());
        let mut target = ledger.get(&h.issuer).unwrap();
        assert!(ledger.remove(&h.issuer).unwrap().authorized_removed);
        if wrong_home {
            target.instance_id = "foreign".to_owned();
            ledger.add(target).unwrap();
        } else {
            h.migrating(90, &h.issuer);
            h.remove_set(&h.issuer);
        }
        let view = h.view();
        let next = h.access(&view, &live, false);
        let mut never = |_: &str, _: &str, _: Option<&Value>, apply: &mut DecisionApply<'_>| {
            apply(json!({}), &mut |_| {
                panic!("cannot publish an unauthorized transfer")
            })
        };
        assert_eq!(
            decide_checked(
                h.target.root().canonical_path(),
                &child,
                &raw,
                &mut never,
                Some(&next)
            )
            .unwrap_err()
            .status_code(),
            if wrong_home { 503 } else { 403 }
        );
        h.files
            .with_lock(|s| {
                publication::inspect(s, 15, |home, _| {
                    assert_eq!(home.permits_legacy(dig(&h.issuer)), wrong_home);
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

#[cfg(unix)]
#[test]
fn visible_prepare_needs_a_fresh_barrier_and_failed_write_spares_target() {
    let h = Home::new();
    let live = Registry::default();
    let v = h.view();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    for _ in 0..2 {
        let v = h.view();
        let access = h.access(&v, &live, false);
        fail(Event::Barrier);
        assert_eq!(
            h.choose(&child, &raw, &access).unwrap_err().status_code(),
            503
        );
        assert!(access.drain.borrow().is_none());
        assert_eq!(h.rows(), 2);
    }
    h.migrating(91, &h.issuer);
    let v = h.view();
    let access = h.access(&v, &live, false);
    h.files.fail_write.store(true, Ordering::Release);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        503
    );
    assert!(access.drain.borrow().is_none());
    let v = h.view();
    let access = h.access(&v, &live, false);
    h.choose(&child, &raw, &access).unwrap();
    assert!(access.drain.borrow().is_some());
    assert_eq!(h.rows(), 1);
}

#[test]
fn replay_reconfirms_visible_choice_and_push_checkpoints() {
    for choice in [Choice::NewDevice, Choice::SameDevice] {
        let h = Home::new();
        let live = Registry::default();
        let v = h.view();
        let child = h.run(Some(&v)).unwrap().response.cid;
        let raw = body(choice, FIRST, None);
        on(Event::Barrier, || {
            fail(Event::Barrier);
            Ok(())
        });
        let access = h.access(&v, &live, false);
        assert_eq!(
            h.choose(&child, &raw, &access).unwrap_err().status_code(),
            503
        );
        let view = h.view();
        let retry = h.access(&view, &live, false);
        fail(Event::Barrier);
        assert_eq!(
            h.choose(&child, &raw, &retry).unwrap_err().status_code(),
            503
        );
        assert_eq!(retry.drain.borrow().is_some(), choice == Choice::SameDevice);
        let settled = h.choose(&child, &raw, &retry).unwrap();
        if choice == Choice::SameDevice {
            let root = h.target.root();
            let path = root.canonical_path();
            let finish = || record_push_result_checked(path, &child, FIRST, true, Some(&retry));
            for _ in 0..2 {
                fail(Event::Barrier);
                assert_eq!(finish().unwrap_err().status_code(), 503);
            }
            fail(Event::Barrier);
            assert_eq!(
                pending_push_cid_checked(path, &child, FIRST, Some(&retry))
                    .unwrap_err()
                    .status_code(),
                503
            );
            assert_eq!(finish().unwrap(), settled);
            assert_eq!(
                pending_push_cid_checked(path, &child, FIRST, Some(&retry)).unwrap(),
                None
            );
        }
        assert_eq!(h.choose(&child, &raw, &retry).unwrap(), settled);
    }
}

#[test]
fn missing_retired_row_does_not_skip_frozen_label_or_promote_an_orphan() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    let root = h.target.root();
    let path = root.canonical_path();
    let mut interrupt = |_: &str, _: &str, _: Option<&Value>, apply: &mut DecisionApply<'_>| {
        apply(json!({}), &mut |_| {
            Err(MigrationError::new(Code::MigrationStateUnavailable))
        })
    };
    assert_eq!(
        decide_checked(
            path,
            &child,
            &raw,
            &mut interrupt,
            Some(&h.access(&v, &live, false))
        )
        .unwrap_err()
        .status_code(),
        503
    );
    let mut ledger = AuthorizationLedger::new(path);
    assert!(ledger.remove(&h.issuer).unwrap().authorized_removed);
    let dir = path.join("link").join(RECORD_DIR).join(DECISION_DIR);
    let orphan = dir.join(".tmp_interrupted.tmp");
    assert!(ingest_blocked(path, &child).unwrap());
    fs::write(&orphan, b"{").unwrap();
    // Uninstalled ingest still fails closed on an unexpected file.
    // The bound reader can resume without treating a stage as a plan.
    assert_eq!(ingest_blocked(path, &child).unwrap_err().status_code(), 503);
    assert!(
        seed::checked_records(&h.target)
            .unwrap()
            .decisions
            .iter()
            .any(|d| d.checkpoint == DecisionCheckpoint::Prepared && d.caller_cid == child)
    );
    let view = h.view();
    let access = h.access(&view, &live, false);
    let result = h.choose(&child, &raw, &access).unwrap();
    assert_eq!(result.display_label, "Issuer");
    let labels = read_descriptions(path).unwrap();
    assert_eq!(
        current_display_label(&ledger.get(&child).unwrap(), labels.get(&child)),
        "Issuer"
    );
    assert_eq!(fs::read(&orphan).unwrap(), b"{");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&orphan, dir.join(".tmp_link.tmp")).unwrap();
    #[cfg(windows)]
    fs::hard_link(&orphan, dir.join(".tmp_link.tmp")).unwrap();
    assert!(seed::checked_records(&h.target).is_err());
    assert_eq!(ingest_blocked(path, &child).unwrap_err().status_code(), 503);
}

#[test]
fn checkpoint_does_not_overtake_stream_ledger_or_push_publication() {
    let h = Home::new();
    let live = Registry::default();
    let child = h.run(Some(&h.view())).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    let root = h.target.root();
    let path = root.canonical_path();
    let checkpoint = || {
        read_migration_records(path)
            .unwrap()
            .decisions
            .pop()
            .unwrap()
            .checkpoint
    };
    for step in [Event::Streams, Event::Ledger] {
        for _ in 0..2 {
            let v = h.view();
            fail(step);
            assert_eq!(
                h.choose(&child, &raw, &h.access(&v, &live, false))
                    .unwrap_err()
                    .status_code(),
                503
            );
            assert!(checkpoint() == DecisionCheckpoint::Prepared);
            assert!(ingest_blocked(path, &child).unwrap());
            assert_eq!(h.rows(), if step == Event::Streams { 2 } else { 1 });
        }
    }
    let response = h
        .choose(&child, &raw, &h.access(&h.view(), &live, false))
        .unwrap();
    assert!(checkpoint() == DecisionCheckpoint::AuthRetired);
    for _ in 0..2 {
        let v = h.view();
        let access = h.access(&v, &live, false);
        fail(Event::Push);
        assert_eq!(
            record_push_result_checked(path, &child, FIRST, true, Some(&access))
                .unwrap_err()
                .status_code(),
            503
        );
        assert!(checkpoint() == DecisionCheckpoint::AuthRetired);
        assert_eq!(
            pending_push_cid_checked(path, &child, FIRST, Some(&access)).unwrap(),
            Some(h.issuer.clone())
        );
    }
    let view = h.view();
    let access = h.access(&view, &live, false);
    assert_eq!(
        record_push_result_checked(path, &child, FIRST, true, Some(&access)).unwrap(),
        response
    );
    assert!(checkpoint() == DecisionCheckpoint::Complete);
}

#[test]
fn transfer_fits_duplicate_label_before_retirement_and_preserves_it_on_retry() {
    for old in [false, true] {
        let h = Home::new();
        let path = h.journal.path();
        let live = Registry::default();
        let view = h.view();
        let access = h.access(&view, &live, false);
        let child = h.run(Some(&view)).unwrap().response.cid;
        let mut ledger = AuthorizationLedger::new(path);
        let base = format!("{}éabc", "x".repeat(75));
        assert_eq!(base.len(), 80);
        ledger.update_label(&child, &base).unwrap();
        let target = ledger.update_label(&h.issuer, &base).unwrap().unwrap();
        assert_eq!(target.display_label(), format!("{base} (2)"));
        let raw = body(Choice::SameDevice, FIRST, None);
        let error = if old {
            decide(path, &child, &raw, &mut direct_boundary).unwrap_err()
        } else {
            fail(Event::Streams);
            h.choose(&child, &raw, &access).unwrap_err()
        };
        assert_eq!(error.status_code(), 503);
        assert!(ingest_blocked(path, &child).unwrap());
        let expected = format!("{} (2)", "x".repeat(75));
        let first = h.choose(&child, &raw, &access).unwrap();
        assert_eq!(first.display_label, expected);
        assert_eq!(h.choose(&child, &raw, &access).unwrap(), first);
        let labels = read_descriptions(path).unwrap();
        assert_eq!(labels[&child].owner_label.as_ref(), Some(&expected));
        assert!(!ingest_blocked(path, &child).unwrap());
        assert_eq!(h.rows(), 1);
    }
}

#[test]
fn invalid_label_refuses_before_preparation_or_succession() {
    let h = Home::new();
    let path = h.journal.path();
    let live = Registry::default();
    let v = h.view();
    let child = h.run(Some(&v)).unwrap().response.cid;
    AuthorizationLedger::new(path)
        .update_label(&h.issuer, "bad\nlabel")
        .unwrap();
    let raw = body(Choice::SameDevice, FIRST, None);
    let access = h.access(&v, &live, false);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        503
    );
    assert!(read_migration_records(path).unwrap().decisions.is_empty());
    assert!(access.drain.borrow().is_none());
    assert_eq!(h.rows(), 2);
    h.assert_edge(&child, true);
}

#[test]
fn preupgrade_completed_choice_replays_without_inventing_a_retirement() {
    let h = Home::new();
    let path = h.journal.path();
    let child = h.run(None).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    let response = decide(path, &child, &raw, &mut direct_boundary).unwrap();
    assert_eq!(
        record_push_result(path, &child, FIRST, true).unwrap(),
        response
    );
    let file = path
        .join("link")
        .join(RECORD_DIR)
        .join(DECISION_DIR)
        .join(format!("{FIRST}.json"));
    let before = fs::read(&file).unwrap();
    let live = Registry::default();
    let v = h.view();
    let access = h.access(&v, &live, false);
    assert_eq!(h.choose(&child, &raw, &access).unwrap(), response);
    assert_eq!(fs::read(file).unwrap(), before);
    assert!(access.drain.borrow().is_some());
    assert_eq!(h.rows(), 1);
    assert_eq!(h.remove_set(&h.issuer), [dig(&h.issuer)].into());
}

#[test]
fn legacy_invalid_label_cannot_fence_ingest_after_target_enforcement() {
    let h = Home::new();
    let path = h.journal.path();
    let live = Registry::default();
    let child = h.run(None).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    AuthorizationLedger::new(path)
        .update_label(&h.issuer, "bad\nlabel")
        .unwrap();
    assert_eq!(
        decide(path, &child, &raw, &mut direct_boundary)
            .unwrap_err()
            .status_code(),
        503
    );
    for cid in [&h.issuer, &child] {
        assert!(ingest_blocked(path, cid).unwrap());
    }
    h.enforce(&h.issuer);
    let view = h.view();
    let access = h.access(&view, &live, false);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        403
    );
    assert!(read_migration_records(path).unwrap().decisions.is_empty());
    assert!(access.drain.borrow().is_none());
    for cid in [&h.issuer, &child] {
        assert!(!ingest_blocked(path, cid).unwrap());
        migration_state(path, cid).unwrap();
    }
    assert_eq!(h.rows(), 2);
}

fn remove(access: &ChoiceAccess<'_>, path: &Path, id: &str) -> Result<bool, MigrationError> {
    access
        .revoke(path, RemovalCaller::Local, id, false, |_| Ok(()))?
        .finish(|_, _, _, _| panic!("unexpected transfer"), |_| Ok(()))
}

#[test]
fn removing_either_participant_releases_a_losing_replacement_intent() {
    for chooser_gone in [true, false] {
        let h = Home::new();
        let v = h.view();
        let live = Registry::default();
        let access = h.access(&v, &live, false);
        let child = h.run(Some(&v)).unwrap().response.cid;
        let root = h.target.root();
        let path = root.canonical_path();
        let mut ledger = AuthorizationLedger::new(path);
        let mut independent = ledger.get(&h.issuer).unwrap();
        independent.fingerprint = OTHER.into();
        ledger.add(independent).unwrap();
        fail(Event::Barrier);
        let raw = body(Choice::ReplaceDevice, FIRST, Some(OTHER));
        assert_eq!(
            h.choose(&child, &raw, &access).unwrap_err().status_code(),
            503
        );
        assert!(ingest_blocked(path, OTHER).unwrap());
        let (gone, kept) = if chooser_gone {
            (child.as_str(), OTHER)
        } else {
            (OTHER, child.as_str())
        };
        h.migrating(92, gone);
        for _ in 0..2 {
            fail(Event::Discard);
            assert_eq!(remove(&access, path, gone).unwrap_err().status_code(), 503);
        }
        assert!(!remove(&access, path, gone).unwrap());
        let next = h.view();
        assert!(!ingest_blocked(path, kept).unwrap());
        assert!(AuthorizationLedger::new(path).get(kept).is_some());
        h.choose(
            kept,
            &body(Choice::NewDevice, SECOND, None),
            &h.access(&next, &live, false),
        )
        .unwrap();
        assert!(
            read_migration_records(path)
                .unwrap()
                .decisions
                .iter()
                .all(|d| d.decision_id != FIRST)
        );
    }
}

#[test]
fn revocation_finishes_a_committed_successor_without_its_chooser() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let access = h.access(&v, &live, false);
    let child = h.run(Some(&v)).unwrap().response.cid;
    h.migrating(93, &child);
    let root = h.target.root();
    let path = root.canonical_path();
    let raw = body(Choice::SameDevice, FIRST, None);
    h.choose(&child, &raw, &access).unwrap();
    let mut cleaned = Vec::new();
    let gone = access
        .revoke(path, RemovalCaller::Local, &child, false, |_| Ok(()))
        .unwrap();
    assert!(
        gone.finish(
            |_, _, _, _| panic!("already published"),
            |cid| {
                cleaned.push(cid.to_owned());
                Ok(())
            }
        )
        .unwrap()
    );
    assert_eq!(cleaned, [child.clone(), h.issuer.clone()]);
    assert_eq!(h.rows(), 0);
    let next = h.view();
    assert!(!remove(&h.access(&next, &live, false), path, &child).unwrap());
    assert!(
        read_migration_records(path).unwrap().decisions[0].checkpoint
            == DecisionCheckpoint::Complete
    );
    h.files
        .with_lock(|s| {
            publication::inspect_legacy(s, &next, 3, |home| {
                assert!(home.removed(dig(&child)));
                assert!(!home.removed(dig(&h.issuer)));
            })
        })
        .unwrap()
        .unwrap();
}

#[test]
fn authorized_removal_retries_after_ledger_deletion_and_never_reissues_a_child() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let root = h.target.root();
    let path = root.canonical_path();
    fail(Event::BeforeAdd);
    assert!(h.run(Some(&v)).is_err());
    let child = h.stored().issued_cid.unwrap();
    h.migrating(94, &child);
    h.migrating(95, &h.issuer);
    let access = h.access(&v, &live, false);
    assert!(!remove(&access, path, &child).unwrap());
    assert_eq!(h.run(Some(&v)).unwrap_err().status_code(), 403);
    assert_eq!(h.rows(), 1);
    let file = path.join("link/devices.json");
    fs::write(&file, b"{").unwrap();
    assert_eq!(
        remove(&access, path, &h.issuer).unwrap_err().status_code(),
        503
    );
    assert_eq!(h.rows(), 0);
    fs::write(&file, b"{}").unwrap();
    let next = h.view();
    assert!(!remove(&h.access(&next, &live, false), path, &h.issuer).unwrap());
    assert_eq!(h.rows(), 0);
}

#[test]
fn removal_retries_predecessor_metadata_after_a_failed_choice_cleanup() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let access = h.access(&v, &live, false);
    let child = h.run(Some(&v)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    let file = path.join("link/devices.json");
    let keep = {
        let ledger = authorization_path(path);
        let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&ledger).unwrap()).unwrap();
        let current = rows
            .iter_mut()
            .find(|row| row["fingerprint"] == child)
            .unwrap();
        current["future"] = json!({"nested":["preserved"]});
        let keep = serde_json::to_string(current).unwrap();
        fs::write(ledger, serde_json::to_vec(&rows).unwrap()).unwrap();
        keep
    };
    fs::write(&file, b"{").unwrap();
    let result = h.choose(&child, &body(Choice::SameDevice, FIRST, None), &access);
    {
        assert_eq!(result.unwrap_err().status_code(), 503);
        assert!(
            fs::read_to_string(authorization_path(path))
                .unwrap()
                .contains(&keep)
        );
    }
    assert_eq!(h.rows(), 1);
    assert!(
        read_migration_records(path).unwrap().decisions[0].checkpoint
            == DecisionCheckpoint::Prepared
    );
    assert_eq!(fs::read(&file).unwrap(), b"{");
    let row = json!({"last_seen_at":"2026-09-06T15:17:10Z"});
    let saved = json!({(h.issuer.clone()):row,(child.clone()):row,(OTHER):row});
    fs::write(&file, serde_json::to_vec(&saved).unwrap()).unwrap();
    h.choose(&child, &body(Choice::SameDevice, FIRST, None), &access)
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap(),
        json!({(child.clone()):row,(OTHER):row})
    );
    assert!(!can_promote(&h.target, dig(&child)));
    record_push_result_checked(path, &child, FIRST, true, Some(&access)).unwrap();
    assert!(can_promote(&h.target, dig(&child)));
    assert!(remove(&access, path, &child).unwrap());
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap(),
        json!({(OTHER):row})
    );
}

#[cfg(all(unix, feature = "test-hooks"))]
#[test]
fn ledger_directory_failure_after_revoke_requires_retry_and_keeps_unrelated_bytes() {
    use solstone_core_journal_io::{
        BoundPublicationPrimitive::ParentSync, run_with_bound_publication_faults,
    };
    let h = Home::new();
    let root = h.target.root();
    let path = root.canonical_path();
    let live = Registry::default();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let child = h.run(Some(&view)).unwrap().response.cid;
    let mut ledger = AuthorizationLedger::new(path);
    let mut third = ledger.get(&h.issuer).unwrap();
    third.fingerprint = OTHER.into();
    ledger.add(third).unwrap();
    let ledger_file = authorization_path(path);
    let mut rows: Vec<Value> = serde_json::from_slice(&fs::read(&ledger_file).unwrap()).unwrap();
    let third = rows.iter_mut().find(|v| v["fingerprint"] == OTHER).unwrap();
    third["future"] = json!({"nested":["preserved"]});
    let third = serde_json::to_string(third).unwrap();
    rows.push(json!({"kind":"future","opaque":45}));
    fs::write(&ledger_file, serde_json::to_vec(&rows).unwrap()).unwrap();
    h.migrating(105, &h.issuer);
    // Single spl2.json write, then ledger rename.
    let (result, hits) = run_with_bound_publication_faults([(ParentSync, 2, libc::EIO)], || {
        remove(&access, path, &h.issuer)
    });
    assert_eq!(hits, 1);
    assert_eq!(result.unwrap_err().status_code(), 503);
    assert!(access.drain.borrow().is_some());
    let view = h.view();
    let access = h.access(&view, &live, false);
    let mut cleaned = Vec::new();
    let revoked = access
        .revoke(path, RemovalCaller::Local, &h.issuer, false, |_| Ok(()))
        .unwrap();
    assert!(
        !revoked
            .finish(
                |_, _, _, _| panic!("unexpected takeover"),
                |id| {
                    cleaned.push(id.to_string());
                    Ok(())
                }
            )
            .unwrap()
    );
    assert_eq!(cleaned, vec![h.issuer.clone()]);
    let kept = fs::read_to_string(ledger_file).unwrap();
    assert!(kept.contains(&child));
    assert!(kept.contains(&third));
    let rows: Vec<Value> = serde_json::from_str(&kept).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2]["opaque"], 45);
    assert_eq!(h.run(Some(&view)).unwrap_err().status_code(), 403);
}

#[test]
fn linked_removal_cannot_retire_a_keyed_descendant_but_owner_can() {
    let h = Home::new();
    let root = h.target.root();
    let path = root.canonical_path();
    let live = Registry::default();
    let view = h.view();
    let child = h.run(Some(&view)).unwrap().response.cid;
    h.enforce(&child);
    let access = h.access(&view, &live, false);
    let refused = access.revoke(
        path,
        RemovalCaller::Linked(&h.issuer),
        &child,
        false,
        |_| Ok(()),
    );
    assert_eq!(refused.err().unwrap().status_code(), 403);
    assert_eq!(h.rows(), 2);
    assert!(access.drain.borrow().is_none());
    assert!(remove(&access, path, &child).unwrap());
    assert_eq!(h.rows(), 1);
    assert!(remove(&access, path, &h.issuer).unwrap());
    assert_eq!(h.rows(), 0);
}

#[test]
fn stale_ledger_or_rejected_selection_never_begins_removal() {
    let h = Home::new();
    let root = h.target.root();
    let path = root.canonical_path();
    let live = Registry::default();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let reject = MigrationError::new(Code::MigrationForbidden);
    let result = access.revoke(path, RemovalCaller::Local, &h.issuer, true, |_| Err(reject));
    assert_eq!(result.err().unwrap(), reject);
    let file = authorization_path(path);
    let original = fs::read(&file).unwrap();
    let result = access.revoke(path, RemovalCaller::Local, &h.issuer, true, |_| {
        fs::write(&file, b"[]").unwrap();
        Ok(())
    });
    assert_eq!(result.err().unwrap().status_code(), 503);
    assert!(access.drain.borrow().is_none());
    fs::write(&file, original).unwrap();
    assert!(h.run(Some(&view)).unwrap().created);
}

#[test]
fn missing_committed_choice_blocks_success_until_the_winning_plan_returns() {
    let h = Home::new();
    let root = h.target.root();
    let path = root.canonical_path();
    let live = Registry::default();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let child = h.run(Some(&view)).unwrap().response.cid;
    let mut ledger = AuthorizationLedger::new(path);
    let mut independent = ledger.get(&h.issuer).unwrap();
    independent.fingerprint = OTHER.into();
    ledger.add(independent).unwrap();
    let raw = body(Choice::SameDevice, FIRST, None);
    fail(Event::Streams);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        503
    );
    let file = path
        .join("link")
        .join(RECORD_DIR)
        .join(DECISION_DIR)
        .join(format!("{FIRST}.json"));
    let exact = fs::read(&file).unwrap();
    let mut wrong: DecisionRecord = serde_json::from_slice(&exact).unwrap();
    wrong.replaced_cid = Some(OTHER.into());
    wrong.response.as_mut().unwrap().replaced_cid = Some(OTHER.into());
    wrong.response.as_mut().unwrap().previous_cid = Some(OTHER.into());
    write_decision(path, &wrong).unwrap();
    let preserved = fs::read(&file).unwrap();
    assert_eq!(remove(&access, path, OTHER).unwrap_err().status_code(), 503);
    assert_eq!(fs::read(&file).unwrap(), preserved);
    assert_eq!(h.rows(), 2);
    assert_eq!(
        h.choose(&child, &raw, &access).unwrap_err().status_code(),
        503
    );
    assert_eq!(fs::read(&file).unwrap(), preserved);
    h.migrating(104, &child);
    let mut inconsistent: DecisionRecord = serde_json::from_slice(&exact).unwrap();
    inconsistent.response.as_mut().unwrap().replaced_cid = Some(OTHER.into());
    write_decision(path, &inconsistent).unwrap();
    assert_eq!(
        remove(&access, path, &child).unwrap_err().status_code(),
        503
    );
    let mut wrong: DecisionRecord = serde_json::from_slice(&exact).unwrap();
    wrong.replaced_cid = Some(OTHER.into());
    write_decision(path, &wrong).unwrap();
    let preserved = fs::read(&file).unwrap();
    assert_eq!(
        remove(&access, path, &child).unwrap_err().status_code(),
        503
    );
    assert_eq!(fs::read(&file).unwrap(), preserved);
    wrong.response.as_mut().unwrap().replaced_cid = Some(OTHER.into());
    wrong.response.as_mut().unwrap().previous_cid = Some(OTHER.into());
    write_decision(path, &wrong).unwrap();
    let preserved = fs::read(&file).unwrap();
    assert_eq!(
        remove(&access, path, &child).unwrap_err().status_code(),
        503
    );
    assert_eq!(fs::read(&file).unwrap(), preserved);
    fs::write(&file, exact).unwrap();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let mut published = false;
    let revoked = access
        .revoke(path, RemovalCaller::Local, &child, false, |_| Ok(()))
        .unwrap();
    assert!(
        !revoked
            .finish(
                |_, _, stored, resume| resume(&mut |plan| {
                    assert_eq!(plan, stored);
                    published = true;
                    Ok(())
                }),
                |_| Ok(())
            )
            .unwrap()
    );
    assert!(!published);
    assert!(read_migration_records(path).unwrap().decisions.is_empty());
    assert_eq!(h.rows(), 1);
}

#[test]
fn preupgrade_push_retry_after_chooser_removal_never_invents_succession() {
    for awaiting in [false, true] {
        let h = Home::new();
        let root = h.target.root();
        let path = root.canonical_path();
        let child = h.run(None).unwrap().response.cid;
        let raw = body(Choice::SameDevice, FIRST, None);
        let original = decide(path, &child, &raw, &mut direct_boundary).unwrap();
        if awaiting {
            assert!(record_push_result(path, &child, FIRST, false).is_err());
        }
        let live = Registry::default();
        h.migrating(96, &child);
        let view = h.view();
        let access = h.access(&view, &live, false);
        let file = path.join("link/devices.json");
        let row = json!({"last_seen_at":"2026-09-06T15:17:10Z"});
        let saved = json!({(h.issuer.clone()):row,(OTHER):row});
        fs::write(&file, serde_json::to_vec(&saved).unwrap()).unwrap();
        let break_activity = file.clone();
        on(Event::Ledger, move || {
            fs::write(break_activity, b"{").unwrap();
            Ok(())
        });
        assert_eq!(
            remove(&access, path, &child).unwrap_err().status_code(),
            503
        );
        assert_eq!(h.rows(), 0);
        assert_ne!(
            read_migration_records(path).unwrap().decisions[0].checkpoint,
            DecisionCheckpoint::Complete
        );
        fs::write(&file, serde_json::to_vec(&saved).unwrap()).unwrap();
        let mut cleaned = Vec::new();
        let revoked = access
            .revoke(path, RemovalCaller::Local, &child, false, |_| Ok(()))
            .unwrap();
        assert!(
            !revoked
                .finish(
                    |_, _, _, _| panic!("legacy continuity already complete"),
                    |id| {
                        cleaned.push(id.to_string());
                        Ok(())
                    }
                )
                .unwrap()
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(file).unwrap()).unwrap(),
            json!({(OTHER):row})
        );
        assert_eq!(cleaned, [child.clone(), h.issuer.clone()]);
        let records = read_migration_records(path).unwrap();
        assert_eq!(
            records.decisions[0].checkpoint,
            DecisionCheckpoint::Complete
        );
        assert_eq!(decision_response(&records.decisions[0]).unwrap(), original);
        assert_eq!(h.rows(), 0);
        assert_eq!(h.remove_set(&h.issuer), [dig(&h.issuer)].into());
    }
}

#[cfg(unix)]
#[test]
fn dangling_activity_metadata_requires_repair_after_revocation() {
    let h = Home::new();
    let root = h.target.root();
    let path = root.canonical_path();
    let live = Registry::default();
    h.migrating(97, &h.issuer);
    let view = h.view();
    let access = h.access(&view, &live, false);
    let file = path.join("link/devices.json");
    std::os::unix::fs::symlink("missing", &file).unwrap();
    assert_eq!(
        remove(&access, path, &h.issuer).unwrap_err().status_code(),
        503
    );
    assert_eq!(h.rows(), 0);
    fs::remove_file(file).unwrap();
    assert!(!remove(&access, path, &h.issuer).unwrap());
    assert_eq!(h.rows(), 0);
}

fn reopen(h: &Home) -> Result<ProofView, MigrationError> {
    reopen_at(h, &h.files, &mut "")
}

fn reopen_at(
    h: &Home,
    files: &HomeFiles,
    step: &mut &'static str,
) -> Result<ProofView, MigrationError> {
    recover_retirements(
        files,
        &h.target,
        &|| true,
        |_, _, stored, resume| {
            resume(&mut |plan| {
                assert_eq!(stored, plan);
                Ok(())
            })
        },
        |_| Ok(()),
        step,
    )
}

#[test]
fn reopen_releases_only_interrupted_intents_with_removed_participants() {
    for gone in [true, false] {
        let h = Home::new();
        let v = h.view();
        let live = Registry::default();
        let child = h.run(Some(&v)).unwrap().response.cid;
        let root = h.target.root();
        let path = root.canonical_path();
        let mut ledger = AuthorizationLedger::new(path);
        let mut other = ledger.get(&h.issuer).unwrap();
        other.fingerprint = OTHER.into();
        ledger.add(other).unwrap();
        fail(Event::Barrier);
        assert!(
            h.choose(
                &child,
                &body(Choice::ReplaceDevice, FIRST, Some(OTHER)),
                &h.access(&v, &live, false)
            )
            .is_err()
        );
        let mut unrelated = ledger.get(&h.issuer).unwrap();
        unrelated.fingerprint = format!("sha256:{}", "da".repeat(32));
        let gone_id = unrelated.fingerprint.clone();
        ledger.add(unrelated).unwrap();
        h.migrating(98, &gone_id);
        h.remove_set(&gone_id);
        let pending = read_migration_records(path).unwrap().decisions[0]
            .continuity_plan
            .clone();
        reopen(&h).unwrap();
        assert!(ledger.get(&gone_id).is_none());
        assert_eq!(
            read_migration_records(path).unwrap().decisions[0].continuity_plan,
            pending
        );
        assert!(ingest_blocked(path, OTHER).unwrap());
        assert!(ingest_blocked(path, &child).unwrap());
        let (removed, survivor) = if gone {
            (OTHER, child.as_str())
        } else {
            (child.as_str(), OTHER)
        };
        h.migrating(99, removed);
        h.remove_set(removed);
        let view = reopen(&h).unwrap();
        assert!(!ingest_blocked(path, survivor).unwrap());
        assert!(ledger.get(survivor).is_some());
        h.choose(
            survivor,
            &body(Choice::NewDevice, SECOND, None),
            &h.access(&view, &live, false),
        )
        .unwrap();
    }
}

#[test]
fn startup_rejects_unknown_bindings_and_failed_final_checks() {
    let h = Home::new();
    let other = Home::new();
    let path = h.target.root();
    let journal = path.canonical_path();
    let ledger = authorization_path(journal);
    let bytes = fs::read(&ledger).unwrap();
    let row = String::from_utf8(bytes.clone()).unwrap();
    let row = row.trim().trim_start_matches('[').trim_end_matches(']');
    for bad in [
        b"{".to_vec(),
        b"{}".to_vec(),
        format!("[{row},{row}]").into_bytes(),
        format!("[{row},{{}}]").into_bytes(),
    ] {
        fs::write(&ledger, &bad).unwrap();
        assert!(reopen(&h).is_err());
        assert_eq!(fs::read(&ledger).unwrap(), bad);
    }
    // Rows that all carry another id open the door but never become this
    // journal's own.
    let moved = fs::read(authorization_path(other.journal.path())).unwrap();
    fs::write(&ledger, &moved).unwrap();
    reopen(&h).unwrap();
    assert_eq!(fs::read(&ledger).unwrap(), moved);
    let guard = h
        .files
        .admission_ledger(begin_target_use(h.journal.path()).unwrap())
        .unwrap();
    assert!(!guard.permits(dig(&other.issuer)).unwrap());
    assert!(!guard.permits_legacy(dig(&h.issuer)).unwrap());
    drop(guard);
    fs::write(&ledger, &bytes).unwrap();
    let never = |_: &str| panic!("unexpected cleanup");
    assert!(
        recover_retirements(
            &h.files,
            &h.target,
            &|| false,
            |_, _, _, _| panic!(),
            never,
            &mut ""
        )
        .is_err()
    );
    assert!(
        recover_retirements(
            &other.files,
            &h.target,
            &|| true,
            |_, _, _, _| panic!(),
            never,
            &mut ""
        )
        .is_err()
    );
    reopen(&h).unwrap();
    h.migrating(100, &h.issuer);
    h.remove_set(&h.issuer);
    assert!(
        recover_retirements(
            &h.files,
            &h.target,
            &|| true,
            |_, _, _, _| panic!(),
            |_| {
                drop(h.view());
                Ok(())
            },
            &mut ""
        )
        .is_err()
    );
    reopen(&h).unwrap();
    let state = journal.join("link/spl2.json");
    let before = fs::read(&state).unwrap();
    fs::write(&state, b"corrupt").unwrap();
    assert!(reopen(&h).is_err());
    assert_eq!(fs::read(&state).unwrap(), b"corrupt");
    fs::remove_file(&state).unwrap();
    // Absent state file reopens cleanly (point-in-time restore of a pre-SPL/2 snapshot).
    reopen(&h).unwrap();
    assert!(state.exists());
    assert_ne!(fs::read(&state).unwrap(), before);
}

#[test]
fn startup_accepts_valid_rows_beside_ones_from_an_earlier_journal_id() {
    for earlier in ["00000000-0000-4000-8000-000000000001", "", "earlier"] {
        for restarted in [false, true] {
            let h = Home::new();
            let root = h.target.root();
            let journal = root.canonical_path();
            let state = journal.join("link/spl2.json");
            if !restarted {
                fs::remove_file(&state).unwrap();
            }
            let mut ledger = AuthorizationLedger::new(journal);
            let mut old = ledger.get(&h.issuer).unwrap();
            old.fingerprint = OTHER.into();
            old.instance_id = earlier.into();
            ledger.add(old).unwrap();
            let before = fs::read(authorization_path(journal)).unwrap();

            let view = reopen(&h).unwrap();
            assert!(state.exists());
            assert_eq!(fs::read(authorization_path(journal)).unwrap(), before);
            let guard = h
                .files
                .admission_ledger(begin_target_use(h.journal.path()).unwrap())
                .unwrap();
            assert!(guard.permits(dig(&h.issuer)).unwrap());
            assert!(!guard.permits(dig(OTHER)).unwrap());
            drop(guard);

            let live = Registry::default();
            let access = h.access(&view, &live, false);
            let raw = body(Choice::NewDevice, FIRST, None);
            assert_eq!(
                h.choose(OTHER, &raw, &access).unwrap_err().status_code(),
                503
            );
            let child = h.run(Some(&view)).unwrap().response.cid;
            assert_eq!(ledger.get(OTHER).unwrap().instance_id, earlier);
            assert!(remove(&access, journal, OTHER).unwrap());
            assert!(ledger.get(OTHER).is_none());
            assert!(ledger.get(&h.issuer).is_some() && ledger.get(&child).is_some());
        }
    }
}

#[test]
fn a_row_from_an_earlier_journal_id_never_blocks_another_devices_choice() {
    let h = Home::new();
    let root = h.target.root();
    let journal = root.canonical_path();
    let mut ledger = AuthorizationLedger::new(journal);
    let mut old = ledger.get(&h.issuer).unwrap();
    old.fingerprint = OTHER.into();
    old.instance_id = "00000000-0000-4000-8000-000000000001".into();
    ledger.add(old).unwrap();

    let view = h.view();
    let child = h.run(Some(&view)).unwrap().response.cid;
    let live = Registry::default();
    let access = h.access(&view, &live, false);
    // It cannot be taken over, and refusing that leaves nothing pending.
    let replace = body(Choice::ReplaceDevice, FIRST, Some(OTHER));
    assert_eq!(
        h.choose(&child, &replace, &access)
            .unwrap_err()
            .status_code(),
        503
    );
    assert!(
        read_migration_records(journal)
            .unwrap()
            .decisions
            .is_empty()
    );
    assert!(!ingest_blocked(journal, &child).unwrap());
    assert!(!ingest_blocked(journal, OTHER).unwrap());
    h.choose(&child, &body(Choice::SameDevice, SECOND, None), &access)
        .unwrap();
    assert!(ledger.get(&h.issuer).is_none());
    assert!(ledger.get(OTHER).is_some());
    assert!(remove(&access, journal, &child).unwrap());
    assert_eq!(h.rows(), 1);
}

#[cfg(unix)]
#[test]
fn a_drive_that_stores_no_modes_opens_on_first_start_and_restart() {
    use crate::generations::FIXED_MODES;
    let h = Home::new();
    let root = h.target.root();
    let journal = root.canonical_path();
    let id = crate::committed::load_committed_identity(journal)
        .unwrap()
        .instance_id()
        .replace('-', "");
    let jid = std::array::from_fn(|i| u8::from_str_radix(&id[2 * i..2 * i + 2], 16).unwrap());
    let link = journal.join("link");
    let state = link.join("spl2.json");
    let mode = |path: &std::path::Path, mode| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    for (folders, files) in [(0o755, 0o755), (0o777, 0o777), (0o700, 0o700)] {
        if state.exists() {
            fs::remove_file(&state).unwrap();
        }
        for restarted in [false, true] {
            assert_eq!(state.exists(), restarted);
            // What such a drive shows, whatever mode was asked for.
            for path in [journal, &link] {
                mode(path, folders);
            }
            for name in ["authorized_clients.json", "spl2.json"] {
                if link.join(name).exists() {
                    mode(&link.join(name), files);
                }
            }
            FIXED_MODES.set(true);
            let home = HomeFiles::open(journal, jid).unwrap();
            reopen_at(&h, &home, &mut "").unwrap();
            let guard = home
                .admission_ledger(begin_target_use(journal).unwrap())
                .unwrap();
            assert!(guard.permits(dig(&h.issuer)).unwrap());
            assert!(!guard.permits(dig(OTHER)).unwrap());
            FIXED_MODES.set(false);
        }
    }

    // A drive that stores modes is asked, and then held to private ones.
    for path in [journal, &link] {
        mode(path, 0o700);
    }
    let ledger = link.join("authorized_clients.json");
    let before = fs::read_dir(&link).unwrap().count();
    mode(&state, 0o644);
    mode(&ledger, 0o600);
    let home = HomeFiles::open(journal, jid).unwrap();
    let mut step = "";
    assert!(reopen_at(&h, &home, &mut step).is_err());
    assert_eq!(step, "device key record");
    assert_eq!(
        fs::metadata(&state).unwrap().permissions().mode() & 0o777,
        0o644
    );
    mode(&state, 0o600);
    reopen_at(&h, &home, &mut step).unwrap();
    mode(&ledger, 0o644);
    let guard = home
        .admission_ledger(begin_target_use(journal).unwrap())
        .unwrap();
    assert!(guard.permits(dig(&h.issuer)).is_err());
    drop(guard);
    assert_eq!(fs::read_dir(&link).unwrap().count(), before);
    mode(journal, 0o770);
    assert!(HomeFiles::open(journal, jid).is_err());
}

#[test]
fn each_startup_refusal_names_what_was_being_checked() {
    let h = Home::new();
    let root = h.target.root();
    let link = root.canonical_path().join("link");
    let operations = link.join("device-migrations/operations");
    h.run(Some(&h.view())).unwrap();
    for (path, step) in [
        (link.join("spl2.json"), "device key record"),
        (link.join("authorized_clients.json"), "paired devices file"),
        (operations.join("notes.txt"), "unfinished device changes"),
    ] {
        let before = fs::read(&path).ok();
        fs::write(&path, b"{").unwrap();
        let mut named = "";
        assert!(reopen_at(&h, &h.files, &mut named).is_err());
        assert_eq!(named, step);
        match before {
            Some(bytes) => fs::write(&path, bytes).unwrap(),
            None => fs::remove_file(&path).unwrap(),
        }
    }
    reopen(&h).unwrap();
}

#[test]
fn restart_keeps_pre_upgrade_retirements_separate_and_never_rebuilds_a_chain() {
    for installed in [true, false] {
        let h = Home::new();
        let v = h.view();
        let live = Registry::default();
        let access = h.access(&v, &live, false);
        let root = h.target.root();
        let journal = root.canonical_path();
        let child = h.run(installed.then_some(&v)).unwrap().response.cid;
        let mut ledger = AuthorizationLedger::new(journal);
        let mut other = ledger.get(&h.issuer).unwrap();
        other.fingerprint = OTHER.into();
        ledger.add(other).unwrap();
        for (cid, raw) in [
            (child.as_str(), body(Choice::SameDevice, FIRST, None)),
            (OTHER, body(Choice::ReplaceDevice, SECOND, Some(&child))),
        ] {
            decide_checked(
                journal,
                cid,
                &raw,
                &mut direct_boundary,
                installed.then_some(&access),
            )
            .unwrap();
            let req: DecisionRequest = serde_json::from_slice(&raw).unwrap();
            record_push_result(journal, cid, &req.operation_id, true).unwrap();
        }
        let next = reopen(&h).unwrap();
        assert!(ledger.get(&child).is_none());
        assert!(ledger.get(&h.issuer).is_none());
        assert!(ledger.get(OTHER).is_some());
        assert_eq!(h.rows(), 1);
        h.files
            .with_lock(|s| {
                publication::inspect_legacy(s, &next, 15, |home| {
                    assert!(home.permits_legacy(dig(OTHER)));
                })
            })
            .unwrap()
            .unwrap();
        assert!(
            read_migration_records(journal)
                .unwrap()
                .decisions
                .iter()
                .all(|d| d.checkpoint == DecisionCheckpoint::Complete)
        );
    }
}

#[test]
fn offline_cleanup_stops_before_another_device_after_losing_authority() {
    let h = Home::new();
    let child = h.run(Some(&h.view())).unwrap().response.cid;
    h.migrating(101, &h.issuer);
    h.migrating(102, &child);
    let mut expected = h.remove_set(&h.issuer);
    expected.extend(h.remove_set(&child));
    assert!(expected.contains(&dig(&child)));
    assert_eq!(expected.len(), 2);
    let active = std::cell::Cell::new(true);
    let mut cleaned = Vec::new();
    let attempt = recover_retirements(
        &h.files,
        &h.target,
        &|| active.get(),
        |_, _, _, _| panic!(),
        |cid| {
            cleaned.push(dig(cid));
            active.set(false);
            Ok(())
        },
        &mut "",
    );
    assert!(attempt.is_err());
    assert_eq!(cleaned.len(), 1);
    cleaned.clear();
    recover_retirements(
        &h.files,
        &h.target,
        &|| true,
        |_, _, _, _| panic!(),
        |cid| {
            cleaned.push(dig(cid));
            Ok(())
        },
        &mut "",
    )
    .unwrap();
    assert_eq!(
        cleaned
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
}

#[test]
fn offline_cleanup_never_creates_a_sidecar_in_a_replacement_link() {
    let h = Home::new();
    h.migrating(103, &h.issuer);
    h.remove_set(&h.issuer);
    let root = h.target.root();
    let dir = root.canonical_path().join("link");
    let saved = root.canonical_path().join("saved-link");
    let attempt = recover_retirements(
        &h.files,
        &h.target,
        &|| true,
        |_, _, _, _| panic!(),
        |_| {
            fs::rename(&dir, &saved).unwrap();
            fs::create_dir(&dir).unwrap();
            Ok(())
        },
        &mut "",
    );
    assert!(attempt.is_err());
    assert!(saved.exists());
    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    fs::remove_dir(&dir).unwrap();
    fs::rename(saved, dir).unwrap();
    reopen(&h).unwrap();
}

#[cfg(windows)]
#[test]
fn windows_decision_case_does_not_change_a_prior_choice() {
    let h = Home::new();
    let live = Registry::default();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let child = h.run(Some(&view)).unwrap().response.cid;
    let raw = body(Choice::NewDevice, FIRST, None);
    let expected = h.choose(&child, &raw, &access).unwrap();
    assert_eq!(
        h.choose(
            &child,
            &body(
                Choice::ReplaceDevice,
                &FIRST.to_ascii_uppercase(),
                Some(&h.issuer)
            ),
            &access
        )
        .unwrap_err()
        .reason,
        Code::MigrationOperationConflict
    );
    assert_eq!(h.choose(&child, &raw, &access).unwrap(), expected);
    assert_eq!(h.rows(), 2);
}

#[cfg(windows)]
#[test]
fn windows_moved_predecessor_loses_only_its_own_pending_choice() {
    use spl_core::movement::MoveRequest;
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    let mut ledger = AuthorizationLedger::new(path);
    for cid in [OLD, OTHER] {
        let mut row = ledger.get(&h.issuer).unwrap();
        row.fingerprint = cid.into();
        ledger.add(row).unwrap();
    }
    let access = h.access(&v, &live, false);
    for (caller, bytes) in [
        (child.as_str(), body(Choice::SameDevice, FIRST, None)),
        (OTHER, body(Choice::ReplaceDevice, SECOND, Some(OLD))),
    ] {
        fail(Event::Barrier);
        assert_eq!(
            h.choose(caller, &bytes, &access).unwrap_err().status_code(),
            503
        );
        assert!(ingest_blocked(path, caller).unwrap());
    }
    h.enforce(&h.issuer);
    let pem = csr().1;
    let leaf = sign_csr(&generate_ca().unwrap(), &pem, "Phone").unwrap();
    let leaf = parse_x509_pem(leaf.pem().as_bytes()).unwrap().1.contents;
    let der = parse_x509_pem(pem.as_bytes()).unwrap().1.contents;
    let wire = MoveRequest::encode(&[14; 16], &[47; 32], &der).unwrap();
    let request = MoveRequest::decode(&wire).unwrap();
    h.files
        .with_lock(|store| {
            publication::stage_move(store, [1; 16], request, [2; 16], [32; 32], &leaf, 12).unwrap();
            publication::promote(store, [2; 16], 13).unwrap();
        })
        .unwrap();
    reopen(&h).unwrap();
    assert!(!ingest_blocked(path, &child).unwrap());
    assert!(!ingest_blocked(path, &h.issuer).unwrap());
    assert!(ingest_blocked(path, OTHER).unwrap());
    assert!(ingest_blocked(path, OLD).unwrap());
    let kept = read_migration_records(path).unwrap().decisions;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].decision_id, SECOND);
}

#[cfg(windows)]
#[test]
fn windows_new_device_requires_the_held_ledger_even_on_replay() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let access = h.access(&v, &live, false);
    let root = h.target.root();
    let path = root.canonical_path();
    let alias = path.join("alias.json");
    let raw = body(Choice::NewDevice, FIRST, None);
    let refuse = || {
        fs::hard_link(authorization_path(path), &alias).unwrap();
        assert_eq!(
            h.choose(&child, &raw, &access).unwrap_err().status_code(),
            503
        );
        fs::remove_file(&alias).unwrap();
    };
    refuse();
    assert!(read_migration_records(path).unwrap().decisions.is_empty());
    let response = h.choose(&child, &raw, &access).unwrap();
    refuse();
    assert_eq!(h.choose(&child, &raw, &access).unwrap(), response);
}

#[cfg(windows)]
#[test]
fn windows_push_requires_the_current_service_until_completion() {
    use std::sync::atomic::AtomicBool;
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let active = Arc::new(AtomicBool::new(true));
    let current = || active.load(Ordering::Acquire);
    let mut access = h.access(&v, &live, false);
    access.link.active = &current;
    let root = h.target.root();
    let path = root.canonical_path();
    let expected = h
        .choose(&child, &body(Choice::SameDevice, FIRST, None), &access)
        .unwrap();
    let stop = active.clone();
    on(Event::Push, move || {
        stop.store(false, Ordering::Release);
        Ok(())
    });
    assert!(record_push_result_checked(path, &child, FIRST, true, Some(&access)).is_err());
    assert!(pending_push_cid_checked(path, &child, FIRST, Some(&access)).is_err());
    assert_eq!(
        read_migration_records(path).unwrap().decisions[0].checkpoint,
        DecisionCheckpoint::AuthRetired
    );
    let view = reopen(&h).unwrap();
    let fresh = h.access(&view, &live, false);
    assert_eq!(
        record_push_result_checked(path, &child, FIRST, true, Some(&fresh)).unwrap(),
        expected
    );
    assert!(record_push_result_checked(path, &child, FIRST, true, Some(&access)).is_err());
}

#[test]
fn migrating_replacement_crash_recovery_and_revoked_negative_twin() {
    for revoked in [false, true] {
        let h = Home::new();
        let view = h.view();
        let live = Registry::default();
        let child = h.run(Some(&view)).unwrap().response.cid;
        let root = h.target.root();
        let path = root.canonical_path();
        // Give the target (issuer) a pending Migrating row (floor == false).
        h.files
            .with_lock(|s| {
                publication::migrate(
                    s,
                    [7; 16],
                    dig(&h.issuer),
                    Parents {
                        dev: [8; 32],
                        mig: [9; 32],
                    },
                    10,
                )
                .unwrap();
            })
            .unwrap();
        let raw = body(Choice::ReplaceDevice, FIRST, Some(&h.issuer));
        let access = h.access(&view, &live, false);
        // Interrupt right after the Prepared decision and SPL/2 retirement before ledger removal.
        fail(Event::Streams);
        assert!(h.choose(&child, &raw, &access).is_err());
        assert_eq!(
            read_migration_records(path).unwrap().decisions[0].checkpoint,
            DecisionCheckpoint::Prepared
        );
        assert!(AuthorizationLedger::new(path).is_authorized(&h.issuer));
        if revoked {
            // Revoke the retired Migrating target and remove it from the ledger.
            h.files
                .with_lock(|s| publication::revoke(s, dig(&h.issuer), 15).unwrap())
                .unwrap();
            AuthorizationLedger::new(path).remove(&h.issuer).unwrap();
            let err = h.choose(&child, &raw, &access).unwrap_err();
            assert_eq!(err.reason, Code::MigrationForbidden);
            assert!(read_migration_records(path).unwrap().decisions.is_empty());
        } else {
            // Interrupted Migrating replacement still completes on retry.
            let resp = h.choose(&child, &raw, &access).unwrap();
            assert_eq!(resp.operation_id, FIRST);
            assert!(!AuthorizationLedger::new(path).is_authorized(&h.issuer));
        }
    }
}

#[test]
fn revoking_replaced_move_parent_strips_it_while_unrevoked_parent_stays_intact() {
    for revoke_parent in [false, true] {
        let h = Home::new();
        let view = h.view();
        drop(view);
        let parent_id = [11; 16];
        let child_id = [12; 16];
        let parent_cid = dig(&h.issuer);
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
        let csr = rcgen::CertificateParams::new(Vec::<String>::new())
            .unwrap()
            .serialize_request(&key)
            .unwrap();
        let issued = sign_csr(&generate_ca().unwrap(), &csr.pem().unwrap(), "Phone").unwrap();
        let leaf = x509_parser::pem::parse_x509_pem(issued.pem().as_bytes())
            .unwrap()
            .1
            .contents;
        let wire =
            spl_core::movement::MoveRequest::encode(&[21; 16], &[47; 32], csr.der().as_ref())
                .unwrap();
        let request = spl_core::movement::MoveRequest::decode(&wire).unwrap();
        let retired_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        h.files
            .with_lock(|s| {
                let ticket =
                    publication::issue(s, parent_id, parent_cid, retired_at - 100).unwrap();
                publication::commit(
                    s,
                    ticket,
                    Parents {
                        dev: [1; 32],
                        mig: [2; 32],
                    },
                    retired_at - 100,
                )
                .unwrap();
                publication::promote(s, parent_id, retired_at - 90).unwrap();
                publication::stage_move(
                    s,
                    parent_id,
                    request,
                    child_id,
                    [33; 32],
                    &leaf,
                    retired_at - 50,
                )
                .unwrap();
                // Promote child without calling project_successor (simulating interrupted MOVE).
                publication::promote(s, child_id, retired_at).unwrap();
            })
            .unwrap();
        if revoke_parent {
            h.files
                .with_lock(|s| publication::revoke(s, parent_cid, retired_at + 5000).unwrap())
                .unwrap();
            let state: Value =
                serde_json::from_slice(&fs::read(h.journal.path().join("link/spl2.json")).unwrap())
                    .unwrap();
            let parent_row = state[1]["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r[0] == serde_json::json!(parent_id.to_vec()))
                .unwrap();
            assert_eq!(parent_row[1]["phase"]["Retired"][0], "Revoked");
            assert_eq!(parent_row[1]["phase"]["Retired"][1], retired_at);
        }
        reopen(&h).unwrap();
        assert_eq!(
            AuthorizationLedger::new(h.journal.path()).is_authorized(&h.issuer),
            !revoke_parent
        );
    }
}

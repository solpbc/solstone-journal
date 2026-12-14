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
            .with_lock(false, |store| {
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
    fn remove_set(&self, cid: &str) -> std::collections::BTreeSet<[u8; 32]> {
        self.files
            .with_lock(false, |store| publication::revoke(store, dig(cid), 12))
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
        assert_eq!(set.contains(&dig(&child)), same);
    }
}

#[test]
fn prepared_choice_losing_to_enforcement_releases_ingest_on_retry() {
    let h = Home::new();
    let live = Registry::default();
    let v = h.view();
    let child = h.run(Some(&v)).unwrap().response.cid;
    let raw = body(Choice::SameDevice, FIRST, None);
    h.files.fail_history.store(true, Ordering::Release);
    assert_eq!(
        h.choose(&child, &raw, &h.access(&v, &live, false))
            .unwrap_err()
            .status_code(),
        503
    );
    assert!(ingest_blocked(h.journal.path(), &child).unwrap());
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
    assert!(h.remove_set(OTHER).contains(&dig(&child)));
    assert!(h.remove_set(&h.issuer).contains(&dig(&child)));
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
            403
        );
        h.files
            .with_lock(false, |s| {
                publication::inspect(s, 15, |home, _| {
                    assert!(!home.replaced_by(dig(&h.issuer), dig(&child)));
                    assert!(home.permits_legacy(dig(&h.issuer)));
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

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
    let v = h.view();
    let access = h.access(&v, &live, false);
    h.files.fail_history.store(true, Ordering::Release);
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
    std::os::unix::fs::symlink(&orphan, dir.join(".tmp_link.tmp")).unwrap();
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
    assert!(access.drain.borrow().is_none());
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

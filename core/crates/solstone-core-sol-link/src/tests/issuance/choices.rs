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
    #[cfg(unix)]
    h.files.fail_history.store(true, Ordering::Release);
    #[cfg(windows)]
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
                .with_lock(false, |s| publication::inspect_legacy(s, &v, 11, |home| {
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
            if wrong_home { 503 } else { 403 }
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
    for published in [false, true] {
        let h = Home::new();
        let v = h.view();
        let live = Registry::default();
        let access = h.access(&v, &live, false);
        let child = h.run(Some(&v)).unwrap().response.cid;
        let root = h.target.root();
        let path = root.canonical_path();
        let raw = body(Choice::SameDevice, FIRST, None);
        if published {
            h.choose(&child, &raw, &access).unwrap();
        } else {
            fail(Event::Streams);
            assert_eq!(
                h.choose(&child, &raw, &access).unwrap_err().status_code(),
                503
            );
        }
        let mut replayed = false;
        let mut cleaned = Vec::new();
        let gone = access
            .revoke(path, RemovalCaller::Local, &child, false, |_| Ok(()))
            .unwrap();
        assert!(
            gone.finish(
                |adopted, old, stored, resume| {
                    assert_eq!(adopted, child);
                    assert_eq!(old, h.issuer);
                    resume(&mut |plan| {
                        assert_eq!(plan, stored);
                        assert_eq!(plan["adopted_cid"], child);
                        replayed = true;
                        Ok(())
                    })
                },
                |cid| {
                    cleaned.push(cid.to_owned());
                    Ok(())
                }
            )
            .unwrap()
        );
        assert_eq!(replayed, !published);
        assert_eq!(cleaned, [child.clone(), h.issuer.clone()]);
        assert_eq!(h.rows(), 0);
        let next = h.view();
        assert!(!remove(&h.access(&next, &live, false), path, &child).unwrap());
        assert!(
            read_migration_records(path).unwrap().decisions[0].checkpoint
                == DecisionCheckpoint::Complete
        );
        h.files
            .with_lock(false, |s| {
                publication::inspect_legacy(s, &next, 3, |home| {
                    assert!(home.removed(dig(&child)));
                    assert!(!home.removed(dig(&h.issuer)));
                    assert!(home.replaced_by(dig(&h.issuer), dig(&child)));
                })
            })
            .unwrap()
            .unwrap();
    }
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
fn removal_keeps_independent_choice_and_reconfirms_a_visible_completion() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let access = h.access(&v, &live, false);
    let child = h.run(Some(&v)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    fail(Event::Independent);
    assert_eq!(
        h.choose(&child, &body(Choice::NewDevice, FIRST, None), &access)
            .unwrap_err()
            .status_code(),
        503
    );
    on(Event::Barrier, || {
        fail(Event::Barrier);
        Ok(())
    });
    assert_eq!(
        remove(&access, path, &child).unwrap_err().status_code(),
        503
    );
    for _ in 0..2 {
        let reopened = h.view();
        fail(Event::Barrier);
        assert_eq!(
            remove(&h.access(&reopened, &live, false), path, &child)
                .unwrap_err()
                .status_code(),
            503
        );
    }
    let reopened = h.view();
    assert!(!remove(&h.access(&reopened, &live, false), path, &child).unwrap());
    let records = read_migration_records(path).unwrap();
    assert!(records.decisions[0].checkpoint == DecisionCheckpoint::Complete);
    assert!(!h.remove_set(&h.issuer).contains(&dig(&child)));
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
    let transfers = [(dig(&h.issuer), dig(&child))].into();
    assert!(!can_promote(&h.target, dig(&child), &transfers));
    record_push_result_checked(path, &child, FIRST, true, Some(&access)).unwrap();
    assert!(can_promote(&h.target, dig(&child), &transfers));
    let file_path = path
        .join("link")
        .join(RECORD_DIR)
        .join(DECISION_DIR)
        .join(format!("{FIRST}.json"));
    let exact = fs::read(&file_path).unwrap();
    fs::remove_file(&file_path).unwrap();
    assert!(!can_promote(&h.target, dig(&child), &transfers));
    let restored: DecisionRecord = serde_json::from_slice(&exact).unwrap();
    write_decision(path, &restored).unwrap();
    assert!(can_promote(&h.target, dig(&child), &transfers));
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
    // Prepare, protected state, committed lineage, then ledger rename.
    let (result, hits) = run_with_bound_publication_faults([(ParentSync, 4, libc::EIO)], || {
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
    cleaned.sort();
    let mut expected = vec![h.issuer.clone(), child];
    expected.sort();
    assert_eq!(cleaned, expected);
    let kept = fs::read_to_string(ledger_file).unwrap();
    assert!(kept.contains(&third));
    let rows: Vec<Value> = serde_json::from_str(&kept).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["opaque"], 45);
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
        &h.issuer,
        false,
        |_| Ok(()),
    );
    assert_eq!(refused.err().unwrap().status_code(), 403);
    assert_eq!(h.rows(), 2);
    assert!(access.drain.borrow().is_none());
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
    fs::remove_file(&file).unwrap();
    assert_eq!(
        remove(&access, path, &child).unwrap_err().status_code(),
        503
    );
    assert_eq!(h.rows(), 1);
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
    assert!(published);
    assert_eq!(h.rows(), 0);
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
    recover_retirements(
        &h.files,
        &h.target,
        &|| true,
        |_, _, stored, resume| {
            resume(&mut |plan| {
                assert_eq!(stored, plan);
                Ok(())
            })
        },
        |_| Ok(()),
    )
}

#[cfg(unix)]
#[test]
fn reopen_cleans_only_the_recovered_removal_across_both_protected_survivors() {
    for survived in [true, false] {
        let h = Home::new();
        let child = h.run(Some(&h.view())).unwrap().response.cid;
        let root = h.target.root();
        let path = root.canonical_path();
        let data = path.join("link/devices.json");
        fs::write(
            &data,
            json!({(child.clone()):{"last_seen_at":"2026-08-01T00:00:00Z"}}).to_string(),
        )
        .unwrap();
        *h.files.interrupt_protected.lock().unwrap() = Some(survived);
        assert!(matches!(
            h.files
                .with_lock(false, |s| publication::revoke(s, dig(&child), 12))
                .unwrap(),
            Err(publication::Failure::Uncertain)
        ));
        if survived {
            for _ in 0..2 {
                fail(Event::Ledger);
                assert!(reopen(&h).is_err());
                assert_eq!(h.rows(), 1);
            }
        }
        for _ in 0..2 {
            let view = reopen(&h).unwrap();
            let mut ledger = AuthorizationLedger::new(path);
            assert_eq!(ledger.get(&child).is_none(), survived);
            assert!(ledger.get(&h.issuer).is_some());
            let current: Value = serde_json::from_slice(&fs::read(&data).unwrap()).unwrap();
            assert_eq!(current.get(&child).is_none(), survived);
            assert_eq!(
                h.files
                    .with_lock(false, |s| publication::inspect_legacy(
                        s,
                        &view,
                        13,
                        |home| home.permits_legacy(dig(&child))
                    ))
                    .unwrap()
                    .unwrap(),
                !survived
            );
        }
    }
}

#[test]
fn missing_or_mismatched_succession_evidence_withholds_start() {
    let h = Home::new();
    let v = h.view();
    let child = h.run(Some(&v)).unwrap().response.cid;
    fail(Event::Streams);
    let live = Registry::default();
    assert!(
        h.choose(
            &child,
            &body(Choice::SameDevice, FIRST, None),
            &h.access(&v, &live, false)
        )
        .is_err()
    );
    h.remove_set(&child);
    let root = h.target.root();
    let dir = root
        .canonical_path()
        .join("link/device-migrations/decisions");
    let path = dir.join(format!("{FIRST}.json"));
    let original = fs::read(&path).unwrap();
    let hidden = dir.with_extension("missing");
    fs::rename(&dir, &hidden).unwrap();
    assert!(reopen(&h).is_err());
    fs::rename(&hidden, &dir).unwrap();
    let mut decision: DecisionRecord = serde_json::from_slice(&original).unwrap();
    decision.replaced_cid = Some(OTHER.into());
    fs::write(&path, serde_json::to_vec(&decision).unwrap()).unwrap();
    assert!(reopen(&h).is_err());
    assert_eq!(h.rows(), 2);
    fs::write(&path, original).unwrap();
    reopen(&h).unwrap();
    assert_eq!(h.rows(), 0);
    reopen(&h).unwrap();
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
    for bad in [
        b"{".to_vec(),
        fs::read(authorization_path(other.journal.path())).unwrap(),
    ] {
        fs::write(&ledger, &bad).unwrap();
        assert!(reopen(&h).is_err());
        assert_eq!(fs::read(&ledger).unwrap(), bad);
    }
    fs::write(&ledger, &bytes).unwrap();
    let never = |_: &str| panic!("unexpected cleanup");
    assert!(
        recover_retirements(&h.files, &h.target, &|| false, |_, _, _, _| panic!(), never).is_err()
    );
    assert!(
        recover_retirements(
            &other.files,
            &h.target,
            &|| true,
            |_, _, _, _| panic!(),
            never
        )
        .is_err()
    );
    reopen(&h).unwrap();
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
            }
        )
        .is_err()
    );
    reopen(&h).unwrap();
    #[cfg(unix)]
    let keys = journal.join("link/spl2/credentials");
    #[cfg(windows)]
    let keys = fs::read_dir(h._account.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("credentials");
    fs::remove_file(&keys).unwrap();
    assert!(reopen(&h).is_err());
    assert!(!keys.exists());
}

#[test]
fn startup_replays_only_the_winning_transfer_and_checks_its_original_issuer() {
    for cut in [Event::Streams, Event::Ledger, Event::Push] {
        let h = Home::new();
        let root = h.target.root();
        let path = root.canonical_path();
        let mut ledger = AuthorizationLedger::new(path);
        let mut old = ledger.get(&h.issuer).unwrap();
        old.fingerprint = OTHER.into();
        old.device_label = "Old laptop".into();
        ledger.add(old).unwrap();
        let v = h.view();
        let live = Registry::default();
        let access = h.access(&v, &live, false);
        let child = h.run(Some(&v)).unwrap().response.cid;
        let raw = body(Choice::ReplaceDevice, FIRST, Some(OTHER));
        if cut == Event::Push {
            h.choose(&child, &raw, &access).unwrap();
            fail(cut);
            assert!(record_push_result_checked(path, &child, FIRST, true, Some(&access)).is_err());
        } else {
            fail(cut);
            assert!(h.choose(&child, &raw, &access).is_err());
        }
        let file = path.join(format!("link/device-migrations/decisions/{FIRST}.json"));
        let saved = fs::read(&file).unwrap();
        let read = || serde_json::from_slice::<DecisionRecord>(&saved).unwrap();
        for bad_op in [true, false] {
            let mut damaged = read();
            if bad_op {
                damaged.operation_id = Some(SECOND.into())
            } else {
                damaged.response.as_mut().unwrap().previous_cid = Some(OTHER.into())
            }
            fs::write(&file, serde_json::to_vec(&damaged).unwrap()).unwrap();
            assert!(reopen(&h).is_err());
        }
        fs::write(&file, saved.clone()).unwrap();
        let issued = read_migration_records(path).unwrap().operations.remove(0);
        let mut duplicate = issued.clone();
        duplicate.operation_id = SECOND.into();
        duplicate.order = 0;
        write_operation(path, &duplicate).unwrap();
        assert!(reopen(&h).is_err());
        fs::remove_file(path.join(format!("link/device-migrations/operations/{SECOND}.json")))
            .unwrap();
        let mut reserved = issued.clone();
        reserved.checkpoint = OperationCheckpoint::Reserved;
        write_operation(path, &reserved).unwrap();
        assert!(reopen(&h).is_err());
        let mut incomplete = issued.clone();
        incomplete.issued_pem = None;
        write_operation(path, &incomplete).unwrap();
        assert!(reopen(&h).is_err());
        assert_eq!(fs::read(&file).unwrap(), saved);
        write_operation(path, &issued).unwrap();
        let original = decision_response(&read()).unwrap();
        let next = reopen(&h).unwrap();
        assert_eq!(
            h.choose(&child, &raw, &h.access(&next, &live, false))
                .unwrap(),
            original
        );
        assert!(ledger.get(OTHER).is_none());
        assert!(ledger.get(&h.issuer).is_some());
        assert_eq!(
            current_display_label(
                &ledger.get(&child).unwrap(),
                read_descriptions(path).unwrap().get(&child)
            ),
            "Old laptop"
        );
        let data = path.join("link/devices.json");
        fs::write(&data, b"{").unwrap();
        assert!(reopen(&h).is_err());
        fs::write(
            &data,
            json!({(OTHER):{"last_seen_at":"2026-08-01T00:00:00Z"}}).to_string(),
        )
        .unwrap();
        reopen(&h).unwrap();
        let current: Value = serde_json::from_slice(&fs::read(&data).unwrap()).unwrap();
        assert!(current.get(OTHER).is_none());
        ledger.remove(&child).unwrap();
        assert!(reopen(&h).is_err());
        assert!(ledger.get(&child).is_none());
    }
}

#[test]
fn offline_independence_requires_an_ended_tracked_issuance() {
    for tracked in [false, true] {
        for committed in [true, false] {
            let h = Home::new();
            let root = h.target.root();
            let path = root.canonical_path();
            let v = h.view();
            let live = Registry::default();
            let child = h.run(tracked.then_some(&v)).unwrap().response.cid;
            let raw = body(Choice::NewDevice, FIRST, None);
            fail(if committed {
                Event::Independent
            } else {
                Event::Barrier
            });
            assert!(h.choose(&child, &raw, &h.access(&v, &live, false)).is_err());
            assert!(ingest_blocked(path, &child).unwrap());
            let next = reopen(&h).unwrap();
            assert_eq!(
                ingest_blocked(path, &child).unwrap(),
                !(committed && tracked)
            );
            h.choose(&child, &raw, &h.access(&next, &live, false))
                .unwrap();
            assert!(!ingest_blocked(path, &child).unwrap());
        }
    }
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
            if !installed {
                let req: DecisionRequest = serde_json::from_slice(&raw).unwrap();
                record_push_result(journal, cid, &req.operation_id, true).unwrap();
            }
        }
        let next = reopen(&h).unwrap();
        assert!(ledger.get(&child).is_none());
        assert!(ledger.get(&h.issuer).is_none());
        assert!(ledger.get(OTHER).is_some());
        assert_eq!(h.rows(), 1);
        h.files
            .with_lock(false, |s| {
                publication::inspect_legacy(s, &next, 15, |home| {
                    assert_eq!(home.replaced_by(dig(&h.issuer), dig(&child)), installed);
                    assert_eq!(home.replaced_by(dig(&child), dig(OTHER)), installed);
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
fn independent_completion_reconfirms_visible_checkpoint_after_failed_barrier() {
    let h = Home::new();
    let v = h.view();
    let live = Registry::default();
    let child = h.run(Some(&v)).unwrap().response.cid;
    fail(Event::Independent);
    assert!(
        h.choose(
            &child,
            &body(Choice::NewDevice, FIRST, None),
            &h.access(&v, &live, false)
        )
        .is_err()
    );
    let state = || read_migration_records(h.journal.path()).unwrap().decisions[0].checkpoint;
    assert!(state() == DecisionCheckpoint::Prepared);
    on(Event::Barrier, || {
        fail(Event::Barrier);
        Ok(())
    });
    assert!(reopen(&h).is_err());
    assert!(state() == DecisionCheckpoint::Complete);
    fail(Event::Barrier);
    assert!(reopen(&h).is_err());
    reopen(&h).unwrap();
}

#[test]
fn offline_cleanup_stops_before_another_device_after_losing_authority() {
    let h = Home::new();
    let child = h.run(Some(&h.view())).unwrap().response.cid;
    let expected = h.remove_set(&h.issuer);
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
    );
    assert!(attempt.is_err());
    assert!(saved.exists());
    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    fs::remove_dir(&dir).unwrap();
    fs::rename(saved, dir).unwrap();
    reopen(&h).unwrap();
}

#[cfg(all(windows, feature = "test-hooks"))]
#[test]
fn windows_choice_and_push_retry_reconfirm_the_visible_files() {
    use solstone_core_journal_io::{
        atomic::{run_with_windows_detailed_atomic_faults as faults, take_failed_ntfs_flush},
        windows_file_identity,
    };
    let h = Home::new();
    let live = Registry::default();
    let view = h.view();
    let access = h.access(&view, &live, false);
    let child = h.run(Some(&view)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    let raw = body(Choice::SameDevice, FIRST, None);
    let failed = |file: &Path| {
        let file = fs::File::open(file).unwrap();
        assert_eq!(
            take_failed_ntfs_flush(),
            Some(windows_file_identity(&file).unwrap())
        );
    };
    let intent = path
        .join("link/device-migrations/decisions")
        .join(format!("{FIRST}.json"));
    let (result, _, _) = faults([("observed-writable", 1, 5)], || {
        h.choose(&child, &raw, &access)
    });
    assert_eq!(result.unwrap_err().status_code(), 503);
    failed(&intent);
    assert_eq!(h.rows(), 2);
    assert!(access.drain.borrow().is_none());
    let expected = h.choose(&child, &raw, &access).unwrap();
    let registry = path.join("config/push-registry.json");
    let sibling = br#"{"devices":[{"cid":"sibling"}]}"#;
    fs::write(&registry, sibling).unwrap();
    let finish = || record_push_result_checked(path, &child, FIRST, true, Some(&access));
    for _ in 0..2 {
        let (result, _, _) = faults([("observed-writable", 1, 5)], finish);
        assert_eq!(result.unwrap_err().status_code(), 503);
        failed(&registry);
        assert_eq!(
            pending_push_cid_checked(path, &child, FIRST, Some(&access))
                .unwrap()
                .as_ref(),
            Some(&h.issuer)
        );
    }
    assert_eq!(finish().unwrap(), expected);
    assert_eq!(fs::read(registry).unwrap(), sibling);
    assert!(
        pending_push_cid_checked(path, &child, FIRST, Some(&access))
            .unwrap()
            .is_none()
    );
}

#[cfg(all(windows, feature = "test-hooks"))]
#[test]
fn windows_removal_survives_failed_ledger_flush_and_startup_repairs() {
    use solstone_core_journal_io::{
        atomic::{run_with_windows_detailed_atomic_faults as faults, take_failed_ntfs_flush},
        windows_file_identity,
    };
    let h = Home::new();
    let live = Registry::default();
    let view = h.view();
    let child = h.run(Some(&view)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    let access = h.access(&view, &live, false);
    let (result, _, _) = faults([("ledger-writable", 1, 5)], || {
        remove(&access, path, &child)
    });
    assert!(result.is_err());
    assert_eq!(
        take_failed_ntfs_flush(),
        Some(windows_file_identity(&fs::File::open(authorization_path(path)).unwrap()).unwrap())
    );
    let current = reopen(&h).unwrap();
    assert_eq!(h.rows(), 1);
    assert!(AuthorizationLedger::new(path).is_authorized(&h.issuer));
    assert_eq!(h.run(Some(&current)).unwrap_err().status_code(), 403);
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

#[cfg(all(windows, feature = "test-hooks"))]
#[test]
fn windows_restart_rechecks_push_after_standalone_removal() {
    use solstone_core_journal_io::{
        atomic::{run_with_windows_detailed_atomic_faults as faults, take_failed_ntfs_flush},
        windows_file_identity,
    };
    let h = Home::new();
    let live = Registry::default();
    let view = h.view();
    let child = h.run(Some(&view)).unwrap().response.cid;
    let root = h.target.root();
    let path = root.canonical_path();
    let registry = path.join("config/push-registry.json");
    let sibling = br#"{"devices":[{"cid":"sibling"}]}"#;
    fs::write(&registry, sibling).unwrap();
    let id = windows_file_identity(&fs::File::open(&registry).unwrap()).unwrap();
    let fault = [("push-writable", 1, 5)];
    let (result, _, _) = faults(fault, || {
        remove(&h.access(&view, &live, false), path, &child)
    });
    assert_eq!(result.unwrap_err().status_code(), 503);
    assert_eq!(take_failed_ntfs_flush(), Some(id));
    assert_eq!(h.rows(), 1);
    let (result, _, _) = faults(fault, || reopen(&h));
    assert!(result.is_err());
    assert_eq!(take_failed_ntfs_flush(), Some(id));
    let current = reopen(&h).unwrap();
    assert_eq!(h.run(Some(&current)).unwrap_err().status_code(), 403);
    assert!(AuthorizationLedger::new(path).is_authorized(&h.issuer));
    assert_eq!(fs::read(registry).unwrap(), sibling);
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
        .with_lock(false, |store| {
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
    h.files
        .with_lock(false, |s| {
            publication::inspect_legacy(s, &v, 12, |home| {
                assert!(home.issuance_pending(dig(&child)));
            })
        })
        .unwrap()
        .unwrap();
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

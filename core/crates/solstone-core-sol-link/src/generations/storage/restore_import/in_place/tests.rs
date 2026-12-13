// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::storage::tests::signed;
use crate::generations::tests::{A, B, C, JOURNAL, X, Y, active, check, keys};
use spl_core::proof::Outcome;

const Z: Cid = [99; 32];
const D: Id = [23; 16];
const BIND: Binding = Binding {
    jid: JOURNAL,
    operation: [1; 32],
    snapshot: [2; 32],
    revision: [3; 32],
};

fn stage(current: &Records, now: u64) -> Staged {
    Staged::prepare(
        BIND,
        History::Surviving {
            target: [4; 32],
            committed: sha256(&current.history),
        },
        current,
        now,
        &|_, _, _| true,
    )
    .unwrap()
}

fn snapshot<'a>(history: History, ledger: &'a [Row], backup: Backup<'a>) -> Snapshot<'a> {
    Snapshot {
        binding: BIND,
        history,
        ledger,
        backup,
        attested: &|_| true,
    }
}

fn rows(cids: &[Cid]) -> Vec<Row> {
    cids.iter().map(|&cid| Row { cid, digest: cid }).collect()
}

fn restore(
    home: &Generations,
    backup: Option<&Records>,
    cids: &[Cid],
    want: &[Cid],
) -> Generations {
    let staged = stage(&home.records().unwrap(), 20);
    let ledger = rows(cids);
    let source = snapshot(
        staged.history,
        &ledger,
        backup.map_or(Backup::VerifiedLegacy, |p| Backup::Protected(&p.protected)),
    );
    assert!(source.review().is_err());
    let plan = staged.reconcile(&source, 21).unwrap();
    assert_eq!(plan.authorized, want.iter().copied().collect());
    Generations::load_records(JOURNAL, &plan.records, 21).unwrap()
}

#[test]
fn pending_after_omission_keeps_legacy_until_replacement_or_enforcement() {
    let mut home = Generations::new(JOURNAL);
    home.migrate(A, X, keys(8)).unwrap();
    home.migrate(B, X, keys(12)).unwrap();
    let backup = home.records().unwrap();
    let mut missing = restore(&home, None, &[X, Y], &[X, Y]);
    assert!(missing.permits_legacy(X));
    for (id, k) in [(A, 8), (B, 12)] {
        check(
            &missing,
            id,
            &keys(k),
            ProofKind::Traffic,
            21,
            Outcome::Retry,
        );
    }
    let mut back = restore(&missing, Some(&backup), &[X, Y], &[X, Y]);
    assert!(back.permits_legacy(X));
    check(
        &back,
        B,
        &keys(12),
        ProofKind::Traffic,
        22,
        Outcome::Traffic(B),
    );
    back.promote(B, 23).unwrap();
    let again = restore(&back, Some(&backup), &[X, Y], &[X, Y]);
    assert!(!again.permits_legacy(X));
    check(
        &again,
        B,
        &keys(12),
        ProofKind::Move,
        24,
        Outcome::MoveOnly(B),
    );
    let hidden = restore(&again, None, &[X, Y], &[Y]);
    let active = restore(&hidden, Some(&backup), &[X, Y], &[X, Y]);
    assert!(!active.permits_legacy(X));
    let mut retired = restore(&missing, None, &[X, Y], &[X, Y]);
    retired.legacy_choice(Y, Some(X), 23).unwrap();
    let after = restore(&retired, Some(&backup), &[X, Y], &[Y]);
    assert!(!after.permits_legacy(X) && after.keys.is_empty());
    assert_eq!(after.history.successors.get(&X), Some(&Y));
    missing.migrate(C, X, keys(14)).unwrap();
    let mut later = restore(&missing, Some(&backup), &[X, Y], &[Y]);
    check(&later, B, &keys(12), ProofKind::Traffic, 25, Outcome::Retry);
    later.revoke(X, 26).unwrap();
    assert!(!restore(&later, None, &[X, Y], &[Y]).permits_legacy(X));
}

#[test]
fn omission_keeps_successions_and_operation_digests_without_replay_material() {
    let mut home = active();
    let (req, leaf) = signed(1);
    let child = sha256(&leaf);
    home.stage_move(A, req.clone(), B, [40; 32], &leaf, 13)
        .unwrap();
    let ticket = home.issue(C, Y).unwrap();
    home.commit(ticket, keys(15), 14).unwrap();
    let _issued = home.issue(D, Z).unwrap();
    let backup = home.records().unwrap();
    let staged = stage(&backup, 16);
    assert_eq!(format!("{staged:?}"), "Staged([redacted])");
    let body: KeyFile = parse(&staged.records.protected).unwrap();
    assert!(body.entries.is_empty());
    let hidden = restore(&home, None, &[X, Y, Z, child], &[]);
    let mut parent = restore(&hidden, Some(&backup), &[X, Y, Z, child], &[X]);
    check(
        &parent,
        A,
        &keys(8),
        ProofKind::Traffic,
        19,
        Outcome::Traffic(A),
    );
    assert!(matches!(parent.retry(A, &req, 21), Err(Denied::Replay)));
    assert!(
        !parent.permits_legacy(child) && !parent.permits_legacy(Y) && !parent.permits_legacy(Z)
    );
    let (new, new_leaf) = signed(2);
    let next = sha256(&new_leaf);
    let id = [32; 16];
    parent
        .stage_move(A, new.clone(), id, [42; 32], &new_leaf, 22)
        .unwrap();
    assert!(matches!(parent.retry(A, &req, 23), Err(Denied::Replay)));
    assert!(parent.retry(A, &new, 23).unwrap().is_some());
    parent.promote(id, 24).unwrap();
    let moved = parent.records().unwrap();
    let omitted = restore(&parent, None, &[X, next], &[]);
    let mut returned = restore(&omitted, Some(&moved), &[next], &[next]);
    assert!(returned.active(id).is_ok());
    assert!(returned.active(A).is_err());
    returned.revoke(X, 25).unwrap();
    assert!(
        restore(&returned, Some(&moved), &[next], &[])
            .active(id)
            .is_err()
    );
}

#[test]
fn confirmation_caps_later_restores_but_accepts_new_local_issuance() {
    let old = active().records().unwrap();
    let inventory = rows(&[X, Y, Z]);
    let snapshot = snapshot(
        History::Absent,
        &inventory,
        Backup::Protected(&old.protected),
    );
    let fresh = snapshot
        .review()
        .unwrap()
        .apply(&snapshot, Some(&[Y]), 12)
        .unwrap();
    let mut home = Generations::load_records(JOURNAL, &fresh.records, 12).unwrap();
    let absent = [17; 32];
    let new = [18; 32];
    assert!(!home.permits_legacy(absent) && !home.permits_legacy(Z));
    assert!(home.history.removed.is_empty());
    home.legacy_issue(Y, new).unwrap();
    home.legacy_pair([80; 32]).unwrap();
    let t = home.issue(B, [90; 32]).unwrap();
    home.commit(t, keys(11), 16).unwrap();
    home.promote(B, 17).unwrap();
    let recent = home.records().unwrap();
    assert!(
        !String::from_utf8(recent.protected.clone())
            .unwrap()
            .contains("confirmed")
    );
    let again = restore(&home, Some(&old), &[X, Y, Z, absent], &[Y]);
    assert!(!again.permits_legacy(Z) && !again.permits_legacy(absent));
    let now = restore(
        &again,
        Some(&recent),
        &[Y, new, [80; 32], [90; 32]],
        &[Y, new, [80; 32], [90; 32]],
    );
    assert!(now.active(B).is_ok() && now.active(A).is_err());
    assert!(now.permits_legacy(new));
    check(&now, A, &keys(8), ProofKind::Traffic, 20, Outcome::Retry);
}

#[test]
fn detached_retirement_blocks_old_migration_and_ledger_even_after_purge() {
    let mut old = Generations::new(JOURNAL);
    old.migrate(A, X, keys(9)).unwrap();
    let prior = old.records().unwrap();
    old.revoke(X, 11).unwrap();
    let latest = old.records().unwrap();
    let inventory = rows(&[Y]);
    let s = snapshot(
        History::Absent,
        &inventory,
        Backup::Protected(&latest.protected),
    );
    let plan = s.review().unwrap().apply(&s, Some(&[Y]), 12).unwrap();
    for time in [12, RETENTION + 11] {
        let current = Generations::load_records(JOURNAL, &plan.records, time).unwrap();
        let older = restore(&current, Some(&prior), &[X, Y], &[Y]);
        let legacy = restore(&older, None, &[X, Y], &[Y]);
        assert!(!legacy.permits_legacy(X));
        assert!(legacy.history.detached.contains_key(&A));
        // Hold the confirmed cid fixed. Only the retired key_id can
        // distinguish this contradictory migration from the legacy control.
        assert!(legacy.permits_legacy(Y));
        let mut conflict = Generations::new(JOURNAL);
        conflict.migrate(A, Y, keys(9)).unwrap();
        let backup = conflict.records().unwrap();
        let held = stage(&legacy.records().unwrap(), time);
        let keyed = snapshot(
            held.history,
            &inventory,
            Backup::Protected(&backup.protected),
        );
        assert!(held.reconcile(&keyed, time).is_err());
    }
}

#[test]
fn reconcile_keeps_retirement_and_revalidates_stage_authority() {
    let mut home = active();
    let older = home.records().unwrap();
    home.revoke(X, 15).unwrap();
    let current = home.records().unwrap();
    let make = || stage(&current, RETENTION + 14);
    let binding = make().history;
    assert!(Staged::prepare(BIND, binding, &older, 20, &|_, _, _| true).is_err());
    assert!(Staged::prepare(BIND, binding, &current, 20, &|_, _, _| false).is_err());
    let ledger = rows(&[X]);
    let s = snapshot(binding, &ledger, Backup::Protected(&older.protected));
    for mismatch in [
        Snapshot {
            history: History::Absent,
            ..s
        },
        Snapshot {
            history: History::Surviving {
                target: [6; 32],
                committed: sha256(&current.history),
            },
            ..s
        },
        Snapshot {
            binding: Binding {
                operation: [7; 32],
                ..BIND
            },
            ..s
        },
        Snapshot {
            binding: Binding { jid: B, ..BIND },
            ..s
        },
        Snapshot {
            attested: &|_| false,
            ..s
        },
    ] {
        assert!(make().reconcile(&mismatch, 30).is_err());
    }
    let returned = make().reconcile(&s, 20).unwrap();
    assert!(returned.authorized.is_empty());
    let local = Generations::load_records(JOURNAL, &returned.records, 20).unwrap();
    for kind in [ProofKind::Traffic, ProofKind::Move] {
        check(
            &local,
            A,
            &keys(8),
            kind,
            RETENTION + 14,
            Outcome::Revoked(A),
        );
    }
    let expired = make().reconcile(&s, RETENTION + 15).unwrap();
    assert!(
        parse::<KeyFile>(&expired.records.protected)
            .unwrap()
            .entries
            .is_empty()
    );
    let h = HistoryFile::read(JOURNAL, &expired.records.history).unwrap();
    assert_eq!(h.observed, RETENTION + 15);
    assert!(h.rows[0].1.phase == Phase::Purged(Retirement::Revoked, 15));
}

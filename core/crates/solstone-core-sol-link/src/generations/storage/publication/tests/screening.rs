// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_core::proof::Pending;
use std::sync::Arc;

fn request(id: Id, kind: ProofKind, p: &Parents) -> Auth {
    let key = if kind == ProofKind::Traffic {
        &p.dev
    } else {
        &p.mig
    };
    let (_, wire) = Pending::begin(kind, id, [91; 32], key).unwrap();
    Auth::decode(&wire, [91; 32]).unwrap()
}

fn screen(
    store: &mut Memory,
    view: &ProofView,
    now: u64,
    auth: &Auth,
) -> std::result::Result<(), Refusal> {
    let counts = (store.begins, store.writes);
    let result = store.clock.screen(JOURNAL, view, now, auth);
    assert_eq!(counts, (store.begins, store.writes));
    result
}

fn active_view() -> (Memory, ProofView) {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    let view = start_view(&mut store, 10).unwrap();
    (store, view)
}

#[test]
fn screen_only_usable_after_barrier_and_before_service_stop() {
    let (mut store, old) = active_view();
    assert_eq!(format!("{old:?}"), "ProofView([redacted])");
    assert!(screen(&mut store, &old, 11, &auth(A)).is_ok());
    assert!(matches!(
        store.clock.screen(B, &old, 12, &auth(A)),
        Err(Refusal::Unavailable)
    ));
    let view = start_view(&mut store, 12).unwrap();
    assert!(old.rows.lock().unwrap().is_none());
    assert!(matches!(
        screen(&mut store, &old, 12, &auth(A)),
        Err(Refusal::Unavailable)
    ));
    store.barrier_failed = true;
    assert!(start_view(&mut store, 13).is_err());
    assert!(view.rows.lock().unwrap().is_none());
    assert!(matches!(
        screen(&mut store, &view, 13, &auth(A)),
        Err(Refusal::Unavailable)
    ));
    store.barrier_failed = false;
    let current = start_view(&mut store, 14).unwrap();
    let observer = Arc::downgrade(&current.rows);
    // Stop before any backup bytes are copied. Even another successful
    // recovery cannot recreate the service or bring back its prior view.
    drop(current);
    assert!(observer.upgrade().is_none());
    inspect(&mut store, 15, |_, _| Ok(())).unwrap();
    assert!(store.clock.latest.state().1.upgrade().is_none());
    assert!(view.rows.lock().unwrap().is_none());
}

#[test]
fn screen_lifecycle_retains_only_proof_state() {
    let (mut store, view) = active_view();
    let moving = request(A, ProofKind::Move, &keys(9));
    assert!(screen(&mut store, &view, 11, &auth(A)).is_ok());
    assert!(matches!(
        screen(&mut store, &view, 11, &moving),
        Err(Refusal::Unknown)
    ));
    assert!(matches!(
        screen(&mut store, &view, 11, &auth(B)),
        Err(Refusal::Unknown)
    ));
    promote(&mut store, A, 12).unwrap();
    for now in [12, 13] {
        assert!(screen(&mut store, &view, now, &moving).is_ok());
        assert!(verify(&mut store, now, auth(A)).is_ok());
        assert!(screen(&mut store, &view, now, &moving).is_ok());
        assert!(promote(&mut store, A, now).unwrap() == Promotion::Existing);
        assert!(screen(&mut store, &view, now, &auth(A)).is_ok());
    }
    let (op, leaf) = crate::generations::storage::tests::signed(9);
    let moved = Moved::issue(&op, B, [32; 32], &leaf).unwrap();
    let parents = moved.parents(&op, &keys(9).mig, &JOURNAL).unwrap();
    stage_move(&mut store, A, op, B, [32; 32], &leaf, 20).unwrap();
    {
        let rows = view.rows.lock().unwrap();
        let home = rows.as_ref().unwrap();
        assert!(matches!(home.keys[&B], Secret::Live(_, None)));
        assert!(home.history.rows[&B].origin.is_none());
    }
    assert!(
        screen(
            &mut store,
            &view,
            21,
            &request(B, ProofKind::Traffic, &parents)
        )
        .is_ok()
    );
    assert!(matches!(
        screen(
            &mut store,
            &view,
            21,
            &request(B, ProofKind::Move, &parents)
        ),
        Err(Refusal::Unknown)
    ));
    promote(&mut store, B, 22).unwrap();
    revoke(&mut store, X, 23).unwrap();
    for (id, parents) in [(A, keys(9)), (B, parents)] {
        assert!(matches!(
            view.rows.lock().unwrap().as_ref().unwrap().keys[&id],
            Secret::Retired(_)
        ));
        for kind in [ProofKind::Traffic, ProofKind::Move] {
            assert!(screen(&mut store, &view, 24, &request(id, kind, &parents)).is_ok());
            assert!(matches!(
                screen(&mut store, &view, 24, &request(id, kind, &keys(75))),
                Err(Refusal::Unknown)
            ));
        }
    }
    assert!(matches!(
        screen(&mut store, &view, 22 + RETENTION, &auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(matches!(
        screen(&mut store, &view, 20, &auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(
        !view
            .rows
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .keys
            .contains_key(&A)
    );
}

#[test]
fn screen_time_and_cleanup_fence_survive_rewind() {
    let (mut store, view) = active_view();
    migrate(&mut store, B, Y, keys(9), 11).unwrap();
    let movement = request(B, ProofKind::Move, &keys(9));
    assert!(matches!(
        screen(&mut store, &view, 909, &movement),
        Err(Refusal::Unknown)
    ));
    assert!(screen(&mut store, &view, 909, &auth(A)).is_ok());
    assert!(matches!(
        screen(&mut store, &view, 910, &auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(matches!(
        screen(&mut store, &view, 909, &auth(A)),
        Err(Refusal::Unknown)
    ));
    store.fail(1, Publication::Unpublished);
    assert!(inspect(&mut store, 909, |_, _| Ok(())).is_err());
    assert!(view.rows.lock().unwrap().is_none());
    assert!(matches!(
        screen(&mut store, &view, 909, &auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(matches!(
        screen(&mut store, &view, 909, &auth(B)),
        Err(Refusal::Unavailable)
    ));
    let before = store.begins;
    inspect(&mut store, 909, |_, _| Ok(())).unwrap();
    assert!(store.begins > before);
    assert!(matches!(
        screen(&mut store, &view, 909, &auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(screen(&mut store, &view, RETENTION * 2, &auth(B)).is_ok());
    assert!(matches!(
        screen(&mut store, &view, RETENTION * 2, &movement),
        Err(Refusal::Unknown)
    ));
}

#[test]
fn barrier_expiry_is_durable_before_inspection_or_succession() {
    for fail in [false, true] {
        let (mut store, view) = active_view();
        store.advance_at_barrier = Some(910);
        if fail {
            store.fail(1, Publication::Unpublished);
            assert_eq!(
                legacy_issue(&mut store, Y, [44; 32], 909),
                Err(Failure::NoWrite)
            );
            assert!(matches!(
                screen(&mut store, &view, 909, &auth(A)),
                Err(Refusal::Unknown)
            ));
        } else {
            legacy_issue(&mut store, Y, [44; 32], 909).unwrap();
            let file: KeyFile = parse(store.protected.stable.as_ref().unwrap()).unwrap();
            assert!(file.entries.is_empty());
        }
        inspect(&mut store, 909, |home, now| {
            assert_eq!(now, 910);
            assert!(!home.keys.contains_key(&A));
            assert_eq!(home.history.rekeys.is_empty(), fail);
            Ok(())
        })
        .unwrap();
    }
    let (mut store, _view) = active_view();
    store.advance_at_barrier = Some(910);
    inspect(&mut store, 909, |home, now| {
        assert_eq!(now, 910);
        assert!(!home.keys.contains_key(&A));
        Ok(())
    })
    .unwrap();
    let file: KeyFile = parse(store.protected.stable.as_ref().unwrap()).unwrap();
    assert!(file.entries.is_empty());
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_core::proof::{Auth, Outcome, Pending, Refusal, Verified};

pub(super) const JOURNAL: Id = [3; 16];
pub(super) const A: Id = [1; 16];
pub(super) const B: Id = [2; 16];
pub(super) const C: Id = [5; 16];
pub(super) const X: Cid = [4; 32];
pub(super) const Y: Cid = [6; 32];
const KINDS: [ProofKind; 2] = [ProofKind::Traffic, ProofKind::Move];

pub(super) fn keys(seed: u8) -> Parents {
    Parents {
        dev: [seed; 32],
        mig: [seed + 1; 32],
    }
}

pub(super) fn check(
    home: &Generations,
    id: Id,
    parents: &Parents,
    kind: ProofKind,
    now: u64,
    expected: Outcome,
) {
    let key = if kind == ProofKind::Move {
        parents.mig
    } else {
        parents.dev
    };
    for corrupt in [false, true] {
        let (client, mut wire) = Pending::begin(kind, id, [94; 32], &key).unwrap();
        if corrupt {
            wire[50] ^= 1;
        }
        let proof = Auth::decode(&wire, [94; 32]).unwrap();
        let reply = match proof.verify(home.lookup(id, kind, now)) {
            Ok(Verified::Live(verified)) => verified.authorized(),
            Ok(Verified::Revoked(reply)) => reply,
            Err(Refusal::Unknown) => Refusal::Unknown.encode([17; 32]),
            Err(Refusal::Unavailable) => unreachable!(),
        };
        if corrupt || expected == Outcome::Retry {
            assert_eq!(reply[1], 2);
            assert!(client.finish(&reply) == Outcome::Retry);
        } else {
            assert!(client.finish(&reply) == expected);
        }
    }
}

pub(super) fn active() -> Generations {
    let mut home = Generations::new(JOURNAL);
    let ticket = home.issue(A, X).unwrap();
    home.commit(ticket, keys(8), 10).unwrap();
    assert!(home.promote(A, 11) == Ok(Promotion::Paired(X)));
    home
}

fn request(op: u8, nonce: u8, csr: u8) -> MoveRequest {
    MoveRequest::decode(&MoveRequest::encode(&[op; 16], &[nonce; 32], &[csr]).unwrap()).unwrap()
}

fn stage(home: &mut Generations, parent: Id, id: Id, op: u8, time: u64) -> Parents {
    let request = request(op, 44, 19);
    let leaf = [op; 16];
    home.stage_move(parent, request.clone(), id, [51; 32], &leaf, time)
        .unwrap();
    let response = home
        .retry(parent, &request, time)
        .unwrap()
        .unwrap()
        .response_for(parent, &request)
        .unwrap();
    response
        .parents(&request, &home.active(parent).unwrap().1.mig, &JOURNAL)
        .unwrap()
}

#[test]
fn issue_does_not_persist_rows_and_provisional_expires_cleanly() {
    let mut home = Generations::new(JOURNAL);
    let first = home.issue(A, X).unwrap();
    let second = home.issue(B, Y).unwrap();
    // Nothing is persisted until commit.
    assert!(home.rows.is_empty());
    let _ = first;
    home.commit(second, keys(9), 22).unwrap();
    assert!(home.issue(B, [9; 32]).is_err());
    assert!(home.issue(C, Y).is_err());
    assert!(!home.permits_legacy(Y));
    for kind in KINDS {
        check(&home, A, &keys(8), kind, 22, Outcome::Retry);
    }
    check(&home, B, &keys(9), ProofKind::Move, 23, Outcome::Retry);
    check(
        &home,
        B,
        &keys(9),
        ProofKind::Traffic,
        921,
        Outcome::Traffic(B),
    );
    check(&home, B, &keys(9), ProofKind::Traffic, 922, Outcome::Retry);
    assert!(home.promote(B, 922).is_err());
    assert!(home.expire(922));
    // Expired provisional row is deleted completely.
    assert!(home.rows.is_empty());
    let foreign = Generations::new([9; 16]).issue(C, [10; 32]).unwrap();
    assert!(home.commit(foreign, keys(10), 23).is_err());
    assert!(home.rows.is_empty());
}

#[test]
fn migration_preserves_legacy_until_promotion_and_supersedes_cleanly() {
    let mut home = Generations::new(JOURNAL);
    home.migrate(A, X, keys(8)).unwrap();
    assert!(home.migrate(A, X, keys(9)).is_err());
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Traffic,
        RETENTION,
        Outcome::Traffic(A),
    );
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Move,
        RETENTION,
        Outcome::Retry,
    );
    assert!(home.permits_legacy(X));
    home.migrate(B, X, keys(9)).unwrap();
    assert!(home.permits_legacy(X) && !home.rows.contains_key(&A));
    assert!(!home.expire(RETENTION * 2));
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Traffic,
        RETENTION * 2,
        Outcome::Retry,
    );
    check(
        &home,
        B,
        &keys(9),
        ProofKind::Traffic,
        RETENTION * 2,
        Outcome::Traffic(B),
    );
    assert!(home.promote(B, RETENTION * 2) == Ok(Promotion::Enforced(X)));
    assert!(home.promote(B, RETENTION * 2) == Ok(Promotion::Existing));
    assert!(!home.permits_legacy(X) && home.permits_legacy(Y));
    assert!(home.migrate(C, X, keys(10)).is_err());
    // Legacy-only revocation adds no row to spl2 state.
    let removal = home.revoke(Y, RETENTION * 2).unwrap();
    assert!(removal.certificates == BTreeSet::from([Y]) && removal.generations.is_empty());
    assert!(!home.rows.values().any(|r| r.cid == Y));
    check(
        &home,
        B,
        &keys(9),
        ProofKind::Move,
        RETENTION * 2,
        Outcome::MoveOnly(B),
    );
    home.revoke(X, RETENTION * 2).unwrap();
    for kind in KINDS {
        check(&home, A, &keys(8), kind, RETENTION * 2, Outcome::Retry);
        check(&home, B, &keys(9), kind, RETENTION * 2, Outcome::Revoked(B));
    }
}

#[test]
fn move_retry_while_pending_and_clean_removal_on_supersession_or_expiry() {
    let mut home = active();
    let b = stage(&mut home, A, B, 1, 20);
    let original = request(1, 44, 19);
    let reply = home
        .retry(A, &original, 20)
        .unwrap()
        .unwrap()
        .response_for(A, &original)
        .unwrap()
        .wire()
        .unwrap();
    assert!(home.retry(A, &request(1, 44, 20), 21).is_err());
    assert!(home.retry(A, &request(1, 45, 19), 21).is_err());
    assert!(
        home.stage_move(A, request(2, 44, 19), B, [2; 32], b"new", 22)
            .is_err()
    );
    assert!(
        home.stage_move(A, request(2, 44, 19), C, [2; 32], b"new", u64::MAX)
            .is_err()
    );
    assert!(
        home.stage_move(A, request(2, 44, 19), C, [2; 32], &[], 22)
            .is_err()
    );
    assert_eq!(
        home.retry(A, &original, 919)
            .unwrap()
            .unwrap()
            .response_for(A, &original)
            .unwrap()
            .wire()
            .unwrap(),
        reply
    );
    check(&home, B, &b, ProofKind::Traffic, 919, Outcome::Traffic(B));
    check(&home, B, &b, ProofKind::Move, 919, Outcome::Retry);
    // Superseding removes B and its cached material completely.
    let c = stage(&mut home, A, C, 2, 919);
    assert!(!home.rows.contains_key(&B));
    check(&home, B, &b, ProofKind::Traffic, 920, Outcome::Retry);
    check(&home, C, &c, ProofKind::Traffic, 1818, Outcome::Traffic(C));
    let newer = request(2, 44, 19);
    assert!(home.retry(A, &newer, 1818).unwrap().is_some());
    assert!(home.retry(A, &newer, 1819).unwrap().is_none());
    assert!(home.expire(1819));
    assert!(!home.rows.contains_key(&C));
    assert!(home.rows.len() == 1 && home.rows.contains_key(&A));
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Move,
        1820,
        Outcome::MoveOnly(A),
    );
}

#[test]
fn late_cleanup_does_not_turn_expiry_into_revocation() {
    for elapsed in [899, 900] {
        let now = 20 + elapsed;
        let mut home = active();
        let b = stage(&mut home, A, B, 1, 20);
        let ticket = home.issue(C, Y).unwrap();
        home.commit(ticket, keys(10), 20).unwrap();
        let migration = [9; 16];
        home.migrate(migration, [12; 32], keys(11)).unwrap();
        home.revoke(X, now).unwrap();
        home.revoke(Y, now).unwrap();
        home.revoke([12; 32], now).unwrap();
        for kind in KINDS {
            for (id, parents) in [(B, &b), (C, &keys(10))] {
                let expected = if elapsed == 899 {
                    Outcome::Revoked(id)
                } else {
                    Outcome::Retry
                };
                check(&home, id, parents, kind, now, expected);
                assert_eq!(home.rows.contains_key(&id), elapsed == 899);
                assert!(home.promote(id, now).is_err());
            }
            check(
                &home,
                migration,
                &keys(11),
                kind,
                now,
                Outcome::Revoked(migration),
            );
        }
    }
}

#[test]
fn promotion_tombstones_predecessor_and_revocation_flips_replaced_without_extending_ttl() {
    let mut home = active();
    let b = stage(&mut home, A, B, 1, 20);
    assert!(
        home.promote(B, 21)
            == Ok(Promotion::Moved {
                predecessor: A,
                successor: B
            })
    );
    assert!(home.promote(B, 22) == Ok(Promotion::Existing));
    assert!(matches!(home.rows[&B].secret, Secret::Live(_, None)));
    assert_eq!(home.rows[&B].origin.unwrap().parent_cid, X);
    // Revoking replaced parent while still within TTL flips Replaced -> Revoked preserving `at = 21`.
    let removal = home.revoke(X, 100).unwrap();
    assert_eq!(removal.generations, BTreeSet::from([A, B]));
    assert!(home.rows[&A].phase == Phase::Retired(Retirement::Revoked, 21));
    assert!(home.rows[&B].phase == Phase::Retired(Retirement::Revoked, 100));
    for kind in KINDS {
        check(
            &home,
            A,
            &keys(8),
            kind,
            20 + RETENTION,
            Outcome::Revoked(A),
        );
        check(&home, A, &keys(8), kind, 21 + RETENTION, Outcome::Retry);
        check(&home, B, &b, kind, 99 + RETENTION, Outcome::Revoked(B));
        check(&home, B, &b, kind, 100 + RETENTION, Outcome::Retry);
    }
    assert!(home.expire(21 + RETENTION));
    assert!(!home.rows.contains_key(&A) && home.rows.contains_key(&B));
    assert!(home.expire(100 + RETENTION));
    assert!(home.rows.is_empty());
}

#[test]
fn successor_survives_predecessor_tombstone_expiry() {
    let mut home = active();
    let _b = stage(&mut home, A, B, 1, 20);
    assert!(matches!(
        home.promote(B, 21),
        Ok(Promotion::Moved {
            predecessor: A,
            successor: B
        })
    ));
    assert!(home.expire(21 + RETENTION));
    assert!(!home.rows.contains_key(&A));
    assert_eq!(home.rows[&B].phase, Phase::Active);
    assert_eq!(home.rows[&B].origin.unwrap().parent, A);
    assert_eq!(home.rows[&B].origin.unwrap().parent_cid, X);
    // Re-encoding and decoding succeeds with parent A deleted.
    let bytes = home.encode_state(21 + RETENTION).unwrap();
    let (reloaded, observed) = Generations::decode_state(JOURNAL, &bytes).unwrap();
    assert_eq!(observed, 21 + RETENTION);
    assert_eq!(reloaded.rows[&B].phase, Phase::Active);
    assert_eq!(reloaded.rows[&B].origin.unwrap().parent_cid, X);
}

#[test]
fn debug_never_includes_live_replay_or_retired_bytes() {
    let mut home = active();
    stage(&mut home, A, B, 1, 20);
    let before = format!("{home:?}");
    home.revoke(X, 21).unwrap();
    assert!(before == format!("{home:?}") && before == "Generations([redacted])");
}

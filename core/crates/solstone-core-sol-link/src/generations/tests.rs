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
        .parents(&request, &home.active(parent).unwrap().mig, &JOURNAL)
        .unwrap()
}

#[test]
fn failed_or_abandoned_issuance_never_opens_legacy_or_publishes_keys() {
    let mut home = Generations::new(JOURNAL);
    let first = home.issue(A, X).unwrap();
    let second = home.issue(B, Y).unwrap();
    assert!(!home.permits_legacy(X) && !home.permits_legacy(Y));
    assert!(home.keys.is_empty());
    assert!(home.issue(A, [9; 32]).is_err());
    assert!(home.issue(C, X).is_err());
    home.revoke(X, 21).unwrap();
    assert!(home.commit(first, keys(8), 22).is_err());
    home.commit(second, keys(9), 22).unwrap();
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
    home.expire(922);
    assert!(!home.permits_legacy(X) && !home.permits_legacy(Y));
    assert!(home.keys.is_empty());
    assert!(home.issue(B, [10; 32]).is_err());
    let mut foreign = Generations::new([9; 16]);
    let other = foreign.issue(C, [10; 32]).unwrap();
    let _here = home.issue(C, [10; 32]).unwrap();
    assert!(home.commit(other, keys(10), 23).is_err());
    assert!(home.keys.is_empty());
}

#[test]
fn migration_preserves_unrelated_legacy_and_never_expires() {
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
    assert!(home.permits_legacy(X) && !home.keys.contains_key(&A));
    home.expire(RETENTION * 2);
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
    let removal = home.revoke(Y, RETENTION * 2).unwrap();
    assert!(removal.certificates == BTreeSet::from([Y]) && removal.generations.is_empty());
    assert!(!home.permits_legacy(Y));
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
fn failed_replacements_preserve_replay_and_a_stale_operation_cannot_displace_a_new_one() {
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
    assert!(
        home.retry(A, &original, 919)
            .unwrap()
            .unwrap()
            .response_for(A, &original)
            .unwrap()
            .wire()
            .unwrap()
            == reply
    );
    check(&home, B, &b, ProofKind::Traffic, 919, Outcome::Traffic(B));
    check(&home, B, &b, ProofKind::Move, 919, Outcome::Retry);
    let c = stage(&mut home, A, C, 2, 919);
    let fresh = request(2, 44, 19);
    let issued = home
        .retry(A, &fresh, 919)
        .unwrap()
        .unwrap()
        .response_for(A, &fresh)
        .unwrap()
        .wire()
        .unwrap();
    assert!(
        home.stage_move(A, original.clone(), [88; 16], [45; 32], b"unused", 920)
            .is_err()
    );
    assert!(home.retry(A, &original, 920).is_err());
    assert!(
        home.retry(A, &fresh, 920)
            .unwrap()
            .unwrap()
            .response_for(A, &fresh)
            .unwrap()
            .wire()
            .unwrap()
            == issued
    );
    assert!(!home.keys.contains_key(&B));
    check(&home, B, &b, ProofKind::Traffic, 920, Outcome::Retry);
    check(&home, C, &c, ProofKind::Traffic, 1818, Outcome::Traffic(C));
    let newer = request(2, 44, 19);
    assert!(home.retry(A, &newer, 1818).unwrap().is_some());
    assert!(home.retry(A, &newer, 1819).is_err());
    home.expire(1819);
    assert!(!home.keys.contains_key(&C));
    assert!(home.retry(A, &newer, 1820).is_err());
    assert!(
        home.stage_move(A, newer, [88; 16], [45; 32], b"unused", 1820)
            .is_err()
    );
    assert!(home.retry(A, &request(3, 44, 19), 1820).unwrap().is_none());
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Move,
        1820,
        Outcome::MoveOnly(A),
    );
    assert!(!home.permits_legacy(sha256(&[1; 16])));
    assert!(!home.permits_legacy(sha256(&[2; 16])));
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
                assert_eq!(home.keys.contains_key(&id), elapsed == 899);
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
fn promotion_effects_once_and_revocation_crosses_expired_replacements() {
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
    assert!(home.retry(A, &request(1, 44, 19), 22).is_err());
    assert!(matches!(home.keys[&B], Secret::Live(_, None)));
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
    }
    home.expire(21 + RETENTION);
    assert!(!home.keys.contains_key(&A));
    let c = stage(&mut home, B, C, 2, 25 + RETENTION);
    assert!(
        home.promote(C, 26 + RETENTION)
            == Ok(Promotion::Moved {
                predecessor: B,
                successor: C
            })
    );
    let removal = home.revoke(X, 30 + RETENTION).unwrap();
    assert!(removal.generations == BTreeSet::from([A, B, C]));
    assert!(removal.certificates == BTreeSet::from([X, sha256(&[1; 16]), sha256(&[2; 16])]));
    home.revoke(X, 31 + RETENTION).unwrap();
    assert!(matches!(
        home.history.rows[&B].phase,
        Phase::Retired(Retirement::Replaced, _)
    ));
    for kind in KINDS {
        check(&home, A, &keys(8), kind, 30 + RETENTION, Outcome::Retry);
        check(&home, B, &b, kind, 30 + RETENTION, Outcome::Revoked(B));
        check(&home, C, &c, kind, 30 + RETENTION, Outcome::Revoked(C));
        check(&home, B, &b, kind, 26 + 2 * RETENTION, Outcome::Retry);
        check(&home, C, &c, kind, 30 + 2 * RETENTION, Outcome::Retry);
    }
    home.expire(30 + 2 * RETENTION);
    assert!(home.keys.is_empty());
    assert!(!home.permits_legacy(X));
    assert!(home.issue(A, [20; 32]).is_err());
    assert!(home.promote(C, 31 + 2 * RETENTION).is_err());
}

#[test]
fn debug_never_includes_live_replay_or_retired_bytes() {
    let mut home = active();
    stage(&mut home, A, B, 1, 20);
    let before = format!("{home:?}");
    home.revoke(X, 21).unwrap();
    assert!(before == format!("{home:?}") && before == "Generations([redacted])");
}

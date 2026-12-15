// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::tests::signed;
use super::*;
use crate::generations::tests::{A, B, C, JOURNAL, X, Y, active, check, keys};
use spl_core::proof::Outcome;

const Z: Cid = [19; 32];
const BIND: Binding = Binding {
    jid: JOURNAL,
    operation: [1; 32],
    snapshot: [2; 32],
    revision: [3; 32],
};
fn row(cid: Cid) -> Row {
    Row { cid, digest: cid }
}
fn snapshot<'a>(ledger: &'a [Row], bytes: &'a [u8]) -> Snapshot<'a> {
    Snapshot {
        ledger,
        binding: BIND,
        history: History::Absent,
        backup: Backup::Protected(bytes),
        attested: &|_| true,
    }
}

#[test]
fn fresh_requires_a_decision_on_the_exact_consistent_set() {
    let mut old = active();
    old.migrate(B, Y, keys(45)).unwrap();
    let t = old.issue(C, Z).unwrap();
    old.commit(t, keys(51), 1).unwrap();
    old.staged.insert(
        C,
        Staging {
            label: "Provisional".into(),
            role: String::new(),
            at: 1,
            client_label: None,
            platform: None,
        },
    );
    let bytes = old.records().unwrap().protected;
    let w = [20; 32];
    let ledger = [row(X), row(Y), row(Z), row(w)];
    let s = snapshot(&ledger, &bytes);
    let foreign = Snapshot {
        binding: Binding { jid: C, ..BIND },
        ..s
    };
    assert!(foreign.review().is_err());
    let review = || s.review().unwrap();
    assert_eq!(review().eligible(), &BTreeSet::from([X, Y, w]));
    for selected in [None, Some(&[Z][..]), Some(&[X, X]), Some(&[[21; 32]])] {
        assert!(review().apply(&s, selected, 12).is_err());
    }
    let all = review().apply(&s, Some(&[X, Y, w]), 12).unwrap();
    assert_eq!(all.authorized, BTreeSet::from([X, Y, w]));
    let mut home = Generations::load_records(JOURNAL, &all.records, 12).unwrap();
    assert!(
        home.staged.is_empty()
            && !String::from_utf8_lossy(&all.records.protected).contains("Provisional")
    );
    assert!(!home.permits_legacy(X) && !home.permits_legacy(Z));
    assert!(home.permits_legacy(Y) && home.permits_legacy(w));
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Traffic,
        12,
        Outcome::Traffic(A),
    );
    check(&home, C, &keys(51), ProofKind::Traffic, 12, Outcome::Retry);
    assert!(home.issue(C, [81; 32]).is_err());
    assert!(home.promote(B, 12) == Ok(Promotion::Enforced(Y)));
    let none = review().apply(&s, Some(&[]), 12).unwrap();
    assert!(none.authorized.is_empty());
    let omitted = Generations::load_records(JOURNAL, &none.records, 12).unwrap();
    assert!(omitted.keys.is_empty() && omitted.history.removed.is_empty());
    assert!(!omitted.permits_legacy(X) && !omitted.permits_legacy(Y));
    let other = old.records().unwrap().protected;
    let mut changed = ledger;
    changed[2].digest = [99; 32];
    for mismatch in [
        Snapshot {
            binding: Binding {
                operation: [55; 32],
                ..BIND
            },
            ..s
        },
        Snapshot {
            binding: Binding {
                snapshot: [55; 32],
                ..BIND
            },
            ..s
        },
        Snapshot {
            binding: Binding {
                revision: [55; 32],
                ..BIND
            },
            ..s
        },
        Snapshot {
            binding: Binding { jid: C, ..BIND },
            ..s
        },
        Snapshot {
            ledger: &changed,
            ..s
        },
        Snapshot {
            ledger: &ledger[..3],
            ..s
        },
        Snapshot {
            backup: Backup::VerifiedLegacy,
            ..s
        },
        Snapshot {
            backup: Backup::Protected(&other),
            ..s
        },
        Snapshot {
            attested: &|_| false,
            ..s
        },
    ] {
        assert!(review().apply(&mismatch, Some(&[X]), 12).is_err());
    }
    let mut invalid = ledger;
    invalid[3] = row(X);
    assert!(snapshot(&invalid, &bytes).review().is_err());
    assert!(snapshot(&ledger[1..], &bytes).review().is_err());
    assert!(snapshot(&ledger[..1], &bytes).review().is_err());
    let legacy = Snapshot {
        binding: BIND,
        history: History::Absent,
        ledger: &ledger,
        backup: Backup::VerifiedLegacy,
        attested: &|_| true,
    };
    assert!(legacy.review().unwrap().apply(&legacy, None, 12).is_err());
    assert_eq!(
        legacy
            .review()
            .unwrap()
            .apply(&legacy, Some(&[X]), 12)
            .unwrap()
            .authorized,
        BTreeSet::from([X])
    );
    let empty = Snapshot {
        ledger: &[],
        ..legacy
    };
    assert!(
        empty
            .review()
            .unwrap()
            .apply(&empty, None, 12)
            .unwrap()
            .authorized
            .is_empty()
    );
}

#[test]
fn fresh_pending_move_drops_the_successor_after_full_validation() {
    let mut old = active();
    let (request, leaf) = signed(1);
    let cid = sha256(&leaf);
    old.stage_move(A, request, B, [7; 32], &leaf, 15).unwrap();
    let bytes = old.records().unwrap().protected;
    let ledger = [row(X), row(cid)];
    let s = snapshot(&ledger, &bytes);
    assert_eq!(s.review().unwrap().eligible(), &BTreeSet::from([X]));
    for selection in [&[X][..], &[]] {
        let import = s.review().unwrap().apply(&s, Some(selection), 16).unwrap();
        let state = Generations::load_records(JOURNAL, &import.records, 16).unwrap();
        assert_eq!(state.active(A).is_ok(), !selection.is_empty());
        assert!(!state.permits_legacy(cid));
        assert!(matches!(
            state.lookup(B, ProofKind::Traffic, 16),
            Lookup::Unknown
        ));
        assert!(
            !String::from_utf8(import.records.protected)
                .unwrap()
                .contains("request")
        );
        assert!(state.history.rows[&B].origin.is_none());
    }
    for fault in 0..6 {
        let mut k: KeyFile = parse(&bytes).unwrap();
        let Entry::Live {
            floor,
            replay,
            dev,
            phase,
            ..
        } = &mut k.entries[1].1
        else {
            panic!()
        };
        match fault {
            0 => *floor = false,
            1 => replay.as_mut().unwrap().request.clear(),
            2 => replay.as_mut().unwrap().parent = C,
            3 => dev[0] ^= 1,
            4 => *phase = Phase::Active,
            _ => k.entries[1].0 = A,
        }
        assert!(snapshot(&ledger, &encode(&k).unwrap()).review().is_err());
    }
}

#[test]
fn detached_retirements_keep_the_old_encoding_and_never_invent_a_certificate() {
    let json = |v: &[u8]| serde_json::to_string(v).unwrap();
    let t = Tombstone::derive(&keys(8).dev, &keys(8).mig).unwrap();
    let deadline = RETENTION + 12;
    let source = format!(
        r#"{{"version":1,"jid":{},"revision":{},"entries":[[{},{{"Tombstone":{{"reason":"Replaced","at":12,"expires":{},"d":{},"md":{},"rt":{},"rm":{}}}}}]]}}"#,
        json(&JOURNAL),
        json(&C),
        json(&A),
        deadline,
        json(&t.d),
        json(&t.md),
        json(&t.rt),
        json(&t.rm)
    );
    let s = snapshot(&[], source.as_bytes());
    let expired = s
        .review()
        .unwrap()
        .apply(&s, None, deadline)
        .unwrap()
        .records;
    assert!(
        parse::<KeyFile>(&expired.protected)
            .unwrap()
            .entries
            .is_empty()
    );
    let after = HistoryFile::read(JOURNAL, &expired.history).unwrap();
    assert_eq!(after.observed, deadline);
    assert!(after.detached == [(A, Phase::Purged(Retirement::Replaced, 12))]);
    assert!(after.rows.is_empty());
    let data = s
        .review()
        .unwrap()
        .apply(&s, None, deadline - 1)
        .unwrap()
        .records;
    let history = String::from_utf8(data.history.clone()).unwrap();
    for field in ["d", "md", "rt", "rm", "cid", "origin"] {
        assert!(!history.contains(&format!(r#""{field}""#)));
    }
    let mut k: KeyFile = parse(&data.protected).unwrap();
    k.revision = C;
    assert_eq!(encode(&k).unwrap(), source.as_bytes());
    let mut home = Generations::load_records(JOURNAL, &data, deadline - 1).unwrap();
    assert!(home.history.rows.is_empty() && home.issue(A, X).is_err());
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Move,
        deadline - 1,
        Outcome::Revoked(A),
    );
    home.expire(deadline);
    let mut purged = Generations::load_records(JOURNAL, &home.records().unwrap(), 1).unwrap();
    assert!(purged.issue(A, X).is_err() && purged.keys.is_empty());
    check(&purged, A, &keys(8), ProofKind::Traffic, 1, Outcome::Retry);
}

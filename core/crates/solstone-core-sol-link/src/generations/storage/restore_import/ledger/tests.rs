// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    RETENTION,
    tests::{A, B, JOURNAL, X, Y, active, check, keys},
};
use crate::ledger::{AuthorizationLedger, AuthorizedClientsRead, ClientEntry, ClientRole};
use spl_core::proof::{Outcome, ProofKind};
use std::{cell::Cell, fs};

const Z: Cid = [12; 32];
const TARGET: Digest = [37; 32];
const BIND: Binding = Binding {
    jid: JOURNAL,
    operation: [6; 32],
    snapshot: [7; 32],
    revision: [8; 32],
};
const INSTANCE: &str = "03030303-0303-0303-0303-030303030303";

fn cid(c: Cid) -> String {
    format!(
        "sha256:{}",
        c.iter().map(|b| format!("{b:02x}")).collect::<String>()
    )
}
fn input(ledger: Option<&[u8]>) -> Image<'_> {
    Image {
        binding: BIND,
        history: History::Absent,
        target: TARGET,
        ledger,
        backup: Backup::VerifiedLegacy,
        now: 100,
        high_water: 90,
        attested: &|_| true,
    }
}
pub(super) fn writer(cids: &[Cid]) -> Vec<u8> {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("link")).unwrap();
    let mut ledger = AuthorizationLedger::new(tmp.path());
    for &c in cids {
        let mut entry = ClientEntry::new(
            cid(c),
            "device",
            "2026-11-25T00:00:00Z",
            INSTANCE,
            ClientRole::Roleless,
        );
        entry.client_label = "fixture".into();
        ledger.add(entry).unwrap();
    }
    fs::read(ledger.authorized_clients_path()).unwrap()
}

fn read(image: &Proposed, want: &[Cid]) {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("link")).unwrap();
    let mut ledger = AuthorizationLedger::new(tmp.path());
    fs::write(ledger.authorized_clients_path(), image.ledger().unwrap()).unwrap();
    let AuthorizedClientsRead::Present(rows) = ledger.read_state() else {
        panic!()
    };
    assert_eq!(
        rows.iter()
            .map(|row| row.fingerprint.clone())
            .collect::<Vec<_>>(),
        want.iter().copied().map(cid).collect::<Vec<_>>()
    );
}

#[test]
fn owner_selection_filters_the_written_ledger_and_actual_proofs() {
    let bytes = writer(&[Z, Y, X]);
    let mut home = active();
    home.migrate(B, Y, keys(17)).unwrap();
    let original = home.records().unwrap();
    let image = Image {
        backup: Backup::Protected(&original.protected),
        ..input(Some(&bytes))
    };
    let review = image.review().unwrap();
    assert_eq!(review.eligible(), &BTreeSet::from([X, Y, Z]));
    assert!(image.review().unwrap().apply(&image, None).is_err());
    let picked = review.apply(&image, Some(&[X, Z])).unwrap();
    assert_eq!(format!("{picked:?}"), "Proposed([redacted])");
    read(&picked, &[Z, X]);
    let live = Generations::load_records(JOURNAL, picked.records(), 100).unwrap();
    assert!(live.permits_legacy(Z) && !live.permits_legacy(Y) && !live.permits_legacy(X));
    check(
        &live,
        A,
        &keys(8),
        ProofKind::Traffic,
        100,
        Outcome::Traffic(A),
    );
    check(&live, B, &keys(17), ProofKind::Traffic, 100, Outcome::Retry);
    let again = image
        .review()
        .unwrap()
        .apply(&image, Some(&[Z, X]))
        .unwrap();
    assert_ne!(again.records().protected, picked.records().protected);
    assert_eq!(again.decision(), picked.decision());
    let other = image.review().unwrap().apply(&image, Some(&[Y])).unwrap();
    assert_ne!(other.decision(), picked.decision());
    read(&other, &[Y]);
    let home = Generations::load_records(JOURNAL, other.records(), 100).unwrap();
    assert!(home.permits_legacy(Y));
    check(
        &home,
        B,
        &keys(17),
        ProofKind::Traffic,
        100,
        Outcome::Traffic(B),
    );
    let none = image.review().unwrap().apply(&image, Some(&[])).unwrap();
    read(&none, &[]);
    assert!(
        image
            .review()
            .unwrap()
            .apply(&image, Some(&[Y, Y]))
            .is_err()
    );
    assert!(
        Image {
            ledger: None,
            ..image
        }
        .review()
        .is_err()
    );
}

fn raw(c: Cid, extra: &str) -> String {
    format!(
        r#"{{ "fingerprint":"{}", "instance_id":"{}"{} }}"#,
        cid(c),
        INSTANCE,
        extra
    )
}

#[test]
fn keeps_original_raw_rows_order_unknown_and_empty_fields() {
    let empty = raw(
        X,
        r#", "client_label":"", "future":{ "flags":[1, 2.000, {"a":"b"}] }"#,
    );
    let absent = raw(Y, r#", "kind":"cert", "future":false"#);
    let ignored = r#"{ "kind":"other", "data":7 }"#;
    let ledger = format!("[{absent}, {ignored}, {}, {empty}]", raw(Z, ""));
    let image = input(Some(ledger.as_bytes()));
    let plan = image
        .review()
        .unwrap()
        .apply(&image, Some(&[X, Y]))
        .unwrap();
    assert_eq!(
        plan.ledger().unwrap(),
        format!("[{absent},{ignored},{empty}]").as_bytes()
    );
    read(&plan, &[Y, X]);
    for changed in [
        ledger.replace("data", "name"),
        ledger.replace("2.000", "2.0"),
        format!("{ledger} "),
    ] {
        let next = input(Some(changed.as_bytes()));
        assert!(image.review().unwrap().apply(&next, Some(&[X, Y])).is_err());
        let changed = next.review().unwrap().apply(&next, Some(&[X, Y])).unwrap();
        assert_ne!(changed.decision(), plan.decision());
    }
}

#[test]
fn malformed_or_mixed_authorization_evidence_refuses_the_complete_inventory() {
    let valid = raw(X, "");
    for wrong in [
        "null".to_string(),
        "[42]".into(),
        "".into(),
        format!("[{valid},{valid}]"),
        format!("[{}]", raw(X, r#", "fingerprint":null"#)),
        format!("[{}]", raw(X, r#", "kind":"bad","k\u0069nd":"cert""#)),
        format!("[{}]", raw(X, r#", "instance_id":"" "#)),
        format!("[{valid}]").replace(INSTANCE, "another"),
        format!("[{valid}]").replace(INSTANCE, &INSTANCE.replace('-', "")),
        format!("[{valid}]").replace(INSTANCE, &format!("-{INSTANCE}")),
        format!("[{valid}]").replace("sha256:", "sha256:A"),
        format!("[{valid}]").replace("sha256:04", "sha256:AA"),
        r#"[{"kind":"cert"}]"#.into(),
    ] {
        assert!(input(Some(wrong.as_bytes())).review().is_err());
    }
    let a = input(None);
    let b = input(Some(b"[]"));
    let missing = a.review().unwrap().apply(&a, None).unwrap();
    let empty = b.review().unwrap().apply(&b, None).unwrap();
    assert!(missing.ledger().is_none());
    assert_eq!(empty.ledger(), Some(b"[]".as_slice()));
    assert_ne!(missing.decision(), empty.decision());
    assert!(a.review().unwrap().apply(&b, None).is_err());
    let other = Image {
        target: [55; 32],
        ..a
    };
    assert!(a.review().unwrap().apply(&other, None).is_err());
    assert_ne!(
        other
            .review()
            .unwrap()
            .apply(&other, None)
            .unwrap()
            .decision(),
        missing.decision()
    );
}

#[test]
fn same_decision_retries_purge_tombstones_at_original_deadline_on_either_branch() {
    let mut old = active();
    let backup = old.records().unwrap();
    let stale = writer(&[X]);
    old.revoke(X, 11).unwrap();
    let retired = old.records().unwrap();
    let history = History::Surviving {
        target: TARGET,
        committed: sha256(&retired.history),
    };
    for fresh in [true, false] {
        let run = |now, high_water| {
            let mut image = input(None);
            image.high_water = high_water;
            image.now = now;
            if fresh {
                image.backup = Backup::Protected(&retired.protected);
                image.review().unwrap().apply(&image, None).unwrap()
            } else {
                image.ledger = Some(&stale);
                image.backup = Backup::Protected(&backup.protected);
                image.history = history;
                let stage = Staged::prepare(BIND, history, &retired, 13, &|_, _, _| true).unwrap();
                let proposal = image.reconcile(stage).unwrap();
                read(&proposal, &[]);
                proposal
            }
        };
        for (before, expired) in [
            (run(12, 10 + RETENTION), run(12, 11 + RETENTION)),
            (run(10 + RETENTION, 12), run(11 + RETENTION, 12)),
        ] {
            assert_eq!(
                parse::<KeyFile>(&before.records().protected)
                    .unwrap()
                    .entries
                    .len(),
                1
            );
            assert_eq!(before.decision(), expired.decision());
            let retained = Generations::load_records(JOURNAL, before.records(), 13).unwrap();
            check(
                &retained,
                A,
                &keys(8),
                ProofKind::Traffic,
                13,
                Outcome::Revoked(A),
            );
            let purged = Generations::load_records(JOURNAL, expired.records(), 13).unwrap();
            check(&purged, A, &keys(8), ProofKind::Traffic, 13, Outcome::Retry);
            assert!(
                parse::<KeyFile>(&expired.records().protected)
                    .unwrap()
                    .entries
                    .is_empty()
            );
        }
    }
}

#[test]
fn pending_move_and_provisional_never_reappear_in_the_written_authorizations() {
    use crate::generations::{storage::tests::signed, tests::C};
    let mut home = active();
    let (request, leaf) = signed(1);
    let child = sha256(&leaf);
    home.stage_move(A, request, B, [23; 32], &leaf, 15).unwrap();
    let ticket = home.issue(C, Z).unwrap();
    home.commit(ticket, keys(21), 16).unwrap();
    let ledger = writer(&[child, X, Z]);
    let data = home.records().unwrap();
    let image = Image {
        backup: Backup::Protected(&data.protected),
        ..input(Some(&ledger))
    };
    let review = image.review().unwrap();
    assert_eq!(review.eligible(), &BTreeSet::from([X]));
    let plan = review.apply(&image, Some(&[X])).unwrap();
    read(&plan, &[X]);
    let result = Generations::load_records(JOURNAL, plan.records(), 110).unwrap();
    check(
        &result,
        A,
        &keys(8),
        ProofKind::Traffic,
        110,
        Outcome::Traffic(A),
    );
    check(
        &result,
        C,
        &keys(21),
        ProofKind::Traffic,
        110,
        Outcome::Retry,
    );
    assert!(!result.permits_legacy(child) && !result.permits_legacy(Z));
}

#[test]
fn withdraw_at_the_last_attestation_refuses_the_entire_proposal() {
    let bytes = writer(&[X, Y]);
    let live = Cell::new(true);
    let image = Image {
        attested: &|_| live.get(),
        ..input(Some(&bytes))
    };
    let run = |withdraw: bool| {
        live.set(true);
        image.plan(|_, snapshot, now| {
            let imported = snapshot.review()?.apply(snapshot, Some(&[Y]), now)?;
            live.set(!withdraw);
            Ok(imported)
        })
    };
    read(&run(false).unwrap(), &[Y]);
    assert!(run(true).is_err());
    assert!(!live.get());
}

#[test]
fn embedded_json_cannot_supply_identity_or_row_kind() {
    let row = raw(X, r#", "kind":"cert""#);
    for token in [cid(X), INSTANCE.to_owned(), "cert".to_owned()] {
        let quoted = serde_json::to_string(&token).unwrap();
        let embedded = serde_json::to_string(&quoted).unwrap();
        let object = format!(r#"{{"$serde_json::private::RawValue":{embedded}}}"#);
        let ledger = format!("[{}]", row.replace(&quoted, &object));
        assert!(input(Some(ledger.as_bytes())).review().is_err());
    }
}

#[test]
fn restore_and_ordinary_reader_share_the_whole_ledger_depth_limit() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("link")).unwrap();
    let mut ledger = AuthorizationLedger::new(tmp.path());
    for (depth, readable) in [(125, true), (126, false)] {
        let extra = format!(r#", "future":{}0{}"#, "[".repeat(depth), "]".repeat(depth));
        let raw = format!("[{}]", raw(X, &extra));
        fs::write(ledger.authorized_clients_path(), raw.as_bytes()).unwrap();
        assert_eq!(
            matches!(ledger.read_state(), AuthorizedClientsRead::Present(_)),
            readable
        );
        assert_eq!(input(Some(raw.as_bytes())).review().is_ok(), readable);
    }
}

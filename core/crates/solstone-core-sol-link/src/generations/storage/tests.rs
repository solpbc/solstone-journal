// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::tests::{A, B, C, JOURNAL, X, Y, active, check, keys};
use super::*;
use rcgen::{CertificateParams, KeyPair, PKCS_ECDSA_P256_SHA256};
use spl_core::proof::Outcome;

pub(super) fn signed(op: u8) -> (MoveRequest, Vec<u8>) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
    let csr = CertificateParams::new(Vec::<String>::new())
        .unwrap()
        .serialize_request(&key)
        .unwrap();
    let issued = crate::ca::sign_csr(
        &crate::ca::generate_ca().unwrap(),
        &csr.pem().unwrap(),
        "Phone",
    )
    .unwrap();
    let leaf = x509_parser::pem::parse_x509_pem(issued.pem().as_bytes())
        .unwrap()
        .1
        .contents;
    let wire = MoveRequest::encode(&[op; 16], &[47; 32], csr.der().as_ref()).unwrap();
    (MoveRequest::decode(&wire).unwrap(), leaf)
}

fn reload(home: &Generations, now: u64) -> Generations {
    Generations::load_records(JOURNAL, &home.records().unwrap(), now).unwrap()
}

fn refused(records: &Records) {
    assert!(matches!(
        Generations::load_records(JOURNAL, records, 33),
        Err(Denied::Unavailable)
    ));
}

// Recompute even the outer binding to exercise semantic validation.
fn rewrite(home: &Generations, mutate: impl FnOnce(&mut HistoryFile, &mut KeyFile)) {
    let mut records = home.records().unwrap();
    let mut h = HistoryFile::read(JOURNAL, &records.history).unwrap();
    let mut k: KeyFile = parse(&records.protected).unwrap();
    mutate(&mut h, &mut k);
    records.protected = encode(&k).unwrap();
    h.digest = sha256(&records.protected);
    records.history = h.checked_bytes().unwrap();
    refused(&records);
}

#[test]
fn independently_assembled_issued_credential_is_excluded_permanently() {
    let json = |v: &[u8]| serde_json::to_string(v).unwrap();
    let jid = json(&JOURNAL);
    let revision = json(&B);
    let protected =
        format!(r#"{{"version":1,"jid":{jid},"revision":{revision},"entries":[]}}"#).into_bytes();
    let digest = json(&sha256(&protected));
    let id = json(&A);
    let cid = json(&X);
    let payload = format!(
        r#"{{"version":1,"jid":{jid},"revision":{revision},"digest":{digest},"observed":0,"rows":[[{id},{{"cid":{cid},"origin":null,"floor":true,"phase":"Issued"}}]],"removed":[],"rekeys":[],"successors":[]}}"#
    );
    let checksum = json(&sha256(payload.as_bytes()));
    let history = format!("[{checksum},{payload}]").into_bytes();
    let mut home =
        Generations::load_records(JOURNAL, &Records { history, protected }, RETENTION).unwrap();
    assert!(!home.permits_legacy(X));
    assert!(home.issue(A, Y).is_err());
    assert!(home.keys.is_empty());
}

#[test]
fn mixed_state_reopens_with_original_deadlines_and_distinct_stores() {
    let mut home = active();
    let ticket = home.issue(B, Y).unwrap();
    home.commit(ticket, keys(23), 12).unwrap();
    home.migrate(C, [11; 32], keys(25)).unwrap();
    home.migrate([8; 16], [11; 32], keys(29)).unwrap();
    home.revoke(X, 15).unwrap();
    let records = home.records().unwrap();
    assert_eq!(format!("{records:?}"), "Records([redacted])");
    let text = std::str::from_utf8(&records.history).unwrap();
    for field in [
        "dev", "mig", "d", "md", "rt", "rm", "request", "response", "replay",
    ] {
        assert!(!text.contains(&format!(r#""{field}":"#)));
    }
    let body: serde_json::Value = serde_json::from_slice(&records.protected).unwrap();
    assert!(body.get("removed").is_none() && body.get("rows").is_none());
    let tomb = body["entries"][0][1]["Tombstone"].as_object().unwrap();
    assert_eq!(
        tomb.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["reason", "at", "expires", "d", "md", "rt", "rm"])
    );
    assert_eq!(tomb["expires"], RETENTION + 15);
    let home = reload(&home, 911);
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Move,
        911,
        Outcome::Revoked(A),
    );
    check(
        &home,
        B,
        &keys(23),
        ProofKind::Traffic,
        911,
        Outcome::Traffic(B),
    );
    check(&home, C, &keys(25), ProofKind::Traffic, 911, Outcome::Retry);
    let home = reload(&home, 912);
    assert!(!home.keys.contains_key(&B) && !home.permits_legacy(Y));
    let home = reload(&home, RETENTION + 15);
    assert!(!home.keys.contains_key(&A) && !home.permits_legacy(X));
    check(
        &home,
        [8; 16],
        &keys(29),
        ProofKind::Traffic,
        RETENTION + 15,
        Outcome::Traffic([8; 16]),
    );
    let mut home = reload(&home, 12);
    assert!(home.promote(B, 12).is_err());
    assert!(home.promote([8; 16], 12) == Ok(Promotion::Enforced([11; 32])));
    let home = reload(&home, 13);
    assert!(!home.permits_legacy([11; 32]));
    check(&home, A, &keys(8), ProofKind::Traffic, 13, Outcome::Retry);
}

#[test]
fn reload_move_after_supersession_then_expire_or_promote() {
    let mut home = active();
    let (old, leaf) = signed(1);
    home.stage_move(A, old.clone(), B, [42; 32], &leaf, 15)
        .unwrap();
    let (fresh, new_leaf) = signed(2);
    home.stage_move(A, fresh.clone(), C, [43; 32], &new_leaf, 18)
        .unwrap();
    let wires = |home: &Generations| {
        home.retry(A, &fresh, 20)
            .unwrap()
            .unwrap()
            .protected_wires(A)
            .unwrap()
    };
    let saved = wires(&home);
    let home = reload(&home, 917);
    assert!(matches!(home.retry(A, &old, 917), Err(Denied::Replay)));
    assert!(wires(&home) == saved);
    let file: KeyFile = parse(&home.records().unwrap().protected).unwrap();
    assert!(file.entries.len() == 2 && file.entries.iter().all(|(id, _)| *id != B));
    let expired = reload(&home, 918);
    assert!(!expired.keys.contains_key(&C));
    assert!(matches!(
        reload(&expired, 16).retry(A, &fresh, 16),
        Err(Denied::Replay)
    ));
    let mut home = home;
    home.promote(C, 917).unwrap();
    let mut home = reload(&home, 918);
    let file: KeyFile = parse(&home.records().unwrap().protected).unwrap();
    assert!(matches!(
        file.entries[1],
        (C, Entry::Live { replay: None, .. })
    ));
    check(
        &home,
        A,
        &keys(8),
        ProofKind::Traffic,
        918,
        Outcome::Revoked(A),
    );
    home.revoke(X, 919).unwrap();
    let home = reload(&home, 920);
    assert!(!home.permits_legacy(sha256(&leaf)) && !home.permits_legacy(sha256(&new_leaf)));
    assert!(matches!(
        home.lookup(C, ProofKind::Traffic, 920),
        Lookup::Retired(..)
    ));
}

#[test]
fn reject_torn_or_foreign_records_even_for_history_only_edits() {
    let mut home = active();
    let mut records = home.records().unwrap();
    assert!(Generations::load_records(B, &records, 12).is_err());
    home.revoke(Y, 12).unwrap();
    let mut newer = home.records().unwrap();
    std::mem::swap(&mut records.protected, &mut newer.protected);
    refused(&records);
    refused(&newer);
    let mut records = home.records().unwrap();
    records.history.pop();
    refused(&records);
    let mut records = home.records().unwrap();
    records.protected.pop();
    refused(&records);
    let mut records = home.records().unwrap();
    let start = records.history.iter().position(|b| *b == b'{').unwrap() + 1;
    records
        .history
        .splice(start..start, br#""version":1,"#.iter().copied());
    assert!(serde_json::from_slice::<serde_json::Value>(&records.history).is_ok());
    refused(&records);
    rewrite(&home, |h, _| h.version += 1);
    rewrite(&home, |_, k| k.version += 1);
    rewrite(&home, |_, k| k.jid = B);
    rewrite(&home, |_, k| k.revision[0] ^= 1);
    rewrite(&home, |_, k| k.entries.clear());
    rewrite(&home, |h, _| h.rows.push(h.rows[0]));
    rewrite(&home, |h, _| h.removed.push(Y));
    rewrite(&home, |_, k| {
        k.entries
            .push(parse(&encode(&k.entries[0]).unwrap()).unwrap())
    });
    rewrite(&home, |h, _| h.removed.push(X));
    rewrite(&home, |h, k| {
        h.rows[0].1.floor = false;
        let Entry::Live { floor, .. } = &mut k.entries[0].1 else {
            panic!()
        };
        *floor = false;
    });
    home.revoke(X, 18).unwrap();
    rewrite(&home, |_, k| k.entries.clear());
    rewrite(&home, |h, _| h.removed.retain(|cid| *cid != X));
    rewrite(&home, |_, k| {
        let Entry::Tombstone { expires, .. } = &mut k.entries[0].1 else {
            panic!()
        };
        *expires += 1;
    });
}

#[test]
fn reject_inconsistent_lineage() {
    let mut home = active();
    let (request, leaf) = signed(9);
    home.stage_move(A, request, B, [24; 32], &leaf, 16).unwrap();
    home.promote(B, 17).unwrap();
    rewrite(&home, |h, _| {
        h.rows[1].1.origin.as_mut().unwrap().parent = C
    });
    rewrite(&home, |h, _| h.removed.push(X));
    rewrite(&home, |h, _| h.rows[1].1.origin = None);
    rewrite(&home, |h, _| {
        h.rows.push((
            C,
            Record {
                cid: X,
                origin: None,
                floor: true,
                phase: Phase::Unknown,
            },
        ))
    });
    rewrite(&home, |h, k| {
        let mut row = h.rows[1].1;
        row.cid = Y;
        row.origin.as_mut().unwrap().operation_hash[0] ^= 1;
        h.rows.push((C, row));
        k.entries.push((
            C,
            Entry::Live {
                cid: Y,
                floor: true,
                phase: Phase::Active,
                dev: [1; 32],
                mig: [2; 32],
                replay: None,
                staging: None,
            },
        ));
    });
}

#[test]
fn revoked_successor_still_required_after_purge() {
    let mut home = active();
    let (request, leaf) = signed(9);
    home.stage_move(A, request, B, [24; 32], &leaf, 16).unwrap();
    home.promote(B, 17).unwrap();
    home.revoke(sha256(&leaf), 18).unwrap();
    let home = reload(&home, RETENTION + 18);
    let home = reload(&home, RETENTION + 19);
    rewrite(&home, |h, _| h.rows[1].1.origin = None);
    rewrite(&home, |h, _| {
        h.rows[1].1.origin.as_mut().unwrap().promoted = false
    });
}

#[test]
fn reject_orphaned_migration_after_pairing_expires() {
    let mut home = active();
    let ticket = home.issue(B, Y).unwrap();
    home.commit(ticket, keys(11), 20).unwrap();
    let home = reload(&home, 920);
    assert!(!home.permits_legacy(Y));
    rewrite(&home, |h, _| h.rows[1].1.floor = false);
}

#[test]
fn reject_cycle_with_one_promoted_successor_per_replaced_parent() {
    let mut home = active();
    let (request, leaf) = signed(9);
    home.stage_move(A, request, B, [24; 32], &leaf, 16).unwrap();
    home.promote(B, 17).unwrap();
    let home = reload(&home, RETENTION + 17);
    rewrite(&home, |h, k| {
        h.rows[0].1.origin = Some(Relation {
            parent: B,
            promoted: true,
            operation_hash: [90; 32],
        });
        h.rows[1].1.phase = Phase::Purged(Retirement::Replaced, 18);
        k.entries.clear();
    });
}

fn tamper(home: &Generations, change: impl FnOnce(&mut PendingMove)) {
    rewrite(home, |_, k| {
        let Entry::Live {
            replay: Some(p), ..
        } = &mut k.entries[1].1
        else {
            panic!()
        };
        change(p);
    });
}

#[test]
fn reject_replay_corruption_and_mismatched_signed_material() {
    let mut home = active();
    let (request, leaf) = signed(10);
    home.stage_move(A, request.clone(), B, [24; 32], &leaf, 16)
        .unwrap();
    tamper(&home, |p| p.parent = C);
    tamper(&home, |p| p.request.push(0));
    tamper(&home, |p| p.response.push(0));
    rewrite(&home, |h, _| {
        h.rows[1].1.origin.as_mut().unwrap().operation_hash[0] ^= 1
    });
    rewrite(&home, |_, k| {
        let Entry::Live { mig, .. } = &mut k.entries[0].1 else {
            panic!()
        };
        mig[0] ^= 1;
    });
    rewrite(&home, |_, k| {
        let Entry::Live { dev, .. } = &mut k.entries[1].1 else {
            panic!()
        };
        dev[0] ^= 1;
    });
    // These receipts and derived keys are internally consistent. The leaf
    // must still match the signed request and the signature must verify.
    let (wrong, _) = signed(11);
    let mut damaged = request.csr().to_vec();
    *damaged.last_mut().unwrap() ^= 1;
    let bad =
        MoveRequest::decode(&MoveRequest::encode(&[12; 16], &[47; 32], &damaged).unwrap()).unwrap();
    for invalid in [wrong, bad] {
        let mut other = active();
        other
            .stage_move(A, invalid, B, [24; 32], &leaf, 16)
            .unwrap();
        refused(&other.records().unwrap());
    }
}

#[test]
fn detect_changed_exclusions_and_live_key_without_changing_revision() {
    let mut home = active();
    home.revoke(Y, 12).unwrap();
    let (request, leaf) = signed(8);
    home.stage_move(A, request, B, [32; 32], &leaf, 16).unwrap();
    home.expire(916);
    for change in 0..3 {
        let mut records = home.records().unwrap();
        let (checksum, mut h): ([u8; 32], HistoryFile) = parse(&records.history).unwrap();
        let mut file: KeyFile = parse(&records.protected).unwrap();
        match change {
            0 => h.removed[0][0] ^= 1,
            1 => h.rows[1].1.origin.as_mut().unwrap().operation_hash[0] ^= 1,
            _ => {
                let Entry::Live { dev, .. } = &mut file.entries[0].1 else {
                    panic!()
                };
                dev[0] ^= 1;
            }
        }
        records.history = encode(&(checksum, h)).unwrap();
        records.protected = encode(&file).unwrap();
        refused(&records);
    }
}

#[test]
fn unpromoted_move_cannot_become_a_parent_even_after_revocation() {
    let mut home = active();
    for (op, id) in [(8, B), (9, C)] {
        let (request, leaf) = signed(op);
        home.stage_move(A, request, id, [32; 32], &leaf, 16)
            .unwrap();
    }
    home.revoke(X, 19).unwrap();
    for now in [20, RETENTION + 19] {
        let home = reload(&home, now);
        rewrite(&home, |h, _| {
            h.rows[1].1.origin.as_mut().unwrap().parent = C
        });
    }
}

const Z: Cid = [9; 32];

#[test]
fn undecided_child_follows_issuer_until_owner_keeps_both() {
    let mut h = Generations::new(JOURNAL);
    assert!(h.legacy_issue(X, X).is_err());
    h.legacy_issue(X, Y).unwrap();
    h.legacy_issue(X, Y).unwrap();
    assert!(h.legacy_issue(Z, Y).is_err());
    assert!(h.issue(A, X).is_err() && h.issue(A, Y).is_err());
    assert!(h.legacy_choice(Y, Some(Y), 1).is_err());
    let mut other = reload(&h, 2);
    let removed = other.revoke(X, 3).unwrap();
    assert_eq!(removed.certificates, BTreeSet::from([X, Y]));
    assert!(other.legacy_choice(Y, None, 4).is_err());
    assert!(other.legacy_issue(X, Y).is_err());
    assert!(!reload(&other, 5).permits_legacy(Y));

    let kept = h.legacy_choice(Y, None, 3).unwrap();
    assert!(kept.generations.is_empty() && kept.certificates.is_empty());
    h.legacy_issue(X, Y).unwrap();
    let mut both = reload(&h, 4);
    assert_eq!(both.revoke(X, 5).unwrap().certificates, BTreeSet::from([X]));
    assert!(reload(&both, 6).permits_legacy(Y));
    h.legacy_choice(Y, Some(X), 5).unwrap();
    assert!(!h.permits_legacy(X));
    assert!(h.legacy_issue(X, Y).is_err());
    assert!(h.legacy_choice(Z, Some(X), 6).is_err());
    assert_eq!(
        reload(&h, 7).revoke(X, 7).unwrap().certificates,
        BTreeSet::from([X, Y])
    );
}

#[test]
fn replacement_retires_only_selected_pending_migration_without_floor_transfer() {
    let mut h = Generations::new(JOURNAL);
    h.legacy_issue(X, Y).unwrap();
    h.migrate(A, Z, keys(11)).unwrap();
    h.migrate(B, Z, keys(15)).unwrap();
    assert!(h.legacy_choice(Y, Some(Z), u64::MAX).is_err());
    assert!(h.permits_legacy(Z));
    for now in [6, 7, 6 + RETENTION] {
        h = reload(&h, now);
        let effect = h.legacy_choice(Y, Some(Z), now).unwrap();
        assert_eq!(effect.certificates, BTreeSet::from([Z]));
        assert_eq!(effect.generations, BTreeSet::from([A, B]));
        assert!(!h.permits_legacy(Z) && h.permits_legacy(X) && h.permits_legacy(Y));
        assert!(h.promote(B, now).is_err() && h.migrate(C, Z, keys(22)).is_err());
        assert!(!h.history.rows[&B].floor);
        assert!(matches!(
            h.history.rows[&B].phase,
            Phase::Retired(Retirement::Replaced, 6) | Phase::Purged(Retirement::Replaced, 6)
        ));
        for kind in [ProofKind::Traffic, ProofKind::Move] {
            check(&h, A, &keys(11), kind, now, Outcome::Retry);
            check(
                &h,
                B,
                &keys(15),
                kind,
                now,
                if now < 6 + RETENTION {
                    Outcome::Revoked(B)
                } else {
                    Outcome::Retry
                },
            );
        }
    }
    let mut independent = reload(&h, RETENTION + 9);
    assert_eq!(
        independent.revoke(X, RETENTION + 9).unwrap().certificates,
        BTreeSet::from([X])
    );
    assert!(independent.permits_legacy(Y));
    assert_eq!(
        h.revoke(Z, RETENTION + 10).unwrap().certificates,
        BTreeSet::from([Y, Z])
    );
    let h = reload(&h, RETENTION + 11);
    assert!(h.permits_legacy(X) && !h.permits_legacy(Y));
    assert!(matches!(
        h.history.rows[&B].phase,
        Phase::Purged(Retirement::Replaced, 6)
    ));
}

#[test]
fn enforced_target_including_pending_move_refused_but_promoted_chooser_keeps_source_choice() {
    let mut h = Generations::new(JOURNAL);
    h.legacy_issue(X, Y).unwrap();
    h.migrate(A, Y, keys(16)).unwrap();
    h.promote(A, 7).unwrap();
    assert!(h.legacy_choice(Z, Some(Y), 8).is_err());
    assert!(h.legacy_issue(Y, Z).is_err() && h.legacy_issue(X, Y).is_err());
    let (request, leaf) = signed(16);
    let cid = sha256(&leaf);
    h.stage_move(A, request, B, [21; 32], &leaf, 9).unwrap();
    assert!(h.legacy_choice(Z, Some(Y), 10).is_err());
    assert!(h.legacy_choice(Z, Some(cid), 10).is_err());
    h.legacy_choice(Y, Some(X), 11).unwrap();
    h = reload(&h, 12);
    h.promote(B, 12).unwrap();
    assert!(h.legacy_choice(Y, Some(Z), 13).is_err());
    h = reload(&h, 12 + RETENTION);
    let removed = h.revoke(X, 13 + RETENTION).unwrap();
    assert_eq!(removed.generations, BTreeSet::from([A, B]));
    assert_eq!(removed.certificates, BTreeSet::from([X, Y, cid]));
    assert!(reload(&h, 14 + RETENTION).permits_legacy(Z));
}

#[test]
fn pending_and_replacement_cycle_ends_at_visited_cid_without_touching_issuer() {
    let mut h = Generations::new(JOURNAL);
    h.legacy_issue(X, Y).unwrap();
    h.legacy_issue(Y, Z).unwrap();
    h.legacy_choice(Y, Some(Z), 2).unwrap();
    assert!(!h.permits_legacy(Z));
    assert!(h.permits_legacy(Y));
    for root in [Y, Z] {
        let mut reopened = reload(&h, 3);
        assert_eq!(
            reopened.revoke(root, 4).unwrap().certificates,
            BTreeSet::from([Y, Z])
        );
        assert!(reload(&reopened, 5).permits_legacy(X));
    }
}

#[test]
fn pre_upgrade_choice_records_retirement_without_manufacturing_an_issuer() {
    let mut h = Generations::new(JOURNAL);
    h.legacy_choice(Y, Some(X), 4).unwrap();
    h.legacy_choice(Y, Some(Z), 5).unwrap();
    h = reload(&h, 6);
    assert!(h.history.rekeys.is_empty());
    assert!(h.issue(A, Y).is_err() && h.legacy_issue([29; 32], Y).is_err());
    assert_eq!(h.revoke(Y, 7).unwrap().certificates, BTreeSet::from([Y]));
    assert_eq!(h.revoke(X, 8).unwrap().certificates, BTreeSet::from([X, Y]));
    assert!(!reload(&h, 9).permits_legacy(Z));
}

#[test]
fn corruption_cannot_orphan_retirement_or_loosen_removal() {
    let mut h = Generations::new(JOURNAL);
    h.legacy_issue(X, Y).unwrap();
    h.migrate(A, Z, keys(22)).unwrap();
    h.legacy_choice(Y, Some(Z), 2).unwrap();
    let records = h.records().unwrap();
    let body: serde_json::Value = serde_json::from_slice(&records.protected).unwrap();
    for key in ["rekeys", "successors", "removed"] {
        assert!(body.get(key).is_none());
    }
    rewrite(&h, |f, _| f.rekeys.push(f.rekeys[0]));
    rewrite(&h, |f, _| f.successors.push(f.successors[0]));
    rewrite(&h, |f, _| f.successors.clear());
    rewrite(&h, |f, _| f.successors[0].1 = Z);
    rewrite(&h, |f, _| f.rekeys[0].1.pending = true);
    rewrite(&h, |f, _| {
        f.rekeys.push((
            X,
            Rekey {
                issuer: Y,
                pending: false,
            },
        ))
    });
    rewrite(&h, |f, _| f.rows[0].1.floor = true);
    rewrite(&h, |f, _| f.removed.push(Z));
    rewrite(&active(), |f, _| f.successors.push((X, Y)));
    let mut pending = Generations::new(JOURNAL);
    pending.legacy_issue(X, Y).unwrap();
    rewrite(&pending, |f, _| f.removed.push(X));
}

#[test]
fn replacement_requires_a_chooser_that_could_have_been_admitted() {
    let mut h = Generations::new(JOURNAL);
    let ticket = h.issue(A, X).unwrap();
    let contradict = |f: &mut HistoryFile, _: &mut KeyFile| f.successors.push((Z, X));
    rewrite(&h, contradict);
    h.commit(ticket, keys(9), 4).unwrap();
    rewrite(&h, contradict);
    let expired = reload(&h, 4 + PROVISIONAL);
    rewrite(&expired, contradict);
    h.promote(A, 5).unwrap();
    let (request, leaf) = signed(41);
    let cid = sha256(&leaf);
    h.stage_move(A, request, B, [23; 32], &leaf, 6).unwrap();
    let premature = |f: &mut HistoryFile, _: &mut KeyFile| f.successors.push((Y, cid));
    rewrite(&h, premature);
    rewrite(&reload(&h, 6 + PROVISIONAL), premature);
    let mut revoked = reload(&h, 7);
    revoked.revoke(cid, 8).unwrap();
    rewrite(&revoked, premature);
    rewrite(&reload(&revoked, 8 + RETENTION), premature);

    h.legacy_choice(X, Some(Z), 7).unwrap();
    h.promote(B, 8).unwrap();
    h.legacy_choice(cid, Some(Y), 9).unwrap();
    let mut reopened = reload(&h, 10);
    assert_eq!(
        reopened.revoke(Z, 11).unwrap().certificates,
        BTreeSet::from([Z, X, cid])
    );
    let mut purged = reload(&reopened, 11 + RETENTION);
    assert_eq!(
        purged.revoke(Y, 12 + RETENTION).unwrap().certificates,
        BTreeSet::from([Y, cid])
    );
}

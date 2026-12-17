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

fn reload(home: &Generations, observed: u64) -> Generations {
    let bytes = home.encode_state(observed).unwrap();
    let (decoded, seen) = Generations::decode_state(JOURNAL, &bytes).unwrap();
    assert_eq!(seen, observed);
    decoded
}

fn rewrite(home: &Generations, mutate: impl FnOnce(&mut StateFile)) {
    let bytes = home.encode_state(30).unwrap();
    let (_, mut file): ([u8; 32], StateFile) = parse(&bytes).unwrap();
    mutate(&mut file);
    let mutated = encode(&(sha256(&encode(&file).unwrap()), file)).unwrap();
    assert!(matches!(
        Generations::decode_state(JOURNAL, &mutated),
        Err(Denied::Unavailable)
    ));
}

#[test]
fn single_file_round_trips_and_enforces_deadlines() {
    let mut home = active();
    let ticket = home.issue(B, Y).unwrap();
    home.commit(ticket, keys(23), 12).unwrap();
    home.migrate(C, [11; 32], keys(25)).unwrap();
    home.migrate([8; 16], [11; 32], keys(29)).unwrap();
    home.revoke(X, 15).unwrap();
    let mut reloaded = reload(&home, 20);
    assert!(!reloaded.rows.contains_key(&C));
    check(
        &reloaded,
        A,
        &keys(8),
        ProofKind::Move,
        911,
        Outcome::Revoked(A),
    );
    check(
        &reloaded,
        B,
        &keys(23),
        ProofKind::Traffic,
        911,
        Outcome::Traffic(B),
    );
    assert!(reloaded.expire(912));
    assert!(!reloaded.rows.contains_key(&B));
    assert!(reloaded.expire(RETENTION + 15));
    assert!(!reloaded.rows.contains_key(&A));
    assert_eq!(
        reloaded.promote([8; 16], RETENTION + 15),
        Ok(Promotion::Enforced([11; 32]))
    );
    assert!(!reloaded.permits_legacy([11; 32]));
}

#[test]
fn reload_move_and_reopen_after_revoking_in_flight_move() {
    let mut home = active();
    let (op, leaf) = signed(1);
    let moved = Moved::issue(&op, B, [42; 32], &leaf).unwrap();
    let child_keys = moved.parents(&op, &keys(8).mig, &JOURNAL).unwrap();
    home.stage_move(A, op.clone(), B, [42; 32], &leaf, 15)
        .unwrap();
    let mut reloaded = reload(&home, 20);
    assert!(reloaded.retry(A, &op, 20).unwrap().is_some());
    reloaded.revoke(X, 25).unwrap();
    // Reopening with a Retired(Revoked) child whose origin.promoted == false must succeed.
    let reopened = reload(&reloaded, 25);
    assert!(matches!(
        reopened.rows[&B].phase,
        Phase::Retired(Retirement::Revoked, 25)
    ));
    check(
        &reopened,
        B,
        &child_keys,
        ProofKind::Traffic,
        30,
        Outcome::Revoked(B),
    );
    check(
        &reopened,
        B,
        &child_keys,
        ProofKind::Move,
        30,
        Outcome::Revoked(B),
    );
}

#[test]
fn reject_corrupt_foreign_unknown_and_invalid_states() {
    let mut home = active();
    let (op, leaf) = signed(3);
    home.stage_move(A, op, B, [42; 32], &leaf, 15).unwrap();
    let bytes = home.encode_state(20).unwrap();

    // Wrong jid, bad checksum, trailing whitespace (non-canonical), unknown field.
    assert!(matches!(
        Generations::decode_state([99; 16], &bytes),
        Err(Denied::Unavailable)
    ));
    let mut flipped = bytes.clone();
    flipped[10] ^= 1;
    assert!(Generations::decode_state(JOURNAL, &flipped).is_err());
    let mut padded = bytes.clone();
    padded.push(b' ');
    assert!(Generations::decode_state(JOURNAL, &padded).is_err());

    // Unknown field with valid checksum is rejected by deny_unknown_fields.
    let (_, file): ([u8; 32], StateFile) = parse(&bytes).unwrap();
    let mut body = String::from_utf8(encode(&file).unwrap()).unwrap();
    assert_eq!(body.pop(), Some('}'));
    body.push_str(",\"extra\":true}");
    let unknown = format!(
        "[{},{body}]",
        serde_json::to_string(&sha256(body.as_bytes())).unwrap()
    );
    assert!(Generations::decode_state(JOURNAL, unknown.as_bytes()).is_err());

    rewrite(&home, |f| f.version = 2);
    rewrite(&home, |f| {
        f.rows
            .push((A, StoredRow::from_row(&home.rows[&A]).unwrap()));
    });
    rewrite(&home, |f| {
        f.rows[1].1.cid = f.rows[0].1.cid;
    });
    rewrite(&home, |f| {
        f.rows[0].1.floor = false;
    });
    rewrite(&home, |f| {
        f.rows[1].1.origin.as_mut().unwrap().parent = C;
    });
    rewrite(&home, |f| {
        let StoredSecret::Live { replay, .. } = &mut f.rows[1].1.secret else {
            panic!()
        };
        *replay = None;
    });
    rewrite(&home, |f| {
        f.rows[0].1.origin = Some(Relation {
            promoted: true,
            parent: A,
            parent_cid: X,
            operation_hash: [0; 32],
        });
    });
}

#[test]
fn malformed_staging_on_active_row_fails_closed() {
    let mut home = active();
    home.rows.get_mut(&A).unwrap().staging = Some(Staging {
        label: "Phone".into(),
        platform: Some("ios".into()),
        client_label: None,
        role: String::new(),
        at: 10,
    });
    assert!(Generations::decode_state(JOURNAL, &home.encode_state(12).unwrap()).is_ok());
    rewrite(&home, |f| {
        let StoredSecret::Live {
            staging: Some(stage),
            ..
        } = &mut f.rows[0].1.secret
        else {
            panic!()
        };
        stage.role = "admin".into();
    });
    rewrite(&home, |f| {
        let StoredSecret::Live {
            staging: Some(stage),
            ..
        } = &mut f.rows[0].1.secret
        else {
            panic!()
        };
        stage.at = u64::MAX;
    });
}

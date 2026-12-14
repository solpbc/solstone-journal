// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::tests::writer;
use super::*;
use crate::generations::tests::{B, JOURNAL, X, Y, active, keys};

const MARKED: &[u8] = br#"{"spl_backup_version":1}"#;
fn selection<'a>(keys: &'a [u8], ledger: Option<&'a [u8]>, record: &'a [u8]) -> Selected<'a> {
    Selected {
        snapshot: [8; 32],
        jid: JOURNAL,
        settings: MARKED,
        ledger,
        artifacts: Artifacts::Present {
            protected: keys,
            consistency: record,
        },
    }
}

#[test]
fn requires_positive_absence_and_verified_pre_marker_settings() {
    let keys = Generations::new(JOURNAL).records().unwrap().protected;
    let record = encode(&Consistency::new(JOURNAL, &keys, None)).unwrap();
    let mut snapshot = selection(&keys, None, &record);
    assert!(snapshot.verify(&|_| false).is_err());
    assert!(snapshot.verify(&|_| true).is_ok());
    for bad in [
        br#"{"spl_backup_version":1,"spl_backup_version":1}"#.as_slice(),
        br#"{"spl_backup_version":"1"}"#,
        br#"{"spl_backup_version":{"$serde_json::private::RawValue":"1"}}"#,
        br#"{"backup":{"keys":[{"version":null,"version":2}]}}"#,
        br#"{"spl_backup_version":2}"#,
        br#"{"spl_backup_version":null}"#,
        b"[]",
        b"",
    ] {
        assert!(marked(bad).is_err());
    }
    snapshot.ledger = Some(b"[]");
    assert!(snapshot.verify(&|_| true).is_err());
    snapshot.settings = b"{}";
    assert!(snapshot.verify(&|_| true).is_err());
    snapshot.artifacts = Artifacts::Absent;
    assert!(matches!(
        snapshot.verify(&|_| true),
        Ok(Backup::VerifiedLegacy)
    ));
    snapshot.settings = MARKED;
    assert!(snapshot.verify(&|_| true).is_err());
}

#[test]
fn same_snapshot_requires_exact_files_and_semantically_complete_ledger() {
    let mut home = active();
    home.migrate(B, Y, keys(17)).unwrap();
    let protected = home.records().unwrap().protected;
    let ledger = writer(&[X, Y]);
    let record = encode(&Consistency::new(JOURNAL, &protected, Some(&ledger))).unwrap();
    let selected = selection(&protected, Some(&ledger), &record);
    let original = Image {
        binding: Binding {
            jid: JOURNAL,
            snapshot: selected.snapshot,
            operation: [6; 32],
            revision: [7; 32],
        },
        history: History::Absent,
        target: [4; 32],
        ledger: Some(&ledger),
        backup: Backup::Protected(&protected),
        now: 100,
        high_water: 0,
        attested: &|_| true,
    };
    assert!(selected.matches(&original, &|_| true));
    let mut other = Image { ..original };
    other.binding.snapshot = [2; 32];
    assert!(!selected.matches(&other, &|_| true));
    for ids in [[X], [Y]] {
        let missing = writer(&ids);
        let matching = encode(&Consistency::new(JOURNAL, &protected, Some(&missing))).unwrap();
        assert!(
            selection(&protected, Some(&missing), &matching)
                .verify(&|_| true)
                .is_err()
        );
    }
    for which in 0..4 {
        let mut p = protected.clone();
        let mut l = ledger.clone();
        let mut r = record.clone();
        match which {
            0 => p.push(b' '),
            1 => l.push(b' '),
            2 => r.push(b' '),
            _ => {}
        }
        let mut cut = selection(&p, Some(&l), &r);
        if which == 3 {
            cut.jid[0] ^= 1;
        }
        assert!(cut.verify(&|_| true).is_err());
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn empty_confirmation_cap_and_prior_replacement_exclude_stale_certificates() {
    let ledger = writer(&[X]);
    let mut home = Generations::new(JOURNAL);
    home.history.confirmed = Some(BTreeSet::new());
    let mut p = home.records().unwrap().protected;
    assert!(prepare(&home, &p, Some(&ledger)).is_err());
    home.legacy_pair(X).unwrap();
    p = home.records().unwrap().protected;
    assert!(prepare(&home, &p, Some(&ledger)).is_ok());
    home.history.successors.insert(X, Y);
    assert!(prepare(&home, &p, Some(&ledger)).is_err());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn dropped_generations_cannot_return_as_legacy_after_expiry_or_move() {
    use crate::generations::{
        storage::tests::signed,
        tests::{A, C},
    };
    let mut home = active();
    let issued = home.issue(B, Y).unwrap();
    home.commit(issued, keys(9), 100).unwrap();
    let before = writer(&[X, Y]);
    assert!(prepare(&home, &home.records().unwrap().protected, Some(&before)).is_ok());
    home.expire(1010);
    assert!(prepare(&home, &home.records().unwrap().protected, Some(&before)).is_err());
    let (request, leaf) = signed(1);
    let child = sha256(&leaf);
    home.stage_move(A, request, C, [8; 32], &leaf, 1011)
        .unwrap();
    let both = writer(&[X, child]);
    assert!(prepare(&home, &home.records().unwrap().protected, Some(&both)).is_ok());
    let (other, leaf) = signed(2);
    let id = [111; 16];
    home.stage_move(A, other, id, [9; 32], &leaf, 1012).unwrap();
    assert!(prepare(&home, &home.records().unwrap().protected, Some(&both)).is_err());
    home.promote(id, 1013).unwrap();
    let new = sha256(&leaf);
    let after = home.records().unwrap().protected;
    assert!(prepare(&home, &after, Some(&writer(&[X, new]))).is_err());
    let current = writer(&[new]);
    let record = prepare(&home, &after, Some(&current)).unwrap();
    assert!(
        selection(&after, Some(&current), &record)
            .verify(&|_| true)
            .is_ok()
    );
}

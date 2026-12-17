// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use admission::pairing::persist::stage_pair;
use spl_home::Persistence;

fn names() -> Staging {
    Staging {
        label: "Private label".into(),
        client_label: Some("Private hint".into()),
        platform: Some("linux".into()),
        role: String::new(),
        at: 0,
    }
}

fn fixture() -> (Memory, ProofView, Issued) {
    let mut s = Memory::ready();
    migrate(&mut s, B, Y, keys(21), 2).unwrap();
    promote(&mut s, B, 3).unwrap();
    let view = start_view(&mut s, 4).unwrap();
    let ticket = s.pair();
    (s, view, ticket)
}

fn persist(s: &mut Memory, ticket: Issued, seed: u8, now: u64) -> Persistence {
    let ready = recover(s, now, false).unwrap();
    stage_pair(s, ready, ticket, keys(seed), names(), Ok(now))
}

fn staged() -> Memory {
    let (mut s, view, ticket) = fixture();
    assert!(persist(&mut s, ticket, 9, 10) == Persistence::Stored);
    assert!(
        view.rows
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .rows
            .values()
            .all(|r| r.staging.is_none())
    );
    assert!(contains_names(&s.state));
    s
}

fn contains_names(file: &File) -> bool {
    String::from_utf8_lossy(file.stable.as_ref().unwrap()).contains("Private ")
}

#[test]
fn publication_resumes_siblings_only_after_reconciliation() {
    for fault in [Publication::Unpublished, Publication::Uncertain] {
        for survives in [false, true] {
            let (mut s, view, ticket) = fixture();
            s.fail(1, fault);
            let result = persist(&mut s, ticket, 9, 10);
            if fault == Publication::Unpublished {
                assert!(result == Persistence::NoWrite);
                let fresh = issue(&mut s, [44; 16], [55; 32], 11).unwrap();
                assert!(persist(&mut s, fresh, 83, 12) == Persistence::Stored);
            } else {
                assert!(result == Persistence::Uncertain);
                assert!(view.rows.lock().unwrap().is_none());
            }
            s.crash(survives);
            let present = fault == Publication::Uncertain && survives;
            s.assert_survivor(present);
            inspect(&mut s, 101, |home, _| {
                assert!(home.rows.contains_key(&B));
                assert_eq!(
                    home.rows.get(&A).is_some_and(|r| r.staging.is_some()),
                    present
                );
                Ok(())
            })
            .unwrap();
        }
    }
}

#[test]
fn original_deadline_and_rewind_discard_provisional_only() {
    for when in [9, 910] {
        let mut s = staged();
        s.crash(false);
        inspect(&mut s, 909, |home, _| {
            let stage = home.rows[&A].staging.as_ref().unwrap();
            assert_eq!(stage.at, 10);
            assert_eq!(stage.label, "Private label");
            assert_eq!(stage.client_label.as_deref(), Some("Private hint"));
            assert_eq!(stage.platform.as_deref(), Some("linux"));
            Ok(())
        })
        .unwrap();
        s.fail(1, Publication::Unpublished);
        assert!(inspect(&mut s, when, |_, _| Ok(())).is_err());
        assert!(s.clock.fenced.contains(&A));
        s.crash(false);
        let probe = if when == 910 { 910 } else { 11 };
        inspect(&mut s, probe, |home, _| {
            assert!(home.rows.contains_key(&B));
            if when == 910 {
                assert!(!home.rows.contains_key(&A));
            }
            Ok(())
        })
        .unwrap();
        if when == 910 {
            assert!(!contains_names(&s.state));
        }
    }
    let mut s = staged();
    revoke(&mut s, X, 11).unwrap();
    assert!(!contains_names(&s.state));
}

#[test]
fn rewind_never_discards_active_row_and_corrupt_staging_fails_closed() {
    let mut s = staged();
    change(&mut s, 11, |home, now| home.promote_locked(A, now)).unwrap();
    // Wall clock rewind before staging.at must NOT discard the Active row.
    inspect(&mut s, 5, |home, _| {
        assert_eq!(home.rows[&A].phase, Phase::Active);
        assert!(!home.permits_legacy(X));
        Ok(())
    })
    .unwrap();

    // Corrupting staging role on Active fails closed without modifying stored state.
    let bytes = s.state.visible.clone().unwrap();
    let (_, mut file): ([u8; 32], StateFile) = parse(&bytes).unwrap();
    for (id, row) in &mut file.rows {
        if *id == A {
            let StoredSecret::Live {
                staging: Some(stage),
                ..
            } = &mut row.secret
            else {
                panic!()
            };
            stage.role = "invalid".into();
        }
    }
    let tampered = encode(&(sha256(&encode(&file).unwrap()), file)).unwrap();
    s.state.write(&tampered, Publication::Durable);
    let writes = s.writes;
    assert!(inspect(&mut s, 12, |_, _| Ok(())).is_err());
    assert_eq!(s.writes, writes);
    assert_eq!(s.state.stable.as_deref(), Some(tampered.as_slice()));
}

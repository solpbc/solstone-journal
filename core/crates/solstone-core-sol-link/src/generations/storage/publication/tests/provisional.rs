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
    assert!(view.has_key(A) && view.has_key(B));
    assert!(
        view.rows
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .staged
            .is_empty()
    );
    assert!(!contains_names(&s.history));
    assert!(contains_names(&s.protected));
    s
}

fn contains_names(file: &File) -> bool {
    String::from_utf8_lossy(file.stable.as_ref().unwrap()).contains("Private ")
}

#[test]
fn publication_resumes_siblings_only_after_reconciliation() {
    for n in 1..=3 {
        for fault in [Publication::Unpublished, Publication::Uncertain] {
            for survives in [false, true] {
                let (mut s, view, ticket) = fixture();
                s.fail(n, fault);
                let result = persist(&mut s, ticket, 9, 10);
                let definite = n == 1 || (n == 2 && fault == Publication::Unpublished);
                if definite {
                    assert!(result == Persistence::NoWrite);
                    assert!(!view.has_key(A) && view.has_key(B));
                    let fresh = issue(&mut s, [44; 16], [55; 32], 11).unwrap();
                    assert!(persist(&mut s, fresh, 83, 12) == Persistence::Stored);
                } else {
                    assert!(result == Persistence::Uncertain);
                    assert!(view.rows.lock().unwrap().is_none());
                }
                s.crash(survives);
                let present = n == 3 || (!definite && survives);
                s.assert_survivor(present);
                inspect(&mut s, 101, |home, _| {
                    assert!(home.keys.contains_key(&B));
                    assert_eq!(home.staged.contains_key(&A), present);
                    Ok(())
                })
                .unwrap();
            }
        }
    }
}

#[test]
fn original_deadline_and_rewind_survive_reopen() {
    for when in [9, 910] {
        let mut s = staged();
        s.crash(false);
        inspect(&mut s, 909, |home, _| {
            assert_eq!(home.staged[&A].at, 10);
            assert_eq!(home.staged[&A].label, "Private label");
            assert_eq!(
                home.staged[&A].client_label.as_deref(),
                Some("Private hint")
            );
            assert_eq!(home.staged[&A].platform.as_deref(), Some("linux"));
            assert!(matches!(
                home.lookup(A, ProofKind::Move, 909),
                Lookup::Unknown
            ));
            Ok(())
        })
        .unwrap();
        s.fail(2, Publication::Unpublished);
        assert!(inspect(&mut s, when, |_, _| Ok(())).is_err());
        assert!(s.clock.fenced.contains(&A));
        s.crash(false);
        inspect(&mut s, 11, |home, _| {
            assert!(home.keys.contains_key(&B));
            assert!(!home.keys.contains_key(&A));
            Ok(())
        })
        .unwrap();
        assert!(!contains_names(&s.protected));
        s.crash(false);
        s.assert_survivor(false);
    }
    let mut s = staged();
    revoke(&mut s, X, 11).unwrap();
    assert!(!contains_names(&s.protected));
    s.crash(false);
    inspect(&mut s, 12, |home, t| {
        assert!(matches!(
            home.lookup(A, ProofKind::Traffic, t),
            Lookup::Retired(..)
        ));
        Ok(())
    })
    .unwrap();
}

#[test]
fn damaged_staging_does_not_override_record_integrity() {
    for committed in [false, true] {
        let mut s = staged();
        if committed {
            change(&mut s, 11, |home, now| home.promote_locked(A, now)).unwrap();
        }
        let mut file: KeyFile = parse(s.protected.visible.as_ref().unwrap()).unwrap();
        for (id, entry) in &mut file.entries {
            if *id == A {
                let Entry::Live {
                    staging: Some(value),
                    ..
                } = entry
                else {
                    panic!()
                };
                if committed {
                    value["at"] = (1_u64 << 63).into();
                } else {
                    value["role"] = "invalid".into();
                }
            }
        }
        let protected = encode(&file).unwrap();
        s.protected.write(&protected, Publication::Durable);
        let writes = s.writes;
        assert!(inspect(&mut s, 12, |_, _| Ok(())).is_err());
        assert_eq!(s.writes, writes);
        let Manifest::Committed(mut h) =
            Manifest::read(JOURNAL, s.history.visible.as_ref().unwrap()).unwrap()
        else {
            panic!()
        };
        h.digest = sha256(&protected);
        s.history.write(
            &Manifest::Committed(h).bytes().unwrap(),
            Publication::Durable,
        );
        s.assert_survivor(false);
        assert!(!contains_names(&s.protected));
        s.crash(false);
        s.assert_survivor(false);
        inspect(&mut s, 102, |home, _| {
            assert!(matches!(
                home.lookup(A, ProofKind::Move, 102),
                Lookup::Unknown
            ));
            assert!(home.keys.contains_key(&B));
            Ok(())
        })
        .unwrap();
    }
}

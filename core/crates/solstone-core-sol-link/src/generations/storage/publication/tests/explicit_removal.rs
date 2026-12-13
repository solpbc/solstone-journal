// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use explicit::{Authority::*, Refusal as Why, Selection, revoke_selected};

const CALLER: Cid = [15; 32];

#[test]
fn enforced_descendant_protects_the_entire_selection_from_legacy() {
    for stale in [true, false] {
        for caller in [Local, Keyed(CALLER)] {
            let mut s = Memory::ready();
            legacy_issue(&mut s, X, Y, 3).unwrap();
            if stale {
                legacy_choice(&mut s, Y, Some(X), 4).unwrap();
            }
            migrate(&mut s, A, Y, keys(4), 5).unwrap();
            promote(&mut s, A, 6).unwrap();
            migrate(&mut s, B, CALLER, keys(5), 7).unwrap();
            promote(&mut s, B, 8).unwrap();
            let v = start_view(&mut s, 9).unwrap();
            let req = |authority| Selection {
                authority,
                cid: X,
                listed: !stale,
                current_only: false,
            };
            let before = s.writes;
            assert_eq!(
                revoke_selected(&mut s, &v, req(Legacy([18; 32])), 10, || true, |_| panic!()).err(),
                Some(Why::Forbidden)
            );
            if stale {
                // The predecessor may still be listed if cleanup stopped.
                for listed in [true, false] {
                    assert_eq!(
                        revoke_selected(
                            &mut s,
                            &v,
                            Selection {
                                current_only: true,
                                listed,
                                ..req(caller)
                            },
                            11,
                            || true,
                            |_| panic!()
                        )
                        .err(),
                        Some(Why::Missing)
                    );
                }
            }
            assert_eq!(s.writes, before);
            let removed = revoke_selected(
                &mut s,
                &v,
                req(caller),
                12,
                || true,
                |r| assert_eq!(r.certificates, [X, Y].into()),
            )
            .unwrap();
            assert_eq!(removed.generations, [A].into());
            let writes = s.writes;
            let mut joined = false;
            revoke_selected(
                &mut s,
                &v,
                Selection {
                    listed: false,
                    ..req(caller)
                },
                130,
                || true,
                |_| joined = true,
            )
            .unwrap();
            assert!(joined);
            assert_eq!(s.writes, writes);
            s.crash(false);
            inspect(&mut s, 131, |home, _| {
                assert!(home.removed(X) && home.removed(Y));
                assert!(home.history.rows[&A].phase == Phase::Retired(Retirement::Revoked, 12));
                assert!(home.may_choose(CALLER, true));
                Ok(())
            })
            .unwrap();
        }
    }
}

#[test]
fn no_authority_from_missing_target_or_old_view() {
    let mut s = Memory::ready();
    let old = start_view(&mut s, 2).unwrap();
    let view = start_view(&mut s, 3).unwrap();
    let writes = s.writes;
    for (v, listed, current, why) in [
        (&old, true, true, Why::Unavailable),
        (&view, true, false, Why::Unavailable),
        (&view, false, true, Why::Missing),
    ] {
        let req = Selection {
            authority: Local,
            cid: X,
            listed,
            current_only: false,
        };
        assert_eq!(
            revoke_selected(&mut s, v, req, 4, || current, |_| panic!()).err(),
            Some(why)
        );
    }
    assert_eq!(s.writes, writes);
    inspect(&mut s, 6, |home, _| home.fresh_cid(X)).unwrap();
}

#[test]
fn uncertain_revocation_fences_exactly_the_exposed_set_until_recovery() {
    for n in 1..=3 {
        for survives in [true, false] {
            let mut s = Memory::ready();
            legacy_issue(&mut s, X, Y, 3).unwrap();
            migrate(&mut s, A, Y, keys(3), 4).unwrap();
            let v = start_view(&mut s, 6).unwrap();
            s.fail(n, Publication::Uncertain);
            let mut fenced = false;
            let req = Selection {
                authority: Legacy(X),
                cid: X,
                listed: true,
                current_only: false,
            };
            assert_eq!(
                revoke_selected(
                    &mut s,
                    &v,
                    req,
                    7,
                    || true,
                    |r| {
                        assert_eq!(r.certificates, [X, Y].into());
                        fenced = true;
                    }
                )
                .err(),
                Some(Why::Unavailable)
            );
            assert_eq!(fenced, n >= 2);
            assert!(inspect_legacy(&mut s, &v, 8, |_| ()).is_err());
            s.crash(survives);
            inspect(&mut s, 10, |h, _| {
                let gone = n == 3 || (n == 2 && survives);
                assert_eq!(h.removed(X), gone);
                assert_eq!(h.removed(Y), gone);
                assert_eq!(h.permits_legacy(Y), !gone);
                Ok(())
            })
            .unwrap();
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use explicit::{Authority::*, Refusal as Why, Selection, revoke_selected};

const CALLER: Cid = [15; 32];

#[test]
fn enforced_device_protects_selection_from_legacy_and_revokes_pending_move() {
    for caller in [Local, Keyed(CALLER)] {
        let mut s = Memory::ready();
        migrate(&mut s, A, X, keys(4), 5).unwrap();
        promote(&mut s, A, 6).unwrap();
        let (op, leaf) = crate::generations::storage::tests::signed(1);
        let child = sha256(&leaf);
        stage_move(&mut s, A, op, [7; 16], [9; 32], &leaf, 7).unwrap();
        migrate(&mut s, B, CALLER, keys(5), 8).unwrap();
        promote(&mut s, B, 9).unwrap();
        let v = start_view(&mut s, 10).unwrap();
        let req = |authority| Selection {
            authority,
            cid: X,
            listed: true,
            current_only: false,
        };
        let before = s.writes;
        assert_eq!(
            revoke_selected(&mut s, &v, req(Legacy([18; 32])), 11, || true, |_| panic!()).err(),
            Some(Why::Forbidden)
        );
        assert_eq!(s.writes, before);
        let removed = revoke_selected(
            &mut s,
            &v,
            req(caller),
            12,
            || true,
            |r| assert_eq!(r.certificates, [X, child].into()),
        )
        .unwrap();
        assert_eq!(removed.generations, [A, [7; 16]].into());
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
            assert!(home.removed(X) && home.removed(child));
            assert!(home.rows[&A].phase == Phase::Retired(Retirement::Revoked, 12));
            assert!(home.may_choose(CALLER, true));
            Ok(())
        })
        .unwrap();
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
fn uncertain_revocation_fences_affected_set() {
    for survives in [true, false] {
        let mut s = Memory::ready();
        migrate(&mut s, A, X, keys(3), 4).unwrap();
        let v = start_view(&mut s, 6).unwrap();
        s.fail(1, Publication::Uncertain);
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
                    assert_eq!(r.certificates, [X].into());
                    fenced = true;
                }
            )
            .err(),
            Some(Why::Unavailable)
        );
        assert!(fenced);
        assert!(inspect_legacy(&mut s, &v, 8, |_| ()).is_err());
        s.crash(survives);
        inspect(&mut s, 10, |h, _| {
            assert_eq!(h.removed(X), survives);
            assert_eq!(h.permits_legacy(X), !survives);
            Ok(())
        })
        .unwrap();
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use spl_core::proof::{Auth, Pending, ProofKind, Refusal};

#[test]
fn proof_view_tracks_reopen_and_rejects_a_different_home() {
    let f = Fixture::new();
    let first = f.initialized();
    let view = first
        .with_lock(false, |store| {
            let ticket = tx::issue(store, A, X, 2).unwrap();
            tx::commit(store, ticket, keys(9), 3).unwrap();
            tx::start_view(store, 4).unwrap()
        })
        .unwrap();
    let make = |key| {
        let (_, wire) = Pending::begin(ProofKind::Traffic, A, [7; 32], &keys(key).dev).unwrap();
        Auth::decode(&wire, [7; 32]).unwrap()
    };
    let reopened = f.home();
    assert!(reopened.screen(&view, 5, &make(9)).is_ok());
    assert!(matches!(
        reopened.screen(&view, 5, &make(8)),
        Err(Refusal::Unknown)
    ));
    let second = Fixture::new();
    assert!(matches!(
        second.initialized().screen(&view, 5, &make(9)),
        Err(Refusal::Unavailable)
    ));
    reopened
        .with_lock(false, |store| {
            assert!(matches!(
                first.screen(&view, 6, &make(9)),
                Err(Refusal::Unavailable)
            ));
            tx::revoke(store, X, 7).unwrap();
        })
        .unwrap();
    assert!(first.screen(&view, 8, &make(9)).is_ok());
    let replacement = reopened
        .with_lock(false, |store| tx::start_view(store, 9))
        .unwrap()
        .unwrap();
    assert!(matches!(
        first.screen(&view, 9, &make(9)),
        Err(Refusal::Unavailable)
    ));
    assert!(first.screen(&replacement, 9, &make(9)).is_ok());
}

#[test]
fn proof_view_rejected_screens_still_observe_expiry() {
    for busy in 0..3 {
        let f = Fixture::new();
        let home = f.initialized();
        let old = home
            .with_lock(false, |store| {
                let ticket = tx::issue(store, A, X, 2).unwrap();
                tx::commit(store, ticket, keys(9), 3).unwrap();
                tx::start_view(store, 4).unwrap()
            })
            .unwrap();
        let (_, wire) = Pending::begin(ProofKind::Traffic, A, [7; 32], &keys(9).dev).unwrap();
        let auth = Auth::decode(&wire, [7; 32]).unwrap();
        let replacement = f
            .home()
            .with_lock(false, |s| tx::start_view(s, 5))
            .unwrap()
            .unwrap();
        assert!(home.screen(&replacement, 902, &auth).is_ok());
        if busy == 2 {
            f.home()
                .with_lock(false, |s| {
                    tx::inspect(s, 902, |_, _| {
                        assert!(matches!(
                            home.screen(&replacement, 903, &auth),
                            Err(Refusal::Unavailable)
                        ));
                        Ok(())
                    })
                })
                .unwrap()
                .unwrap();
        } else if busy == 1 {
            f.home()
                .with_lock(false, |_| {
                    assert!(matches!(
                        home.screen(&replacement, 903, &auth),
                        Err(Refusal::Unavailable)
                    ));
                })
                .unwrap();
        } else {
            assert!(matches!(
                home.screen(&old, 903, &auth),
                Err(Refusal::Unavailable)
            ));
        }
        assert!(!replacement.has_key(A));
        assert!(matches!(
            home.screen(&replacement, 902, &auth),
            Err(Refusal::Unknown)
        ));
        home.with_lock(false, |store| {
            tx::inspect(store, 902, |state, now| {
                assert_eq!(now, 903);
                assert!(!state.keys.contains_key(&A));
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
    }
}

#[test]
fn proof_view_separates_roots_with_the_same_committed_jid() {
    let f = Fixture::new();
    let first = f.initialized();
    let mut other = Fixture::new();
    for path in ["link/state.json", "link/ca/cert.pem", "link/ca/private.pem"] {
        fs::copy(f.journal.join(path), other.journal.join(path)).unwrap();
    }
    other.jid = f.jid;
    let view = first
        .with_lock(false, |store| {
            let ticket = tx::issue(store, A, X, 2).unwrap();
            tx::commit(store, ticket, keys(9), 3).unwrap();
            tx::start_view(store, 4).unwrap()
        })
        .unwrap();
    let (_, wire) = Pending::begin(ProofKind::Traffic, A, [7; 32], &keys(9).dev).unwrap();
    let auth = Auth::decode(&wire, [7; 32]).unwrap();
    assert!(f.home().screen(&view, 5, &auth).is_ok());
    for (root, account) in [
        (&f.journal, &other.account),
        (&other.journal, &f.account),
        (&other.journal, &other.account),
    ] {
        let different = HomeFiles::open(root, account, f.jid).unwrap();
        assert!(matches!(
            different.screen(&view, 6, &auth),
            Err(Refusal::Unavailable)
        ));
    }
    let different = other.initialized();
    assert!(matches!(
        first.screen(&view, 7, &auth),
        Err(Refusal::Unavailable)
    ));
    assert!(matches!(
        different.screen(&view, 7, &auth),
        Err(Refusal::Unavailable)
    ));
    let fresh = first
        .with_lock(false, |s| tx::start_view(s, 8))
        .unwrap()
        .unwrap();
    assert!(first.screen(&fresh, 9, &auth).is_ok());
}

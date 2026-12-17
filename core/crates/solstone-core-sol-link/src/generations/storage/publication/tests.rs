// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::tests::{A, B, JOURNAL, X, Y, keys};

#[derive(Default, Clone)]
pub(super) struct File {
    pub(super) visible: Option<Vec<u8>>,
    pub(super) stable: Option<Vec<u8>>,
}

impl File {
    pub(super) fn write(&mut self, bytes: &[u8], outcome: Publication) -> Publication {
        if outcome != Publication::Unpublished {
            self.visible = Some(bytes.to_vec());
        }
        if outcome == Publication::Durable {
            self.stable.clone_from(&self.visible);
        }
        outcome
    }

    pub(super) fn crash(&mut self, survives: bool) {
        if survives {
            self.stable.clone_from(&self.visible);
        }
        self.visible.clone_from(&self.stable);
    }
}

#[derive(Default, Clone)]
pub(super) struct Memory {
    pub(super) clock: HomeClock,
    pub(super) state: File,
    pub(super) writes: usize,
    pub(super) begins: usize,
    pub(super) fault: Option<(usize, Publication)>,
    pub(super) read_failed: bool,
}

impl Memory {
    fn before(&mut self) -> Publication {
        self.writes += 1;
        self.fault
            .filter(|(n, _)| *n == self.writes)
            .map_or(Publication::Durable, |(_, o)| o)
    }

    pub(super) fn fail(&mut self, n: usize, outcome: Publication) {
        self.fault = Some((self.writes + n, outcome));
    }

    pub(super) fn crash(&mut self, survives: bool) {
        self.clock = HomeClock::default();
        self.state.crash(survives);
        self.fault = None;
        self.read_failed = false;
    }

    pub(super) fn ready() -> Self {
        let mut store = Self::default();
        let _ = start_view(&mut store, 1).unwrap();
        store
    }

    pub(super) fn pair(&mut self) -> Issued {
        issue(self, A, X, 5).unwrap()
    }

    pub(super) fn assert_survivor(&mut self, present: bool) {
        inspect(self, 100, |home, _| {
            assert_eq!(home.rows.contains_key(&A), present);
            assert_eq!(!home.permits_legacy(X), present);
            assert_eq!(
                matches!(home.lookup(A, ProofKind::Traffic, 909), Lookup::Live { .. }),
                present
            );
            assert!(matches!(
                home.lookup(A, ProofKind::Traffic, 910),
                Lookup::Unknown
            ));
            Ok(())
        })
        .unwrap();
    }
}

impl LockedRecords for Memory {
    fn clock(&mut self) -> &mut HomeClock {
        &mut self.clock
    }

    fn view_root(&self) -> Option<solstone_core_journal_io::ObjectIdentity> {
        None
    }

    fn jid(&self) -> Id {
        JOURNAL
    }

    fn read(&mut self) -> Result<Option<Vec<u8>>> {
        self.begins += 1;
        if self.read_failed {
            return Err(BAD);
        }
        Ok(self.state.visible.clone())
    }

    fn write(&mut self, bytes: &[u8]) -> Publication {
        let outcome = self.before();
        self.state.write(bytes, outcome)
    }
}

pub(super) fn auth(id: Id) -> Auth {
    let (_, wire) =
        spl_core::proof::Pending::begin(ProofKind::Traffic, id, [91; 32], &keys(9).dev).unwrap();
    Auth::decode(&wire, [91; 32]).unwrap()
}

#[test]
fn commit_disposition_and_recovery_on_single_write() {
    for failure in [Publication::Unpublished, Publication::Uncertain] {
        for survives in [false, true] {
            let mut store = Memory::ready();
            let ticket = store.pair();
            assert_eq!(store.writes, 1);
            store.fail(1, failure);
            let expected = if failure == Publication::Unpublished {
                Failure::NoWrite
            } else {
                Failure::Uncertain
            };
            assert_eq!(commit(&mut store, ticket, keys(9), 10), Err(expected));
            store.crash(survives);
            store.assert_survivor(failure == Publication::Uncertain && survives);
        }
    }
}

#[test]
fn start_view_resets_watermark_and_fence_for_in_place_restore() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    let t1_snapshot = store.state.stable.clone().unwrap();

    // Advance to T2 (observed = 5000) and revoke A.
    let _v2 = start_view(&mut store, 5000).unwrap();
    store.clock.fenced.insert(A);
    revoke(&mut store, X, 5000).unwrap();

    // In-place restore of T1 with wall = 200 (still before T1's 910 deadline).
    store.state.visible = Some(t1_snapshot.clone());
    store.state.stable = Some(t1_snapshot);
    let v_restored = start_view(&mut store, 200).unwrap();
    assert!(store.clock.fenced.is_empty());
    assert_eq!(store.clock.latest(), 200);
    assert!(
        store
            .clock
            .screen(JOURNAL, &v_restored, 200, &auth(A))
            .is_ok()
    );

    // In-place restore of T0 (absent file) re-initializes empty state cleanly.
    store.state.visible = None;
    store.state.stable = None;
    let _v0 = start_view(&mut store, 50).unwrap();
    assert!(store.state.stable.is_some());
    inspect(&mut store, 50, |home, _| {
        assert!(home.rows.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn failed_purge_fences_expired_handle_until_retry() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    store.fail(1, Publication::Unpublished);
    assert!(inspect(&mut store, 910, |_, _| Ok(())).is_err());
    assert!(store.clock.fenced.contains(&A));
    assert!(matches!(
        verify(&mut store, 910, auth(A)),
        Err(Refusal::Unknown)
    ));
    // Subsequent inspect clears fence and persists deletion.
    inspect(&mut store, 910, |home, _| {
        assert!(home.rows.is_empty());
        Ok(())
    })
    .unwrap();
    assert!(store.clock.fenced.is_empty());
}

#[test]
fn legacy_only_revocation_writes_nothing() {
    let mut store = Memory::ready();
    let writes = store.writes;
    let removed = revoke(&mut store, Y, 10).unwrap();
    assert_eq!(removed.certificates, BTreeSet::from([Y]));
    assert!(removed.generations.is_empty());
    assert_eq!(store.writes, writes);
}

#[cfg(all(
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod decisions;
mod explicit_removal;
mod provisional;
mod screening;

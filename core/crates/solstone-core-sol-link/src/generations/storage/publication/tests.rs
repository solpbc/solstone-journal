// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::tests::{A, B, JOURNAL, X, Y, keys};

#[derive(Default, Clone)]
struct File {
    visible: Option<Vec<u8>>,
    stable: Option<Vec<u8>>,
}

impl File {
    fn write(&mut self, bytes: &[u8], outcome: Publication) -> Publication {
        if outcome != Publication::Unpublished {
            self.visible = Some(bytes.to_vec());
        }
        if outcome == Publication::Durable {
            self.stable.clone_from(&self.visible);
        }
        outcome
    }
    fn crash(&mut self, survives: bool) {
        if survives {
            self.stable.clone_from(&self.visible);
        }
        self.visible.clone_from(&self.stable);
    }
}

#[derive(Default, Clone)]
struct Memory {
    clock: HomeClock,
    history: File,
    protected: File,
    writes: usize,
    begins: usize,
    fault: Option<(usize, Publication)>,
    barrier_failed: bool,
    advance_at_barrier: Option<u64>,
    read_failed: bool,
}

impl Memory {
    fn before(&mut self) -> Publication {
        self.writes += 1;
        self.fault
            .filter(|(n, _)| *n == self.writes)
            .map_or(Publication::Durable, |(_, o)| o)
    }
    fn fail(&mut self, n: usize, outcome: Publication) {
        self.fault = Some((self.writes + n, outcome));
    }
    fn crash(&mut self, survives: bool) {
        self.clock = HomeClock::default();
        self.history.crash(survives);
        self.protected.crash(survives);
        self.fault = None;
        self.barrier_failed = false;
    }
    fn ready() -> Self {
        let mut store = Self::default();
        initialize(&mut store, 1).unwrap();
        store
    }
    fn pair(&mut self) -> Issued {
        issue(self, A, X, 5).unwrap()
    }
    fn assert_survivor(&mut self, present: bool) {
        inspect(self, 100, |home, _| {
            assert!(!home.permits_legacy(X));
            assert_eq!(home.keys.contains_key(&A), present);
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
    fn view_roots(&self) -> Option<[solstone_core_journal_io::ObjectIdentity; 2]> {
        None
    }
    fn jid(&self) -> Id {
        JOURNAL
    }
    fn history(&mut self) -> Result<Option<Vec<u8>>> {
        self.begins += 1;
        Ok(self.history.visible.clone())
    }
    fn protected(&mut self) -> Result<Option<Vec<u8>>> {
        if self.read_failed {
            return Err(BAD);
        }
        Ok(self.protected.visible.clone())
    }
    fn write_history(&mut self, bytes: &[u8]) -> Publication {
        let outcome = self.before();
        self.history.write(bytes, outcome)
    }
    fn write_protected(&mut self, bytes: &[u8]) -> Publication {
        let outcome = self.before();
        self.protected.write(bytes, outcome)
    }
    fn barrier(&mut self) -> Result<()> {
        if let Some(now) = self.advance_at_barrier.take() {
            self.clock.watermark().advance(now);
        }
        if self.barrier_failed {
            return Err(BAD);
        }
        self.history.stable.clone_from(&self.history.visible);
        self.protected.stable.clone_from(&self.protected.visible);
        Ok(())
    }
}

#[test]
fn commit_disposition_and_recovery_at_each_write() {
    for n in 1..=3 {
        for failure in [Publication::Unpublished, Publication::Uncertain] {
            for survives in [false, true] {
                let mut store = Memory::ready();
                let ticket = store.pair();
                store.fail(n, failure);
                let expected = if n == 1 || (n == 2 && failure == Publication::Unpublished) {
                    Failure::NoWrite
                } else {
                    Failure::Uncertain
                };
                assert_eq!(commit(&mut store, ticket, keys(9), 10), Err(expected));
                store.crash(survives);
                let present = n == 3 || (n == 2 && failure == Publication::Uncertain && survives);
                store.assert_survivor(present);
                store.crash(false);
                store.assert_survivor(present);
            }
        }
    }
}

#[test]
fn failed_barrier_preserves_both_choices_even_on_a_second_crash() {
    for survives in [false, true] {
        let mut store = Memory::ready();
        let ticket = store.pair();
        store.fail(2, Publication::Uncertain);
        assert_eq!(
            commit(&mut store, ticket, keys(9), 10),
            Err(Failure::Uncertain)
        );
        store.barrier_failed = true;
        let before = store.writes;
        for _ in 0..2 {
            assert!(inspect(&mut store, 12, |_, _| Ok(())).is_err());
            assert_eq!(store.writes, before);
        }
        store.crash(survives);
        store.assert_survivor(survives);
    }
}

#[test]
fn durable_choice_precedes_recovery_finalization() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    store.fail(2, Publication::Uncertain);
    assert!(commit(&mut store, ticket, keys(9), 10).is_err());
    store.fail(1, Publication::Unpublished);
    assert!(inspect(&mut store, 12, |_, _| Ok(())).is_err());
    store.crash(false);
    store.assert_survivor(true);
}

#[test]
fn bootstrap_exception_is_narrow() {
    let mut store = Memory::default();
    assert!(inspect(&mut store, 0, |_, _| Ok(())).is_err());
    store.read_failed = true;
    assert!(initialize(&mut store, 0).is_err());
    assert_eq!(store.writes, 0);
    store.read_failed = false;
    store.fail(2, Publication::Unpublished);
    assert!(initialize(&mut store, 1).is_err());
    store.crash(false);
    assert!(inspect(&mut store, 1, |_, _| Ok(())).is_err());
    initialize(&mut store, 1).unwrap();
    let mut orphan = store.clone();
    orphan.history = File::default();
    assert!(initialize(&mut orphan, 2).is_err());
    orphan = store.clone();
    orphan.protected = File::default();
    assert!(initialize(&mut orphan, 2).is_err());
    store.fail(2, Publication::Unpublished);
    assert!(matches!(issue(&mut store, A, X, 2), Err(Failure::NoWrite)));
    let Manifest::Prepared { proposed, .. } =
        Manifest::read(JOURNAL, store.history.visible.as_ref().unwrap()).unwrap()
    else {
        panic!()
    };
    store.history.visible = Some(
        Manifest::Prepared {
            previous: None,
            proposed,
        }
        .bytes()
        .unwrap(),
    );
    store.protected = File::default();
    assert!(initialize(&mut store, 2).is_err());
}

#[test]
fn mixed_journal_corruption_and_unmatched_prepare_deny_use() {
    let mut store = Memory::ready();
    let empty = store.protected.clone();
    let ticket = store.pair();
    store.fail(3, Publication::Unpublished);
    assert_eq!(
        commit(&mut store, ticket, keys(9), 10),
        Err(Failure::Uncertain)
    );
    let mut bad = store.clone();
    bad.protected = empty;
    assert!(inspect(&mut bad, 11, |_, _| Ok(())).is_err());
    let mut bad = store.clone();
    bad.history.visible.as_mut().unwrap().pop();
    assert!(inspect(&mut bad, 11, |_, _| Ok(())).is_err());
    let bytes = store.history.visible.as_ref().unwrap();
    assert!(Manifest::read(B, bytes).is_err());
    let Manifest::Prepared {
        previous: Some(old),
        proposed: new,
        ..
    } = Manifest::read(JOURNAL, bytes).unwrap()
    else {
        panic!()
    };
    assert!(old.digest != new.digest && old.revision != new.revision);
    let text = std::str::from_utf8(bytes).unwrap();
    for field in ["dev", "mig", "request", "response", "replay"] {
        assert!(!text.contains(&format!(r#""{field}":"#)));
    }
}

#[test]
fn expired_credentials_disappear_durably_before_use() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    for failure in [Publication::Unpublished, Publication::Uncertain] {
        let mut store = store.clone();
        store.fail(2, failure);
        assert!(inspect(&mut store, 910, |_, _| Ok(())).is_err());
        store.crash(false);
        store.fail(2, Publication::Unpublished);
        assert!(inspect(&mut store, 909, |_, _| Ok(())).is_err());
        store.crash(false);
        store.assert_survivor(false);
        store.crash(false);
        store.assert_survivor(false);
        let file: KeyFile = parse(store.protected.visible.as_ref().unwrap()).unwrap();
        assert!(file.entries.is_empty());
    }
}

#[test]
fn each_change_uses_the_latest_committed_history() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    let stale = store.protected.visible.clone();
    revoke(&mut store, Y, 6).unwrap();
    assert!(store.protected.visible != stale);
    commit(&mut store, ticket, keys(9), 10).unwrap();
    assert!(matches!(
        promote(&mut store, A, 11),
        Ok(Promotion::Paired(X))
    ));
    let before = store.writes;
    assert!(matches!(
        promote(&mut store, A, 12),
        Ok(Promotion::Existing)
    ));
    assert_eq!(store.writes, before);
    store.crash(false);
    assert!(matches!(
        migrate(&mut store, B, Y, keys(5), 13),
        Err(Failure::Refused(Denied::Ineligible))
    ));
    revoke(&mut store, X, 14).unwrap();
    store.crash(false);
    inspect(&mut store, 15, |home, _| {
        assert!(!home.permits_legacy(X) && !home.permits_legacy(Y));
        assert!(matches!(
            home.lookup(A, ProofKind::Traffic, 15),
            Lookup::Retired(..)
        ));
        Ok(())
    })
    .unwrap();
}

#[test]
fn retry_of_visible_first_prepare_requires_durability_and_authority() {
    let mut store = Memory::default();
    store.fail(1, Publication::Uncertain);
    assert!(initialize(&mut store, 1).is_err());
    assert!(store.history.stable.is_none());
    store.fail(3, Publication::Unpublished);
    assert!(initialize(&mut store, 2).is_err());
    store.crash(false);
    assert!(store.history.stable.is_some() && store.protected.stable.is_some());
    assert!(inspect(&mut store, 1, |_, _| Ok(())).is_err());
    initialize(&mut store, 1).unwrap();
    inspect(&mut store, 1, |_, now| {
        assert_eq!(now, 2);
        Ok(())
    })
    .unwrap();
}

fn auth(id: Id) -> Auth {
    let (_, wire) =
        spl_core::proof::Pending::begin(ProofKind::Traffic, id, [33; 32], &keys(9).dev).unwrap();
    Auth::decode(&wire, [33; 32]).unwrap()
}

#[test]
fn failed_purge_fences_expired_handle_until_retry() {
    for outcome in [Publication::Unpublished, Publication::Uncertain] {
        let mut store = Memory::ready();
        let ticket = store.pair();
        commit(&mut store, ticket, keys(9), 10).unwrap();
        for now in [910, 909] {
            store.fail(1, outcome);
            assert!(matches!(
                verify(&mut store, now, auth(A)),
                Err(Refusal::Unknown)
            ));
        }
        store.read_failed = true;
        assert!(matches!(
            verify(&mut store, 909, auth(A)),
            Err(Refusal::Unknown)
        ));
        assert!(matches!(
            verify(&mut store, 909, auth(B)),
            Err(Refusal::Unavailable)
        ));
        store.read_failed = false;
        store.assert_survivor(false);
        store.crash(false);
        store.assert_survivor(false);
    }
}

#[test]
fn first_cleanup_failure_and_total_memory_loss() {
    for survives in [false, true] {
        let mut store = Memory::ready();
        let ticket = store.pair();
        commit(&mut store, ticket, keys(9), 10).unwrap();
        store.fail(1, Publication::Uncertain);
        assert!(matches!(
            verify(&mut store, 910, auth(A)),
            Err(Refusal::Unknown)
        ));
        store.crash(survives);
        // No trace plus clock rollback can extend the original window.
        store.assert_survivor(!survives);
        assert!(matches!(
            verify(&mut store, 910, auth(A)),
            Err(Refusal::Unknown)
        ));
        store.crash(false);
        store.assert_survivor(false);
    }
}

#[test]
fn visible_finalization_must_survive_loss_of_volatile_writes() {
    for bootstrap in [false, true] {
        let mut store = Memory::default();
        if bootstrap {
            store.fail(3, Publication::Uncertain);
            assert!(initialize(&mut store, 1).is_err());
        } else {
            initialize(&mut store, 1).unwrap();
            let ticket = store.pair();
            store.fail(3, Publication::Uncertain);
            assert_eq!(
                commit(&mut store, ticket, keys(9), 10),
                Err(Failure::Uncertain)
            );
        }
        store.barrier_failed = true;
        assert!(inspect(&mut store, 12, |_, _| -> Result<()> { panic!() }).is_err());
        store.barrier_failed = false;
        if bootstrap {
            initialize(&mut store, 13).unwrap();
        } else {
            store.assert_survivor(true);
        }
        store.crash(false);
        inspect(&mut store, 14, |home, _| {
            assert_eq!(home.keys.contains_key(&A), !bootstrap);
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn prior_half_preserves_latest_time_after_recovery_and_restart() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    revoke(&mut store, Y, 1000).unwrap();
    store.crash(false);
    commit(&mut store, ticket, keys(9), 10).unwrap();
    store.crash(false);
    inspect(&mut store, 9, |home, now| {
        assert_eq!(now, 1000);
        assert!(home.history.rows[&A].phase == Phase::Provisional(1900));
        Ok(())
    })
    .unwrap();
    store.fail(2, Publication::Unpublished);
    assert!(matches!(revoke(&mut store, X, 1100), Err(Failure::NoWrite)));
    store.crash(false);
    inspect(&mut store, 7, |_, now| {
        assert_eq!(now, 1100);
        Ok(())
    })
    .unwrap();
    store.crash(false);
    promote(&mut store, A, 5).unwrap();
    let (request, leaf) = super::super::tests::signed(4);
    stage_move(&mut store, A, request, B, [41; 32], &leaf, 8).unwrap();
    store.crash(false);
    inspect(&mut store, 9, |home, now| {
        assert_eq!(now, 1100);
        assert!(home.history.rows[&B].phase == Phase::Moving(2000));
        Ok(())
    })
    .unwrap();
    promote(&mut store, B, 6).unwrap();
    revoke(&mut store, sha256(&leaf), 4).unwrap();
    store.crash(false);
    inspect(&mut store, 3, |home, now| {
        assert_eq!(now, 1100);
        assert!(home.history.rows[&A].phase == Phase::Retired(Retirement::Replaced, 1100));
        assert!(home.history.rows[&B].phase == Phase::Retired(Retirement::Revoked, 1100));
        Ok(())
    })
    .unwrap();
    inspect(&mut store, 1100 + RETENTION, |home, _| {
        assert!(home.keys.is_empty());
        Ok(())
    })
    .unwrap();
    store.crash(false);
    store.assert_survivor(false);
}

#[test]
fn failed_read_cannot_discard_time_in_the_running_process() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    assert!(verify(&mut store, 909, auth(A)).is_ok());
    store.read_failed = true;
    assert!(matches!(
        verify(&mut store, 910, auth(A)),
        Err(Refusal::Unavailable)
    ));
    store.read_failed = false;
    assert!(matches!(
        verify(&mut store, 909, auth(A)),
        Err(Refusal::Unknown)
    ));
    assert!(promote(&mut store, A, 909).is_err());
}

#[test]
fn move_and_tombstone_purges_survive_rewind() {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(9), 10).unwrap();
    promote(&mut store, A, 11).unwrap();
    let (request, leaf) = super::super::tests::signed(9);
    stage_move(&mut store, A, request.clone(), B, [32; 32], &leaf, 20).unwrap();
    let moved = super::super::Moved::issue(&request, B, [32; 32], &leaf).unwrap();
    let parents = moved.parents(&request, &keys(9).mig, &JOURNAL).unwrap();
    let successor = |cb| {
        let (_, wire) =
            spl_core::proof::Pending::begin(ProofKind::Traffic, B, cb, &parents.dev).unwrap();
        Auth::decode(&wire, cb).unwrap()
    };
    assert!(matches!(
        verify(&mut store, 919, successor([72; 32])),
        Ok(Verified::Live(_))
    ));
    store.fail(2, Publication::Unpublished);
    assert!(matches!(
        verify(&mut store, 920, successor([73; 32])),
        Err(Refusal::Unknown)
    ));
    store.crash(false);
    assert!(promote(&mut store, B, 919).is_err());
    store.crash(false);
    inspect(&mut store, 919, |home, now| {
        assert!(!home.keys.contains_key(&B));
        assert!(matches!(home.retry(A, &request, now), Err(Denied::Replay)));
        Ok(())
    })
    .unwrap();
    revoke(&mut store, X, 921).unwrap();
    assert!(matches!(
        verify(&mut store, 920 + RETENTION, auth(A)),
        Ok(Verified::Revoked(_))
    ));
    store.fail(2, Publication::Unpublished);
    assert!(matches!(
        verify(&mut store, 921 + RETENTION, auth(A)),
        Err(Refusal::Unknown)
    ));
    store.crash(false);
    assert!(matches!(
        verify(&mut store, 920 + RETENTION, auth(A)),
        Err(Refusal::Unknown)
    ));
    store.crash(false);
    assert!(matches!(
        verify(&mut store, 921, auth(A)),
        Err(Refusal::Unknown)
    ));
    let file: KeyFile = parse(store.protected.visible.as_ref().unwrap()).unwrap();
    assert!(file.entries.is_empty());
}

#[test]
fn recovery_failure_does_not_publish_the_requested_change() {
    for read_failure in [false, true] {
        let mut store = Memory::ready();
        let ticket = store.pair();
        let before = store.writes;
        store.read_failed = read_failure;
        store.barrier_failed = !read_failure;
        assert_eq!(
            commit(&mut store, ticket, keys(9), 10),
            Err(Failure::NoWrite)
        );
        assert!(matches!(promote(&mut store, A, 11), Err(Failure::NoWrite)));
        assert!(inspect(&mut store, 12, |_, _| -> Result<()> { panic!() }).is_err());
        assert_eq!(store.writes, before);
        store.read_failed = false;
        store.crash(false);
        store.assert_survivor(false);
    }
}

#[test]
fn recovery_failure_keeps_prepared_cleanup_fenced_across_restart() {
    for retired in [false, true] {
        let mut original = Memory::ready();
        let ticket = original.pair();
        commit(&mut original, ticket, keys(9), 10).unwrap();
        migrate(&mut original, B, Y, keys(9), 11).unwrap();
        let deadline = if retired {
            revoke(&mut original, X, 12).unwrap();
            12 + RETENTION
        } else {
            910
        };
        original.fail(3, Publication::Unpublished);
        assert!(matches!(
            verify(&mut original, deadline, auth(A)),
            Err(Refusal::Unknown)
        ));
        original.crash(false);
        for barrier in [false, true] {
            let mut store = original.clone();
            store.barrier_failed = barrier;
            store.fail(1, Publication::Unpublished);
            assert!(matches!(
                verify(&mut store, 13, auth(A)),
                Err(Refusal::Unknown)
            ));
            store.fail(1, Publication::Unpublished);
            assert!(matches!(
                verify(&mut store, 13, auth(B)),
                Err(Refusal::Unavailable)
            ));
            store.crash(false);
            assert!(matches!(
                verify(&mut store, 13, auth(A)),
                Err(Refusal::Unknown)
            ));
            assert!(verify(&mut store, 13, auth(B)).is_ok());
        }
    }
}

mod screening;

#[test]
fn graph_only_prepare_is_never_a_fresh_namespace() {
    for issuance in [true, false] {
        let mut h = Generations::new(JOURNAL);
        if issuance {
            h.legacy_issue(X, Y).unwrap();
        } else {
            h.legacy_choice(Y, Some(X), 1).unwrap();
        }
        let proposed = HistoryFile::read(JOURNAL, &h.records().unwrap().history).unwrap();
        let bytes = Manifest::Prepared {
            previous: None,
            proposed,
        }
        .bytes()
        .unwrap();
        assert!(Manifest::read(JOURNAL, &bytes).is_err());
    }
}

#[test]
fn legacy_issuance_and_retirement_recover_on_the_same_side_as_protected_bytes() {
    for n in 1..=3 {
        for outcome in [Publication::Unpublished, Publication::Uncertain] {
            for survives in [false, true] {
                let committed = n == 3 || (n == 2 && outcome == Publication::Uncertain && survives);
                let mut store = Memory::ready();
                store.fail(n, outcome);
                assert!(legacy_issue(&mut store, X, Y, 2).is_err());
                store.crash(survives);
                inspect(&mut store, 3, |h, _| {
                    assert_eq!(h.history.rekeys.contains_key(&Y), committed);
                    Ok(())
                })
                .unwrap();
                legacy_issue(&mut store, X, Y, 4).unwrap();
                migrate(&mut store, A, X, keys(10), 5).unwrap();
                migrate(&mut store, B, X, keys(12), 6).unwrap();
                store.fail(n, outcome);
                assert!(legacy_choice(&mut store, Y, Some(X), 7).is_err());
                store.crash(survives);
                inspect(&mut store, 8, |h, _| {
                    assert_eq!(h.history.rekeys[&Y].pending, !committed);
                    assert_eq!(h.permits_legacy(X), !committed);
                    assert_eq!(
                        matches!(h.lookup(B, ProofKind::Traffic, 8), Lookup::Retired(..)),
                        committed
                    );
                    Ok(())
                })
                .unwrap();
                for now in [9, 10] {
                    let removal = legacy_choice(&mut store, Y, Some(X), now).unwrap();
                    assert_eq!(removal.certificates, BTreeSet::from([X]));
                    assert_eq!(removal.generations, BTreeSet::from([A, B]));
                    store.crash(false);
                }
                inspect(&mut store, 11, |h, _| {
                    assert!(
                        h.history.rows[&B].phase
                            == Phase::Retired(Retirement::Replaced, if committed { 7 } else { 9 })
                    );
                    Ok(())
                })
                .unwrap();
                let removal = revoke(&mut store, X, 12).unwrap();
                assert_eq!(removal.certificates, BTreeSet::from([X, Y]));
                assert_eq!(removal.generations, BTreeSet::from([A, B]));
            }
        }
    }
}

pub(in crate::generations::storage) mod decisions;

mod explicit_removal;

#[test]
fn empty_legacy_confirmation_is_never_first_upgrade() {
    use restore_import::{Backup, Binding, History, Row, Snapshot};
    let ledger = [Row { cid: X, digest: Y }];
    let s = Snapshot {
        binding: Binding {
            jid: JOURNAL,
            operation: [1; 32],
            snapshot: [2; 32],
            revision: [3; 32],
        },
        history: History::Absent,
        backup: Backup::VerifiedLegacy,
        ledger: &ledger,
        attested: &|_| true,
    };
    let plan = s.review().unwrap().apply(&s, Some(&[]), 1).unwrap();
    let h = HistoryFile::read(JOURNAL, &plan.records.history).unwrap();
    let prepared = Manifest::Prepared {
        previous: None,
        proposed: h,
    }
    .bytes()
    .unwrap();
    assert!(Manifest::read(JOURNAL, &prepared).is_err());
}

#[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
#[test]
fn issuance_floor_has_no_authority_and_survives_lost_replies() {
    use admission::pairing::exclude;
    for fault in [Publication::Unpublished, Publication::Uncertain] {
        for step in 1..=4 {
            for survives in [false, true] {
                let mut s = Memory::ready();
                s.fail(step, fault);
                let sent = exclude(&mut s, A, X, 3, &|| true);
                assert_eq!(sent.is_ok(), step == 4);
                drop(sent);
                s.crash(survives);
                let landed =
                    step >= 3 || (step == 2 && fault == Publication::Uncertain && survives);
                inspect(&mut s, 4, |home, _| {
                    assert_eq!(home.permits_legacy(X), !landed);
                    assert!(home.permits_legacy(Y));
                    assert!(!home.keys.contains_key(&A));
                    assert!(matches!(
                        home.lookup(A, ProofKind::Traffic, 4),
                        Lookup::Unknown
                    ));
                    Ok(())
                })
                .unwrap();
            }
        }
    }
    let mut s = Memory::ready();
    migrate(&mut s, A, X, keys(9), 2).unwrap();
    promote(&mut s, A, 3).unwrap();
    let view = start_view(&mut s, 4).unwrap();
    assert!(matches!(
        exclude(&mut s, A, Y, 5, &|| true),
        Err(Denied::Collision)
    ));
    assert!(view.has_key(A));
    assert!(exclude(&mut s, B, Y, 6, &|| false).is_err());
    assert!(view.has_key(A));
    assert!(exclude(&mut s, B, Y, 7, &|| true).is_ok());
    assert!(view.has_key(A) && !view.has_key(B));
}

#[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
mod provisional;

#[cfg(all(windows, feature = "test-hooks", feature = "full-tests"))]
pub(in crate::generations::storage) fn exclude_first_pair(s: &mut impl LockedRecords) -> Issued {
    admission::pairing::exclude(s, A, X, 5, &|| true).unwrap()
}

#[cfg(all(windows, feature = "test-hooks", feature = "full-tests"))]
pub(in crate::generations::storage) fn commit_first_pair(
    s: &mut impl LockedRecords,
    ticket: Issued,
) {
    let ready = recover(s, 6, false).unwrap();
    let stage = Staging {
        label: "Device".into(),
        client_label: None,
        platform: Some("windows".into()),
        role: String::new(),
        at: 0,
    };
    assert!(
        admission::pairing::persist::stage_pair(s, ready, ticket, keys(7), stage, Ok(6))
            == spl_home::Persistence::Stored
    );
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::tests::{done, fixture, fresh};
use super::*;
use crate::generations::{
    RETENTION,
    restore_import::{Backup, Row, Snapshot},
    storage::tests::signed,
    tests::{A, B, JOURNAL, X, Y, active, check, keys},
};
use spl_core::proof::{Outcome as Verdict, ProofKind};
use std::fs;

const OP: Digest = [17; 32];
const OTHER: Id = [32; 16];

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn prepare(d: Destination<'_>, old: &Generations, next: Id, op: Digest) -> (Plan, Staged) {
    let records = old.records().unwrap();
    let source = Source {
        jid: old.jid,
        committed: sha256(&records.history),
    };
    let binding = Binding {
        jid: old.jid,
        ..fresh(op).incoming
    };
    let history = History::Surviving {
        target: d.expected_target,
        committed: source.committed,
    };
    let staged = Staged::prepare(binding, history, &records, now(), &|_, _, _| true).unwrap();
    let expected = d
        .retained
        .iter()
        .chain(std::iter::once(&source))
        .find(|s| s.jid == next);
    let plan = Plan {
        incoming: Binding {
            jid: next,
            ..binding
        },
        outgoing: Some(source),
        history: expected.map_or(History::Absent, |s| History::Surviving {
            target: d.expected_target,
            committed: s.committed,
        }),
    };
    (plan, staged)
}

fn finish(lease: &mut CopyLease<'_>, plan: Plan) {
    lease.accept_publication(plan).unwrap();
    assert!(!lease.copy_permitted(plan));
    lease.finish(done()).unwrap();
}

#[test]
fn pending_and_staged_alone_never_finish_or_carry_unauthorized_helpers() {
    fixture(|d, path| {
        let plan = fresh(OP);
        let mut copy = d.begin(Prior::First, OP).unwrap();
        let receipt = path.join(RECEIPT);
        let before = fs::read(&receipt).unwrap();
        assert!(copy.helper_hold().is_err());
        assert!(!copy.copy_permitted(plan));
        assert!(copy.finish(done()).is_err());
        assert_eq!(before, fs::read(&receipt).unwrap());
        drop(copy);
        let mut copy = d.resume(OP).unwrap();
        copy.prepare_stage(plan, None).unwrap();
        let staged = fs::read(&receipt).unwrap();
        assert_ne!(before, staged);
        let mut wrong = plan;
        wrong.incoming.snapshot = [41; 32];
        assert!(!copy.copy_permitted(wrong));
        assert!(copy.finish(done()).is_err());
        assert_eq!(staged, fs::read(&receipt).unwrap());
        drop(copy);
        let mut copy = d.resume(OP).unwrap();
        let hold = copy.helper_hold().unwrap();
        assert!(copy.for_reconciliation(plan).is_err());
        drop(hold);
        assert!(copy.for_reconciliation(plan).unwrap().is_none());
        assert!(copy.helper_hold().is_err());
        drop(copy);
        let mut copy = d.resume(OP).unwrap();
        assert!(!copy.copy_permitted(plan));
        assert!(copy.helper_hold().is_err());
        assert!(copy.for_reconciliation(plan).unwrap().is_none());
        finish(&mut copy, plan);
        drop(copy);
        assert!(d.admit(Prior::Complete(OP)).unwrap().current());
        assert_eq!(fs::read(receipt).unwrap().len(), PREFIX);
    });
}

#[test]
fn refusing_grant_after_stage_rename_requires_fresh_attestation_for_either_survivor() {
    for survive in [false, true] {
        fixture(|d, path| {
            let file = path.join(RECEIPT);
            let guarded = Destination {
                authorized: &|i| {
                    !matches!(i, Intent::Stage(Action::Prepare, _))
                        || fs::metadata(&file).unwrap().len() == PREFIX as u64
                },
                ..d
            };
            let mut copy = guarded.begin(Prior::First, OP).unwrap();
            let prior = fs::read(&file).unwrap();
            let plan = fresh(OP);
            assert!(copy.prepare_stage(plan, None).is_err());
            assert!(fs::read(&file).unwrap().len() > PREFIX);
            assert!(!copy.current() && !copy.copy_permitted(plan));
            drop(copy);
            if !survive {
                fs::write(&file, &prior).unwrap();
            }
            let after_copy = Destination {
                authorized: &|i| !matches!(i, Intent::Stage(Action::Prepare | Action::Copy, _)),
                ..d
            };
            let refused = after_copy.resume(OP).unwrap();
            assert!(!refused.copy_permitted(plan));
            if survive {
                assert!(!refused.current());
            }
            drop(refused);
            let mut resumed = after_copy.resume(OP).unwrap();
            assert_eq!(resumed.for_reconciliation(plan).is_ok(), survive);
            if !survive {
                assert!(resumed.accept_publication(plan).is_err());
                assert!(resumed.prepare_stage(plan, None).is_err());
                assert_eq!(prior, fs::read(&file).unwrap());
            } else {
                finish(&mut resumed, plan);
            }
        });
    }
}

#[test]
fn rejects_foreign_target_mismatched_commit_and_live_material() {
    for fault in 0..4 {
        fixture(|d, path| {
            let old = active();
            let (mut plan, mut staged) = prepare(d, &old, JOURNAL, OP);
            match fault {
                0 => {
                    staged.history = History::Surviving {
                        target: [37; 32],
                        committed: plan.outgoing.unwrap().committed,
                    }
                }
                1 => plan.outgoing.as_mut().unwrap().committed = [92; 32],
                2 => staged.records = old.records().unwrap(),
                _ => staged.binding.revision = [34; 32],
            }
            let mut lease = d.begin(Prior::First, OP).unwrap();
            assert!(lease.prepare_stage(plan, Some(staged)).is_err());
            assert!(!lease.copy_permitted(plan));
            assert_eq!(fs::read(path.join(RECEIPT)).unwrap().len(), PREFIX);
        });
    }
}

#[test]
fn later_return_rebinds_only_the_retained_journal_after_copy() {
    fixture(|d, path| {
        let file = path.join(RECEIPT);
        let third = Generations::new([13; 16]);
        let (initial, stage) = prepare(d, &third, JOURNAL, [1; 32]);
        let mut starting = d.begin(Prior::First, [1; 32]).unwrap();
        starting.prepare_stage(initial, Some(stage)).unwrap();
        finish(&mut starting, initial);
        drop(starting);
        assert!(d.admit(Prior::Complete([1; 32])).is_err());
        let mut inventory = vec![initial.outgoing.unwrap()];
        let mut prev = Prior::Complete([1; 32]);
        let receipt = fs::read(&file).unwrap();
        let third = inventory[0];
        let absent = Source {
            jid: OTHER,
            ..third
        };
        for expected in [[third, absent], [third, third]] {
            assert!(
                Destination {
                    retained: &expected,
                    ..d
                }
                .admit(prev)
                .is_err()
            );
            assert_eq!(fs::read(&file).unwrap(), receipt);
        }
        assert!(
            Destination {
                retained: &inventory,
                ..d
            }
            .admit(prev)
            .unwrap()
            .current()
        );
        let mut old = active();
        let (req, leaf) = signed(1);
        let child = sha256(&leaf);
        old.stage_move(A, req, B, [19; 32], &leaf, now()).unwrap();
        old.promote(B, now()).unwrap();
        old.migrate([21; 16], Y, keys(28)).unwrap();
        let extra = [18; 32];
        old.history.confirmed = Some([X, Y, child].into_iter().collect());
        let backup = old.records().unwrap();
        old.revoke(Y, now()).unwrap();
        for round in 0..2 {
            let op = [round + 2; 32];
            let dest = Destination {
                retained: &inventory,
                ..d
            };
            let (leave, stage) = prepare(dest, &old, OTHER, op);
            let mut copy = dest.begin(prev, op).unwrap();
            copy.prepare_stage(leave, Some(stage)).unwrap();
            assert!(!copy.copy_permitted(leave));
            finish(&mut copy, leave);
            drop(copy);
            inventory.retain(|s| s.jid != OTHER);
            inventory.push(leave.outgoing.unwrap());
            let resume = [round + 8; 32];
            let dest = Destination {
                retained: &inventory,
                ..d
            };
            let (back, stage) = prepare(dest, &Generations::new(OTHER), JOURNAL, resume);
            let mut lease = dest.begin(Prior::Complete(op), resume).unwrap();
            lease.prepare_stage(back, Some(stage)).unwrap();
            for s in &lease.0.archive.retained {
                let file: KeyFile = parse(&s.protected).unwrap();
                assert!(
                    file.entries
                        .iter()
                        .all(|(_, e)| matches!(e, Entry::Tombstone { .. }))
                );
            }
            drop(lease);
            fs::write(d.journal.canonical_path().join("incoming"), b"copied").unwrap();
            let post = Destination {
                authorized: &|i| !matches!(i, Intent::Stage(Action::Prepare | Action::Copy, _)),
                ..dest
            };
            let mut retry = post.resume(resume).unwrap();
            assert!(retry.helper_hold().is_err());
            let saved = retry.for_reconciliation(back).unwrap().unwrap();
            let ledger = [Y, child, extra].map(|cid| Row { cid, digest: cid });
            let snapshot = Snapshot {
                ledger: &ledger,
                binding: back.incoming,
                history: back.history,
                backup: Backup::Protected(&backup.protected),
                attested: &|_| true,
            };
            let imported = saved.reconcile(&snapshot, now()).unwrap();
            assert_eq!(imported.authorized.contains(&child), round == 0);
            assert!(!imported.authorized.contains(&Y) && !imported.authorized.contains(&extra));
            old = Generations::load_records(JOURNAL, &imported.records, now()).unwrap();
            check(
                &old,
                [21; 16],
                &keys(28),
                ProofKind::Move,
                now(),
                Verdict::Revoked([21; 16]),
            );
            assert_eq!(old.active(B).is_ok(), round == 0);
            finish(&mut retry, back);
            drop(retry);
            inventory.retain(|s| s.jid != JOURNAL);
            inventory.push(back.outgoing.unwrap());
            prev = Prior::Complete(resume);
            let expected = Destination {
                retained: &inventory,
                ..d
            };
            let admitted = expected.admit(prev).unwrap();
            assert!(admitted.current());
            drop(admitted);
            assert!(fs::read(&file).unwrap().len() > PREFIX);
            old.revoke(X, now()).unwrap();
        }
    });
}

#[test]
fn failed_expiry_sweeps_orphan_and_fences_through_rewind() {
    fixture(|d, path| {
        let mut old = active();
        let t = now();
        old.revoke(X, t).unwrap();
        let (leave, saved) = prepare(d, &old, OTHER, OP);
        let mut copy = d.begin(Prior::First, OP).unwrap();
        copy.prepare_stage(leave, Some(saved)).unwrap();
        finish(&mut copy, leave);
        drop(copy);
        let file = path.join(RECEIPT);
        let previous = fs::read(&file).unwrap();
        let orphan = path.join(".tmp_4242_1.tmp");
        fs::copy(&file, &orphan).unwrap();
        let inventory = [leave.outgoing.unwrap()];
        let dest = Destination {
            retained: &inventory,
            ..d
        };
        let until = t + RETENTION + 10;
        let refused = Cell::new(false);
        let fault = Destination {
            authorized: &|_| {
                for e in fs::read_dir(&path).unwrap() {
                    let p = e.unwrap().path();
                    if candidate(p.file_name().unwrap().to_str().unwrap()) && p != orphan {
                        refused.set(true);
                        return false;
                    }
                }
                true
            },
            ..dest
        };
        observe_time(d.expected_target, until).unwrap();
        assert!(fault.admit(Prior::Complete(OP)).is_err());
        assert!(refused.get() && !orphan.exists());
        assert_eq!(fs::read(&file).unwrap(), previous);
        drop(dest.admit(Prior::Complete(OP)).unwrap());
        let bytes = fs::read(&file).unwrap();
        let archive: Archive = parse(&bytes[PREFIX..bytes.len() - 32]).unwrap();
        assert!(archive.observed >= until);
        let records = archive.retained[0].records();
        assert!(
            parse::<KeyFile>(&records.protected)
                .unwrap()
                .entries
                .is_empty()
        );
        let after = Generations::load_records(JOURNAL, &records, t).unwrap();
        check(&after, A, &keys(8), ProofKind::Traffic, t, Verdict::Retry);
        assert!(!after.permits_legacy(X));
        let (back, stage) = prepare(dest, &Generations::new(OTHER), JOURNAL, [43; 32]);
        let mut returning = dest
            .begin(Prior::Complete(OP), back.incoming.operation)
            .unwrap();
        returning.prepare_stage(back, Some(stage)).unwrap();
        let staged = returning.for_reconciliation(back).unwrap().unwrap();
        assert!(
            HistoryFile::read(JOURNAL, &staged.records.history)
                .unwrap()
                .observed
                >= until
        );
    });
}

#[test]
fn same_journal_retirement_survives_both_uncertain_cleanup_outcomes() {
    for pending_survives in [true, false] {
        fixture(|d, path| {
            let file = path.join(RECEIPT);
            let mut old = active();
            let backup = old.records().unwrap();
            old.revoke(X, now()).unwrap();
            let (plan, stage) = prepare(d, &old, JOURNAL, OP);
            let mut first = d.begin(Prior::First, OP).unwrap();
            first.prepare_stage(plan, Some(stage)).unwrap();
            assert!(!first.copy_permitted(plan));
            drop(first);
            let complete = Phase::Complete(OP).bytes(d.expected_target).unwrap();
            let post = Destination {
                authorized: &|i| !matches!(i, Intent::Stage(Action::Copy | Action::Prepare, _)),
                ..d
            };
            let guarded = Destination {
                authorized: &|i| {
                    (post.authorized)(i)
                        && (!matches!(i, Intent::Stage(Action::Published, _))
                            || fs::read(&file).unwrap() != complete)
                },
                ..post
            };
            let mut lease = guarded.resume(OP).unwrap();
            let saved = lease.for_reconciliation(plan).unwrap().unwrap();
            let ledger = [Row { cid: X, digest: X }];
            let snapshot = Snapshot {
                binding: plan.incoming,
                history: plan.history,
                ledger: &ledger,
                backup: Backup::Protected(&backup.protected),
                attested: &|_| true,
            };
            let imported = saved.reconcile(&snapshot, now()).unwrap();
            assert!(imported.authorized.is_empty());
            let publication = tempfile::tempdir().unwrap();
            let restored = publication.path();
            fs::write(restored.join("history-test"), &imported.records.history).unwrap();
            fs::write(restored.join("protected-test"), &imported.records.protected).unwrap();
            let pending = fs::read(&file).unwrap();
            assert!(pending.len() > PREFIX);
            lease.accept_publication(plan).unwrap();
            assert!(lease.finish(done()).is_err());
            assert!(!lease.current());
            assert!(post.admit(Prior::Complete(OP)).is_err());
            assert_eq!(fs::read(&file).unwrap(), complete);
            drop(lease);
            if pending_survives {
                fs::write(&file, pending).unwrap();
                assert!(post.admit(Prior::Complete(OP)).is_err());
                let mut retry = post.resume(OP).unwrap();
                assert!(!retry.copy_permitted(plan));
                finish(&mut retry, plan);
            }
            assert_eq!(fs::read(&file).unwrap(), complete);
            assert!(post.resume(OP).is_err());
            let admitted = post.admit(Prior::Complete(OP)).unwrap();
            let records = Records {
                history: fs::read(restored.join("history-test")).unwrap(),
                protected: fs::read(restored.join("protected-test")).unwrap(),
            };
            let recovered = Generations::load_records(JOURNAL, &records, now()).unwrap();
            assert!(!recovered.permits_legacy(X));
            check(
                &recovered,
                A,
                &keys(8),
                ProofKind::Traffic,
                now(),
                Verdict::Revoked(A),
            );
            assert!(admitted.current());
        });
    }
}

#[test]
fn receipt_without_first_installation_evidence_keeps_its_encoding() {
    fixture(|d, path| {
        let plan = fresh(OP);
        let mut copy = d.begin(Prior::First, OP).unwrap();
        copy.prepare_empty(plan).unwrap();
        let high = copy.0.archive.observed;
        drop(copy);

        let mut original = Phase::Pending(OP).bytes(d.expected_target).unwrap();
        let archive = format!(
            r#"{{"observed":{high},"retained":[],"pending":{},"copied":false,"layout":null,"writing":null,"settings":null,"marked":false}}"#,
            serde_json::to_string(&plan).unwrap()
        );
        original.extend_from_slice(archive.as_bytes());
        original.extend(sha256(&original));
        assert_eq!(fs::read(path.join(RECEIPT)).unwrap(), original);
        assert!(d.resume(OP).unwrap().copy_permitted(plan));
    });
}

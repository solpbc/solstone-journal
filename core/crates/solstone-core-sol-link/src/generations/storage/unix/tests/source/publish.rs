// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::restore_import::ledger::Image;
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use restore::Outcome as Complete;

fn done() -> Complete {
    Complete {
        integrity_verified: true,
        degraded: false,
        reconciled: true,
        helpers_drained: true,
    }
}
fn cid(bytes: [u8; 32]) -> String {
    format!(
        "sha256:{}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    )
}
fn ledger(f: &Installed) -> PathBuf {
    f._f.journal.join("link/authorized_clients.json")
}
fn sidecar(f: &Installed) -> PathBuf {
    f._f.journal.join("link/authorized_clients.json.lock")
}
fn receipt(f: &Installed) -> PathBuf {
    fs::read_dir(f.profile.canonical_path().join("spl-restore-v1"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("receipt")
}

#[derive(Default)]
struct Owner {
    proof: Cell<Option<restore::PublishedSet>>,
    decision: Cell<[u8; 32]>,
    cleanup: Cell<bool>,
    mismatch: Cell<usize>,
}

impl Owner {
    fn accepts(&self, f: &Installed, i: Intent) -> bool {
        if !matches!(i, Intent::PublishedSet(_)) {
            return true;
        }
        let Some(result) = self.proof.get() else {
            return false;
        };
        let mut keys = fs::read(f._f.keys()).unwrap();
        let mut history = fs::read(f.history()).unwrap();
        let mut ledger = fs::read(ledger(f)).ok();
        let mut decision = self.decision.get();
        match self.mismatch.get() {
            1 => keys.push(0),
            2 => history.push(0),
            3 => ledger = None,
            4 => decision[0] ^= 1,
            _ => {}
        }
        self.cleanup.get()
            && result.intent().unwrap() == i
            && result.matches(decision, &keys, &history, ledger.as_deref())
    }
    fn review(&self, snapshot: &Copied, copy: &mut restore::CopyLease<'_>) {
        let saved = copy.for_reconciliation(snapshot.plan).unwrap().unwrap();
        let planned = snapshot.image().reconcile(saved).unwrap();
        self.decision.set(planned.decision());
    }
}

struct Copied {
    plan: Plan,
    ledger: Option<Vec<u8>>,
    protected: Option<Vec<u8>>,
}

impl Copied {
    fn stage(f: &Installed, hold: &TargetRestoreHold) -> Plan {
        let mut copy = f.destination().begin(Prior::First, OP).unwrap();
        let plan = f.plan(copy.identify_source(&f.home, hold).unwrap());
        copy.prepare_existing(plan, &f.home, hold).unwrap();
        assert!(copy.copy_permitted(plan));
        plan
    }

    fn stale(f: &Installed, hold: &TargetRestoreHold) -> Self {
        let mut entries = AuthorizationLedger::new(&f._f.journal);
        for x in [X, Y] {
            entries
                .add(ClientEntry::new(
                    cid(x),
                    "device",
                    "2026-12-10",
                    load_committed_identity_bound(&f.root)
                        .unwrap()
                        .instance_id(),
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        f.enroll();
        let protected = fs::read(f._f.keys()).unwrap();
        let ledger = fs::read(ledger(f)).unwrap();
        f.remove();
        let plan = Self::stage(f, hold);
        fs::write(f._f.keys(), &protected).unwrap();
        Self {
            plan,
            ledger: Some(ledger),
            protected: Some(protected),
        }
    }

    fn legacy(f: &Installed, hold: &TargetRestoreHold) -> Self {
        let plan = Self::stage(f, hold);
        fs::remove_file(f._f.keys()).unwrap();
        fs::remove_dir(f._f.keys().parent().unwrap()).unwrap();
        fs::remove_file(sidecar(f)).unwrap();
        Self {
            plan,
            ledger: None,
            protected: None,
        }
    }

    fn image(&self) -> Image<'_> {
        let History::Surviving { target, .. } = self.plan.history else {
            unreachable!()
        };
        Image {
            target,
            binding: self.plan.incoming,
            history: self.plan.history,
            ledger: self.ledger.as_deref(),
            backup: self
                .protected
                .as_deref()
                .map_or(Backup::VerifiedLegacy, Backup::Protected),
            now: time(),
            high_water: 0,
            attested: &|_| true,
        }
    }

    fn finish(&self, f: &Installed, hold: &TargetRestoreHold, expired: bool) {
        let owner = Owner::default();
        let dest = Destination {
            authorized: &|i| owner.accepts(f, i),
            ..f.destination()
        };
        let mut copy = dest.resume(OP).unwrap();
        assert!(!copy.copy_permitted(self.plan) && copy.helper_hold().is_err());
        owner.review(self, &mut copy);
        let result = copy
            .publish_returning(self.plan, &self.image(), &f.home, hold)
            .unwrap();
        assert!(copy.confirm_publication(self.plan).is_err());
        owner.proof.set(Some(result));
        owner.cleanup.set(true);
        copy.confirm_installed(result).unwrap();
        copy.finish(done()).unwrap();
        drop(copy);
        assert!(dest.admit(Prior::Complete(OP)).unwrap().current());
        let mut ledger = AuthorizationLedger::new(&f._f.journal);
        assert!(!ledger.is_authorized(&cid(X)));
        assert_eq!(ledger.is_authorized(&cid(Y)), self.ledger.is_some());
        f.home
            .with_lock(false, |s| {
                tx::inspect(s, time(), |home, now| {
                    if self.ledger.is_some() {
                        assert!(!home.permits_legacy(X) && home.permits_legacy(Y));
                        check(
                            home,
                            A,
                            &keys(12),
                            ProofKind::Traffic,
                            now,
                            if expired {
                                Outcome::Retry
                            } else {
                                Outcome::Revoked(A)
                            },
                        );
                        check(
                            home,
                            B,
                            &keys(16),
                            ProofKind::Traffic,
                            now,
                            Outcome::Traffic(B),
                        );
                    }
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

#[test]
fn identical_snapshot_never_reopens_copy_or_accepts_plan_only_finish() {
    let f = Installed::new();
    let hold = f.hold();
    let plan = Copied::stage(&f, &hold);
    let dest = f.destination();
    let mut first = dest.resume(OP).unwrap();
    first.prepare_existing(plan, &f.home, &hold).unwrap();
    assert!(first.copy_permitted(plan));
    first.for_reconciliation(plan).unwrap().unwrap();
    drop(first);
    let mut second = dest.resume(OP).unwrap();
    assert!(!second.copy_permitted(plan) && second.helper_hold().is_err());
    assert!(second.prepare_existing(plan, &f.home, &hold).is_err());
    drop(second);
    let mut retry = dest.resume(OP).unwrap();
    let before = fs::read(receipt(&f)).unwrap();
    assert!(retry.confirm_publication(plan).is_err());
    assert!(retry.finish(done()).is_err());
    assert_eq!(fs::read(receipt(&f)).unwrap(), before);
    drop(retry);
    let snapshot = Copied {
        plan,
        ledger: None,
        protected: Some(fs::read(f._f.keys()).unwrap()),
    };
    snapshot.finish(&f, &hold, false);
}

#[test]
fn interrupted_output_recovers_only_the_ordered_prefix() {
    for changed in 0..3 {
        for after in [false, true] {
            let f = Installed::new();
            let hold = f.hold();
            let snapshot = Copied::stale(&f, &hold);
            let files = [f._f.keys(), f.history(), ledger(&f)];
            let before = files.each_ref().map(|path| fs::read(path).unwrap());
            let stopped = Cell::new(false);
            let fault = |_: Intent| {
                let changed_count = files
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| fs::read(p).unwrap() != before[*i])
                    .count();
                let pending = [files[0].parent().unwrap(), files[1].parent().unwrap()]
                    .iter()
                    .any(|dir| {
                        fs::read_dir(dir)
                            .unwrap()
                            .any(|e| candidate(e.unwrap().file_name().to_str().unwrap()))
                    });
                if changed_count == changed + usize::from(after) && (after || pending) {
                    stopped.set(true);
                }
                !stopped.get()
            };
            let d = Destination {
                authorized: &fault,
                ..f.destination()
            };
            let mut copy = d.resume(OP).unwrap();
            assert!(
                copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                    .is_err()
            );
            assert!(stopped.get() && !copy.current());
            drop(copy);
            for (i, path) in files.iter().enumerate() {
                assert_eq!(
                    fs::read(path).unwrap() != before[i],
                    i < changed + usize::from(after)
                );
            }
            assert!(f.destination().admit(Prior::Complete(OP)).is_err());
            snapshot.finish(&f, &hold, false);
        }
    }
}

#[test]
fn legacy_prerequisites_can_resume_but_never_recreate_a_recorded_identity() {
    for cut in [1, 2] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::legacy(&f, &hold);
        let stopped = Cell::new(false);
        let fault = |intent| {
            if let Intent::Prerequisites(_, layout) = intent
                && usize::from(layout.sidecar.is_some()) + usize::from(layout.protected.is_some())
                    == cut
            {
                stopped.set(true);
            }
            !stopped.get()
        };
        let d = Destination {
            authorized: &fault,
            ..f.destination()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert!(stopped.get());
        drop(copy);
        assert!(sidecar(&f).is_file());
        assert_eq!(f._f.keys().parent().unwrap().exists(), cut == 2);
        let name = if cut == 1 {
            sidecar(&f)
        } else {
            f._f.keys().parent().unwrap().to_owned()
        };
        let original = fs::metadata(&name).unwrap();
        let expected = Some([original.dev(), original.ino()]);
        let saved = name.with_extension("saved");
        let receipt_before = fs::read(receipt(&f)).unwrap();
        let history_before = fs::read(f.history()).unwrap();
        fs::rename(&name, &saved).unwrap();
        if cut == 1 {
            fs::copy(&saved, &name).unwrap();
        } else {
            fs::create_dir(&name).unwrap();
            mode(&name, 0o700);
        }
        let checked = Cell::new(false);
        let exact = Destination {
            authorized: &|i| match i {
                Intent::Prerequisites(_, layout) => {
                    checked.set(true);
                    (if cut == 1 {
                        layout.sidecar
                    } else {
                        layout.protected
                    }) == expected
                }
                _ => true,
            },
            ..f.destination()
        };
        let mut retry = exact.resume(OP).unwrap();
        assert!(
            retry
                .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert!(checked.get() && !retry.current());
        drop(retry);
        assert_eq!(receipt_before, fs::read(receipt(&f)).unwrap());
        assert_eq!(history_before, fs::read(f.history()).unwrap());
        assert!(!f._f.keys().exists());
        if cut == 1 {
            fs::remove_file(&name).unwrap();
        } else {
            fs::remove_dir(&name).unwrap();
        }
        fs::rename(&saved, &name).unwrap();
        let mut retry = exact.resume(OP).unwrap();
        retry
            .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .unwrap();
        drop(retry);
        snapshot.finish(&f, &hold, false);
    }
    for replace in [false, true] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::legacy(&f, &hold);
        let mut first = f.destination().resume(OP).unwrap();
        first
            .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .unwrap();
        drop(first);
        let lock = sidecar(&f);
        let other = lock.with_extension("other");
        fs::rename(&lock, &other).unwrap();
        if replace {
            fs::copy(other, &lock).unwrap();
        }
        let mut retry = f.destination().resume(OP).unwrap();
        assert!(
            retry
                .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert_eq!(lock.exists(), replace);
    }
}

#[test]
fn renewed_intent_survives_a_second_interruption_and_rewind() {
    let f = Installed::new();
    let hold = f.hold();
    let snapshot = Copied::stale(&f, &hold);
    let high = time() + RETENTION + 30;
    let advance = Cell::new(false);
    let first = Destination {
        authorized: &|_| {
            if fs::read(ledger(&f)).unwrap() != *snapshot.ledger.as_ref().unwrap()
                && !advance.replace(true)
            {
                f.home.watermark.advance(high);
            }
            true
        },
        ..f.destination()
    };
    let mut copy = first.resume(OP).unwrap();
    assert!(
        copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .is_err()
    );
    assert!(advance.get() && !copy.current());
    drop(copy);
    let keys1 = fs::read(f._f.keys()).unwrap();
    let bytes1 = fs::read(ledger(&f)).unwrap();
    let history1 = fs::read(f.history()).unwrap();
    let second = Destination {
        authorized: &|_| fs::read(f._f.keys()).unwrap() == keys1,
        ..f.destination()
    };
    let mut copy = second.resume(OP).unwrap();
    assert!(
        copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .is_err()
    );
    drop(copy);
    let keys2 = fs::read(f._f.keys()).unwrap();
    assert_ne!(keys1, keys2);
    assert_eq!(history1, fs::read(f.history()).unwrap());
    assert_eq!(bytes1, fs::read(ledger(&f)).unwrap());
    assert!(
        parse::<KeyFile>(&keys2)
            .unwrap()
            .entries
            .iter()
            .all(|(id, _)| *id != A)
    );
    let receipt = fs::read(receipt(&f)).unwrap();
    let archive: serde_json::Value =
        serde_json::from_slice(&receipt["spl-restore-v1".len() + 97..receipt.len() - 32]).unwrap();
    assert!(archive["observed"].as_u64().unwrap() >= high);
    assert!(archive["writing"]["observed"].as_u64().unwrap() >= high);
    snapshot.finish(&f, &hold, true);
    assert_eq!(fs::read(ledger(&f)).unwrap(), bytes1);
}

#[test]
fn rejects_unbound_prefix_including_empty_ledger_and_superseded_receipt() {
    for fault in 0..7 {
        let f = Installed::new();
        let hold = f.hold();
        let mut snapshot = Copied::stale(&f, &hold);
        let before = fs::read(f._f.keys()).unwrap();
        let old_history = fs::read(f.history()).unwrap();
        let mut copy = f.destination().resume(OP).unwrap();
        let proof = copy
            .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .unwrap();
        drop(copy);
        match fault {
            0 => fs::write(f._f.keys(), before).unwrap(),
            1 => fs::write(f.history(), old_history).unwrap(),
            2 => fs::write(ledger(&f), b"[]").unwrap(),
            3 => snapshot.ledger.as_mut().unwrap().push(b' '),
            4 => snapshot.plan.incoming.revision = [25; 32],
            5 => fs::remove_file(f.witness()).unwrap(),
            _ => fs::write(f._f.keys(), b"corrupt").unwrap(),
        }
        let mut retry = f.destination().resume(OP).unwrap();
        assert!(retry.confirm_installed(proof).is_err());
        let bytes = [ledger(&f), f._f.keys(), f.history()].map(|path| fs::read(path).unwrap());
        assert!(
            retry
                .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert_eq!(
            bytes,
            [ledger(&f), f._f.keys(), f.history()].map(|path| fs::read(path).unwrap())
        );
        assert!(retry.finish(done()).is_err());
    }
}

#[test]
fn exact_set_grant_required_at_confirmation_and_finish() {
    for late in [false, true] {
        for mismatch in 0..=4 {
            let f = Installed::new();
            let hold = f.hold();
            let snapshot = Copied::stale(&f, &hold);
            let owner = Owner::default();
            let dest = Destination {
                authorized: &|i| owner.accepts(&f, i),
                ..f.destination()
            };
            let mut copy = dest.resume(OP).unwrap();
            owner.review(&snapshot, &mut copy);
            let proof = copy
                .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .unwrap();
            owner.proof.set(Some(proof));
            owner.cleanup.set(true);
            let pending = fs::read(receipt(&f)).unwrap();
            if late {
                copy.confirm_installed(proof).unwrap();
            }
            owner.cleanup.set(mismatch != 0);
            owner.mismatch.set(mismatch);
            if !late {
                assert!(copy.confirm_installed(proof).is_err());
            }
            assert!(copy.finish(done()).is_err());
            assert_eq!(fs::read(receipt(&f)).unwrap(), pending);
            drop(copy);
            assert!(dest.admit(Prior::Complete(OP)).is_err());
        }
    }
}

#[test]
fn earlier_installed_journal_returns_with_its_own_retirement_and_other_lineage_intact() {
    let f = Installed::new();
    let b = Installed::new();
    let hold = f.hold();
    f.enroll();
    let mut entries = AuthorizationLedger::new(&f._f.journal);
    for x in [X, Y] {
        entries
            .add(ClientEntry::new(
                cid(x),
                "device",
                "2026-12-10",
                load_committed_identity_bound(&f.root)
                    .unwrap()
                    .instance_id(),
                ClientRole::Roleless,
            ))
            .unwrap();
    }
    let keys_before = fs::read(f._f.keys()).unwrap();
    let rows_before = fs::read(ledger(&f)).unwrap();
    f.remove();
    let depart = [11; 32];
    let mut first = f.destination().begin(Prior::First, depart).unwrap();
    let source = first.identify_source(&f.home, &hold).unwrap();
    let away = Plan {
        incoming: Binding {
            jid: b.home.jid,
            operation: depart,
            ..f.plan(source).incoming
        },
        outgoing: Some(source),
        history: History::Absent,
    };
    first.prepare_existing(away, &f.home, &hold).unwrap();
    assert!(first.copy_permitted(away));
    let link = f._f.journal.join("link");
    let prior = f._f.journal.join("old-link");
    fs::remove_file(f._f.keys()).unwrap();
    fs::rename(&link, &prior).unwrap();
    let second = b._f.journal.join("link");
    fs::rename(&second, &link).unwrap();
    let incoming_bytes = fs::read(f._f.keys()).unwrap();
    let incoming = Image {
        binding: away.incoming,
        history: History::Absent,
        target: f.destination().expected_target,
        backup: Backup::Protected(&incoming_bytes),
        ledger: None,
        now: time(),
        high_water: 0,
        attested: &|_| true,
    };
    assert!(first.confirm_publication(away).is_err());
    let publication = first
        .publish_new(away, &incoming, incoming.review().unwrap(), None, &hold)
        .unwrap();
    first.confirm_installed(publication).unwrap();
    first.finish(done()).unwrap();
    drop(first);
    let b_here =
        HomeFiles::open(&f._f.journal, f.home.external.canonical_path(), b.home.jid).unwrap();
    let inventory = [source];
    let back = Destination {
        retained: &inventory,
        ..f.destination()
    };
    let mut copy = back.begin(Prior::Complete(depart), OP).unwrap();
    let outgoing = copy.identify_source(&b_here, &hold).unwrap();
    let returning = Plan {
        outgoing: Some(outgoing),
        ..f.plan(source)
    };
    copy.prepare_existing(returning, &b_here, &hold).unwrap();
    assert!(copy.copy_permitted(returning));
    fs::remove_file(f._f.keys()).unwrap();
    fs::rename(&link, &second).unwrap();
    fs::rename(&prior, &link).unwrap();
    fs::write(f._f.keys(), &keys_before).unwrap();
    mode(&f._f.keys(), 0o600);
    drop(copy);
    let snapshot = Copied {
        plan: returning,
        ledger: Some(rows_before),
        protected: Some(keys_before),
    };
    let mut retry = back.resume(OP).unwrap();
    let proof = retry
        .publish_returning(returning, &snapshot.image(), &f.home, &hold)
        .unwrap();
    retry.confirm_installed(proof).unwrap();
    retry.finish(done()).unwrap();
    drop(retry);
    assert!(back.admit(Prior::Complete(OP)).is_err());
    assert!(
        Destination {
            retained: &[outgoing],
            ..f.destination()
        }
        .admit(Prior::Complete(OP))
        .unwrap()
        .current()
    );
    assert!(!entries.is_authorized(&cid(X)) && entries.is_authorized(&cid(Y)));
    f.home
        .with_lock(false, |s| {
            tx::inspect(s, time(), |home, now| {
                check(
                    home,
                    A,
                    &keys(12),
                    ProofKind::Traffic,
                    now,
                    Outcome::Revoked(A),
                );
                check(
                    home,
                    B,
                    &keys(16),
                    ProofKind::Traffic,
                    now,
                    Outcome::Traffic(B),
                );
                Ok(())
            })
        })
        .unwrap()
        .unwrap();
}

#[test]
fn receipt_interruption_before_or_after_intent_requires_recovery() {
    for after in [false, true] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::stale(&f, &hold);
        let record = receipt(&f);
        let intent = |path: &Path| {
            let bytes = fs::read(path).unwrap();
            let start = "spl-restore-v1".len() + 97;
            if bytes.len() <= start + 32 {
                return false;
            }
            let archive: serde_json::Value =
                serde_json::from_slice(&bytes[start..bytes.len() - 32]).unwrap();
            archive["writing"].is_object()
        };
        let denied = Cell::new(false);
        let fault = |_: Intent| {
            let refuse = if after {
                intent(&record)
            } else {
                fs::read_dir(record.parent().unwrap())
                    .unwrap()
                    .any(|entry| {
                        let p = entry.unwrap().path();
                        candidate(p.file_name().unwrap().to_str().unwrap()) && intent(&p)
                    })
            };
            if refuse {
                denied.set(true);
            }
            !denied.get()
        };
        let dest = Destination {
            authorized: &fault,
            ..f.destination()
        };
        let mut copy = dest.resume(OP).unwrap();
        let old = fs::read(f.history()).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert!(denied.get());
        drop(copy);
        assert_eq!(intent(&record), after);
        assert_eq!(fs::read(f.history()).unwrap(), old);
        assert_eq!(
            fs::read(f._f.keys()).unwrap(),
            *snapshot.protected.as_ref().unwrap()
        );
        snapshot.finish(&f, &hold, false);
    }
}

#[test]
fn clock_advance_after_publication_fences_confirmation_and_finish() {
    for late in [false, true] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::stale(&f, &hold);
        let mut copy = f.destination().resume(OP).unwrap();
        let proof = copy
            .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .unwrap();
        let pending = fs::read(receipt(&f)).unwrap();
        if late {
            copy.confirm_installed(proof).unwrap();
        }
        let high = time() + RETENTION + 90;
        f.home.watermark.advance(high);
        if !late {
            assert!(copy.confirm_installed(proof).is_err());
        }
        assert!(copy.finish(done()).is_err());
        assert_eq!(fs::read(receipt(&f)).unwrap(), pending);
        assert!(restore::test_time(f.destination().expected_target, 0) >= high);
        drop(copy);
        snapshot.finish(&f, &hold, true);
    }
}

#[test]
fn final_receipt_checkpoint_refuses_substitution_before_rename() {
    for writing in [false, true] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::stale(&f, &hold);
        let record = receipt(&f);
        let changed = Cell::new(false);
        let replace = || {
            if changed.get() {
                return;
            }
            for entry in fs::read_dir(record.parent().unwrap()).unwrap() {
                let p = entry.unwrap().path();
                if !candidate(p.file_name().unwrap().to_str().unwrap()) {
                    continue;
                }
                let bytes = fs::read(p).unwrap();
                let start = "spl-restore-v1".len() + 97;
                if bytes.len() <= start + 32 {
                    continue;
                }
                let archive: serde_json::Value =
                    serde_json::from_slice(&bytes[start..bytes.len() - 32]).unwrap();
                if archive["layout"].is_object() && archive["writing"].is_object() == writing {
                    fs::write(&record, b"changed checkpoint").unwrap();
                    changed.set(true);
                }
            }
        };
        let d = Destination {
            authorized: &|i| {
                if !writing && matches!(i, Intent::Prerequisites(..)) {
                    replace();
                }
                true
            },
            ..f.destination()
        };
        let image = Image {
            attested: &|_| {
                if writing {
                    replace();
                }
                true
            },
            ..snapshot.image()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &image, &f.home, &hold)
                .is_err()
        );
        assert!(changed.get());
        assert_eq!(fs::read(&record).unwrap(), b"changed checkpoint");
        assert!(!copy.current());
    }
}

#[test]
fn attested_expiry_precedes_the_first_prerequisite_even_on_grant_loss() {
    for leading in 0..3 {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::stale(&f, &hold);
        let high = time() + RETENTION + 90;
        let mut image = snapshot.image();
        match leading {
            0 => image.high_water = high,
            1 => image.now = high,
            _ => {
                f.home.watermark.advance(high);
            }
        }
        let denied = Cell::new(false);
        let d = Destination {
            authorized: &|i| {
                if matches!(i, Intent::Prerequisites(..)) {
                    denied.set(true);
                }
                !denied.get()
            },
            ..f.destination()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &image, &f.home, &hold)
                .is_err()
        );
        assert!(denied.get());
        drop(copy);
        let record = fs::read(receipt(&f)).unwrap();
        let archive: serde_json::Value =
            serde_json::from_slice(&record["spl-restore-v1".len() + 97..record.len() - 32])
                .unwrap();
        assert!(archive["observed"].as_u64().unwrap() >= high);
        let archived: Vec<u8> =
            serde_json::from_value(archive["retained"][0]["protected"].clone()).unwrap();
        assert!(parse::<KeyFile>(&archived).unwrap().entries.is_empty());
        assert!(restore::test_time(d.expected_target, 0) >= high);
        assert!(f.home.watermark.advance(0) >= high);
        snapshot.finish(&f, &hold, true);
    }
}

#[test]
fn returning_layout_persists_expiry_before_history_publication() {
    let mut f = Installed::new();
    let hold = f.hold();
    let snapshot = Copied::stale(&f, &hold);
    let path = receipt(&f);
    let high = time() + RETENTION + 30;
    let advanced = Cell::new(false);
    let stopped = Cell::new(false);
    {
        let d = Destination {
            authorized: &|i| {
                if matches!(i, Intent::Prerequisites(..)) && !advanced.replace(true) {
                    f.home.watermark.advance(high);
                }
                if advanced.get() {
                    let bytes = fs::read(&path).unwrap();
                    let archive: serde_json::Value = serde_json::from_slice(
                        &bytes["spl-restore-v1".len() + 97..bytes.len() - 32],
                    )
                    .unwrap();
                    if archive["layout"].is_object() {
                        assert_eq!(archive["observed"], high);
                        assert!(archive["writing"].is_null());
                        stopped.set(true);
                    }
                }
                !stopped.get()
            },
            ..f.destination()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert!(stopped.get());
    }
    assert_eq!(
        fs::read(f._f.keys()).unwrap(),
        *snapshot.protected.as_ref().unwrap()
    );
    CLOCKS.get().unwrap().lock().unwrap().remove(&f._f.jid);
    restore::forget_time(f.destination().expected_target);
    f.home = HomeFiles::open(&f._f.journal, f.home.external.canonical_path(), f._f.jid).unwrap();
    snapshot.finish(&f, &hold, true);
}

#[test]
fn returning_legacy_settings_retain_the_original_grant_through_finish() {
    for fail in [None, Some(0), Some(1), Some(2)] {
        let f = Installed::new();
        let hold = f.hold();
        let snapshot = Copied::legacy(&f, &hold);
        let path = f._f.journal.join("config/journal.json");
        let before =
            br#"{"backup":{"pending_key_revocation":true,"recovery_key":"synthetic"},"extra":[2]}"#;
        fs::write(&path, before).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(before).unwrap();
        value["spl_backup_version"] = 1.into();
        let after = format!("{value:#}\n").into_bytes();
        let prior = fs::read(f.history()).unwrap();
        let owner = Owner::default();
        owner.review(&snapshot, &mut f.destination().resume(OP).unwrap());
        let expected = restore::Settings {
            legacy: true,
            grant: snapshot.plan.installation(owner.decision.get()).unwrap(),
            before: sha256(before),
            after: sha256(&after),
        };
        let observed = Cell::new(false);
        let interrupt = Cell::new(fail.is_none());
        let dest = Destination {
            authorized: &|intent| {
                if let Intent::Settings(settings) = intent {
                    assert!(settings == expected);
                    observed.set(true);
                    if interrupt.get() && fs::read(&path).unwrap() == after {
                        interrupt.set(false);
                        return false;
                    }
                }
                owner.accepts(&f, intent)
            },
            ..f.destination()
        };
        marker::FAIL_SYNC.set(fail);
        let mut copy = dest.resume(OP).unwrap();
        assert!(
            copy.publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
                .is_err()
        );
        assert!(observed.replace(false) && !interrupt.get());
        assert!(marker::FAIL_SYNC.get().is_none());
        assert_eq!(fs::read(&path).unwrap(), after);
        assert_eq!(fs::read(f.history()).unwrap(), prior);
        assert!(!sidecar(&f).exists());
        drop(copy);

        let mut retry = dest.resume(OP).unwrap();
        let proof = retry
            .publish_returning(snapshot.plan, &snapshot.image(), &f.home, &hold)
            .unwrap();
        assert!(observed.get());
        assert_eq!(fs::read(&path).unwrap(), after);
        owner.proof.set(Some(proof));
        owner.cleanup.set(true);
        retry.confirm_installed(proof).unwrap();
        if fail.is_none() {
            retry.finish(done()).unwrap();
            drop(retry);
            assert!(dest.admit(Prior::Complete(OP)).unwrap().current());
        } else {
            let pending = fs::read(receipt(&f)).unwrap();
            fs::remove_file(&path).unwrap();
            assert!(retry.finish(done()).is_err());
            assert_eq!(fs::read(receipt(&f)).unwrap(), pending);
            drop(retry);
            assert!(dest.admit(Prior::Complete(OP)).is_err());
            assert!(!dest.resume(OP).unwrap().copy_permitted(snapshot.plan));
        }
    }
}

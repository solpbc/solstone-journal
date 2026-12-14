// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{Cid, restore_import::ledger::Image, storage::tests::signed, tests::C};
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use restore::{CopyLease, PublishedSet};

const Z: Cid = [18; 32];
const LEGACY: Cid = [22; 32];
const NEW: Cid = [25; 32];
const RETIRED: Id = [29; 16];
const REMOVED: Cid = [26; 32];

fn cid(c: Cid) -> String {
    format!(
        "sha256:{}",
        c.iter().map(|b| format!("{b:02x}")).collect::<String>()
    )
}
fn done() -> restore::Outcome {
    restore::Outcome {
        integrity_verified: true,
        degraded: false,
        reconciled: true,
        helpers_drained: true,
    }
}
struct Cold {
    fixture: Fixture,
    root: Arc<JournalRoot>,
    profile: JournalRoot,
    hold: TargetRestoreHold,
    plan: Plan,
    ledger: Vec<u8>,
    backup: Option<Vec<u8>>,
    child: Cid,
}

impl Cold {
    fn new(protected: bool) -> Self {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.journal.join("config")).unwrap();
        let settings: &[u8] = if protected {
            br#"{"spl_backup_version":1}"#
        } else {
            b"{}"
        };
        fs::write(fixture.journal.join("config/journal.json"), settings).unwrap();
        let root = Arc::new(retained(&fixture.journal, false).unwrap());
        let profile = retained(&fixture.account, true).unwrap();
        let jid = fixture.jid;
        let plan = Plan {
            incoming: Binding {
                jid,
                operation: OP,
                snapshot: [7; 32],
                revision: [21; 32],
            },
            history: History::Absent,
            outgoing: None,
        };
        let mut ledger = AuthorizationLedger::new(&fixture.journal);
        let mut child = Z;
        let backup = protected.then(|| {
            let mut home = Generations::new(jid);
            home.migrate(A, X, keys(8)).unwrap();
            home.promote(A, time()).unwrap();
            home.migrate(B, Y, keys(12)).unwrap();
            home.migrate(RETIRED, REMOVED, keys(19)).unwrap();
            home.revoke(REMOVED, time()).unwrap();
            let ticket = home.issue(C, Z).unwrap();
            home.commit(ticket, keys(17), time()).unwrap();
            let (request, leaf) = signed(1);
            child = sha256(&leaf);
            home.stage_move(A, request, [28; 16], [38; 32], &leaf, time())
                .unwrap();
            let data = home.records().unwrap().protected;
            let path = fixture.keys();
            fs::create_dir(path.parent().unwrap()).unwrap();
            mode(path.parent().unwrap(), 0o700);
            fs::write(&path, &data).unwrap();
            mode(&path, 0o600);
            data
        });
        for id in [X, Y, LEGACY, Z, child]
            .into_iter()
            .take(if protected { 5 } else { 3 })
        {
            ledger
                .add(ClientEntry::new(
                    cid(id),
                    "fixture",
                    "2026-12-12",
                    load_committed_identity_bound(&root).unwrap().instance_id(),
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        let ledger = fs::read(ledger.authorized_clients_path()).unwrap();
        let hold = TargetRestoreHold::acquire(root.clone()).unwrap();
        let f = Self {
            fixture,
            root,
            profile,
            hold,
            plan,
            ledger,
            backup,
            child,
        };
        f.dest()
            .begin(Prior::First, OP)
            .unwrap()
            .prepare_empty(plan)
            .unwrap();
        f
    }
    fn dest(&self) -> Destination<'_> {
        Destination {
            journal: &self.root,
            profile: &self.profile,
            expected_target: restore::target(&self.root),
            retained: &[],
            authorized: &|_| true,
        }
    }
    fn image(&self) -> Image<'_> {
        Image {
            binding: self.plan.incoming,
            history: History::Absent,
            target: self.dest().expected_target,
            ledger: Some(&self.ledger),
            backup: self
                .backup
                .as_deref()
                .map_or(Backup::VerifiedLegacy, Backup::Protected),
            now: time(),
            high_water: 0,
            attested: &|_| true,
        }
    }
    fn lineage(&self) -> PathBuf {
        self.fixture.account.join("spl-lineage")
    }
    fn witness(&self) -> PathBuf {
        self.fixture
            .account
            .join("spl-witness")
            .join(self.fixture.home().name)
    }
    fn history(&self) -> PathBuf {
        self.lineage().join(self.fixture.home().name).join(HISTORY)
    }
    fn home(&self) -> HomeFiles {
        HomeFiles::open(&self.fixture.journal, &self.lineage(), self.fixture.jid).unwrap()
    }
    fn attempt(&self, copy: &mut CopyLease<'_>, selected: Option<&[Cid]>) -> Result<PublishedSet> {
        let image = self.image();
        copy.publish_new(self.plan, &image, image.review()?, selected, &self.hold)
    }
    fn finish(&self, selection: &[Cid]) {
        let mut copy = self.dest().resume(OP).unwrap();
        let proof = self.attempt(&mut copy, Some(selection)).unwrap();
        copy.confirm_installed(proof).unwrap();
        copy.finish(done()).unwrap();
        drop(copy);
        assert!(self.dest().admit(Prior::Complete(OP)).unwrap().current());
        let witness = retained(self.witness().parent().unwrap(), true).unwrap();
        assert!(
            !self
                .home()
                .before_first_upgrade(&self.root, &witness)
                .unwrap()
        );
        let mut ledger = AuthorizationLedger::new(&self.fixture.journal);
        for id in [X, Y, Z, self.child, LEGACY] {
            assert_eq!(ledger.is_authorized(&cid(id)), selection.contains(&id));
        }
    }
}

#[test]
fn independent_choice_before_cold_profile_installation() {
    let f = Cold::new(true);
    let image = f.image();
    let decision = image
        .review()
        .unwrap()
        .apply(&image, Some(&[Y, X]))
        .unwrap()
        .decision();
    let approved = f.plan.installation(decision).unwrap();
    let d = Destination {
        authorized: &|i| !matches!(i,Intent::Install(other,_) if other!=approved),
        ..f.dest()
    };
    for wrong in [
        None,
        Some([Y].as_slice()),
        Some([X, Z].as_slice()),
        Some([f.child].as_slice()),
    ] {
        let mut copy = d.resume(OP).unwrap();
        assert!(f.attempt(&mut copy, wrong).is_err());
        assert!(!f.lineage().exists() && !f.witness().parent().unwrap().exists());
    }
    let mut copy = d.resume(OP).unwrap();
    let proof = f.attempt(&mut copy, Some(&[X, Y])).unwrap();
    copy.confirm_installed(proof).unwrap();
    copy.finish(done()).unwrap();
    drop(copy);
    let home = f.home();
    home.with_lock(false, |s| {
        tx::inspect(s, time(), |state, now| {
            check(
                state,
                A,
                &keys(8),
                ProofKind::Traffic,
                now,
                Outcome::Traffic(A),
            );
            check(
                state,
                B,
                &keys(12),
                ProofKind::Traffic,
                now,
                Outcome::Traffic(B),
            );
            check(state, C, &keys(17), ProofKind::Traffic, now, Outcome::Retry);
            check(
                state,
                RETIRED,
                &keys(19),
                ProofKind::Move,
                now,
                Outcome::Revoked(RETIRED),
            );
            assert!(state.permits_legacy(Y) && !state.permits_legacy(X));
            assert!(
                !state.permits_legacy(LEGACY)
                    && !state.permits_legacy(f.child)
                    && !state.permits_legacy(Z)
            );
            Ok(())
        })
    })
    .unwrap()
    .unwrap();
}

#[test]
fn each_creation_survives_restart_but_never_a_changed_selection() {
    for at in 1..=6 {
        let f = Cold::new(false);
        let interrupted = Cell::new(false);
        let d = Destination {
            authorized: &|i| {
                if let Intent::Install(_, s) = i {
                    let count = [
                        s.lineage,
                        s.witnesses,
                        s.witness,
                        s.journal,
                        s.lock,
                        s.marker,
                    ]
                    .into_iter()
                    .flatten()
                    .count();
                    if count == at {
                        interrupted.set(true);
                    }
                }
                !interrupted.get()
            },
            ..f.dest()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(f.attempt(&mut copy, Some(&[X])).is_err());
        assert!(interrupted.get() && !copy.current());
        drop(copy);
        assert!(
            f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[Y]))
                .is_err()
        );
        assert!(!f.history().exists());
        f.finish(&[X]);
    }
}

#[test]
fn previously_seen_marker_or_lock_cannot_disappear_or_be_replaced_through_finish() {
    for i in 0..3 {
        for after in [false, true] {
            let f = Cold::new(false);
            let mut copy = f.dest().resume(OP).unwrap();
            let proof = f.attempt(&mut copy, Some(&[Y])).unwrap();
            if after {
                copy.confirm_installed(proof).unwrap();
            }
            let path = [
                f.witness(),
                f.history().with_file_name(LOCK),
                f.history().with_file_name(installation::UPGRADE),
            ][i]
                .clone();
            let saved = path.with_extension("replaced");
            fs::rename(&path, &saved).unwrap();
            if after {
                fs::copy(&saved, &path).unwrap();
            }
            if !after {
                assert!(copy.confirm_installed(proof).is_err());
            }
            assert!(copy.finish(done()).is_err());
            drop(copy);
            assert!(f.dest().admit(Prior::Complete(OP)).is_err());
            assert!(
                f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[Y]))
                    .is_err()
            );
            if after {
                fs::remove_file(&path).unwrap();
            }
            fs::rename(&saved, &path).unwrap();
            f.finish(&[Y]);
        }
    }
}

#[test]
fn confirmed_empty_cap_on_later_restore_only_admits_new_local_issuance() {
    let f = Cold::new(false);
    f.finish(&[]);
    let home = f.home();
    home.with_lock(false, |s| tx::legacy_pair(s, NEW, time()).unwrap())
        .unwrap();
    let mut ledger = AuthorizationLedger::new(&f.fixture.journal);
    let operation = [48; 32];
    let mut restore = f.dest().begin(Prior::Complete(OP), operation).unwrap();
    let source = restore.identify_source(&home, &f.hold).unwrap();
    let history = History::Surviving {
        target: f.dest().expected_target,
        committed: source.committed,
    };
    let plan = Plan {
        incoming: Binding {
            operation,
            ..f.plan.incoming
        },
        outgoing: Some(source),
        history,
    };
    restore.prepare_existing(plan, &home, &f.hold).unwrap();
    assert!(restore.copy_permitted(plan));
    fs::remove_file(f.fixture.keys()).unwrap();
    fs::write(ledger.authorized_clients_path(), &f.ledger).unwrap();
    ledger
        .add(ClientEntry::new(
            cid(NEW),
            "new",
            "2026-12-13",
            load_committed_identity_bound(&f.root)
                .unwrap()
                .instance_id(),
            ClientRole::Roleless,
        ))
        .unwrap();
    let bytes = fs::read(ledger.authorized_clients_path()).unwrap();
    let image = Image {
        history,
        binding: plan.incoming,
        ledger: Some(&bytes),
        ..f.image()
    };
    let proof = restore
        .publish_returning(plan, &image, &home, &f.hold)
        .unwrap();
    restore.confirm_installed(proof).unwrap();
    restore.finish(done()).unwrap();
    drop(restore);
    for id in [X, Y, LEGACY] {
        assert!(!ledger.is_authorized(&cid(id)));
    }
    assert!(ledger.is_authorized(&cid(NEW)));
    assert!(
        f.dest()
            .admit(Prior::Complete(operation))
            .unwrap()
            .current()
    );
}

#[test]
fn refuses_partial_history_and_external_first_run_evidence() {
    for outside in [false, true] {
        let f = Cold::new(false);
        let path = if outside { f.witness() } else { f.history() };
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        mode(path.parent().unwrap(), 0o700);
        if !outside {
            mode(&f.lineage(), 0o700);
        }
        let bytes = if outside {
            format!("spl-installed-v1/{}\n", f.fixture.home().name).into_bytes()
        } else {
            vec![0; 64]
        };
        fs::write(&path, &bytes).unwrap();
        mode(&path, 0o600);
        let mut copy = f.dest().resume(OP).unwrap();
        assert!(f.attempt(&mut copy, Some(&[X])).is_err());
        assert_eq!(fs::read(path).unwrap(), bytes);
        assert_eq!(f.lineage().exists(), !outside);
        assert_eq!(f.witness().exists(), outside);
    }
}

#[test]
fn expiry_observed_while_installing_survives_interrupted_first_history() {
    for after in [false, true] {
        let f = Cold::new(true);
        let high = time() + RETENTION + 100;
        let advanced = Cell::new(false);
        let entered = Cell::new(false);
        let d = Destination {
            authorized: &|i| {
                if matches!(i,Intent::Install(_,s) if s.witness.is_some())
                    && !advanced.replace(true)
                {
                    HomeFiles::clocks(f.fixture.jid).unwrap().1.advance(high);
                }
                if f.fixture.keys().exists()
                    && fs::read(f.fixture.keys()).unwrap() != *f.backup.as_ref().unwrap()
                    && f.history().is_file() == after
                {
                    entered.set(true);
                }
                !entered.get()
            },
            ..f.dest()
        };
        let mut copy = d.resume(OP).unwrap();
        assert!(f.attempt(&mut copy, Some(&[X, Y])).is_err());
        assert!(advanced.get() && entered.get());
        drop(copy);
        assert_eq!(f.history().exists(), after);
        assert!(
            !parse::<KeyFile>(&fs::read(f.fixture.keys()).unwrap())
                .unwrap()
                .entries
                .iter()
                .any(|(id, _)| *id == RETIRED)
        );
        let mut changed = f.dest().resume(OP).unwrap();
        assert!(f.attempt(&mut changed, Some(&[X])).is_err());
        drop(changed);
        let mut altered = f.ledger.clone();
        altered.push(b' ');
        let wrong = Image {
            ledger: Some(&altered),
            ..f.image()
        };
        assert!(
            f.dest()
                .resume(OP)
                .unwrap()
                .publish_new(
                    f.plan,
                    &wrong,
                    wrong.review().unwrap(),
                    Some(&[X, Y]),
                    &f.hold
                )
                .is_err()
        );
        if after {
            let saved = fs::read(f.fixture.keys()).unwrap();
            fs::write(f.fixture.keys(), f.backup.as_ref().unwrap()).unwrap();
            assert!(
                f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X, Y]))
                    .is_err()
            );
            fs::write(f.fixture.keys(), saved).unwrap();
        }
        f.finish(&[Y, X]);
        f.home()
            .with_lock(false, |s| {
                tx::inspect(s, 1, |state, now| {
                    assert!(now >= high);
                    check(
                        state,
                        RETIRED,
                        &keys(19),
                        ProofKind::Move,
                        1,
                        Outcome::Retry,
                    );
                    check(
                        state,
                        B,
                        &keys(12),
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
}

fn receipt(f: &Cold) -> PathBuf {
    fs::read_dir(f.profile.canonical_path().join("spl-restore-v1"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("receipt")
}

#[test]
fn witness_checkpoint_persists_expiry_before_first_history() {
    let f = Cold::new(true);
    let high = time() + RETENTION + 100;
    let target = f.dest().expected_target;
    let path = receipt(&f);
    let advanced = Cell::new(false);
    let stopped = Cell::new(false);
    let d = Destination {
        authorized: &|i| {
            if matches!(i, Intent::Install(_,s) if s.witness.is_some()) {
                if !advanced.replace(true) {
                    HomeFiles::clocks(f.fixture.jid).unwrap().1.advance(high);
                }
                let bytes = fs::read(&path).unwrap();
                let archive: serde_json::Value =
                    serde_json::from_slice(&bytes["spl-restore-v1".len() + 97..bytes.len() - 32])
                        .unwrap();
                if archive["first"]["setup"]["witness"].is_array() {
                    assert_eq!(archive["observed"], high);
                    stopped.set(true);
                }
            }
            !stopped.get()
        },
        ..f.dest()
    };
    let mut copy = d.resume(OP).unwrap();
    assert!(f.attempt(&mut copy, Some(&[X, Y])).is_err());
    assert!(stopped.get() && !f.history().parent().unwrap().exists());
    assert_eq!(
        fs::read(f.fixture.keys()).unwrap(),
        *f.backup.as_ref().unwrap()
    );
    drop(copy);
    CLOCKS.get().unwrap().lock().unwrap().remove(&f.fixture.jid);
    restore::forget_time(target);
    f.finish(&[X, Y]);
    assert!(
        !parse::<KeyFile>(&fs::read(f.fixture.keys()).unwrap())
            .unwrap()
            .entries
            .iter()
            .any(|(id, _)| *id == RETIRED)
    );
}

#[test]
fn unexpected_lineage_content_before_lock_refuses_resume() {
    for name in [HISTORY, "unrecognized", ".tmp_42_1.tmp"] {
        let f = Cold::new(false);
        let d = Destination {
            authorized: &|i| !matches!(i, Intent::Install(_,s) if s.journal.is_some()),
            ..f.dest()
        };
        assert!(f.attempt(&mut d.resume(OP).unwrap(), Some(&[X])).is_err());
        let extra = f.history().with_file_name(name);
        fs::write(&extra, b"other").unwrap();
        mode(&extra, 0o600);
        let record = receipt(&f);
        let pending = fs::read(&record).unwrap();
        assert!(
            f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
                .is_err()
        );
        assert_eq!(fs::read(record).unwrap(), pending);
        assert_eq!(fs::read(&extra).unwrap(), b"other");
        assert!(!f.history().with_file_name(LOCK).exists());
        assert!(!f.history().with_file_name(installation::UPGRADE).exists());
        fs::remove_file(extra).unwrap();
        f.finish(&[X]);
    }
}

#[test]
fn witness_change_during_last_grant_preserves_pending() {
    let f = Cold::new(false);
    let path = receipt(&f);
    let armed = Cell::new(false);
    let changed = Cell::new(false);
    let saved = f.witness().with_extension("saved");
    let d = Destination {
        authorized: &|i| {
            if armed.get()
                && !changed.get()
                && matches!(i, Intent::PublishedSet(_))
                && fs::read_dir(path.parent().unwrap()).unwrap().any(|entry| {
                    let p = entry.unwrap().path();
                    candidate(p.file_name().unwrap().to_str().unwrap())
                        && fs::read(p).unwrap().get("spl-restore-v1".len() + 32) == Some(&2)
                })
            {
                fs::rename(f.witness(), &saved).unwrap();
                fs::copy(&saved, f.witness()).unwrap();
                changed.set(true);
            }
            true
        },
        ..f.dest()
    };
    let mut copy = d.resume(OP).unwrap();
    let proof = f.attempt(&mut copy, Some(&[X])).unwrap();
    copy.confirm_installed(proof).unwrap();
    let pending = fs::read(&path).unwrap();
    armed.set(true);
    assert!(copy.finish(done()).is_err());
    assert!(changed.get());
    drop(copy);
    assert_eq!(fs::read(&path).unwrap(), pending);
    assert!(f.dest().admit(Prior::Complete(OP)).is_err());
    fs::rename(saved, f.witness()).unwrap();
    f.finish(&[X]);
}

#[test]
fn interrupted_marker_is_retried_only_after_lock_checkpoint() {
    let f = Cold::new(false);
    let marker = f.history().with_file_name(installation::UPGRADE);
    let dir = marker.parent().unwrap();
    let d = Destination {
        authorized: &|i| {
            !matches!(i, Intent::Install(_,s) if s.lock.is_some() &&
                fs::read_dir(dir).unwrap().any(|e| candidate(e.unwrap().file_name().to_str().unwrap())))
        },
        ..f.dest()
    };
    assert!(f.attempt(&mut d.resume(OP).unwrap(), Some(&[X])).is_err());
    assert!(dir.join(LOCK).is_file() && !marker.exists());
    let orphan = dir.join(".tmp_42_1.tmp");
    fs::write(&orphan, b"partial").unwrap();
    mode(&orphan, 0o600);
    let bound = retained(dir, true).unwrap();
    let owner = FlatDirectory::from_root(&bound).unwrap();
    let competing = acquire(
        &owner,
        &check_file(&owner, LOCK).unwrap().unwrap(),
        Duration::ZERO,
    )
    .unwrap();
    assert!(
        f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
            .is_err()
    );
    assert_eq!(fs::read(&orphan).unwrap(), b"partial");
    assert!(!marker.exists());
    drop(competing);
    f.finish(&[X]);
    assert!(!orphan.exists());
}

#[test]
fn settings_rename_after_helper_drain_before_witness_recovers_only_original_choice() {
    let f = Cold::new(false);
    let config = f.fixture.journal.join("config/journal.json");
    let old =
        br#"{"backup":{"recovery_key":"synthetic","pending_key_revocation":true},"extra":[2]}"#;
    fs::write(&config, old).unwrap();
    let mut copy = f.dest().resume(OP).unwrap();
    let helper = copy.helper_hold().unwrap();
    assert!(f.attempt(&mut copy, Some(&[X])).is_err());
    assert_eq!(fs::read(&config).unwrap(), old);
    drop(helper);
    drop(copy);
    let stopped = Cell::new(false);
    let image = f.image();
    let decision = image
        .review()
        .unwrap()
        .apply(&image, Some(&[X]))
        .unwrap()
        .decision();
    let grant = f.plan.installation(decision).unwrap();
    let d = Destination {
        authorized: &|intent| {
            if let Intent::Settings(s) = intent {
                assert!(s.legacy && s.before == sha256(old) && s.grant == grant);
                let data = fs::read(&config).unwrap();
                if sha256(&data) == s.after {
                    stopped.set(true);
                    let receipt = fs::read(receipt(&f)).unwrap();
                    let archive: serde_json::Value = serde_json::from_slice(
                        &receipt["spl-restore-v1".len() + 97..receipt.len() - 32],
                    )
                    .unwrap();
                    assert_eq!(archive["copied"], true);
                    assert_eq!(archive["marked"], false);
                    assert!(archive["settings"].is_object());
                    assert!(!f.witness().exists());
                }
            }
            !stopped.get()
        },
        ..f.dest()
    };
    assert!(f.attempt(&mut d.resume(OP).unwrap(), Some(&[X])).is_err());
    assert!(stopped.get() && !f.lineage().exists());
    let saved = fs::read(&config).unwrap();
    let mut map: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(
        map.as_object_mut().unwrap().remove("spl_backup_version"),
        Some(1.into())
    );
    assert_eq!(
        map,
        serde_json::from_slice::<serde_json::Value>(old).unwrap()
    );
    let mut retry = f.dest().resume(OP).unwrap();
    assert!(!retry.copy_permitted(f.plan));
    assert!(f.attempt(&mut retry, Some(&[Y])).is_err());
    drop(retry);
    fs::write(&config, br#"{"spl_backup_version":1}"#).unwrap();
    assert!(
        f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
            .is_err()
    );
    fs::write(&config, &saved).unwrap();
    f.finish(&[X]);
}

#[test]
fn marked_restore_refuses_lost_version_through_complete() {
    for protected in [true, false] {
        let f = Cold::new(protected);
        let path = f.fixture.journal.join("config/journal.json");
        if protected {
            let saved = fs::read(&path).unwrap();
            fs::write(&path, b"{}").unwrap();
            assert!(
                f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
                    .is_err()
            );
            assert!(!f.lineage().exists());
            fs::write(&path, saved).unwrap();
        }
        let mut copy = f.dest().resume(OP).unwrap();
        let proof = f.attempt(&mut copy, Some(&[X])).unwrap();
        copy.confirm_installed(proof).unwrap();
        let pending = fs::read(receipt(&f)).unwrap();
        let saved = fs::read(&path).unwrap();
        fs::write(&path, b"{}").unwrap();
        assert!(copy.finish(done()).is_err());
        drop(copy);
        assert_eq!(pending, fs::read(receipt(&f)).unwrap());
        assert!(
            f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
                .is_err()
        );
        fs::write(&path, saved).unwrap();
        f.finish(&[X]);
    }
}

#[test]
fn installed_version_requires_fresh_file_and_directory_durability() {
    for at in 0..3 {
        let f = Cold::new(true);
        let path = f.fixture.journal.join("config/journal.json");
        let previous = fs::metadata(&path).unwrap().ino();
        marker::FAIL_SYNC.set(Some(at));
        assert!(
            f.attempt(&mut f.dest().resume(OP).unwrap(), Some(&[X]))
                .is_err()
        );
        assert!(marker::FAIL_SYNC.get().is_none());
        assert!(!f.witness().exists() && !f.history().exists());
        assert_eq!(fs::metadata(&path).unwrap().ino(), previous);
        f.finish(&[X]);
    }
}

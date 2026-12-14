// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::common::Digest;
use super::*;
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};
const A: Digest = [17; 32];
const B: Digest = [18; 32];
use Prior::{Clean, Complete, First};

pub(super) fn fixture(run: impl FnOnce(Destination<'_>, PathBuf)) {
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path().canonicalize().unwrap();

    fs::create_dir(base.join("solstone-journal")).unwrap();
    fs::create_dir(base.join("journal")).unwrap();
    let profile = retained(&base.join("solstone-journal"), false).unwrap();
    let journal = retained(&base.join("journal"), false).unwrap();
    let expected_target = target(&journal);
    let name = expected_target
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let path = profile.canonical_path().join(BASE).join(name);
    let dest = Destination {
        journal: &journal,
        profile: &profile,
        expected_target,
        retained: &[],
        authorized: &|_| true,
    };
    run(dest, path);
}

pub(super) fn fresh(operation: Digest) -> Plan {
    use crate::generations::restore_import::{Binding, History};
    Plan {
        incoming: Binding {
            operation,
            snapshot: [33; 32],
            revision: [44; 32],
            jid: [5; 16],
        },
        outgoing: None,
        history: History::Absent,
    }
}

pub(super) fn done() -> Outcome {
    Outcome {
        integrity_verified: true,
        degraded: false,
        reconciled: true,
        helpers_drained: true,
    }
}

#[path = "../../destination_tests.rs"]
mod unix_restore;

#[test]
fn unix_restore_rechecks_every_receipt_and_directory() {
    for item in [RECEIPT, LOCK, "container", "dir", "profile", "journal"] {
        fixture(|d, path| {
            let mut copy = d.begin(First, A).unwrap();
            let original = match item {
                "profile" => d.profile.canonical_path().to_owned(),
                "journal" => d.journal.canonical_path().to_owned(),
                "container" => path.parent().unwrap().to_owned(),
                "dir" => path.clone(),
                _ => path.join(item),
            };
            let saved = original.with_extension("held");
            fs::rename(&original, &saved).unwrap();
            if saved.is_dir() {
                fs::create_dir(&original).unwrap();
            } else {
                fs::copy(&saved, &original).unwrap();
            }
            assert!(!copy.current());
            if saved.is_dir() {
                fs::remove_dir(&original).unwrap();
            }
            fs::rename(&saved, &original).unwrap();
            assert!(!copy.current());
            assert!(copy.finish(done()).is_err());
            drop(copy);
            assert!(d.resume(A).unwrap().current());
        })
    }
}

#[test]
fn unix_restore_identity_and_permissions() {
    fixture(|d, path| {
        let foreign = Destination {
            expected_target: [42; 32],
            ..d
        };
        assert!(foreign.admit(First).is_err());
        assert!(!path.exists());
        drop(d.admit(First).unwrap());
        for item in [path.join(LOCK), path.join(RECEIPT), path.clone()] {
            let old = fs::metadata(&item).unwrap().permissions();
            fs::set_permissions(&item, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(d.begin(Clean, A).is_err());
            assert_eq!(
                fs::metadata(&item).unwrap().permissions().mode() & 0o777,
                0o755
            );
            fs::set_permissions(&item, old).unwrap();
        }
        let inner = retained(&path, true).unwrap();
        let bad = Destination {
            journal: &inner,
            expected_target: target(&inner),
            ..d
        };
        assert!(bad.admit(First).is_err());
        let receipt = path.join(RECEIPT);
        let link = path.join("copy");
        fs::hard_link(&receipt, &link).unwrap();
        assert!(d.admit(Clean).is_err());
        fs::remove_file(link).unwrap();
        assert!(d.admit(Clean).unwrap().current());
    })
}

#[test]
fn unix_restore_unconfirmed_finish_rechecks_exact_survivor() {
    for revert in [true, false] {
        fixture(|d, path| {
            let file = path.join(RECEIPT);
            let complete = Phase::Complete(A).bytes(d.expected_target).unwrap();
            let guarded = Destination {
                authorized: &|intent| {
                    !matches!(intent, Intent::Finish(_)) || fs::read(&file).unwrap() != complete
                },
                ..d
            };
            let mut copy = guarded.begin(First, A).unwrap();
            copy.prepare_stage(fresh(A), None).unwrap();
            copy.accept_publication(fresh(A)).unwrap();
            let pending = fs::read(&file).unwrap();
            assert!(copy.finish(done()).is_err());
            assert_eq!(fs::read(&file).unwrap(), complete);
            assert!(!copy.current());
            drop(copy);
            if revert {
                fs::write(&file, pending).unwrap();
                assert!(d.admit(Complete(A)).is_err());
                let mut retry = d.resume(A).unwrap();
                retry.accept_publication(fresh(A)).unwrap();
                retry.finish(done()).unwrap();
            }
            assert!(d.resume(A).is_err());
            assert!(d.admit(Complete(A)).unwrap().current());
        });
    }
}

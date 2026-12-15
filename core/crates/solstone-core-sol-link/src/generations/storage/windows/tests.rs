// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    publication as tx,
    tests::{A, X, Y, keys},
};
use io::atomic::{
    run_with_windows_detailed_atomic_barrier as barrier,
    run_with_windows_detailed_atomic_faults as faults,
};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

#[cfg(all(test, feature = "full-tests"))]
mod admission;
#[cfg(all(test, feature = "full-tests"))]
mod restart;
mod startup;

struct Fixture {
    _temp: TempDir,
    journal: PathBuf,
    account: PathBuf,
    jid: Id,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let journal = base.join("journal");
        let account = base.join("account");
        fs::create_dir(&account).unwrap();

        let dir = journal.join("link/ca");
        fs::create_dir_all(&dir).unwrap();
        let ca = crate::ca::generate_ca().unwrap();
        let uuid = crate::ca::jid_from_spki(ca.spki_der()).unwrap();
        let hex = uuid.replace('-', "");
        let jid = std::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap());
        fs::write(dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            journal.join("link/state.json"),
            format!(r#"{{"instance_id":"{uuid}","home_label":"Home"}}"#),
        )
        .unwrap();
        Self {
            _temp: temp,
            journal,
            account,
            jid,
        }
    }
    fn home(&self) -> HomeFiles {
        HomeFiles::open(&self.journal, &self.account, self.jid).unwrap()
    }
    fn initialized(&self) -> HomeFiles {
        let home = self.home();
        home.with_lock(true, |store| tx::initialize(store, 1))
            .unwrap()
            .unwrap();
        home
    }
    fn keys(&self) -> PathBuf {
        self.lineage().join(KEYS)
    }
    fn lineage(&self) -> PathBuf {
        self.account.join(self.home().name)
    }
    fn refused(&self) {
        assert!(!matches!(
            self.home()
                .with_lock(false, |store| tx::inspect(store, 9, |_, _| Ok(()))),
            Ok(Ok(()))
        ));
    }
}

#[test]
fn bound_restart_and_contention() {
    let f = Fixture::new();
    f.refused();
    assert!(!f.lineage().exists() && !f.keys().exists());
    let home = f.initialized();
    assert_eq!(format!("{home:?}"), "HomeFiles([redacted])");
    home.with_lock(false, |store| {
        assert_eq!(format!("{store:?}"), "WindowsRecords([redacted])");
        assert!(f.home().locked(false, Duration::ZERO, |_| ()).is_err());
        let ticket = tx::issue(store, A, X, 5).unwrap();
        tx::commit(store, ticket, keys(9), 9).unwrap();
        tx::revoke(store, Y, 10).unwrap();
    })
    .unwrap();
    assert!(!f.journal.join("link/spl2").exists());
    f.home()
        .with_lock(false, |store| {
            tx::inspect(store, 7, |home, now| {
                assert_eq!(now, 10);
                assert!(!home.permits_legacy(X) && !home.permits_legacy(Y));
                Ok(())
            })
            .unwrap();
            tx::promote(store, A, 11).unwrap();
        })
        .unwrap();
}

#[test]
fn native_commit_reopen_and_real_flush_failures() {
    for (point, n, expected) in [
        ("fsync-file", 2, tx::Failure::NoWrite),
        ("ntfs-writable", 3, tx::Failure::NoWrite),
        ("ntfs-writable", 4, tx::Failure::Uncertain),
        ("ntfs-writable", 5, tx::Failure::Uncertain),
    ] {
        let f = Fixture::new();
        f.initialized()
            .with_lock(false, |s| {
                let ticket = tx::issue(s, A, X, 5).unwrap();
                let (result, seen, _) =
                    faults([(point, n, 112)], || tx::commit(s, ticket, keys(9), 10));
                assert!(seen.iter().filter(|v| **v == point).count() >= n);
                assert_eq!(result, Err(expected));
            })
            .unwrap();
        f.home()
            .with_lock(false, |s| {
                tx::inspect(s, 11, |home, _| {
                    assert_eq!(
                        home.keys.contains_key(&A),
                        expected == tx::Failure::Uncertain
                    );
                    assert!(!home.permits_legacy(X));
                    Ok(())
                })
            })
            .unwrap()
            .unwrap();
    }
}

#[test]
fn refusal_before_creation_and_bad_primary_never_falls_back() {
    let f = Fixture::new();
    let home = f.home();
    assert!(HomeFiles::open(&f.journal, &f.account, A).is_err());
    assert!(HomeFiles::open(&f.journal, &f.journal.join("link"), f.jid).is_err());
    assert!(HomeFiles::open(&f.journal, &f.account.parent().unwrap().join("."), f.jid).is_err());
    let state = f.journal.join("link/state.json");
    fs::rename(&state, f.journal.join("link/ca/state.json")).unwrap();
    f.home();
    for bad in [
        "{",
        r#"{"instance_id":"00000000-0000-0000-0000-000000000000","home_label":"Wrong"}"#,
    ] {
        fs::write(&state, bad).unwrap();
        assert!(home.with_lock(true, |_| ()).is_err());
    }
    fs::remove_file(&state).unwrap();
    fs::create_dir(&state).unwrap();
    assert!(home.with_lock(true, |_| ()).is_err());
    assert!(!f.account.join(&home.name).try_exists().unwrap());
    fs::remove_dir(&state).unwrap();
    let home = f.initialized();
    let lock = f.lineage().join(LOCK);
    fs::remove_file(&lock).unwrap();
    assert!(home.with_lock(false, |_| ()).is_err());
    assert!(!lock.try_exists().unwrap());
}

#[test]
fn acknowledged_removal_survives_recovery_and_failed_barriers() {
    let f = Fixture::new();
    f.initialized()
        .with_lock(false, |s| {
            let ticket = tx::issue(s, A, X, 5).unwrap();
            tx::commit(s, ticket, keys(9), 10).unwrap();
            tx::promote(s, A, 11).unwrap();
            tx::revoke(s, X, 12).unwrap();
        })
        .unwrap();
    for n in [1, 2] {
        f.home()
            .with_lock(false, |s| {
                let (result, _, moves) = faults([("ntfs-writable", n, 5)], || {
                    tx::inspect(s, 13, |_, _| -> Result<()> { panic!() })
                });
                assert!(result.is_err());
                assert_eq!(moves, 0);
            })
            .unwrap();
    }
    f.home()
        .with_lock(false, |s| {
            tx::inspect(s, 10, |home, now| {
                assert!(now >= 13);
                assert!(!home.permits_legacy(X));
                assert!(!matches!(
                    home.keys.get(&A),
                    Some(crate::generations::Secret::Live(..))
                ));
                Ok(())
            })
            .unwrap();
        })
        .unwrap();
}

#[test]
fn committed_and_finalizing_guards_reject_an_identical_sibling_on_another_file() {
    for committing in [false, true] {
        let f = Fixture::new();
        let home = f.initialized();
        let path = f.keys();
        home.with_lock(false, |s| {
            let ticket = tx::issue(s, A, X, 5).unwrap();
            let dir = path.parent().unwrap().to_owned();
            let (result, hit) = barrier(
                "ntfs-recheck",
                if committing { 5 } else { 2 },
                move || {
                    let bytes = fs::read(&path).unwrap();
                    fs::rename(&path, dir.join("displaced")).unwrap();
                    fs::write(&path, bytes).unwrap();
                },
                || {
                    if committing {
                        tx::commit(s, ticket, keys(9), 10)
                    } else {
                        tx::inspect(s, 10, |_, _| -> Result<()> { panic!() })
                            .map_err(|_| tx::Failure::Uncertain)
                    }
                },
            );
            assert!(hit);
            assert_eq!(result, Err(tx::Failure::Uncertain));
        })
        .unwrap();
    }
}

#[test]
fn target_changed_in_place_before_rename_is_not_overwritten() {
    let f = Fixture::new();
    let home = f.initialized();
    let history = f.lineage().join(HISTORY);
    let path = history.clone();
    home.with_lock(false, |s| {
        let (result, hit) = barrier(
            "rename",
            1,
            move || fs::write(path, b"other").unwrap(),
            || tx::revoke(s, Y, 8),
        );
        assert!(hit && result.is_err());
    })
    .unwrap();
    assert_eq!(fs::read(history).unwrap(), b"other");
    f.refused();
}

#[test]
fn failed_sweep_at_expiry_cannot_rewind_across_guards() {
    use spl_core::proof::{Auth, Pending, ProofKind, Refusal};
    let f = Fixture::new();
    let home = f.initialized();
    let orphan = f.lineage().join(".tmp_42_99.tmp");
    let unrelated = f.lineage().join(".tmp_keep.tmp");
    fs::write(&unrelated, b"other").unwrap();
    home.with_lock(false, |s| {
        let ticket = tx::issue(s, A, X, 5).unwrap();
        tx::commit(s, ticket, keys(9), 10).unwrap();
        io::publish_ntfs_record(&s.dir, orphan.file_name().unwrap(), b"orphan", &|| Ok(()))
            .unwrap();
    })
    .unwrap();
    let auth = |cb| {
        let (_, wire) = Pending::begin(ProofKind::Traffic, A, cb, &keys(9).dev).unwrap();
        Auth::decode(&wire, cb).unwrap()
    };
    home.with_lock(false, |s| {
        let (result, steps, _) = faults([("ntfs-empty-writable", 1, 5)], || {
            tx::verify(s, 910, auth([31; 32]))
        });
        assert!(steps.contains(&"ntfs-empty-writable"));
        assert!(matches!(result, Err(Refusal::Unavailable)));
    })
    .unwrap();
    assert_eq!(fs::metadata(&orphan).unwrap().len(), 0);
    f.home()
        .with_lock(false, |s| {
            assert!(matches!(
                tx::verify(s, 909, auth([32; 32])),
                Err(Refusal::Unknown)
            ));
            assert!(tx::promote(s, A, 909).is_err());
        })
        .unwrap();
    assert!(!orphan.try_exists().unwrap());
    assert_eq!(fs::read(unrelated).unwrap(), b"other");
}

#[test]
fn private_key_parse_errors_never_report_malformed_material_or_location() {
    use std::error::Error;
    let f = Fixture::new();
    fs::write(f.journal.join("link/ca/private.pem"), b"fixture-secret\xff").unwrap();
    let error = load_committed_identity_bound(&root(&f.journal).unwrap())
        .err()
        .unwrap();
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains("fixture-secret") && !shown.contains("private.pem"));
    assert!(error.source().is_none());
}

#[test]
fn first_creation_interrupted_at_each_half_needs_explicit_recovery() {
    for n in [1, 2] {
        let f = Fixture::new();
        let home = f.home();
        home.with_lock(true, |s| {
            let (result, steps, moves) = faults([("fsync-file", n, 112)], || tx::initialize(s, 1));
            assert!(result.is_err());
            assert_eq!(
                steps.iter().filter(|step| **step == "fsync-file").count(),
                n
            );
            assert_eq!(moves, n - 1);
        })
        .unwrap();
        let path = f.lineage().join(HISTORY);
        let before = path.try_exists().unwrap().then(|| fs::read(&path).unwrap());
        assert_eq!(before.is_some(), n == 2);
        f.refused();
        assert_eq!(
            path.try_exists().unwrap().then(|| fs::read(path).unwrap()),
            before
        );
        assert!(!f.keys().try_exists().unwrap());
        f.home()
            .with_lock(true, |s| tx::initialize(s, 10))
            .unwrap()
            .unwrap();
        f.home()
            .with_lock(false, |s| tx::inspect(s, 11, |_, _| Ok(())))
            .unwrap()
            .unwrap();
    }
}

#[test]
fn sweep_never_adopts_a_different_private_file_after_listing() {
    let f = Fixture::new();
    let home = f.initialized();
    let dir = f.lineage();
    let first = dir.join(".tmp_12_12.tmp");
    let original = dir.join(".tmp_12_13.tmp");
    let displaced = dir.join("displaced");
    home.with_lock(false, |s| {
        for (name, bytes) in [
            (".tmp_12_12.tmp", b"prior"),
            (".tmp_12_13.tmp", b"first"),
            ("copy", b"other"),
        ] {
            io::publish_ntfs_record(&s.dir, OsStr::new(name), bytes, &|| Ok(())).unwrap();
        }
        let path = original.clone();
        let old = displaced.clone();
        let (result, hit) = barrier(
            "cleanup",
            1,
            move || {
                fs::rename(&path, old).unwrap();
                fs::rename(dir.join("copy"), path).unwrap();
            },
            || tx::inspect(s, 5, |_, _| -> Result<()> { panic!() }),
        );
        assert!(hit && result.is_err());
    })
    .unwrap();
    assert!(!first.try_exists().unwrap());
    assert_eq!(fs::read(original).unwrap(), b"other");
    assert_eq!(fs::read(displaced).unwrap(), b"first");
}

#[test]
fn prepared_purge_fences_expired_handle_before_opening_credentials() {
    use crate::generations::tests::B;
    use spl_core::proof::{Auth, Pending, ProofKind, Refusal};
    use std::os::windows::fs::OpenOptionsExt;
    let f = Fixture::new();
    let home = f.initialized();
    let auth = |id, cb| {
        let (_, wire) = Pending::begin(ProofKind::Traffic, id, cb, &keys(9).dev).unwrap();
        Auth::decode(&wire, cb).unwrap()
    };
    home.with_lock(false, |store| {
        let ticket = tx::issue(store, A, X, 5).unwrap();
        tx::commit(store, ticket, keys(9), 10).unwrap();
        tx::migrate(store, B, Y, keys(9), 11).unwrap();
        let (result, steps, moves) = faults([("fsync-file", 3, 112)], || {
            tx::verify(store, 910, auth(A, [1; 32]))
        });
        assert_eq!(steps.iter().filter(|v| **v == "fsync-file").count(), 3);
        assert_eq!(moves, 2);
        assert!(matches!(result, Err(Refusal::Unknown)));
    })
    .unwrap();
    let mut restarted = f.home();
    restarted.clock = Arc::default();
    restarted.watermark = restarted.clock.lock().unwrap().watermark();
    let exclusive = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(f.keys())
        .unwrap();
    restarted
        .with_lock(false, |store| {
            assert!(matches!(
                tx::verify(store, 12, auth(A, [2; 32])),
                Err(Refusal::Unknown)
            ));
            assert!(matches!(
                tx::verify(store, 12, auth(B, [3; 32])),
                Err(Refusal::Unavailable)
            ));
        })
        .unwrap();
    drop(exclusive);
    restarted
        .with_lock(false, |store| {
            assert!(matches!(
                tx::verify(store, 12, auth(A, [4; 32])),
                Err(Refusal::Unknown)
            ));
            assert!(tx::verify(store, 12, auth(B, [5; 32])).is_ok());
        })
        .unwrap();
}

#[test]
fn displaced_identity_never_bootstraps_or_sweeps() {
    use std::{cell::Cell, rc::Rc};
    for (trigger, target) in [
        ("state.json", "state.json"),
        ("ca/state.json", "ca/state.json"),
        ("ca/cert.pem", "ca/cert.pem"),
        ("ca/private.pem", "ca/private.pem"),
        ("state.json", "ca/cert.pem"),
        ("state.json", "ca/private.pem"),
        ("ca/state.json", "state.json"),
    ] {
        for bootstrap in [true, false] {
            let f = Fixture::new();
            let link = f.journal.join("link");
            if trigger == "ca/state.json" {
                fs::rename(link.join("state.json"), link.join(trigger)).unwrap();
            }
            let home = if bootstrap { f.home() } else { f.initialized() };
            let dir = f.account.join(&home.name);
            let orphan = dir.join(".tmp_42_99.tmp");
            if !bootstrap {
                home.with_lock(false, |s| {
                    io::publish_ntfs_record(&s.dir, orphan.file_name().unwrap(), b"stage", &|| {
                        Ok(())
                    })
                    .unwrap();
                })
                .unwrap();
            }
            let hit = Rc::new(Cell::new(false));
            let fired = hit.clone();
            io::read_test_hook::after_open(link.join(trigger), move || {
                let path = link.join(target);
                if path.exists() {
                    let old = link.join("displaced");
                    fs::rename(&path, &old).unwrap();
                    fs::copy(old, path).unwrap();
                } else {
                    fs::copy(link.join(trigger), path).unwrap();
                }
                fired.set(true);
            });
            let result = home.with_lock(bootstrap, |s| tx::inspect(s, 5, |_, _| Ok(())));
            assert!(hit.get());
            assert!(result.is_err(), "{trigger} -> {target}");
            if bootstrap {
                assert!(!dir.try_exists().unwrap());
            } else {
                assert_eq!(fs::read(&orphan).unwrap(), b"stage");
            }
        }
    }
}

#[test]
fn linked_identity_cannot_bootstrap() {
    let f = Fixture::new();
    let home = f.home();
    fs::hard_link(f.journal.join("link/state.json"), f.journal.join("alias")).unwrap();
    assert!(home.with_lock(true, |_| ()).is_err());
    assert!(!f.account.join(&home.name).try_exists().unwrap());
}

#[test]
fn sweep_skips_unrelated_nonportable_names_before_stat() {
    let f = Fixture::new();
    let home = f.initialized();
    let dir = f.lineage();
    let unrelated = dir.join("界".repeat(90));
    fs::write(&unrelated, b"untouched").unwrap();
    let orphan = dir.join(".tmp_42_99.tmp");
    home.with_lock(false, |s| {
        io::publish_ntfs_record(&s.dir, orphan.file_name().unwrap(), b"stage", &|| Ok(())).unwrap();
        tx::inspect(s, 5, |_, _| Ok(())).unwrap();
    })
    .unwrap();
    assert_eq!(fs::read(unrelated).unwrap(), b"untouched");
    assert!(!orphan.try_exists().unwrap());
}

#[test]
fn final_identity_read_prevents_displacement_of_every_held_leaf() {
    use std::{cell::Cell, rc::Rc};
    for bootstrap in [true, false] {
        let f = Fixture::new();
        let home = if bootstrap { f.home() } else { f.initialized() };
        let link = f.journal.join("link");
        let state = link.join("state.json");
        let hit = Rc::new(Cell::new(false));
        let fired = hit.clone();
        io::read_test_hook::after_open(state.clone(), move || {
            io::read_test_hook::after_open(state, move || {
                for leaf in ["ca/cert.pem", "ca/private.pem", "state.json"] {
                    let err = fs::rename(link.join(leaf), link.join("displaced")).unwrap_err();
                    assert_eq!(err.raw_os_error(), Some(32));
                }
                fired.set(true);
            });
        });
        home.with_lock(bootstrap, |s| {
            if bootstrap {
                tx::initialize(s, 1).unwrap();
            } else {
                tx::inspect(s, 2, |_, _| Ok(())).unwrap();
            }
        })
        .unwrap();
        assert!(hit.get());
    }
}

#[path = "../view_tests.rs"]
mod view_tests;

#[tokio::test]
async fn selected_leg_is_registered_inside_both_guards() {
    let fixture = Fixture::new();
    let home = fixture.initialized();
    tx::tests::decisions::file_decision(&home, || home.clock.try_lock().is_err()).await;
}

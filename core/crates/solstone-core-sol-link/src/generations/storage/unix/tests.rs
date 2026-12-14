// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::{
    publication as tx,
    tests::{A, X, Y, keys},
};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    journal: PathBuf,
    account: PathBuf,
    jid: Id,
}

fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let journal = base.join("journal");
        let account = base.join("account");
        fs::create_dir(&account).unwrap();
        mode(&account, 0o700);
        let dir = journal.join("link/ca");
        fs::create_dir_all(&dir).unwrap();
        for path in [&journal, &journal.join("link"), &dir] {
            mode(path, 0o700);
        }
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
        self.journal.join("link/spl2/credentials")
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
        assert_eq!(format!("{store:?}"), "UnixRecords([redacted])");
        assert!(f.home().locked(false, Duration::ZERO, |_| ()).is_err());
        let ticket = tx::issue(store, A, X, 5).unwrap();
        tx::commit(store, ticket, keys(9), 9).unwrap();
        tx::revoke(store, Y, 10).unwrap();
    })
    .unwrap();
    for path in [f.lineage().join(HISTORY), f.keys(), f.lineage().join(LOCK)] {
        let m = fs::symlink_metadata(path).unwrap();
        assert_eq!(m.mode() & 0o7777, 0o600);
        assert_eq!(m.nlink(), 1);
    }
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
fn reject_redirected_ancestors_wrong_jid_and_overlap_before_mutation() {
    let f = Fixture::new();
    assert!(HomeFiles::open(&f.journal, &f.account, A).is_err());
    assert!(!f.keys().exists() && !f.lineage().exists());
    let nested = f.journal.join("link");
    assert!(HomeFiles::open(&f.journal, &nested, f.jid).is_err());
    assert!(HomeFiles::open(&f.journal, f.journal.parent().unwrap(), f.jid).is_err());
    let alias = f.journal.join("alias");
    symlink(f.account.parent().unwrap(), &alias).unwrap();
    assert!(HomeFiles::open(&f.journal, &alias.join("account"), f.jid).is_err());
    let home = f.initialized();
    let moved = f.journal.join("replaced");
    fs::rename(f.journal.join("link/spl2"), &moved).unwrap();
    symlink(&moved, f.journal.join("link/spl2")).unwrap();
    assert!(home.with_lock(false, |_| ()).is_err());
}

#[test]
fn reject_nonprivate_records_and_lock_without_changing_siblings() {
    let f = Fixture::new();
    f.initialized();
    for path in [f.lineage().join(LOCK), f.keys(), f.lineage().join(HISTORY)] {
        let sibling = f.account.join("sibling");
        fs::hard_link(&path, &sibling).unwrap();
        f.refused();
        mode(&sibling, 0o644);
        f.refused();
        assert_eq!(fs::metadata(&sibling).unwrap().mode() & 0o7777, 0o644);
        fs::remove_file(&sibling).unwrap();
        f.refused();
        mode(&path, 0o600);
        fs::rename(&path, &sibling).unwrap();
        f.refused();
        assert!(!path.exists());
        symlink(&sibling, &path).unwrap();
        f.refused();
        fs::remove_file(&path).unwrap();
        fs::rename(&sibling, &path).unwrap();
    }
    mode(&f.lineage(), 0o755);
    f.refused();
    mode(&f.lineage(), 0o700);
    mode(f.keys().parent().unwrap(), 0o755);
    f.refused();
}

#[test]
fn replacing_held_lock_or_directory_loses_authority() {
    for path_is_lock in [false, true] {
        let f = Fixture::new();
        let home = f.initialized();
        let path = if path_is_lock {
            f.lineage().join(LOCK)
        } else {
            f.lineage()
        };
        home.with_lock(false, |store| {
            fs::rename(&path, f.account.join("retired")).unwrap();
            if path_is_lock {
                File::create(&path).unwrap();
                mode(&path, 0o600);
            } else {
                fs::create_dir(&path).unwrap();
                mode(&path, 0o700);
            }
            assert!(tx::issue(store, A, X, 9).is_err());
            assert!(!path.join(HISTORY).exists());
        })
        .unwrap();
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn native_publication_outcomes_and_recovery() {
    use io::{BoundPublicationPrimitive::*, run_with_bound_publication_faults};
    for (point, n, expected) in [
        (FileSync, 2, tx::Failure::NoWrite),
        (ParentSync, 2, tx::Failure::Uncertain),
        (ParentSync, 3, tx::Failure::Uncertain),
    ] {
        let f = Fixture::new();
        let home = f.initialized();
        home.with_lock(false, |store| {
            let ticket = tx::issue(store, A, X, 5).unwrap();
            let (result, hits) = run_with_bound_publication_faults([(point, n, libc::EIO)], || {
                tx::commit(store, ticket, keys(9), 10)
            });
            assert_eq!(hits, 1);
            assert_eq!(result, Err(expected));
        })
        .unwrap();
        f.home()
            .with_lock(false, |store| {
                tx::inspect(store, 11, |home, _| {
                    assert_eq!(
                        home.keys.contains_key(&A),
                        expected == tx::Failure::Uncertain
                    );
                    assert!(!home.permits_legacy(X));
                    Ok(())
                })
                .unwrap();
            })
            .unwrap();
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn post_rename_observation_lost() {
    use io::{BoundPublicationPrimitive::ParentSync, run_with_bound_publication_barrier};
    let f = Fixture::new();
    let home = f.initialized();
    let path = f.keys();
    home.with_lock(false, |store| {
        let ticket = tx::issue(store, A, X, 5).unwrap();
        let (result, hit) = run_with_bound_publication_barrier(
            ParentSync,
            2,
            move || {
                let stash = path.with_file_name("stash");
                fs::rename(&path, &stash).unwrap();
                fs::copy(stash, &path).unwrap();
            },
            || tx::commit(store, ticket, keys(9), 10),
        );
        assert!(hit);
        assert_eq!(result, Err(tx::Failure::Uncertain));
    })
    .unwrap();
    f.home()
        .with_lock(false, |store| tx::promote(store, A, 11))
        .unwrap()
        .unwrap();
}

#[cfg(feature = "test-hooks")]
#[test]
fn interrupted_protected_stage_swept_only_by_bound_identity() {
    use io::{BoundPublicationPrimitive::Rename, run_with_bound_publication_barrier};
    let f = Fixture::new();
    let home = f.initialized();
    let journal = f.journal.clone();
    let account = f.account.clone();
    let directory = f.keys().parent().unwrap().to_owned();
    let retained = directory.join(".tmp_keep.tmp");
    fs::write(&retained, b"sibling").unwrap();
    let dir = directory.clone();
    home.with_lock(false, |store| {
        let ticket = tx::issue(store, A, X, 5).unwrap();
        let (result, hit) = run_with_bound_publication_barrier(
            Rename,
            2,
            move || {
                let stage = fs::read_dir(&dir)
                    .unwrap()
                    .map(|r| r.unwrap().path())
                    .find(|p| candidate(p.file_name().unwrap().to_str().unwrap()))
                    .unwrap();
                assert!(HomeFiles::open(&journal, &account, A).is_err());
                assert!(stage.exists());
                // Leave the real stage but force the writer to lose its name.
                fs::rename(stage, dir.join(".tmp_12_99.tmp")).unwrap();
            },
            || tx::commit(store, ticket, keys(9), 10),
        );
        assert!(hit);
        assert_eq!(result, Err(tx::Failure::NoWrite));
    })
    .unwrap();
    let orphan = directory.join(".tmp_12_99.tmp");
    mode(&orphan, 0o644);
    f.refused();
    assert!(orphan.exists());
    mode(&orphan, 0o600);
    home.with_lock(false, |store| {
        tx::inspect(store, 11, |home, _| {
            assert!(!home.permits_legacy(X) && home.keys.is_empty());
            Ok(())
        })
    })
    .unwrap()
    .unwrap();
    assert!(!orphan.exists());
    assert_eq!(fs::read(retained).unwrap(), b"sibling");
}

#[test]
fn link_swap_preserving_protected_directory_loses_authority() {
    let f = Fixture::new();
    let home = f.initialized();
    home.with_lock(false, |store| {
        let link = f.journal.join("link");
        let old = f.journal.join("other");
        fs::rename(&link, &old).unwrap();
        fs::create_dir(&link).unwrap();
        mode(&link, 0o700);
        fs::rename(old.join(PRIVATE), link.join(PRIVATE)).unwrap();
        assert!(store.validate_paths().is_err());
        assert!(tx::issue(store, A, X, 5).is_err());
    })
    .unwrap();
}

#[test]
fn lock_changed_while_original_still_busy() {
    let f = Fixture::new();
    let home = f.initialized();
    let path = f.lineage().join(LOCK);
    home.with_lock(false, |store| {
        let before = check_file(&store.lineage, LOCK).unwrap().unwrap();
        assert!(acquire(&store.lineage, &before, Duration::ZERO).is_err());
        fs::rename(&path, f.account.join("held")).unwrap();
        File::create(&path).unwrap();
        mode(&path, 0o600);
        assert!(acquire(&store.lineage, &before, Duration::ZERO).is_err());
        assert!(home.locked(false, Duration::ZERO, |_| ()).is_err());
        assert!(store.validate_paths().is_err());
    })
    .unwrap();
}

#[test]
fn same_bytes_replaced_between_read_and_barrier_deny_admission() {
    for protected in [false, true] {
        let f = Fixture::new();
        let home = f.initialized();
        let path = if protected {
            f.keys()
        } else {
            f.lineage().join(HISTORY)
        };
        home.with_lock(false, |store| {
            assert!(store.protected().is_err());
            store.history().unwrap().unwrap();
            store.protected().unwrap().unwrap();
            let copy = path.with_file_name("copy");
            fs::copy(&path, &copy).unwrap();
            fs::rename(copy, &path).unwrap();
            assert!(store.barrier().is_err());
            assert!(tx::inspect(store, 5, |_, _| -> Result<()> { panic!() }).is_err());
        })
        .unwrap();
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn final_history_sync_cannot_acknowledge_a_missing_protected_half() {
    use io::{BoundPublicationPrimitive::ParentSync, run_with_bound_publication_barrier};
    let f = Fixture::new();
    let home = f.initialized();
    let path = f.keys();
    home.with_lock(false, |store| {
        let ticket = tx::issue(store, A, X, 5).unwrap();
        let (result, hit) = run_with_bound_publication_barrier(
            ParentSync,
            3,
            move || {
                fs::remove_file(&path).unwrap();
            },
            || tx::commit(store, ticket, keys(9), 10),
        );
        assert!(hit);
        assert_eq!(result, Err(tx::Failure::Uncertain));
    })
    .unwrap();
    f.refused();
}

#[test]
fn unreadable_credentials_at_expiry_do_not_allow_rewind_across_guards() {
    use spl_core::proof::{Auth, Pending, ProofKind, Refusal};
    let f = Fixture::new();
    let home = f.initialized();
    home.with_lock(false, |store| {
        let ticket = tx::issue(store, A, X, 5).unwrap();
        tx::commit(store, ticket, keys(9), 10).unwrap();
    })
    .unwrap();
    let auth = |cb| {
        let (_, wire) = Pending::begin(ProofKind::Traffic, A, cb, &keys(9).dev).unwrap();
        Auth::decode(&wire, cb).unwrap()
    };
    mode(&f.keys(), 0o644);
    assert!(matches!(
        home.with_lock(false, |s| tx::verify(s, 910, auth([31; 32]))),
        Ok(Err(Refusal::Unavailable))
    ));
    mode(&f.keys(), 0o600);
    f.home()
        .with_lock(false, |s| {
            assert!(matches!(
                tx::verify(s, 909, auth([32; 32])),
                Err(Refusal::Unknown)
            ));
            assert!(tx::promote(s, A, 909).is_err());
        })
        .unwrap();
}

#[cfg(feature = "test-hooks")]
#[test]
fn prepared_purge_fences_expired_handle_before_opening_credentials() {
    use crate::generations::tests::B;
    use io::{BoundPublicationPrimitive::FileSync, run_with_bound_publication_faults};
    use spl_core::proof::{Auth, Pending, ProofKind, Refusal};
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
        let (result, hits) = run_with_bound_publication_faults([(FileSync, 3, libc::EIO)], || {
            tx::verify(store, 910, auth(A, [1; 32]))
        });
        assert_eq!(hits, 1);
        assert!(matches!(result, Err(Refusal::Unknown)));
    })
    .unwrap();
    let mut restarted = f.home();
    restarted.clock = Arc::default();
    restarted.watermark = restarted.clock.lock().unwrap().watermark();
    mode(&f.keys(), 0o644);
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
    mode(&f.keys(), 0o600);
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
fn invalid_private_key_debug_does_not_include_input_bytes() {
    let f = Fixture::new();
    let invalid = b"fixture-secret\xff";
    fs::write(f.journal.join("link/ca/private.pem"), invalid).unwrap();
    let root = retained(&f.journal, false).unwrap();
    let error = load_committed_identity_bound(&root).err().unwrap();
    let shown = format!("{error:?} {error}");
    assert!(!shown.contains("fixture-secret"));
    assert!(!shown.contains(&format!("{invalid:?}")));
    assert!(!shown.contains("FromUtf8Error"));
}

#[path = "../view_tests.rs"]
mod view_tests;

#[tokio::test]
async fn selected_leg_is_registered_inside_both_guards() {
    let fixture = Fixture::new();
    let home = fixture.initialized();
    tx::tests::decisions::file_decision(&home, || home.clock.try_lock().is_err()).await;
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod backup;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod source;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod startup;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod movement;

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use io::atomic::take_failed_ntfs_flush;
use io::whole_journal_restore::{TargetRestoreHold, TargetUse, begin_target_use};
use serde_json::json;

#[path = "../../startup_fixture.rs"]
mod fixture;

struct Startup {
    f: Fixture,
    home: HomeFiles,
    witness: JournalRoot,
    target: TargetUse,
}

impl Startup {
    fn new() -> Self {
        let f = Fixture::new();
        let witness = f.account.with_file_name("witness");
        fs::create_dir(&witness).unwrap();
        fs::create_dir(f.journal.join("config")).unwrap();
        fs::write(
            f.journal.join("config/journal.json"),
            br#"{"other":{"nested":[1]}}"#,
        )
        .unwrap();
        Self {
            home: f.home(),
            witness: root(&witness).unwrap(),
            target: begin_target_use(&f.journal).unwrap(),
            f,
        }
    }
    fn first(&self) -> Result<tx::ProofView> {
        self.home
            .install_first(&self.target, &self.witness, &|| true, |ready| {
                ready().then_some(()).ok_or(BAD)
            })
    }
    fn start(&self) -> Result<tx::ProofView> {
        self.home
            .start_installed(&self.target, &self.witness, &|| true, |ready| {
                ready().then_some(()).ok_or(BAD)
            })
    }
    fn settings(&self) -> PathBuf {
        self.f.journal.join("config/journal.json")
    }
    fn receipt(&self) -> PathBuf {
        self.witness
            .canonical_path()
            .join(&self.home.name)
            .join("relay-upgrade")
    }
    fn rebind(&self, view: &tx::ProofView) -> Result<()> {
        self.home.recheck_installed(
            &self.target,
            &self.home.account,
            &self.witness,
            view,
            &|| true,
        )
    }
}

#[test]
fn admission_needs_both_receipts_and_the_same_running_view() {
    let f = Startup::new();
    assert!(f.start().is_err());
    let a = f.seed(1);
    let b = f.seed(2);
    let view = f.first().unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(f.settings()).unwrap()).unwrap(),
        json!({"other":{"nested":[1]},"spl_backup_version":1})
    );
    assert!(f.first().is_err());
    f.rebind(&view).unwrap();
    f.home
        .with_lock(false, |s| {
            tx::inspect_legacy(s, &view, 2, |home| {
                assert!(home.issuance_pending(a));
                assert!(home.issuance_pending(b));
            })
        })
        .unwrap()
        .unwrap();
    let next = f.start().unwrap();
    assert!(f.rebind(&view).is_err());
    f.rebind(&next).unwrap();
    let path = f.receipt();
    fs::rename(&path, path.with_extension("missing")).unwrap();
    assert!(f.start().is_err());
    assert!(f.first().is_err());
    assert!(!path.exists());
}

#[test]
fn no_first_write_for_a_broken_ledger_or_invalid_pending_operation() {
    for op in [false, true] {
        let f = Startup::new();
        let before = fs::read(f.settings()).unwrap();
        if op {
            f.seed(1);
            f.issue(2, true, false);
        } else {
            fs::write(f.f.journal.join("link/authorized_clients.json"), b"{").unwrap();
        }
        assert!(f.first().is_err());
        assert_eq!(fs::read(f.settings()).unwrap(), before);
        assert!(!f.receipt().parent().unwrap().exists());
        assert!(!f.f.lineage().exists());
    }
}

#[test]
fn settings_and_receipts_must_be_proven_before_a_view() {
    for n in 1..=4 {
        let f = Startup::new();
        let (result, _, _) = faults([("ntfs-writable", n, 5)], || f.first());
        assert!(result.is_err());
        let file = take_failed_ntfs_flush().unwrap();
        if n == 1 {
            assert_eq!(
                file,
                io::windows_file_identity(&File::open(f.settings()).unwrap()).unwrap()
            );
            assert!(!f.receipt().parent().unwrap().exists());
        }
        assert!(f.start().is_err());
        assert!(f.first().is_err());
    }
    // Stop at the first failed flush of the installed witness itself.
    for n in 5..=18 {
        let f = Startup::new();
        let (result, _, _) = faults([("ntfs-writable", n, 5)], || f.first());
        assert!(result.is_err());
        let failed = take_failed_ntfs_flush().unwrap();
        if fs::read(f.receipt()).unwrap()
            != format!("spl-installed-v1/{}\n", f.home.name).as_bytes()
        {
            continue;
        }
        let id = io::windows_file_identity(&File::open(f.receipt()).unwrap()).unwrap();
        assert_eq!(failed, id);
        // Settings, local receipt, independent receipt.
        let (retry, _, _) = faults([("ntfs-writable", 3, 5)], || f.start());
        assert!(retry.is_err());
        assert_eq!(take_failed_ntfs_flush(), Some(id));
        f.start().unwrap();
        assert_eq!(
            io::windows_file_identity(&File::open(f.receipt()).unwrap()).unwrap(),
            id
        );
        return;
    }
    panic!("installed receipt not exercised");
}

#[test]
fn failed_cleanup_never_reseeds_or_grants_a_view() {
    let f = Startup::new();
    let result = f
        .home
        .install_first(&f.target, &f.witness, &|| true, |ready| {
            assert!(ready());
            f.home
                .with_lock(false, |s| tx::revoke(s, X, 4))
                .unwrap()
                .unwrap();
            Err(BAD)
        });
    assert!(result.is_err());
    let late = f.seed(1);
    let view = f.start().unwrap();
    f.home
        .with_lock(false, |s| {
            tx::inspect_legacy(s, &view, 5, |home| {
                assert!(home.removed(X));
                assert!(!home.issuance_pending(late));
            })
        })
        .unwrap()
        .unwrap();
    for restore in [false, true] {
        let grant = std::cell::Cell::new(true);
        let mut hold = None;
        let attempt = f
            .home
            .start_installed(&f.target, &f.witness, &|| grant.get(), |ready| {
                assert!(ready());
                if restore {
                    hold = Some(TargetRestoreHold::acquire(f.target.root()).unwrap());
                } else {
                    grant.set(false);
                }
                assert!(!ready());
                Ok(())
            });
        assert!(attempt.is_err());
        drop(hold);
    }
}

#[test]
fn refuse_a_refs_witness_before_settings() {
    let Some(volume) = std::env::var_os("SOLSTONE_JOURNAL_WIN_REFS_ROOT") else {
        return;
    };
    let f = Startup::new();
    let before = fs::read(f.settings()).unwrap();
    let other = tempfile::tempdir_in(volume).unwrap();
    let other = root(other.path()).unwrap();
    assert!(
        f.home
            .install_first(&f.target, &other, &|| true, |_| Ok(()))
            .is_err()
    );
    assert_eq!(fs::read(f.settings()).unwrap(), before);
    assert!(!f.f.lineage().exists());
}

#[test]
fn missing_sidecar_cannot_be_recreated_by_admission() {
    let f = Startup::new();
    let view = f.first().unwrap();
    let sidecar = f.f.journal.join("link/authorized_clients.json.lock");
    assert!(
        f.home
            .start_installed(&f.target, &f.witness, &|| true, |ready| {
                assert!(ready());
                fs::remove_file(&sidecar).unwrap();
                assert!(!ready());
                Ok(())
            })
            .is_err()
    );
    assert!(f.rebind(&view).is_err());
    assert!(f.start().is_err());
    assert!(!sidecar.exists());
}

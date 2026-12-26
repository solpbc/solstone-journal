// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::publication as tx;
use super::*;
use crate::generations::Denied;
use crate::generations::tests::{A, X, Y, keys};
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use spl_core::proof::ProofKind;
use std::{fs, path::PathBuf};
use tempfile::TempDir;

struct Fixture {
    _dir: TempDir,
    journal: PathBuf,
    jid: Id,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().canonicalize().unwrap();
        let ca = crate::ca::generate_ca().unwrap();
        let instance_id = crate::ca::jid_from_spki(ca.spki_der()).unwrap();
        let ca_dir = journal.join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            journal.join("link/state.json"),
            serde_json::to_vec(&serde_json::json!({
                "instance_id": instance_id,
                "home_label": "Test Home",
            }))
            .unwrap(),
        )
        .unwrap();
        let identity = crate::committed::load_committed_identity(&journal).unwrap();
        let hex = identity.instance_id().replace('-', "");
        let jid = std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&journal, fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(journal.join("link"), fs::Permissions::from_mode(0o700)).unwrap();
        }
        Self {
            _dir: dir,
            journal,
            jid,
        }
    }

    fn home(&self) -> HomeFiles {
        HomeFiles::open(&self.journal, self.jid).unwrap()
    }

    fn initialized(&self) -> HomeFiles {
        let home = self.home();
        let _ = home.with_lock(|s| tx::start_view(s, 1).unwrap()).unwrap();
        home
    }

    fn state_path(&self) -> PathBuf {
        self.journal.join("link/spl2.json")
    }
}

#[test]
fn single_file_auto_init_round_trip_and_redacted_debug() {
    let f = Fixture::new();
    assert!(!f.state_path().exists());
    assert!(!f.journal.join("link/spl2").exists());
    let home = f.home();
    assert_eq!(format!("{home:?}"), "HomeFiles([redacted])");
    let _view = home
        .with_lock(|s| {
            assert_eq!(format!("{s:?}"), "LockedFile([redacted])");
            let v = tx::start_view(s, 10).unwrap();
            let ticket = tx::issue(s, A, X, 11).unwrap();
            tx::commit(s, ticket, keys(9), 12).unwrap();
            tx::promote(s, A, 13).unwrap();
            v
        })
        .unwrap();
    assert!(f.state_path().is_file());
    assert!(!f.journal.join("link/spl2").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(fs::metadata(f.state_path()).unwrap().mode() & 0o7777, 0o600);
    }
    let reopened = f.home();
    reopened
        .with_lock(|s| {
            tx::inspect(s, 20, |g, _| {
                assert!(!g.permits_legacy(X));
                assert!(g.permits_legacy(Y));
                Ok(())
            })
            .unwrap();
        })
        .unwrap();
}

#[test]
fn fail_closed_on_corruption_and_oversized_state_without_modifying_file() {
    let f = Fixture::new();
    let home = f.initialized();
    home.with_lock(|s| {
        let t = tx::issue(s, A, X, 2).unwrap();
        tx::commit(s, t, keys(9), 3).unwrap();
        tx::promote(s, A, 4).unwrap();
    })
    .unwrap();
    let valid = fs::read(f.state_path()).unwrap();

    for bad in [
        b"not json".to_vec(),
        {
            let mut flipped = valid.clone();
            flipped[8] ^= 1;
            flipped
        },
        vec![b' '; MAX_STATE_BYTES + 1],
    ] {
        fs::write(f.state_path(), &bad).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();
        }
        #[cfg(unix)]
        let inode_before =
            std::os::unix::fs::MetadataExt::ino(&fs::metadata(f.state_path()).unwrap());
        let res = f.home().with_lock(|s| tx::start_view(s, 50)).unwrap();
        assert!(matches!(res, Err(Denied::Unavailable)));
        assert_eq!(fs::read(f.state_path()).unwrap(), bad);
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::MetadataExt::ino(&fs::metadata(f.state_path()).unwrap()),
            inode_before
        );
    }

    // Active row with invalid staging field fails closed without modifying file or permitting legacy.
    let mut active_val: serde_json::Value = serde_json::from_slice(&valid).unwrap();
    active_val[1]["rows"][0][1]["secret"]["Live"]["staging"] = serde_json::json!({
        "label": "Phone",
        "platform": "bogus-platform",
        "client_label": null,
        "role": "",
        "at": 3
    });
    let body = serde_json::to_vec(&active_val[1]).unwrap();
    let bad_staging = serde_json::to_vec(&(spl_core::ca::sha256(&body), &active_val[1])).unwrap();
    fs::write(f.state_path(), &bad_staging).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();
    }
    #[cfg(unix)]
    let inode_before = std::os::unix::fs::MetadataExt::ino(&fs::metadata(f.state_path()).unwrap());
    let res = f.home().with_lock(|s| tx::start_view(s, 50)).unwrap();
    assert!(matches!(res, Err(Denied::Unavailable)));
    assert_eq!(fs::read(f.state_path()).unwrap(), bad_staging);
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::MetadataExt::ino(&fs::metadata(f.state_path()).unwrap()),
        inode_before
    );
    assert!(
        f.home()
            .with_lock(|s| tx::inspect(s, 50, |g, _| Ok(g.permits_legacy(X))))
            .unwrap()
            .is_err()
    );

    // Wrong jid in file fails closed.
    let other_jid = [0xAA; 16];
    let foreign = crate::generations::Generations::new(other_jid)
        .encode_state(10)
        .unwrap();
    fs::write(f.state_path(), &foreign).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();
    }
    assert!(
        f.home()
            .with_lock(|s| tx::start_view(s, 50))
            .unwrap()
            .is_err()
    );
    assert_eq!(fs::read(f.state_path()).unwrap(), foreign);
}

#[cfg(unix)]
#[test]
fn only_an_accepted_change_that_is_not_stored_excuses_the_modes() {
    let failed = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    // Stored, with the file type bits a real read carries.
    assert!(!accepted_but_not_stored(Ok(()), Ok(0o100_600)));
    for shown in [0o100_644, 0o100_700, 0o100_755, 0o100_777] {
        assert!(accepted_but_not_stored(Ok(()), Ok(shown)));
        assert!(!accepted_but_not_stored(Err(failed()), Ok(shown)));
    }
    assert!(!accepted_but_not_stored(Ok(()), Err(failed())));
}

#[cfg(unix)]
#[test]
fn another_accounts_folder_is_refused_on_any_drive() {
    let other = File::open("/").unwrap();
    if other.metadata().unwrap().uid() == geteuid().as_raw() {
        return;
    }
    for fixed_modes in [false, true] {
        assert!(check_directory(&other, "link", fixed_modes).is_err());
    }
}

#[cfg(unix)]
#[test]
fn links_are_refused_on_a_drive_that_stores_no_modes() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let _ = f.initialized();
    FIXED_MODES.set(true);
    let refused = || {
        f.home()
            .with_lock(|s| tx::start_view(s, 5))
            .unwrap()
            .is_err()
    };
    assert!(!refused());
    let other = f.journal.join("link/other.json");
    fs::hard_link(f.state_path(), &other).unwrap();
    assert!(refused());
    fs::remove_file(f.state_path()).unwrap();
    symlink(&other, f.state_path()).unwrap();
    assert!(refused());
    FIXED_MODES.set(false);
}

#[cfg(unix)]
#[test]
fn fail_closed_on_loose_mode_hardlink_symlink_or_directory() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let f = Fixture::new();
    let _ = f.initialized();

    // Mode 0o644 rejected without altering bytes.
    fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o644)).unwrap();
    let bytes = fs::read(f.state_path()).unwrap();
    assert!(
        f.home()
            .with_lock(|s| tx::start_view(s, 5))
            .unwrap()
            .is_err()
    );
    assert_eq!(fs::read(f.state_path()).unwrap(), bytes);
    fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();

    // Hardlink rejected.
    let alias = f.journal.join("link/alias.json");
    fs::hard_link(f.state_path(), &alias).unwrap();
    assert!(
        f.home()
            .with_lock(|s| tx::start_view(s, 5))
            .unwrap()
            .is_err()
    );
    fs::remove_file(&alias).unwrap();

    // Symlink rejected.
    let saved = f.journal.join("link/saved.json");
    fs::rename(f.state_path(), &saved).unwrap();
    symlink(&saved, f.state_path()).unwrap();
    assert!(
        f.home()
            .with_lock(|s| tx::start_view(s, 5))
            .unwrap()
            .is_err()
    );
    fs::remove_file(f.state_path()).unwrap();

    // Directory rejected.
    fs::create_dir(f.state_path()).unwrap();
    assert!(
        f.home()
            .with_lock(|s| tx::start_view(s, 5))
            .unwrap()
            .is_err()
    );
}

#[test]
fn point_in_time_restore_restores_paired_device_and_resets_clock() {
    let f = Fixture::new();
    let home = f.initialized();
    let v1 = home
        .with_lock(|s| {
            let v = tx::start_view(s, 10).unwrap();
            let t = tx::issue(s, A, X, 11).unwrap();
            tx::commit(s, t, keys(9), 12).unwrap();
            v
        })
        .unwrap();
    let t1_bytes = fs::read(f.state_path()).unwrap();
    drop(v1);

    // Advance to T2 (past T1's 15m deadline) and revoke A.
    home.with_lock(|s| {
        let _ = tx::start_view(s, 5000).unwrap();
        tx::revoke(s, X, 5000).unwrap();
    })
    .unwrap();

    // In-place restore of T1 at wall = 100 (same journal root identity).
    fs::write(f.state_path(), &t1_bytes).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();
    }
    let v_restored = f
        .home()
        .with_lock(|s| {
            let v = tx::start_view(s, 100).unwrap();
            tx::inspect(s, 100, |g, now| {
                assert_eq!(now, 100);
                assert!(matches!(
                    g.lookup(A, ProofKind::Traffic, now),
                    spl_core::proof::Lookup::Live { .. }
                ));
                Ok(())
            })
            .unwrap();
            v
        })
        .unwrap();
    let (_, wire) =
        spl_core::proof::Pending::begin(ProofKind::Traffic, A, [1; 32], &keys(9).dev).unwrap();
    let auth = spl_core::proof::Auth::decode(&wire, [1; 32]).unwrap();
    assert!(f.home().screen(&v_restored, 100, &auth).is_ok());

    // In-place restore of T0 (absent spl2.json) re-initializes cleanly empty.
    fs::remove_file(f.state_path()).unwrap();
    f.home()
        .with_lock(|s| {
            let _ = tx::start_view(s, 50).unwrap();
            tx::inspect(s, 50, |g, _| {
                assert!(g.permits_legacy(X));
                Ok(())
            })
            .unwrap();
        })
        .unwrap();
    assert!(f.state_path().is_file());
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn admission_ledger_permits_and_rejects_after_removal() {
    let f = Fixture::new();
    let home = f.initialized();
    let identity = crate::committed::load_committed_identity(&f.journal).unwrap();
    let fp = format!(
        "sha256:{}",
        X.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    AuthorizationLedger::new(&f.journal)
        .add(ClientEntry::new(
            &fp,
            "Phone",
            "2026-12-17T00:00:00Z",
            identity.instance_id(),
            ClientRole::Roleless,
        ))
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            f.journal.join("link/authorized_clients.json"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
    }
    let target = io::whole_journal_restore::begin_target_use(&f.journal).unwrap();
    let ledger = home.admission_ledger(target).unwrap();
    assert!(ledger.permits(X).unwrap());
    assert!(!ledger.permits(Y).unwrap());
    drop(ledger);
    AuthorizationLedger::new(&f.journal).remove(&fp).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            f.journal.join("link/authorized_clients.json"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
    }
    let target = io::whole_journal_restore::begin_target_use(&f.journal).unwrap();
    let ledger = home.admission_ledger(target).unwrap();
    assert!(!ledger.permits(X).unwrap());
}

#[test]
fn oversized_write_is_rejected_before_replacing_existing_file() {
    use super::super::publication::{LockedRecords, Publication};
    let f = Fixture::new();
    let home = f.initialized();
    let before = fs::read(f.state_path()).unwrap();
    let huge = vec![b'x'; MAX_STATE_BYTES + 1];
    let outcome = home.with_lock(|s| s.write(&huge)).unwrap();
    assert_eq!(outcome, Publication::Unpublished);
    assert_eq!(fs::read(f.state_path()).unwrap(), before);
}

struct WarnRecorder {
    entries: Mutex<Vec<(std::thread::ThreadId, String)>>,
}

impl log::Log for WarnRecorder {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            self.entries
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((std::thread::current().id(), format!("{}", record.args())));
        }
    }

    fn flush(&self) {}
}

static WARN_RECORDER: OnceLock<WarnRecorder> = OnceLock::new();
static WARN_TEST_GUARD: Mutex<()> = Mutex::new(());

fn capture_warns<T>(run: impl FnOnce() -> T) -> (T, Vec<String>) {
    let _guard = WARN_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
    let recorder = WARN_RECORDER.get_or_init(|| WarnRecorder {
        entries: Mutex::new(Vec::new()),
    });
    let _ = log::set_logger(recorder);
    log::set_max_level(log::LevelFilter::Warn);
    let thread = std::thread::current().id();
    recorder
        .entries
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|(id, _)| *id != thread);
    let out = run();
    let mut entries = recorder.entries.lock().unwrap_or_else(|e| e.into_inner());
    let mut logs = Vec::new();
    entries.retain(|(id, message)| {
        if *id == thread {
            logs.push(message.clone());
            false
        } else {
            true
        }
    });
    (out, logs)
}

#[cfg(unix)]
#[test]
fn storage_refusals_log_static_names_and_reasons_without_leaking_paths_or_secrets() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    let f = Fixture::new();
    let home = f.initialized();
    let journal_text = f.journal.to_string_lossy().into_owned();
    let secret_marker = "secret-marker-never-logged-8f9e7d";

    // 1. authorized_clients.json with mode 0o644 fails closed without changing mode or bytes,
    // and emits a warning naming authorized_clients.json + mode=0644 expected=0600.
    let ledger_path = f.journal.join("link/authorized_clients.json");
    let ledger_body = format!(r#"{{"note":"{secret_marker}"}}"#);
    fs::write(&ledger_path, &ledger_body).unwrap();
    fs::set_permissions(&ledger_path, fs::Permissions::from_mode(0o644)).unwrap();

    let (res, logs) = capture_warns(|| {
        let target = io::whole_journal_restore::begin_target_use(&f.journal).unwrap();
        let ledger = home.admission_ledger(target).unwrap();
        ledger.permits(X)
    });
    assert!(res.is_err());
    assert_eq!(fs::metadata(&ledger_path).unwrap().mode() & 0o7777, 0o644);
    assert_eq!(fs::read_to_string(&ledger_path).unwrap(), ledger_body);
    assert!(
        logs.iter()
            .any(|line| line.contains("authorized_clients.json")
                && line.contains("mode=0644")
                && line.contains("expected=0600")),
        "expected mode warning for authorized_clients.json, got {logs:?}"
    );
    for line in &logs {
        assert!(!line.contains(&journal_text), "leaked journal path: {line}");
        assert!(!line.contains(secret_marker), "leaked file bytes: {line}");
    }
    fs::remove_file(&ledger_path).unwrap();

    // 2. spl2.json loose mode, hardlink, symlink, and directory all log static filename + reason.
    fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o644)).unwrap();
    let (_, logs_mode) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(
        logs_mode
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("mode=0644")),
        "got {logs_mode:?}"
    );
    fs::set_permissions(f.state_path(), fs::Permissions::from_mode(0o600)).unwrap();

    let alias = f.journal.join("link/alias.json");
    fs::hard_link(f.state_path(), &alias).unwrap();
    let (_, logs_link) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(
        logs_link
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("nlink=2")),
        "got {logs_link:?}"
    );
    fs::remove_file(&alias).unwrap();

    let saved = f.journal.join("link/saved.json");
    fs::rename(f.state_path(), &saved).unwrap();
    symlink(&saved, f.state_path()).unwrap();
    let (_, logs_sym) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(
        logs_sym
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("symlink")),
        "got {logs_sym:?}"
    );
    fs::remove_file(f.state_path()).unwrap();

    fs::create_dir(f.state_path()).unwrap();
    let (_, logs_dir) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(
        logs_dir
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("not a regular file")),
        "got {logs_dir:?}"
    );
    fs::remove_dir(f.state_path()).unwrap();
    fs::rename(&saved, f.state_path()).unwrap();

    // 3. Group-writable link directory and journal root emit static directory label warnings.
    fs::set_permissions(f.journal.join("link"), fs::Permissions::from_mode(0o775)).unwrap();
    let (_, logs_link_dir) = capture_warns(|| home.with_lock(|s| tx::start_view(s, 5)));
    assert!(
        logs_link_dir
            .iter()
            .any(|line| line.contains("link directory") && line.contains("mode=0775")),
        "got {logs_link_dir:?}"
    );
    fs::set_permissions(f.journal.join("link"), fs::Permissions::from_mode(0o700)).unwrap();

    fs::set_permissions(&f.journal, fs::Permissions::from_mode(0o775)).unwrap();
    let (_, logs_root_dir) = capture_warns(|| HomeFiles::open(&f.journal, f.jid));
    assert!(
        logs_root_dir
            .iter()
            .any(|line| line.contains("journal root directory") && line.contains("mode=0775")),
        "got {logs_root_dir:?}"
    );
    for line in logs_mode
        .iter()
        .chain(&logs_link)
        .chain(&logs_sym)
        .chain(&logs_dir)
        .chain(&logs_link_dir)
        .chain(&logs_root_dir)
    {
        assert!(!line.contains(&journal_text), "leaked journal path: {line}");
    }
    fs::set_permissions(&f.journal, fs::Permissions::from_mode(0o700)).unwrap();
}

#[cfg(windows)]
#[test]
fn windows_storage_refusal_logs_static_name_without_leaking_paths() {
    let f = Fixture::new();
    let home = f.initialized();
    let journal_text = f.journal.to_string_lossy().into_owned();
    let secret_marker = "secret-marker-never-logged-win-4b3a2c";

    // 1. Hardlinked authorized_clients.json names the file and failure kind without leaking path or bytes.
    let ledger_path = f.journal.join("link/authorized_clients.json");
    let ledger_body = format!(r#"{{"note":"{secret_marker}"}}"#);
    fs::write(&ledger_path, &ledger_body).unwrap();
    let ledger_alias = f.journal.join("link/ledger_alias.json");
    fs::hard_link(&ledger_path, &ledger_alias).unwrap();
    let (ledger_res, ledger_logs) = capture_warns(|| {
        let target = io::whole_journal_restore::begin_target_use(&f.journal).unwrap();
        let ledger = home.admission_ledger(target).unwrap();
        ledger.permits(X)
    });
    assert!(ledger_res.is_err());
    assert_eq!(fs::read_to_string(&ledger_path).unwrap(), ledger_body);
    assert!(
        ledger_logs.iter().any(|line| {
            line.contains("authorized_clients.json") && line.contains("file identity changed")
        }),
        "expected hardlink failure kind warning for authorized_clients.json, got {ledger_logs:?}"
    );
    for line in &ledger_logs {
        assert!(!line.contains(&journal_text), "leaked journal path: {line}");
        assert!(!line.contains(secret_marker), "leaked file bytes: {line}");
    }
    fs::remove_file(&ledger_alias).unwrap();
    fs::remove_file(&ledger_path).unwrap();

    // 2. Hardlinked spl2.json names spl2.json and failure kind without leaking path.
    let alias = f.journal.join("link/alias.json");
    fs::hard_link(f.state_path(), &alias).unwrap();
    let (res, logs_link) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(res.unwrap().is_err());
    assert!(
        logs_link
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("file identity changed")),
        "expected failure kind warning for hardlinked spl2.json, got {logs_link:?}"
    );
    fs::remove_file(&alias).unwrap();

    // 3. Non-regular directory at spl2.json names spl2.json and non-regular failure kind.
    let saved = f.journal.join("link/saved.json");
    fs::rename(f.state_path(), &saved).unwrap();
    fs::create_dir(f.state_path()).unwrap();
    let (dir_res, logs_dir) = capture_warns(|| f.home().with_lock(|s| tx::start_view(s, 5)));
    assert!(dir_res.unwrap().is_err());
    assert!(
        logs_dir
            .iter()
            .any(|line| line.contains("spl2.json") && line.contains("not a regular file")),
        "expected non-regular warning for directory spl2.json, got {logs_dir:?}"
    );
    for line in logs_link.iter().chain(&logs_dir) {
        assert!(!line.contains(&journal_text), "leaked journal path: {line}");
        assert!(!line.contains(secret_marker), "leaked file bytes: {line}");
    }
    fs::remove_dir(f.state_path()).unwrap();
    fs::rename(&saved, f.state_path()).unwrap();
}

#[path = "../view_tests.rs"]
mod view_tests;

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What finishes a restore during setup: afterwards the journal is the snapshot.
//!
//! A restore lands on a journal that has only just been set up, so what the
//! snapshot doesn't hold is setup's own files. restic's dry-run report names
//! them after a clean restore and check, and this removes them. What backups
//! don't carry stays where it is. Every step can run again.
//!
//! iOS restores through its linked restorer, which gives no dry-run report,
//! so there only the marker, the setup check and starting over apply.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE;
use solstone_core_journal_io::copy_excludes::{copy_excluded, copy_file_excluded};

/// Room kept free beyond the restored bytes.
#[cfg(not(target_os = "ios"))]
const FREE_SPACE_MARGIN: u64 = 1_000_000_000;

/// Files a running journal holds or needs in place, beyond what backups omit.
/// Left alone by the sweep after the restore, and not counted as a change.
const LIVE_FILES: &[&str] = &[
    "health/service.log",
    "health/direct-door.json",
    "backup/teardown-recovery.json",
];
const LIVE_PREFIXES: &[&str] = &[
    "health/launchd-",
    "health/providers/",
    "backup/teardown-preparations/",
];

pub(crate) fn server_absent(journal: &Path) -> bool {
    matches!(journal.join("pds").symlink_metadata(),Err(e) if e.kind()==io::ErrorKind::NotFound)
}

/// The lock PDS creation and adoption take, let go as this is dropped.
/// Closing the file isn't enough: a child another thread is starting has a copy
/// of every open file for a moment, and the lock stays held until that closes.
pub(crate) struct ServerLock(fs::File);

impl ServerLock {
    pub(crate) fn take(file: fs::File) -> Result<Self, fs::TryLockError> {
        file.try_lock()?;
        Ok(Self(file))
    }
}

impl Drop for ServerLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

// Backup and restore exclude config locks, so copying a tree cannot replace
// the held file.
pub(crate) fn server_lock(journal: &Path) -> io::Result<ServerLock> {
    fs::create_dir_all(journal.join("config"))?;
    let file = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(journal.join("config/.pds.lock"))?;
    ServerLock::take(file).map_err(io::Error::other)
}

fn pending_copy(journal: &Path) -> bool {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, read_whole_journal_restore,
    };
    matches!(
        read_whole_journal_restore(journal),
        WholeJournalRestoreReadiness::Pending(_)
    )
}

// Adoption renews only the writer attempt. Bind permission to the stable
// journal, source, snapshot and expected key so renewing a writer never
// needs a second durable update. No credential is stored in this marker.
fn keyless_marker(
    record: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
    key: &str,
) -> io::Result<String> {
    use sha2::{Digest, Sha256};
    let mut identity = record.clone();
    identity.attempt = 0;
    // Additional evidence can be appended on each retry.
    identity.settings_lineage.truncate(1);
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(&identity)?);
    hash.update(key.as_bytes());
    Ok(format!(r#"{{"keyless_restore":"{:x}"}}"#, hash.finalize()))
}

fn recorded_copy(journal: &Path, key: &str) -> bool {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, read_whole_journal_restore,
    };
    let WholeJournalRestoreReadiness::Pending(record) = read_whole_journal_restore(journal) else {
        return false;
    };
    keyless_marker(&record, key).is_ok_and(|expected| {
        fs::read(journal.join(INIT_RESTORE_FILE)).is_ok_and(|bytes| bytes == expected.as_bytes())
    })
}

// Only the drained, locked restore can grant permission to discard its
// partial copy. A setup marker on its own carries no such authority.
pub(crate) fn record_keyless_copy(
    journal: &Path,
    record: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
    key: &str,
) -> io::Result<()> {
    atomic_replace(
        journal.join(INIT_RESTORE_FILE),
        keyless_marker(record, key)?.as_bytes(),
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(io::Error::other)
}

/// Mark this journal as restoring during setup, before the restore starts.
pub fn mark_init_restore(journal: &Path) -> io::Result<()> {
    // Only the runtime can adopt a recorded copy. It matches the source,
    // snapshot and subtree before it allows any retry.
    // A legacy {} marker and a durable obligation permit resuming the
    // pinned copy, but never prove a keyless start for abandon.
    if is_init_restore(journal) && pending_copy(journal) {
        return Ok(());
    }
    let cfg = solstone_core_backup::get_backup_config(journal).map_err(io::Error::other)?;
    if !server_absent(journal)
        || !solstone_core_backup::recovery_bindings(Some(&cfg)).is_empty()
        || cfg.contains_key("pending_key_revocation")
        || !cfg["recovery_key"].is_null()
    {
        return Err(io::Error::other("journal_already_set_up"));
    }
    let path = journal.join(INIT_RESTORE_FILE);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    atomic_replace(&path, b"{}", AtomicWriteOptions { mode: Some(0o600) }).map_err(io::Error::other)
}

pub fn is_init_restore(journal: &Path) -> bool {
    journal.join(INIT_RESTORE_FILE).exists()
}

/// Whether setup has finished here. A restored config says so too, which is
/// why a retry of a restore already recorded doesn't ask.
pub fn setup_finished(journal: &Path) -> bool {
    fs::read(journal.join("config/journal.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|config| config.get("setup")?.get("completed_at")?.as_f64())
        .is_some_and(|completed_at| completed_at > 0.0)
}

/// Whether this restore ends by removing what the snapshot doesn't hold. A
/// marker a stopped attempt left behind can't reach a journal in use.
#[cfg(not(target_os = "ios"))]
pub(crate) fn sweeps(journal: &Path, retrying: bool) -> bool {
    is_init_restore(journal) && (retrying || !setup_finished(journal))
}

/// Remove what a restore during setup left, so the journal sets up as new.
/// What backups don't carry stays.
pub fn abandon_init_restore(journal: &Path) -> io::Result<()> {
    abandon_with(journal, || {})
}

fn abandon_with(journal: &Path, before_remove: impl FnOnce()) -> io::Result<()> {
    use solstone_core_journal_config_write::{LockOptions, hold_lock};
    let _lock = server_lock(journal)?;
    // Key creation uses the same journal.json.lock sidecar. Keep it and
    // the PDS lock live from the admission check through the last removal.
    let _config = hold_lock(
        journal.join("config/journal.json"),
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .map_err(io::Error::other)?;
    if !is_init_restore(journal) {
        return Err(io::Error::other("no restore during setup to abandon"));
    }
    let cfg = solstone_core_backup::get_backup_config(journal).map_err(io::Error::other)?;
    let allowed = match &cfg["recovery_key"] {
        Value::Null => solstone_core_backup::recovery_bindings(Some(&cfg)).is_empty(),
        Value::String(key) => recorded_copy(journal, key),
        _ => false,
    };
    if !allowed || !server_absent(journal) || cfg.contains_key("pending_key_revocation") {
        return Err(io::Error::other("journal_already_set_up"));
    }
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, clear_whole_journal_restore, read_whole_journal_restore,
    };
    // Left behind, the record would keep the emptied journal from setting up.
    let record = match read_whole_journal_restore(journal) {
        WholeJournalRestoreReadiness::Pending(record) => Some(record),
        WholeJournalRestoreReadiness::Absent => None,
        WholeJournalRestoreReadiness::Unavailable => {
            return Err(io::Error::other("the restore's record can't be read"));
        }
    };
    before_remove();
    remove_journal_files(journal, journal)?;
    // `backup/hosted/binding.json` is omitted from backups (so `kept` leaves it
    // alone during completed-restore `remove_extras`), but an abandoned setup
    // restore must remove any binding written during setup without creating
    // `backup/hosted/` when none existed.
    if let Err(error) = fs::remove_file(journal.join("backup/hosted/binding.json"))
        && error.kind() != io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let _ = fs::remove_dir(journal.join("backup/hosted"));
    let _ = fs::remove_dir(journal.join("backup"));
    // An error here keeps the marker, so the owner can ask again.
    if let Some(record) = record {
        clear_whole_journal_restore(journal, &record)
            .map_err(|_| io::Error::other("not cleared"))?;
    }
    finish_init_restore(journal);
    Ok(())
}

fn remove_journal_files(journal: &Path, directory: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let rel = path
            .strip_prefix(journal)
            .map_err(io::Error::other)?
            .to_string_lossy()
            .replace('\\', "/");
        let kind = entry.file_type()?;
        if kept(&rel)
            || rel == "backup-activity.lock"
            || (kind.is_file()
                && solstone_core_journal_io::copy_excludes::is_runtime_log_path(&rel))
        {
            continue;
        }
        if kind.is_dir() {
            remove_journal_files(journal, &path)?;
            // Not empty means it holds something a restore leaves alone.
            let _ = fs::remove_dir(&path);
        } else {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// A swept journal is the snapshot: nothing is left for a retry to remove.
pub(crate) fn finish_init_restore(journal: &Path) {
    if let Err(error) = fs::remove_file(journal.join(INIT_RESTORE_FILE))
        && error.kind() != io::ErrorKind::NotFound
    {
        log::warn!("restore: the setup restore marker was not cleared: {error}");
    }
}

/// What restic says a restore would do, journal-relative.
#[cfg(not(target_os = "ios"))]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Report {
    pub updated: Vec<String>,
    pub restored: Vec<String>,
    pub deleted: Vec<String>,
    pub bytes_to_restore: u64,
    /// Names restic could only print with replacement characters.
    pub unreadable_names: usize,
}

/// Parse a `restic restore --dry-run --json -v -v` report. `None` unless the
/// whole report is there: an empty list must never read as nothing to do.
#[cfg(not(target_os = "ios"))]
pub(crate) fn parse_report(stdout: &str, target: &Path) -> Option<Report> {
    let target = normalize(&target.display().to_string());
    let target = target.trim_end_matches('/');
    let mut report = Report::default();
    let mut summary = false;
    for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
        let value: Value = serde_json::from_str(line).ok()?;
        match value.get("message_type").and_then(Value::as_str) {
            Some("verbose_status") => {
                let action = value.get("action").and_then(Value::as_str)?;
                let item = normalize(value.get("item").and_then(Value::as_str)?);
                let rel = match action {
                    "deleted" => {
                        let rest = item.strip_prefix(target)?;
                        if !rest.is_empty() && !rest.starts_with('/') {
                            return None;
                        }
                        rest.trim_start_matches('/').to_owned()
                    }
                    _ => item.trim_start_matches('/').to_owned(),
                };
                if rel.is_empty() {
                    continue;
                }
                if !stays_inside(&rel) {
                    return None;
                }
                if rel.contains('\u{fffd}') {
                    report.unreadable_names += 1;
                    continue;
                }
                match action {
                    "updated" => report.updated.push(rel),
                    "restored" => report.restored.push(rel),
                    "deleted" => report.deleted.push(rel),
                    _ => {}
                }
            }
            Some("summary") => {
                summary = true;
                report.bytes_to_restore = value
                    .get("bytes_restored")
                    .or_else(|| value.get("total_bytes"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
            }
            _ => {}
        }
    }
    summary.then_some(report)
}

/// A path as restic prints it, in the form these reports compare. Only Windows
/// has another separator: on Unix a backslash is part of the name.
#[cfg(not(target_os = "ios"))]
fn normalize(path: &str) -> String {
    if cfg!(windows) {
        let path = path.replace('\\', "/");
        path.strip_prefix("//?/").unwrap_or(&path).to_owned()
    } else {
        path.to_owned()
    }
}

/// A name in a report is the snapshot's, and only ever lands under the journal.
#[cfg(not(target_os = "ios"))]
fn stays_inside(rel: &str) -> bool {
    rel.split('/').all(|component| component != "..")
}

/// Whether a backup carries this path at all.
fn not_backed_up(rel: &str) -> bool {
    copy_excluded(rel) || copy_file_excluded(rel)
}

/// Whether the sweep after a restore leaves this path where it is.
pub(crate) fn kept(rel: &str) -> bool {
    not_backed_up(rel)
        || LIVE_FILES.contains(&rel)
        || LIVE_PREFIXES.iter().any(|prefix| rel.starts_with(prefix))
}

/// Whether the restored bytes fit, with the margin. Free space that can't be
/// read doesn't refuse: nothing else about the restore depends on it.
#[cfg(not(target_os = "ios"))]
pub(crate) fn fits(free: Option<u64>, restoring: u64) -> bool {
    free.is_none_or(|free| free >= restoring.saturating_add(FREE_SPACE_MARGIN))
}

/// Remove what the snapshot doesn't hold, then the directories that leaves
/// empty. Returns how many files stayed behind.
#[cfg(not(target_os = "ios"))]
pub(crate) fn remove_extras(journal: &Path, report: &Report) -> usize {
    let mut failed = 0;
    let mut directories = Vec::new();
    for rel in report.deleted.iter().filter(|rel| !kept(rel)) {
        let path = journal.join(rel);
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_file()
            && solstone_core_journal_io::copy_excludes::is_runtime_log_path(rel)
        {
            continue;
        }
        if meta.file_type().is_dir() {
            directories.push(path);
            continue;
        }
        if let Err(error) = fs::remove_file(&path) {
            log::warn!("restore: setup's file could not be removed: {error}");
            failed += 1;
        }
    }
    directories.sort_by_key(|path| std::cmp::Reverse(path.components().count()));
    for directory in directories {
        // Not empty means it holds something a restore leaves alone.
        let _ = fs::remove_dir(directory);
    }
    failed
}

/// Free bytes on the journal's volume, when that can be read.
#[cfg(not(target_os = "ios"))]
pub(crate) fn free_bytes(journal: &Path) -> Option<u64> {
    #[cfg(any(unix, windows))]
    {
        solstone_core_journal_io::available_disk_bytes(journal).ok()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = journal;
        None
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;
    use std::fs;

    fn report(lines: &[&str]) -> String {
        let mut text = lines.join("\n");
        text.push_str("\n{\"message_type\":\"summary\",\"bytes_restored\":5}\n");
        text
    }

    #[test]
    fn a_report_needs_its_summary_and_every_line() {
        let target = Path::new("/j");
        let whole = report(&[
            r#"{"message_type":"verbose_status","action":"updated","item":"/a"}"#,
            r#"{"message_type":"verbose_status","action":"deleted","item":"/j/sub/b"}"#,
            r#"{"message_type":"verbose_status","action":"unchanged","item":"/c"}"#,
        ]);
        let parsed = parse_report(&whole, target).unwrap();
        assert_eq!(parsed.updated, ["a"]);
        assert_eq!(parsed.deleted, ["sub/b"]);
        assert_eq!(parsed.bytes_to_restore, 5);
        assert_eq!(
            parse_report(
                r#"{"message_type":"verbose_status","action":"updated","item":"/a"}"#,
                target
            ),
            None,
            "no summary, no report"
        );
        assert_eq!(parse_report("not json\n", target), None);
        let outside =
            report(&[r#"{"message_type":"verbose_status","action":"deleted","item":"/other/b"}"#]);
        assert_eq!(parse_report(&outside, target), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_backslash_is_part_of_a_name_on_unix() {
        let text =
            report(&[r#"{"message_type":"verbose_status","action":"updated","item":"/a\\b"}"#]);
        assert_eq!(
            parse_report(&text, Path::new("/j")).unwrap().updated,
            ["a\\b"]
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_verbatim_target_still_reads_as_the_journal() {
        let text = report(&[
            r#"{"message_type":"verbose_status","action":"deleted","item":"C:\\j\\sub\\b"}"#,
        ]);
        let parsed = parse_report(&text, Path::new(r"\\?\C:\j")).unwrap();
        assert_eq!(parsed.deleted, ["sub/b"]);
    }

    #[test]
    fn a_name_that_leaves_the_journal_is_no_report() {
        let text = report(&[
            r#"{"message_type":"verbose_status","action":"updated","item":"/../outside"}"#,
        ]);
        assert_eq!(parse_report(&text, Path::new("/j")), None);
    }

    #[test]
    fn a_name_restic_cannot_print_is_counted_and_not_acted_on() {
        let text = report(&[
            "{\"message_type\":\"verbose_status\",\"action\":\"deleted\",\"item\":\"/j/bad\u{fffd}name\"}",
        ]);
        let parsed = parse_report(&text, Path::new("/j")).unwrap();
        assert_eq!(parsed.unreadable_names, 1);
        assert!(parsed.deleted.is_empty());
    }

    #[test]
    fn what_backups_do_not_carry_stays_and_owner_paths_named_alike_do_not() {
        for path in [
            "cache/models/x",
            "indexer/journal.sqlite",
            "config/chatgpt-sign-in.json",
            "config/plaud-sign-in.json",
            "config/plaud-sign-in.json.renewal",
            "health/service.log",
            "health/providers/local.json",
            "health/init-restore.json",
            "mcp-endpoint/.create.lock",
            "mcp-endpoint/.door-state-publication.lock",
            "mcp-endpoint/correction-suggestions/suggestions.lock.lock",
            "mcp-endpoint/byo/ingress.sock",
            "mcp-endpoint/oauth.json.tmp",
            "mcp-endpoint/.tmp_direct",
            "mcp-endpoint/local-door-state.json",
            "mcp-endpoint/lan-door-state.json",
            "mcp-endpoint/byo-door-state.json",
            "mcp-endpoint/owner-state.json",
            "mcp-endpoint/owner-state.display.json",
            "mcp-endpoint/sme-account-replace.json",
            "backup/hosted/binding.json",
        ] {
            assert!(kept(path), "{path}");
        }
        for path in [
            "entities/cache/entity.json",
            "chronicle/20260101/x/audio.flac",
            "config/removals/a.json",
            ".trash/abc/item.json",
            "mcp-endpoint/pop.ed25519.pk8",
            "mcp-endpoint/tls/account-production.pk8",
            "mcp-endpoint/sme-account-replaced.json",
            "imports/item/mcp-endpoint/owner-state.json",
        ] {
            assert!(!kept(path), "{path}");
        }
    }

    #[test]
    fn what_the_snapshot_lacks_goes_and_emptied_folders_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("sub/deep")).unwrap();
        fs::create_dir_all(root.join("cache")).unwrap();
        fs::write(root.join("sub/deep/new"), b"new").unwrap();
        fs::write(root.join("cache/model"), b"kept").unwrap();
        let plan = Report {
            deleted: vec![
                "sub/deep/new".into(),
                "sub/deep".into(),
                "sub".into(),
                "cache/model".into(),
                "cache".into(),
            ],
            ..Report::default()
        };
        assert_eq!(remove_extras(root, &plan), 0);
        assert!(!root.join("sub").exists());
        assert_eq!(fs::read(root.join("cache/model")).unwrap(), b"kept");
    }

    #[cfg(all(feature = "full-tests", any(unix, windows), not(target_os = "ios")))]
    #[test]
    fn restore_space_is_unknown_only_when_the_query_fails() {
        let dir = tempfile::tempdir().unwrap();
        assert!(free_bytes(dir.path()).is_some());
        let unknown = free_bytes(&dir.path().join("missing"));
        assert_eq!(unknown, None);
        assert!(fits(unknown, u64::MAX));
    }

    #[test]
    fn free_space_covers_the_restore() {
        assert!(fits(None, 10));
        assert!(fits(Some(FREE_SPACE_MARGIN + 10), 10));
        assert!(!fits(Some(FREE_SPACE_MARGIN + 9), 10));
    }

    #[test]
    fn a_marker_left_on_a_finished_journal_never_sweeps() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        mark_init_restore(root).unwrap();
        assert!(sweeps(root, false));
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":5}}"#,
        )
        .unwrap();
        assert!(!sweeps(root, false));
        assert!(
            sweeps(root, true),
            "a recorded retry sees the snapshot's own config"
        );
    }

    #[test]
    fn custody_abandon_excludes_concurrent_key_publication() {
        use solstone_core_journal_config_write::{
            ConfigMutationError, LockOptions, mutate_journal_config,
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        mark_init_restore(root).unwrap();
        abandon_with(root, || {
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let result = mutate_journal_config::<(), _>(
                        root,
                        LockOptions {
                            timeout: std::time::Duration::ZERO,
                            ..LockOptions::default()
                        },
                        |_| panic!("concurrent writer reached journal settings"),
                    );
                    assert!(matches!(result, Err(ConfigMutationError::Lock(_))));
                });
            });
        })
        .unwrap();
        assert!(root.join("config/journal.json.lock").is_file());
        solstone_core_backup::generate_and_store_keys(root).unwrap();
    }

    /// A restore during setup that stopped partway, with what it had copied.
    #[cfg(unix)]
    fn stopped_restore(
        root: &Path,
    ) -> solstone_core_journal_io::whole_journal_restore::WholeJournalRestore {
        use solstone_core_journal_io::whole_journal_restore as restore;
        mark_init_restore(root).unwrap();
        fs::create_dir_all(root.join("chronicle/20261009")).unwrap();
        fs::write(root.join("chronicle/20261009/a"), b"hours of copying").unwrap();
        restore::publish_whole_journal_restore(
            root,
            &restore::WholeJournalRestoreSource::Byo {
                repository: "s3:made-up".into(),
                backend: "s3".into(),
            },
            &"0123456789abcdef".repeat(4),
            "/journal",
        )
        .unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn starting_over_works_after_a_restart() {
        use solstone_core_journal_io::{
            JournalRoot, saved_place, whole_journal_restore as restore,
        };
        for with_key in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            stopped_restore(root);
            let path = root.join(restore::WHOLE_JOURNAL_RESTORE_FILE);
            let saved = fs::read_to_string(&path).unwrap();
            let before =
                saved_place::saved_before_a_restart(&JournalRoot::open(root).unwrap(), &saved);
            fs::write(&path, &before).unwrap();
            if with_key {
                // The marker is a hash of the record as the restore saved it.
                let record = serde_json::from_str(&before).unwrap();
                let key = solstone_core_backup::generate_and_store_keys(root).unwrap();
                record_keyless_copy(root, &record, &key.recovery_key).unwrap();
                restore::adopt_whole_journal_restore(root, &record).unwrap();
            }
            abandon_init_restore(root).unwrap();
            assert!(!root.join("chronicle").exists());
            assert!(!root.join("config/journal.json").exists());
            assert!(!restore::whole_journal_restore_blocks(root));
            assert!(!is_init_restore(root));
        }
    }

    #[cfg(unix)]
    #[test]
    fn starting_over_changes_nothing_when_the_record_cannot_be_read() {
        use solstone_core_journal_io::whole_journal_restore as restore;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        stopped_restore(root);
        let path = root.join(restore::WHOLE_JOURNAL_RESTORE_FILE);
        let record = fs::read_to_string(&path).unwrap();
        for unreadable in [
            record.replace(root.canonicalize().unwrap().to_str().unwrap(), "/another"),
            record[..record.len() / 2].to_owned(),
        ] {
            fs::write(&path, &unreadable).unwrap();
            assert!(abandon_init_restore(root).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), unreadable);
            assert_eq!(
                fs::read(root.join("chronicle/20261009/a")).unwrap(),
                b"hours of copying"
            );
            assert!(is_init_restore(root), "the owner can still ask again");
        }
    }

    #[cfg(unix)]
    #[test]
    fn starting_over_is_not_done_while_the_record_is_still_there() {
        use solstone_core_journal_io::whole_journal_restore as restore;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        stopped_restore(root);
        let path = root.join(restore::WHOLE_JOURNAL_RESTORE_FILE);
        let record = fs::read(&path).unwrap();
        // It could be read before the copy went, and can't be after.
        let stopped = abandon_with(root, || fs::write(&path, b"{").unwrap());
        assert!(stopped.is_err());
        assert!(
            path.exists() && is_init_restore(root),
            "it can be tried again"
        );
        fs::write(&path, record).unwrap();
        abandon_init_restore(root).unwrap();
        assert!(!path.exists() && !is_init_restore(root));
    }

    #[test]
    fn abandoning_leaves_a_journal_with_only_what_backups_omit() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        mark_init_restore(root).unwrap();
        fs::create_dir_all(root.join("notes/deep")).unwrap();
        fs::create_dir_all(root.join("cache")).unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("notes/deep/a"), b"a").unwrap();
        fs::write(root.join("cache/model"), b"m").unwrap();
        fs::write(root.join("config/journal.json"), b"{}").unwrap();
        abandon_init_restore(root).unwrap();
        assert!(!root.join("notes").exists());
        assert!(!root.join("config/journal.json").exists());
        assert_eq!(fs::read(root.join("cache/model")).unwrap(), b"m");
        assert!(!is_init_restore(root));
    }

    #[test]
    fn pre_change_sweep_and_abandon_drop_durable_endpoint_files_but_keep_live_runtime() {
        // With a live door-state file present, mcp-endpoint/ stays around holding only it.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("mcp-endpoint/tls")).unwrap();
        fs::write(root.join("mcp-endpoint/pop.ed25519.pk8"), b"setup-key").unwrap();
        fs::write(
            root.join("mcp-endpoint/tls/account-production.pk8"),
            b"setup-acme",
        )
        .unwrap();
        fs::write(root.join("mcp-endpoint/local-door-state.json"), b"live").unwrap();
        let plan = Report {
            deleted: vec![
                "mcp-endpoint/pop.ed25519.pk8".into(),
                "mcp-endpoint/tls/account-production.pk8".into(),
                "mcp-endpoint/tls".into(),
                "mcp-endpoint/local-door-state.json".into(),
                "mcp-endpoint".into(),
            ],
            ..Report::default()
        };
        assert_eq!(remove_extras(root, &plan), 0);
        assert!(!root.join("mcp-endpoint/pop.ed25519.pk8").exists());
        assert!(!root.join("mcp-endpoint/tls").exists());
        assert_eq!(
            fs::read(root.join("mcp-endpoint/local-door-state.json")).unwrap(),
            b"live"
        );

        // When no live runtime file remains, mcp-endpoint/ itself is removed cleanly.
        fs::remove_file(root.join("mcp-endpoint/local-door-state.json")).unwrap();
        fs::write(root.join("mcp-endpoint/pop.ed25519.pk8"), b"setup-key").unwrap();
        let empty_plan = Report {
            deleted: vec!["mcp-endpoint/pop.ed25519.pk8".into(), "mcp-endpoint".into()],
            ..Report::default()
        };
        assert_eq!(remove_extras(root, &empty_plan), 0);
        assert!(!root.join("mcp-endpoint").exists());

        // abandon_init_restore mirrors the same split.
        mark_init_restore(root).unwrap();
        fs::create_dir_all(root.join("mcp-endpoint")).unwrap();
        fs::write(root.join("mcp-endpoint/pop.ed25519.pk8"), b"setup-key").unwrap();
        fs::write(root.join("mcp-endpoint/owner-state.json"), b"live-owner").unwrap();
        fs::create_dir_all(root.join("backup/hosted")).unwrap();
        fs::write(
            root.join("backup/hosted/binding.json"),
            br#"{"broker_endpoint":"https://b","account_id":"a","instance_id":"i","bucket":"b","prefix":"p/","broker_token":"t"}"#,
        )
        .unwrap();
        abandon_init_restore(root).unwrap();
        assert!(!root.join("mcp-endpoint/pop.ed25519.pk8").exists());
        assert!(!root.join("backup/hosted/binding.json").exists());
        assert!(!root.join("backup/hosted").exists());
        assert_eq!(
            fs::read(root.join("mcp-endpoint/owner-state.json")).unwrap(),
            b"live-owner"
        );
    }

    #[test]
    fn the_server_lock_is_free_again_while_a_starting_child_still_has_a_copy() {
        let dir = tempfile::tempdir().unwrap();
        let held = server_lock(dir.path()).unwrap();
        assert!(server_lock(dir.path()).is_err());
        let copy = held.0.try_clone().unwrap();
        drop(held);
        let again = server_lock(dir.path()).unwrap();
        drop(copy);
        assert!(server_lock(dir.path()).is_err());
        drop(again);
        assert!(server_lock(dir.path()).is_ok());
    }

    #[test]
    fn the_marker_says_whether_this_restore_may_sweep() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_init_restore(dir.path()));
        mark_init_restore(dir.path()).unwrap();
        assert!(is_init_restore(dir.path()));
        finish_init_restore(dir.path());
        assert!(!is_init_restore(dir.path()));
    }
}

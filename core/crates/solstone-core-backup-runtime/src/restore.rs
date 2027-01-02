// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whole-journal restore and its sealed attempt record.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value, json};
use solstone_core_backup::{
    Destination, FilesUntold, HostedBinding, StoredHostedBinding, assemble_backend_env,
    get_backup_config, load_hosted_binding_stored, parse_recovery_key, recovery_bindings,
    save_hosted_binding_with_isolation, set_destination, set_recovery_key_confirmed,
};

use crate::check_verdict::proves_damage;
use crate::engine::{BackupServices, Clock, RestoreRecorder, UNLOCK_TIMEOUT_SECONDS};
#[cfg(not(target_os = "ios"))]
use crate::restore_catalog::listed_ids;
use crate::restore_catalog::{
    CatalogError, journal_snapshots, select_journal_snapshot, snapshot_with_id,
};
use crate::restore_sweep;
#[cfg(not(target_os = "ios"))]
mod settings;
use crate::destination::failure_reason;
use crate::runner::{ResticResult, run_restic, select_summary};
use solstone_core_journal_io::whole_journal_restore::without_journal_path;

pub const RESTORE_LIST_TIMEOUT_SECONDS: u64 = 5 * 60;
/// restic's answer when another restic's lock is in the way. It has done
/// nothing by then.
const RESTIC_LOCKED: i32 = 11;
/// One wait for another restic's lock, well inside every time limit here.
const LOCK_WAIT_STEP: Duration = Duration::from_secs(60);
/// How long keeping the newer backups waits for another computer's job before
/// the copy, while someone is at the screen.
#[cfg(not(target_os = "ios"))]
const KEEP_NEWER_LOCK_WAIT: Duration = Duration::from_secs(4 * 60);
/// How long each step after the copy waits, so a lock never costs the copy.
/// restic calls a lock abandoned at this age, so one that was there when the
/// wait began can be cleared by its end.
const AFTER_COPY_LOCK_WAIT: Duration = Duration::from_secs(30 * 60);
pub const RESTORE_TIMEOUT_SECONDS: u64 = 48 * 60 * 60;
pub const RESTORE_CHECK_TIMEOUT_SECONDS: u64 = 6 * 60 * 60;

pub const RESTORE_REASON_INVALID_KEY: &str = "invalid_key";
pub const RESTORE_REASON_RESTIC_UNAVAILABLE: &str = "restic_unavailable";
pub const RESTORE_REASON_DESTINATION_INVALID: &str = "destination_invalid";
pub const RESTORE_REASON_DESTINATION_ADMISSION_FAILED: &str = "destination_admission_failed";
pub const RESTORE_REASON_SNAPSHOT_LIST_IO_FAILED: &str = "snapshot_list_io_failed";
pub const RESTORE_REASON_SNAPSHOT_LIST_FAILED: &str = "snapshot_list_failed";
pub const RESTORE_REASON_SNAPSHOT_CATALOG_INVALID: &str = "snapshot_catalog_invalid";
pub const RESTORE_REASON_JOURNAL_SNAPSHOT_NOT_FOUND: &str = "journal_snapshot_not_found";
pub const RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS: &str = "snapshot_selection_ambiguous";
pub const RESTORE_REASON_RESTORE_IO_FAILED: &str = "restore_io_failed";
pub const RESTORE_REASON_RESTORE_FAILED: &str = "restore_failed";
pub const RESTORE_REASON_RESTORE_SUMMARY_MISSING: &str = "restore_summary_missing";
pub const RESTORE_REASON_INTEGRITY_CHECK_IO_FAILED: &str = "integrity_check_io_failed";
pub const RESTORE_REASON_INTEGRITY_UNVERIFIED: &str = "integrity_unverified";
pub const RESTORE_REASON_INTEGRITY_FAILED: &str = "integrity_failed";
pub const RESTORE_REASON_BODY_REBUILD_FAILED: &str = "body_rebuild_failed";
pub const RESTORE_REASON_DESTINATION_PUBLISH_FAILED: &str = "destination_publish_failed";
pub const RESTORE_REASON_RECOVERY_KEY_PUBLISH_FAILED: &str = "recovery_key_publish_failed";
pub const RESTORE_REASON_RECOVERY_CONFIRMATION_PUBLISH_FAILED: &str =
    "recovery_confirmation_publish_failed";
pub const RESTORE_REASON_FULL_SCAN_FAILED: &str = "full_scan_failed";
/// A restore from the terminal stopped, and what it began with isn't at the
/// storage given now.
pub const RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND: &str = "restore_begun_backup_not_found";
/// The copy is in place, and notice history could not be given a new generation.
pub const RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND: &str = "notice_history_not_rebound";
pub const RESTORE_REASON_RESTORE_RECORD_FAILED: &str = "restore_record_failed";
/// A journal in use can't be restored over: a restore is a choice during setup.
pub const RESTORE_REASON_JOURNAL_ALREADY_SET_UP: &str = "journal_already_set_up";
/// The restored files won't fit.
pub const RESTORE_REASON_INSUFFICIENT_FREE_SPACE: &str = "insufficient_free_space";
pub const RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING: &str = "recovery_key_revocation_pending";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreDraft {
    pub status: String,
    pub reason_code: Option<String>,
    pub integrity_ok: bool,
    pub resumable: bool,
    pub files_expected: Option<u64>,
    pub files_restored: Option<u64>,
    pub bytes_expected: Option<u64>,
    pub bytes_restored: Option<u64>,
    /// What the backup tool said, already through its cleaner.
    pub error_text: Option<String>,
    pub untold: Option<FilesUntold>,
}

impl RestoreDraft {
    fn said(mut self, error_text: Option<String>) -> Self {
        self.error_text = error_text;
        self
    }
}

/// A step of a restore that didn't finish: its reason code, and what the backup
/// tool said, already through its cleaner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoreStop {
    pub reason: &'static str,
    pub error_text: Option<String>,
}

impl From<&'static str> for RestoreStop {
    fn from(reason: &'static str) -> Self {
        Self {
            reason,
            error_text: None,
        }
    }
}

impl RestoreStop {
    /// restic ended with an error of its own.
    fn said(output: &ResticResult, otherwise: &'static str) -> Self {
        Self {
            reason: tool_refusal(output).unwrap_or(otherwise),
            error_text: output.error_text.clone(),
        }
    }

    fn draft(self) -> RestoreDraft {
        error_draft(self.reason).said(self.error_text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::manual_non_exhaustive)] // Private ZST deliberately prevents external literals.
pub struct RestoreOutcome {
    pub status: String,
    pub reason_code: Option<String>,
    pub recording_failure: Option<String>,
    pub integrity_ok: bool,
    pub resumable: bool,
    pub files_expected: Option<u64>,
    pub files_restored: Option<u64>,
    pub bytes_expected: Option<u64>,
    pub bytes_restored: Option<u64>,
    pub error_text: Option<String>,
    pub untold: Option<FilesUntold>,
    /// A linked first attempt drained the journal but rejected settings
    /// before any copy. Resume the unchanged host without committing restore.
    pub resume_unchanged: bool,
    _sealed: (),
}

/// Record exactly one whole-journal restore attempt, then seal the result.
pub fn publish_restore_outcome(
    journal: &Path,
    clock: &dyn Clock,
    recorder: &dyn RestoreRecorder,
    draft: RestoreDraft,
) -> RestoreOutcome {
    let record_result = recorder.record(
        journal,
        &draft.status,
        json!(clock.now_unix()),
        option_string_value(draft.reason_code.as_deref()),
        "journal",
        Value::Null,
        json!(0),
        json!(0),
        option_number_value(draft.files_expected),
        option_number_value(draft.files_restored),
        option_number_value(draft.bytes_expected),
        option_number_value(draft.bytes_restored),
    );
    if let (Ok(()), Some(untold)) = (&record_result, &draft.untold)
        && let Err(error) = recorder.record_untold(journal, untold)
    {
        log::warn!("restore: what it couldn't tell wasn't recorded: {error}");
    }
    let recording_failure = record_result
        .err()
        .map(|_| RESTORE_REASON_RESTORE_RECORD_FAILED.to_owned());
    let (status, reason_code) = match recording_failure.as_deref() {
        None => (draft.status, draft.reason_code),
        Some(_) if draft.status == "ok" => (
            "error".to_owned(),
            Some(RESTORE_REASON_RESTORE_RECORD_FAILED.to_owned()),
        ),
        Some(_) => ("error".to_owned(), draft.reason_code),
    };
    RestoreOutcome {
        status,
        reason_code,
        recording_failure,
        integrity_ok: draft.integrity_ok,
        resumable: draft.resumable,
        files_expected: draft.files_expected,
        files_restored: draft.files_restored,
        bytes_expected: draft.bytes_expected,
        bytes_restored: draft.bytes_restored,
        error_text: draft.error_text,
        untold: draft.untold,
        resume_unchanged: false,
        _sealed: (),
    }
}

fn option_string_value(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |value| Value::String(value.to_owned()))
}

fn option_number_value(value: Option<u64>) -> Value {
    value.map_or(Value::Null, |value| json!(value))
}

#[derive(Clone, Copy, Default)]
struct RestoreCounters {
    files_expected: Option<u64>,
    files_restored: Option<u64>,
    bytes_expected: Option<u64>,
    bytes_restored: Option<u64>,
}

impl RestoreCounters {
    fn into_draft(
        self,
        status: &str,
        reason_code: Option<String>,
        integrity_ok: bool,
        resumable: bool,
    ) -> RestoreDraft {
        RestoreDraft {
            status: status.to_owned(),
            reason_code,
            integrity_ok,
            resumable,
            files_expected: self.files_expected,
            files_restored: self.files_restored,
            bytes_expected: self.bytes_expected,
            bytes_restored: self.bytes_restored,
            error_text: None,
            untold: None,
        }
    }
}

fn error_draft(reason_code: &str) -> RestoreDraft {
    RestoreCounters::default().into_draft("error", Some(reason_code.to_owned()), false, false)
}

fn backend(destination: &Destination) -> Result<BTreeMap<String, Option<String>>, &'static str> {
    assemble_backend_env(destination)
        .map(|env| {
            env.into_iter()
                .map(|(key, value)| (key, value.as_str().map(str::to_owned)))
                .collect()
        })
        .map_err(|_| RESTORE_REASON_DESTINATION_INVALID)
}

fn unrecorded_outcome(draft: RestoreDraft) -> RestoreOutcome {
    RestoreOutcome {
        status: draft.status,
        reason_code: draft.reason_code,
        recording_failure: None,
        integrity_ok: draft.integrity_ok,
        resumable: draft.resumable,
        files_expected: draft.files_expected,
        files_restored: draft.files_restored,
        bytes_expected: draft.bytes_expected,
        bytes_restored: draft.bytes_restored,
        error_text: draft.error_text,
        untold: draft.untold,
        resume_unchanged: false,
        _sealed: (),
    }
}

/// What a restore does about a lock another restic has on the backup.
#[derive(Clone, Copy)]
enum OtherLock<'a> {
    /// Nothing may be written there: a read-only grant takes no lock and can't
    /// clear one.
    LeaveAlone,
    /// Clear an abandoned one, and outwait one in use.
    Outwait {
        wait: Duration,
        /// Whether this restore, or the search before it, removed a lock.
        cleared: &'a Cell<bool>,
    },
}

impl<'a> OtherLock<'a> {
    fn unless_read_only(read_only: bool, wait: Duration, cleared: &'a Cell<bool>) -> Self {
        if read_only {
            Self::LeaveAlone
        } else {
            Self::Outwait { wait, cleared }
        }
    }
}

/// Run a command, and get past another restic's lock if it refuses it.
///
/// restic's own wait never clears an abandoned lock, so every try after a
/// refusal follows an `unlock`, which removes only what restic calls abandoned.
/// It never runs before a refusal: a computer that shares this one's name looks
/// abandoned while it's working. An `unlock` that fails is left to the next try
/// to explain. The last try waits for nothing, once the whole wait is over.
///
/// The iPhone's restic has no `unlock`, so there a refusal stands.
fn past_other_lock(
    args: Vec<String>,
    json_output: bool,
    timeout: u64,
    other_lock: OtherLock<'_>,
    run: impl Fn(Vec<String>, bool, u64) -> Result<ResticResult, RestoreStop>,
) -> Result<ResticResult, RestoreStop> {
    let refused = run(args.clone(), json_output, timeout)?;
    let OtherLock::Outwait { wait, cleared } = other_lock else {
        return Ok(refused);
    };
    if refused.returncode != RESTIC_LOCKED || cfg!(target_os = "ios") {
        return Ok(refused);
    }
    log::info!(
        "restore: another job has the backup locked, trying {} again",
        args.first().map_or("", String::as_str)
    );
    let mut left = wait;
    loop {
        // It says nothing when it finds nothing to remove. Any other answer may
        // have removed something.
        let unlocked = run(vec!["unlock".to_owned()], false, UNLOCK_TIMEOUT_SECONDS);
        if !unlocked.is_ok_and(|done| done.returncode == 0 && done.stdout.trim().is_empty()) {
            cleared.set(true);
        }
        let step = left.min(LOCK_WAIT_STEP);
        let mut again = args.clone();
        if !step.is_zero() {
            again.extend(["--retry-lock".to_owned(), format!("{}s", step.as_secs())]);
        }
        let output = run(again, json_output, timeout)?;
        if output.returncode != RESTIC_LOCKED || step.is_zero() {
            return Ok(output);
        }
        left -= step;
    }
}

#[allow(clippy::too_many_arguments)] // Mirrors the shared restic invocation boundary.
fn restic(
    services: &BackupServices<'_>,
    admitted: &crate::destination_admission::AdmittedDestination,
    args: Vec<String>,
    destination: &Destination,
    key: &str,
    env: &BTreeMap<String, Option<String>>,
    json_output: bool,
    timeout: u64,
    other_lock: OtherLock<'_>,
    runner_error_reason: &'static str,
) -> Result<ResticResult, RestoreStop> {
    past_other_lock(
        args,
        json_output,
        timeout,
        other_lock,
        |args, json_output, timeout| {
            restic_mapped(
                services,
                admitted,
                args,
                destination,
                key,
                env,
                json_output,
                timeout,
                runner_error_reason,
            )
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn restic_mapped(
    services: &BackupServices<'_>,
    admitted: &crate::destination_admission::AdmittedDestination,
    args: Vec<String>,
    destination: &Destination,
    key: &str,
    env: &BTreeMap<String, Option<String>>,
    json_output: bool,
    timeout: u64,
    runner_error_reason: &'static str,
) -> Result<ResticResult, RestoreStop> {
    admitted
        .revalidate_for_target()
        .map_err(|_| RESTORE_REASON_DESTINATION_ADMISSION_FAILED)?;
    let restic_path = services
        .restic_invocation()
        .map_err(|_| RESTORE_REASON_RESTIC_UNAVAILABLE)?;
    run_restic(
        services.runner,
        &args,
        &destination.repository,
        key,
        restic_path,
        Some(env),
        json_output,
        None,
        Some(Duration::from_secs(timeout)),
        &{
            #[cfg(any(target_os = "linux", target_os = "android"))]
            {
                [admitted.child_lock()]
            }
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            {
                []
            }
        },
    )
    .map_err(|error| {
        log::warn!(
            "restore step {} refused: {error:?}",
            args.first().map_or("", String::as_str)
        );
        RestoreStop {
            reason: runner_error_reason,
            error_text: error.kind_text(),
        }
    })
}

/// Why restic stopped, where its exit or what storage told it says so.
fn tool_refusal(output: &ResticResult) -> Option<&'static str> {
    match output.returncode {
        3 | 10 | 11 | 12 | 124 => Some(failure_reason(output.returncode, &output.stderr)),
        1 => match failure_reason(1, &output.stderr) {
            "failed" => None,
            refused => Some(refused),
        },
        _ => None,
    }
}

/// restic's restore summary counts every node it restores: directories,
/// symlinks and other special files as well as regular files, in both
/// `total_files` and `files_restored`. A regular file already in place with
/// matching content is counted in `files_skipped` and in neither of the others,
/// just as its bytes are left out of `total_bytes` and `bytes_restored`.
/// The file counters are therefore derived from the snapshot's regular-file
/// count, and are unknown when the snapshot does not carry one.
fn restore_counters(
    parsed: Option<&Value>,
    snapshot_regular_files: Option<u64>,
) -> Option<RestoreCounters> {
    let summary = select_summary(parsed?)?;
    let nodes_expected = summary_counter(summary, "total_files")?;
    let nodes_restored = summary_counter(summary, "files_restored")?;
    let files_skipped = summary_counter(summary, "files_skipped")?;
    let bytes_expected = summary_counter(summary, "total_bytes")?;
    let bytes_restored = summary_counter(summary, "bytes_restored")?;
    let files_expected = snapshot_regular_files.and_then(|files| files.checked_sub(files_skipped));
    let other_nodes = files_expected.and_then(|files| nodes_expected.checked_sub(files));
    let files_restored = other_nodes.and_then(|other| nodes_restored.checked_sub(other));
    Some(RestoreCounters {
        files_expected: files_restored.and(files_expected),
        files_restored,
        bytes_expected: Some(bytes_expected),
        bytes_restored: Some(bytes_restored),
    })
}

fn summary_counter(summary: &Map<String, Value>, field: &str) -> Option<u64> {
    // Restic omits zero-valued summary counters, but a present counter must be an unsigned integer.
    match summary.get(field) {
        None => Some(0),
        Some(value) => value.as_u64(),
    }
}

fn finish(
    journal: &Path,
    clock: &dyn Clock,
    recorder: &dyn RestoreRecorder,
    draft: RestoreDraft,
) -> RestoreOutcome {
    publish_restore_outcome(journal, clock, recorder, draft)
}

/// Refuse restore before it can overwrite an unresolved recovery-key transaction.
pub fn restore_pending_rotation_refusal(journal: &Path) -> Option<&'static str> {
    match get_backup_config(journal) {
        Ok(backup) if backup.contains_key("pending_key_revocation") => {
            Some(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)
        }
        Ok(_) => None,
        Err(_) => Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED),
    }
}

/// Files at the restored journal's root that name the resident running it on
/// this machine. Backups omit them, but a snapshot taken before they were
/// omitted still carries another machine's copies; restoring those over a live
/// resident leaves its service unable to recognise or stop it. Each pattern is
/// rooted at the restored subtree, so owner files with the same name elsewhere
/// in the journal still restore.
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub(crate) const RESTORE_KEEPS_LOCAL: [&str; 2] = [
    "/health/supervisor.process_instance",
    "/health/callosum.pipe-*",
];

/// The restic argv that restores one journal snapshot's tree onto `target`.
pub(crate) fn restore_args(snapshot_id: &str, tree_path: &str, target: &str) -> Vec<String> {
    #[cfg_attr(target_os = "ios", allow(unused_mut))]
    let mut args = vec![
        "restore".to_owned(),
        format!("{snapshot_id}:{tree_path}"),
        "--target".to_owned(),
        target.to_owned(),
    ];
    // These name a desktop journal's own resident; iOS runs none, reads neither
    // file, and its linked restore takes no exclusions, so it emits none.
    #[cfg(not(target_os = "ios"))]
    {
        for pattern in RESTORE_KEEPS_LOCAL {
            args.extend(["--exclude".to_owned(), pattern.to_owned()]);
        }
        // The obligation is local runtime state. Excluding it here, including
        // from a snapshot taken before the backup omit existed, keeps restore
        // from importing, overwriting, or erasing it. iOS emits no exclude
        // arguments; its rooted restore filter carries the same path.
        args.extend([
            "--exclude".to_owned(),
            format!(
                "/{}",
                solstone_core_journal_io::whole_journal_restore::WHOLE_JOURNAL_RESTORE_FILE
            ),
            "--exclude".to_owned(),
            "/health/!solstone-claim-00000000-*".to_owned(),
        ]);
        // What backups don't carry a restore leaves alone, including from a
        // snapshot taken before a path was omitted. Rooted, so an owner path
        // of the same name further down still restores.
        for pattern in solstone_core_journal_io::copy_excludes::COPY_EXCLUDES {
            let rooted = format!("/{pattern}");
            if !args.contains(&rooted) {
                args.extend(["--exclude".to_owned(), rooted]);
            }
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    args.extend(["--exclude".to_owned(), "backup-activity.lock".to_owned()]);
    args
}

/// Narrow restored `mcp-endpoint/` entries to `0o700` dirs / `0o600` regular
/// files so backups created on Windows satisfy Unix's owner-only mode checks.
#[cfg(unix)]
fn tighten_restored_endpoint_permissions(journal: &Path) -> std::io::Result<()> {
    tighten_restored_subtree_permissions(journal, "mcp-endpoint")
}

/// Narrow restored `tiles/` entries to `0o700` dirs / `0o600` regular files so
/// backups created on Windows satisfy Unix's owner-only mode checks.
#[cfg(unix)]
fn tighten_restored_tiles_permissions(journal: &Path) -> std::io::Result<()> {
    tighten_restored_subtree_permissions(journal, "tiles")
}

/// Narrow restored `link/spl2.json` and `link/authorized_clients.json` to
/// `0o600` (clearing special bits) so backups created on Windows satisfy
/// Unix's owner-only mode checks without touching `link/ca/cert.pem`.
#[cfg(unix)]
fn tighten_restored_link_secret_permissions(journal: &Path) -> std::io::Result<()> {
    use nix::errno::Errno;
    use nix::fcntl::{AT_FDCWD, OFlag, openat};
    use nix::sys::stat::{Mode, SFlag, fchmod, fstat};

    let dir_flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
    let link_fd = match openat(AT_FDCWD, &journal.join("link"), dir_flags, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ENOENT | Errno::ENOTDIR | Errno::ELOOP) => return Ok(()),
        Err(err) => return Err(std::io::Error::from(err)),
    };
    let file_flags = OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
    let file_mode = Mode::from_bits_truncate(0o600);
    for name in ["spl2.json", "authorized_clients.json"] {
        let fd = match openat(&link_fd, name, file_flags, Mode::empty()) {
            Ok(fd) => fd,
            Err(Errno::ENOENT | Errno::ENOTDIR | Errno::ELOOP | Errno::ENXIO) => continue,
            Err(err) => return Err(std::io::Error::from(err)),
        };
        let stat = fstat(&fd).map_err(std::io::Error::from)?;
        let kind = SFlag::from_bits_truncate(stat.st_mode) & SFlag::S_IFMT;
        let special_mask =
            Mode::S_ISUID | Mode::S_ISGID | Mode::S_ISVTX | Mode::from_bits_truncate(0o777);
        if kind == SFlag::S_IFREG
            && (Mode::from_bits_truncate(stat.st_mode) & special_mask) != file_mode
        {
            fchmod(&fd, file_mode).map_err(std::io::Error::from)?;
        }
    }
    Ok(())
}

/// Narrow restored journal-owned subtree entries to `0o700` dirs / `0o600`
/// regular files. Skips absent trees, symlinks, special files, and excluded
/// runtime paths.
#[cfg(unix)]
fn tighten_restored_subtree_permissions(journal: &Path, subtree: &str) -> std::io::Result<()> {
    use nix::errno::Errno;
    use nix::fcntl::{AT_FDCWD, OFlag, openat};
    use nix::sys::stat::{Mode, SFlag, fchmod, fstat};
    use std::os::fd::AsFd;

    let subtree_path = journal.join(subtree);
    let dir_flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
    let root_fd = match openat(AT_FDCWD, &subtree_path, dir_flags, Mode::empty()) {
        Ok(fd) => fd,
        Err(Errno::ENOENT | Errno::ENOTDIR | Errno::ELOOP) => return Ok(()),
        Err(err) => return Err(std::io::Error::from(err)),
    };

    fn walk<F: AsFd>(dir_fd: &F, dir_path: &Path, rel_prefix: &str) -> std::io::Result<()> {
        let dir_flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
        let file_flags = OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
        let mode_mask = Mode::from_bits_truncate(0o777);
        let dir_mode = Mode::from_bits_truncate(0o700);
        let file_mode = Mode::from_bits_truncate(0o600);

        let stat = fstat(dir_fd).map_err(std::io::Error::from)?;
        if (Mode::from_bits_truncate(stat.st_mode) & mode_mask) != dir_mode {
            fchmod(dir_fd, dir_mode).map_err(std::io::Error::from)?;
        }

        for entry in std::fs::read_dir(dir_path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                continue;
            }
            let name = entry.file_name();
            let rel = format!("{rel_prefix}/{}", name.to_string_lossy());
            if solstone_core_journal_io::copy_excludes::copy_excluded(&rel) {
                continue;
            }
            if file_type.is_dir() {
                match openat(dir_fd, name.as_os_str(), dir_flags, Mode::empty()) {
                    Ok(child_fd) => walk(&child_fd, &dir_path.join(&name), &rel)?,
                    Err(Errno::ENOENT | Errno::ENOTDIR | Errno::ELOOP) => continue,
                    Err(err) => return Err(std::io::Error::from(err)),
                }
            } else if file_type.is_file() {
                let child_fd = match openat(dir_fd, name.as_os_str(), file_flags, Mode::empty()) {
                    Ok(fd) => fd,
                    Err(Errno::ENOENT | Errno::ELOOP | Errno::ENXIO) => continue,
                    Err(err) => return Err(std::io::Error::from(err)),
                };
                let child_stat = fstat(&child_fd).map_err(std::io::Error::from)?;
                let kind = SFlag::from_bits_truncate(child_stat.st_mode) & SFlag::S_IFMT;
                if kind == SFlag::S_IFREG
                    && (Mode::from_bits_truncate(child_stat.st_mode) & mode_mask) != file_mode
                {
                    fchmod(&child_fd, file_mode).map_err(std::io::Error::from)?;
                }
            }
        }
        Ok(())
    }

    walk(&root_fd, &subtree_path, subtree)
}

#[cfg(not(target_os = "ios"))]
struct PreparedRestore {
    args: Vec<String>,
    _logs: tempfile::NamedTempFile,
}

#[cfg(not(target_os = "ios"))]
fn prepare_restore_args(
    snapshot: &str,
    tree: &str,
    target: &Path,
) -> std::io::Result<PreparedRestore> {
    use std::io::Write;
    let mut logs = tempfile::NamedTempFile::new()?;
    let root =
        solstone_core_journal_io::JournalRoot::open(target).map_err(std::io::Error::other)?;
    solstone_core_journal_io::operational_log::visit_runtime_log_paths(&root, |member| {
        // Restore patterns are rooted at the selected subtree, not its source filesystem.
        writeln!(logs, "/{member}")
    })?;
    logs.flush()?;
    let mut args = restore_args(snapshot, tree, &target.display().to_string());
    args.extend([
        "--exclude-file".to_owned(),
        crate::restic_filesystem_path(logs.path()),
    ]);
    Ok(PreparedRestore { args, _logs: logs })
}

#[cfg(target_os = "ios")]
struct IosTargetRunner<'a> {
    inner: &'a dyn crate::runner::ToolRunner,
    target: &'a crate::ios_callable::RestoreTarget,
}

#[cfg(target_os = "ios")]
impl crate::runner::ToolRunner for IosTargetRunner<'_> {
    fn run(
        &self,
        request: &crate::runner::ToolRequest<'_>,
    ) -> std::io::Result<crate::runner::ToolOutput> {
        self.inner.run(request)
    }

    fn run_cancellable(
        &self,
        request: &crate::runner::ToolRequest<'_>,
        cancellation: &solstone_core_backup::archive_admission::ArchiveCancellation,
    ) -> std::io::Result<crate::runner::ToolOutput> {
        self.inner.run_cancellable(request, cancellation)
    }

    fn cancellation(
        &self,
    ) -> Option<&solstone_core_backup::archive_admission::ArchiveCancellation> {
        self.inner.cancellation()
    }

    fn ios_journal_root(&self) -> Option<&std::sync::Arc<solstone_core_journal_io::JournalRoot>> {
        self.inner.ios_journal_root()
    }

    fn ios_restore_target(&self) -> Option<&crate::ios_callable::RestoreTarget> {
        Some(self.target)
    }
}

/// Repository identity for one mobile whole-journal restore.
///
/// Hosted recovery stores the account, instance, bucket, and prefix. The
/// endpoint and token stay on the destination and can be corrected later.
/// A BYO restore stores the destination repository and backend, not its credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MobileRestoreIdentity {
    Hosted {
        account_id: String,
        instance_id: String,
        bucket: String,
        prefix: String,
    },
    Byo,
}

/// The snapshot and subtree a mobile host recorded or is asking to record.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MobileSelection {
    pub snapshot_id: String,
    pub subtree: String,
}

pub type HostedHistory<'a> = dyn Fn(&std::collections::BTreeSet<String>) -> Result<(), String> + 'a;

struct MobileRestore<'a> {
    root: Arc<solstone_core_journal_io::JournalRoot>,
    identity: MobileRestoreIdentity,
    selection: Option<MobileSelection>,
    search_cleared_lock: bool,
    drain: &'a mut dyn FnMut() -> Result<(), String>,
    history: Option<&'a HostedHistory<'a>>,
}

enum RestorePhase {
    First {
        identity: MobileRestoreIdentity,
        selection: Option<MobileSelection>,
    },
    Adopted {
        record: solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
    },
}

fn source_from(
    identity: &MobileRestoreIdentity,
    destination: &Destination,
) -> solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource {
    use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource;
    match identity {
        MobileRestoreIdentity::Hosted {
            account_id,
            instance_id,
            bucket,
            prefix,
        } => WholeJournalRestoreSource::Hosted {
            account_id: account_id.clone(),
            instance_id: instance_id.clone(),
            bucket: bucket.clone(),
            prefix: prefix.clone(),
        },
        MobileRestoreIdentity::Byo => WholeJournalRestoreSource::Byo {
            repository: destination.repository.clone(),
            backend: destination.backend.clone(),
        },
    }
}

fn source_matches(
    source: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource,
    identity: &MobileRestoreIdentity,
    destination: &Destination,
) -> bool {
    use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource;
    match (source, identity) {
        (
            WholeJournalRestoreSource::Hosted {
                account_id,
                instance_id,
                bucket,
                prefix,
            },
            MobileRestoreIdentity::Hosted {
                account_id: requested_account,
                instance_id: requested_instance,
                bucket: requested_bucket,
                prefix: requested_prefix,
            },
        ) => {
            account_id == requested_account
                && instance_id == requested_instance
                && bucket == requested_bucket
                && prefix == requested_prefix
        }
        (
            WholeJournalRestoreSource::Byo {
                repository,
                backend,
            },
            MobileRestoreIdentity::Byo,
        ) => repository == &destination.repository && backend == &destination.backend,
        _ => false,
    }
}

#[allow(clippy::result_large_err)]
fn classify_restore(
    journal: &Path,
    destination: &Destination,
    request: &MobileRestore<'_>,
) -> Result<RestorePhase, RestoreOutcome> {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, read_whole_journal_restore,
    };
    let refuse = || unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    match read_whole_journal_restore(journal) {
        WholeJournalRestoreReadiness::Unavailable => Err(refuse()),
        WholeJournalRestoreReadiness::Absent => Ok(RestorePhase::First {
            identity: request.identity.clone(),
            selection: request.selection.clone(),
        }),
        WholeJournalRestoreReadiness::Pending(record) => {
            if request.selection.as_ref().is_none_or(|selection| {
                record.snapshot_id != selection.snapshot_id || record.subtree != selection.subtree
            }) || !source_matches(&record.source, &request.identity, destination)
            {
                Err(refuse())
            } else {
                Ok(RestorePhase::Adopted { record: *record })
            }
        }
    }
}

/// An adopted retry treats an unreadable config as incomplete, not as permission
/// to materialize defaults or to ignore a later imported revocation. A first
/// attempt still refuses before any obligation is published.
fn pre_copy_refusal(journal: &Path, adopted: bool) -> Option<&'static str> {
    match restore_pending_rotation_refusal(journal) {
        Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED) if adopted => None,
        refusal => refusal,
    }
}

/// A step of the restore that failed here, for the owner to open.
fn failed(step: &str, why: impl std::fmt::Display) -> Option<String> {
    Some(format!("{step}: {why}"))
}

fn catalog_reason(error: CatalogError) -> &'static str {
    match error {
        CatalogError::Invalid => RESTORE_REASON_SNAPSHOT_CATALOG_INVALID,
        CatalogError::NotFound => RESTORE_REASON_JOURNAL_SNAPSHOT_NOT_FOUND,
        CatalogError::Ambiguous => RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS,
    }
}

fn ready_to_release(root: &Arc<solstone_core_journal_io::JournalRoot>) -> bool {
    // Removing the durable fence admits every ordinary consumer, including
    // owners that wake without a resume hook. Native target revalidation alone
    // does not census interrupted activity on every platform.
    root.revalidate_canonical_binding().is_ok()
        && solstone_core_journal_io::activity_obligations::observe_obligations(root)
            .is_ok_and(|census| census.entries().is_empty())
        && root.revalidate_canonical_binding().is_ok()
}

// Only the linked bridge can attest that no file was touched. Never accept
// executable stdout as this proof, or release a previous attempt's fence.
#[cfg(any(target_os = "ios", test))]
fn linked_settings_refusal(
    journal: &Path,
    result: &Value,
    phase: &RestorePhase,
    mobile: &MobileRestore<'_>,
    obligation: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
) -> Option<RestoreOutcome> {
    let call = &result["ios_callable"];
    if call["status"] != 2 || call["monitor_failed"] != false {
        return None;
    }
    let reason = match call["diagnostic"].as_str()? {
        "RESTORE_SETTINGS_UNAVAILABLE" => "restore_settings_unavailable",
        "RESTORE_KEY_MISSING" => "restore_key_missing",
        "RESTORE_RETIRED_KEY" => "restore_retired_key",
        "RESTORE_KEY_INVALID" => "restore_key_invalid",
        _ => return None,
    };
    Some(refuse_before_copy(
        journal, reason, phase, mobile, obligation,
    ))
}

fn refuse_before_copy(
    journal: &Path,
    reason: &'static str,
    phase: &RestorePhase,
    mobile: &MobileRestore<'_>,
    obligation: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
) -> RestoreOutcome {
    use solstone_core_journal_io::whole_journal_restore::{
        clear_whole_journal_restore, whole_journal_restore_matches, write_hosted_restore_access,
    };
    let mut outcome = unrecorded_outcome(error_draft(reason));
    if matches!(phase, RestorePhase::First { .. }) {
        // The destination lease is still held. Clear the grant before
        // reopening admission, just as hosted_transfer::forget does.
        if !ready_to_release(&mobile.root)
            || !whole_journal_restore_matches(journal, obligation)
            || (mobile.history.is_some()
                && write_hosted_restore_access(&mobile.root, b"null").is_err())
            || clear_whole_journal_restore(journal, obligation).is_err()
        {
            return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
        }
        outcome.resume_unchanged = true;
    }
    outcome
}

fn retire_obligation(
    journal: &Path,
    root: &Arc<solstone_core_journal_io::JournalRoot>,
    record: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
    mut outcome: RestoreOutcome,
) -> RestoreOutcome {
    if outcome.status != "ok" && outcome.status != "degraded" {
        return outcome;
    }
    if !ready_to_release(root) {
        outcome.status = "error".to_owned();
        outcome.reason_code = Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED.to_owned());
        outcome.resumable = false;
        return outcome;
    }
    if solstone_core_journal_io::whole_journal_restore::clear_whole_journal_restore(journal, record)
        .is_err()
    {
        outcome.status = "error".to_owned();
        outcome.reason_code = Some(RESTORE_REASON_RESTORE_RECORD_FAILED.to_owned());
    }
    outcome
}

/// Restore one explicit mobile selection into the retained target.
///
/// `drain` must return only after work already admitted on that target has
/// stopped using and publishing it. An empty obligation census is not that proof.
///
/// `search_cleared_lock` says that finding this backup removed another job's lock.
#[allow(clippy::too_many_arguments)]
pub fn restore_mobile_journal(
    root: Arc<solstone_core_journal_io::JournalRoot>,
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
    destination: Destination,
    entered_recovery_key: &str,
    identity: MobileRestoreIdentity,
    selection: MobileSelection,
    search_cleared_lock: bool,
    drain: &mut dyn FnMut() -> Result<(), String>,
) -> RestoreOutcome {
    restore_journal_with(
        services,
        recorder,
        destination,
        entered_recovery_key,
        MobileRestore {
            root: Arc::clone(&root),
            identity,
            selection: Some(selection),
            search_cleared_lock,
            drain,
            history: None,
        },
        None,
    )
}

/// Called while a chosen hosted restore still owns the admitted destination.
pub type ConfirmHostedRestore<'a> =
    dyn Fn(&Path) -> Result<(HostedBinding, Destination), RestoreStop> + 'a;

/// Copy the chosen snapshot with read-only credentials. The journal that was
/// actually restored signs for write access only after the copy checks out.
#[allow(clippy::too_many_arguments)]
pub fn restore_hosted_with_confirmation(
    root: Arc<solstone_core_journal_io::JournalRoot>,
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
    destination: Destination,
    key: &str,
    identity: MobileRestoreIdentity,
    selection: Option<MobileSelection>,
    drain: &mut dyn FnMut() -> Result<(), String>,
    history: &HostedHistory<'_>,
    confirm: &ConfirmHostedRestore<'_>,
) -> RestoreOutcome {
    restore_journal_with(
        services,
        recorder,
        destination,
        key,
        MobileRestore {
            root: Arc::clone(&root),
            identity,
            selection,
            // A read-only grant's search never clears one.
            search_cleared_lock: false,
            drain,
            history: Some(history),
        },
        Some(confirm),
    )
}

/// The journal folder, created if it's missing.
#[cfg(not(target_os = "ios"))]
fn open_or_create(journal: &Path) -> Result<solstone_core_journal_io::JournalRoot, &'static str> {
    use solstone_core_journal_io::JournalRoot;
    let refused = |_| RESTORE_REASON_DESTINATION_ADMISSION_FAILED;
    let failed = |_| RESTORE_REASON_RESTORE_IO_FAILED;
    if !journal.is_dir() {
        // Windows refuses a journal behind a junction, so check what already
        // exists before making a folder there. Elsewhere a link is fine.
        #[cfg(windows)]
        if let Some(existing) = std::path::absolute(journal)
            .map_err(failed)?
            .ancestors()
            .find(|path| path.is_dir())
        {
            solstone_core_journal_io::DirectoryIdentityWitness::open(existing)
                .and_then(|folder| folder.revalidate_canonical_binding())
                .map_err(refused)?;
        }
        std::fs::create_dir_all(journal).map_err(failed)?;
    }
    let root = JournalRoot::open(journal).map_err(refused)?;
    root.revalidate_canonical_binding().map_err(refused)?;
    Ok(root)
}

/// A command-line restore during setup, on the recorded path like the setup
/// page's. One that stopped goes on with the backup it began with, however many
/// have been made since. A finished journal refuses inside.
#[cfg(not(target_os = "ios"))]
pub fn restore_during_setup(
    journal: &Path,
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
    destination: Destination,
    entered_recovery_key: &str,
) -> RestoreOutcome {
    let root = match open_or_create(journal) {
        Ok(root) => Arc::new(root),
        Err(reason) => return unrecorded_outcome(error_draft(reason)),
    };
    let journal = root.canonical_path();
    if !restore_sweep::setup_finished(journal)
        && let Err(error) = restore_sweep::mark_init_restore(journal)
    {
        log::warn!("restore: the setup restore marker was not written: {error}");
        return unrecorded_outcome(
            error_draft(RESTORE_REASON_RESTORE_IO_FAILED)
                .said(failed("the setup marker wasn't written", error.kind())),
        );
    }
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, read_whole_journal_restore,
    };
    let begun = match read_whole_journal_restore(journal) {
        WholeJournalRestoreReadiness::Pending(record) => {
            if !source_matches(&record.source, &MobileRestoreIdentity::Byo, &destination) {
                return unrecorded_outcome(error_draft(RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND));
            }
            Some(MobileSelection {
                snapshot_id: record.snapshot_id.clone(),
                subtree: record.subtree.clone(),
            })
        }
        _ => None,
    };
    let resuming = begun.is_some();
    let mut outcome = restore_journal_with(
        services,
        recorder,
        destination,
        entered_recovery_key,
        MobileRestore {
            root: Arc::clone(&root),
            identity: MobileRestoreIdentity::Byo,
            selection: begun,
            search_cleared_lock: false,
            drain: &mut || Ok(()),
            history: None,
        },
        None,
    );
    if resuming && outcome.reason_code.as_deref() == Some(RESTORE_REASON_JOURNAL_SNAPSHOT_NOT_FOUND)
    {
        outcome.reason_code = Some(RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND.to_owned());
    }
    outcome
}

/// One backup of a journal an owner can choose to restore.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct JournalBackup {
    pub id: String,
    /// RFC 3339, with the offset the backup was taken at.
    pub time: String,
    pub subtree: String,
}

/// The journal backups at a destination, newest first. Reads the catalog only.
///
/// `read_only` reads it for a provisional hosted restore, without writing a
/// repository lock. `cleared` is set when this removed another job's lock, which
/// the restore that follows has to be told.
pub fn list_journal_backups(
    services: &BackupServices<'_>,
    destination: &Destination,
    entered_recovery_key: &str,
    read_only: bool,
    cleared: &Cell<bool>,
) -> Result<Vec<JournalBackup>, RestoreStop> {
    let canonical =
        parse_recovery_key(entered_recovery_key).map_err(|_| RESTORE_REASON_INVALID_KEY)?;
    let env = backend(destination)?;
    let restic_path = services
        .restic_invocation()
        .map_err(|_| RESTORE_REASON_RESTIC_UNAVAILABLE)?;
    let mut args = vec!["snapshots".to_owned()];
    if read_only {
        args.push("--no-lock".to_owned());
    }
    let listed = past_other_lock(
        args,
        true,
        RESTORE_LIST_TIMEOUT_SECONDS,
        OtherLock::unless_read_only(read_only, Duration::ZERO, cleared),
        |args, json_output, timeout| {
            run_restic(
                services.runner,
                &args,
                &destination.repository,
                &canonical,
                restic_path,
                Some(&env),
                json_output,
                None,
                Some(Duration::from_secs(timeout)),
                &[],
            )
            .map_err(|error| RestoreStop {
                reason: RESTORE_REASON_SNAPSHOT_LIST_IO_FAILED,
                error_text: error.kind_text(),
            })
        },
    )?;
    if listed.returncode != 0 {
        return Err(RestoreStop::said(
            &listed,
            RESTORE_REASON_SNAPSHOT_LIST_FAILED,
        ));
    }
    Ok(journal_snapshots(listed.json.as_ref())
        .map_err(catalog_reason)?
        .into_iter()
        .map(|snapshot| JournalBackup {
            subtree: crate::restic_tree_path(Path::new(&snapshot.path)),
            id: snapshot.id,
            time: solstone_core_time::zoned_rfc3339(
                &snapshot.time,
                solstone_core_time::Precision::AutoSi,
                false,
            ),
        })
        .collect())
}

/// What the steps around a restore during setup need to ask restic what it
/// would do.
#[cfg(not(target_os = "ios"))]
#[derive(Clone, Copy)]
struct InitRestore<'a> {
    services: &'a BackupServices<'a>,
    admitted: &'a crate::destination_admission::AdmittedDestination,
    snapshot_id: &'a str,
    tree_path: &'a str,
    target: &'a Path,
    destination: &'a Destination,
    key: &'a str,
    read_only: bool,
    other_lock: OtherLock<'a>,
    env: &'a BTreeMap<String, Option<String>>,
}

#[cfg(not(target_os = "ios"))]
impl InitRestore<'_> {
    /// restic's report of what the restore would do; only ever a whole one.
    fn report(&self, delete: bool) -> Option<restore_sweep::Report> {
        let prepared = prepare_restore_args(self.snapshot_id, self.tree_path, self.target).ok()?;
        let mut args = prepared.args.clone();
        if self.read_only {
            prepare_read_only_copy(&mut args);
        }
        args.extend(["--dry-run".to_owned(), "-v".to_owned(), "-v".to_owned()]);
        if delete {
            args.push("--delete".to_owned());
        }
        let output = restic(
            self.services,
            self.admitted,
            args,
            self.destination,
            self.key,
            self.env,
            true,
            RESTORE_TIMEOUT_SECONDS,
            self.other_lock,
            RESTORE_REASON_RESTORE_FAILED,
        )
        .ok()?;
        if output.returncode != 0 {
            return None;
        }
        restore_sweep::parse_report(&output.stdout, self.target)
    }

    /// Whether the restored files fit. A report that can't be read says
    /// nothing, and the restore itself finds out.
    fn fits(&self, journal: &Path) -> bool {
        self.report(false).is_none_or(|report| {
            restore_sweep::fits(restore_sweep::free_bytes(journal), report.bytes_to_restore)
        })
    }

    /// Backups newer than the one restored hold what the restored journal
    /// won't, and its own backups would rotate them away. Tag them so prune
    /// keeps them. Restoring the newest asks nothing; tagging again is a no-op.
    /// Tagging needs the repository to itself, so even before the copy it waits
    /// a while for another computer's job.
    fn keep_newer(
        &self,
        catalog: Option<&Value>,
        restored: &crate::restore_catalog::JournalSnapshot,
    ) -> Result<(), RestoreStop> {
        let newer: Vec<String> = journal_snapshots(catalog)
            .map_err(catalog_reason)?
            .into_iter()
            .filter(|snapshot| snapshot.time > restored.time)
            .map(|snapshot| snapshot.id)
            .collect();
        if newer.is_empty() {
            return Ok(());
        }
        let mut args = vec![
            "tag".to_owned(),
            "--add".to_owned(),
            crate::engine::KEPT_BEFORE_RESTORE_TAG.to_owned(),
        ];
        args.extend(newer);
        let other_lock = match self.other_lock {
            OtherLock::Outwait { wait, cleared } => OtherLock::Outwait {
                wait: wait.max(KEEP_NEWER_LOCK_WAIT),
                cleared,
            },
            OtherLock::LeaveAlone => OtherLock::LeaveAlone,
        };
        let tagged = restic(
            self.services,
            self.admitted,
            args,
            self.destination,
            self.key,
            self.env,
            false,
            RESTORE_LIST_TIMEOUT_SECONDS,
            other_lock,
            RESTORE_REASON_RESTORE_FAILED,
        )?;
        match tagged.returncode {
            0 => Ok(()),
            _ => Err(RestoreStop::said(&tagged, RESTORE_REASON_RESTORE_FAILED)),
        }
    }

    /// After a clean restore: remove what the snapshot doesn't hold. True when
    /// nothing of setup's is left behind but its marker, which lets the owner
    /// start over until the restore has nothing left to refuse.
    fn sweep(&self, journal: &Path) -> bool {
        let Some(report) = self.report(true) else {
            return false;
        };
        let left = restore_sweep::remove_extras(journal, &report);
        // A running journal rewrites its own files straight after a restore,
        // so a file that differs here isn't a restore that failed.
        if !report.updated.is_empty() || report.unreadable_names > 0 {
            log::info!(
                "restore: {} files changed since the restore, {} names unreadable",
                report.updated.len(),
                report.unreadable_names
            );
        }
        left == 0
    }
}

#[cfg(not(target_os = "ios"))]
fn prepare_read_only_copy(args: &mut Vec<String>) {
    args.extend([
        "--no-lock".into(),
        "--exclude".into(),
        "/backup/hosted/binding.json".into(),
    ]);
}

enum NoticeRotationError {
    AdmissionFailed,
    Malformed(String),
    Operational(String),
}

fn fresh_notice_generation() -> Result<String, String> {
    solstone_core_journal_io::mint_uuid_v4()
        .map(|id| id.chars().filter(|ch| *ch != '-').collect())
        .map_err(|error| error.to_string())
}

/// Replace the top-level generation of installed notice history.
///
/// A missing file is left alone. Malformed content is left byte for byte so the
/// caller can degrade an otherwise ok restore. Operational failures (metadata,
/// lock, read, mint, serialize, or atomic write) can leave usable stale history
/// behind and return `Operational` so the restore fails and keeps its obligation.
/// Lost destination admission returns `AdmissionFailed` without modifying any
/// replacement directory.
fn invalidate_notice_generation(
    journal: &Path,
    admitted: &crate::destination_admission::AdmittedDestination,
) -> Result<(), NoticeRotationError> {
    let admission_lost = std::cell::Cell::new(false);
    let check = || {
        admitted.revalidate_for_target().map(|_| ()).map_err(|_| {
            admission_lost.set(true);
            "destination admission lost".to_owned()
        })
    };
    let map_operational = |error: String| {
        if admission_lost.get() {
            NoticeRotationError::AdmissionFailed
        } else {
            NoticeRotationError::Operational(error)
        }
    };
    check().map_err(|_| NoticeRotationError::AdmissionFailed)?;
    let history = journal.join("health/notifications.json");
    match std::fs::metadata(&history) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(NoticeRotationError::Operational(error.to_string())),
        Ok(_) => {}
    }
    let _lock = solstone_core_journal_io::hold_lock_checked(
        journal.join("health/notifications.lock"),
        solstone_core_journal_io::LockOptions {
            mode: Some(0o600),
            ..solstone_core_journal_io::LockOptions::default()
        },
        &check,
    )
    .map_err(|error| map_operational(error.to_string()))?;
    check().map_err(|_| NoticeRotationError::AdmissionFailed)?;
    let bytes = match std::fs::read(&history) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(NoticeRotationError::Operational(error.to_string())),
    };
    let rendered = rotate_top_level_generation(&bytes)?;
    solstone_core_journal_io::atomic_replace_checked(
        &history,
        &rendered,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        &check,
    )
    .map_err(|error| map_operational(error.to_string()))
}

fn rotate_top_level_generation(bytes: &[u8]) -> Result<Vec<u8>, NoticeRotationError> {
    let mut value: Value = serde_json::from_slice(bytes)
        .map_err(|error| NoticeRotationError::Malformed(error.to_string()))?;
    let current = value
        .as_object()
        .and_then(|object| object.get("generation"))
        .and_then(Value::as_str)
        .filter(|generation| !generation.is_empty())
        .ok_or_else(|| {
            NoticeRotationError::Malformed("notice history has no generation".to_owned())
        })?
        .to_owned();
    let next = fresh_notice_generation().map_err(NoticeRotationError::Operational)?;
    if next == current {
        return Err(NoticeRotationError::Operational(
            "notice history generation was not replaced".to_owned(),
        ));
    }
    if let Some(object) = value.as_object_mut() {
        object.insert("generation".to_owned(), Value::String(next));
    }
    serde_json::to_vec_pretty(&value)
        .map_err(|error| NoticeRotationError::Operational(error.to_string()))
}

fn restore_journal_with(
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
    destination: Destination,
    entered_recovery_key: &str,
    mobile: MobileRestore<'_>,
    confirm: Option<&ConfirmHostedRestore<'_>>,
) -> RestoreOutcome {
    let admitted = match crate::destination_admission::AdmittedDestination::admit_bound(Arc::clone(
        &mobile.root,
    )) {
        Ok(admitted) => admitted,
        Err(_) => {
            return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
        }
    };
    // iOS: the linked restore copies into exactly this admitted target, whose
    // native lease is held through every later step until `admitted` drops.
    #[cfg(target_os = "ios")]
    let targeted_runner = IosTargetRunner {
        inner: services.runner,
        target: admitted.ios_restore_target(),
    };
    #[cfg(target_os = "ios")]
    let services = &BackupServices {
        runner: &targeted_runner,
        ..*services
    };
    #[cfg(windows)]
    let admitted = std::sync::Arc::new(admitted);
    #[cfg(windows)]
    let retaining_runner = {
        let mut resources = solstone_core_system::process::BoundedHelperResources::new();
        resources.retain(admitted.clone());
        crate::windows_cleanup::RetainingToolRunner::new(services.runner, resources)
    };
    #[cfg(windows)]
    let services = &BackupServices {
        runner: &retaining_runner,
        ..*services
    };
    let journal = match admitted.revalidate_for_target() {
        Ok(_) => admitted.callback_target(),
        Err(_) => {
            return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
        }
    };
    let phase = match classify_restore(journal, &destination, &mobile) {
        Ok(phase) => phase,
        Err(outcome) => return outcome,
    };
    // A retry finds what its earlier copy brought. Before a first copy, a
    // stopped job's leftovers are this journal's own.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    if matches!(phase, RestorePhase::First { .. }) && admitted.refuse_leftovers().is_err() {
        return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    }
    #[cfg(not(target_os = "ios"))]
    if !matches!(phase, RestorePhase::Adopted { .. }) && restore_sweep::setup_finished(journal) {
        return unrecorded_outcome(error_draft(RESTORE_REASON_JOURNAL_ALREADY_SET_UP));
    }
    let Ok(_server_lock) = restore_sweep::server_lock(journal) else {
        return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    };
    let adopted = matches!(phase, RestorePhase::Adopted { .. });
    if let Some(reason) = pre_copy_refusal(journal, adopted) {
        return unrecorded_outcome(error_draft(reason));
    }
    // A whole-journal restore cannot replace a server or its key. The
    // live server is deliberately absent from ordinary backups.
    let already_bound = recovery_bindings(get_backup_config(journal).ok().as_ref());
    if !restore_sweep::server_absent(journal) || (!adopted && !already_bound.is_empty()) {
        return unrecorded_outcome(error_draft(RESTORE_REASON_JOURNAL_ALREADY_SET_UP));
    }
    let active_binding = std::cell::RefCell::new(load_hosted_binding_stored(journal));
    let finish = |journal: &Path,
                  clock: &dyn Clock,
                  recorder: &dyn RestoreRecorder,
                  draft: RestoreDraft| {
        #[cfg(windows)]
        if retaining_runner.cleanup_pending() {
            return unrecorded_outcome(draft);
        }
        if let Some(reason) = restore_pending_rotation_refusal(journal) {
            let mut draft = draft;
            draft.status = "error".into();
            draft.reason_code = Some(reason.into());
            draft.resumable = false;
            return unrecorded_outcome(draft);
        }
        #[cfg(any(target_os = "linux", target_os = "android", target_os = "ios"))]
        {
            let mut draft = draft;
            if admitted.revalidate_for_target().is_err() {
                draft.status = "error".to_owned();
                draft.reason_code = Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED.to_owned());
                draft.resumable = false;
            } else if let Some(stored) = active_binding.borrow().as_ref()
                && save_hosted_binding_with_isolation(
                    journal,
                    &stored.binding,
                    stored.excluded_from_backup,
                )
                .is_err()
            {
                draft.status = "error".to_owned();
                draft.reason_code = Some(RESTORE_REASON_RESTORE_IO_FAILED.to_owned());
                draft.resumable = false;
            }
            let mut outcome = crate::restore::finish(journal, clock, recorder, draft);
            if admitted.revalidate_for_target().is_err() {
                outcome.status = "error".to_owned();
                outcome.reason_code = Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED.to_owned());
                outcome.resumable = false;
            }
            outcome
        }
        #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "ios")))]
        {
            if admitted.revalidate_for_target().is_err() {
                return unrecorded_outcome(error_draft(
                    RESTORE_REASON_DESTINATION_ADMISSION_FAILED,
                ));
            }
            if let Some(stored) = active_binding.borrow().as_ref()
                && save_hosted_binding_with_isolation(
                    journal,
                    &stored.binding,
                    stored.excluded_from_backup,
                )
                .is_err()
            {
                return crate::restore::finish(
                    journal,
                    clock,
                    recorder,
                    error_draft(RESTORE_REASON_RESTORE_IO_FAILED),
                );
            }
            crate::restore::finish(journal, clock, recorder, draft)
        }
    };
    let canonical = match parse_recovery_key(entered_recovery_key) {
        Ok(key) => key,
        Err(_) => {
            return finish(
                journal,
                services.clock,
                recorder,
                error_draft(RESTORE_REASON_INVALID_KEY),
            );
        }
    };
    let env = match backend(&destination) {
        Ok(env) => env,
        Err(reason) => return finish(journal, services.clock, recorder, error_draft(reason)),
    };
    let initially_keyless = match solstone_core_backup::journal_recovery_key(journal) {
        Ok(Some(existing))
            if existing != canonical
                || (!adopted
                    && (cfg!(target_os = "ios") || restore_sweep::is_init_restore(journal))) =>
        {
            return unrecorded_outcome(error_draft(RESTORE_REASON_JOURNAL_ALREADY_SET_UP));
        }
        Err(_) if !adopted => {
            return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
        }
        Ok(None) => true,
        _ => false,
    };
    let read_args = |command: &str| {
        let mut args = vec![command.to_owned()];
        if confirm.is_some() {
            args.push("--no-lock".into());
        }
        args
    };
    // Until the copy is in place someone may be waiting at a screen, so a job
    // in the way is answered at once. After it, the copy is worth waiting for.
    let cleared = Cell::new(mobile.search_cleared_lock);
    let before_copy = OtherLock::unless_read_only(confirm.is_some(), Duration::ZERO, &cleared);
    let after_copy = OtherLock::unless_read_only(confirm.is_some(), AFTER_COPY_LOCK_WAIT, &cleared);
    let snapshots = match restic(
        services,
        &admitted,
        read_args("snapshots"),
        &destination,
        &canonical,
        &env,
        true,
        RESTORE_LIST_TIMEOUT_SECONDS,
        before_copy,
        // This opaque code intentionally covers every RunnerError variant, not only I/O.
        RESTORE_REASON_SNAPSHOT_LIST_IO_FAILED,
    ) {
        Ok(output) => output,
        Err(stop) => return finish(journal, services.clock, recorder, stop.draft()),
    };
    if snapshots.returncode != 0 {
        let stop = RestoreStop::said(&snapshots, RESTORE_REASON_SNAPSHOT_LIST_FAILED);
        return finish(journal, services.clock, recorder, stop.draft());
    }
    let (snapshot, tree_path) = match &phase {
        RestorePhase::First {
            selection: None, ..
        } => {
            let snapshot = match select_journal_snapshot(snapshots.json.as_ref()) {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    return finish(
                        journal,
                        services.clock,
                        recorder,
                        error_draft(catalog_reason(error)),
                    );
                }
            };
            (
                snapshot.clone(),
                crate::restic_tree_path(Path::new(&snapshot.path)),
            )
        }
        RestorePhase::First {
            selection: Some(selection),
            ..
        } => {
            let snapshot = match snapshot_with_id(snapshots.json.as_ref(), &selection.snapshot_id) {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    return finish(
                        journal,
                        services.clock,
                        recorder,
                        error_draft(catalog_reason(error)),
                    );
                }
            };
            (snapshot, selection.subtree.clone())
        }
        RestorePhase::Adopted { record } => {
            let snapshot = match snapshot_with_id(snapshots.json.as_ref(), &record.snapshot_id) {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    return finish(
                        journal,
                        services.clock,
                        recorder,
                        error_draft(catalog_reason(error)),
                    );
                }
            };
            (snapshot, record.subtree.clone())
        }
    };
    // A picker selects a journal snapshot, never an arbitrary nested
    // journal with different binding or pending rotation state.
    if tree_path != crate::restic_tree_path(Path::new(&snapshot.path)) {
        return unrecorded_outcome(error_draft(RESTORE_REASON_SNAPSHOT_CATALOG_INVALID));
    }
    let latest = match select_journal_snapshot(snapshots.json.as_ref()) {
        Ok(latest) => latest,
        Err(error) => return unrecorded_outcome(error_draft(catalog_reason(error))),
    };
    // A new backup may arrive during an interruption. Keep the original
    // evidence as well as checking the newest journal. Retention rewrites
    // IDs, so match the original lineage, never a timestamp or display name.
    let mut pins = match &phase {
        RestorePhase::Adopted { record } => record.settings_lineage.clone(),
        _ => Vec::new(),
    };
    if !pins.contains(&latest.lineage_id) {
        pins.push(latest.lineage_id.clone());
    }
    let Ok(entries) = journal_snapshots(snapshots.json.as_ref()) else {
        return unrecorded_outcome(error_draft(RESTORE_REASON_SNAPSHOT_CATALOG_INVALID));
    };
    let mut authorities = Vec::new();
    for pin in &pins {
        let mut matches = entries.iter().filter(|entry| entry.lineage_id == *pin);
        match (matches.next(), matches.next()) {
            (Some(entry), None) => authorities.push(entry),
            _ => return unrecorded_outcome(error_draft(RESTORE_REASON_SNAPSHOT_LIST_FAILED)),
        }
    }
    if services
        .runner
        .cancellation()
        .is_some_and(|cancellation| cancellation.is_cancelled())
    {
        return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    }
    let target_path = match admitted.revalidate_for_target() {
        Ok(path) => path,
        Err(_) => {
            return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
        }
    };
    // A restore during setup is the only one that makes the journal the
    // snapshot; any other is the overlay it has always been.
    #[cfg(not(target_os = "ios"))]
    let operation = InitRestore {
        services,
        admitted: &admitted,
        snapshot_id: &snapshot.id,
        tree_path: &tree_path,
        target: target_path,
        destination: &destination,
        key: &canonical,
        read_only: confirm.is_some(),
        other_lock: before_copy,
        env: &env,
    };
    #[cfg(not(target_os = "ios"))]
    let init_restore = restore_sweep::sweeps(journal, adopted).then_some(operation);
    #[cfg(not(target_os = "ios"))]
    if init_restore
        .as_ref()
        .is_some_and(|restore| !restore.fits(journal))
    {
        return finish(
            journal,
            services.clock,
            recorder,
            error_draft(RESTORE_REASON_INSUFFICIENT_FREE_SPACE),
        );
    }
    #[cfg(not(target_os = "ios"))]
    let replacement = match operation.replacement(
        &latest,
        &authorities,
        &snapshot,
        &already_bound,
        services.clock.now_unix(),
    ) {
        Ok(value) => value,
        Err(stop) => return unrecorded_outcome(stop.draft()),
    };
    #[cfg(not(target_os = "ios"))]
    if let Ok(local) = get_backup_config(journal)
        && let Some(note) = local.get("deferred_key_revocation")
        && replacement["backup"].get("deferred_key_revocation") != Some(note)
    {
        return unrecorded_outcome(error_draft(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING));
    }
    // Before anything is copied, so a restore never goes ahead at their cost.
    #[cfg(not(target_os = "ios"))]
    if confirm.is_none()
        && let Some(Err(stop)) = init_restore
            .as_ref()
            .map(|restore| restore.keep_newer(snapshots.json.as_ref(), &snapshot))
    {
        return finish(journal, services.clock, recorder, stop.draft());
    }
    let mut obligation = match &phase {
        RestorePhase::Adopted { record } => record.clone(),
        RestorePhase::First { identity, .. } => {
            match solstone_core_journal_io::whole_journal_restore::publish_restore_with_settings(
                journal,
                &source_from(identity, &destination),
                &snapshot.id,
                &tree_path,
                &pins,
            ) {
                Ok(record) => record,
                Err(error) => {
                    log::warn!("whole-journal restore obligation was not published: {error}");
                    return unrecorded_outcome(error_draft(RESTORE_REASON_RESTORE_IO_FAILED).said(
                        failed(
                            "the restore's record wasn't written",
                            without_journal_path(&error.to_string(), journal),
                        ),
                    ));
                }
            }
        }
    };
    if let Some(history) = mobile.history {
        let entries = match journal_snapshots(snapshots.json.as_ref()) {
            Ok(entries) => entries,
            Err(error) => {
                return finish(
                    journal,
                    services.clock,
                    recorder,
                    error_draft(catalog_reason(error)),
                );
            }
        };
        let newer = entries
            .into_iter()
            .filter(|entry| entry.time > snapshot.time)
            .map(|entry| entry.lineage_id)
            .collect();
        if let Err(error) = history(&newer) {
            log::warn!("could not preserve restore history: {error}");
            return finish(
                journal,
                services.clock,
                recorder,
                error_draft(RESTORE_REASON_SNAPSHOT_LIST_FAILED),
            );
        }
    }
    if let Err(error) = (mobile.drain)() {
        log::warn!("whole-journal restore waited for admitted work: {error}");
        return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    }
    if !solstone_core_journal_io::whole_journal_restore::whole_journal_restore_matches(
        journal,
        &obligation,
    ) {
        return unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED));
    }
    if matches!(phase, RestorePhase::Adopted { .. }) {
        match solstone_core_journal_io::whole_journal_restore::adopt_restore_with_settings(
            journal,
            &obligation,
            &pins,
        ) {
            Ok(renewed) => obligation = renewed,
            Err(error) => {
                log::warn!("whole-journal restore obligation was not adopted: {error}");
                return unrecorded_outcome(error_draft(
                    RESTORE_REASON_DESTINATION_ADMISSION_FAILED,
                ));
            }
        }
    }
    // An already admitted writer may have published during the remote
    // listing or drain. Recheck even when hosted setup has no marker.
    let refuse = |reason| refuse_before_copy(journal, reason, &phase, &mobile, &obligation);
    // Executable restore commits through the conditional config writer.
    // The linked restorer publishes inside the native call, so hold that
    // same lock from this check until the native copy returns.
    #[cfg(target_os = "ios")]
    let settings_lock = match solstone_core_journal_config_write::hold_lock(
        journal.join("config/journal.json"),
        solstone_core_journal_config_write::LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
    ) {
        Ok(lock) => lock,
        Err(_) => return refuse(RESTORE_REASON_DESTINATION_ADMISSION_FAILED),
    };
    let setup = restore_sweep::is_init_restore(journal);
    match solstone_core_backup::journal_recovery_key(journal) {
        Ok(Some(key)) if key != canonical || initially_keyless || (setup && !adopted) => {
            return refuse(RESTORE_REASON_JOURNAL_ALREADY_SET_UP);
        }
        Err(_) if !adopted => return refuse(RESTORE_REASON_DESTINATION_ADMISSION_FAILED),
        Ok(None)
            if setup
                && restore_sweep::record_keyless_copy(journal, &obligation, &canonical)
                    .is_err() =>
        {
            return refuse(RESTORE_REASON_DESTINATION_ADMISSION_FAILED);
        }
        _ => {}
    }
    #[cfg(not(target_os = "ios"))]
    let prepared_restore = match prepare_restore_args(&snapshot.id, &tree_path, target_path) {
        Ok(prepared) => prepared,
        Err(error) => {
            log::warn!("restore log selection failed: {error}");
            return finish(
                journal,
                services.clock,
                recorder,
                error_draft(RESTORE_REASON_RESTORE_IO_FAILED).said(failed(
                    "the files to restore weren't listed",
                    without_journal_path(&error.to_string(), journal),
                )),
            );
        }
    };
    #[cfg(not(target_os = "ios"))]
    let copy_args = {
        let mut args = prepared_restore.args.clone();
        // Even a matching key must survive interruption. Publish the
        // verified settings atomically after the data copy completes.
        args.extend(["--exclude".into(), "/config/journal.json".into()]);
        if confirm.is_some() {
            prepare_read_only_copy(&mut args);
        }
        args
    };
    #[cfg(target_os = "ios")]
    let copy_args = restore_args(&snapshot.id, &tree_path, &target_path.display().to_string());
    let copy_result = restic(
        services,
        &admitted,
        copy_args,
        &destination,
        &canonical,
        &env,
        true,
        RESTORE_TIMEOUT_SECONDS,
        before_copy,
        // This opaque code intentionally covers every RunnerError variant, not only I/O.
        RESTORE_REASON_RESTORE_IO_FAILED,
    );
    #[cfg(target_os = "ios")]
    drop(settings_lock);
    let restored = match copy_result {
        Ok(output) => output,
        Err(stop) => return finish(journal, services.clock, recorder, stop.draft()),
    };
    if restored.returncode != 0 {
        #[cfg(any(target_os = "ios", test))]
        if let Some(result) = restored.json.as_ref()
            && let Some(outcome) =
                linked_settings_refusal(journal, result, &phase, &mobile, &obligation)
        {
            return outcome;
        }
        let stop = RestoreStop::said(&restored, RESTORE_REASON_RESTORE_FAILED);
        return finish(journal, services.clock, recorder, stop.draft());
    }
    let selected_regular_files = if cfg!(any(target_os = "linux", target_os = "android")) {
        None
    } else {
        snapshot.regular_files
    };
    let (counters, summary_missing) =
        match restore_counters(restored.json.as_ref(), selected_regular_files) {
            Some(counters) => (counters, false),
            None => (RestoreCounters::default(), true),
        };
    // Restored configuration may contain a still-unresolved transaction. Neither
    // the entered key nor ordinary restore bookkeeping may overwrite its material.
    if let Some(reason) = restore_pending_rotation_refusal(journal) {
        return unrecorded_outcome(counters.into_draft("error", Some(reason.into()), false, false));
    }
    let admission_failed = |_verified: bool| {
        #[cfg(any(target_os = "linux", target_os = "android", target_os = "ios"))]
        {
            finish(
                journal,
                services.clock,
                recorder,
                counters.into_draft(
                    "error",
                    Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED.to_owned()),
                    _verified,
                    false,
                ),
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "ios")))]
        {
            unrecorded_outcome(error_draft(RESTORE_REASON_DESTINATION_ADMISSION_FAILED))
        }
    };
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(false);
    }
    #[cfg(not(target_os = "ios"))]
    if !operation.install(journal, replacement) {
        return unrecorded_outcome(
            error_draft(RESTORE_REASON_RECOVERY_KEY_PUBLISH_FAILED).said(Some(
                "config/journal.json: the restored settings weren't put in place".into(),
            )),
        );
    }
    // Authentication proves access to the repository. Only the restored
    // settings can supply the journal key, including after a mobile retry.
    if !matches!(solstone_core_backup::journal_recovery_key(journal),Ok(Some(key)) if key==canonical)
    {
        return unrecorded_outcome(
            error_draft(RESTORE_REASON_RECOVERY_KEY_PUBLISH_FAILED).said(Some(
                "config/journal.json: the restored settings don't hold this recovery key".into(),
            )),
        );
    }
    #[cfg(unix)]
    if let Err(error) = tighten_restored_endpoint_permissions(target_path) {
        log::warn!("restore: failed to tighten mcp-endpoint permissions: {error}");
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_RESTORE_IO_FAILED.to_owned()),
                    false,
                    false,
                )
                .said(failed("mcp-endpoint permissions weren't set", error.kind())),
        );
    }
    #[cfg(unix)]
    if let Err(error) = tighten_restored_tiles_permissions(target_path) {
        log::warn!("restore: failed to tighten tiles permissions: {error}");
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_RESTORE_IO_FAILED.to_owned()),
                    false,
                    false,
                )
                .said(failed("tiles permissions weren't set", error.kind())),
        );
    }
    #[cfg(unix)]
    if let Err(error) = tighten_restored_link_secret_permissions(target_path) {
        log::warn!("restore: failed to tighten link secret permissions: {error}");
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_RESTORE_IO_FAILED.to_owned()),
                    false,
                    false,
                )
                .said(failed("link secret permissions weren't set", error.kind())),
        );
    }
    let check = match restic(
        services,
        &admitted,
        read_args("check"),
        &destination,
        &canonical,
        &env,
        false,
        RESTORE_CHECK_TIMEOUT_SECONDS,
        after_copy,
        // This opaque code intentionally covers every RunnerError variant, not only I/O.
        RESTORE_REASON_INTEGRITY_CHECK_IO_FAILED,
    ) {
        Ok(output) => output,
        Err(stop) => {
            return finish(
                journal,
                services.clock,
                recorder,
                counters
                    .into_draft("error", Some(stop.reason.to_owned()), false, false)
                    .said(stop.error_text),
            );
        }
    };
    if check.returncode != 0 {
        let reason = if proves_damage(&check.stderr, confirm.is_none() && !cleared.get()) {
            RESTORE_REASON_INTEGRITY_FAILED
        } else {
            // Busy, out of time, or the storage went away. None says anything
            // about the backup, and the same restore can be run again.
            RESTORE_REASON_INTEGRITY_UNVERIFIED
        };
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft("error", Some(reason.to_owned()), false, false)
                .said(check.error_text),
        );
    }
    let (mut status, mut reason_code) = if summary_missing {
        (
            "degraded",
            Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING.to_owned()),
        )
    } else {
        ("ok", None)
    };
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(true);
    }
    let approved_destination;
    let destination = if let Some(confirm) = confirm {
        let (binding, approved) = match confirm(journal) {
            Ok(pair) => pair,
            Err(stop) => return finish(journal, services.clock, recorder, stop.draft()),
        };
        // From this point even a failed later step retains the accepted writer,
        // newly minted after binding.json left backups.
        *active_binding.borrow_mut() = Some(StoredHostedBinding {
            binding,
            excluded_from_backup: true,
        });
        approved_destination = approved;
        &approved_destination
    } else {
        &destination
    };
    #[cfg(not(target_os = "ios"))]
    let writable_env;
    #[cfg(not(target_os = "ios"))]
    let init_restore = if let Some(mut restore) = init_restore {
        // Approval, if there was one, has made the grant writable.
        restore.other_lock = OtherLock::Outwait {
            wait: AFTER_COPY_LOCK_WAIT,
            cleared: &cleared,
        };
        if confirm.is_some() {
            writable_env = match backend(destination) {
                Ok(env) => env,
                Err(reason) => {
                    return finish(journal, services.clock, recorder, error_draft(reason));
                }
            };
            restore.destination = destination;
            restore.env = &writable_env;
            restore.read_only = false;
            let refreshed = restic(
                services,
                &admitted,
                vec!["snapshots".into()],
                destination,
                &canonical,
                &writable_env,
                true,
                RESTORE_LIST_TIMEOUT_SECONDS,
                restore.other_lock,
                RESTORE_REASON_SNAPSHOT_LIST_IO_FAILED,
            );
            let kept = refreshed.and_then(|listing| {
                if listing.returncode != 0 {
                    return Err(RestoreStop {
                        reason: RESTORE_REASON_SNAPSHOT_LIST_FAILED,
                        error_text: listing.error_text,
                    });
                }
                let original =
                    journal_snapshots(snapshots.json.as_ref()).map_err(catalog_reason)?;
                let current = journal_snapshots(listing.json.as_ref()).map_err(catalog_reason)?;
                let present: std::collections::HashSet<_> =
                    current.iter().map(|entry| &entry.lineage_id).collect();
                if original
                    .iter()
                    .any(|entry| entry.time > snapshot.time && !present.contains(&entry.lineage_id))
                {
                    return Err(RESTORE_REASON_SNAPSHOT_LIST_FAILED.into());
                }
                restore.keep_newer(listing.json.as_ref(), &snapshot)
            });
            if let Err(stop) = kept {
                return finish(journal, services.clock, recorder, stop.draft());
            }
        }
        Some(restore)
    } else {
        None
    };
    #[cfg(not(target_os = "ios"))]
    if init_restore
        .as_ref()
        .is_some_and(|restore| !restore.sweep(journal))
    {
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_RESTORE_FAILED.to_owned()),
                    true,
                    false,
                )
                .said(Some(
                    "files the backup doesn't hold couldn't all be removed".into(),
                )),
        );
    }
    // iOS restores through its linked restorer, which reports no dry run, so
    // nothing is swept there: a clean restore during setup just ends it.
    #[cfg(target_os = "ios")]
    if crate::restore_sweep::is_init_restore(journal) {
        crate::restore_sweep::finish_init_restore(journal);
    }
    // After the sweep, which would remove an original put back into a recording
    // that the backup holds without it.
    #[cfg(not(target_os = "ios"))]
    let repository = || {
        let opened = restic(
            services,
            &admitted,
            read_args("cat")
                .into_iter()
                .chain(["config".into()])
                .collect(),
            destination,
            &canonical,
            &backend(destination).ok()?,
            false,
            RESTORE_LIST_TIMEOUT_SECONDS,
            after_copy,
            RESTORE_REASON_RESTORE_FAILED,
        )
        .ok()?;
        let config: Value = serde_json::from_str(&opened.stdout).ok()?;
        (opened.returncode == 0)
            .then(|| config.get("id")?.as_str().map(str::to_owned))
            .flatten()
    };
    #[cfg(not(target_os = "ios"))]
    let backup = solstone_core_retention::brought_back::CopiedBackup {
        began: snapshot.time.timestamp().as_second(),
        listed: listed_ids(snapshots.json.as_ref()),
    };
    #[cfg(not(target_os = "ios"))]
    let untold = match admitted.settle_leftovers(&repository, &backup) {
        Ok(untold) => untold,
        Err(_) => return admission_failed(true),
    };
    #[cfg(target_os = "ios")]
    let untold = None;
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(true);
    }
    #[cfg(not(target_os = "ios"))]
    if init_restore.is_some() {
        restore_sweep::finish_init_restore(journal);
    }
    if set_destination(journal, destination).is_err() {
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_DESTINATION_PUBLISH_FAILED.to_owned()),
                    true,
                    false,
                )
                .said(Some(
                    "config/journal.json: the backup's address wasn't saved".into(),
                )),
        );
    }
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(true);
    }
    if set_recovery_key_confirmed(journal, true).is_err() {
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_RECOVERY_CONFIRMATION_PUBLISH_FAILED.to_owned()),
                    true,
                    false,
                )
                .said(Some(
                    "config/journal.json: the confirmed recovery key wasn't saved".into(),
                )),
        );
    }
    let resumable = get_backup_config(journal)
        .ok()
        .and_then(|config| {
            config
                .get("daily_key")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|key| !key.is_empty());
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(true);
    }
    if services.journal_maintenance.full_scan(journal).is_err() {
        return finish(
            journal,
            services.clock,
            recorder,
            counters
                .into_draft(
                    "error",
                    Some(RESTORE_REASON_FULL_SCAN_FAILED.to_owned()),
                    true,
                    resumable,
                )
                .said(Some("the restored journal's index wasn't rebuilt".into())),
        );
    }
    if admitted.revalidate_for_target().is_err() {
        return admission_failed(true);
    }
    // A journal restored from a backup of it is the same journal: the place
    // that backup came from is this journal's own, for erases that also
    // remove from the backups.
    // Recorded only where the selection is the snapshot's own place: a
    // subtree inside it would name a different place.
    let own_place = crate::restic_tree_path(Path::new(&snapshot.path));
    let restored_at =
        solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Secs);
    if status == "ok"
        && own_place == tree_path
        && let Err(error) =
            crate::erase_paths::record_origin(journal, &snapshot.id, &own_place, &restored_at)
    {
        // Not fatal: backups at that place are then left alone and said to
        // still hold what an erase removes, never claimed reached.
        log::warn!("restore: the backup origin was not recorded: {error}");
    }
    // The installed copy still names the generation the snapshot was using.
    // Replace it before anything opens the history. A missing file is left
    // alone. Malformed content stays byte for byte and degrades an otherwise ok
    // restore (an already-degraded restore keeps its reason). An operational
    // failure can leave stale history usable, so it fails the restore and keeps
    // any mobile restore obligation until retry.
    if matches!(status, "ok" | "degraded") {
        match invalidate_notice_generation(journal, &admitted) {
            Ok(()) => {}
            Err(NoticeRotationError::AdmissionFailed) => return admission_failed(true),
            Err(NoticeRotationError::Malformed(error)) => {
                log::warn!("restore: the notice history generation was not replaced: {error}");
                if status == "ok" {
                    status = "degraded";
                    reason_code = Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND.to_owned());
                }
            }
            Err(NoticeRotationError::Operational(error)) => {
                log::warn!("restore: the notice history generation was not replaced: {error}");
                status = "error";
                reason_code = Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND.to_owned());
            }
        }
    }
    retire_obligation(
        journal,
        &mobile.root,
        &obligation,
        finish(
            journal,
            services.clock,
            recorder,
            RestoreDraft {
                untold,
                ..counters.into_draft(status, reason_code, true, resumable)
            },
        ),
    )
}

#[cfg(test)]
mod tests {
    mod carried;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    mod cooperation;
    mod init_sweep;

    use super::*;
    use crate::engine::{JournalMaintenance, JournalMaintenanceError, NativeRestoreRecorder};
    use crate::hosted_runtime::{HttpError, HttpRequest, HttpResponse, HttpTransport};
    use crate::runner::{ToolOutput, ToolRequest, ToolRunner};
    use crate::test_support::RestoreRecorderSpy;
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, WholeJournalRestoreSource, read_whole_journal_restore,
    };
    use solstone_core_journal_io::whole_journal_restore::{
        begin_target_use, publish_whole_journal_restore, wait_for_target_use_to_end,
    };
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use std::io;
    use std::sync::mpsc;
    use std::thread;

    const SNAPSHOT_ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    struct Script {
        install_history: Option<(std::path::PathBuf, String)>,
        outputs: RefCell<VecDeque<ToolOutput>>,
        calls: RefCell<Vec<Vec<String>>>,
    }

    impl Script {
        fn new(outputs: Vec<ToolOutput>) -> Self {
            Self {
                install_history: None,
                outputs: RefCell::new(outputs.into()),
                calls: RefCell::new(vec![]),
            }
        }
    }

    /// A restore's report of what it would do, asked before and after it.
    /// Scripted restores name no files, so there is nothing to set aside.
    pub(super) fn is_dry_run(request: &ToolRequest<'_>) -> bool {
        request.argv.iter().any(|arg| arg == "--dry-run")
    }

    pub(super) fn empty_report() -> ToolOutput {
        ToolOutput {
            returncode: 0,
            stdout: b"{\"message_type\":\"summary\"}\n".to_vec(),
            stderr: Vec::new(),
        }
    }

    impl ToolRunner for Script {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            if let Some(config) = crate::test_support::snapshot_config(request) {
                return Ok(config);
            }
            if is_dry_run(request) {
                return Ok(empty_report());
            }
            if let Some((path, body)) = &self.install_history
                && request.argv.first().is_some_and(|arg| arg == "restore")
            {
                fs::write(path, body)?;
            }
            self.calls.borrow_mut().push(
                request
                    .argv
                    .iter()
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect(),
            );
            Ok(self
                .outputs
                .borrow_mut()
                .pop_front()
                .expect("script output"))
        }
    }

    struct Http;
    impl HttpTransport for Http {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("whole-journal restore does not use hosted HTTP")
        }
    }

    struct TestClock;
    impl Clock for TestClock {
        fn now_unix(&self) -> i64 {
            50
        }

        fn iso_week(&self) -> u8 {
            1
        }
    }

    struct Maintenance;
    impl JournalMaintenance for Maintenance {
        fn full_scan(&self, _: &Path) -> Result<(), JournalMaintenanceError> {
            Ok(())
        }
    }

    #[allow(dead_code)]
    struct RecordedCall {
        status: String,
        reason: Value,
        files_expected: Value,
        files_restored: Value,
        bytes: Value,
    }

    struct Recorder {
        fail: bool,
        calls: RefCell<Vec<RecordedCall>>,
    }

    impl Recorder {
        fn new() -> Self {
            Self {
                fail: false,
                calls: RefCell::new(vec![]),
            }
        }

        fn failing() -> Self {
            Self {
                fail: true,
                calls: RefCell::new(vec![]),
            }
        }
    }

    impl RestoreRecorder for Recorder {
        fn record(
            &self,
            _: &Path,
            status: &str,
            _: Value,
            reason: Value,
            scope: &str,
            day: Value,
            segments_selected: Value,
            segments_restored: Value,
            files_expected: Value,
            files_restored: Value,
            bytes_expected: Value,
            bytes_restored: Value,
        ) -> Result<(), solstone_core_backup::BackupError> {
            assert_eq!(scope, "journal");
            assert_eq!(day, Value::Null);
            assert_eq!(segments_selected, json!(0));
            assert_eq!(segments_restored, json!(0));
            self.calls.borrow_mut().push(RecordedCall {
                status: status.to_owned(),
                reason,
                files_expected,
                files_restored,
                bytes: json!([bytes_expected, bytes_restored]),
            });
            if self.fail {
                Err(solstone_core_backup::BackupError::InvalidRestoreStatus)
            } else {
                Ok(())
            }
        }
    }

    fn output(returncode: i32, stdout: &str) -> ToolOutput {
        ToolOutput {
            returncode,
            stdout: stdout.as_bytes().to_vec(),
            stderr: vec![],
        }
    }

    fn catalog() -> String {
        format!(
            "[{{\"id\":\"{SNAPSHOT_ID}\",\"time\":\"2026-01-01T00:00:00.000000000+00:00\",\"paths\":[\"/journal\"]}}]"
        )
    }

    /// Output captured from the pinned restic 0.19.0. The journal held two
    /// regular files, one of them in a subdirectory, and one symlink. It was
    /// backed up, restored into an empty target (`RESTORE`), then restored into
    /// that same target again (`RESTORE_AGAIN`). The `EMPTY_` pair is the same
    /// sequence for a journal with no entries.
    const CAPTURED_SNAPSHOTS: &str = include_str!("../fixtures/restic-0.19.0/snapshots.json");
    const CAPTURED_SNAPSHOT_ID: &str =
        "987b5fc44af145e44c5b8c0d0bbdf2f86c2f40192e1347be002ab1c9722a9cac";
    const CAPTURED_RESTORE: &str = include_str!("../fixtures/restic-0.19.0/restore.jsonl");
    const CAPTURED_RESTORE_AGAIN: &str =
        include_str!("../fixtures/restic-0.19.0/restore-again.jsonl");
    const CAPTURED_EMPTY_SNAPSHOTS: &str =
        include_str!("../fixtures/restic-0.19.0/empty-snapshots.json");
    const CAPTURED_EMPTY_RESTORE: &str =
        include_str!("../fixtures/restic-0.19.0/empty-restore.jsonl");

    fn destination() -> Destination {
        Destination {
            repository: "repo".into(),
            backend: "s3".into(),
            credentials: json!({"access_key_id":"access","secret_access_key":"secret"})
                .as_object()
                .expect("credentials")
                .clone(),
        }
    }

    fn services<'a>(
        runner: &'a dyn ToolRunner,
        clock: &'a dyn Clock,
        maintenance: &'a dyn JournalMaintenance,
    ) -> BackupServices<'a> {
        static HTTP: Http = Http;
        BackupServices {
            runner,
            http: &HTTP,
            clock,
            restic: Some((Path::new("/fixture/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: maintenance,
        }
    }

    fn restore_with(catalog: &str, summary: &str) -> (RestoreOutcome, RestoreRecorderSpy) {
        let journal = tempfile::tempdir().expect("journal");
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = Script::new(vec![output(0, catalog), output(0, summary), output(0, "")]);
        let clock = TestClock;
        let maintenance = Maintenance;
        let recorder = RestoreRecorderSpy::new();
        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &clock, &maintenance),
            &recorder,
            destination(),
            &key,
        );

        (outcome, recorder)
    }

    fn assert_recorded_counters(
        recorder: &RestoreRecorderSpy,
        status: &str,
        files_expected: Value,
        files_restored: Value,
        bytes_expected: Value,
        bytes_restored: Value,
    ) {
        let calls = recorder.calls();
        assert_eq!(calls.len(), 1);
        let record = &calls[0];
        assert_eq!(record.status, status);
        assert_eq!(record.files_expected, files_expected);
        assert_eq!(record.files_restored, files_restored);
        assert_eq!(record.bytes_expected, bytes_expected);
        assert_eq!(record.bytes_restored, bytes_restored);
    }

    fn selected_file_count(files: u64) -> Option<u64> {
        if cfg!(any(target_os = "linux", target_os = "android")) {
            None
        } else {
            Some(files)
        }
    }

    #[test]
    fn absent_restic_path_returns_existing_unavailable_reason_and_records_once() {
        let journal = tempfile::tempdir().expect("journal");
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = Script::new(vec![]);
        let clock = TestClock;
        let maintenance = Maintenance;
        let recorder = Recorder::new();
        let mut runtime = services(&runner, &clock, &maintenance);
        runtime.restic = None;

        let outcome =
            restore_during_setup(journal.path(), &runtime, &recorder, destination(), &key);

        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTIC_UNAVAILABLE)
        );
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(recorder.calls.borrow().len(), 1);
    }

    #[test]
    fn invalid_key_records_once_without_a_runner_call() {
        let journal = tempfile::tempdir().expect("journal");
        let history = write_notice_history(
            journal.path(),
            r#"{"version":1,"generation":"0123456789abcdef0123456789abcdef","revision":4}"#,
        );
        let before = fs::read(&history).unwrap();
        let runner = Script::new(vec![]);
        let clock = TestClock;
        let maintenance = Maintenance;
        let recorder = Recorder::new();

        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &clock, &maintenance),
            &recorder,
            destination(),
            "not a recovery key",
        );

        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_INVALID_KEY)
        );
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(recorder.calls.borrow().len(), 1);
        assert_eq!(fs::read(&history).unwrap(), before);
    }

    fn finished_restore_with_history(
        journal: &std::path::Path,
        summary: &str,
        install_history: Option<(std::path::PathBuf, String)>,
    ) -> RestoreOutcome {
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let mut runner = Script::new(vec![
            output(0, CAPTURED_SNAPSHOTS),
            output(0, summary),
            output(0, ""),
        ]);
        runner.install_history = install_history;
        let clock = TestClock;
        let maintenance = Maintenance;
        restore_during_setup(
            journal,
            &services(&runner, &clock, &maintenance),
            &Recorder::new(),
            destination(),
            &key,
        )
    }

    fn finished_restore(journal: &std::path::Path, summary: &str) -> RestoreOutcome {
        finished_restore_with_history(journal, summary, None)
    }

    fn write_notice_history(journal: &std::path::Path, body: &str) -> std::path::PathBuf {
        let path = journal.join("health/notifications.json");
        fs::create_dir_all(path.parent().expect("health")).unwrap();
        fs::write(&path, body).unwrap();
        path
    }

    fn history_with_sentinel(generation: &str) -> String {
        json!({
            "version": 1, "generation": generation, "revision": 4,
            "changes_floor": 4, "changes": [], "items": [],
            "episodes": {"disk_low:journal": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
            "kept": true, "nested": {"generation": generation},
            "pending": [{"generation": generation, "id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "hashes": [], "starts": 0, "recorded": false, "due": "2026-08-16T00:00:00Z"}]
        })
        .to_string()
        .replace("generation", r"gener\u0061tion")
    }

    fn assert_only_top_generation_replaced(before: &[u8], after: &[u8], old: &str) {
        let mut expected: Value = serde_json::from_slice(before).unwrap();
        let actual: Value = serde_json::from_slice(after).unwrap();
        let replaced = actual["generation"].as_str().unwrap();
        assert_eq!(expected["generation"], old);
        assert_ne!(replaced, old);
        assert_eq!(replaced.len(), 32);
        assert!(
            replaced
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        );
        expected["generation"] = actual["generation"].clone();
        assert_eq!(actual, expected);
    }

    fn assert_owner_only(path: &std::path::Path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        #[cfg(not(unix))]
        {
            let _ = fs::metadata(path).unwrap();
        }
    }

    #[test]
    fn a_finished_restore_replaces_only_the_top_level_generation() {
        let previous = "a".repeat(32);
        let generation = "0123456789abcdef0123456789abcdef";
        let journal = tempfile::tempdir().expect("journal");
        let history = write_notice_history(journal.path(), &history_with_sentinel(&previous));
        let installed = history_with_sentinel(generation);
        let outcome = finished_restore_with_history(
            journal.path(),
            CAPTURED_RESTORE,
            Some((history.clone(), installed.clone())),
        );
        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        let after = fs::read(&history).unwrap();
        assert_only_top_generation_replaced(installed.as_bytes(), &after, generation);
        let parsed: Value = serde_json::from_slice(&after).unwrap();
        assert_ne!(parsed["generation"].as_str().unwrap(), previous);
        assert_owner_only(&history);
    }

    #[test]
    fn a_restore_without_a_usable_notice_generation_is_not_a_plain_success() {
        let journal = tempfile::tempdir().expect("journal");
        let outcome = finished_restore(journal.path(), CAPTURED_RESTORE);
        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert!(!journal.path().join("health/notifications.json").exists());

        for (label, body) in [
            ("empty", b"".as_slice()),
            ("invalid utf-8", b"\xff\xfe{not utf8"),
            ("non-object array", b"[]"),
            ("non-string generation", br#"{"version":1,"generation":1}"#),
            ("empty generation", br#"{"version":1,"generation":""}"#),
            ("invalid json", b"not json"),
            ("missing generation", br#"{"version":1}"#),
        ] {
            let journal = tempfile::tempdir().expect("journal");
            let history = journal.path().join("health/notifications.json");
            fs::create_dir_all(history.parent().expect("health")).unwrap();
            fs::write(&history, body).unwrap();
            let outcome = finished_restore(journal.path(), CAPTURED_RESTORE);
            assert_eq!(outcome.status, "degraded", "{label}");
            assert_eq!(
                outcome.reason_code.as_deref(),
                Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND),
                "{label}"
            );
            assert_eq!(fs::read(&history).unwrap(), body, "{label}");
        }
    }

    #[test]
    fn a_degraded_restore_replaces_only_the_top_level_generation() {
        let missing_summary = r#"[{"message_type":"summary","total_files":12.0,"files_restored":2,"total_bytes":9,"bytes_restored":8}]"#;
        let previous = "c".repeat(32);
        let generation = "fedcba9876543210fedcba9876543210";
        let journal = tempfile::tempdir().expect("journal");
        let history = write_notice_history(journal.path(), &history_with_sentinel(&previous));
        let installed = history_with_sentinel(generation);
        let outcome = finished_restore_with_history(
            journal.path(),
            missing_summary,
            Some((history.clone(), installed.clone())),
        );
        assert_eq!(outcome.status, "degraded");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING)
        );
        assert_only_top_generation_replaced(
            installed.as_bytes(),
            &fs::read(&history).unwrap(),
            generation,
        );
        assert_owner_only(&history);

        // An already-degraded restore keeps its original reason on malformed
        // history and preserves the unreadable bytes.
        let malformed_journal = tempfile::tempdir().expect("journal");
        let malformed = write_notice_history(malformed_journal.path(), "{not json");
        let before = fs::read(&malformed).unwrap();
        let outcome = finished_restore(malformed_journal.path(), missing_summary);
        assert_eq!(outcome.status, "degraded");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING)
        );
        assert_eq!(fs::read(&malformed).unwrap(), before);

        // An operational failure escalates even an already-degraded restore to
        // error so stale usable history is not released behind a degraded pass.
        let blocked_journal = tempfile::tempdir().expect("journal");
        fs::create_dir_all(blocked_journal.path().join("health/notifications.json")).unwrap();
        let outcome = finished_restore(blocked_journal.path(), missing_summary);
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND)
        );
        assert!(
            blocked_journal
                .path()
                .join("health/notifications.json")
                .is_dir()
        );
    }

    #[test]
    fn a_restore_that_cannot_replace_notice_history_is_not_a_plain_success() {
        let journal = tempfile::tempdir().expect("journal");
        fs::create_dir_all(journal.path().join("health/notifications.json")).unwrap();
        let outcome = finished_restore(journal.path(), CAPTURED_RESTORE);
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND)
        );
        assert!(journal.path().join("health/notifications.json").is_dir());
    }

    #[test]
    fn a_lost_admission_refuses_notice_rotation_without_rewriting() {
        let journal = tempfile::tempdir().expect("journal");
        let generation = "0123456789abcdef0123456789abcdef";
        let history = write_notice_history(journal.path(), &history_with_sentinel(generation));
        let before = fs::read(&history).unwrap();
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(journal.path()).unwrap());
        let admitted =
            crate::destination_admission::AdmittedDestination::admit_bound(root).expect("admitted");
        let result = crate::destination_admission::with_forced_admission_failure(|| {
            invalidate_notice_generation(journal.path(), &admitted)
        });
        assert!(matches!(result, Err(NoticeRotationError::AdmissionFailed)));
        assert_eq!(fs::read(&history).unwrap(), before);
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn a_lost_admission_during_full_scan_does_not_rewrite_notice_history() {
        struct LateObligation;
        impl JournalMaintenance for LateObligation {
            fn full_scan(&self, journal: &Path) -> Result<(), JournalMaintenanceError> {
                let intents = journal.join("health/offload/restore-intents");
                fs::create_dir_all(&intents).unwrap();
                fs::write(intents.join("late.json"), b"{}").unwrap();
                Ok(())
            }
        }
        let journal = tempfile::tempdir().expect("journal");
        let generation = "0123456789abcdef0123456789abcdef";
        let history = write_notice_history(journal.path(), &history_with_sentinel(generation));
        let before = fs::read(&history).unwrap();
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = Script::new(vec![
            output(0, CAPTURED_SNAPSHOTS),
            output(0, CAPTURED_RESTORE),
            output(0, ""),
        ]);
        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &TestClock, &LateObligation),
            &Recorder::new(),
            destination(),
            &key,
        );
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(fs::read(&history).unwrap(), before);
        assert!(
            !journal
                .path()
                .join(crate::erase_paths::ORIGINS_FILE)
                .exists()
        );
        assert!(
            !journal
                .path()
                .join("health/notifications.lock.lock")
                .exists()
        );
    }

    /// The real maintenance, not a stub: an old import that's damaged is left
    /// alone and doesn't stop a restore from finishing. The stand-in reports
    /// nothing to remove, so the import outlasts the sweep.
    #[test]
    fn a_damaged_old_import_doesnt_stop_a_restore() {
        let journal = tempfile::tempdir().expect("journal");
        let bundle = journal.path().join("imports/body-torn");
        fs::create_dir_all(bundle.join("normalized")).unwrap();
        fs::write(bundle.join("body-bundle.json"), b"{not json").unwrap();
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = crate::test_support::ArgvResticFixture::new(
            CAPTURED_SNAPSHOTS,
            output(0, CAPTURED_RESTORE),
            output(0, ""),
        );
        let clock = TestClock;
        let maintenance = crate::engine::NativeJournalMaintenance;
        let recorder = RestoreRecorderSpy::new();

        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &clock, &maintenance),
            &recorder,
            destination(),
            &key,
        );

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert!(bundle.join("body-bundle.json").is_file());
    }

    #[test]
    #[cfg(not(target_os = "ios"))]
    fn custody_refuses_to_replace_a_key_before_restore_and_abandon() {
        // Carrying on a recorded restore doesn't ask setup's marker, so the
        // restore has to refuse this itself.
        for (bound, recorded) in [(false, false), (false, true), (true, false), (true, true)] {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path();
            let stored = solstone_core_backup::generate_and_store_keys(journal).unwrap();
            solstone_core_backup::set_recovery_key_confirmed(journal, true).unwrap();
            solstone_core_backup::clear_backup_config(journal).unwrap();
            if bound {
                let live = journal.join("pds/live");
                fs::create_dir_all(&live).unwrap();
                fs::write(
                    live.join("control.json"),
                    br#"{"recovery":"did:key:synthetic"}"#,
                )
                .unwrap();
            }
            if recorded {
                publish_byo(journal, SNAPSHOT_ID, "/journal");
            }
            let runner = Script::new(vec![]);
            let key = solstone_core_backup::generate_recovery_key().unwrap();
            let outcome = mobile_with(
                journal,
                &runner,
                &Recorder::new(),
                &Maintenance,
                if bound { &stored.recovery_key } else { &key },
                SNAPSHOT_ID,
                "/journal",
                &mut || panic!("a refused restore pauses nothing"),
            );
            assert_eq!(
                outcome.reason_code.as_deref(),
                Some(RESTORE_REASON_JOURNAL_ALREADY_SET_UP),
                "bound={bound} recorded={recorded}"
            );
            assert!(runner.calls.borrow().is_empty());
            assert!(restore_sweep::mark_init_restore(journal).is_err());
            assert!(restore_sweep::abandon_init_restore(journal).is_err());
            let state = get_backup_config(journal).unwrap();
            assert_eq!(state["recovery_key"], stored.recovery_key);
            assert_eq!(state["confirmed_recovery_key"], true);
        }
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn custody_checks_snapshot_before_overlay_even_with_matching_local_settings() {
        struct Snapshot(Value);
        impl ToolRunner for Snapshot {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                match request.argv[0].to_str().unwrap() {
                    "snapshots" => Ok(output(0, &catalog())),
                    "dump" => Ok(output(0, &self.0.to_string())),
                    _ => panic!("unexpected copy"),
                }
            }
        }
        let retired = solstone_core_backup::generate_recovery_key().unwrap();
        for bound in [true, false] {
            for (value, reason) in [
                (Value::Null, "restore_key_missing"),
                (json!("bad"), "restore_key_invalid"),
                (json!(retired), "restore_retired_key"),
            ] {
                let root = tempfile::tempdir().unwrap();
                let local = solstone_core_backup::generate_and_store_keys(root.path()).unwrap();
                let path = root.path().join("config/journal.json");
                let before = fs::read(&path).unwrap();
                let runner =
                    Snapshot(json!({"backup":{"recovery_key":value,"pds_recovery_bound":bound}}));
                let outcome = mobile_with(
                    root.path(),
                    &runner,
                    &Recorder::new(),
                    &Maintenance,
                    &local.recovery_key,
                    SNAPSHOT_ID,
                    "/journal",
                    &mut || Ok(()),
                );
                assert_eq!(outcome.reason_code.as_deref(), Some(reason));
                assert_eq!(fs::read(path).unwrap(), before);
            }
        }
    }

    #[test]
    fn custody_refuses_a_snapshot_with_no_key_and_never_inserts_the_input() {
        let root = tempfile::tempdir().unwrap();
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        struct Missing(i32);
        impl ToolRunner for Missing {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                match request.argv[0].to_str().unwrap() {
                    "snapshots" => Ok(output(0, &catalog())),
                    "dump" => Ok(output(self.0, r#"{"backup":{}}"#)),
                    "unlock" => Ok(output(0, "")),
                    "restore" if is_dry_run(request) => Ok(empty_report()),
                    _ => panic!("restore reached copy without a key"),
                }
            }
        }
        for (code, reason) in [
            (0, "restore_key_missing"),
            (1, "restore_settings_unavailable"),
            (11, "locked"),
            (124, "timeout"),
        ] {
            let runner = Missing(code);
            let result = restore_during_setup(
                root.path(),
                &services(&runner, &TestClock, &Maintenance),
                &Recorder::new(),
                destination(),
                &key,
            );
            assert_eq!(result.status, "error");
            assert_eq!(result.reason_code.as_deref(), Some(reason));
            assert!(get_backup_config(root.path()).unwrap()["recovery_key"].is_null());
        }
    }

    #[test]
    fn selects_full_snapshot_id_and_counts_only_regular_files() {
        let journal = tempfile::tempdir().expect("journal");
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = crate::test_support::ArgvResticFixture::new(
            CAPTURED_SNAPSHOTS,
            output(0, CAPTURED_RESTORE),
            output(0, ""),
        );
        let clock = TestClock;
        let maintenance = Maintenance;
        let recorder = RestoreRecorderSpy::new();

        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &clock, &maintenance),
            &recorder,
            destination(),
            &key,
        );

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.files_expected, selected_file_count(2));
        assert_eq!(outcome.files_restored, selected_file_count(2));
        assert_eq!(outcome.bytes_expected, Some(11));
        assert_eq!(outcome.bytes_restored, Some(11));
        assert_eq!(
            runner.calls()[0],
            vec!["snapshots".to_owned(), "--json".to_owned()]
        );
        assert_eq!(
            runner.calls()[1][..2],
            [
                "restore".to_owned(),
                format!("{CAPTURED_SNAPSHOT_ID}:/tmp/journal")
            ]
        );
        for pattern in RESTORE_KEEPS_LOCAL {
            assert!(
                runner.calls()[1]
                    .windows(2)
                    .any(|pair| pair == ["--exclude", pattern]),
                "restore keeps {pattern} local"
            );
        }
        assert_recorded_counters(
            &recorder,
            "ok",
            json!(selected_file_count(2)),
            json!(selected_file_count(2)),
            json!(11),
            json!(11),
        );
        assert!(runner.refusals().is_empty());
    }

    #[test]
    fn snapshot_binding_cannot_replace_the_active_binding_on_success_or_failure() {
        struct BindingRestore<'a> {
            script: Script,
            journal: &'a Path,
        }
        impl ToolRunner for BindingRestore<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if let Some(config) = crate::test_support::snapshot_config(request) {
                    return Ok(config);
                }
                if request.argv.first().is_some_and(|arg| arg == "restore") && !is_dry_run(request)
                {
                    let mut retired = solstone_core_backup::load_hosted_binding(self.journal)
                        .expect("active binding");
                    retired.broker_token = "retired-token-from-snapshot".into();
                    solstone_core_backup::save_hosted_binding(self.journal, &retired)
                        .expect("snapshot binding");
                }
                self.script.run(request)
            }
        }
        for (restore_exit, initial_excluded) in [(0, true), (1, true), (0, false), (1, false)] {
            let journal = tempfile::tempdir().expect("journal");
            let key = solstone_core_backup::generate_recovery_key().unwrap();
            let active = solstone_core_backup::HostedBinding {
                broker_endpoint: "https://services.example".into(),
                account_id: "owner".into(),
                instance_id: "instance".into(),
                bucket: "bucket".into(),
                prefix: "owner/instance/".into(),
                broker_token: "fresh-consent-token".into(),
            };
            solstone_core_backup::save_hosted_binding_with_isolation(
                journal.path(),
                &active,
                initial_excluded,
            )
            .unwrap();
            let runner = BindingRestore {
                script: Script::new(vec![
                    output(0, CAPTURED_SNAPSHOTS),
                    output(restore_exit, CAPTURED_RESTORE),
                    output(0, ""),
                ]),
                journal: journal.path(),
            };
            let outcome = restore_during_setup(
                journal.path(),
                &services(&runner, &TestClock, &Maintenance),
                &RestoreRecorderSpy::new(),
                destination(),
                &key,
            );
            assert_eq!(
                outcome.status,
                if restore_exit == 0 { "ok" } else { "error" }
            );
            let stored = solstone_core_backup::load_hosted_binding_stored(journal.path()).unwrap();
            assert_eq!(stored.binding, active);
            assert_eq!(stored.excluded_from_backup, initial_excluded);
            let raw: Value = serde_json::from_slice(
                &std::fs::read(journal.path().join("backup/hosted/binding.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(
                raw.get("excluded_from_backup").is_some(),
                initial_excluded,
                "non-promoted restore must preserve absent excluded_from_backup on legacy bindings"
            );
        }
    }

    #[test]
    fn restoring_over_matching_files_counts_only_files_written() {
        let (outcome, recorder) = restore_with(CAPTURED_SNAPSHOTS, CAPTURED_RESTORE_AGAIN);

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert_eq!(outcome.files_expected, selected_file_count(0));
        assert_eq!(outcome.files_restored, selected_file_count(0));
        assert_eq!(outcome.bytes_expected, Some(0));
        assert_eq!(outcome.bytes_restored, Some(0));
        assert_recorded_counters(
            &recorder,
            "ok",
            json!(selected_file_count(0)),
            json!(selected_file_count(0)),
            json!(0),
            json!(0),
        );
    }

    #[test]
    fn snapshot_without_a_summary_reports_file_counts_as_unknown() {
        let (outcome, recorder) = restore_with(&catalog(), CAPTURED_RESTORE);

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert_eq!(outcome.files_expected, None);
        assert_eq!(outcome.files_restored, None);
        assert_eq!(outcome.bytes_expected, Some(11));
        assert_eq!(outcome.bytes_restored, Some(11));
        assert_recorded_counters(
            &recorder,
            "ok",
            Value::Null,
            Value::Null,
            json!(11),
            json!(11),
        );
    }

    #[test]
    fn restore_summary_short_of_the_snapshot_files_reports_file_counts_as_unknown() {
        let (outcome, recorder) = restore_with(
            CAPTURED_SNAPSHOTS,
            r#"[{"message_type":"summary","total_files":1,"files_restored":1,"total_bytes":5,"bytes_restored":5}]"#,
        );

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.files_expected, None);
        assert_eq!(outcome.files_restored, None);
        assert_eq!(outcome.bytes_expected, Some(5));
        assert_eq!(outcome.bytes_restored, Some(5));
        assert_recorded_counters(
            &recorder,
            "ok",
            Value::Null,
            Value::Null,
            json!(5),
            json!(5),
        );
    }

    #[test]
    fn summary_omits_all_zero_counters() {
        let (outcome, recorder) = restore_with(CAPTURED_EMPTY_SNAPSHOTS, CAPTURED_EMPTY_RESTORE);

        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert_eq!(outcome.files_expected, selected_file_count(0));
        assert_eq!(outcome.files_restored, selected_file_count(0));
        assert_eq!(outcome.bytes_expected, Some(0));
        assert_eq!(outcome.bytes_restored, Some(0));
        assert_recorded_counters(
            &recorder,
            "ok",
            json!(selected_file_count(0)),
            json!(selected_file_count(0)),
            json!(0),
            json!(0),
        );
    }

    #[test]
    fn malformed_summary_counter_discards_all_summary_counters() {
        let (outcome, recorder) = restore_with(
            CAPTURED_SNAPSHOTS,
            r#"[{"message_type":"summary","total_files":12.0,"files_restored":2,"total_bytes":9,"bytes_restored":8}]"#,
        );

        assert_eq!(outcome.status, "degraded");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING)
        );
        assert!(outcome.integrity_ok);
        assert_eq!(outcome.files_expected, None);
        assert_eq!(outcome.files_restored, None);
        assert_eq!(outcome.bytes_expected, None);
        assert_eq!(outcome.bytes_restored, None);
        assert_recorded_counters(
            &recorder,
            "degraded",
            Value::Null,
            Value::Null,
            Value::Null,
            Value::Null,
        );
    }

    #[test]
    fn absent_or_non_summary_output_is_degraded_with_null_counters() {
        for output in ["[]", r#"{"message_type":"status"}"#] {
            let (outcome, recorder) = restore_with(CAPTURED_SNAPSHOTS, output);

            assert_eq!(outcome.status, "degraded");
            assert_eq!(
                outcome.reason_code.as_deref(),
                Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING)
            );
            assert_eq!(outcome.files_expected, None);
            assert_eq!(outcome.files_restored, None);
            assert_eq!(outcome.bytes_expected, None);
            assert_eq!(outcome.bytes_restored, None);
            assert_recorded_counters(
                &recorder,
                "degraded",
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            );
        }
    }

    #[test]
    fn failure_replaces_a_prior_successful_last_restore_without_stale_fields() {
        let journal = tempfile::tempdir().expect("journal");
        solstone_core_backup::record_restore_result(
            journal.path(),
            "ok",
            json!(1),
            Value::Null,
            "journal",
            Value::Null,
            json!(0),
            json!(0),
            json!(7),
            json!(7),
            json!(99),
            json!(99),
            0,
            None,
        )
        .expect("prior result");
        let runner = Script::new(vec![]);
        let clock = TestClock;
        let maintenance = Maintenance;
        let recorder = NativeRestoreRecorder;

        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &clock, &maintenance),
            &recorder,
            destination(),
            "invalid",
        );

        assert_eq!(outcome.status, "error");
        let last = solstone_core_backup::get_backup_config(journal.path()).expect("config");
        let last = &last["last_restore"];
        assert_eq!(last["status"], "error");
        assert_eq!(last["reason"], RESTORE_REASON_INVALID_KEY);
        assert_eq!(last["scope"], "journal");
        assert_eq!(last["day"], Value::Null);
        assert_eq!(last["segments_selected"], 0);
        assert_eq!(last["segments_restored"], 0);
        assert_eq!(last["files_expected"], Value::Null);
        assert_eq!(last["files_restored"], Value::Null);
        assert_eq!(last["bytes_expected"], Value::Null);
        assert_eq!(last["bytes_restored"], Value::Null);
    }

    #[test]
    fn recording_failure_is_a_single_attempt_and_preserves_the_runtime_outcome() {
        let clock = TestClock;
        let recorder = Recorder::failing();
        let outcome = publish_restore_outcome(
            Path::new("/journal"),
            &clock,
            &recorder,
            RestoreDraft {
                status: "degraded".into(),
                reason_code: Some(RESTORE_REASON_INTEGRITY_UNVERIFIED.into()),
                integrity_ok: false,
                resumable: true,
                files_expected: Some(3),
                files_restored: Some(2),
                bytes_expected: Some(9),
                bytes_restored: Some(8),
                error_text: None,
                untold: None,
            },
        );

        assert_eq!(recorder.calls.borrow().len(), 1);
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_INTEGRITY_UNVERIFIED)
        );
        assert_eq!(
            outcome.recording_failure.as_deref(),
            Some(RESTORE_REASON_RESTORE_RECORD_FAILED)
        );
        assert_eq!(outcome.bytes_restored, Some(8));
    }

    #[test]
    fn what_a_restore_could_not_tell_is_kept_with_its_result() {
        let journal = tempfile::tempdir().expect("journal");
        let untold = |files| {
            Some(FilesUntold {
                files,
                why: "20260101: 3 (no record says)".into(),
            })
        };
        for (untold, kept) in [(untold(3), json!(3)), (None, Value::Null)] {
            let outcome = publish_restore_outcome(
                journal.path(),
                &TestClock,
                &NativeRestoreRecorder,
                RestoreDraft {
                    status: "ok".into(),
                    reason_code: None,
                    integrity_ok: true,
                    resumable: false,
                    files_expected: Some(3),
                    files_restored: Some(3),
                    bytes_expected: Some(9),
                    bytes_restored: Some(9),
                    error_text: None,
                    untold: untold.clone(),
                },
            );
            assert_eq!((&*outcome.status, outcome.untold), ("ok", untold));
            let backup = solstone_core_backup::get_backup_config(journal.path()).expect("config");
            // The next restore's result takes its place.
            assert_eq!(backup["last_restore"]["files_untold"]["files"], kept);
        }
    }

    #[test]
    fn recording_failure_reclassifies_an_otherwise_successful_restore() {
        let clock = TestClock;
        let recorder = Recorder::failing();
        let outcome = publish_restore_outcome(
            Path::new("/journal"),
            &clock,
            &recorder,
            RestoreDraft {
                status: "ok".into(),
                reason_code: None,
                integrity_ok: true,
                resumable: true,
                files_expected: Some(3),
                files_restored: Some(3),
                bytes_expected: Some(9),
                bytes_restored: Some(9),
                error_text: None,
                untold: None,
            },
        );

        assert_eq!(recorder.calls.borrow().len(), 1);
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_RECORD_FAILED)
        );
        assert_eq!(
            outcome.recording_failure.as_deref(),
            Some(RESTORE_REASON_RESTORE_RECORD_FAILED)
        );
        assert_eq!(outcome.files_restored, Some(3));
    }

    #[test]
    fn a_restore_fails_closed_when_destination_admission_fails() {
        let journal = tempfile::tempdir().expect("journal");
        let runner = Script::new(vec![]);
        let clock = TestClock;
        let maintenance = Maintenance;
        let services = services(&runner, &clock, &maintenance);
        let recorder = Recorder::new();

        let outcome = crate::destination_admission::with_forced_admission_failure(|| {
            restore_during_setup(journal.path(), &services, &recorder, destination(), "daily")
        });

        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(outcome.recording_failure, None);
        assert_eq!(recorder.calls.borrow().len(), 0);
        assert_eq!(runner.calls.borrow().len(), 0);
    }

    const RESTORE_SUMMARY: &str = r#"[{"message_type":"summary","total_files":1,"files_restored":1,"total_bytes":4,"bytes_restored":4}]"#;
    const NEWER_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn obligation_path(journal: &Path) -> std::path::PathBuf {
        journal.join("health/whole-journal-restore.json")
    }

    fn publish_byo(journal: &Path, snapshot: &str, subtree: &str) {
        publish_whole_journal_restore(
            journal,
            &WholeJournalRestoreSource::Byo {
                repository: "repo".into(),
                backend: "s3".into(),
            },
            snapshot,
            subtree,
        )
        .expect("obligation");
    }

    fn two_snapshot_catalog() -> String {
        format!(
            "[{{\"id\":\"{SNAPSHOT_ID}\",\"time\":\"2026-01-01T00:00:00.000000000+00:00\",\"paths\":[\"/journal\"]}},{{\"id\":\"{NEWER_ID}\",\"time\":\"2026-06-01T00:00:00.000000000+00:00\",\"paths\":[\"/newest\"]}}]"
        )
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn custody_selected_history_uses_latest_binding_and_never_copies_retired_settings() {
        const RETAGGED: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        const LATER: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        struct History {
            listing: String,
            selected: Value,
            latest: Value,
            interrupt: bool,
            fail_check: bool,
        }
        impl ToolRunner for History {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                let argv = &request.argv;
                match argv[0].to_str().unwrap() {
                    "snapshots" => Ok(output(0, &self.listing)),
                    "dump" => {
                        let cfg = if argv[1] == SNAPSHOT_ID {
                            &self.selected
                        } else {
                            if argv[1] == LATER {
                                return Ok(output(0,&json!({"backup":{"recovery_key":self.latest["backup"]["recovery_key"]}}).to_string()));
                            }
                            assert!(argv[1] == NEWER_ID || argv[1] == RETAGGED);
                            &self.latest
                        };
                        Ok(output(0, &cfg.to_string()))
                    }
                    "restore" => {
                        assert!(argv.windows(2).any(
                            |pair| pair[0] == "--exclude" && pair[1] == "/config/journal.json"
                        ));
                        let target = Path::new(
                            &argv[argv.iter().position(|arg| arg == "--target").unwrap() + 1],
                        );
                        if let Ok(bytes) = fs::read(target.join("config/journal.json")) {
                            assert_eq!(
                                serde_json::from_slice::<Value>(&bytes).unwrap()["backup"]["pds_recovery_bound"],
                                true
                            );
                        }
                        Ok(output(if self.interrupt { 1 } else { 0 }, RESTORE_SUMMARY))
                    }
                    "check" if self.fail_check => {
                        Err(io::Error::other("interrupted after install"))
                    }
                    "check" => Ok(output(0, "")),
                    _ => panic!("unexpected operation"),
                }
            }
        }
        let current = solstone_core_backup::generate_recovery_key().unwrap();
        let old = solstone_core_backup::generate_recovery_key().unwrap();
        // The bundles that come back can still need it, whichever copy it is.
        let earlier = json!([{"until":5,"secret":solstone_core_backup::bundle_secret(&old)}]);
        for selected in [&current, &old] {
            let mut runner = History {
                listing: two_snapshot_catalog(),
                selected: json!({"label":"old","backup":{"recovery_key":selected}}),
                latest: json!({"label":"new","backup":{"recovery_key":current,"pds_recovery_bound":true,"bundles_recovery_bound":true,"earlier_bundle_secrets":earlier}}),
                interrupt: true,
                fail_check: false,
            };
            let dir = tempfile::tempdir().unwrap();
            let attempt = |runner: &History| {
                restore_mobile_journal(
                    Arc::new(solstone_core_journal_io::JournalRoot::open(dir.path()).unwrap()),
                    &services(runner, &TestClock, &Maintenance),
                    &Recorder::new(),
                    destination(),
                    &current,
                    MobileRestoreIdentity::Byo,
                    MobileSelection {
                        snapshot_id: SNAPSHOT_ID.into(),
                        subtree: "/journal".into(),
                    },
                    false,
                    &mut || Ok(()),
                )
            };
            let valid = runner.latest.clone();
            for (cfg, reason) in [
                (
                    json!({"backup":{"recovery_key":old}}),
                    "restore_retired_key",
                ),
                (
                    json!({"backup":{"recovery_key":"bad"}}),
                    "restore_key_invalid",
                ),
                (json!({}), "restore_key_missing"),
                (
                    json!({"backup":{"recovery_key":current,"pending_key_revocation":{}}}),
                    RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING,
                ),
            ] {
                runner.latest = cfg;
                assert_eq!(attempt(&runner).reason_code.as_deref(), Some(reason));
                assert!(!obligation_path(dir.path()).exists());
            }
            runner.latest = valid;
            runner.listing = two_snapshot_catalog().replace("2026-06", "2026-01");
            assert_eq!(
                attempt(&runner).reason_code.as_deref(),
                Some(RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS)
            );
            if selected == &current {
                // A later attempt is the first to observe a binding.
                runner.listing = catalog();
                assert_eq!(attempt(&runner).status, "error");
                assert!(!dir.path().join("config/journal.json").exists());
            }
            runner.listing = two_snapshot_catalog();
            assert_eq!(attempt(&runner).status, "error");
            assert!(!dir.path().join("config/journal.json").exists());
            assert!(obligation_path(dir.path()).exists());
            runner.interrupt = false;
            runner.listing = catalog();
            assert_eq!(
                attempt(&runner).reason_code.as_deref(),
                Some(RESTORE_REASON_SNAPSHOT_LIST_FAILED)
            );
            assert!(!dir.path().join("config/journal.json").exists());
            // A retention rewrite still names the same authority. A newer
            // journal can subsequently arrive without dropping its binding.
            let mut rows: Vec<Value> = serde_json::from_str(&two_snapshot_catalog()).unwrap();
            rows[1]["id"] = json!(RETAGGED);
            rows[1]["original"] = json!(NEWER_ID);
            runner.listing = serde_json::to_string(&rows).unwrap();
            if selected == &current {
                rows.push(json!({"id":LATER,"time":"2026-07-01T00:00:00Z","paths":["/later"]}));
                runner.listing = serde_json::to_string(&rows).unwrap();
                runner.fail_check = true;
                assert_eq!(attempt(&runner).status, "error");
                assert!(obligation_path(dir.path()).exists());
                assert_eq!(
                    get_backup_config(dir.path()).unwrap()["pds_recovery_bound"],
                    true
                );
                runner.fail_check = false;
            }
            let result = attempt(&runner);
            assert_eq!(result.status, "ok", "{result:?}");
            let cfg: Value =
                serde_json::from_slice(&fs::read(dir.path().join("config/journal.json")).unwrap())
                    .unwrap();
            assert_eq!(cfg["backup"]["pds_recovery_bound"], true);
            assert_eq!(cfg["backup"]["recovery_key"], current);
            assert_eq!(cfg["backup"]["earlier_bundle_secrets"], earlier);
            assert_eq!(cfg["label"], "old");
        }
    }

    #[test]
    fn custody_nested_journal_cannot_supply_settings_on_first_attempt_or_retry() {
        for retry in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path();
            let nested = "/journal/nested";
            if retry {
                publish_byo(journal, SNAPSHOT_ID, nested);
            }
            // The script would return matching credentials for any dump.
            let runner = Script::new(vec![output(0, &catalog())]);
            let result = mobile_with(
                journal,
                &runner,
                &Recorder::new(),
                &Maintenance,
                &solstone_core_backup::generate_recovery_key().unwrap(),
                SNAPSHOT_ID,
                nested,
                &mut || panic!("unexpected drain"),
            );
            assert_eq!(
                result.reason_code.as_deref(),
                Some(RESTORE_REASON_SNAPSHOT_CATALOG_INVALID)
            );
            assert_eq!(obligation_path(journal).exists(), retry);
        }
    }

    #[test]
    fn custody_key_created_during_drain_survives_with_and_without_a_setup_marker() {
        for setup in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path();
            if setup {
                restore_sweep::mark_init_restore(journal).unwrap();
            }
            let key = solstone_core_backup::generate_recovery_key().unwrap();
            let mut local = None;
            // No result is queued for a file copy.
            let runner = Script::new(vec![output(0, &catalog())]);
            let result = mobile_with(
                journal,
                &runner,
                &Recorder::new(),
                &Maintenance,
                &key,
                SNAPSHOT_ID,
                "/journal",
                &mut || {
                    local = Some(
                        solstone_core_backup::generate_and_store_keys(journal)
                            .unwrap()
                            .recovery_key,
                    );
                    Ok(())
                },
            );
            assert_eq!(
                result.reason_code.as_deref(),
                Some(RESTORE_REASON_JOURNAL_ALREADY_SET_UP)
            );
            assert!(result.resume_unchanged);
            assert!(!obligation_path(journal).exists());
            assert!(restore_sweep::abandon_init_restore(journal).is_err());
            assert_eq!(
                get_backup_config(journal).unwrap()["recovery_key"],
                local.unwrap()
            );
        }
    }

    #[test]
    fn custody_stale_setup_marker_cannot_abandon_a_later_local_key() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        restore_sweep::mark_init_restore(journal).unwrap();
        let key = solstone_core_backup::generate_and_store_keys(journal)
            .unwrap()
            .recovery_key;
        let result = mobile_with(
            journal,
            &success_script(&catalog()),
            &Recorder::new(),
            &Maintenance,
            &key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Err("drain failed".into()),
        );
        assert_eq!(
            result.reason_code.as_deref(),
            Some(RESTORE_REASON_JOURNAL_ALREADY_SET_UP)
        );
        assert!(!obligation_path(journal).exists());
        assert!(restore_sweep::abandon_init_restore(journal).is_err());
        publish_byo(journal, SNAPSHOT_ID, "/journal");
        let WholeJournalRestoreReadiness::Pending(mut record) = read_whole_journal_restore(journal)
        else {
            panic!("missing obligation");
        };
        record.snapshot_id = NEWER_ID.to_owned();
        restore_sweep::record_keyless_copy(journal, &record, &key).unwrap();
        assert!(restore_sweep::abandon_init_restore(journal).is_err());
        assert_eq!(get_backup_config(journal).unwrap()["recovery_key"], key);
    }

    #[test]
    fn custody_abandon_tracks_only_the_recorded_keyless_copy_across_retry() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        restore_sweep::mark_init_restore(journal).unwrap();
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        for _ in 0..2 {
            let failed_check = Script::new(vec![
                output(0, &catalog()),
                output(0, RESTORE_SUMMARY),
                output(1, ""),
            ]);
            let result = mobile_with(
                journal,
                &failed_check,
                &Recorder::new(),
                &Maintenance,
                &key,
                SNAPSHOT_ID,
                "/journal",
                &mut || Ok(()),
            );
            assert_eq!(result.status, "error");
            assert_eq!(get_backup_config(journal).unwrap()["recovery_key"], key);
        }
        // Crash immediately after renewing the durable writer, before
        // any other state can be published.
        let WholeJournalRestoreReadiness::Pending(record) = read_whole_journal_restore(journal)
        else {
            panic!("missing obligation");
        };
        solstone_core_journal_io::whole_journal_restore::adopt_whole_journal_restore(
            journal, &record,
        )
        .unwrap();
        restore_sweep::abandon_init_restore(journal).unwrap();
        assert!(!obligation_path(journal).exists());
    }

    #[test]
    fn custody_legacy_obligation_can_resume_but_cannot_grant_key_erasure() {
        let dir = tempfile::tempdir().unwrap();
        let pair = solstone_core_backup::generate_and_store_keys(dir.path()).unwrap();
        publish_byo(dir.path(), SNAPSHOT_ID, "/journal");
        let path = dir
            .path()
            .join(solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE);
        fs::write(&path, b"{}").unwrap();
        restore_sweep::mark_init_restore(dir.path()).unwrap();
        assert!(restore_sweep::abandon_init_restore(dir.path()).is_err());
        assert_eq!(
            get_backup_config(dir.path()).unwrap()["recovery_key"],
            pair.recovery_key
        );
        let result = mobile_with(
            dir.path(),
            &success_script(&catalog()),
            &Recorder::new(),
            &Maintenance,
            &pair.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(result.status, "ok", "{result:?}");
    }

    fn success_script(catalog_body: &str) -> Script {
        Script::new(vec![
            output(0, catalog_body),
            output(0, RESTORE_SUMMARY),
            output(0, ""),
        ])
    }

    fn restore_argv(runner: &Script) -> Option<Vec<String>> {
        runner
            .calls
            .borrow()
            .iter()
            .find(|argv| argv.first().is_some_and(|arg| arg == "restore"))
            .cloned()
    }

    #[allow(clippy::too_many_arguments)]
    fn mobile_with(
        journal: &Path,
        runner: &dyn ToolRunner,
        recorder: &dyn RestoreRecorder,
        maintenance: &dyn JournalMaintenance,
        key: &str,
        snapshot: &str,
        subtree: &str,
        drain: &mut dyn FnMut() -> Result<(), String>,
    ) -> RestoreOutcome {
        let clock = TestClock;
        restore_mobile_journal(
            Arc::new(solstone_core_journal_io::JournalRoot::open(journal).unwrap()),
            &services(runner, &clock, maintenance),
            recorder,
            destination(),
            key,
            MobileRestoreIdentity::Byo,
            MobileSelection {
                snapshot_id: snapshot.into(),
                subtree: subtree.into(),
            },
            false,
            drain,
        )
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn mobile_final_marker_cut_requires_complete_current_obligations() {
        use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks;
        use solstone_core_journal_io::{JournalRoot, activity::ActivityLease};
        for case in 0..3 {
            let journal = tempfile::tempdir().unwrap();
            let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
            let _lease = ActivityLease::try_acquire(root.clone()).unwrap();
            let record = publish_whole_journal_restore(
                journal.path(),
                &WholeJournalRestoreSource::Byo {
                    repository: "fixture".into(),
                    backend: "local".into(),
                },
                SNAPSHOT_ID,
                "/journal",
            )
            .unwrap();
            let stage = journal
                .path()
                .join(".tmp-offload-00000000000000000000000000000001");
            if case == 1 {
                fs::create_dir(&stage).unwrap();
            }
            if case == 2 {
                fs::write(journal.path().join("chronicle"), b"incomplete census").unwrap();
            }
            let outcome = retire_obligation(
                journal.path(),
                &root,
                &record,
                unrecorded_outcome(RestoreDraft {
                    status: "ok".into(),
                    reason_code: None,
                    integrity_ok: true,
                    resumable: true,
                    files_expected: Some(2),
                    files_restored: Some(2),
                    bytes_expected: Some(9),
                    bytes_restored: Some(9),
                    error_text: None,
                    untold: None,
                }),
            );
            assert_eq!(outcome.status == "ok", case == 0, "case={case} {outcome:?}");
            assert_eq!(whole_journal_restore_blocks(journal.path()), case != 0);
            if case != 0 {
                assert_eq!(
                    outcome.reason_code.as_deref(),
                    Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
                );
                assert!(!outcome.resumable);
                assert!(
                    matches!(read_whole_journal_restore(journal.path()), WholeJournalRestoreReadiness::Pending(ref current) if **current == record)
                );
                assert_eq!(outcome.files_restored, Some(2));
                assert_eq!(outcome.bytes_restored, Some(9));
            }
            assert_eq!(stage.exists(), case == 1);
        }
    }

    #[test]
    fn custody_linked_refusal_releases_only_a_fresh_hosted_attempt() {
        use solstone_core_journal_io::whole_journal_restore::write_hosted_restore_access;
        let dir = tempfile::tempdir().unwrap();
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(dir.path()).unwrap());
        let history = dir.path().join("health/hosted-restore.json");
        let key = solstone_core_backup::generate_recovery_key().unwrap();
        let attempt = |id: &str, runner: &Script| {
            restore_hosted_with_confirmation(
                root.clone(),
                &services(runner, &TestClock, &Maintenance),
                &Recorder::new(),
                destination(),
                &key,
                MobileRestoreIdentity::Hosted {
                    account_id: "account".into(),
                    instance_id: "journal".into(),
                    bucket: "bucket".into(),
                    prefix: "prefix/".into(),
                },
                Some(MobileSelection {
                    snapshot_id: id.into(),
                    subtree: if id == NEWER_ID {
                        "/newest"
                    } else {
                        "/journal"
                    }
                    .into(),
                }),
                &mut || {
                    assert!(obligation_path(dir.path()).exists());
                    assert_eq!(fs::read(&history).unwrap(), b"{}");
                    Ok(())
                },
                &|_| write_hosted_restore_access(&root, b"{}").map_err(|e| e.to_string()),
                &|_| {
                    assert_eq!(id, NEWER_ID);
                    Ok((
                        HostedBinding {
                            account_id: "account".into(),
                            instance_id: "journal".into(),
                            bucket: "bucket".into(),
                            prefix: "prefix/".into(),
                            broker_endpoint: "https://example.org".into(),
                            broker_token: "test".into(),
                        },
                        destination(),
                    ))
                },
            )
        };
        let reject = |diagnostic: &str| {
            let value =
                json!({"ios_callable":{"status":2,"monitor_failed":false,"diagnostic":diagnostic}});
            Script::new(vec![
                output(0, &two_snapshot_catalog()),
                output(1, &value.to_string()),
            ])
        };
        let first = attempt(SNAPSHOT_ID, &reject("RESTORE_KEY_MISSING"));
        assert_eq!(first.reason_code.as_deref(), Some("restore_key_missing"));
        assert!(first.resume_unchanged);
        assert!(!obligation_path(dir.path()).exists());
        assert_eq!(fs::read(&history).unwrap(), b"null");
        assert!(!dir.path().join("config/journal.json").exists());

        // A failure that could have changed files keeps the next selection pinned,
        // even if an adopted retry then rejects settings before doing any work.
        assert!(!attempt(NEWER_ID, &reject("IO_FAILED")).resume_unchanged);
        assert!(obligation_path(dir.path()).exists());
        let retry = attempt(NEWER_ID, &reject("RESTORE_KEY_INVALID"));
        assert_eq!(retry.reason_code.as_deref(), Some("restore_key_invalid"));
        assert!(!retry.resume_unchanged);
        assert!(obligation_path(dir.path()).exists());
        assert_eq!(fs::read(&history).unwrap(), b"{}");
        let done = attempt(NEWER_ID, &success_script(&two_snapshot_catalog()));
        assert_eq!(done.status, "ok", "{done:?}");
        assert!(!obligation_path(dir.path()).exists());
        assert!(
            solstone_core_backup::load_hosted_binding_stored(dir.path())
                .expect("promoted hosted writer saved binding.json")
                .excluded_from_backup
        );
    }

    #[test]
    fn nothing_that_needs_the_server_lock_starts_while_a_restore_runs() {
        struct Meanwhile<'a>(Script, &'a dyn Fn());
        impl ToolRunner for Meanwhile<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                (self.1)();
                self.0.run(request)
            }
        }
        let refused = Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED);
        for (copied, status) in [(0, "ok"), (1, "error")] {
            let journal = tempfile::tempdir().unwrap();
            let journal = journal.path();
            // Setup takes a journal without a key, and a key change needs
            // settings to read before it asks for the lock.
            fs::create_dir(journal.join("config")).unwrap();
            fs::write(journal.join("config/journal.json"), br#"{"backup":{}}"#).unwrap();
            let key = solstone_core_backup::generate_recovery_key().unwrap();
            let looks = std::cell::Cell::new(0);
            let meanwhile = || {
                looks.set(looks.get() + 1);
                let idle = Script::new(vec![]);
                let with = services(&idle, &TestClock, &Maintenance);
                let second =
                    restore_during_setup(journal, &with, &Recorder::new(), destination(), &key);
                assert_eq!(second.reason_code.as_deref(), refused);
                let change = crate::rotation::rotate_recovery_key(journal, &with);
                assert_eq!(change.reason_code.as_deref(), Some("journal_busy"));
                assert!(restore_sweep::server_lock(journal).is_err());
                assert!(idle.calls.borrow().is_empty());
            };
            let script = Script::new(vec![
                output(0, &catalog()),
                output(copied, RESTORE_SUMMARY),
                output(0, ""),
            ]);
            let first = restore_during_setup(
                journal,
                &services(&Meanwhile(script, &meanwhile), &TestClock, &Maintenance),
                &Recorder::new(),
                destination(),
                &key,
            );
            assert_eq!(first.status, status, "{first:?}");
            assert!(looks.get() > 1);
            assert!(restore_sweep::server_lock(journal).is_ok());
        }
    }

    #[test]
    fn a_blocked_notice_rewrite_keeps_mobile_restore_pending_until_retry() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let stored = solstone_core_backup::generate_and_store_keys(root).unwrap();
        let history = write_notice_history(root, &history_with_sentinel(&"a".repeat(32)));
        let generation = "b".repeat(32);
        let installed = history_with_sentinel(&generation);
        let restore = || {
            let mut runner = success_script(&catalog());
            runner.install_history = Some((history.clone(), installed.clone()));
            mobile_with(
                root,
                &runner,
                &Recorder::new(),
                &Maintenance,
                &stored.recovery_key,
                SNAPSHOT_ID,
                "/journal",
                &mut || Ok(()),
            )
        };
        // hold_lock appends .lock to the history lock path.
        let obstruction = root.join("health/notifications.lock.lock");
        fs::create_dir(&obstruction).unwrap();
        let blocked = restore();
        assert_eq!(blocked.status, "error");
        assert_eq!(
            blocked.reason_code.as_deref(),
            Some(RESTORE_REASON_NOTICE_HISTORY_NOT_REBOUND)
        );
        assert_eq!(fs::read(&history).unwrap(), installed.as_bytes());
        assert!(obligation_path(root).is_file());
        fs::remove_dir(obstruction).unwrap();
        assert_eq!(restore().status, "ok");
        assert!(!obligation_path(root).exists());
        assert_only_top_generation_replaced(
            installed.as_bytes(),
            &fs::read(&history).unwrap(),
            &generation,
        );
        assert_owner_only(&history);
    }

    #[test]
    fn mobile_restore_publishes_before_copy_and_clears_after_postwork() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        let runner = success_script(&catalog());
        let recorder = Recorder::new();
        let mut published_before_restore = false;
        let mut drain = || {
            published_before_restore = obligation_path(journal.path()).is_file();
            assert!(restore_argv(&runner).is_none());
            Ok(())
        };

        let outcome = mobile_with(
            journal.path(),
            &runner,
            &recorder,
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );

        assert!(published_before_restore);
        assert_eq!(outcome.status, "ok");
        assert_eq!(outcome.reason_code, None);
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
        let argv = restore_argv(&runner).expect("restore");
        assert!(
            argv.iter()
                .any(|arg| arg == &format!("{SNAPSHOT_ID}:/journal"))
        );
        #[cfg(not(target_os = "ios"))]
        assert!(
            argv.windows(2)
                .any(|pair| pair == ["--exclude", "/health/whole-journal-restore.json"])
        );
    }

    #[test]
    fn admitted_use_finishes_before_the_restore_command() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        let runner = success_script(&catalog());
        let recorder = Recorder::new();
        let path = journal.path().to_path_buf();
        let marker = path.join("owner-was-using.txt");
        let (started_tx, started_rx) = mpsc::channel();
        let (published_tx, published_rx) = mpsc::channel();
        let marker_for_owner = marker.clone();
        let owner = thread::spawn(move || {
            let guard = begin_target_use(&path).expect("use");
            started_tx.send(()).expect("started");
            published_rx
                .recv_timeout(Duration::from_secs(5))
                .expect("published");
            fs::write(&marker_for_owner, b"using").expect("marker");
            drop(guard);
        });
        started_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("owner holds the target");
        let mut drain = || {
            assert!(obligation_path(journal.path()).is_file());
            assert!(restore_argv(&runner).is_none());
            published_tx.send(()).expect("release owner");
            wait_for_target_use_to_end(journal.path());
            assert_eq!(fs::read(&marker).expect("marker"), b"using");
            assert!(restore_argv(&runner).is_none());
            Ok(())
        };

        let outcome = mobile_with(
            journal.path(),
            &runner,
            &recorder,
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );

        owner.join().expect("owner");
        assert_eq!(outcome.status, "ok");
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
        assert!(restore_argv(&runner).is_some());
    }

    #[test]
    fn wrong_key_does_not_publish_or_clear_an_obligation() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        let runner = Script::new(vec![]);
        let recorder = Recorder::new();
        let mut drain = || panic!("wrong key must not drain");
        let outcome = mobile_with(
            journal.path(),
            &runner,
            &recorder,
            &Maintenance,
            "not a recovery key",
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_INVALID_KEY)
        );
        assert!(runner.calls.borrow().is_empty());
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));

        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let saved = fs::read(obligation_path(journal.path())).expect("obligation");
        let mut config: serde_json::Value =
            serde_json::from_slice(&fs::read(journal.path().join("config/journal.json")).unwrap())
                .unwrap();
        config["setup"] = json!({"completed_at": 1});
        fs::write(
            journal.path().join("config/journal.json"),
            serde_json::to_vec(&config).unwrap(),
        )
        .unwrap();
        let outcome = mobile_with(
            journal.path(),
            &runner,
            &recorder,
            &Maintenance,
            "not a recovery key",
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_INVALID_KEY)
        );
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(fs::read(obligation_path(journal.path())).unwrap(), saved);
        assert_eq!(
            solstone_core_backup::get_backup_config(journal.path()).unwrap()["daily_key"],
            Value::String(stored.daily_key)
        );
    }

    #[test]
    fn a_restore_with_nothing_recorded_selects_the_latest_snapshot() {
        let journal = tempfile::tempdir().expect("journal");
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = success_script(&two_snapshot_catalog());
        let outcome = restore_during_setup(
            journal.path(),
            &services(&runner, &TestClock, &Maintenance),
            &Recorder::new(),
            destination(),
            &key,
        );
        assert_eq!(outcome.status, "ok");
        let argv = restore_argv(&runner).expect("restore");
        assert!(
            argv.iter()
                .any(|arg| arg.starts_with(&format!("{NEWER_ID}:")))
        );
        assert!(argv.iter().all(|arg| !arg.contains(SNAPSHOT_ID)));
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
    }

    #[test]
    fn mobile_retry_uses_the_recorded_snapshot_instead_of_the_newest() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let runner = success_script(&two_snapshot_catalog());
        let outcome = mobile_with(
            journal.path(),
            &runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(outcome.status, "ok");
        let argv = restore_argv(&runner).expect("restore");
        assert!(
            argv.iter()
                .any(|arg| arg == &format!("{SNAPSHOT_ID}:/journal"))
        );
        assert!(argv.iter().all(|arg| !arg.contains(NEWER_ID)));
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
    }

    #[test]
    fn selection_or_source_mismatch_does_not_clear_or_copy() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let saved = fs::read(obligation_path(journal.path())).unwrap();
        let runner = Script::new(vec![]);
        let recorder = Recorder::new();
        let mut drain = || panic!("mismatch must not drain");
        let mismatched_selection = mobile_with(
            journal.path(),
            &runner,
            &recorder,
            &Maintenance,
            &stored.recovery_key,
            NEWER_ID,
            "/journal",
            &mut drain,
        );
        assert_eq!(
            mismatched_selection.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(mismatched_selection.recording_failure, None);
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(fs::read(obligation_path(journal.path())).unwrap(), saved);

        let other = Destination {
            repository: "other".into(),
            ..destination()
        };
        let mismatched_source = restore_mobile_journal(
            Arc::new(solstone_core_journal_io::JournalRoot::open(journal.path()).unwrap()),
            &services(&runner, &TestClock, &Maintenance),
            &recorder,
            other,
            &stored.recovery_key,
            MobileRestoreIdentity::Byo,
            MobileSelection {
                snapshot_id: SNAPSHOT_ID.into(),
                subtree: "/journal".into(),
            },
            false,
            &mut drain,
        );
        assert_eq!(
            mismatched_source.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(recorder.calls.borrow().len(), 0);
        assert_eq!(fs::read(obligation_path(journal.path())).unwrap(), saved);
    }

    #[test]
    fn unavailable_obligation_refuses_without_rewriting_it() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        fs::create_dir_all(journal.path().join("health")).unwrap();
        fs::write(obligation_path(journal.path()), b"{").unwrap();
        let runner = Script::new(vec![]);
        let mut drain = || panic!("unavailable obligation must not drain");
        let outcome = mobile_with(
            journal.path(),
            &runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(outcome.recording_failure, None);
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(fs::read(obligation_path(journal.path())).unwrap(), b"{");
    }

    #[test]
    fn pretty_obligation_stays_pending_and_is_not_copied() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let parsed: serde_json::Value =
            serde_json::from_slice(&fs::read(obligation_path(journal.path())).unwrap()).unwrap();
        let pretty = serde_json::to_vec_pretty(&parsed).unwrap();
        fs::write(obligation_path(journal.path()), &pretty).unwrap();
        let runner = Script::new(vec![output(0, &catalog())]);
        let outcome = mobile_with(
            journal.path(),
            &runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(outcome.recording_failure, None);
        assert!(restore_argv(&runner).is_none());
        assert_eq!(fs::read(obligation_path(journal.path())).unwrap(), pretty);
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
    }

    #[test]
    fn unreadable_config_does_not_publish_and_an_adopted_retry_does_not_materialize_it() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        let config = journal.path().join("config/journal.json");
        fs::write(&config, b"{").unwrap();
        let runner = Script::new(vec![]);
        let mut drain = || panic!("unreadable first attempt must not drain");
        let first = mobile_with(
            journal.path(),
            &runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut drain,
        );
        assert_eq!(
            first.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
        assert_eq!(fs::read(&config).unwrap(), b"{");

        fs::write(&config, br#"{"backup":{"daily_key":"present"}}"#).unwrap();
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        fs::write(&config, b"{").unwrap();
        let adopted_runner = Script::new(vec![output(0, &catalog()), output(0, RESTORE_SUMMARY)]);
        let adopted = mobile_with(
            journal.path(),
            &adopted_runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(
            adopted.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(adopted.recording_failure, None);
        assert!(restore_argv(&adopted_runner).is_some());
        assert_eq!(fs::read(&config).unwrap(), b"{");
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
    }

    #[test]
    fn drain_failure_and_copy_failure_keep_the_obligation() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        let runner = Script::new(vec![output(0, &catalog())]);
        let drained = mobile_with(
            journal.path(),
            &runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Err("still publishing".into()),
        );
        assert_eq!(
            drained.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert_eq!(drained.recording_failure, None);
        assert!(restore_argv(&runner).is_none());
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));

        let copy_runner = Script::new(vec![output(0, &catalog()), output(1, "")]);
        let copied = mobile_with(
            journal.path(),
            &copy_runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(copied.status, "error");
        assert_eq!(
            copied.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_FAILED)
        );
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
    }

    #[test]
    fn a_stale_attempt_cannot_clear_the_renewed_obligation() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let WholeJournalRestoreReadiness::Pending(original) =
            read_whole_journal_restore(journal.path())
        else {
            panic!("published obligation");
        };
        let copy_runner = Script::new(vec![output(0, &catalog()), output(1, "")]);
        let copied = mobile_with(
            journal.path(),
            &copy_runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(copied.status, "error");
        let WholeJournalRestoreReadiness::Pending(renewed) =
            read_whole_journal_restore(journal.path())
        else {
            panic!("renewed obligation");
        };
        assert_ne!(renewed.attempt, original.attempt);
        assert_eq!(renewed.snapshot_id, original.snapshot_id);
        assert!(
            solstone_core_journal_io::whole_journal_restore::clear_whole_journal_restore(
                journal.path(),
                &original,
            )
            .is_err()
        );
        assert!(
            solstone_core_journal_io::whole_journal_restore::whole_journal_restore_matches(
                journal.path(),
                &renewed,
            )
        );
    }

    #[test]
    fn outcome_failures_do_not_clear_and_degraded_completion_does() {
        let journal = tempfile::tempdir().expect("journal");
        let stored = solstone_core_backup::generate_and_store_keys(journal.path()).expect("keys");
        publish_byo(journal.path(), SNAPSHOT_ID, "/journal");
        let record_runner = success_script(&catalog());
        let recorded = mobile_with(
            journal.path(),
            &record_runner,
            &Recorder::failing(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(recorded.status, "error");
        assert_eq!(
            recorded.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_RECORD_FAILED)
        );
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));

        let degraded_runner =
            Script::new(vec![output(0, &catalog()), output(0, "[]"), output(0, "")]);
        let degraded = mobile_with(
            journal.path(),
            &degraded_runner,
            &Recorder::new(),
            &Maintenance,
            &stored.recovery_key,
            SNAPSHOT_ID,
            "/journal",
            &mut || Ok(()),
        );
        assert_eq!(degraded.status, "degraded");
        assert!(degraded.integrity_ok);
        assert_eq!(
            degraded.reason_code.as_deref(),
            Some(RESTORE_REASON_RESTORE_SUMMARY_MISSING)
        );
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Absent
        ));
    }

    #[cfg(feature = "full-tests")]
    mod pending_rotation {
        use super::*;
        use solstone_core_backup::{PendingExecution, PendingKeyRevocation};
        use std::path::PathBuf;

        fn pending_configuration() -> Vec<u8> {
            let source = tempfile::tempdir().unwrap();
            solstone_core_backup::set_destination(source.path(), &destination()).unwrap();
            let keys = solstone_core_backup::generate_and_store_keys(source.path()).unwrap();
            let backup = get_backup_config(source.path()).unwrap();
            let pending = PendingKeyRevocation {
                original_key_id: "original".into(),
                candidate_binding: solstone_core_backup::candidate_binding(
                    &keys.daily_key,
                    &keys.recovery_key,
                )
                .unwrap(),
                execution: PendingExecution {
                    mode: "byo".into(),
                    repository: destination().repository,
                    backend: destination().backend,
                    credential_binding: solstone_core_backup::credential_binding(
                        &keys.daily_key,
                        &destination().credentials,
                    )
                    .unwrap(),
                },
                setup_fingerprint: solstone_core_backup::backup_setup_fingerprint(&backup, None),
            };
            assert!(
                PendingKeyRevocation::parse(&serde_json::to_value(&pending).unwrap()).is_some()
            );
            let path = source.path().join("config/journal.json");
            let mut config: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            config["backup"]["pending_key_revocation"] = serde_json::to_value(pending).unwrap();
            config["backup"]["confirmed_recovery_key"] = json!(false);
            serde_json::to_vec_pretty(&config).unwrap()
        }

        #[test]
        fn existing_pending_destination_refuses_before_restore_mutation() {
            let original = pending_configuration();
            for pending in [json!(null), json!("unresolved"), json!({"future":true}), serde_json::from_slice::<Value>(&original).unwrap()["backup"]["pending_key_revocation"].clone()] {
                let journal = tempfile::tempdir().unwrap();
                std::fs::create_dir(journal.path().join("config")).unwrap();
                let mut config: Value = serde_json::from_slice(&original).unwrap();
                config["backup"]["pending_key_revocation"] = pending;
                let before = serde_json::to_vec_pretty(&config).unwrap();
                let path = journal.path().join("config/journal.json");
                std::fs::write(&path, &before).unwrap();
                let original_note = journal.path().join("original.txt");
                std::fs::write(&original_note, b"retained original").unwrap();
                let runner = Script::new(vec![]);
                let recorder = RestoreRecorderSpy::new();
                let key = config["backup"]["recovery_key"].as_str().unwrap();
                let outcome = mobile_with(journal.path(), &runner, &recorder, &Maintenance, key, SNAPSHOT_ID, "/journal", &mut || Ok(()));
                assert_eq!(outcome.status, "error");
                assert_eq!(outcome.reason_code.as_deref(), Some(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING));
                assert!(runner.calls.borrow().is_empty());
                assert!(recorder.calls().is_empty());
                assert_eq!(std::fs::read(path).unwrap(), before);
                assert_eq!(std::fs::read(original_note).unwrap(), b"retained original");
            }
        }

        struct ImportPending {
            config: Vec<u8>,
            restore_exit: i32,
            calls: RefCell<Vec<String>>,
        }
        impl ToolRunner for ImportPending {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if let Some(config) = crate::test_support::snapshot_config(request) {
                    return Ok(config);
                }
                if is_dry_run(request) {
                    return Ok(empty_report());
                }
                let args: Vec<String> = request
                    .argv
                    .iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect();
                self.calls.borrow_mut().push(args[0].clone());
                match args[0].as_str() {
                    "snapshots" => Ok(output(0, &catalog())),
                    "restore" => {
                        let target = PathBuf::from(
                            &args[args.iter().position(|arg| arg == "--target").unwrap() + 1],
                        );
                        std::fs::create_dir_all(target.join("config"))?;
                        std::fs::write(target.join("config/journal.json"), &self.config)?;
                        Ok(output(self.restore_exit, CAPTURED_RESTORE))
                    }
                    other => panic!("imported pending transaction must refuse before {other}"),
                }
            }
        }

        #[test]
        fn imported_pending_material_survives_equal_and_different_restore_keys() {
            let imported = pending_configuration();
            let candidate =
                serde_json::from_slice::<Value>(&imported).unwrap()["backup"]["recovery_key"]
                    .as_str()
                    .unwrap()
                    .to_owned();
            for same_key in [false, true] {
                for restore_exit in [0, 1] {
                    let journal = tempfile::tempdir().unwrap();
                    let runner = ImportPending {
                        config: imported.clone(),
                        restore_exit,
                        calls: RefCell::new(vec![]),
                    };
                    let recorder = RestoreRecorderSpy::new();
                    let supplied = if same_key {
                        candidate.clone()
                    } else {
                        solstone_core_backup::generate_recovery_key().unwrap()
                    };
                    let outcome = restore_during_setup(
                        journal.path(),
                        &services(&runner, &TestClock, &Maintenance),
                        &recorder,
                        destination(),
                        &supplied,
                    );
                    assert_eq!(outcome.status, "error");
                    assert_eq!(
                        outcome.reason_code.as_deref(),
                        Some(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)
                    );
                    assert!(!outcome.resumable);
                    assert!(recorder.calls().is_empty());
                    assert_eq!(*runner.calls.borrow(), ["snapshots", "restore"]);
                    let path = journal.path().join("config/journal.json");
                    assert_eq!(std::fs::read(&path).unwrap(), imported);
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn tighten_restored_link_secret_permissions_handles_modes_and_special_entries() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // Absent link/ is a clean no-op.
        tighten_restored_link_secret_permissions(root).unwrap();

        let link = root.join("link");
        std::fs::create_dir_all(link.join("ca")).unwrap();
        let spl2 = link.join("spl2.json");
        let auth = link.join("authorized_clients.json");
        let cert = link.join("ca/cert.pem");
        std::fs::write(&spl2, b"{}").unwrap();
        std::fs::write(&auth, b"[]").unwrap();
        std::fs::write(&cert, b"cert").unwrap();
        std::fs::set_permissions(&spl2, std::fs::Permissions::from_mode(0o4644)).unwrap();
        std::fs::set_permissions(&auth, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&cert, std::fs::Permissions::from_mode(0o644)).unwrap();

        tighten_restored_link_secret_permissions(root).unwrap();
        assert_eq!(std::fs::metadata(&spl2).unwrap().mode() & 0o7777, 0o600);
        assert_eq!(std::fs::metadata(&auth).unwrap().mode() & 0o7777, 0o600);
        assert_eq!(std::fs::metadata(&cert).unwrap().mode() & 0o7777, 0o644);

        // Symlinked spl2.json is skipped without touching its target.
        let outside = root.join("outside.json");
        std::fs::write(&outside, b"{}").unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::remove_file(&spl2).unwrap();
        symlink(&outside, &spl2).unwrap();
        tighten_restored_link_secret_permissions(root).unwrap();
        assert_eq!(std::fs::metadata(&outside).unwrap().mode() & 0o7777, 0o644);

        // FIFO at spl2.json is skipped without blocking.
        std::fs::remove_file(&spl2).unwrap();
        nix::unistd::mkfifo(&spl2, nix::sys::stat::Mode::from_bits_truncate(0o644)).unwrap();
        tighten_restored_link_secret_permissions(root).unwrap();

        // Symlinked link/ directory is skipped without touching target files.
        let alt_root = tempfile::tempdir().unwrap();
        let real_link = alt_root.path().join("real");
        std::fs::create_dir(&real_link).unwrap();
        let target_spl2 = real_link.join("spl2.json");
        std::fs::write(&target_spl2, b"{}").unwrap();
        std::fs::set_permissions(&target_spl2, std::fs::Permissions::from_mode(0o644)).unwrap();
        symlink(&real_link, alt_root.path().join("link")).unwrap();
        tighten_restored_link_secret_permissions(alt_root.path()).unwrap();
        assert_eq!(
            std::fs::metadata(&target_spl2).unwrap().mode() & 0o7777,
            0o644
        );
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn restore_args_excludes_only_rooted_mcp_endpoint_runtime_paths() {
        let args = restore_args("snap-1", "/journal", "/target");
        assert!(
            !args.windows(2).any(|pair| pair[0] == "--exclude"
                && (pair[1] == "/mcp-endpoint" || pair[1] == "mcp-endpoint")),
            "durable mcp-endpoint must not be blanket-excluded on restore: {args:?}"
        );
        for pattern in [
            "/mcp-endpoint/**/*.sock",
            "/mcp-endpoint/**/*.lock",
            "/mcp-endpoint/**/*.tmp",
            "/mcp-endpoint/**/.tmp*",
            "/mcp-endpoint/local-door-state.json",
            "/mcp-endpoint/lan-door-state.json",
            "/mcp-endpoint/byo-door-state.json",
            "/mcp-endpoint/owner-state.json",
            "/mcp-endpoint/owner-state.display.json",
            "/mcp-endpoint/sme-account-replace.json",
        ] {
            assert!(
                args.windows(2)
                    .any(|pair| pair[0] == "--exclude" && pair[1] == pattern),
                "missing {pattern} in {args:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn tighten_restored_tiles_permissions_normalizes_durable_entries_only() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        tighten_restored_tiles_permissions(root).unwrap();

        let tiles = root.join("tiles");
        let blobs = tiles.join("blobs");
        let manifests = tiles.join("manifests");
        let stores = tiles.join("stores");
        let staging = tiles.join("staging");
        for d in [&blobs, &manifests, &stores, &staging] {
            std::fs::create_dir_all(d).unwrap();
        }
        let reg = tiles.join("registry.json");
        let blob = blobs.join("bafkreiexample");
        let staged_file = staging.join("meta.json");
        let outside = root.join("outside.txt");
        let link = tiles.join("escape");
        std::fs::write(&reg, b"{}").unwrap();
        std::fs::write(&blob, b"b").unwrap();
        std::fs::write(&staged_file, b"s").unwrap();
        std::fs::write(&outside, b"o").unwrap();
        symlink(&outside, &link).unwrap();

        for d in [&tiles, &blobs, &manifests, &stores, &staging] {
            std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        for f in [&reg, &blob, &staged_file, &outside] {
            std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o644)).unwrap();
        }

        tighten_restored_tiles_permissions(root).unwrap();
        for d in [&tiles, &blobs, &manifests, &stores] {
            assert_eq!(
                std::fs::metadata(d).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
        for f in [&reg, &blob] {
            assert_eq!(
                std::fs::metadata(f).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        // Excluded staging and symlink targets untouched.
        assert_eq!(
            std::fs::metadata(&staged_file)
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o644
        );
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }

    #[cfg(unix)]
    #[test]
    fn tighten_restored_endpoint_permissions_normalizes_durable_entries_only() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        // Absent mcp-endpoint directory is a no-op.
        tighten_restored_endpoint_permissions(root).unwrap();

        let endpoint = root.join("mcp-endpoint");
        let tls = endpoint.join("tls");
        let readonly_dir = endpoint.join("byo");
        std::fs::create_dir_all(&tls).unwrap();
        std::fs::create_dir_all(&readonly_dir).unwrap();

        let key = endpoint.join("pop.ed25519.pk8");
        let acct = tls.join("account-production.pk8");
        let readonly_key = readonly_dir.join("client-key");
        let live_state = endpoint.join("local-door-state.json");
        let outside = root.join("outside.txt");
        let link = endpoint.join("escape-link");

        std::fs::write(&key, b"k").unwrap();
        std::fs::write(&acct, b"a").unwrap();
        std::fs::write(&readonly_key, b"r").unwrap();
        std::fs::write(&live_state, b"live").unwrap();
        std::fs::write(&outside, b"outside").unwrap();
        symlink(&outside, &link).unwrap();

        std::fs::set_permissions(&endpoint, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::set_permissions(&tls, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&acct, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&live_state, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::fs::set_permissions(&readonly_key, std::fs::Permissions::from_mode(0o444)).unwrap();
        std::fs::set_permissions(&readonly_dir, std::fs::Permissions::from_mode(0o555)).unwrap();

        tighten_restored_endpoint_permissions(root).unwrap();

        for dir in [&endpoint, &tls, &readonly_dir] {
            assert_eq!(
                std::fs::metadata(dir).unwrap().permissions().mode() & 0o777,
                0o700,
                "{}",
                dir.display()
            );
        }
        for file in [&key, &acct, &readonly_key] {
            assert_eq!(
                std::fs::metadata(file).unwrap().permissions().mode() & 0o777,
                0o600,
                "{}",
                file.display()
            );
        }
        assert_eq!(
            std::fs::metadata(&live_state).unwrap().permissions().mode() & 0o777,
            0o644,
            "excluded live runtime state must be left untouched"
        );
        assert_eq!(
            std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777,
            0o644,
            "symlink target outside mcp-endpoint must never be touched"
        );
    }
}

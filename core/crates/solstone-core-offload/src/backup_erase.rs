// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Removing erased things from every backup: the runner.
//!
//! The trash leaves one entry for each thing an owner chose to erase from
//! their backups too ([`solstone_core_trash::backup_erase`]). This drains them
//! into one run of the journal's restic helper, which rewrites every backup
//! holding the thing (where it was, its place in the trash, earlier trash
//! copies, and the media archives the offload ledger names) without it, then
//! removes the stored pieces only it used and scans every stored pack.
//!
//! Four rules hold throughout:
//! - **A read that fails decides nothing.** Settings, the destination, the
//!   trash or the ledger that can't be read leave every entry waiting; only a
//!   destination that is known to be gone or changed retires an entry, and
//!   then unreached, with no claim.
//! - **Each entry stands alone.** One that can't be placed, or that the helper
//!   reports missed, waits on its own and never holds the others back.
//! - **Every way the helper ends has a state and a pace:** see [`outcome`].
//! - **Media archives keep the id the ledger recorded.** Requests name them by
//!   it; the helper matches it as a snapshot's id or its `original`.
//!
//! The local erase never waits for this. One runner at a time. Each outcome is
//! written to the removal history, and the page reads [`status`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_backup_runtime::engine::BackupServices;
use solstone_core_backup_runtime::erase_paths;
use solstone_core_backup_runtime::storage_use::{self, StorageUseRefusal};
use solstone_core_backup_runtime::teardown::owned::{StorageKeeps, StorageRetention};
use solstone_core_journal_io::JournalRoot;
use solstone_core_removals::{Action, Event, OperationId, Page, Removal, Surface};
use solstone_core_retention::archive_catalog::RestoreDisposition;
use solstone_core_retention::let_go::{Digests, Evidence};
use solstone_core_retention::restore_intent::set_aside_places;
use solstone_core_time::Precision;
use solstone_core_trash::backup_erase::{self, Entry, MARKER_KEY, MARKER_NAME};

mod still_held;
#[cfg(test)]
mod still_held_tests;

/// The runner's own files, beside the entries.
const STATUS_FILE: &str = "status.json";
const RECONCILED_FILE: &str = "reconciled";
const RESULTS_FILE: &str = "results.jsonl";
const PIECES_FILE: &str = "pieces.json";
const REQUEST_FILE: &str = "request.json";
const OFFLOAD_TAG: &str = solstone_core_backup::archive_readback::OFFLOAD_ARCHIVE_TAG;

/// Where the runner stands, for the trash page and the backup page.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Status {
    /// `idle`, `running`, `waiting`, `stopped`, `failed` or `stays`.
    pub state: String,
    /// Why, in a stable word: `paused`, `offline`, `busy`, `unavailable`,
    /// `stopped`, `refused`, `residue`, `unknown`, `versions`, `locks`,
    /// `hidden_files`, `legacy_archive`, `elsewhere`, `unnamed_archive`,
    /// `uploaded_zip`, `ledger`, `missed`, `error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What stopped the run, in the backup page's own code, and what the tool or
    /// the service said when it could only be about the storage. It never names
    /// what was erased.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_text: Option<String>,
    /// Erased things still to leave the backups.
    pub pending: usize,
    /// Erased things whose copies stay in storage (`stays`).
    #[serde(default)]
    pub staying: usize,
    /// Of `staying`, those some older backups still hold (`BackupErasePartly`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partly: Option<usize>,
    /// What the storage keeps of deleted files (`versions`, `locks`,
    /// `hidden_files`, `unknown`) when any entry of the run stayed for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keeps: Option<String>,
    pub updated: String,
    /// Runs that failed in a row, and when the next may try.
    #[serde(default)]
    pub attempts: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_try: Option<String>,
    /// Entries waiting on their own, by id: why, and when each may try again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub held: BTreeMap<String, Held>,
}

impl Status {
    fn failed_on(&mut self, unreached: erase_paths::Unreached) {
        self.error_code = Some(unreached.reason);
        self.error_text = unreached.error_text;
    }
}

/// What the storage answers when it was reached and wouldn't be used.
const STORAGE_REFUSALS: [&str; 5] = [
    "credentials_refused",
    "access",
    "auth_failed",
    "repo_missing",
    "bucket_not_found",
];

/// One entry waiting on its own.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Held {
    pub reason: String,
    pub attempts: u32,
    pub next_try: String,
}

fn dir(journal: &Path) -> PathBuf {
    journal.join(backup_erase::DIR)
}

fn now() -> String {
    solstone_core_time::utc_z(Timestamp::now(), Precision::Millis)
}

/// The runner's last word, or idle.
pub fn status(journal: &Path) -> Status {
    let (readable, unreadable) = backup_erase::pending(journal);
    let pending = readable.len() + unreadable.len();
    let mut status: Status = std::fs::read(dir(journal).join(STATUS_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    status.pending = pending;
    if status.state.is_empty() || (pending == 0 && status.state != "stays") {
        status.state = "idle".into();
        status.reason = None;
        (status.error_code, status.error_text) = (None, None);
    }
    status
}

fn write_status(journal: &Path, status: &Status) {
    if let Ok(bytes) = serde_json::to_vec_pretty(status) {
        let _ = std::fs::create_dir_all(dir(journal));
        let _ = solstone_core_journal_io::atomic::atomic_replace(
            dir(journal).join(STATUS_FILE),
            &bytes,
            solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        );
    }
}

/// What one run did.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Report {
    /// `nothing`, `done`, or the state written to [`status`].
    pub state: String,
    pub reason: Option<String>,
    pub removed: usize,
    pub shared: usize,
    pub staying: usize,
    pub unreached: usize,
    pub pending: usize,
    pub partly: usize,
    pub held: usize,
}

/// Why some backups can still restore an erased thing, the one said first when
/// a run has several.
const PARTLY_FOR: [&str; 4] = [
    "elsewhere",
    "unnamed_archive",
    "uploaded_zip",
    "legacy_archive",
];

/// A recording's folder: its day, its stream and the folder's own name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Recording {
    day: String,
    stream: String,
    dir: String,
}

impl Recording {
    fn at(path: &str) -> Option<Self> {
        let (day, stream, dir) = solstone_core_retention::layout::parse_segment_rel(path)?;
        let recording = Self { day, stream, dir };
        recording.key().is_some().then_some(recording)
    }

    /// The key a record files it under, without what follows it in the name.
    fn key(&self) -> Option<String> {
        solstone_core_format::segment::segment_key(&self.dir)
            .filter(|key| self.dir.starts_with(key.as_str()))
    }
}

/// The recording an entry's path is, or is a file directly in.
fn recording_of(path: &str) -> Option<(Recording, Option<&str>)> {
    if let Some(recording) = Recording::at(path) {
        return Some((recording, None));
    }
    let (folder, file) = path.rsplit_once('/')?;
    Some((Recording::at(folder)?, Some(file)))
}

/// What the ledger says of an erased thing's archives. Each path in one is keyed
/// by the archive id the ledger recorded: the id a rewritten archive keeps as
/// its `original`.
#[derive(Debug, Default, Eq, PartialEq)]
struct Archives {
    /// Every path of an erased segment, in every generation it was offloaded in.
    /// Of one original erased from a segment that stays, only the uploads it was
    /// brought back from before it went to the trash.
    paths: BTreeMap<String, Vec<String>>,
    /// The other paths of that original. It may have been erased while an
    /// archive of it was only offered, or the archive may have the only copy of
    /// another file of its name. They stay, and the entry says so while the
    /// storage has one that may be of it.
    may_hold: BTreeMap<String, Vec<String>>,
    /// A witness from before archive paths were recorded can't be placed: its
    /// archive is left alone, and the entry says so.
    legacy: bool,
}

/// `Err` when the ledger can't be read in full for this segment.
fn archive_paths(journal: &Path, entry: &Entry) -> Result<Archives, &'static str> {
    let mut found = Archives::default();
    let root = Arc::new(JournalRoot::open(journal).map_err(|_| "ledger")?);
    let digests = Digests::default();
    // Only an original's entry asks what its erase said.
    let originals = entry
        .paths
        .iter()
        .any(|path| recording_of(path).is_some_and(|(_, file)| file.is_some()));
    let evidence = originals.then(|| Evidence::read(&root, &digests));
    for path in &entry.paths {
        let Some((recording, file)) = recording_of(path) else {
            continue;
        };
        let key = recording.key().ok_or("ledger")?;
        let catalog =
            crate::ledger::catalog_segment(journal, &recording.day, &recording.stream, &key)
                .map_err(|_| "ledger")?;
        if catalog.skipped_records > 0 || !catalog.unreadable_ledgers.is_empty() {
            return Err("ledger");
        }
        let witnesses = catalog
            .history
            .iter()
            .flat_map(|manifest| manifest.files.iter())
            .chain(catalog.active.iter())
            // Another recording's folder can have the same key.
            .filter(|witness| {
                let dir = witness.segment_dir.as_ref();
                dir.is_none_or(|dir| *dir == recording.dir)
            })
            .filter(|witness| file.is_none_or(|name| witness.file.name == name));
        let back: BTreeSet<&str> = catalog
            .restores
            .iter()
            .flat_map(|restore| &restore.files)
            .filter(|file| {
                matches!(
                    file.disposition,
                    RestoreDisposition::Published | RestoreDisposition::AlreadyPresent
                )
            })
            .map(|file| file.witness_id.as_str())
            .collect();
        // Nothing depends on an upload its file came back from. One made since
        // this went to the trash is of what took its place, and one that came
        // back since is of another file.
        let trashed = solstone_core_time::parse_rfc3339(&entry.trashed_at)
            .ok()
            .and_then(|at| u64::try_from(at.timestamp().as_second()).ok());
        let came_back: BTreeSet<&str> = catalog
            .former
            .iter()
            .filter(|copy| trashed.is_some_and(|trashed| copy.uploaded.max(copy.left) < trashed))
            .map(|copy| copy.witness.witness_id.as_str())
            .filter(|witness| back.contains(witness))
            .collect();
        for witness in witnesses {
            let Some(archive_path) = witness.archive_path.clone() else {
                found.legacy = true;
                continue;
            };
            // The segment stays, so an archive it still brings this file back
            // from may be the only copy of it.
            let goes = file.is_none()
                || came_back.contains(witness.witness_id.as_str())
                // Its erase said that nobody depended on it, and nobody has since.
                || evidence
                    .as_ref()
                    .is_some_and(|evidence| evidence.let_go_with(witness, &entry.id, path));
            let kind = if goes {
                &mut found.paths
            } else {
                &mut found.may_hold
            };
            let paths = kind.entry(witness.snapshot_id.clone()).or_default();
            if !paths.contains(&archive_path) {
                paths.push(archive_path);
            }
        }
    }
    // A restored journal's record can name one upload in two lines. It goes only
    // when nothing depends on either.
    let Archives {
        paths, may_hold, ..
    } = &mut found;
    paths.retain(|archive, paths| {
        paths.retain(|path| {
            !may_hold
                .get(archive)
                .is_some_and(|kept| kept.contains(path))
        });
        !paths.is_empty()
    });
    Ok(found)
}

/// Whether an entry's paths are ones the helper can name exactly: clean,
/// relative and slash-separated.
fn placeable(entry: &Entry) -> bool {
    let clean = |rel: &str| {
        !rel.is_empty()
            && !rel.starts_with('/')
            && !rel.contains('\\')
            && rel
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
    };
    entry.paths.iter().all(|path| clean(path)) && clean(&entry.trash_path)
}

/// Where each journal merge kept its own copies, from the journal's root: what
/// it published, and what it took out of the ZIP. They are gone from the
/// journal, but backups made while they were there still hold them, usually at
/// the path the recording landed at.
fn merge_staging(journal: &Path) -> std::io::Result<Vec<String>> {
    const WORK: &str = "imports/archive-merge-work";
    let entries = match std::fs::read_dir(journal.join(WORK).join("runs")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut copies = Vec::new();
    for entry in entries {
        let name = entry?.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| std::io::Error::other("a merge's folder name isn't text"))?;
        copies.push(format!("{WORK}/runs/{name}/staged-publish"));
        copies.push(format!("{WORK}/extract-{name}"));
    }
    Ok(copies)
}

/// Read back, from the destination, which media archives a backup erase
/// rewrote, and record any move the ledger's moves are missing: after a
/// whole-journal restore they are only as new as the backup restored. Once a
/// day while the journal has offloaded media, and `forced` after every run of
/// the helper, however it ended: a rewrite it did and couldn't report, or a
/// stale replacement a resumed run forgot, is read back from the archives.
fn reconcile(journal: &Path, services: &BackupServices<'_>, forced: bool) {
    let marker = dir(journal).join(RECONCILED_FILE);
    let fresh = !forced
        && std::fs::metadata(&marker)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age < std::time::Duration::from_secs(24 * 60 * 60));
    if fresh {
        return;
    }
    let has_ledger = std::fs::read_dir(journal.join("health/offload")).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
    });
    if !has_ledger {
        return;
    }
    let moves = crate::ledger::archive_moves(journal);
    let Ok(Some(destination)) = erase_paths::open(journal, services) else {
        return;
    };
    let Ok(listing) = destination.snapshots_tagged(services, OFFLOAD_TAG) else {
        return;
    };
    let found: Vec<(String, String)> = listing
        .iter()
        .filter_map(|row| {
            Some((
                row.get("original")?.as_str()?.to_owned(),
                row.get("id")?.as_str()?.to_owned(),
            ))
        })
        .filter(|(original, current)| moves.get(original) != Some(current))
        .collect();
    if crate::ledger::record_archive_moves(journal, &found).is_ok() {
        let _ = std::fs::create_dir_all(dir(journal));
        let _ = std::fs::write(&marker, b"");
    }
}

/// When a failed try may come again: an hour, doubling, at most a day.
fn next_try(attempts: u32) -> Timestamp {
    let hours = 1_i64 << attempts.clamp(1, 6).saturating_sub(1);
    Timestamp::now() + SignedDuration::from_hours(hours.min(24))
}

fn due(at: &str) -> bool {
    solstone_core_time::parse_rfc3339(at).map_or(true, |at| at.timestamp() <= Timestamp::now())
}

/// One line in the engine's own record of each outcome, with its counts.
fn record_result(journal: &Path, line: Value) {
    let _ = std::fs::create_dir_all(dir(journal));
    let _ = solstone_core_journal_io::append_jsonl(dir(journal).join(RESULTS_FILE), &line);
}

/// How one run of the helper ended, for the whole run: a state, its reason,
/// and whether the next try waits its turn. Per-entry outcomes come from an
/// ok run's report.
#[must_use]
pub fn outcome(
    ok: bool,
    reason: Option<&str>,
    answered: bool,
) -> (&'static str, &'static str, bool) {
    match (answered, ok, reason) {
        // The storage refused every try until the time was up.
        (false, _, Some("open")) => ("waiting", "offline", true),
        // No answer at all: killed, timed out, or stopped part way. The saved
        // list and the helper's own recovery take it up again.
        (false, _, _) => ("stopped", "stopped", true),
        (true, true, _) => ("done", "", false),
        // Only another holder of the lock is a wait in turn: a running backup.
        (true, false, Some("lock")) => ("waiting", "busy", false),
        (true, false, Some("open")) => ("waiting", "offline", true),
        (true, false, Some("stopped")) => ("stopped", "stopped", true),
        // The storage refused before every backup let go of it, so some can
        // still restore it. It stays only once none can.
        (true, false, Some(erase_paths::FORGET_REFUSED)) => ("failed", "refused", true),
        (true, false, Some("delete_refused")) => ("stays", "refused", true),
        (true, false, Some("residue")) => ("stays", "residue", true),
        (true, false, _) => ("failed", "error", true),
    }
}

/// The media archives a run rewrote: the id each had first, and has now.
fn moved_archives(result: &Value) -> Vec<(String, String)> {
    result
        .get("snapshots_rewritten")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|rewritten| erase_paths::has_tag(rewritten, OFFLOAD_TAG))
        .filter_map(|rewritten| {
            Some((
                rewritten.get("original")?.as_str()?.to_owned(),
                rewritten.get("to")?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// What the listing after a run says of the origins it sent.
#[derive(Debug, PartialEq, Eq)]
enum AfterRun {
    /// None was backed up since its restore.
    Quiet,
    /// These were: their new backups may hold what the run removed.
    Late(Vec<String>),
    /// The listing couldn't be read, and why.
    Unread(String),
}

fn after_run(sent: &[erase_paths::Origin], listing: Result<Vec<Value>, String>) -> AfterRun {
    let listing = match listing {
        Ok(listing) => listing,
        Err(reason) => return AfterRun::Unread(reason),
    };
    let quiet = erase_paths::quiet_origins(sent, &listing);
    let late: Vec<String> = sent
        .iter()
        .filter(|origin| !quiet.contains(&origin.path))
        .map(|origin| origin.path.clone())
        .collect();
    if late.is_empty() {
        AfterRun::Quiet
    } else {
        AfterRun::Late(late)
    }
}

/// Run once: drain every pending entry the backup can take now.
pub fn run(journal: &Path, services: &BackupServices<'_>) -> Report {
    // One runner at a time; a second finds it busy at once and leaves it.
    let _ = std::fs::create_dir_all(dir(journal));
    let Ok(_lock) = solstone_core_journal_io::hold_lock(
        dir(journal),
        solstone_core_journal_io::LockOptions {
            timeout: std::time::Duration::from_secs(1),
            ..solstone_core_journal_io::LockOptions::default()
        },
    ) else {
        return Report {
            state: "running".into(),
            pending: backup_erase::pending(journal).0.len(),
            ..Report::default()
        };
    };
    // While backup is being turned off, every copy is going anyway.
    let _storage = match storage_use::share(journal) {
        Ok(storage) => storage,
        Err(refusal) => {
            return Report {
                state: "waiting".into(),
                reason: Some(
                    match refusal {
                        StorageUseRefusal::Held => "busy",
                        StorageUseRefusal::Unavailable => "error",
                    }
                    .into(),
                ),
                pending: backup_erase::pending(journal).0.len(),
                ..Report::default()
            };
        }
    };
    // Read under the lock, so no other runner's work slips between.
    let (entries, unreadable) = backup_erase::pending(journal);
    // Under the lock: the moves file is read, changed and written whole.
    reconcile(journal, services, false);
    if entries.is_empty() && unreadable.is_empty() {
        let _ = std::fs::remove_file(dir(journal).join(PIECES_FILE));
        return Report {
            state: "nothing".into(),
            ..Report::default()
        };
    }
    let previous = status(journal);
    let mut status = Status {
        updated: now(),
        held: previous
            .held
            .clone()
            .into_iter()
            .filter(|(id, _)| entries.iter().any(|entry| &entry.id == id))
            .collect(),
        ..Status::default()
    };
    let mut report = Report::default();
    let finish = |journal: &Path,
                  mut status: Status,
                  state: &str,
                  reason: Option<&str>,
                  retry: bool,
                  report: &mut Report| {
        status.state = state.into();
        status.reason = reason.map(str::to_owned);
        status.attempts = if retry {
            previous.attempts.saturating_add(1)
        } else {
            0
        };
        status.next_try =
            retry.then(|| solstone_core_time::utc_z(next_try(status.attempts), Precision::Millis));
        let (left, torn) = backup_erase::pending(journal);
        status.pending = left.len() + torn.len();
        status.updated = now();
        report.state = state.into();
        report.reason = reason.map(str::to_owned);
        report.pending = status.pending;
        report.held = status.held.len();
        write_status(journal, &status);
    };
    // A run that failed waits its turn, unless the owner erased more since.
    let newest = entries
        .iter()
        .map(|entry| entry.erased_at.as_str())
        .max()
        .unwrap_or_default();
    if let Some(at) = previous.next_try.as_deref()
        && !due(at)
        && newest <= previous.updated.as_str()
    {
        report.state = previous.state.clone();
        report.reason = previous.reason.clone();
        report.pending = entries.len();
        return report;
    }

    // Rule one: a read that fails decides nothing.
    let current = match solstone_core_backup::destination_identity(journal) {
        Ok(current) => current,
        Err(_) => {
            finish(journal, status, "waiting", Some("error"), true, &mut report);
            return report;
        }
    };
    // A destination known to be gone, or changed, can't be reached: its
    // entries are retired unreached, with no claim.
    let mut live = Vec::new();
    for entry in entries {
        if current.is_none() || entry.destination != current {
            record_result(
                journal,
                json!({"id": entry.id, "at": now(), "outcome": "not_reached"}),
            );
            let _ = backup_erase::retire(journal, &entry.id);
            status.held.remove(&entry.id);
            report.unreached += 1;
        } else {
            live.push(entry);
        }
    }
    if live.is_empty() {
        if !unreadable.is_empty() {
            finish(
                journal,
                status,
                "failed",
                Some("unreadable"),
                false,
                &mut report,
            );
            return report;
        }
        let _ = std::fs::remove_file(dir(journal).join(PIECES_FILE));
        finish(journal, status, "idle", None, false, &mut report);
        return report;
    }
    if solstone_core_backup_runtime::backup_paused(journal) {
        finish(
            journal,
            status,
            "waiting",
            Some("paused"),
            false,
            &mut report,
        );
        return report;
    }
    let Some(helper) = erase_paths::helper(services) else {
        finish(
            journal,
            status,
            "waiting",
            Some("unavailable"),
            false,
            &mut report,
        );
        return report;
    };
    let Ok(in_trash) = backup_erase::in_trash(journal) else {
        finish(journal, status, "waiting", Some("error"), true, &mut report);
        return report;
    };
    let Some(root) = erase_paths::journal_root(journal) else {
        finish(journal, status, "waiting", Some("error"), true, &mut report);
        return report;
    };
    let Ok(merges) = merge_staging(journal) else {
        finish(journal, status, "waiting", Some("error"), true, &mut report);
        return report;
    };
    let destination = match erase_paths::open(journal, services) {
        Ok(Some(destination)) => destination,
        Ok(None) => {
            finish(
                journal,
                status,
                "waiting",
                Some("unavailable"),
                false,
                &mut report,
            );
            return report;
        }
        Err(unreached) => {
            status.failed_on(unreached);
            finish(
                journal,
                status,
                "waiting",
                Some("offline"),
                true,
                &mut report,
            );
            return report;
        }
    };

    // Rule two: each entry stands alone. One held, and not due, sits out; one
    // that can't be placed is held on its own.
    let hold = |status: &mut Status, id: &str, reason: &str| {
        let attempts = status
            .held
            .get(id)
            .map_or(0, |held| held.attempts)
            .saturating_add(1);
        status.held.insert(
            id.to_owned(),
            Held {
                reason: reason.into(),
                attempts,
                next_try: solstone_core_time::utc_z(next_try(attempts), Precision::Millis),
            },
        );
    };
    let mut targets = Vec::new();
    let mut snapshot_paths: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut legacy = BTreeSet::new();
    let mut misnamed = BTreeSet::new();
    let mut may_hold = BTreeMap::new();
    let mut runnable = Vec::new();
    for entry in &live {
        if status
            .held
            .get(&entry.id)
            .is_some_and(|held| !due(&held.next_try))
        {
            continue;
        }
        if !placeable(entry) {
            hold(&mut status, &entry.id, "error");
            continue;
        }
        let archives = match archive_paths(journal, entry) {
            Ok(found) => found,
            Err(reason) => {
                hold(&mut status, &entry.id, reason);
                continue;
            }
        };
        if archives.legacy {
            legacy.insert(entry.id.clone());
        }
        if !archives.may_hold.is_empty() {
            may_hold.insert(entry.id.clone(), archives.may_hold);
        }
        for path in &entry.paths {
            targets.push(json!({
                "entry": entry.id, "path": path, "settled": entry.settled(), "trash_copies": true,
                "marker": {"name": MARKER_NAME, "key": MARKER_KEY, "value": entry.id},
            }));
            for staging in &merges {
                targets.push(json!({"entry": entry.id, "path": format!("{staging}/{path}")}));
            }
        }
        targets.push(json!({"entry": entry.id, "path": entry.trash_path}));
        for name in &entry.set_aside {
            match set_aside_places(name) {
                Some(places) => targets.extend(
                    places
                        .into_iter()
                        .map(|path| json!({"entry": entry.id, "path": path})),
                ),
                // Not a name a restore gives, so it says nothing of where the
                // copy is.
                None => {
                    misnamed.insert(entry.id.clone());
                }
            }
        }
        for (snapshot, paths) in archives.paths {
            snapshot_paths.entry(snapshot).or_default().extend(
                paths
                    .into_iter()
                    .map(|path| json!({"entry": entry.id, "path": path})),
            );
        }
        runnable.push(entry);
    }
    if runnable.is_empty() {
        let reason = status.held.values().next().map(|held| held.reason.clone());
        finish(
            journal,
            status,
            "failed",
            reason.as_deref(),
            false,
            &mut report,
        );
        return report;
    }
    let ours: BTreeSet<&str> = live.iter().map(|entry| entry.id.as_str()).collect();
    let not_ours = |ids: Vec<String>| -> Vec<String> {
        ids.into_iter()
            .filter(|id| !ours.contains(id.as_str()))
            .collect()
    };
    let live_trash = not_ours(in_trash.ids);
    let unread_trash = not_ours(in_trash.unread);
    // The journal's place now, and the places setup restores recorded it at
    // before: a restored journal is the same journal, so all of them hold
    // its own backups.
    let mut roots = vec![root.clone()];
    // Origins: places restores recorded. One is sent only while its old place
    // is gone from this device and nothing has backed up there since the
    // restore; a listing that fails decides nothing.
    let recorded: Vec<erase_paths::Origin> = erase_paths::origins(journal)
        .into_iter()
        .filter(|origin| origin.path != root)
        .collect();
    let mut sent: Vec<erase_paths::Origin> = Vec::new();
    if !recorded.is_empty() {
        let listing = match destination.snapshots(services) {
            Ok(listing) => listing,
            Err(reason) => {
                status.failed_on(reason.into());
                finish(
                    journal,
                    status,
                    "waiting",
                    Some("offline"),
                    true,
                    &mut report,
                );
                return report;
            }
        };
        let quiet = erase_paths::quiet_origins(&recorded, &listing);
        for origin in recorded {
            // A place that can't be checked counts as still here.
            let why = if Path::new(&origin.path).try_exists().unwrap_or(true) {
                Some("still_on_this_device")
            } else if !quiet.contains(&origin.path) {
                Some("backed_up_since_the_restore")
            } else {
                None
            };
            match why {
                Some(why) => record_result(
                    journal,
                    json!({"at": now(), "outcome": "origin_left_alone", "path": origin.path, "why": why}),
                ),
                None => {
                    if !roots.contains(&origin.path) {
                        roots.push(origin.path.clone());
                    }
                    sent.push(origin);
                }
            }
        }
    }
    {
        let mut running = status.clone();
        running.state = "running".into();
        running.updated = now();
        write_status(journal, &running);
    }
    let ask = |targets: &[Value], snapshot_paths: &BTreeMap<String, Vec<Value>>| {
        let request = json!({
            "roots": roots,
            "targets": targets,
            "trash": {"dir": solstone_core_trash::TRASH_DIR, "files": "files", "live": live_trash,
                      "item": "item.json", "paths_key": "paths"},
            "snapshot_paths": snapshot_paths,
            "drop_empty_tags": [OFFLOAD_TAG],
        });
        let request_path = dir(journal).join(REQUEST_FILE);
        if std::fs::write(&request_path, request.to_string()).is_err() {
            return Err((("failed", "error", true), None));
        }
        let erased = destination.erase(
            services,
            &helper,
            &request_path,
            &dir(journal).join(PIECES_FILE),
        );
        let _ = std::fs::remove_file(&request_path);
        // Whatever the helper reported, read back what it rewrote.
        reconcile(journal, services, true);
        // Rule three: every way the helper ends has a state and a pace.
        match erased {
            Ok(erased)
                if erased.returncode == 0
                    && erased.result.get("ok") == Some(&Value::Bool(true)) =>
            {
                Ok(erased.result)
            }
            Ok(erased) => {
                let reason = erased.result.get("reason").and_then(Value::as_str);
                Err((outcome(false, reason, true), erased.stopped_by))
            }
            Err(unreached) => {
                let refused = STORAGE_REFUSALS.contains(&unreached.reason.as_str());
                let ended = outcome(false, refused.then_some("open"), false);
                Err((ended, Some(unreached)))
            }
        }
    };
    let field = |result: &Value, entry: &Entry, key: &str| {
        result
            .get("entries")
            .and_then(|entries| entries.get(&entry.id))
            .and_then(|report| report.get(key))
            .cloned()
    };
    let count = |result: &Value, entry: &Entry, key: &str| {
        field(result, entry, key)
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
    };
    let missed = |result: &Value, entry: &Entry| {
        field(result, entry, "missed").and_then(|v| v.as_bool()) == Some(true)
    };

    // Media archives keep their place in the ledger by their first id.
    let mut moves: Vec<(String, String)> = Vec::new();
    // Pieces something still uses are looked at once more, by content: what a
    // merge or an interrupted offload left is asked for by place, and the
    // helper runs again. What the look couldn't settle waits.
    let mut found = still_held::Found::default();
    let mut unsettled: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut looked = false;
    let result = loop {
        let result = match ask(&targets, &snapshot_paths) {
            Ok(result) => result,
            Err(((state, word, retry), stopped_by)) => {
                if let Some(stopped_by) = stopped_by {
                    status.failed_on(stopped_by);
                }
                if state == "stays" {
                    report.staying = runnable.len();
                    status.staying = runnable.len();
                }
                finish(journal, status, state, Some(word), retry, &mut report);
                return report;
            }
        };
        moves.extend(moved_archives(&result));
        if std::mem::replace(&mut looked, true) {
            break result;
        }
        let in_use: Vec<&&Entry> = runnable
            .iter()
            .filter(|entry| count(&result, entry, "in_use_kept") > 0 && !missed(&result, entry))
            .collect();
        if in_use.is_empty() {
            break result;
        }
        let looked_at = still_held::saved_pieces(&dir(journal).join(PIECES_FILE))
            .ok_or("error")
            .and_then(|mut pieces| {
                let leftovers = in_use
                    .iter()
                    .map(|entry| {
                        Some((
                            entry.id.clone(),
                            still_held::Leftover {
                                pieces: pieces.remove(&entry.id)?,
                                elsewhere: count(&result, entry, "elsewhere") > 0,
                                recordings: entry
                                    .paths
                                    .iter()
                                    .filter_map(|path| Recording::at(path))
                                    .collect(),
                            },
                        ))
                    })
                    .collect::<Option<_>>()
                    .ok_or("error")?;
                still_held::look(journal, services, &destination, &roots, &leftovers)
            });
        match looked_at {
            Ok(more) => found = more,
            Err(reason) => {
                unsettled.extend(in_use.iter().map(|entry| (entry.id.clone(), reason)));
                break result;
            }
        }
        if found.targets.is_empty() && found.archives.is_empty() {
            break result;
        }
        targets.append(&mut found.targets);
        for (archive, mut paths) in std::mem::take(&mut found.archives) {
            snapshot_paths
                .entry(archive)
                .or_default()
                .append(&mut paths);
        }
    };
    // Not recorded here, the next run's reconcile reads them back: a restore
    // of kept media in a rewritten archive needs its current id.
    if crate::ledger::record_archive_moves(journal, &moves).is_err() {
        let _ = std::fs::remove_file(dir(journal).join(RECONCILED_FILE));
    }
    let zips = match still_held::in_uploaded_zips(journal, services, &destination, &runnable) {
        Ok(zips) => zips,
        Err(reason) => {
            unsettled.extend(runnable.iter().map(|entry| (entry.id.clone(), reason)));
            BTreeSet::new()
        }
    };
    // One no backup of the journal held may still be in an archive.
    let nowhere: Vec<&Entry> = runnable
        .iter()
        .filter(|entry| count(&result, entry, "snapshots") == 0 && !missed(&result, entry))
        .copied()
        .collect();
    match still_held::in_an_archive_only(journal, services, &destination, &nowhere) {
        Ok(may_hold) => found.left.extend(may_hold),
        Err(reason) => {
            unsettled.extend(nowhere.iter().map(|entry| (entry.id.clone(), reason)));
        }
    }
    found.left.append(&mut misnamed);
    match still_held::in_a_named_archive(services, &destination, &runnable, &may_hold) {
        Ok(held) => found.left.extend(held),
        Err(reason) => unsettled.extend(may_hold.into_keys().map(|entry| (entry, reason))),
    }
    // The helper leaves the copies of an item still in the trash. When its record
    // can't be read, nothing here can say they aren't of what was erased.
    let in_unread = match still_held::in_an_unread_item(
        services,
        &destination,
        &roots,
        &runnable,
        &unread_trash,
    ) {
        Ok(held) => held,
        Err(reason) => {
            unsettled.extend(runnable.iter().map(|entry| (entry.id.clone(), reason)));
            BTreeSet::new()
        }
    };
    if let Some(keys) = result.get("unmatched_keys").and_then(Value::as_array)
        && !keys.is_empty()
    {
        record_result(
            journal,
            json!({"at": now(), "outcome": "unmatched_archives", "keys": keys}),
        );
    }

    // Every listed piece no backup uses is gone. What the storage keeps of a
    // deleted file is the storage's own answer.
    let keeps = match destination.storage(services) {
        StorageRetention::Removes => None,
        StorageRetention::Keeps(StorageKeeps::Versions) => Some("versions"),
        StorageRetention::Keeps(StorageKeeps::ObjectLock | StorageKeeps::FileLock) => Some("locks"),
        StorageRetention::Keeps(StorageKeeps::HiddenFiles) => Some("hidden_files"),
        StorageRetention::Unknown => Some("unknown"),
    };
    // An origin backed up while the helper waited for its lock, or since:
    // its new backups may hold what this run removed, so nothing is claimed
    // gone. A listing that fails counts the same.
    let after = if sent.is_empty() {
        AfterRun::Quiet
    } else {
        after_run(&sent, destination.snapshots(services))
    };
    let late = match &after {
        AfterRun::Quiet => false,
        AfterRun::Late(paths) => {
            record_result(
                journal,
                json!({"at": now(), "outcome": "origin_backed_up_during_run", "paths": paths}),
            );
            true
        }
        // Not known is not quiet, and not late either: every entry waits for
        // the next run, which re-runs the helper and checks again.
        AfterRun::Unread(reason) => {
            for entry in &runnable {
                hold(&mut status, &entry.id, "offline");
            }
            status.failed_on(reason.as_str().into());
            finish(
                journal,
                status,
                "waiting",
                Some("offline"),
                true,
                &mut report,
            );
            return report;
        }
    };
    let mut stays_reason: Option<&'static str> = keeps;
    for entry in runnable {
        // Missed: something that holds it wasn't reached. It waits on its own,
        // with no claim, and the rest go on.
        if missed(&result, entry) {
            hold(&mut status, &entry.id, "missed");
            record_result(
                journal,
                json!({"id": entry.id, "at": now(), "outcome": "missed",
                "missed_at": field(&result, entry, "missed_at")}),
            );
            continue;
        }
        // An archive newer than the record of it may yet be: ask again later.
        let waits = unsettled
            .get(&entry.id)
            .copied()
            .or_else(|| found.too_new.contains(&entry.id).then_some("busy"));
        if let Some(reason) = waits {
            hold(&mut status, &entry.id, reason);
            continue;
        }
        let unnamed_archive = found.left.contains(&entry.id);
        // Something uses its pieces, and nothing found says what.
        if count(&result, entry, "in_use_kept") > 0
            && !unnamed_archive
            && !found.kept.contains(&entry.id)
        {
            hold(&mut status, &entry.id, "missed");
            record_result(
                journal,
                json!({"id": entry.id, "at": now(), "outcome": "missed",
                "missed_at": field(&result, entry, "in_use_at")}),
            );
            continue;
        }
        let unnamed_archive = unnamed_archive || in_unread.contains(&entry.id);
        let uploaded_zip = zips.contains(&entry.id);
        let shared = count(&result, entry, "in_use_kept") + count(&result, entry, "in_use_trash");
        let left_alone = legacy.contains(&entry.id);
        // Why some backups can still restore it, by the page's words.
        let part = [
            (count(&result, entry, "elsewhere") > 0 || late, "elsewhere"),
            (unnamed_archive, "unnamed_archive"),
            (uploaded_zip, "uploaded_zip"),
            (left_alone, "legacy_archive"),
        ]
        .into_iter()
        .find_map(|(holds, why)| holds.then_some(why));
        // Some backups still able to restore it is the larger truth, ahead of
        // what the storage keeps of deleted files.
        let action = if part.is_some() {
            Action::BackupErasePartly
        } else if keeps.is_some() {
            Action::BackupEraseStays
        } else if shared > 0 {
            Action::BackupEraseShared
        } else {
            Action::BackupErase
        };
        // The run's reason: backups that still hold it outrank storage that
        // keeps deleted files.
        if let Some(part) = part {
            let rank = |why: &str| PARTLY_FOR.iter().position(|known| *known == why);
            if stays_reason
                .and_then(rank)
                .is_none_or(|said| rank(part).is_some_and(|rank| rank < said))
            {
                stays_reason = Some(part);
            }
        }
        // Durable: a run that stops before the entry is retired finds the
        // same history row again rather than writing a second. A row that
        // can't be written keeps the entry for the next run.
        let at = solstone_core_time::parse_rfc3339(&entry.erased_at)
            .map(|at| at.timestamp())
            .unwrap_or_else(|_| Timestamp::now());
        let written = Removal::with_id(
            journal,
            OperationId::durable(at, &format!("{}backups", entry.id)),
            action,
            // The backup half has the backup's place word in the history.
            Surface::Web { page: Page::Backup },
        )
        .for_item(&entry.id)
        .try_record_event(Event::Removed, entry.unit.clone());
        if written.is_err() {
            hold(&mut status, &entry.id, "error");
            continue;
        }
        record_result(
            journal,
            json!({
                "id": entry.id, "at": now(), "outcome": format!("{action:?}"),
                "snapshots": count(&result, entry, "snapshots"), "files": count(&result, entry, "files"),
                "in_use_kept": count(&result, entry, "in_use_kept"), "in_use_trash": count(&result, entry, "in_use_trash"),
                "elsewhere": count(&result, entry, "elsewhere"), "origin_backed_up_during_run": late,
                "unnamed_archive": unnamed_archive, "uploaded_zip": uploaded_zip,
                "storage": keeps.unwrap_or("removes"), "legacy_archive": left_alone,
            }),
        );
        match action {
            Action::BackupEraseStays => report.staying += 1,
            Action::BackupErasePartly => {
                report.staying += 1;
                report.partly += 1;
            }
            Action::BackupEraseShared => report.shared += 1,
            _ => report.removed += 1,
        }
        if backup_erase::retire(journal, &entry.id).is_ok() {
            status.held.remove(&entry.id);
        }
    }
    status.staying = report.staying;
    status.partly = Some(report.partly);
    status.keeps = (report.staying > report.partly)
        .then(|| keeps.map(str::to_owned))
        .flatten();
    let (left, torn) = backup_erase::pending(journal);
    if !torn.is_empty() {
        // An entry that can't be read still owes its backup half: it isn't
        // dropped, and the saved list stays for it.
        let any_held = !status.held.is_empty() || stays_reason.is_some();
        if !any_held {
            finish(
                journal,
                status,
                "failed",
                Some("unreadable"),
                false,
                &mut report,
            );
            return report;
        }
    }
    if left.is_empty() && torn.is_empty() {
        // Nothing left owes a backup half: the saved list has done its job.
        let _ = std::fs::remove_file(dir(journal).join(PIECES_FILE));
    }
    let any_held = !status.held.is_empty();
    match (stays_reason, any_held) {
        (Some(kind), _) => finish(journal, status, "stays", Some(kind), false, &mut report),
        (None, true) => {
            let reason = status.held.values().next().map(|held| held.reason.clone());
            finish(
                journal,
                status,
                "failed",
                reason.as_deref(),
                false,
                &mut report,
            );
        }
        (None, false) => {
            let left = left.len();
            finish(
                journal,
                status,
                if left > 0 { "waiting" } else { "idle" },
                None,
                false,
                &mut report,
            );
            if left == 0 {
                report.state = "done".into();
            }
        }
    }
    report
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "test code")]
mod tests {
    use super::*;
    use solstone_core_retention::archive_catalog::OffloadFile;

    const ROOT_ID: &str = "native-root-v1:unix:0000000000000001:0000000000000002";

    fn entry(paths: &[&str]) -> Entry {
        serde_json::from_value(json!({
            "schema": 1, "id": "t1", "unit": {"kind": "segment", "day": "20261101", "stream": "macbook", "segment": "090000_300"},
            "surface": "cli", "paths": paths, "trash_path": ".trash/t1",
            "trashed_at": "2026-11-15T10:00:00Z", "erased_at": "2026-11-15T11:00:00Z"
        }))
        .unwrap()
    }

    #[test]
    fn only_a_recordings_path_names_a_recording() {
        let recording = |stream: &str, dir: &str| Recording {
            day: "20261101".into(),
            stream: stream.into(),
            dir: dir.into(),
        };
        for (path, wanted) in [
            (
                "macbook/090000_300",
                Some((recording("macbook", "090000_300"), None)),
            ),
            (
                "macbook/090000_300/audio.m4a",
                Some((recording("macbook", "090000_300"), Some("audio.m4a"))),
            ),
            ("macbook/090000_300/talents/words.json", None),
            ("macbook", None),
            // No stream of its own, and a name that goes on after the key.
            (
                "090000_300",
                Some((recording("_default", "090000_300"), None)),
            ),
            (
                "090000_300/audio.m4a",
                Some((recording("_default", "090000_300"), Some("audio.m4a"))),
            ),
            (
                "macbook/090000_300_full",
                Some((recording("macbook", "090000_300_full"), None)),
            ),
        ] {
            let path = format!("chronicle/20261101/{path}");
            assert_eq!(recording_of(&path), wanted, "{path}");
        }
        assert_eq!(recording_of("imports/20261101_090000"), None);
    }

    #[test]
    fn an_archive_is_found_by_the_recordings_own_folder() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let archive = |stream: &str, dir: &str, layout: &str, snapshot: char| {
            json!({"event_kind": "offload_archive_v2", "schema_version": 2, "time": 1,
                   "day": "20261101", "stream": stream, "segment": "090000_300",
                   "segment_dir": dir, "layout": layout, "journal_id": ROOT_ID,
                   "manifest_id": format!("{stream}-{dir}"),
                   "repository_id": "f".repeat(64), "snapshot_id": snapshot.to_string().repeat(64),
                   "files": [{"witness_id": format!("{stream}-{dir}-audio"), "name": "audio.flac",
                              "bytes": 7, "sha256": "a".repeat(64),
                              "archive_path": format!("/stage/{snapshot}/audio.flac"),
                              "processing": {"record": null, "has_analysis_row": true}}]})
            .to_string()
        };
        let folder = journal.join("health/offload");
        std::fs::create_dir_all(&folder).unwrap();
        let rows = [
            archive("_default", "090000_300", "direct", 'a'),
            archive("_default", "090000_300_full", "direct", 'b'),
            archive("macbook", "090000_300_full", "named", 'c'),
        ];
        std::fs::write(folder.join("20261101.jsonl"), rows.join("\n") + "\n").unwrap();
        for (path, snapshot) in [
            ("090000_300", 'a'),
            ("090000_300_full", 'b'),
            ("macbook/090000_300_full", 'c'),
        ] {
            let found = archive_paths(journal, &entry(&[&format!("chronicle/20261101/{path}")]));
            let place = vec![format!("/stage/{snapshot}/audio.flac")];
            let paths = BTreeMap::from([(snapshot.to_string().repeat(64), place)]);
            let wanted = Archives {
                paths,
                ..Archives::default()
            };
            assert_eq!(found, Ok(wanted), "{path}");
        }
    }

    #[test]
    fn a_witness_without_its_archive_path_leaves_its_archive_alone() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        crate::ledger::v1_sample::append_v1_archive(
            journal,
            "20261101",
            "macbook",
            "090000_300",
            &"a".repeat(64),
            &[OffloadFile {
                name: "audio.flac".into(),
                bytes: 3,
                sha256: "b".repeat(64),
            }],
            1,
        )
        .unwrap();
        let found = archive_paths(journal, &entry(&["chronicle/20261101/macbook/090000_300"]));
        let alone = Archives {
            legacy: true,
            ..Archives::default()
        };
        assert_eq!(
            found,
            Ok(alone),
            "its archive is left alone, and the entry says so"
        );
        // Nothing offloaded: nothing to place.
        let found = archive_paths(journal, &entry(&["chronicle/20261102/macbook/090000_300"]));
        assert_eq!(found, Ok(Archives::default()));
    }

    /// The ledger of a recording: each upload as `(time, id, files)`, and each
    /// time one came back, as `(time, the upload's id, files)`.
    fn ledger(journal: &Path, rows: &[(&str, u64, char, &[&str])]) {
        let rows: Vec<String> = rows
            .iter()
            .map(|(kind, time, upload, names)| {
                let witness = |name: &str| format!("{upload}-{name}");
                let mut row = json!({"event_kind": kind, "schema_version": 2, "time": time,
                    "day": "20261101", "stream": "macbook", "segment": "090000_300"});
                let uploaded = *kind == UPLOADED;
                if uploaded {
                    row["segment_dir"] = json!("090000_300");
                    row["layout"] = json!("named");
                    row["journal_id"] = json!(ROOT_ID);
                    row["repository_id"] = json!("f".repeat(64));
                    row["snapshot_id"] = json!(upload.to_string().repeat(64));
                    row["manifest_id"] = json!(upload.to_string());
                } else {
                    row["operation_id"] = json!(format!("back-{upload}"));
                }
                row["files"] = names
                    .iter()
                    .map(|name| {
                        if uploaded {
                            json!({"witness_id": witness(name), "name": name, "bytes": 7,
                                   "sha256": "a".repeat(64), "archive_path": format!("/stage/{name}"),
                                   "processing": {"record": null, "has_analysis_row": true}})
                        } else {
                            json!({"witness_id": witness(name), "name": name,
                                   "disposition": "published"})
                        }
                    })
                    .collect();
                row.to_string()
            })
            .collect();
        let folder = journal.join("health/offload");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("20261101.jsonl"), rows.join("\n") + "\n").unwrap();
    }

    const UPLOADED: &str = "offload_archive_v2";
    const BACK: &str = "offload_restore_v2";

    #[test]
    fn an_original_erased_from_a_recording_that_stays_goes_from_its_old_archives() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let original = entry(&["chronicle/20261101/macbook/090000_300/audio.flac"]);
        let whole = entry(&["chronicle/20261101/macbook/090000_300"]);
        let both: &[&str] = &["audio.flac", "screen.mov"];
        let first = [(UPLOADED, 1, 'a', both), (BACK, 2, 'a', both)];
        let audio = vec!["/stage/audio.flac".to_owned()];
        let old = BTreeMap::from([("a".repeat(64), audio.clone())]);
        ledger(journal, &first);
        let found = archive_paths(journal, &original).unwrap();
        assert_eq!((&found.paths, found.may_hold.len()), (&old, 0));

        // Offloaded again since: that archive is the recording's own copy now,
        // also once that came back.
        let since = solstone_core_time::parse_rfc3339(&original.trashed_at).unwrap();
        let since = u64::try_from(since.timestamp().as_second()).unwrap() + 60;
        let again = (UPLOADED, since, 'b', &["audio.flac"][..]);
        let back = (BACK, since + 60, 'b', &["audio.flac"][..]);
        for rows in [vec![again], vec![again, back]] {
            ledger(journal, &[&first[..], &rows[..]].concat());
            let found = archive_paths(journal, &original).unwrap();
            assert_eq!(found.paths, old);
            let later = BTreeMap::from([("b".repeat(64), audio.clone())]);
            assert_eq!(found.may_hold, later);
            let all = archive_paths(journal, &whole).unwrap();
            assert_eq!(all.paths[&"b".repeat(64)], audio);
            assert_eq!(all.paths[&"a".repeat(64)].len(), 2);
            assert_eq!(all.may_hold, BTreeMap::new());
        }
    }

    /// An upload is recorded before its offer is answered, and another file can
    /// take the name after. The record doesn't say which of them was erased, and
    /// an upload may be the only copy of the other.
    #[test]
    fn an_upload_that_may_be_of_another_file_is_not_the_erased_ones() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let original = entry(&["chronicle/20261101/macbook/090000_300/audio.flac"]);
        let whole = entry(&["chronicle/20261101/macbook/090000_300"]);
        let audio: &[&str] = &["audio.flac"];
        let place = |upload: char| {
            (
                upload.to_string().repeat(64),
                vec!["/stage/audio.flac".to_owned()],
            )
        };
        ledger(
            journal,
            &[(UPLOADED, 1, 'a', audio), (UPLOADED, 2, 'b', audio)],
        );
        let found = archive_paths(journal, &original).unwrap();
        assert_eq!(found.paths, BTreeMap::new());
        assert_eq!(found.may_hold, BTreeMap::from([place('a'), place('b')]));
        // The whole recording takes every one of them with it.
        let found = archive_paths(journal, &whole).unwrap();
        assert_eq!(found.paths, BTreeMap::from([place('a'), place('b')]));
        assert_eq!(found.may_hold, BTreeMap::new());

        // It came back after this one went to the trash, so it is of another.
        let trashed = solstone_core_time::parse_rfc3339(&original.trashed_at).unwrap();
        let trashed = u64::try_from(trashed.timestamp().as_second()).unwrap();
        ledger(
            journal,
            &[(UPLOADED, 1, 'a', audio), (BACK, trashed + 60, 'a', audio)],
        );
        let found = archive_paths(journal, &original).unwrap();
        assert_eq!(found.paths, BTreeMap::new());
        assert_eq!(found.may_hold, BTreeMap::from([place('a')]));
    }

    /// Restoring the journal can list an upload a second time, for a file that
    /// came back and was missing again. That line is the one that counts.
    #[test]
    fn an_upload_listed_again_stays_while_either_line_needs_it() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let original = entry(&["chronicle/20261101/macbook/090000_300/audio.flac"]);
        let audio: &[&str] = &["audio.flac"];
        let place = |upload: char| {
            (
                upload.to_string().repeat(64),
                vec!["/stage/audio.flac".to_owned()],
            )
        };
        let again = [
            (UPLOADED, 1, 'a', audio),
            (BACK, 2, 'a', audio),
            (UPLOADED, 3, 'a', audio),
        ];
        let listed_again = |after: &[(&str, u64, char, &[&str])]| {
            ledger(journal, &[&again[..], after].concat());
            let path = journal.join("health/offload/20261101.jsonl");
            let text = std::fs::read_to_string(&path).unwrap();
            let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
            // The same upload, under ids of the new line's own.
            lines[2] = lines[2]
                .replace(r#""manifest_id":"a""#, r#""manifest_id":"c""#)
                .replace(r#""witness_id":"a-"#, r#""witness_id":"c-"#);
            assert_ne!(lines[2], text.lines().nth(2).unwrap());
            std::fs::write(&path, lines.join("\n") + "\n").unwrap();
            archive_paths(journal, &original).unwrap()
        };
        // It counts as in the backup only, or another file took its place there.
        for (after, kept) in [
            (vec![], vec![place('a')]),
            (
                vec![(UPLOADED, 4, 'b', audio)],
                vec![place('a'), place('b')],
            ),
        ] {
            let found = listed_again(&after);
            assert_eq!(found.paths, BTreeMap::new());
            assert_eq!(found.may_hold, BTreeMap::from_iter(kept));
        }
        // It came back by that line too.
        let found = listed_again(&[(BACK, 4, 'c', audio)]);
        assert_eq!(found.paths, BTreeMap::from([place('a')]));
        assert_eq!(found.may_hold, BTreeMap::new());
    }

    #[test]
    fn every_way_the_helper_ends_has_a_state_and_a_pace() {
        assert_eq!(outcome(false, None, false), ("stopped", "stopped", true));
        assert_eq!(
            outcome(false, Some("open"), false),
            ("waiting", "offline", true)
        );
        assert_eq!(outcome(true, None, true), ("done", "", false));
        assert_eq!(
            outcome(false, Some("lock"), true),
            ("waiting", "busy", false)
        );
        assert_eq!(
            outcome(false, Some("open"), true),
            ("waiting", "offline", true)
        );
        assert_eq!(
            outcome(false, Some("stopped"), true),
            ("stopped", "stopped", true)
        );
        assert_eq!(
            outcome(false, Some("delete_refused"), true),
            ("stays", "refused", true)
        );
        assert_eq!(
            outcome(false, Some("residue"), true),
            ("stays", "residue", true)
        );
        assert_eq!(
            outcome(false, Some(erase_paths::FORGET_REFUSED), true),
            ("failed", "refused", true)
        );
        for other in [
            None,
            Some("list"),
            Some("find"),
            Some("rewrite"),
            Some("index"),
            Some("new"),
        ] {
            assert_eq!(
                outcome(false, other, true),
                ("failed", "error", true),
                "{other:?}"
            );
        }
    }

    #[test]
    fn only_clean_relative_paths_are_placed() {
        assert!(placeable(&entry(&[
            "chronicle/20261101/macbook/090000_300"
        ])));
        for bad in ["/abs", "a/../b", "a//b", "a\\b", "./a", ""] {
            assert!(!placeable(&entry(&[bad])), "{bad}");
        }
    }

    #[test]
    fn a_failed_try_waits_an_hour_doubling_to_a_day() {
        let hours = |attempts| (next_try(attempts) - Timestamp::now()).as_mins() as f64 / 60.0;
        assert!((hours(1) - 1.0).abs() < 0.05);
        assert!((hours(3) - 4.0).abs() < 0.05);
        assert!((hours(40) - 24.0).abs() < 0.05);
    }

    #[test]
    fn an_origin_backed_up_during_the_run_is_late_and_an_unread_listing_decides_nothing() {
        let at = "2026-11-15T12:00:00Z".parse::<Timestamp>().unwrap();
        let sent = [erase_paths::Origin {
            path: "/home/old/journal".into(),
            at,
        }];
        let before = json!([{"paths": ["/home/old/journal"], "time": "2026-11-14T00:00:00Z"}]);
        let during = json!([{"paths": ["/home/old/journal"], "time": "2026-11-15T12:30:00Z"}]);
        assert_eq!(
            after_run(&sent, Ok(before.as_array().unwrap().clone())),
            AfterRun::Quiet
        );
        assert_eq!(
            after_run(&sent, Ok(during.as_array().unwrap().clone())),
            AfterRun::Late(vec!["/home/old/journal".into()])
        );
        assert_eq!(
            after_run(&sent, Err("access".into())),
            AfterRun::Unread("access".into())
        );
        // An empty listing proves nothing quiet.
        assert_eq!(
            after_run(&sent, Ok(Vec::new())),
            AfterRun::Late(vec!["/home/old/journal".into()])
        );
    }

    #[test]
    fn idle_until_something_is_pending() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(status(temp.path()).state, "idle");
        assert_eq!(status(temp.path()).pending, 0);
    }
}

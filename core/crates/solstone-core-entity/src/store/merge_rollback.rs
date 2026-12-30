// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Before-images for the entity merge admitted by entity-trust. Records
//! written by older builds, including an undo's, recover the same way.
//! Recovery never overwrites an artifact changed since its last checkpoint.

use std::collections::BTreeMap;
#[cfg(unix)]
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    DetailedAtomicOutcome, DirEntry, DirEntryKind, FileLock, JournalSnapshot, LockOptions,
    SnapshotDirectory, SnapshotError, SnapshotFile, atomic_replace_detailed, capture_snapshot,
    contained_path, create_directory_with_mode, hold_lock, list_dir_entries, path_lexists,
    realpath_non_strict, remove_dir_all, remove_file, resolve_journal_path, restore_snapshot,
};

const RECOVERY: &str = "health/entity-merge-recovery";

#[derive(Debug, Default)]
pub(crate) struct MergeRollback {
    snapshots: Vec<JournalSnapshot>,
    locks: BTreeMap<PathBuf, FileLock>,
}

impl MergeRollback {
    pub(super) fn begin(journal: &Path) -> Result<Self, SnapshotError> {
        let rollback = Self::default();
        rollback.start(journal)?;
        Ok(rollback)
    }

    pub(super) fn start(&self, journal: &Path) -> Result<(), SnapshotError> {
        let root = recovery_root(journal)?;
        create_directory_with_mode(&root, 0o700).map_err(SnapshotError::Path)?;
        write_record(
            journal,
            "state.json",
            &json!({"source_committed":false,"snapshot_count":0}),
        )?;
        #[cfg(unix)]
        {
            solstone_core_journal_io::sync_dir(journal, "health").map_err(SnapshotError::Path)?;
            solstone_core_journal_io::sync_root(journal).map_err(SnapshotError::Path)?;
        }
        Ok(())
    }

    /// Keep the existing artifact owner's lock until commit or rollback.
    /// Hold `path`'s lock until the merge ends. Returns whether this call took
    /// it (false when it was already held).
    pub(super) fn lock_file(&mut self, path: &Path) -> Result<bool, SnapshotError> {
        if self.locks.contains_key(path) {
            return Ok(false);
        }
        let lock = hold_lock(path, LockOptions::default()).map_err(|error| failure(path, error))?;
        self.locks.insert(path.to_owned(), lock);
        Ok(true)
    }

    /// Release a lock taken only to read a file the merge then left alone.
    /// Every held lock is an open file, so keeping these would exhaust the
    /// process's file limit on a journal with many segments.
    pub(super) fn unlock_file(&mut self, path: &Path) {
        self.locks.remove(path);
    }

    pub(super) fn capture(&mut self, journal: &Path, path: &str) -> Result<(), SnapshotError> {
        let snapshot = capture_snapshot(journal, path)?;
        write_record(
            journal,
            &format!("{:08}.json", self.snapshots.len()),
            &snapshot_payload(&snapshot),
        )?;
        write_record(
            journal,
            "state.json",
            &json!({"source_committed":false,"snapshot_count":self.snapshots.len()+1}),
        )?;
        self.snapshots.push(snapshot);
        Ok(())
    }

    /// A crash before this checkpoint can require explicit conflict resolution;
    /// the before-images are already durable and must not be guessed away.
    pub(super) fn checkpoint(&self, journal: &Path) -> Result<(), SnapshotError> {
        let expected = self
            .snapshots
            .iter()
            .map(|snapshot| {
                capture_snapshot(journal, snapshot_path(snapshot))
                    .map(|current| fingerprint(&current))
            })
            .collect::<Result<Vec<_>, _>>()?;
        write_record(journal, "expected.json", &json!(expected))
    }

    pub(super) fn commit_source(
        &self,
        journal: &Path,
        operation: &str,
        report: &Value,
    ) -> Result<(), SnapshotError> {
        self.sync_sources(journal)?;
        write_record(
            journal,
            "state.json",
            &json!({"source_committed":true,"operation":operation,"report":report}),
        )
    }

    /// Ask search to read again everything this merge changed in the facets.
    pub(super) fn queue_for_search(&self, journal: &Path) {
        for snapshot in &self.snapshots {
            queue_facet_path(journal, snapshot_path(snapshot));
        }
    }

    pub(super) fn finish(&self, journal: &Path) -> Result<(), SnapshotError> {
        finish(journal)
    }

    pub(super) fn restore(&self, journal: &Path) -> Result<(), SnapshotError> {
        for snapshot in self.snapshots.iter().rev() {
            restore_snapshot(journal, snapshot)?;
        }
        self.sync_sources(journal)?;
        // Search may have read the half-merged journal, and then has dropped
        // the person put back.
        self.queue_for_search(journal);
        if let Err(error) = solstone_core_indexer_todo::enqueue_token(
            journal,
            solstone_core_indexer_todo::Token::EntitySearch,
        ) {
            log::warn!("entity merge: entity search couldn't be queued: {error}");
        }
        finish(journal)
    }

    fn sync_sources(&self, journal: &Path) -> Result<(), SnapshotError> {
        // Source writers sync file contents. Their ordinary atomic helpers do
        // not propagate parent sync failures, and removals do not sync parents.
        // Persist every affected namespace before discarding its before-image.
        #[cfg(unix)]
        {
            let mut directories = BTreeSet::new();
            for snapshot in &self.snapshots {
                let current = capture_snapshot(journal, snapshot_path(snapshot))?;
                collect_directories(&current, &mut directories);
                let mut ancestor = Path::new(snapshot_path(snapshot)).parent();
                while let Some(path) = ancestor {
                    let relative = journal_relative(path)?;
                    let relative = if relative.is_empty() { "." } else { &relative };
                    if relative == "." {
                        directories.insert(relative.to_owned());
                        break;
                    }
                    let full = contained_path(journal, relative).map_err(SnapshotError::Path)?;
                    if path_lexists(&full).map_err(SnapshotError::Path)? {
                        directories.insert(relative.to_owned());
                    }
                    ancestor = path.parent();
                }
            }
            let mut directories: Vec<_> = directories.into_iter().collect();
            directories.sort_by_key(|path| {
                std::cmp::Reverse(if path == "." {
                    0
                } else {
                    Path::new(path).components().count()
                })
            });
            for relative in directories {
                sync_source_directory(journal, &relative)?;
            }
        }
        #[cfg(not(unix))]
        let _ = journal;
        Ok(())
    }
}

#[cfg(unix)]
fn collect_directories(snapshot: &JournalSnapshot, directories: &mut BTreeSet<String>) {
    if let JournalSnapshot::Directory(directory) = snapshot {
        directories.insert(directory.path.clone());
        for child in &directory.entries {
            collect_directories(child, directories);
        }
    }
}

#[cfg(unix)]
fn sync_source_directory(journal: &Path, relative: &str) -> Result<(), SnapshotError> {
    #[cfg(test)]
    if FORCED_SOURCE_SYNC_FAILURE.with(|failure| failure.borrow().as_deref() == Some(relative)) {
        return Err(failure(
            Path::new(relative),
            "injected source directory sync failure",
        ));
    }
    if relative == "." {
        solstone_core_journal_io::sync_root(journal).map_err(SnapshotError::Path)
    } else {
        solstone_core_journal_io::sync_dir(journal, relative).map_err(SnapshotError::Path)
    }
}

#[cfg(all(test, unix))]
thread_local! {
    static FORCED_SOURCE_SYNC_FAILURE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, unix))]
pub(crate) fn with_source_sync_failure<T>(relative: &str, run: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            FORCED_SOURCE_SYNC_FAILURE.with(|failure| *failure.borrow_mut() = None);
        }
    }
    FORCED_SOURCE_SYNC_FAILURE.with(|failure| *failure.borrow_mut() = Some(relative.to_owned()));
    let _reset = Reset;
    run()
}

/// Whether an entity merge stopped partway and left a recovery record. It
/// takes no lock, so a busy journal answers at once; a caller that finds one
/// settles it under the entity trust lock.
pub fn entity_merge_recovery_pending(journal: &Path) -> bool {
    recovery_root(journal)
        .ok()
        .is_some_and(|root| path_lexists(&root).unwrap_or(true))
}

/// Settle an interrupted entity merge before another writer touches what it
/// captured, as merge itself does first. The caller holds the entity trust
/// lock. Returns the owner-readable reason when recovery can't finish.
pub fn recover_interrupted_entity_merge(journal: &Path) -> Result<(), String> {
    recover(journal)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Called by merge and by callers that settle an interrupted merge, while
/// entity-trust is held.
/// Returns a committed operation so a retry can return its existing result.
/// No source restoration occurs after the durable source-commit record.
#[expect(
    clippy::disallowed_methods,
    reason = "system internal: merge recovery removes its own before-images and partial copies"
)]
pub(super) fn recover(journal: &Path) -> Result<Option<Value>, SnapshotError> {
    let root = recovery_root(journal)?;
    if !path_lexists(&root).map_err(SnapshotError::Path)? {
        return Ok(None);
    }
    let entries = recovery_entries(&root)?;
    let state: Value = read_record(journal, &root.join("state.json"), Value::Null)?;
    if state.is_null() {
        if entries.is_empty() {
            remove_dir_all(journal, RECOVERY).map_err(SnapshotError::Path)?;
            return Ok(None);
        }
        return Err(failure(
            &root,
            "entity recovery state is missing or invalid; before-images retained",
        ));
    }
    if !state["source_committed"].is_boolean() {
        return Err(failure(
            &root,
            "entity recovery commit state is invalid; before-images retained",
        ));
    }
    if state.get("finished") == Some(&Value::Bool(true)) {
        finish(journal)?;
        return Ok((state.get("source_committed") == Some(&Value::Bool(true))).then_some(state));
    }
    if state.get("source_committed") == Some(&Value::Bool(true)) {
        // The interrupted operation committed its source changes; only the
        // search queue and the discovery cache removal may be missing.
        for entry in entries {
            match read_record::<Value>(journal, &entry.path, Value::Null) {
                Ok(record) => {
                    if let Some(path) = record.get("path").and_then(Value::as_str) {
                        queue_facet_path(journal, path);
                    }
                }
                // Never a reason to stop: every later delete and merge waits
                // for this one to finish.
                Err(error) => log::warn!("entity merge: a before-image couldn't be read: {error}"),
            }
        }
        super::merge::remove_discovery_cache(journal);
        finish(journal)?;
        return Ok(Some(state));
    }
    let mut paths = entries
        .into_iter()
        .map(|entry| entry.path)
        .collect::<Vec<_>>();
    paths.sort();
    let count = state["snapshot_count"]
        .as_u64()
        .ok_or_else(|| failure(&root, "invalid entity recovery snapshot count"))?;
    let mut rollback = MergeRollback::default();
    for path in paths {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.len() != 13
            || !name.ends_with(".json")
            || !name[..8].bytes().all(|byte| byte.is_ascii_digit())
        {
            continue;
        }
        if name != format!("{:08}.json", rollback.snapshots.len()) {
            return Err(failure(
                &path,
                "entity recovery before-image is missing; before-images retained",
            ));
        }
        let value: Value = read_record(journal, &path, Value::Null)?;
        let snapshot = snapshot_from_payload(&value).map_err(|error| failure(&path, error))?;
        validate_before_image(journal, &snapshot, None)?;
        let relative = snapshot_path(&snapshot);
        if !(relative.starts_with("entities/")
            || relative.starts_with("facets/")
            || (relative.starts_with("chronicle/")
                && (relative.ends_with("/talents/speaker_labels.json")
                    || relative.ends_with("/talents/speaker_corrections.json")
                    || relative.ends_with("/talents/owner_line_labels.json")))
            || relative == "logs/entity-merges.jsonl")
        {
            return Err(failure(&path, "invalid entity recovery source path"));
        }
        // Other domain trees are protected by entity-trust. Segment writers
        // own their per-file locks and may have run since the interruption.
        if relative.starts_with("chronicle/") {
            rollback.lock_file(&contained_path(journal, relative).map_err(SnapshotError::Path)?)?;
        }
        rollback.snapshots.push(snapshot);
    }
    if rollback.snapshots.len() as u64 != count {
        return Err(failure(
            &root,
            "entity recovery before-image count differs; before-images retained",
        ));
    }
    let expected: Vec<String> = read_record(journal, &root.join("expected.json"), Vec::new())?;
    if expected.len() > rollback.snapshots.len() {
        return Err(failure(
            &root,
            "entity recovery checkpoint exceeds before-image set",
        ));
    }
    // Validate the complete set first. A new child, missing file, changed mode,
    // or changed bytes all refuse before any artifact is restored.
    for (index, snapshot) in rollback.snapshots.iter().enumerate() {
        let path = snapshot_path(snapshot);
        let current = capture_snapshot(journal, path)?;
        let matches = expected.get(index).map_or_else(
            || current == *snapshot,
            |expected| fingerprint(&current) == *expected,
        );
        if !matches {
            return Err(failure(
                &root,
                format!(
                    "interrupted entity merge recovery conflicts at {path}; current data and before-images retained"
                ),
            ));
        }
    }
    rollback.restore(journal)?;
    Ok(None)
}

/// The JSON form of a before-image. Recovery compares fingerprints of this
/// form with ones written by earlier builds, so it must not change.
pub(super) fn snapshot_payload(snapshot: &JournalSnapshot) -> Value {
    match snapshot {
        JournalSnapshot::Missing { path } => serde_json::json!({"kind":"missing","path":path}),
        JournalSnapshot::File(file) => {
            serde_json::json!({"kind":"file","path":file.path,"bytes":file.bytes,"mode":file.mode})
        }
        JournalSnapshot::Directory(directory) => serde_json::json!({
            "kind":"directory",
            "path":directory.path,
            "entries":directory.entries.iter().map(snapshot_payload).collect::<Vec<_>>(),
        }),
    }
}

pub(super) fn snapshot_from_payload(value: &Value) -> Result<JournalSnapshot, String> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("recovery snapshot image is not an object"))?;
    let kind = optional_string(object, "kind", "recovery snapshot image missing kind")?;
    let path = optional_string(object, "path", "recovery snapshot image missing path")?;
    match kind {
        "missing" => Ok(JournalSnapshot::Missing {
            path: path.to_owned(),
        }),
        "file" => {
            let bytes = required_array(
                object,
                "bytes",
                "recovery snapshot file missing bytes",
                "recovery snapshot file bytes is not a list",
            )?
            .iter()
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|value| u8::try_from(value).ok())
                    .ok_or_else(|| invalid("recovery snapshot file bytes are invalid"))
            })
            .collect::<Result<Vec<_>, _>>()?;
            let mode = object
                .get("mode")
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| invalid("recovery snapshot file missing mode"))?;
            Ok(JournalSnapshot::File(SnapshotFile {
                path: path.to_owned(),
                bytes,
                mode,
            }))
        }
        "directory" => {
            let entries = required_array(
                object,
                "entries",
                "recovery snapshot directory missing entries",
                "recovery snapshot directory entries is not a list",
            )?
            .iter()
            .map(snapshot_from_payload)
            .collect::<Result<Vec<_>, _>>()?;
            Ok(JournalSnapshot::Directory(SnapshotDirectory {
                path: path.to_owned(),
                entries,
            }))
        }
        _ => Err(invalid("recovery snapshot image has unknown kind")),
    }
}
fn optional_string<'a>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
    missing: &str,
) -> Result<&'a str, String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(missing))
}
fn required_array<'a>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
    missing: &str,
    invalid_message: &str,
) -> Result<&'a Vec<Value>, String> {
    object
        .get(key)
        .ok_or_else(|| invalid(missing))?
        .as_array()
        .ok_or_else(|| invalid(invalid_message))
}
fn invalid(message: &str) -> String {
    message.to_owned()
}

fn snapshot_path(snapshot: &JournalSnapshot) -> &str {
    match snapshot {
        JournalSnapshot::Missing { path } => path,
        JournalSnapshot::File(file) => &file.path,
        JournalSnapshot::Directory(directory) => &directory.path,
    }
}

pub(super) fn fingerprint(snapshot: &JournalSnapshot) -> String {
    format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&snapshot_payload(snapshot)).expect("snapshot JSON serializes")
        )
    )
}

fn write_record(journal: &Path, name: &str, value: &Value) -> Result<(), SnapshotError> {
    let path = recovery_root(journal)?.join(name);
    let bytes = serde_json::to_vec(value).map_err(|error| failure(&path, error))?;
    match atomic_replace_detailed(&path, &bytes, 0o600).map_err(|error| failure(&path, error))? {
        DetailedAtomicOutcome::Published => {}
        outcome => {
            return Err(failure(
                &path,
                format!("entity recovery publication uncertain: {outcome:?}"),
            ));
        }
    }
    Ok(())
}

/// Queue one captured path for search, if it is a facet's.
fn queue_facet_path(journal: &Path, path: &str) {
    if path.starts_with("facets/")
        && let Err(error) = solstone_core_indexer_todo::enqueue_path(journal, Path::new(path))
    {
        log::warn!("entity merge: {path} couldn't be queued for search: {error}");
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "system internal: merge recovery removes its own before-images and partial copies"
)]
fn finish(journal: &Path) -> Result<(), SnapshotError> {
    // Keep the terminal marker until all before-images have been removed. An
    // interrupted cleanup must never turn a committed operation into rollback.
    let root = recovery_root(journal)?;
    let mut state: Value = read_record(
        journal,
        &root.join("state.json"),
        json!({"source_committed":false}),
    )?;
    state["finished"] = json!(true);
    write_record(journal, "state.json", &state)?;
    super::write::retire_obsolete_identity_map_cache(journal)
        .map_err(|error| failure(&root, error))?;
    let entries = recovery_entries(&root)?;
    for entry in entries {
        if entry.name != "state.json" {
            remove_file(
                journal,
                &format!("{RECOVERY}/{}", entry.name.to_string_lossy()),
            )
            .map_err(SnapshotError::Path)?;
        }
    }
    #[cfg(unix)]
    solstone_core_journal_io::sync_dir(journal, RECOVERY).map_err(SnapshotError::Path)?;
    remove_file(journal, &format!("{RECOVERY}/state.json")).map_err(SnapshotError::Path)?;
    remove_dir_all(journal, RECOVERY).map_err(SnapshotError::Path)?;
    #[cfg(unix)]
    solstone_core_journal_io::sync_dir(journal, "health").map_err(SnapshotError::Path)?;
    Ok(())
}

fn recovery_entries(root: &Path) -> Result<Vec<DirEntry>, SnapshotError> {
    let entries = list_dir_entries(root).map_err(SnapshotError::Path)?;
    for entry in &entries {
        let name = entry
            .name
            .to_str()
            .ok_or_else(|| failure(root, "invalid entity recovery filename"))?;
        if entry.kind != DirEntryKind::File
            || !(name == "state.json"
                || name == "expected.json"
                || (name.len() == 13
                    && name.ends_with(".json")
                    && name[..8].bytes().all(|byte| byte.is_ascii_digit())))
        {
            return Err(failure(
                root,
                "unexpected entity recovery artifact; evidence retained",
            ));
        }
    }
    Ok(entries)
}

fn recovery_root(journal: &Path) -> Result<PathBuf, SnapshotError> {
    // Check the lexical path too: contained_path resolves in-journal symlinks.
    for relative in ["health", RECOVERY] {
        let path = resolve_journal_path(journal, relative).map_err(SnapshotError::Path)?;
        let parent = path
            .parent()
            .ok_or_else(|| failure(&path, "invalid entity recovery path"))?;
        if let Some(entry) = list_dir_entries(parent)
            .map_err(SnapshotError::Path)?
            .into_iter()
            .find(|entry| Some(entry.name.as_os_str()) == path.file_name())
            && entry.kind != DirEntryKind::Directory
        {
            return Err(failure(
                &path,
                "entity recovery path is not an ordinary directory",
            ));
        }
    }
    contained_path(journal, RECOVERY).map_err(SnapshotError::Path)
}

pub(super) fn validate_before_image(
    journal: &Path,
    snapshot: &JournalSnapshot,
    parent: Option<&str>,
) -> Result<(), SnapshotError> {
    let relative = snapshot_path(snapshot);
    resolve_journal_path(journal, relative).map_err(SnapshotError::Path)?;
    if parent.is_some_and(|parent| {
        !relative
            .strip_prefix(parent)
            .is_some_and(|suffix| suffix.starts_with('/'))
    }) {
        return Err(failure(
            Path::new(relative),
            "entity recovery child is outside its before-image parent",
        ));
    }
    match snapshot {
        JournalSnapshot::Directory(directory) => {
            for child in &directory.entries {
                validate_before_image(journal, child, Some(relative))?;
            }
        }
        JournalSnapshot::File(file) if file.mode > 0o777 => {
            return Err(failure(
                Path::new(relative),
                "invalid entity recovery file mode",
            ));
        }
        _ => {}
    }
    Ok(())
}

fn read_record<T: serde::de::DeserializeOwned>(
    journal: &Path,
    path: &Path,
    absent: T,
) -> Result<T, SnapshotError> {
    let root = realpath_non_strict(journal).map_err(SnapshotError::Path)?;
    let relative = path
        .strip_prefix(&root)
        .map_err(|_| failure(path, "invalid entity recovery record path"))?;
    let relative = journal_relative(relative)?;
    match capture_snapshot(journal, &relative)? {
        JournalSnapshot::Missing { .. } => Ok(absent),
        JournalSnapshot::File(file) => {
            serde_json::from_slice(&file.bytes).map_err(|error| failure(path, error))
        }
        _ => Err(failure(
            path,
            "entity recovery record is not an ordinary file",
        )),
    }
}

pub(super) fn journal_relative(path: &Path) -> Result<String, SnapshotError> {
    path.components()
        .map(|component| {
            component
                .as_os_str()
                .to_str()
                .ok_or_else(|| failure(path, "non-UTF-8 recovery path"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|components| components.join("/"))
}

fn failure(path: &Path, error: impl std::fmt::Display) -> SnapshotError {
    SnapshotError::Io {
        path: path.to_owned(),
        source: std::io::Error::other(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)]

    use super::*;

    #[test]
    fn recovery_records_roundtrip_through_native_paths() {
        let journal = std::env::temp_dir().join(format!(
            "entity-recovery-native-path-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&journal).unwrap();
        let journal = std::fs::canonicalize(journal).unwrap();
        let rollback = MergeRollback::begin(&journal).unwrap();
        let path = journal
            .join("health")
            .join("entity-merge-recovery")
            .join("state.json");
        let state: Value = read_record(&journal, &path, Value::Null).unwrap();
        assert_eq!(state["source_committed"], false);
        assert_eq!(state["snapshot_count"], 0);
        rollback.finish(&journal).unwrap();
        assert!(!journal.join(RECOVERY).exists());
        std::fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn the_segments_phase_holds_locks_only_on_files_it_changes() {
        let journal =
            std::env::temp_dir().join(format!("entity-merge-segment-locks-{}", std::process::id()));
        std::fs::create_dir_all(&journal).unwrap();
        let journal = std::fs::canonicalize(journal).unwrap();
        // `sam` is part of `samantha_ortiz`: 40 segments name only the
        // longer id, and two name `sam` itself.
        for minute in 0..42 {
            let speaker = if minute < 2 { "sam" } else { "samantha_ortiz" };
            let dir = journal.join(format!("chronicle/20260102/08{minute:02}00_300/talents"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("speaker_labels.json"),
                format!(r#"{{"labels":[{{"speaker":"{speaker}"}}]}}"#),
            )
            .unwrap();
        }
        let mut rollback = MergeRollback::begin(&journal).unwrap();
        let stats = super::super::merge::merge_segment_labels(
            &journal,
            "sam",
            "samantha_ortiz",
            Some(&mut rollback),
            None,
        )
        .unwrap();
        assert_eq!(stats.labels_rewritten, 2);
        assert_eq!(rollback.locks.len(), 2);
        rollback.finish(&journal).unwrap();
        std::fs::remove_dir_all(journal).unwrap();
    }
    #[test]
    fn an_interrupted_merge_restores_owner_line_labels_and_clears_its_record() {
        let journal =
            std::env::temp_dir().join(format!("entity-merge-owner-lines-{}", std::process::id()));
        let talents = journal.join("chronicle/20260102/080000_300/talents");
        std::fs::create_dir_all(&talents).unwrap();
        let journal = std::fs::canonicalize(journal).unwrap();
        let path = talents.join("owner_line_labels.json");
        let before = format!(
            r#"{{"version":1,"entries":[{{"source":"audio","sentence_id":1,"start":null,"text_sha256":"{}","speaker":"sam","set_at":"2026-10-31T12:00:00Z"}}]}}"#,
            "a".repeat(64)
        );
        std::fs::write(&path, &before).unwrap();
        let mut rollback = MergeRollback::begin(&journal).unwrap();
        let stats = super::super::merge::merge_segment_labels(
            &journal,
            "sam",
            "samantha_ortiz",
            Some(&mut rollback),
            None,
        )
        .unwrap();
        assert_eq!(stats.files_scanned, 1);
        rollback.checkpoint(&journal).unwrap();
        // The process stops here: the record and the rewritten file remain.
        drop(rollback);
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("samantha_ortiz")
        );
        assert!(entity_merge_recovery_pending(&journal));

        recover_interrupted_entity_merge(&journal).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        assert!(!entity_merge_recovery_pending(&journal));
        std::fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn a_before_image_keeps_the_form_earlier_builds_fingerprinted() {
        let snapshot = JournalSnapshot::Directory(SnapshotDirectory {
            path: "entities/ada".to_owned(),
            entries: vec![
                JournalSnapshot::File(SnapshotFile {
                    path: "entities/ada/entity.json".to_owned(),
                    bytes: b"{}".to_vec(),
                    mode: 0o600,
                }),
                JournalSnapshot::Missing {
                    path: "entities/ada/voiceprints.npz".to_owned(),
                },
            ],
        });
        let value = snapshot_payload(&snapshot);
        assert_eq!(
            serde_json::to_string(&value).unwrap(),
            r#"{"kind":"directory","path":"entities/ada","entries":[{"kind":"file","path":"entities/ada/entity.json","bytes":[123,125],"mode":384},{"kind":"missing","path":"entities/ada/voiceprints.npz"}]}"#
        );
        assert_eq!(snapshot_from_payload(&value).unwrap(), snapshot);
        assert!(snapshot_from_payload(&serde_json::json!({"kind":"file","path":"x"})).is_err());
    }

    #[test]
    fn finish_retires_obsolete_cache_and_retries_cleanly_after_obstruction() {
        let journal = std::env::temp_dir().join(format!(
            "entity-recovery-cache-retire-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&journal);
        std::fs::create_dir_all(journal.join("entities")).unwrap();
        let journal = std::fs::canonicalize(journal).unwrap();
        let cache = journal.join("entities/.identity-map-cache.json");

        // Normal finish removes stale cache without creating indexer/todo.
        std::fs::write(&cache, br#"{"schema_version":1,"resolved":{}}"#).unwrap();
        let rollback = MergeRollback::begin(&journal).unwrap();
        rollback.finish(&journal).unwrap();
        assert!(!cache.exists());
        assert!(!journal.join(RECOVERY).exists());
        assert!(!journal.join("indexer/todo").exists());

        // Obstructed cache fails closed after recording `finished: true`, then
        // replacing the obstruction with a stale cache file retries cleanly.
        std::fs::create_dir_all(&cache).unwrap();
        let rollback = MergeRollback::begin(&journal).unwrap();
        assert!(rollback.finish(&journal).is_err());
        assert!(journal.join(RECOVERY).exists());
        let state: Value = read_record(
            &journal,
            &journal.join(RECOVERY).join("state.json"),
            Value::Null,
        )
        .unwrap();
        assert_eq!(state["finished"], true);

        std::fs::remove_dir(&cache).unwrap();
        std::fs::write(&cache, br#"{"schema_version":1,"resolved":{}}"#).unwrap();
        recover_interrupted_entity_merge(&journal).unwrap();
        assert!(!cache.exists());
        assert!(!journal.join(RECOVERY).exists());
        assert!(!journal.join("indexer/todo").exists());
        std::fs::remove_dir_all(journal).unwrap();
    }
}

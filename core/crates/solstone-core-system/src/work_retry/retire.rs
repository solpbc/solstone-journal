// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Housekeeping retirement of inert `health/work-retry` records, legacy per-unit
//! lock sidecars, and orphaned execution claims.

use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use solstone_core_journal_io::{
    FlatDirectory as BoundDir, list_flat_directory_matching as list_bound_dir_matching,
    open_flat_directory_bound as open_bound_dir,
};
use solstone_core_journal_io::{
    FlatDirectoryEntry, JournalEntryKind, JournalRoot, LockOptions, ObjectIdentity, Removed,
    hold_lock, lock_is_held_by_any, read_only_locks_enabled, remove_file_immediate,
};
#[cfg(windows)]
use solstone_core_journal_io::{
    WindowsFlatDirectory as BoundDir,
    list_windows_flat_directory_matching as list_bound_dir_matching,
    open_windows_flat_directory_bound as open_bound_dir,
};

use super::{Record, Unit, execution_claims_lock_base, input_cause, read, records_lock_base};

const CLASS2_MIN_AGE_MS: i64 = 86_400_000;
const RECORD_BATCH_SIZE: usize = 32;
const CLAIM_BATCH_SIZE: usize = 64;
const TALENTS_LIST_BUDGET: usize = 1024;

/// Counts collected during one `health/work-retry` cleanup pass.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RetireReport {
    pub records_removed: usize,
    pub legacy_locks_removed: usize,
    pub stale_claims_removed: usize,
    pub skipped_locked: usize,
    pub unreadable: usize,
    pub remove_errors: usize,
}

impl RetireReport {
    pub fn is_empty(&self) -> bool {
        self.records_removed == 0
            && self.legacy_locks_removed == 0
            && self.stale_claims_removed == 0
            && self.skipped_locked == 0
            && self.unreadable == 0
            && self.remove_errors == 0
    }

    pub fn has_issues(&self) -> bool {
        self.unreadable > 0 || self.remove_errors > 0
    }
}

/// Typed halt or operational failure from `retire_inert*`, preserving partial
/// counts for any work already completed before stopping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RetireError {
    Cancelled {
        message: String,
        report: RetireReport,
    },
    Failed {
        message: String,
        report: RetireReport,
    },
}

impl RetireError {
    pub fn report(&self) -> &RetireReport {
        match self {
            Self::Cancelled { report, .. } | Self::Failed { report, .. } => report,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Cancelled { message, .. } | Self::Failed { message, .. } => message,
        }
    }
}

impl fmt::Display for RetireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

/// Retire inert `documents` retry records, unlocked legacy per-unit lock
/// sidecars, and unlocked stale execution claims using the current wall clock.
pub fn retire_inert_checked(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<RetireReport, RetireError> {
    retire_inert_at_checked(journal, jiff::Timestamp::now().as_millisecond(), checkpoint)
}

/// Retire inert `documents` retry records, unlocked legacy per-unit lock
/// sidecars, and unlocked stale execution claims relative to `now_ms`.
pub fn retire_inert_at_checked(
    journal: &Path,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<RetireReport, RetireError> {
    let mut report = RetireReport::default();
    if read_only_locks_enabled() {
        return Ok(report);
    }
    check(checkpoint, &report)?;

    let root = JournalRoot::open(journal).map_err(|error| RetireError::Failed {
        message: error.to_string(),
        report: report.clone(),
    })?;
    let canonical_journal = root.canonical_path();

    let Some(health_bound) = open_bound_dir(&root, OsStr::new("health"), canonical_journal)
        .map_err(|error| RetireError::Failed {
            message: error.to_string(),
            report: report.clone(),
        })?
    else {
        return Ok(report);
    };
    let health_diag = canonical_journal.join("health");
    let Some(work_retry_bound) =
        open_bound_dir(&health_bound, OsStr::new("work-retry"), &health_diag).map_err(|error| {
            RetireError::Failed {
                message: error.to_string(),
                report: report.clone(),
            }
        })?
    else {
        return Ok(report);
    };
    let work_retry_dir = health_diag.join("work-retry");
    revalidate_bound_dir(&work_retry_bound).map_err(|error| RetireError::Failed {
        message: error,
        report: report.clone(),
    })?;

    let entries = std::fs::read_dir(&work_retry_dir).map_err(|error| RetireError::Failed {
        message: error.to_string(),
        report: report.clone(),
    })?;

    // Pass 1: stream `health/work-retry/` in O(1) memory. Legacy lock sidecars
    // are probed and unlinked inline; inert `.json` records are checked outside
    // `records.lock` and flushed in small batches under `records.lock`.
    let mut pending_records: Vec<(String, Record)> = Vec::new();
    for entry in entries {
        check(checkpoint, &report)?;
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                report.unreadable += 1;
                continue;
            }
        };
        let Ok(file_type) = entry.file_type() else {
            report.unreadable += 1;
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };

        if let Some(base_name) = legacy_lock_base_name(name) {
            let lock_base = work_retry_dir.join(base_name);
            let entry_path = work_retry_dir.join(name);
            match lock_is_held_by_any(&lock_base) {
                Ok(true) => report.skipped_locked += 1,
                Ok(false) => {
                    if revalidate_bound_dir(&work_retry_bound).is_err() {
                        report.unreadable += 1;
                        continue;
                    }
                    match unlink_system_file(&entry_path) {
                        Ok(Removed::Unlinked) => report.legacy_locks_removed += 1,
                        Ok(Removed::AlreadyAbsent) => {}
                        Err(_) => report.remove_errors += 1,
                    }
                }
                Err(_) => report.unreadable += 1,
            }
            continue;
        }

        let Some(id) = record_json_id(name) else {
            continue;
        };
        match read(canonical_journal, id) {
            Err(_) => report.unreadable += 1,
            Ok(None) => {}
            Ok(Some(record)) => {
                if is_inert_class1(&record) {
                    pending_records.push((id.to_owned(), record));
                } else if is_inert_class2_candidate(&record, now_ms) {
                    match documents_output_absent(&root, &record.unit) {
                        Ok(true) => pending_records.push((id.to_owned(), record)),
                        Ok(false) => {}
                        Err(_) => report.unreadable += 1,
                    }
                }
            }
        }
        if pending_records.len() >= RECORD_BATCH_SIZE {
            flush_record_batch(
                canonical_journal,
                &work_retry_bound,
                &work_retry_dir,
                now_ms,
                &mut pending_records,
                checkpoint,
                &mut report,
            )?;
        }
    }
    if !pending_records.is_empty() {
        flush_record_batch(
            canonical_journal,
            &work_retry_bound,
            &work_retry_dir,
            now_ms,
            &mut pending_records,
            checkpoint,
            &mut report,
        )?;
    }

    // Pass 2: validate and stream `health/work-retry/claims/` in bounded chunks
    // under `execution-claims.lock`.
    check(checkpoint, &report)?;
    let claims_bound =
        match open_bound_dir(&work_retry_bound, OsStr::new("claims"), &work_retry_dir) {
            Ok(Some(bound)) => bound,
            Ok(None) => return Ok(report),
            Err(_) => {
                report.unreadable += 1;
                return Ok(report);
            }
        };
    let claims_dir = work_retry_dir.join("claims");
    let claim_entries = match std::fs::read_dir(&claims_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(report),
        Err(_) => {
            report.unreadable += 1;
            return Ok(report);
        }
    };

    let mut pending_claims: Vec<String> = Vec::new();
    for entry in claim_entries {
        check(checkpoint, &report)?;
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                report.unreadable += 1;
                continue;
            }
        };
        let Ok(file_type) = entry.file_type() else {
            report.unreadable += 1;
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if execution_lock_base_name(name).is_none() {
            continue;
        }
        pending_claims.push(name.to_owned());
        if pending_claims.len() >= CLAIM_BATCH_SIZE {
            flush_claim_batch(
                canonical_journal,
                &claims_bound,
                &claims_dir,
                &mut pending_claims,
                checkpoint,
                &mut report,
            )?;
        }
    }
    if !pending_claims.is_empty() {
        flush_claim_batch(
            canonical_journal,
            &claims_bound,
            &claims_dir,
            &mut pending_claims,
            checkpoint,
            &mut report,
        )?;
    }

    Ok(report)
}

fn check(
    checkpoint: &dyn Fn() -> Result<(), String>,
    report: &RetireReport,
) -> Result<(), RetireError> {
    checkpoint().map_err(|message| RetireError::Cancelled {
        message,
        report: report.clone(),
    })
}

fn flush_record_batch(
    journal: &Path,
    work_retry_bound: &BoundDir,
    work_retry_dir: &Path,
    now_ms: i64,
    pending: &mut Vec<(String, Record)>,
    checkpoint: &dyn Fn() -> Result<(), String>,
    report: &mut RetireReport,
) -> Result<(), RetireError> {
    check(checkpoint, report)?;
    let _lock = hold_lock(records_lock_base(journal), LockOptions::default()).map_err(|error| {
        RetireError::Failed {
            message: error.to_string(),
            report: report.clone(),
        }
    })?;
    check(checkpoint, report)?;
    revalidate_bound_dir(work_retry_bound).map_err(|message| RetireError::Failed {
        message,
        report: report.clone(),
    })?;

    for (id, snapshot) in pending.drain(..) {
        check(checkpoint, report)?;
        match read(journal, &id) {
            Ok(None) => continue,
            Err(_) => {
                report.unreadable += 1;
                continue;
            }
            Ok(Some(current)) => {
                let eligible = is_inert_class1(&current)
                    || (is_inert_class2_candidate(&current, now_ms) && current == snapshot);
                if !eligible {
                    continue;
                }
            }
        }
        let record_path = work_retry_dir.join(format!("{id}.json"));
        match unlink_system_file(&record_path) {
            Ok(Removed::Unlinked) => report.records_removed += 1,
            Ok(Removed::AlreadyAbsent) => {}
            Err(_) => report.remove_errors += 1,
        }
    }
    Ok(())
}

fn flush_claim_batch(
    journal: &Path,
    claims_bound: &BoundDir,
    claims_dir: &Path,
    pending: &mut Vec<String>,
    checkpoint: &dyn Fn() -> Result<(), String>,
    report: &mut RetireReport,
) -> Result<(), RetireError> {
    check(checkpoint, report)?;
    let _coord = hold_lock(execution_claims_lock_base(journal), LockOptions::default()).map_err(
        |error| RetireError::Failed {
            message: error.to_string(),
            report: report.clone(),
        },
    )?;
    check(checkpoint, report)?;
    revalidate_bound_dir(claims_bound).map_err(|message| RetireError::Failed {
        message,
        report: report.clone(),
    })?;

    for name in pending.drain(..) {
        check(checkpoint, report)?;
        let Some(base_name) = execution_lock_base_name(&name) else {
            continue;
        };
        let lock_base = claims_dir.join(base_name);
        let entry_path = claims_dir.join(&name);
        match lock_is_held_by_any(&lock_base) {
            Ok(true) => report.skipped_locked += 1,
            Ok(false) => match unlink_system_file(&entry_path) {
                Ok(Removed::Unlinked) => report.stale_claims_removed += 1,
                Ok(Removed::AlreadyAbsent) => {}
                Err(_) => report.remove_errors += 1,
            },
            Err(_) => report.unreadable += 1,
        }
    }
    Ok(())
}

fn is_hex_64(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn record_json_id(name: &str) -> Option<&str> {
    let id = name.strip_suffix(".json")?;
    is_hex_64(id).then_some(id)
}

fn legacy_lock_base_name(name: &str) -> Option<&str> {
    if let Some(id) = name.strip_suffix(".json.lock") {
        return is_hex_64(id).then(|| name.strip_suffix(".lock").unwrap());
    }
    execution_lock_base_name(name)
}

fn execution_lock_base_name(name: &str) -> Option<&str> {
    let id = name.strip_suffix(".execution.lock")?;
    is_hex_64(id).then(|| name.strip_suffix(".lock").unwrap())
}

fn has_inert_base_shape(record: &Record) -> bool {
    let Unit::Segment { stream, talent, .. } = &record.unit else {
        return false;
    };
    let consumed_is_inert = if stream == "import.document" {
        record.consumed.len() == 1 && record.consumed.contains(&input_cause(&record.input))
    } else {
        record.consumed.contains(&input_cause(&record.input))
            && record.consumed.iter().all(|cause| {
                cause
                    .strip_prefix("input:")
                    .is_some_and(|rest| !rest.is_empty())
            })
    };
    talent == "documents"
        && !record.held
        && record.next_retry_ms.is_none()
        && record.owner.is_none()
        && record.attempt.is_none()
        && record.attempt_added_causes.is_empty()
        && record.attempt_prior_input.is_none()
        && consumed_is_inert
}

fn is_inert_class1(record: &Record) -> bool {
    has_inert_base_shape(record) && record.failure_count == 0 && record.first_failure_ms.is_none()
}

fn is_inert_class2_candidate(record: &Record, now_ms: i64) -> bool {
    if !has_inert_base_shape(record) {
        return false;
    }
    let Unit::Segment { stream, .. } = &record.unit else {
        return false;
    };
    record.failure_count >= 1
        && record.reason == "talent_unfinished"
        && stream != "import.document"
        && record
            .first_failure_ms
            .is_some_and(|ms| now_ms >= ms && now_ms.saturating_sub(ms) >= CLASS2_MIN_AGE_MS)
}

fn dir_identity(dir: &BoundDir) -> ObjectIdentity {
    #[cfg(unix)]
    {
        dir.identity()
    }
    #[cfg(windows)]
    {
        dir.object_identity()
    }
}

fn revalidate_bound_dir(dir: &BoundDir) -> Result<(), String> {
    #[cfg(unix)]
    {
        dir.revalidate().map_err(|error| error.to_string())
    }
    #[cfg(windows)]
    {
        dir.revalidate_bound().map_err(|error| error.to_string())
    }
}

fn open_relative_bound(
    root: &JournalRoot,
    components: &[&str],
) -> Result<Option<(BoundDir, PathBuf)>, String> {
    root.revalidate().map_err(|error| error.to_string())?;
    let mut current: Option<BoundDir> = None;
    let mut diagnostic = root.canonical_path().to_path_buf();
    for component in components {
        let name = OsStr::new(component);
        let next = match &current {
            Some(parent) => open_bound_dir(parent, name, &diagnostic),
            None => open_bound_dir(root, name, &diagnostic),
        }
        .map_err(|error| error.to_string())?;
        let Some(dir) = next else {
            return Ok(None);
        };
        diagnostic.push(component);
        current = Some(dir);
    }
    Ok(current.map(|dir| (dir, diagnostic)))
}

fn is_prior_documents_json_name(file: &str) -> bool {
    let folded = file.to_uppercase();
    folded == "DOCUMENTS.JSON" || folded.starts_with("DOCUMENTS.JSON.")
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DocumentsAbsentHookStage {
    AfterSegmentList,
    AfterTalentsList,
}

#[cfg(test)]
type DocumentsAbsentHook = Box<dyn FnMut(DocumentsAbsentHookStage)>;

#[cfg(test)]
std::thread_local! {
    static TEST_DOCUMENTS_ABSENT_HOOK: std::cell::RefCell<Option<DocumentsAbsentHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn fire_documents_absent_hook(stage: DocumentsAbsentHookStage) {
    TEST_DOCUMENTS_ABSENT_HOOK.with(|slot| {
        if let Some(callback) = slot.borrow_mut().as_mut() {
            callback(stage);
        }
    });
}

fn scan_segment_talents(directory: &BoundDir) -> Result<Option<FlatDirectoryEntry>, String> {
    let entries = solstone_core_segment::list_segment_inventory(
        directory,
        |name| name.to_str().is_none_or(|s| s.to_uppercase() == "TALENTS"),
        solstone_core_journal_io::UnmatchedEntryPolicy::Skip,
    )?;

    let mut canonical = None;
    for entry in entries {
        let spelling = entry
            .name
            .to_str()
            .ok_or_else(|| "segment directory entry name is not UTF-8".to_owned())?;
        if spelling != "talents" {
            return Err("non-canonical talents directory spelling".into());
        }
        if canonical.replace(entry).is_some() {
            return Err("segment directory inventory changed".into());
        }
    }
    Ok(canonical)
}

fn scan_prior_documents_outputs(directory: &BoundDir) -> Result<Vec<FlatDirectoryEntry>, String> {
    let entries: Vec<FlatDirectoryEntry> =
        list_bound_dir_matching(directory, TALENTS_LIST_BUDGET, |entry_name| {
            entry_name.to_str().is_none_or(is_prior_documents_json_name)
        })
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "talents directory inventory exceeds budget".to_owned())?;

    for entry in &entries {
        entry
            .name
            .to_str()
            .ok_or_else(|| "talent output name is not UTF-8".to_owned())?;
    }
    Ok(entries)
}

/// Confirm prior `documents` JSON output is absent under `root`, mirroring
/// `conditional_segment::output_absent` (no-follow bound traversal, bounded
/// segment and talent listings, UTF-8 checks, non-canonical `TALENTS` refusal, Unicode case-folding on
/// `DOCUMENTS.JSON` / `DOCUMENTS.JSON.*`, ignoring pre-native `documents.md`,
/// and post-list identity/inventory stability recheck).
fn documents_output_absent(root: &JournalRoot, unit: &Unit) -> Result<bool, String> {
    let Unit::Segment {
        day,
        stream,
        segment,
        direct,
        ..
    } = unit
    else {
        return Ok(false);
    };
    let components: Vec<&str> = if *direct {
        vec!["chronicle", day.as_str(), segment.as_str()]
    } else {
        vec!["chronicle", day.as_str(), stream.as_str(), segment.as_str()]
    };

    let Some((directory, segment_diag)) = open_relative_bound(root, &components)? else {
        root.revalidate().map_err(|error| error.to_string())?;
        return Ok(true);
    };
    let talents_entry = scan_segment_talents(&directory)?;
    #[cfg(test)]
    fire_documents_absent_hook(DocumentsAbsentHookStage::AfterSegmentList);

    let mut absent = true;
    let talent_directory = if let Some(entry) = talents_entry {
        if entry.kind != JournalEntryKind::Directory {
            return Err("talents entry is not a directory".into());
        }
        let child = open_bound_dir(&directory, &entry.name, &segment_diag)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "talents directory disappeared".to_owned())?;
        if !child.matches_entry(&entry) {
            return Err("talents directory changed".into());
        }
        let matching_children = scan_prior_documents_outputs(&child)?;
        absent = matching_children.is_empty();
        #[cfg(test)]
        fire_documents_absent_hook(DocumentsAbsentHookStage::AfterTalentsList);
        Some((child, matching_children))
    } else {
        None
    };

    let Some((rebound, _)) = open_relative_bound(root, &components)? else {
        return Err("segment directory disappeared".into());
    };
    if dir_identity(&directory) != dir_identity(&rebound) {
        return Err("segment directory inventory changed".into());
    }
    let dir_talents = scan_segment_talents(&directory)?;
    let rebound_talents = scan_segment_talents(&rebound)?;
    let talents_stable = match &talent_directory {
        Some((child, _)) => {
            matches!(&dir_talents, Some(entry) if child.matches_entry(entry))
                && matches!(&rebound_talents, Some(entry) if child.matches_entry(entry))
        }
        None => dir_talents.is_none() && rebound_talents.is_none(),
    };
    if !talents_stable {
        return Err("segment directory inventory changed".into());
    }

    if let Some((child, matching_children)) = talent_directory {
        let mut talent_components = components.clone();
        talent_components.push("talents");
        let Some((current, _)) = open_relative_bound(root, &talent_components)? else {
            return Err("talents directory disappeared".into());
        };
        if dir_identity(&child) != dir_identity(&current) {
            return Err("talents directory inventory changed".into());
        }
        let current_from_child = scan_prior_documents_outputs(&child)?;
        let current_from_rebound = scan_prior_documents_outputs(&current)?;
        if current_from_child != matching_children || current_from_rebound != matching_children {
            return Err("talents directory inventory changed".into());
        }
    }

    root.revalidate().map_err(|error| error.to_string())?;
    Ok(absent)
}

#[cfg(test)]
std::thread_local! {
    static TEST_UNLINK_FAULT_FILE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

fn unlink_system_file(path: &Path) -> std::io::Result<Removed> {
    #[cfg(test)]
    if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
        let injected = TEST_UNLINK_FAULT_FILE.with(|slot| slot.borrow().as_deref() == Some(name));
        if injected {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "injected unlink failure",
            ));
        }
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: retire inert work-retry records and unlocked lock sidecars"
    )]
    remove_file_immediate(path)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, mpsc};
    use std::time::Duration;

    use solstone_core_journal_io::{JsonWriteOptions, write_json};

    use super::super::{Attempt, claims_directory, directory, execution_claim, path};
    use super::*;

    const BASE_NOW_MS: i64 = 1_760_000_000_000;
    const TEST_24H_MS: i64 = 86_400_000;

    fn docs_unit(day: &str, stream: &str, segment: &str, direct: bool) -> Unit {
        Unit::Segment {
            day: day.into(),
            stream: stream.into(),
            segment: segment.into(),
            talent: "documents".into(),
            direct,
        }
    }

    fn write_record(journal: &Path, record: &Record) -> PathBuf {
        let id = record.unit.id().unwrap();
        let record_path = path(journal, &id).unwrap();
        fs::create_dir_all(directory(journal)).unwrap();
        write_json(&record_path, record, JsonWriteOptions::default()).unwrap();
        record_path
    }

    fn make_record(
        unit: Unit,
        held: bool,
        reason: &str,
        failure_count: u32,
        first_failure_ms: Option<i64>,
    ) -> Record {
        Record {
            version: 1,
            unit,
            held,
            reason: reason.into(),
            input: "input-a".into(),
            owner: None,
            consumed: BTreeSet::from([input_cause("input-a")]),
            attempt: None,
            attempt_added_causes: Vec::new(),
            attempt_prior_input: None,
            failure_count,
            first_failure_ms,
            next_retry_ms: None,
            journal: PathBuf::new(),
        }
    }

    fn with_unlink_fault<T>(file_name: &str, f: impl FnOnce() -> T) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                TEST_UNLINK_FAULT_FILE.with(|slot| *slot.borrow_mut() = None);
            }
        }
        TEST_UNLINK_FAULT_FILE.with(|slot| *slot.borrow_mut() = Some(file_name.to_owned()));
        let _reset = Reset;
        f()
    }

    #[test]
    fn inert_predicate_removes_eligible_classes_and_retains_active_or_blocked_records() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        // Class 1 removals across reasons and both non-import + import.document.
        let mut should_remove = Vec::new();
        for (idx, (stream, reason)) in [
            ("desktop", "floor_failed"),
            ("desktop", "talent_stage_failed"),
            ("desktop", "talent_unfinished"),
            ("desktop", "schema_invalid"),
            ("import.document", "floor_failed"),
            ("import.document", "talent_unfinished"),
        ]
        .into_iter()
        .enumerate()
        {
            let unit = docs_unit("20260101", stream, &format!("10000{idx}_60"), false);
            should_remove.push(write_record(
                journal,
                &make_record(unit, false, reason, 0, None),
            ));
        }

        // Class 2 removals: exact 24h boundary (named), older (direct: true),
        // missing segment directory, and pre-native talents/documents.md only.
        let c2_exact = docs_unit("20260102", "desktop", "100000_60", false);
        fs::create_dir_all(c2_exact.segment_directory(journal).unwrap()).unwrap();
        should_remove.push(write_record(
            journal,
            &make_record(
                c2_exact,
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS),
            ),
        ));

        let c2_direct = docs_unit("20260102", "direct", "100001_60", true);
        fs::create_dir_all(
            c2_direct
                .segment_directory(journal)
                .unwrap()
                .join("talents"),
        )
        .unwrap();
        fs::write(
            c2_direct
                .segment_directory(journal)
                .unwrap()
                .join("talents/documents.md"),
            "legacy markdown output",
        )
        .unwrap();
        should_remove.push(write_record(
            journal,
            &make_record(
                c2_direct,
                false,
                "talent_unfinished",
                2,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));

        let c2_missing_seg = docs_unit("20260102", "desktop", "100002_60", false);
        should_remove.push(write_record(
            journal,
            &make_record(
                c2_missing_seg,
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 5_000),
            ),
        ));

        // Retained records: held across all 4 Unit variants.
        let mut should_keep = Vec::new();
        for unit in [
            Unit::Raw {
                day: "20260103".into(),
                stream: "desktop".into(),
                segment: "100000_60".into(),
                handler: "describe".into(),
                output: "screen.jsonl".into(),
                direct: false,
            },
            docs_unit("20260103", "desktop", "100001_60", false),
            Unit::Daily {
                day: "20260103".into(),
                talent: "summary".into(),
                facet: None,
            },
            Unit::Activity {
                day: "20260103".into(),
                facet: "work".into(),
                activity: "act-1".into(),
                talent: "documents".into(),
            },
        ] {
            should_keep.push(write_record(
                journal,
                &make_record(unit, true, "floor_failed", 0, None),
            ));
        }

        // Unheld with owner.is_some(), attempt.is_some(), or extra consumed causes.
        let mut with_owner = make_record(
            docs_unit("20260104", "desktop", "100000_60", false),
            false,
            "floor_failed",
            0,
            None,
        );
        with_owner.owner = Some("a".repeat(32));
        should_keep.push(write_record(journal, &with_owner));

        let mut with_attempt = make_record(
            docs_unit("20260104", "desktop", "100001_60", false),
            false,
            "floor_failed",
            0,
            None,
        );
        with_attempt.consumed.insert("fix:some-fix".into());
        with_attempt.attempt = Some(Attempt {
            cause: "fix:some-fix".into(),
            input: "input-a".into(),
            reason: "floor_failed".into(),
        });
        should_keep.push(write_record(journal, &with_attempt));

        for extra_cause in [
            "fix:bounded-detection-list",
            "owner:00000000000000000000000000000001",
        ] {
            let mut rec = make_record(
                docs_unit(
                    "20260104",
                    "desktop",
                    &format!("1000{extra_cause}_60").replace(':', "_"),
                    false,
                ),
                false,
                "floor_failed",
                0,
                None,
            );
            rec.consumed.insert(extra_cause.into());
            should_keep.push(write_record(journal, &rec));
        }

        // Non-import documents with extra input:* history retires; import.document
        // with extra input:* history stays preserved.
        let mut non_import_multi_input = make_record(
            docs_unit("20260104", "desktop", "1000input_prior_60", false),
            false,
            "floor_failed",
            0,
            None,
        );
        non_import_multi_input.consumed.insert("input:prior".into());
        should_remove.push(write_record(journal, &non_import_multi_input));

        let mut import_multi_input = make_record(
            docs_unit("20260104", "import.document", "1000input_prior_60", false),
            false,
            "floor_failed",
            0,
            None,
        );
        import_multi_input.consumed.insert("input:prior".into());
        should_keep.push(write_record(journal, &import_multi_input));

        // Unheld documents with failure_count == 0 && first_failure_ms.is_some()
        // even when reason == talent_unfinished, non-import, >= 24h old, absent output.
        should_keep.push(write_record(
            journal,
            &make_record(
                docs_unit("20260105", "desktop", "100000_60", false),
                false,
                "talent_unfinished",
                0,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));

        // import.document talent_unfinished with failure_count >= 1 aged >= 24h.
        should_keep.push(write_record(
            journal,
            &make_record(
                docs_unit("20260105", "import.document", "100001_60", false),
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));

        // Age 86_400_000 - 1 ms and future-skewed first_failure_ms > now_ms.
        should_keep.push(write_record(
            journal,
            &make_record(
                docs_unit("20260105", "desktop", "100002_60", false),
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS + 1),
            ),
        ));
        should_keep.push(write_record(
            journal,
            &make_record(
                docs_unit("20260105", "desktop", "100003_60", false),
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS + 60_000),
            ),
        ));

        // Non-talent_unfinished with failure_count >= 1 aged >= 24h.
        should_keep.push(write_record(
            journal,
            &make_record(
                docs_unit("20260105", "desktop", "100004_60", false),
                false,
                "talent_stage_failed",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));

        // Non-documents unheld records across all unit kinds.
        for unit in [
            Unit::Segment {
                day: "20260106".into(),
                stream: "desktop".into(),
                segment: "100000_60".into(),
                talent: "screen".into(),
                direct: false,
            },
            Unit::Segment {
                day: "20260106".into(),
                stream: "desktop".into(),
                segment: "100001_60".into(),
                talent: "sense".into(),
                direct: false,
            },
            Unit::Segment {
                day: "20260106".into(),
                stream: "desktop".into(),
                segment: "100002_60".into(),
                talent: "entities:detection".into(),
                direct: false,
            },
            Unit::Raw {
                day: "20260106".into(),
                stream: "desktop".into(),
                segment: "100003_60".into(),
                handler: "transcribe".into(),
                output: "audio.jsonl".into(),
                direct: false,
            },
            Unit::Daily {
                day: "20260106".into(),
                talent: "documents".into(),
                facet: None,
            },
            Unit::Activity {
                day: "20260106".into(),
                facet: "work".into(),
                activity: "act-2".into(),
                talent: "documents".into(),
            },
        ] {
            should_keep.push(write_record(
                journal,
                &make_record(unit, false, "floor_failed", 0, None),
            ));
        }

        // Class 2 output_absent blockers (clean prior outputs do NOT increment unreadable):
        // documents.json (named AND direct: true), DOCUMENTS.JSON, documentſ.json (U+017F),
        // documents.json.sources.json, documents.json.lock.
        for (idx, (direct, file_name)) in [
            (false, "documents.json"),
            (true, "documents.json"),
            (false, "DOCUMENTS.JSON"),
            (false, "document\u{017F}.json"),
            (false, "documents.json.sources.json"),
            (false, "documents.json.lock"),
        ]
        .into_iter()
        .enumerate()
        {
            let unit = docs_unit("20260107", "desktop", &format!("10000{idx}_60"), direct);
            let talents = unit.segment_directory(journal).unwrap().join("talents");
            fs::create_dir_all(&talents).unwrap();
            fs::write(talents.join(file_name), "{}").unwrap();
            should_keep.push(write_record(
                journal,
                &make_record(
                    unit,
                    false,
                    "talent_unfinished",
                    1,
                    Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                ),
            ));
        }

        // Inspection-error blockers (preserve AND increment unreadable):
        // non-canonical TALENTS/, non-directory talents file, malformed JSON.
        let mut expected_unreadable = 0usize;

        let upper_talents_unit = docs_unit("20260108", "desktop", "100000_60", false);
        fs::create_dir_all(
            upper_talents_unit
                .segment_directory(journal)
                .unwrap()
                .join("TALENTS"),
        )
        .unwrap();
        fs::write(
            upper_talents_unit
                .segment_directory(journal)
                .unwrap()
                .join("TALENTS/documents.json"),
            "{}",
        )
        .unwrap();
        should_keep.push(write_record(
            journal,
            &make_record(
                upper_talents_unit,
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));
        expected_unreadable += 1;

        let file_talents_unit = docs_unit("20260108", "desktop", "100001_60", false);
        fs::create_dir_all(file_talents_unit.segment_directory(journal).unwrap()).unwrap();
        fs::write(
            file_talents_unit
                .segment_directory(journal)
                .unwrap()
                .join("talents"),
            "not a dir",
        )
        .unwrap();
        should_keep.push(write_record(
            journal,
            &make_record(
                file_talents_unit,
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        ));
        expected_unreadable += 1;

        // Malformed <64-hex>.json, directory named <64-hex>.json, non-64-hex notes.json.
        let bad_json = directory(journal).join(format!("{}.json", "b".repeat(64)));
        fs::write(&bad_json, "{corrupt").unwrap();
        should_keep.push(bad_json);
        expected_unreadable += 1;

        let dir_named_json = directory(journal).join(format!("{}.json", "c".repeat(64)));
        fs::create_dir_all(&dir_named_json).unwrap();
        let non_hex = directory(journal).join("notes.json");
        fs::write(&non_hex, "{}").unwrap();
        should_keep.push(non_hex);

        #[cfg(unix)]
        let mut unix_symlink_entries = Vec::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;

            // Symlink talents -> real directory (inspection error -> unreadable += 1).
            let real_dir = root.path().join("external_talents");
            fs::create_dir_all(&real_dir).unwrap();
            let sym_talents = docs_unit("20260109", "desktop", "100000_60", false);
            fs::create_dir_all(sym_talents.segment_directory(journal).unwrap()).unwrap();
            symlink(
                &real_dir,
                sym_talents
                    .segment_directory(journal)
                    .unwrap()
                    .join("talents"),
            )
            .unwrap();
            should_keep.push(write_record(
                journal,
                &make_record(
                    sym_talents,
                    false,
                    "talent_unfinished",
                    1,
                    Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                ),
            ));
            expected_unreadable += 1;

            // Symlink segment_dir -> empty dir (inspection error -> unreadable += 1).
            let empty_ext = root.path().join("empty_seg");
            fs::create_dir_all(&empty_ext).unwrap();
            let sym_seg = docs_unit("20260109", "desktop", "100001_60", false);
            fs::create_dir_all(
                sym_seg
                    .segment_directory(journal)
                    .unwrap()
                    .parent()
                    .unwrap(),
            )
            .unwrap();
            symlink(&empty_ext, sym_seg.segment_directory(journal).unwrap()).unwrap();
            should_keep.push(write_record(
                journal,
                &make_record(
                    sym_seg,
                    false,
                    "talent_unfinished",
                    1,
                    Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                ),
            ));
            expected_unreadable += 1;

            // Broken symlink segment_dir (inspection error -> unreadable += 1).
            let broken_seg = docs_unit("20260109", "desktop", "100002_60", false);
            symlink(
                "/nonexistent/segment",
                broken_seg.segment_directory(journal).unwrap(),
            )
            .unwrap();
            should_keep.push(write_record(
                journal,
                &make_record(
                    broken_seg,
                    false,
                    "talent_unfinished",
                    1,
                    Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                ),
            ));
            expected_unreadable += 1;

            // Broken symlink talents/documents.json (detected as prior output -> preserved).
            let broken_doc = docs_unit("20260109", "desktop", "100003_60", false);
            let talents = broken_doc
                .segment_directory(journal)
                .unwrap()
                .join("talents");
            fs::create_dir_all(&talents).unwrap();
            symlink(
                "/nonexistent/documents.json",
                talents.join("documents.json"),
            )
            .unwrap();
            should_keep.push(write_record(
                journal,
                &make_record(
                    broken_doc,
                    false,
                    "talent_unfinished",
                    1,
                    Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                ),
            ));

            // Non-UTF-8 filename in segment_dir and in talents/ (Linux allows arbitrary bytes).
            #[cfg(target_os = "linux")]
            {
                use std::ffi::OsStr;
                use std::os::unix::ffi::OsStrExt;

                let non_utf8_seg = docs_unit("20260109", "desktop", "100004_60", false);
                fs::create_dir_all(non_utf8_seg.segment_directory(journal).unwrap()).unwrap();
                fs::write(
                    non_utf8_seg
                        .segment_directory(journal)
                        .unwrap()
                        .join(OsStr::from_bytes(b"bad\xffname")),
                    b"x",
                )
                .unwrap();
                should_keep.push(write_record(
                    journal,
                    &make_record(
                        non_utf8_seg,
                        false,
                        "talent_unfinished",
                        1,
                        Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                    ),
                ));
                expected_unreadable += 1;

                let non_utf8_talents = docs_unit("20260109", "desktop", "100005_60", false);
                let talents = non_utf8_talents
                    .segment_directory(journal)
                    .unwrap()
                    .join("talents");
                fs::create_dir_all(&talents).unwrap();
                fs::write(talents.join(OsStr::from_bytes(b"out\xff.json")), b"{}").unwrap();
                should_keep.push(write_record(
                    journal,
                    &make_record(
                        non_utf8_talents,
                        false,
                        "talent_unfinished",
                        1,
                        Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
                    ),
                ));
                expected_unreadable += 1;
            }

            // Symlink inside health/work-retry/ named <64-hex>.json must not be unlinked.
            let target_json = root.path().join("outside_record.json");
            fs::write(&target_json, "{}").unwrap();
            let link_json = directory(journal).join(format!("{}.json", "d".repeat(64)));
            symlink(&target_json, &link_json).unwrap();
            unix_symlink_entries.push(link_json);
        }

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.records_removed, should_remove.len());
        assert_eq!(report.unreadable, expected_unreadable);
        assert_eq!(report.remove_errors, 0);
        for removed in &should_remove {
            assert!(
                !removed.exists(),
                "should be removed: {}",
                removed.display()
            );
        }
        for kept in &should_keep {
            assert!(kept.is_file(), "should be preserved: {}", kept.display());
        }
        assert!(dir_named_json.is_dir());
        #[cfg(unix)]
        for link in &unix_symlink_entries {
            assert!(solstone_core_journal_io::path_lexists(link).unwrap());
        }
    }

    #[test]
    fn chunked_records_lock_releases_between_batches_while_inert_records_remain() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let total = RECORD_BATCH_SIZE + 5;
        for idx in 0..total {
            let unit = docs_unit("20260110", "desktop", &format!("10{:04}_60", idx), false);
            write_record(journal, &make_record(unit, false, "floor_failed", 0, None));
        }

        let lock_base = records_lock_base(journal);
        let saw_held_before_release = AtomicBool::new(false);
        let saw_released_while_remaining = AtomicBool::new(false);
        let saw_reacquired = AtomicBool::new(false);

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| {
            let held = lock_is_held_by_any(&lock_base).unwrap_or(false);
            if held {
                if saw_released_while_remaining.load(Ordering::SeqCst) {
                    saw_reacquired.store(true, Ordering::SeqCst);
                } else {
                    saw_held_before_release.store(true, Ordering::SeqCst);
                }
            } else if saw_held_before_release.load(Ordering::SeqCst) {
                let remaining = fs::read_dir(directory(journal))
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
                    .count();
                if remaining > 0 {
                    saw_released_while_remaining.store(true, Ordering::SeqCst);
                }
            }
            Ok(())
        })
        .unwrap();

        assert_eq!(report.records_removed, total);
        assert!(saw_held_before_release.load(Ordering::SeqCst));
        assert!(saw_released_while_remaining.load(Ordering::SeqCst));
        assert!(saw_reacquired.load(Ordering::SeqCst));
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_work_retry_and_claims_directories_are_refused_without_unlinking_targets() {
        use std::os::unix::fs::symlink;

        // Symlinked health/work-retry -> external dir.
        let root = tempfile::tempdir().unwrap();
        let external = root.path().join("external");
        fs::create_dir_all(&external).unwrap();
        let target_unit = docs_unit("20260111", "desktop", "100000_60", false);
        let id = target_unit.id().unwrap();
        let ext_record = external.join(format!("{id}.json"));
        write_json(
            &ext_record,
            &make_record(target_unit, false, "floor_failed", 0, None),
            JsonWriteOptions::default(),
        )
        .unwrap();
        let journal = root.path().join("journal");
        fs::create_dir_all(journal.join("health")).unwrap();
        symlink(&external, journal.join("health/work-retry")).unwrap();

        let err = retire_inert_at_checked(&journal, BASE_NOW_MS, &|| Ok(())).unwrap_err();
        assert!(matches!(err, RetireError::Failed { .. }), "{err:?}");
        assert!(ext_record.is_file(), "external target must stay untouched");

        // Symlinked health/work-retry/claims -> external dir.
        let root2 = tempfile::tempdir().unwrap();
        let external_claims = root2.path().join("external_claims");
        fs::create_dir_all(&external_claims).unwrap();
        let ext_claim = external_claims.join(format!("{}.execution.lock", "e".repeat(64)));
        fs::write(&ext_claim, b"").unwrap();
        let journal2 = root2.path().join("journal");
        fs::create_dir_all(directory(&journal2)).unwrap();
        symlink(&external_claims, claims_directory(&journal2)).unwrap();

        let report = retire_inert_at_checked(&journal2, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.unreadable, 1);
        assert_eq!(report.stale_claims_removed, 0);
        assert!(ext_claim.is_file(), "external claim must stay untouched");
    }

    #[test]
    fn empty_steady_state_regular_file_and_mid_sweep_cancellation() {
        // Empty journal: no directory or lock files created.
        let empty = tempfile::tempdir().unwrap();
        let report = retire_inert_at_checked(empty.path(), BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report, RetireReport::default());
        assert!(!empty.path().join("health").exists());

        // Steady-state non-empty directory with ONLY held records creates neither lock.
        let steady = tempfile::tempdir().unwrap();
        let held_unit = docs_unit("20260112", "desktop", "100000_60", false);
        write_record(
            steady.path(),
            &make_record(held_unit, true, "floor_failed", 0, None),
        );
        let report = retire_inert_at_checked(steady.path(), BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report, RetireReport::default());
        assert!(!directory(steady.path()).join("records.lock").exists());
        assert!(
            !directory(steady.path())
                .join("execution-claims.lock")
                .exists()
        );

        // health/work-retry as a regular file returns Failed, not Ok(default).
        let bad_dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(bad_dir.path().join("health")).unwrap();
        fs::write(directory(bad_dir.path()), "not a directory").unwrap();
        let err = retire_inert_at_checked(bad_dir.path(), BASE_NOW_MS, &|| Ok(())).unwrap_err();
        assert!(matches!(err, RetireError::Failed { .. }), "{err:?}");

        // Mid-sweep cancellation (a) during .json batch flush after >= 1 removal.
        let cancel_records = tempfile::tempdir().unwrap();
        for idx in 0..4 {
            let unit = docs_unit("20260112", "desktop", &format!("10000{idx}_60"), false);
            write_record(
                cancel_records.path(),
                &make_record(unit, false, "floor_failed", 0, None),
            );
        }
        let err = retire_inert_at_checked(cancel_records.path(), BASE_NOW_MS, &|| {
            let remaining = fs::read_dir(directory(cancel_records.path()))
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
                .count();
            if remaining < 4 {
                Err("stopped-records".into())
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        let RetireError::Cancelled { message, report } = err else {
            panic!("expected Cancelled, got {err:?}");
        };
        assert_eq!(message, "stopped-records");
        assert!((1..4).contains(&report.records_removed));

        // Mid-sweep cancellation (b) during legacy-lock loop after >= 1 removal.
        let cancel_legacy = tempfile::tempdir().unwrap();
        fs::create_dir_all(directory(cancel_legacy.path())).unwrap();
        for ch in ['1', '2', '3', '4'] {
            fs::write(
                directory(cancel_legacy.path())
                    .join(format!("{}.json.lock", ch.to_string().repeat(64))),
                b"",
            )
            .unwrap();
        }
        let err = retire_inert_at_checked(cancel_legacy.path(), BASE_NOW_MS, &|| {
            let remaining = fs::read_dir(directory(cancel_legacy.path()))
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.file_name()
                        .to_str()
                        .is_some_and(|n| n.ends_with(".json.lock"))
                })
                .count();
            if remaining < 4 {
                Err("stopped-legacy".into())
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        let RetireError::Cancelled { message, report } = err else {
            panic!("expected Cancelled, got {err:?}");
        };
        assert_eq!(message, "stopped-legacy");
        assert!((1..4).contains(&report.legacy_locks_removed));

        // Mid-sweep cancellation (c) during claims/ loop after >= 1 removal.
        let cancel_claims = tempfile::tempdir().unwrap();
        fs::create_dir_all(claims_directory(cancel_claims.path())).unwrap();
        for ch in ['1', '2', '3', '4'] {
            fs::write(
                claims_directory(cancel_claims.path())
                    .join(format!("{}.execution.lock", ch.to_string().repeat(64))),
                b"",
            )
            .unwrap();
        }
        let err = retire_inert_at_checked(cancel_claims.path(), BASE_NOW_MS, &|| {
            let remaining = fs::read_dir(claims_directory(cancel_claims.path()))
                .unwrap()
                .filter_map(|e| e.ok())
                .count();
            if remaining < 4 {
                Err("stopped-claims".into())
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        let RetireError::Cancelled { message, report } = err else {
            panic!("expected Cancelled, got {err:?}");
        };
        assert_eq!(message, "stopped-claims");
        assert!((1..4).contains(&report.stale_claims_removed));
    }

    #[test]
    fn toctou_recheck_under_records_lock_preserves_concurrently_held_and_mutated_records() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        let unit_a = docs_unit("20260113", "desktop", "100000_60", false);
        let unit_b = docs_unit("20260113", "desktop", "100001_60", false);
        let unit_c = docs_unit("20260113", "desktop", "100002_60", false);

        let path_a = write_record(
            journal,
            &make_record(unit_a.clone(), false, "floor_failed", 0, None),
        );
        let path_b = write_record(
            journal,
            &make_record(unit_b.clone(), false, "floor_failed", 0, None),
        );
        let path_c = write_record(
            journal,
            &make_record(
                unit_c.clone(),
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            ),
        );

        let held_lock = hold_lock(records_lock_base(journal), LockOptions::default()).unwrap();
        // 1 initial check + 1 per directory entry (including records.lock) before
        // flush_record_batch's pre-lock checkpoint fires after Pass 1 completes.
        let pre_lock_checkpoint = 1 + fs::read_dir(directory(journal)).unwrap().count();
        let (collected_tx, collected_rx) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let worker_calls = calls.clone();
        let worker_journal = journal.to_path_buf();
        let worker = std::thread::spawn(move || {
            retire_inert_at_checked(&worker_journal, BASE_NOW_MS, &|| {
                if worker_calls.fetch_add(1, Ordering::SeqCst) == pre_lock_checkpoint {
                    let _ = collected_tx.send(());
                }
                Ok(())
            })
        });

        collected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        // While holding records.lock, mutate A -> held: true and C -> failure_count: 2.
        // Drop held_lock first so observe_held / record_floor_outcome acquire it? Wait:
        // write directly under held_lock so the mutation completes BEFORE the sweep can
        // acquire records.lock!
        let mut rec_a = read(journal, &unit_a.id().unwrap()).unwrap().unwrap();
        rec_a.held = true;
        write_json(&path_a, &rec_a, JsonWriteOptions::default()).unwrap();

        let mut rec_c = read(journal, &unit_c.id().unwrap()).unwrap().unwrap();
        rec_c.failure_count = 2;
        write_json(&path_c, &rec_c, JsonWriteOptions::default()).unwrap();

        drop(held_lock);

        let report = worker.join().unwrap().unwrap();
        assert_eq!(report.records_removed, 1);
        assert!(read(journal, &unit_a.id().unwrap()).unwrap().unwrap().held);
        assert!(read(journal, &unit_b.id().unwrap()).unwrap().is_none());
        assert!(!path_b.exists());
        assert_eq!(
            read(journal, &unit_c.id().unwrap())
                .unwrap()
                .unwrap()
                .failure_count,
            2
        );
    }

    #[test]
    fn chunked_claims_sweep_releases_coordinator_lock_and_handles_regular_file_claims() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        let live_unit = docs_unit("20260114", "desktop", "100000_60", false);
        let live_claim = execution_claim(journal, &live_unit).unwrap();
        let live_id = live_unit.id().unwrap();
        let live_sidecar = claims_directory(journal).join(format!("{live_id}.execution.lock"));

        let stale_count = CLAIM_BATCH_SIZE + 5;
        for idx in 0..stale_count {
            let fake_id = format!("{idx:064x}");
            fs::write(
                claims_directory(journal).join(format!("{fake_id}.execution.lock")),
                b"",
            )
            .unwrap();
        }

        let coord_base = execution_claims_lock_base(journal);
        let saw_held = AtomicBool::new(false);
        let saw_released_with_remaining = AtomicBool::new(false);
        let saw_reacquired = AtomicBool::new(false);

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| {
            let held = lock_is_held_by_any(&coord_base).unwrap_or(false);
            if held {
                if saw_released_with_remaining.load(Ordering::SeqCst) {
                    saw_reacquired.store(true, Ordering::SeqCst);
                } else {
                    saw_held.store(true, Ordering::SeqCst);
                }
            } else if saw_held.load(Ordering::SeqCst) {
                let remaining = fs::read_dir(claims_directory(journal))
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .count();
                if remaining > 1 {
                    saw_released_with_remaining.store(true, Ordering::SeqCst);
                }
            }
            Ok(())
        })
        .unwrap();

        assert_eq!(report.stale_claims_removed, stale_count);
        assert_eq!(report.skipped_locked, 1);
        assert!(live_sidecar.is_file());
        assert!(execution_claim(journal, &live_unit).is_err());
        assert!(saw_held.load(Ordering::SeqCst));
        assert!(saw_released_with_remaining.load(Ordering::SeqCst));
        assert!(saw_reacquired.load(Ordering::SeqCst));
        drop(live_claim);
        assert!(!live_sidecar.exists());

        // Regular file at health/work-retry/claims preserves Pass 1 counts and increments unreadable.
        let file_claims = tempfile::tempdir().unwrap();
        let unit = docs_unit("20260114", "desktop", "100001_60", false);
        write_record(
            file_claims.path(),
            &make_record(unit, false, "floor_failed", 0, None),
        );
        fs::write(claims_directory(file_claims.path()), "not a dir").unwrap();
        let report = retire_inert_at_checked(file_claims.path(), BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.records_removed, 1);
        assert_eq!(report.unreadable, 1);
    }

    #[test]
    fn legacy_lock_sweep_respects_held_locks_and_continues_after_unlink_errors() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let dir = directory(journal);
        fs::create_dir_all(&dir).unwrap();

        let id1 = "1".repeat(64);
        let id2 = "2".repeat(64);
        let id3 = "3".repeat(64);
        let id4 = "4".repeat(64);
        let id5 = "5".repeat(64);

        let unlocked_json_lock = dir.join(format!("{id1}.json.lock"));
        let unlocked_exec_lock = dir.join(format!("{id2}.execution.lock"));
        fs::write(&unlocked_json_lock, b"").unwrap();
        fs::write(&unlocked_exec_lock, b"").unwrap();

        let held_json_lock =
            hold_lock(dir.join(format!("{id3}.json")), LockOptions::default()).unwrap();
        let held_exec_lock =
            hold_lock(dir.join(format!("{id4}.execution")), LockOptions::default()).unwrap();

        // Untouched files: store locks, non-64-hex locks, directory named <64-hex>.json.lock.
        let records_lock = dir.join("records.lock");
        let coord_lock = dir.join("execution-claims.lock");
        let custom_lock = dir.join("other.lock");
        let dir_lock = dir.join(format!("{id5}.json.lock"));
        fs::write(&records_lock, b"").unwrap();
        fs::write(&coord_lock, b"").unwrap();
        fs::write(&custom_lock, b"").unwrap();
        fs::create_dir_all(&dir_lock).unwrap();

        #[cfg(unix)]
        let sym_lock = {
            let ext = root.path().join("ext.lock");
            fs::write(&ext, b"").unwrap();
            let link = dir.join(format!("{}.json.lock", "6".repeat(64)));
            std::os::unix::fs::symlink(&ext, &link).unwrap();
            link
        };

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.legacy_locks_removed, 2);
        assert_eq!(report.skipped_locked, 2);
        assert_eq!(report.remove_errors, 0);
        assert!(!unlocked_json_lock.exists());
        assert!(!unlocked_exec_lock.exists());
        assert!(dir.join(format!("{id3}.json.lock")).is_file());
        assert!(dir.join(format!("{id4}.execution.lock")).is_file());
        assert!(records_lock.is_file());
        assert!(coord_lock.is_file());
        assert!(custom_lock.is_file());
        assert!(dir_lock.is_dir());
        #[cfg(unix)]
        assert!(solstone_core_journal_io::path_lexists(&sym_lock).unwrap());

        drop(held_json_lock);
        drop(held_exec_lock);

        // Portable unlink fault seam: failing on one entry counts remove_errors and still
        // removes the remaining eligible entry in the same pass.
        let fault_target = format!("{id3}.json.lock");
        let report = with_unlink_fault(&fault_target, || {
            retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap()
        });
        assert_eq!(report.remove_errors, 1);
        assert_eq!(report.legacy_locks_removed, 1);
        assert!(dir.join(&fault_target).is_file());
        assert!(!dir.join(format!("{id4}.execution.lock")).exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn open_reader_handle_across_retirement_never_leaves_delete_pending_ghost_or_blocks_recreate() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let unit = docs_unit("20260115", "desktop", "100000_60", false);
        let id = unit.id().unwrap();
        let record_path = write_record(
            journal,
            &make_record(unit.clone(), false, "floor_failed", 0, None),
        );

        let open_handle = fs::File::open(&record_path).unwrap();
        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.records_removed, 1);
        assert_eq!(report.remove_errors, 0);

        // While the reader handle remains open: read returns None, list has zero errors,
        // a second cleanup sweep sees zero remove_errors, and observe_held recreates cleanly.
        assert!(read(journal, &id).unwrap().is_none());
        let (records, errors) = super::super::list(journal);
        assert!(records.is_empty());
        assert!(errors.is_empty(), "{errors:?}");

        let second = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(second.remove_errors, 0);
        assert_eq!(second.records_removed, 0);

        super::super::observe_held(journal, &unit, "schema_invalid", "input-b").unwrap();
        assert!(read(journal, &id).unwrap().unwrap().held);

        drop(open_handle);
        let stray_temps: Vec<_> = fs::read_dir(directory(journal))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.ends_with(".tmp") || n.starts_with(".removing_"))
            })
            .collect();
        assert!(stray_temps.is_empty(), "stray temp files: {stray_temps:?}");
    }

    #[test]
    fn retirement_cannot_delete_active_attempt_or_uncommitted_attempt_metadata() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        // 1. Live consumed owner-retry attempt on a documents unit (even if later unheld).
        let live_unit = docs_unit("20260116", "desktop", "100000_60", false);
        let live_id = live_unit.id().unwrap();
        super::super::observe_held(journal, &live_unit, "floor_failed", "input-a").unwrap();
        super::super::request(journal, &live_unit).unwrap();
        let grant = read(journal, &live_id)
            .unwrap()
            .unwrap()
            .permission("input-b", &[])
            .unwrap();
        super::super::consume(journal, &live_unit, &grant, "floor_failed", "input-b", &[]).unwrap();
        let live_path = super::super::path(journal, &live_id).unwrap();

        // 2. Unheld documents record carrying an active attempt with no owner.
        let unheld_active_unit = docs_unit("20260116", "desktop", "100001_60", false);
        let mut unheld_active = make_record(unheld_active_unit, false, "floor_failed", 0, None);
        unheld_active.attempt = Some(Attempt {
            cause: input_cause("input-a"),
            input: "input-a".into(),
            reason: "floor_failed".into(),
        });
        let unheld_active_path = write_record(journal, &unheld_active);

        // 3. Unheld documents record whose rollback metadata is non-empty.
        let with_added_unit = docs_unit("20260116", "desktop", "100002_60", false);
        let mut with_added = make_record(with_added_unit, false, "floor_failed", 0, None);
        with_added.attempt_added_causes = vec!["owner:pending".into()];
        let with_added_path = write_record(journal, &with_added);

        let with_prior_unit = docs_unit("20260116", "desktop", "100003_60", false);
        let mut with_prior = make_record(with_prior_unit, false, "floor_failed", 0, None);
        with_prior.attempt_prior_input = Some("input-old".into());
        let with_prior_path = write_record(journal, &with_prior);

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.records_removed, 0);
        assert_eq!(report.remove_errors, 0);
        assert!(live_path.is_file());
        assert!(unheld_active_path.is_file());
        assert!(with_added_path.is_file());
        assert!(with_prior_path.is_file());
    }

    #[test]
    fn multi_input_non_import_documents_retire_while_import_and_mixed_causes_stay() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        let with_multi_inputs = |mut rec: Record| -> Record {
            rec.consumed.insert("input:prior".into());
            rec.consumed.insert("input:older".into());
            rec
        };

        let mut should_remove = Vec::new();
        let mut should_keep = Vec::new();

        // Class 1 multi-input non-import removals: floor_failed, reset-in-place
        // talent_unfinished, and direct talent_stage_failed.
        for (idx, (stream, reason, direct)) in [
            ("desktop", "floor_failed", false),
            ("desktop", "talent_unfinished", false),
            ("_default", "talent_stage_failed", true),
        ]
        .into_iter()
        .enumerate()
        {
            let unit = docs_unit("20260117", stream, &format!("10000{idx}_60"), direct);
            let rec = with_multi_inputs(make_record(unit, false, reason, 0, None));
            should_remove.push(write_record(journal, &rec));
        }

        // Single-input import.document Class 1 positive twin still retires.
        let import_single = docs_unit("20260117", "import.document", "100010_60", false);
        should_remove.push(write_record(
            journal,
            &make_record(import_single, false, "floor_failed", 0, None),
        ));

        // Class 2 multi-input non-import removals (named and direct).
        for (idx, (stream, direct)) in [("desktop", false), ("_default", true)]
            .into_iter()
            .enumerate()
        {
            let unit = docs_unit("20260117", stream, &format!("11000{idx}_60"), direct);
            let rec = with_multi_inputs(make_record(
                unit,
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS),
            ));
            should_remove.push(write_record(journal, &rec));
        }

        // import.document Class 1 with a second input:* cause stays preserved.
        let mut import_multi = make_record(
            docs_unit("20260117", "import.document", "120000_60", false),
            false,
            "floor_failed",
            0,
            None,
        );
        import_multi.consumed.insert("input:prior".into());
        should_keep.push(write_record(journal, &import_multi));

        // 3-element mixed-cause sets (two valid input:* + one disallowed cause) stay
        // preserved in both Class 1 and Class 2, with zero unreadable entries.
        for (idx, disallowed) in [
            "fix:bounded-detection-list",
            "owner:00000000000000000000000000000001",
            "input:",
            "other:value",
        ]
        .into_iter()
        .enumerate()
        {
            let mut c1 = make_record(
                docs_unit("20260117", "desktop", &format!("13000{idx}_60"), false),
                false,
                "talent_unfinished",
                0,
                None,
            );
            c1.consumed.insert("input:prior".into());
            c1.consumed.insert(disallowed.into());
            should_keep.push(write_record(journal, &c1));

            let mut c2 = make_record(
                docs_unit("20260117", "desktop", &format!("14000{idx}_60"), false),
                false,
                "talent_unfinished",
                1,
                Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
            );
            c2.consumed.insert("input:prior".into());
            c2.consumed.insert(disallowed.into());
            should_keep.push(write_record(journal, &c2));
        }

        // Multi-input Class 2 records still honor age, prior-output, and reason guards.
        let c2_young = with_multi_inputs(make_record(
            docs_unit("20260117", "desktop", "150000_60", false),
            false,
            "talent_unfinished",
            1,
            Some(BASE_NOW_MS - TEST_24H_MS + 1),
        ));
        should_keep.push(write_record(journal, &c2_young));

        let c2_with_output_unit = docs_unit("20260117", "desktop", "150001_60", false);
        let talents_dir = c2_with_output_unit
            .segment_directory(journal)
            .unwrap()
            .join("talents");
        fs::create_dir_all(&talents_dir).unwrap();
        fs::write(talents_dir.join("documents.json"), "{}").unwrap();
        let c2_with_output = with_multi_inputs(make_record(
            c2_with_output_unit,
            false,
            "talent_unfinished",
            1,
            Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
        ));
        should_keep.push(write_record(journal, &c2_with_output));

        let c2_other_reason = with_multi_inputs(make_record(
            docs_unit("20260117", "desktop", "150002_60", false),
            false,
            "talent_stage_failed",
            1,
            Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
        ));
        should_keep.push(write_record(journal, &c2_other_reason));

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.unreadable, 0, "{report:?}");
        assert_eq!(report.remove_errors, 0, "{report:?}");
        assert_eq!(report.records_removed, should_remove.len(), "{report:?}");
        for removed in &should_remove {
            assert!(!removed.exists(), "expected removal: {}", removed.display());
        }
        for kept in &should_keep {
            assert!(kept.is_file(), "expected preservation: {}", kept.display());
        }
    }

    #[test]
    fn toctou_recheck_preserves_multi_input_class2_record_when_consumed_grows() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        let unit_a = docs_unit("20260118", "desktop", "100000_60", false);
        let unit_b = docs_unit("20260118", "desktop", "100001_60", false);

        let mut rec_a = make_record(
            unit_a.clone(),
            false,
            "talent_unfinished",
            1,
            Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
        );
        rec_a.consumed.insert("input:prior".into());
        let path_a = write_record(journal, &rec_a);

        let mut rec_b = make_record(
            unit_b.clone(),
            false,
            "talent_unfinished",
            1,
            Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
        );
        rec_b.consumed.insert("input:prior".into());
        let path_b = write_record(journal, &rec_b);

        let held_lock = hold_lock(records_lock_base(journal), LockOptions::default()).unwrap();
        let pre_lock_checkpoint = 1 + fs::read_dir(directory(journal)).unwrap().count();
        let (collected_tx, collected_rx) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let worker_calls = calls.clone();
        let worker_journal = journal.to_path_buf();
        let worker = std::thread::spawn(move || {
            retire_inert_at_checked(&worker_journal, BASE_NOW_MS, &|| {
                if worker_calls.fetch_add(1, Ordering::SeqCst) == pre_lock_checkpoint {
                    let _ = collected_tx.send(());
                }
                Ok(())
            })
        });

        collected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        // Mutate A's consumed set while keeping A Class-2-eligible; leave B untouched.
        let mut updated_a = read(journal, &unit_a.id().unwrap()).unwrap().unwrap();
        updated_a.consumed.insert("input:input-newer".into());
        write_json(&path_a, &updated_a, JsonWriteOptions::default()).unwrap();
        drop(held_lock);

        let report = worker.join().unwrap().unwrap();
        assert_eq!(report.unreadable, 0, "{report:?}");
        assert_eq!(report.remove_errors, 0, "{report:?}");
        assert_eq!(report.records_removed, 1, "{report:?}");
        assert!(path_a.is_file());
        let persisted_a = read(journal, &unit_a.id().unwrap()).unwrap().unwrap();
        assert!(persisted_a.consumed.contains("input:input-newer"));
        assert!(!path_b.exists());
        assert!(read(journal, &unit_b.id().unwrap()).unwrap().is_none());
    }

    #[test]
    fn retirement_leaves_active_pending_transient_entity_detection_records_untouched() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        let detection_unit = Unit::Segment {
            day: "20260116".into(),
            stream: "desktop".into(),
            segment: "100000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let detection_id = detection_unit.id().unwrap();
        let held = super::super::record_transient_retry_checked(
            journal,
            &detection_unit,
            "sense-hash-1",
            "trust_lock_busy",
            BASE_NOW_MS - TEST_24H_MS - 5_000,
            &|| Ok(()),
        )
        .unwrap();
        assert!(!held);
        let detection_path = super::super::path(journal, &detection_id).unwrap();
        assert!(detection_path.is_file());

        let report = retire_inert_at_checked(journal, BASE_NOW_MS, &|| Ok(())).unwrap();
        assert_eq!(report.records_removed, 0);
        assert_eq!(report.unreadable, 0);
        assert_eq!(report.remove_errors, 0);
        assert!(detection_path.is_file());
        let after = read(journal, &detection_id).unwrap().unwrap();
        assert!(after.is_pending_transient_retry());
    }

    fn run_with_documents_absent_hook<T>(
        target_stage: DocumentsAbsentHookStage,
        mut callback: impl FnMut() + 'static,
        op: impl FnOnce() -> T,
    ) -> (T, usize) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                TEST_DOCUMENTS_ABSENT_HOOK.with(|slot| *slot.borrow_mut() = None);
            }
        }
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        TEST_DOCUMENTS_ABSENT_HOOK.with(|slot| {
            assert!(
                slot.borrow().is_none(),
                "documents_output_absent hook already active"
            );
            *slot.borrow_mut() = Some(Box::new(move |stage| {
                if stage == target_stage {
                    counter.fetch_add(1, Ordering::SeqCst);
                    callback();
                }
            }));
        });
        let _reset = Reset;
        let out = op();
        (out, hits.load(Ordering::SeqCst))
    }

    fn class2_fixture(
        day: &str,
        stream: &str,
        segment: &str,
        direct: bool,
    ) -> (tempfile::TempDir, Unit, PathBuf, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let unit = docs_unit(day, stream, segment, direct);
        let seg_dir = if direct {
            journal.join("chronicle").join(day).join(segment)
        } else {
            journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(segment)
        };
        fs::create_dir_all(seg_dir.join("talents")).unwrap();
        let record = make_record(
            unit.clone(),
            false,
            "talent_unfinished",
            2,
            Some(BASE_NOW_MS - TEST_24H_MS - 1_000),
        );
        let record_path = write_record(journal, &record);
        (root, unit, seg_dir, record_path)
    }

    #[test]
    fn glow_inventory_preserves_prior_documents() {
        let (root, unit, dir, _) = class2_fixture("20260120", "phone", "100000_116", false);
        solstone_core_segment::glow::populate_media_entries(&dir);
        let journal = JournalRoot::open(root.path()).unwrap();
        assert_eq!(documents_output_absent(&journal, &unit), Ok(true));
        fs::write(dir.join("talents/documents.json"), "{}").unwrap();
        assert_eq!(documents_output_absent(&journal, &unit), Ok(false));
    }

    #[test]
    fn documents_output_absent_and_retire_tolerate_benign_concurrent_sibling_churn() {
        for (stage, mode) in [
            (DocumentsAbsentHookStage::AfterSegmentList, "segment_churn"),
            (
                DocumentsAbsentHookStage::AfterTalentsList,
                "in_place_sibling",
            ),
            (DocumentsAbsentHookStage::AfterTalentsList, "talents_churn"),
        ] {
            for has_prior in [false, true] {
                // 1. Direct documents_output_absent assertion.
                let (root, unit, seg_dir, _rec_path) =
                    class2_fixture("20260120", "desktop", "100000_60", false);
                let talents = seg_dir.join("talents");
                let existing_sibling = talents.join("sense.json");
                fs::write(&existing_sibling, b"v1").unwrap();
                let removable_sibling = talents.join("publication.json.tmp");
                fs::write(&removable_sibling, b"tmp").unwrap();
                if has_prior {
                    fs::write(talents.join("documents.json"), b"{}").unwrap();
                }
                let journal_root = JournalRoot::open(root.path()).unwrap();
                let seg_clone = seg_dir.clone();
                let tal_clone = talents.clone();
                let sibling_clone = existing_sibling.clone();
                let removable_clone = removable_sibling.clone();
                let (direct_result, hits) = run_with_documents_absent_hook(
                    stage,
                    move || match mode {
                        "segment_churn" => {
                            fs::write(
                                seg_clone.join("events.jsonl"),
                                b"{\"event\":\"talent_started\"}\n",
                            )
                            .unwrap();
                            fs::write(tal_clone.join("publication.json"), b"{\"ok\":true}")
                                .unwrap();
                        }
                        "in_place_sibling" => {
                            fs::write(&sibling_clone, b"v2-longer-sense-payload").unwrap();
                        }
                        "talents_churn" => {
                            fs::write(
                                seg_clone.join("events.jsonl"),
                                b"{\"event\":\"talent_finished\"}\n",
                            )
                            .unwrap();
                            fs::remove_file(&removable_clone).unwrap();
                            fs::write(tal_clone.join("publication.json"), b"{\"ok\":true}")
                                .unwrap();
                        }
                        _ => unreachable!(),
                    },
                    || documents_output_absent(&journal_root, &unit),
                );
                assert_eq!(hits, 1, "{mode}/has_prior={has_prior}");
                assert_eq!(
                    direct_result,
                    Ok(!has_prior),
                    "{mode}/has_prior={has_prior}"
                );

                // 2. End-to-end retire_inert_at_checked assertion.
                let (root, _unit, seg_dir, rec_path) =
                    class2_fixture("20260120", "desktop", "100001_60", false);
                let talents = seg_dir.join("talents");
                let existing_sibling = talents.join("sense.json");
                fs::write(&existing_sibling, b"v1").unwrap();
                let removable_sibling = talents.join("publication.json.tmp");
                fs::write(&removable_sibling, b"tmp").unwrap();
                if has_prior {
                    fs::write(talents.join("documents.json"), b"{}").unwrap();
                }
                let seg_clone = seg_dir.clone();
                let tal_clone = talents.clone();
                let sibling_clone = existing_sibling.clone();
                let removable_clone = removable_sibling.clone();
                let (report, hits) = run_with_documents_absent_hook(
                    stage,
                    move || match mode {
                        "segment_churn" => {
                            fs::write(
                                seg_clone.join("events.jsonl"),
                                b"{\"event\":\"talent_started\"}\n",
                            )
                            .unwrap();
                            fs::write(tal_clone.join("publication.json"), b"{\"ok\":true}")
                                .unwrap();
                        }
                        "in_place_sibling" => {
                            fs::write(&sibling_clone, b"v2-longer-sense-payload").unwrap();
                        }
                        "talents_churn" => {
                            fs::write(
                                seg_clone.join("events.jsonl"),
                                b"{\"event\":\"talent_finished\"}\n",
                            )
                            .unwrap();
                            fs::remove_file(&removable_clone).unwrap();
                            fs::write(tal_clone.join("publication.json"), b"{\"ok\":true}")
                                .unwrap();
                        }
                        _ => unreachable!(),
                    },
                    || retire_inert_at_checked(root.path(), BASE_NOW_MS, &|| Ok(())).unwrap(),
                );
                assert_eq!(hits, 1, "e2e {mode}/has_prior={has_prior}");
                assert_eq!(
                    report.unreadable, 0,
                    "e2e {mode}/has_prior={has_prior}: {report:?}"
                );
                assert_eq!(report.remove_errors, 0, "e2e {mode}/has_prior={has_prior}");
                if has_prior {
                    assert_eq!(report.records_removed, 0, "e2e {mode}/has_prior=true");
                    assert!(rec_path.is_file());
                } else {
                    assert_eq!(report.records_removed, 1, "e2e {mode}/has_prior=false");
                    assert!(!rec_path.exists());
                }
            }
        }
    }

    #[test]
    fn documents_output_absent_and_retire_refuse_adversarial_mutations() {
        // Helper: run one adversarial case against retire_inert_at_checked and assert
        // hook fired once, record was preserved, and report.unreadable == 1.
        let assert_refused = |label: &str,
                              stage: DocumentsAbsentHookStage,
                              setup: &dyn Fn(&Path),
                              mutate: Box<dyn Fn(&Path) -> bool>| {
            let (root, _unit, seg_dir, rec_path) =
                class2_fixture("20260121", "desktop", "110000_60", false);
            setup(&seg_dir);
            let seg_clone = seg_dir.clone();
            let skipped = Arc::new(AtomicBool::new(false));
            let skipped_clone = skipped.clone();
            let (report, hits) = run_with_documents_absent_hook(
                stage,
                move || {
                    if !mutate(&seg_clone) {
                        skipped_clone.store(true, Ordering::SeqCst);
                    }
                },
                || retire_inert_at_checked(root.path(), BASE_NOW_MS, &|| Ok(())).unwrap(),
            );
            assert_eq!(hits, 1, "{label}");
            if !skipped.load(Ordering::SeqCst) {
                assert_eq!(report.records_removed, 0, "{label}: {report:?}");
                assert_eq!(report.unreadable, 1, "{label}: {report:?}");
                assert!(rec_path.is_file(), "{label}: record must be preserved");
            }
        };

        // --- AfterSegmentList adversarial cases ---
        assert_refused(
            "after_segment: talents created when previously absent",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|seg| fs::remove_dir_all(seg.join("talents")).unwrap(),
            Box::new(|seg| {
                fs::create_dir(seg.join("talents")).unwrap();
                true
            }),
        );
        assert_refused(
            "after_segment: segment replaced",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| {
                let moved = seg.with_file_name("moved_seg");
                fs::rename(seg, &moved).unwrap();
                fs::create_dir(seg).unwrap();
                true
            }),
        );
        assert_refused(
            "after_segment: talents replaced",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| {
                let talents = seg.join("talents");
                fs::rename(&talents, seg.join("moved_talents")).unwrap();
                fs::create_dir(&talents).unwrap();
                true
            }),
        );
        assert_refused(
            "after_segment: coexisting long-s talents",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| match fs::create_dir(seg.join("talent\u{017f}")) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(error) => panic!("{error}"),
            }),
        );
        assert_refused(
            "after_segment: in-place rename talents -> TALENTS",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| {
                fs::rename(seg.join("talents"), seg.join("TALENTS")).unwrap();
                true
            }),
        );
        assert_refused(
            "after_segment: coexisting TALENTS on case-sensitive FS",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| match fs::create_dir(seg.join("TALENTS")) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(error) => panic!("{error}"),
            }),
        );
        assert_refused(
            "after_segment: >1024 overflow in segment",
            DocumentsAbsentHookStage::AfterSegmentList,
            &|_| {},
            Box::new(|seg| {
                for idx in 0..1026 {
                    fs::write(seg.join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                }
                true
            }),
        );

        // --- AfterTalentsList adversarial cases ---
        for created in ["documents.json", "DOCUMENTS.JSON", "document\u{017f}.json"] {
            let created_owned = created.to_owned();
            assert_refused(
                &format!("after_talents: created {created}"),
                DocumentsAbsentHookStage::AfterTalentsList,
                &|_| {},
                Box::new(move |seg| {
                    fs::write(seg.join("talents").join(&created_owned), b"{}").unwrap();
                    true
                }),
            );
        }
        assert_refused(
            "after_talents: deleted existing documents.json",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|seg| fs::write(seg.join("talents/documents.json"), b"v1").unwrap(),
            Box::new(|seg| {
                fs::remove_file(seg.join("talents/documents.json")).unwrap();
                true
            }),
        );
        assert_refused(
            "after_talents: modified existing documents.json (different size)",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|seg| fs::write(seg.join("talents/documents.json"), b"v1").unwrap(),
            Box::new(|seg| {
                fs::write(seg.join("talents/documents.json"), b"v2-longer-documents").unwrap();
                true
            }),
        );
        assert_refused(
            "after_talents: segment replaced",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| {
                let moved = seg.with_file_name("moved_seg_talents");
                match fs::rename(seg, &moved) {
                    Ok(()) => {
                        fs::create_dir(seg).unwrap();
                        true
                    }
                    // Windows NTFS forbids renaming an ancestor while a live handle stays
                    // open on descendant `talents/`.
                    Err(error)
                        if cfg!(windows)
                            && error.kind() == std::io::ErrorKind::PermissionDenied =>
                    {
                        false
                    }
                    Err(error) => panic!("{error}"),
                }
            }),
        );
        assert_refused(
            "after_talents: talents replaced",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| {
                let talents = seg.join("talents");
                fs::rename(&talents, seg.join("moved_talents")).unwrap();
                fs::create_dir(&talents).unwrap();
                true
            }),
        );
        assert_refused(
            "after_talents: coexisting long-s talents",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| match fs::create_dir(seg.join("talent\u{017f}")) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(error) => panic!("{error}"),
            }),
        );
        assert_refused(
            "after_talents: in-place rename talents -> TALENTS",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| {
                fs::rename(seg.join("talents"), seg.join("TALENTS")).unwrap();
                true
            }),
        );
        assert_refused(
            "after_talents: coexisting TALENTS on case-sensitive FS",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| match fs::create_dir(seg.join("TALENTS")) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(error) => panic!("{error}"),
            }),
        );
        assert_refused(
            "after_talents: >1024 overflow in segment",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| {
                for idx in 0..1026 {
                    fs::write(seg.join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                }
                true
            }),
        );
        assert_refused(
            "after_talents: >1024 overflow in talents",
            DocumentsAbsentHookStage::AfterTalentsList,
            &|_| {},
            Box::new(|seg| {
                let talents = seg.join("talents");
                for idx in 0..1026 {
                    fs::write(talents.join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                }
                true
            }),
        );

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            for (label, stage, in_talents) in [
                (
                    "after_segment: non-UTF-8 in segment",
                    DocumentsAbsentHookStage::AfterSegmentList,
                    false,
                ),
                (
                    "after_talents: non-UTF-8 in segment",
                    DocumentsAbsentHookStage::AfterTalentsList,
                    false,
                ),
                (
                    "after_talents: non-UTF-8 in talents",
                    DocumentsAbsentHookStage::AfterTalentsList,
                    true,
                ),
            ] {
                assert_refused(
                    label,
                    stage,
                    &|_| {},
                    Box::new(move |seg| {
                        let target = if in_talents {
                            seg.join("talents")
                        } else {
                            seg.to_path_buf()
                        };
                        match fs::write(target.join(OsStr::from_bytes(b"bad\xff")), b"x") {
                            Ok(()) => true,
                            Err(error)
                                if cfg!(target_os = "macos")
                                    && error.raw_os_error() == Some(92) =>
                            {
                                false
                            }
                            Err(error) => panic!("{error}"),
                        }
                    }),
                );
            }
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private ledger storage and preview helpers for Daylio imports.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_import::daylio_entries::{DAYLIO_ENTRIES_REL, Occurrence, StoredOccurrence};
use solstone_core_import::size::{BulkReviewWork, BulkSelection};
use solstone_core_import_sources::daylio::{
    Choice, Diary, FoldSide, Ledger, Plan, PlanRequest, PlannedFile, ReviewKind, ReviewSample,
    STREAM, review_page,
};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, LockOptions, atomic_replace, create_directory_with_mode,
    hold_lock,
};
use solstone_core_window_catalog::{render, text};

pub use solstone_core_retention::recording_trash::DAYLIO_PENDING_WRITE as DAYLIO_OPERATION_REL;
pub use solstone_core_retention::recording_trash::DAYLIO_WRITE_LOCK as DAYLIO_LOCK_NAME;

/// Hold Daylio's source lock for an import, which waits for anything of Daylio's moving. A write
/// already recorded waits only for a move that has begun: recoveries recorded since wait for that
/// write, and only an import finishes it. A new import then asks [`refuse_while_moving`].
pub fn daylio_lock(journal: &Path) -> Result<solstone_core_journal_io::FileLock, String> {
    let lock = hold_lock(journal.join(DAYLIO_LOCK_NAME), LockOptions::default())
        .map_err(|e| e.to_string())?;
    let recorded =
        solstone_core_journal_io::paths::path_lexists(&journal.join(DAYLIO_OPERATION_REL))
            .map_err(|e| e.to_string())?;
    if !recorded {
        refuse_while_moving(journal)?;
    } else if solstone_core_retention::recording_trash::daylio_trash_begun(journal)? {
        return Err(solstone_core_import::body_trash::TRASH_MOVING.to_owned());
    }
    Ok(lock)
}

/// Refuse while anything of Daylio's is on its way into the trash or back, begun or not.
pub fn refuse_while_moving(journal: &Path) -> Result<(), String> {
    if solstone_core_retention::recording_trash::daylio_trash_moving(journal)? {
        return Err(solstone_core_import::body_trash::TRASH_MOVING.to_owned());
    }
    Ok(())
}

pub use solstone_core_import_sources::daylio::{
    ensure_daylio_recomposer_registered, occurrence_file_stem,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DaylioPlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub display_receipt: Option<Vec<u8>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DaylioOperationMarker {
    pub version: u32,
    pub import_id: String,
    pub plan_digest: String,
    pub counts: DaylioConfirmedCounts,
    pub stored_occurrences: Vec<StoredOccurrence>,
    pub planned_files: Vec<DaylioPlannedFile>,
    #[serde(default)]
    pub touched_occurrence_ids: Vec<String>,
}

pub fn write_daylio_operation_marker(
    journal: &Path,
    marker: &DaylioOperationMarker,
) -> Result<(), AtomicWriteError> {
    let path = journal.join(DAYLIO_OPERATION_REL);
    if let Some(parent) = path.parent() {
        create_directory_with_mode(parent, 0o700).map_err(|e| AtomicWriteError::Io {
            path: parent.to_path_buf(),
            source: std::io::Error::other(e),
        })?;
    }
    let bytes = serde_json::to_vec_pretty(marker).map_err(|e| AtomicWriteError::Io {
        path: path.clone(),
        source: e.into(),
    })?;
    atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
}

pub fn load_daylio_operation_marker(
    journal: &Path,
) -> Result<Option<DaylioOperationMarker>, String> {
    let path = journal.join(DAYLIO_OPERATION_REL);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let marker: DaylioOperationMarker =
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    Ok(Some(marker))
}

pub fn remove_daylio_operation_marker(journal: &Path) -> Result<(), std::io::Error> {
    let path = journal.join(DAYLIO_OPERATION_REL);
    if path.is_file() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn build_marker_occurrences(
    existing_import_ids: &BTreeMap<String, String>,
    import_id: &str,
    next_ledger: &Ledger,
) -> Vec<StoredOccurrence> {
    let mut stored_occurrences = Vec::new();
    for occ in &next_ledger.occurrences {
        let assigned_id = existing_import_ids
            .get(&occ.id)
            .map(|s| s.as_str())
            .unwrap_or(import_id)
            .to_owned();
        stored_occurrences.push(StoredOccurrence {
            day: occ.journal_day.clone(),
            segment: occ.segment_key.clone(),
            import_id: assigned_id,
            occurrence: occ.clone(),
        });
    }
    stored_occurrences
}

pub fn verify_marker_on_disk(journal: &Path, marker: &DaylioOperationMarker) -> Result<(), String> {
    for file in &marker.planned_files {
        let note_path = journal
            .join("chronicle")
            .join(&file.day)
            .join(STREAM)
            .join(&file.segment)
            .join("note_transcript.md");

        if file.contents.is_empty() {
            if note_path.exists() {
                return Err(format!(
                    "vacated transcript still exists at {}",
                    note_path.display()
                ));
            }
        } else {
            let on_disk = fs::read(&note_path)
                .map_err(|e| format!("transcript check missing at {}: {e}", note_path.display()))?;
            if on_disk != file.contents.as_bytes() {
                return Err(format!(
                    "transcript content mismatch at {}",
                    note_path.display()
                ));
            }
        }
    }

    let entries_dir = journal.join(DAYLIO_ENTRIES_REL);
    for stored in &marker.stored_occurrences {
        let stem = occurrence_file_stem(&stored.occurrence.id)
            .map_err(|e| format!("failed to get stem for {}: {e}", stored.occurrence.id))?;
        let entry_path = entries_dir.join(format!("{stem}.json"));
        let bytes = fs::read(&entry_path).map_err(|e| {
            format!(
                "ledger entry check missing at {}: {e}",
                entry_path.display()
            )
        })?;
        let on_disk: StoredOccurrence = serde_json::from_slice(&bytes)
            .map_err(|e| format!("ledger entry corrupt at {}: {e}", entry_path.display()))?;
        if on_disk.occurrence.id != stored.occurrence.id
            || on_disk.occurrence.fingerprint != stored.occurrence.fingerprint
            || on_disk.day != stored.day
            || on_disk.segment != stored.segment
            || on_disk.import_id != stored.import_id
        {
            return Err(format!(
                "ledger entry mismatch for {}",
                stored.occurrence.id
            ));
        }
    }

    Ok(())
}

pub fn reconcile_daylio_operation_marker(
    journal: &Path,
    marker: &DaylioOperationMarker,
    locale: &str,
) -> Result<String, String> {
    #[cfg(test)]
    let crash_seam = get_daylio_crash_seam();

    // 1. Write transcript bytes and kind file for each planned file
    for file in &marker.planned_files {
        let seg_dir = journal
            .join("chronicle")
            .join(&file.day)
            .join(STREAM)
            .join(&file.segment);
        let note_path = seg_dir.join("note_transcript.md");

        if file.contents.is_empty() {
            // Vacated window: remove note_transcript.md, display receipt, import_kind.json
            if note_path.is_file() {
                let _ = fs::remove_file(&note_path);
            }
            let display_path =
                solstone_core_format::stored_markdown::display_receipt_path(&note_path);
            if display_path.is_file() {
                let _ = fs::remove_file(&display_path);
            }
            let kind_path = seg_dir.join(solstone_core_format::content::IMPORT_KIND_FILENAME);
            if kind_path.is_file() {
                let _ = fs::remove_file(&kind_path);
            }
            let _ = fs::remove_dir(&seg_dir);
            if let Some(stream_dir) = seg_dir.parent() {
                let _ = fs::remove_dir(stream_dir);
                if let Some(day_dir) = stream_dir.parent() {
                    let _ = fs::remove_dir(day_dir);
                }
            }
        } else {
            // An entry the owner deleted and imports again comes back to its place.
            if solstone_core_segment::reclaim_beside_late_log(&seg_dir)
                .map_err(|e| e.to_string())?
                == solstone_core_segment::Arrival::Removing
            {
                return Err(format!("{} is still being removed", seg_dir.display()));
            }
            solstone_core_import_sources::save::write_segment_private(
                &note_path,
                file.contents.as_bytes(),
                file.display_receipt.as_deref(),
            )
            .map_err(|e| format!("failed writing segment at {}: {e}", note_path.display()))?;

            solstone_core_import_sources::daylio::write_note_kind(&seg_dir)?;
        }
    }

    #[cfg(test)]
    if crash_seam == Some(DaylioCrashSeam::AfterTranscriptsBeforeLedger) {
        return Err("interrupted before ledger".to_owned());
    }

    // 2. Write ledger entries
    write_daylio_entries(journal, &marker.stored_occurrences)?;

    // 3. Verify on-disk ledger identities and transcript bytes match the marker
    verify_marker_on_disk(journal, marker)?;

    #[cfg(test)]
    if crash_seam == Some(DaylioCrashSeam::AfterLedgerBeforeReceipt) {
        return Err("interrupted before receipt".to_owned());
    }

    // 4. Record unbound source
    if let Err(error) = solstone_core_segment::record_unbound_source(journal, STREAM, "daylio") {
        log::warn!("daylio unbound source record {}: {error}", marker.import_id);
    }

    // 5. Write manifest & content manifest
    let source_hash_str = solstone_core_import::read_provenance(journal, &marker.import_id)
        .ok()
        .flatten()
        .and_then(|m| {
            m.get("source_hash")
                .and_then(Value::as_str)
                .map(|s| s.to_owned())
        })
        .unwrap_or_default();

    let touched_set: BTreeSet<&str> = marker
        .touched_occurrence_ids
        .iter()
        .map(|s| s.as_str())
        .collect();

    let touched_occurrences: Vec<&Occurrence> = marker
        .stored_occurrences
        .iter()
        .filter(|s| {
            if !touched_set.is_empty() {
                touched_set.contains(s.occurrence.id.as_str())
            } else {
                s.import_id == marker.import_id
            }
        })
        .map(|s| &s.occurrence)
        .collect();

    let mut days_set: BTreeSet<String> = touched_occurrences
        .iter()
        .map(|occ| occ.journal_day.clone())
        .collect();
    for file in &marker.planned_files {
        if file.contents.is_empty() {
            days_set.insert(file.day.clone());
        }
    }
    let mut days: Vec<String> = days_set.into_iter().collect();
    days.sort();

    let mut files_created: Vec<String> = marker
        .planned_files
        .iter()
        .filter(|f| !f.contents.is_empty())
        .map(|f| {
            journal
                .join("chronicle")
                .join(&f.day)
                .join(STREAM)
                .join(&f.segment)
                .join("note_transcript.md")
                .display()
                .to_string()
        })
        .collect();
    files_created.sort();

    let entry_count = touched_occurrences.len() as u64;

    let source_hash = solstone_core_import::SourceHash::new(source_hash_str);
    solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
        journal_root: journal,
        import_id: &marker.import_id,
        source_type: "daylio",
        source_hash: &source_hash,
        entry_count,
        days_affected: &days,
        files_created: &files_created,
        imported_via: "native",
        link_id: None,
        observer_handle: None,
        raw_retention: None,
        span: None,
    })
    .map_err(|e| format!("write_manifest failed: {e}"))?;

    // Write content_manifest.jsonl for browsable import content
    let content_manifest_path = journal
        .join("imports")
        .join(&marker.import_id)
        .join("content_manifest.jsonl");
    let mut content_lines = String::new();
    for occ in &touched_occurrences {
        let title = if !occ.title.trim().is_empty() {
            occ.title.trim()
        } else if !occ.mood.trim().is_empty() {
            occ.mood.trim()
        } else {
            "Daylio"
        };
        let preview = if !occ.body.trim().is_empty() {
            occ.body.trim()
        } else if !occ.activities.trim().is_empty() {
            occ.activities.trim()
        } else {
            occ.mood.trim()
        };
        let row = serde_json::json!({
            "id": occ.id,
            "title": title,
            "date": occ.journal_day,
            "type": "note",
            "preview": preview,
            "segments": [{
                "day": occ.journal_day,
                "key": occ.segment_key,
                "stream": STREAM,
            }],
            "stream": STREAM,
        });
        content_lines.push_str(&row.to_string());
        content_lines.push('\n');
    }
    if !content_lines.is_empty() {
        if let Some(parent) = content_manifest_path.parent() {
            let _ = create_directory_with_mode(parent, 0o700);
        }
        atomic_replace(
            &content_manifest_path,
            content_lines.as_bytes(),
            AtomicWriteOptions { mode: Some(0o600) },
        )
        .map_err(|e| format!("failed writing content manifest: {e}"))?;
    }

    // The completed state can be observed immediately, so install its receipt first.
    let kept_original =
        solstone_core_import::originals::captured_choice(journal, &marker.import_id)
            .unwrap_or(false);
    let receipt_text = render_daylio_receipt(locale, &marker.counts, kept_original);
    let finish_path = journal
        .join("imports")
        .join(&marker.import_id)
        .join("finish.txt");
    atomic_replace(
        &finish_path,
        receipt_text.as_bytes(),
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|e| e.to_string())?;

    let metadata = solstone_core_import::read_import_metadata(journal, &marker.import_id)
        .map_err(|error| error.to_string())?;
    let solstone_core_import::AttemptRead::Present(facts) =
        solstone_core_import::read_attempt_facts(&metadata)
    else {
        return Err("missing Daylio import attempt".to_owned());
    };
    // An attempt can end as completed with its notes not published: a day's
    // marker couldn't be written, say. That is tried again too.
    let published = facts.state == solstone_core_import::AttemptState::Completed
        && solstone_core_import::project_import_result(journal, &marker.import_id).status
            == solstone_core_import::ProjectionStatus::Success;
    let generation = if !published && facts.state != solstone_core_import::AttemptState::Running {
        solstone_core_import::admit_running_attempt(
            journal,
            &marker.import_id,
            crate::registry::now_ms(),
            Some("daylio"),
        )
        .map_err(|e| e.to_string())?
        .generation
    } else {
        facts.generation
    };
    if !published {
        let note_segments: Vec<solstone_core_import::text::TextCreated> = marker
            .planned_files
            .iter()
            .filter(|f| !f.contents.is_empty())
            .map(|f| solstone_core_import::text::TextCreated {
                day: f.day.clone(),
                segment: f.segment.clone(),
                stream: STREAM.to_owned(),
                hints: solstone_core_segment::StreamHints::default(),
                path: journal
                    .join("chronicle")
                    .join(&f.day)
                    .join(STREAM)
                    .join(&f.segment)
                    .join("note_transcript.md"),
            })
            .collect();
        crate::import_publication::finish_import_attempt(
            journal,
            &marker.import_id,
            generation,
            "daylio",
            crate::import_publication::ImportTerminalInput::Success(&note_segments),
        )
        .map_err(|e| format!("finish_import_attempt failed: {e}"))?;
    }

    if solstone_core_import::project_import_result(journal, &marker.import_id).status
        != solstone_core_import::ProjectionStatus::Success
    {
        return Err("Daylio publication did not finish".to_owned());
    }
    if let Some(path) = metadata
        .get("file_path")
        .and_then(serde_json::Value::as_str)
    {
        // This helper validates the staged-upload witness, path, digest and generation.
        solstone_core_import::originals::discard_finished_upload(
            journal,
            &marker.import_id,
            Path::new(path),
            generation,
            false,
        )?;
    }

    // 8. Remove the marker only after writes succeed
    remove_daylio_operation_marker(journal).map_err(|e| e.to_string())?;

    Ok(receipt_text)
}

pub fn load_daylio_ledger(journal: &Path) -> Result<Ledger, String> {
    let entries_dir = journal.join(DAYLIO_ENTRIES_REL);
    let listing = match fs::read_dir(&entries_dir) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Ledger {
                version: 1,
                occurrences: Vec::new(),
            });
        }
        Err(e) => return Err(e.to_string()),
    };
    let mut occurrences = Vec::new();
    for entry_res in listing {
        let entry = entry_res.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let stored: StoredOccurrence = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        occurrences.push(stored.occurrence);
    }
    occurrences.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Ledger {
        version: 1,
        occurrences,
    })
}

pub fn write_daylio_entries(
    journal: &Path,
    stored_occurrences: &[StoredOccurrence],
) -> Result<(), String> {
    let root = journal.join(DAYLIO_ENTRIES_REL);
    create_directory_with_mode(&root, 0o700).map_err(|e| e.to_string())?;

    let mut desired_stems = BTreeSet::new();
    for stored in stored_occurrences {
        let stem = occurrence_file_stem(&stored.occurrence.id).map_err(|e| e.to_string())?;
        desired_stems.insert(stem.clone());
        let file_name = format!("{stem}.json");
        let path = root.join(&file_name);

        let bytes = serde_json::to_vec(stored).map_err(|e| e.to_string())?;
        atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
            .map_err(|e| e.to_string())?;
    }

    let listing = fs::read_dir(&root).map_err(|e| e.to_string())?;
    for entry in listing.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("json")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            if stem == "operation" {
                continue;
            }
            if !desired_stems.contains(stem)
                && let Err(e) = fs::remove_file(&path)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                return Err(format!(
                    "failed to remove obsolete entry at {}: {e}",
                    path.display()
                ));
            }
        }
    }

    Ok(())
}

pub fn snapshot_window_hashes(
    journal: &Path,
    files: &[PlannedFile],
) -> Result<BTreeMap<String, String>, std::io::Error> {
    let mut snapshots = BTreeMap::new();
    for file in files {
        let key = format!("{}/{}", file.day, file.segment);
        if snapshots.contains_key(&key) {
            continue;
        }
        let path = journal
            .join("chronicle")
            .join(&file.day)
            .join(STREAM)
            .join(&file.segment)
            .join("note_transcript.md");
        let hash = match fs::read(&path) {
            Ok(bytes) => bytes_to_hex(&Sha256::digest(&bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => "absent".to_owned(),
            Err(e) => return Err(e),
        };
        snapshots.insert(key, hash);
    }
    Ok(snapshots)
}

pub struct ParsedSelection {
    pub date_range: Option<(jiff::civil::Date, jiff::civil::Date)>,
    pub source_zone_str: String,
    pub page_index: u32,
    pub omit: BTreeSet<u64>,
    pub choices: Vec<Choice>,
    pub fold_choices: BTreeMap<String, FoldSide>,
}

pub fn parse_daylio_selection(
    selection: &BulkSelection,
    diary: &Diary,
    ledger: &Ledger,
    locale: &str,
) -> Result<ParsedSelection, String> {
    let selection_err = || text(locale, "journal.window.import.daylio.selection");

    let date_range = match (selection.get("from"), selection.get("through")) {
        (Some(f), Some(t)) if !f.is_empty() && !t.is_empty() => {
            let from: jiff::civil::Date = f.parse().map_err(|_| selection_err())?;
            let through: jiff::civil::Date = t.parse().map_err(|_| selection_err())?;
            if from > through {
                return Err(selection_err());
            }
            Some((from, through))
        }
        (Some(f), _) if !f.is_empty() => {
            let from: jiff::civil::Date = f.parse().map_err(|_| selection_err())?;
            Some((from, jiff::civil::Date::MAX))
        }
        (_, Some(t)) if !t.is_empty() => {
            let through: jiff::civil::Date = t.parse().map_err(|_| selection_err())?;
            Some((jiff::civil::Date::MIN, through))
        }
        _ => None,
    };

    let source_zone_str = selection.get("zone").cloned().unwrap_or_default();
    if !source_zone_str.is_empty()
        && solstone_core_import_sources::import_zone(&source_zone_str).is_err()
    {
        return Err(render(
            locale,
            "journal.window.import.daylio.zone.unknown",
            &[(
                "zone",
                solstone_core_window_catalog::Value::String(&source_zone_str),
            )],
        ));
    }

    let existing_occurrence_ids: BTreeSet<&str> =
        ledger.occurrences.iter().map(|o| o.id.as_str()).collect();

    let page_index = match selection.get("page") {
        None => 0,
        Some(p) => match p.parse::<u32>() {
            Ok(p_num) if p_num >= 1 => p_num - 1,
            _ => return Err(selection_err()),
        },
    };

    let mut omit = BTreeSet::new();
    let mut choices = Vec::new();
    let mut fold_choices = BTreeMap::new();

    for (k, v) in selection {
        if let Some(rest) = k.strip_prefix("row.") {
            let record: u64 = rest.parse().map_err(|_| selection_err())?;
            let has_row = diary.rows.iter().any(|r| r.record == record)
                || diary.failures.iter().any(|f| match f {
                    solstone_core_import_sources::daylio::RowFailure::FieldCount {
                        record: r,
                        ..
                    }
                    | solstone_core_import_sources::daylio::RowFailure::LocalDate {
                        record: r,
                        ..
                    }
                    | solstone_core_import_sources::daylio::RowFailure::LocalTime { record: r }
                    | solstone_core_import_sources::daylio::RowFailure::Gap { record: r } => {
                        *r == record
                    }
                });
            if !has_row {
                return Err(selection_err());
            }

            match v.as_str() {
                "include" | "unset" => {}
                "omit" => {
                    omit.insert(record);
                }
                "add" => {
                    choices.push(Choice::AddDistinct { incoming: record });
                }
                val if val.starts_with("keep:") => {
                    let target = &val["keep:".len()..];
                    if !existing_occurrence_ids.contains(target) {
                        return Err(selection_err());
                    }
                    choices.push(Choice::KeepExisting {
                        incoming: record,
                        target: target.to_owned(),
                    });
                }
                val if val.starts_with("edit:") => {
                    let target = &val["edit:".len()..];
                    if !existing_occurrence_ids.contains(target) {
                        return Err(selection_err());
                    }
                    choices.push(Choice::RecordEdit {
                        incoming: record,
                        target: target.to_owned(),
                    });
                }
                val if val.starts_with("replace:") => {
                    let occurrence = &val["replace:".len()..];
                    if !existing_occurrence_ids.contains(occurrence) {
                        return Err(selection_err());
                    }
                    choices.push(Choice::Replace {
                        occurrence: occurrence.to_owned(),
                    });
                }
                _ => return Err(selection_err()),
            }
        } else if let Some(target_id) = k.strip_prefix("fold.") {
            match v.as_str() {
                "unset" => {}
                "earlier" => {
                    fold_choices.insert(target_id.to_owned(), FoldSide::Earlier);
                }
                "later" => {
                    fold_choices.insert(target_id.to_owned(), FoldSide::Later);
                }
                _ => return Err(selection_err()),
            }
        }
    }

    Ok(ParsedSelection {
        date_range,
        source_zone_str,
        page_index,
        omit,
        choices,
        fold_choices,
    })
}

pub fn bytes_to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

pub fn compute_daylio_plan_digest(
    plan: &Plan,
    thinking_digest: &str,
    selection: &BulkSelection,
    window_snapshots: &BTreeMap<String, String>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(plan.confirmation);
    hasher.update(b"|thinking:");
    hasher.update(thinking_digest.as_bytes());
    hasher.update(b"|selection:");
    let sorted_sel: BTreeMap<&str, &str> = selection
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    if let Ok(bytes) = serde_json::to_vec(&sorted_sel) {
        hasher.update(&bytes);
    }
    hasher.update(b"|windows:");
    for (k, v) in window_snapshots {
        hasher.update(k.as_bytes());
        hasher.update(b"=");
        hasher.update(v.as_bytes());
        hasher.update(b";");
    }
    bytes_to_hex(&hasher.finalize())
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DaylioConfirmedCounts {
    pub added: usize,
    pub edited: usize,
    pub moved: usize,
    pub skipped: usize,
    pub days: usize,
}

pub fn compute_confirmed_counts(plan: &Plan, request: &PlanRequest<'_>) -> DaylioConfirmedCounts {
    let added = plan.new_entries;
    let skipped = request.omit.len();
    let days = plan
        .size
        .as_ref()
        .map(|s| {
            s.recordings
                .iter()
                .map(|r| r.day.as_str())
                .collect::<BTreeSet<_>>()
                .len()
        })
        .unwrap_or(0);

    let prior_map: BTreeMap<&str, &Occurrence> = request
        .ledger
        .occurrences
        .iter()
        .map(|occ| (occ.id.as_str(), occ))
        .collect();

    let mut edited = 0;
    let mut moved = 0;

    for occ in &plan.next_ledger.occurrences {
        if let Some(prior) = prior_map.get(occ.id.as_str()) {
            if occ.edit_lineage.len() > prior.edit_lineage.len()
                || occ.fingerprint != prior.fingerprint
            {
                edited += 1;
            }
            if occ.journal_day != prior.journal_day || occ.segment_key != prior.segment_key {
                moved += 1;
            }
        }
    }

    DaylioConfirmedCounts {
        added,
        edited,
        moved,
        skipped,
        days,
    }
}

fn sample_text(sample: Option<&ReviewSample>, fallback_record: u64) -> String {
    if let Some(s) = sample {
        if !s.title.trim().is_empty() {
            return s.title.trim().to_owned();
        }
        if !s.body.trim().is_empty() {
            return s.body.trim().to_owned();
        }
        if !s.mood.trim().is_empty() {
            return s.mood.trim().to_owned();
        }
        if !s.activities.trim().is_empty() {
            return s.activities.trim().to_owned();
        }
    }
    fallback_record.to_string()
}

fn daylio_time_controls(
    selection: &BulkSelection,
    locale: &str,
    journal_zone_name: &str,
) -> Vec<Value> {
    let mut bulk_choices = Vec::new();
    bulk_choices.push(json!({
        "key": "from",
        "type": "date",
        "label": text(locale, "journal.window.search.date.from"),
        "selected": selection.get("from").cloned().unwrap_or_default(),
    }));
    bulk_choices.push(json!({
        "key": "through",
        "type": "date",
        "label": text(locale, "journal.window.search.date.through"),
        "selected": selection.get("through").cloned().unwrap_or_default(),
    }));
    let selected_zone = match selection.get("zone") {
        Some(z) if !z.is_empty() => z.clone(),
        _ => journal_zone_name.to_owned(),
    };
    bulk_choices.push(json!({
        "key": "zone",
        "type": "text",
        "label": text(locale, "journal.window.import.daylio.zone"),
        "selected": selected_zone,
    }));
    bulk_choices
}

/// An owner must be able to correct a persisted range or zone after reopening the app.
pub fn held_time_selection(
    selection: &BulkSelection,
    diary: &Diary,
    ledger: &Ledger,
    locale: &str,
    journal_zone_name: &str,
) -> Option<Value> {
    let time_selection: BulkSelection = selection
        .iter()
        .filter(|(key, _)| matches!(key.as_str(), "from" | "through" | "zone"))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let reason = parse_daylio_selection(&time_selection, diary, ledger, locale).err()?;
    let mut hash = Sha256::new();
    hash.update(b"daylio/invalid-time-selection/v1");
    hash.update(serde_json::to_vec(selection).ok()?);
    Some(json!({
        "schema": "solstone.import.size.v1",
        "plan_digest": bytes_to_hex(&hash.finalize()),
        "ready": false,
        "entries": 0,
        "days": 0,
        "recordings": 0,
        "skipped": 0,
        "bulk_choices": daylio_time_controls(selection, locale, journal_zone_name),
        "review_lines": [reason],
    }))
}

pub fn project_daylio_size(
    diary: &Diary,
    plan: &Plan,
    request: &PlanRequest<'_>,
    selection: &BulkSelection,
    keep_original: bool,
    plan_digest: &str,
    locale: &str,
) -> Value {
    let journal_zone_name = request.journal_zone_name;
    let (days, recordings) = match &plan.size {
        Some(s) => {
            let d = s
                .recordings
                .iter()
                .map(|r| r.day.as_str())
                .collect::<BTreeSet<_>>()
                .len();
            (d, s.recordings.len())
        }
        None => (0, 0),
    };
    let skipped = request.omit.len();
    let is_blocked = !plan.blockers.is_empty() || plan.size.is_none();

    let confirmed_counts = compute_confirmed_counts(plan, request);

    let mut review_lines = Vec::new();
    if is_blocked {
        let mut mapped = false;
        for failure in &diary.failures {
            let (msg_id, rec) = match failure {
                solstone_core_import_sources::daylio::RowFailure::FieldCount { record, .. } => {
                    ("journal.window.import.daylio.row.fields", *record)
                }
                solstone_core_import_sources::daylio::RowFailure::LocalDate { record, .. } => {
                    ("journal.window.import.daylio.row.date", *record)
                }
                solstone_core_import_sources::daylio::RowFailure::LocalTime { record } => {
                    ("journal.window.import.daylio.row.time", *record)
                }
                solstone_core_import_sources::daylio::RowFailure::Gap { record } => {
                    ("journal.window.import.daylio.row.gap", *record)
                }
            };
            let record_str = rec.to_string();
            review_lines.push(render(
                locale,
                msg_id,
                &[(
                    "record",
                    solstone_core_window_catalog::Value::String(&record_str),
                )],
            ));
            mapped = true;
        }
        let mut seen_unresolved_folds = std::collections::HashSet::new();
        for b in &plan.blockers {
            if let Some(pos) = b.find("unresolved fold at ") {
                let fold_key = &b[pos + "unresolved fold at ".len()..];
                if seen_unresolved_folds.insert(fold_key.to_owned()) {
                    let when = if let Some(r) = diary
                        .rows
                        .iter()
                        .find(|r| format!("{}T{}", r.civil_date, r.civil_time) == fold_key)
                    {
                        let clock = if !r.display_clock.is_empty() {
                            &r.display_clock
                        } else {
                            &r.civil_time
                        };
                        format!("{} {}", r.civil_date, clock)
                    } else {
                        fold_key.replace('T', " ")
                    };
                    review_lines.push(render(
                        locale,
                        "journal.window.import.daylio.fold.ask",
                        &[("when", solstone_core_window_catalog::Value::String(&when))],
                    ));
                    mapped = true;
                }
            } else if (b.contains("ambiguous") || b.contains("happened twice"))
                && seen_unresolved_folds.insert(b.clone())
            {
                let when = b.clone();
                review_lines.push(render(
                    locale,
                    "journal.window.import.daylio.fold.ask",
                    &[("when", solstone_core_window_catalog::Value::String(&when))],
                ));
                mapped = true;
            }
        }
        if !mapped {
            for b in &plan.blockers {
                review_lines.push(b.clone());
            }
        }
    } else {
        if confirmed_counts.added > 0 {
            review_lines.push(render(
                locale,
                "journal.window.import.daylio.review.add",
                &[(
                    "count",
                    solstone_core_window_catalog::Value::Cardinal(confirmed_counts.added as i64),
                )],
            ));
        }
        if confirmed_counts.edited > 0 {
            review_lines.push(render(
                locale,
                "journal.window.import.daylio.review.update",
                &[(
                    "count",
                    solstone_core_window_catalog::Value::Cardinal(confirmed_counts.edited as i64),
                )],
            ));
        }
        if confirmed_counts.moved > 0 {
            review_lines.push(render(
                locale,
                "journal.window.import.daylio.review.move",
                &[(
                    "count",
                    solstone_core_window_catalog::Value::Cardinal(confirmed_counts.moved as i64),
                )],
            ));
        }
        if skipped > 0 {
            review_lines.push(render(
                locale,
                "journal.window.import.daylio.review.omit",
                &[(
                    "count",
                    solstone_core_window_catalog::Value::Cardinal(skipped as i64),
                )],
            ));
        }
    }

    let page_index = match selection.get("page") {
        None => 0,
        Some(p) => match p.parse::<u32>() {
            Ok(p_num) if p_num >= 1 => p_num - 1,
            _ => 0,
        },
    };
    let review_p = review_page(diary, request, page_index);

    let mut bulk_choices = daylio_time_controls(selection, locale, journal_zone_name);
    if review_p.page_count > 1 {
        let page_options: Vec<Value> = (1..=review_p.page_count)
            .map(|p| {
                let p_str = p.to_string();
                json!({
                    "value": p_str.clone(),
                    "label": p_str,
                })
            })
            .collect();
        bulk_choices.push(json!({
            "key": "page",
            "type": "select",
            "label": text(locale, "journal.window.import.daylio.page"),
            "selected": (page_index + 1).to_string(),
            "options": page_options,
        }));
    }

    let mut seen_fold_keys = std::collections::HashSet::new();

    for row in &review_p.rows {
        let rec = row.record;
        let row_key = format!("row.{rec}");
        let diary_row = diary.rows.iter().find(|r| r.record == rec);
        let row_clock = diary_row
            .map(|r| {
                if !r.display_clock.is_empty() {
                    r.display_clock.clone()
                } else {
                    r.civil_time.clone()
                }
            })
            .unwrap_or_else(|| rec.to_string());
        let row_sample_str = sample_text(row.sample.as_ref(), rec);

        if row.kind == ReviewKind::UnplacedFold {
            let (planner_key, when) = if let Some(r) = diary_row {
                let clock = if !r.display_clock.is_empty() {
                    &r.display_clock
                } else {
                    &r.civil_time
                };
                (
                    format!("{}T{}", r.civil_date, r.civil_time),
                    format!("{} {}", r.civil_date, clock),
                )
            } else if let Some(target) = row.targets.first() {
                let pkey = target.id.split('#').next().unwrap_or(&target.id).to_owned();
                let when_str = pkey.replace('T', " ");
                (pkey, when_str)
            } else {
                continue;
            };
            let fold_key = format!("fold.{planner_key}");
            if seen_fold_keys.insert(fold_key.clone()) {
                let fold_selected = selection
                    .get(&fold_key)
                    .cloned()
                    .unwrap_or_else(|| "unset".to_owned());
                let label = render(
                    locale,
                    "journal.window.import.daylio.fold.ask",
                    &[("when", solstone_core_window_catalog::Value::String(&when))],
                );
                bulk_choices.push(json!({
                    "key": fold_key,
                    "type": "select",
                    "label": label,
                    "selected": fold_selected,
                    "options": [
                        {"value": "unset", "label": "—"},
                        {
                            "value": "earlier",
                            "label": text(locale, "journal.window.import.daylio.fold.earlier")
                        },
                        {
                            "value": "later",
                            "label": text(locale, "journal.window.import.daylio.fold.later")
                        }
                    ]
                }));
            }
            continue;
        }

        let mut options = Vec::new();
        let selected_val = selection.get(&row_key).cloned();

        let mut zone_shift_info = None;
        if (row.kind == ReviewKind::Matched || row.kind == ReviewKind::Replace)
            && let Some(target) = row.targets.first()
            && let Some(stored) = request
                .ledger
                .occurrences
                .iter()
                .find(|o| o.id == target.id)
            && let Some(r) = diary_row
        {
            let parse_civil_dt = |d_str: &str, t_str: &str| -> Option<jiff::civil::DateTime> {
                let dt_parts: Vec<&str> = d_str.split('-').collect();
                let tm_parts: Vec<&str> = t_str.split(':').collect();
                if dt_parts.len() == 3 && tm_parts.len() == 2 {
                    let y = dt_parts[0].parse::<i16>().ok()?;
                    let m = dt_parts[1].parse::<i8>().ok()?;
                    let d = dt_parts[2].parse::<i8>().ok()?;
                    let hr = tm_parts[0].parse::<i8>().ok()?;
                    let min = tm_parts[1].parse::<i8>().ok()?;
                    Some(jiff::civil::date(y, m, d).at(hr, min, 0, 0))
                } else {
                    None
                }
            };

            let stored_instant = (|| {
                let dt = parse_civil_dt(&stored.source_civil_date, &stored.source_civil_minute)?;
                let zone =
                    solstone_core_import_sources::import_zone(&stored.source_zone_name).ok()?;
                let fold = match stored.fold_side.as_deref() {
                    Some("Earlier") => {
                        Some(solstone_core_import_sources::daylio::FoldSide::Earlier)
                    }
                    Some("Later") => Some(solstone_core_import_sources::daylio::FoldSide::Later),
                    _ => None,
                };
                match solstone_core_time::from_local(&zone, dt) {
                    solstone_core_time::LocalResult::Single(z) => Some(z.timestamp()),
                    solstone_core_time::LocalResult::Ambiguous(earlier, later) => match fold {
                        Some(solstone_core_import_sources::daylio::FoldSide::Earlier) => {
                            Some(earlier.timestamp())
                        }
                        Some(solstone_core_import_sources::daylio::FoldSide::Later) => {
                            Some(later.timestamp())
                        }
                        None => None,
                    },
                    _ => None,
                }
            })();

            let candidate_instant = (|| {
                let dt = parse_civil_dt(&r.civil_date, &r.civil_time)?;
                let fold = request
                    .fold_choices
                    .get(&format!("{}T{}", r.civil_date, r.civil_time))
                    .copied();
                match solstone_core_time::from_local(request.source_zone, dt) {
                    solstone_core_time::LocalResult::Single(z) => Some(z.timestamp()),
                    solstone_core_time::LocalResult::Ambiguous(earlier, later) => match fold {
                        Some(solstone_core_import_sources::daylio::FoldSide::Earlier) => {
                            Some(earlier.timestamp())
                        }
                        Some(solstone_core_import_sources::daylio::FoldSide::Later) => {
                            Some(later.timestamp())
                        }
                        None => None,
                    },
                    _ => None,
                }
            })();

            if let (Some(stored_ts), Some(candidate_ts)) = (stored_instant, candidate_instant)
                && let Ok(stored_j_zone) =
                    solstone_core_import_sources::import_zone(&stored.journal_zone_name)
            {
                let stored_zoned = stored_ts.to_zoned_datetime(stored_j_zone);
                let cand_zoned = candidate_ts.to_zoned_datetime(request.journal_zone.clone());

                let stored_date = stored_zoned.date().to_string();
                let stored_clock = stored_zoned.strftime("%H:%M").to_string();
                let stored_offset = stored_zoned.offset();

                let cand_date = cand_zoned.date().to_string();
                let cand_clock = cand_zoned.strftime("%H:%M").to_string();
                let cand_offset = cand_zoned.offset();

                if (stored_date.as_str(), stored_clock.as_str(), stored_offset)
                    != (cand_date.as_str(), cand_clock.as_str(), cand_offset)
                {
                    let (keep_when, replace_when) =
                        if stored_date == cand_date && stored_clock == cand_clock {
                            (
                                format!("{stored_date} {stored_clock} {stored_offset}"),
                                format!("{cand_date} {cand_clock} {cand_offset}"),
                            )
                        } else {
                            (
                                format!("{stored_date} {stored_clock}"),
                                format!("{cand_date} {cand_clock}"),
                            )
                        };
                    let select_label = target
                        .prior
                        .as_ref()
                        .map(|p| sample_text(Some(p), rec))
                        .unwrap_or_else(|| row_sample_str.clone());
                    zone_shift_info =
                        Some((keep_when, replace_when, target.id.clone(), select_label));
                }
            }
        }

        if let Some((keep_when, replace_when, target_id, select_label)) = zone_shift_info {
            let default_sel = format!("keep:{target_id}");
            let selected = selected_val.unwrap_or(default_sel);

            options.push(json!({
                "value": format!("keep:{target_id}"),
                "label": render(
                    locale,
                    "journal.window.import.daylio.choice.keep.on",
                    &[(
                        "when",
                        solstone_core_window_catalog::Value::String(&keep_when),
                    )],
                ),
            }));
            options.push(json!({
                "value": format!("replace:{target_id}"),
                "label": render(
                    locale,
                    "journal.window.import.daylio.choice.move.to",
                    &[(
                        "when",
                        solstone_core_window_catalog::Value::String(&replace_when),
                    )],
                ),
            }));

            bulk_choices.push(json!({
                "key": row_key,
                "type": "select",
                "label": select_label,
                "selected": selected,
                "options": options,
            }));
            continue;
        }

        match row.kind {
            ReviewKind::Conflict => {
                let selected = selected_val.unwrap_or_else(|| "unset".to_owned());
                options.push(json!({"value": "unset", "label": "—"}));
                options.push(json!({
                    "value": "add",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.add",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                for target in &row.targets {
                    let target_sample = sample_text(target.prior.as_ref(), rec);
                    options.push(json!({
                        "value": format!("keep:{}", target.id),
                        "label": render(
                            locale,
                            "journal.window.import.daylio.choice.keep",
                            &[(
                                "sample",
                                solstone_core_window_catalog::Value::String(&target_sample),
                            )],
                        ),
                    }));
                    options.push(json!({
                        "value": format!("edit:{}", target.id),
                        "label": render(
                            locale,
                            "journal.window.import.daylio.choice.edit",
                            &[(
                                "sample",
                                solstone_core_window_catalog::Value::String(&target_sample),
                            )],
                        ),
                    }));
                }
                options.push(json!({
                    "value": "omit",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.omit",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                bulk_choices.push(json!({
                    "key": row_key,
                    "type": "select",
                    "label": row_clock,
                    "selected": selected,
                    "options": options,
                }));
            }
            ReviewKind::Replace => {
                let default_sel = row
                    .targets
                    .first()
                    .map(|t| format!("replace:{}", t.id))
                    .unwrap_or_else(|| "omit".to_owned());
                let selected = selected_val.unwrap_or(default_sel);
                for target in &row.targets {
                    let target_sample = sample_text(target.prior.as_ref(), rec);
                    options.push(json!({
                        "value": format!("replace:{}", target.id),
                        "label": render(
                            locale,
                            "journal.window.import.daylio.choice.replace",
                            &[(
                                "sample",
                                solstone_core_window_catalog::Value::String(&target_sample),
                            )],
                        ),
                    }));
                }
                options.push(json!({
                    "value": "omit",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.omit",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                bulk_choices.push(json!({
                    "key": row_key,
                    "type": "select",
                    "label": row_clock,
                    "selected": selected,
                    "options": options,
                }));
            }
            ReviewKind::Failure | ReviewKind::Gap => {
                let selected = selected_val.unwrap_or_else(|| "include".to_owned());
                options.push(json!({
                    "value": "include",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.include",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                options.push(json!({
                    "value": "omit",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.omit",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                bulk_choices.push(json!({
                    "key": row_key,
                    "type": "select",
                    "label": row_clock,
                    "selected": selected,
                    "options": options,
                }));
            }
            ReviewKind::Matched | ReviewKind::Ready | ReviewKind::OutsideRange => {
                // Pre-matched or filtered rows do not expose interactive selects
            }
            _ => {
                let selected = selected_val.unwrap_or_else(|| {
                    if row.kind == ReviewKind::Omitted {
                        "omit".to_owned()
                    } else {
                        "include".to_owned()
                    }
                });
                options.push(json!({
                    "value": "include",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.include",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                options.push(json!({
                    "value": "omit",
                    "label": render(
                        locale,
                        "journal.window.import.daylio.choice.omit",
                        &[(
                            "sample",
                            solstone_core_window_catalog::Value::String(&row_sample_str),
                        )],
                    ),
                }));
                bulk_choices.push(json!({
                    "key": row_key,
                    "type": "select",
                    "label": row_clock,
                    "selected": selected,
                    "options": options,
                }));
            }
        }
    }

    let ready =
        !is_blocked && (plan.new_entries > 0 || plan.changed_placements > 0 || keep_original);

    let mut size = json!({
        "schema": "solstone.import.size.v1",
        "entries": plan.new_entries,
        "days": days,
        "recordings": recordings,
        "skipped": skipped,
        "ready": ready,
        "nothing_new": !is_blocked && !ready,
        "plan_digest": plan_digest,
        "review_lines": review_lines,
        "bulk_choices": bulk_choices,
    });
    if !is_blocked {
        let work = BulkReviewWork {
            changed_segments: plan.changed_placements,
            attachment_thoughts: 0,
        };
        size["estimated_thoughts"] = json!(work.estimated_thoughts());
    }
    size
}

pub fn render_daylio_receipt(
    locale: &str,
    counts: &DaylioConfirmedCounts,
    kept_original: bool,
) -> String {
    use solstone_core_window_catalog::Value;

    let mut parts = Vec::new();
    if counts.added == 0 && counts.edited == 0 {
        parts.push(text(locale, "journal.window.import.daylio.unchanged"));
    } else {
        if counts.added > 0 {
            parts.push(render(
                locale,
                "journal.window.import.daylio.added",
                &[("count", Value::Cardinal(counts.added as i64))],
            ));
        }
        if counts.edited > 0 {
            parts.push(render(
                locale,
                "journal.window.import.daylio.edited",
                &[("count", Value::Cardinal(counts.edited as i64))],
            ));
        }
    }

    if counts.moved > 0 {
        parts.push(render(
            locale,
            "journal.window.import.daylio.moved",
            &[("count", Value::Cardinal(counts.moved as i64))],
        ));
    }

    if counts.skipped > 0 {
        parts.push(render(
            locale,
            "journal.window.import.daylio.skipped",
            &[("count", Value::Cardinal(counts.skipped as i64))],
        ));
    }

    if counts.days > 0 {
        parts.push(render(
            locale,
            "journal.window.import.daylio.days",
            &[("count", Value::Cardinal(counts.days as i64))],
        ));
    }

    if kept_original {
        parts.push(text(locale, "journal.window.import.daylio.kept"));
    }

    parts.join(" ")
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DaylioCrashSeam {
    AfterTranscriptsBeforeLedger,
    AfterLedgerBeforeReceipt,
}

#[cfg(test)]
thread_local! {
    pub static DAYLIO_CRASH_SEAM: std::cell::RefCell<Option<DaylioCrashSeam>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn set_daylio_crash_seam(seam: Option<DaylioCrashSeam>) {
    DAYLIO_CRASH_SEAM.with(|s| *s.borrow_mut() = seam);
}

#[cfg(test)]
pub fn get_daylio_crash_seam() -> Option<DaylioCrashSeam> {
    DAYLIO_CRASH_SEAM.with(|s| *s.borrow())
}

#[test]
fn import_choices_daylio_zone() {
    let diary = Diary {
        layout: solstone_core_import_sources::daylio::Layout::Modern,
        rows: vec![],
        failures: vec![],
        extra_columns: vec![],
    };
    for zone in ["Asia/Kolkata", "Asia/Calcutta"] {
        let selection = BulkSelection::from([("zone".to_owned(), zone.to_owned())]);
        assert!(
            parse_daylio_selection(&selection, &diary, &Ledger::default(), "en-US").is_ok(),
            "{zone}"
        );
    }
}

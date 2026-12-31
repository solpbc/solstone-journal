// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unified result projection across import attempts, publication outcomes, and retained manifests.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_journal_io::path_lexists;
use solstone_core_system::speech_routing::recording_waits_for_a_change;

use crate::metadata::{
    AttemptFacts, AttemptFailureStage, AttemptHolder, AttemptRead, AttemptState,
    IMPORT_FAILED_REASON, IMPORT_UNCONFIRMED_REASON, StagedEntityList, StagedEntityRecord,
    attempt_holder, queued_task_ms, read_attempt_facts, read_provenance,
};
use crate::publish::{PublicationRecord, PublicationStatus};

/// User-facing projection status of an import attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectionStatus {
    Success,
    Failed,
    Running,
    Pending,
    Unavailable,
    Unconfirmed,
    /// An older record that says when the import finished, and neither how it
    /// went nor anything that failed. It has no status to show.
    OutcomeUnrecorded,
}

impl ProjectionStatus {
    /// The status as it goes out, or `None` for an import that has none.
    #[must_use]
    pub fn as_str(&self) -> Option<&'static str> {
        match self {
            Self::Success => Some("success"),
            Self::Failed => Some("failed"),
            Self::Running => Some("running"),
            Self::Pending => Some("pending"),
            Self::Unavailable => Some("unavailable"),
            Self::Unconfirmed => Some("unconfirmed"),
            Self::OutcomeUnrecorded => None,
        }
    }
}

/// The maximum number of staged entities projected into memory and API responses.
pub const MAX_PROJECTED_STAGED_ENTITIES: usize = 50;

/// Entities set aside during a journal-archive merge, bounded for projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectedStagedEntities {
    pub attempt_id: String,
    pub rows: Vec<StagedEntityRecord>,
    pub omitted: usize,
}

/// The parts of its recordings an import couldn't read, kept with its records.
pub const AUDIO_GAPS_FILE: &str = "audio-gaps.json";

/// A part of one recording that couldn't be read, in an import whose other parts came in.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AudioGap {
    /// Which of the import's recordings it's from: two in one entry can share a time. An
    /// import of one recording has 0.
    #[serde(default)]
    pub recording: usize,
    /// When that recording began, on the owner's clock: `YYYYMMDD_HHMMSS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_at: Option<String>,
    pub start_offset_seconds: f64,
    pub duration_seconds: f64,
    /// What the media library said, or that nothing could be read there.
    pub reason: String,
}

/// Those parts, for an import that brought in the rest: its list, or an audio file's own
/// record. Parts that run on are one.
#[must_use]
pub fn audio_gaps(journal_root: &Path, import_id: &str) -> Vec<AudioGap> {
    let Ok(directory) = crate::staging::import_directory(journal_root, import_id) else {
        return Vec::new();
    };
    let read = |name: &str| -> Option<Value> {
        serde_json::from_slice(&fs::read(directory.join(name)).ok()?).ok()
    };
    let parts = read(AUDIO_GAPS_FILE)
        .or_else(|| read("audio-import.json")?.get("dropped_chunks").cloned())
        .and_then(|parts| serde_json::from_value::<Vec<AudioGap>>(parts).ok())
        .unwrap_or_default();
    let mut gaps: Vec<AudioGap> = Vec::new();
    for part in parts {
        match gaps.last_mut() {
            Some(last)
                if last.recording == part.recording
                    && (last.start_offset_seconds + last.duration_seconds
                        - part.start_offset_seconds)
                        .abs()
                        < 1.0 =>
            {
                last.duration_seconds += part.duration_seconds;
            }
            _ => gaps.push(part),
        }
    }
    gaps
}

/// Unified projection of an import item across all stages and record files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportProjection {
    pub import_id: String,
    pub source_type: String,
    pub source_display: String,
    pub status: ProjectionStatus,
    pub error: Option<String>,
    pub error_stage: Option<String>,
    pub created_at: f64,
    pub imported_at: f64,
    pub entries_written: Option<u64>,
    pub entities_seeded: Option<u64>,
    pub total_files_created: Option<u64>,
    pub duration_ms: Option<u64>,
    pub date_range: Option<(String, String)>,
    pub days_affected: Vec<String>,
    pub target_day: Option<String>,
    pub unavailable_description: Option<String>,
    pub unavailable_pages: Option<u64>,
    pub has_gaps: bool,
    pub task_id: Option<String>,
    pub upload_timestamp: Option<f64>,
    pub original_filename: Option<String>,
    pub file_size: Option<u64>,
    pub mime_type: Option<String>,
    pub setting: Option<String>,
    pub staged_path: Option<String>,
    pub principal_collision: Option<Value>,
    pub merge_summary: Option<Value>,
    pub staged_entities: Option<ProjectedStagedEntities>,
    pub attempt: Option<AttemptFacts>,
    pub generation: Option<u64>,
    pub attempt_id: Option<String>,
    pub raw_metadata: Option<Value>,
    pub raw_publication: Option<Value>,
    pub archive_status: Option<crate::audio_archive::AudioArchiveStatus>,
}

impl ImportProjection {
    /// True for an import the native producer wrote: an attempt record or a typed
    /// publication record. Rows from the other importers keep their recorded shape.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.archive_status.is_some()
            || self.attempt.is_some()
            || self
                .raw_publication
                .as_ref()
                .and_then(|record| record.get("schema"))
                .and_then(Value::as_str)
                .is_some_and(|schema| {
                    matches!(
                        schema,
                        crate::publish::PUBLICATION_SCHEMA
                            | crate::publish::LEGACY_PUBLICATION_SCHEMA
                    )
                })
    }

    /// The facts a native row carries beyond the recorded legacy row shape. A measured
    /// zero stays `0` and an unknown value stays `null`; nothing is summed or defaulted.
    #[must_use]
    pub fn native_row_overlay(&self) -> Map<String, Value> {
        let number =
            |value: Option<u64>| value.map_or(Value::Null, |count| serde_json::json!(count));
        let mut map = Map::new();
        map.insert(
            "source_type".to_owned(),
            Value::String(self.source_type.clone()),
        );
        map.insert(
            "target_day".to_owned(),
            self.target_day
                .as_ref()
                .map_or(Value::Null, |day| Value::String(day.clone())),
        );
        map.insert("entries_written".to_owned(), number(self.entries_written));
        map.insert("entities_seeded".to_owned(), number(self.entities_seeded));
        map.insert(
            "total_files_created".to_owned(),
            number(self.total_files_created),
        );
        map.insert("duration_ms".to_owned(), number(self.duration_ms));
        map.insert(
            "date_range".to_owned(),
            self.date_range
                .as_ref()
                .map_or(Value::Null, |(start, end)| serde_json::json!([start, end])),
        );
        map.insert("generation".to_owned(), number(self.generation));
        if let Some(attempt_id) = &self.attempt_id {
            map.insert("attempt_id".to_owned(), Value::String(attempt_id.clone()));
        }
        // Only that the description is missing goes out on a row: the provider's own
        // error text stays in the durable record and is not an owner-facing fact.
        map.insert(
            "unavailable_description".to_owned(),
            self.unavailable_description
                .as_ref()
                .map_or(Value::Null, |_| {
                    Value::String("description unavailable".to_owned())
                }),
        );
        map.insert(
            "unavailable_pages".to_owned(),
            number(self.unavailable_pages),
        );
        map.insert("has_gaps".to_owned(), Value::Bool(self.has_gaps));
        if let Some(failed) = self.attempt.as_ref().and_then(|facts| facts.input_failures) {
            map.insert("input_failures".to_owned(), serde_json::json!(failed));
        }
        if let Some(status) = &self.archive_status {
            overlay_archive_status(&mut map, status);
        }
        map
    }

    /// Convert projection into a JSON-compatible map preserving null vs measured zero.
    #[must_use]
    pub fn to_json_map(&self) -> Map<String, Value> {
        let mut map = Map::new();
        map.insert(
            "import_id".to_owned(),
            Value::String(self.import_id.clone()),
        );
        map.insert(
            "timestamp".to_owned(),
            Value::String(self.import_id.clone()),
        );
        map.insert("created_at".to_owned(), serde_json::json!(self.created_at));
        map.insert(
            "imported_at".to_owned(),
            serde_json::json!(self.imported_at),
        );
        map.insert(
            "source_type".to_owned(),
            Value::String(self.source_type.clone()),
        );
        map.insert(
            "source_display".to_owned(),
            Value::String(self.source_display.clone()),
        );
        map.insert("status".to_owned(), serde_json::json!(self.status.as_str()));
        map.insert(
            "generation".to_owned(),
            self.generation
                .map_or(Value::Null, |g| serde_json::json!(g)),
        );
        if let Some(att) = &self.attempt_id {
            map.insert("attempt_id".to_owned(), Value::String(att.clone()));
        }
        map.insert(
            "error".to_owned(),
            self.error
                .as_ref()
                .map_or(Value::Null, |e| Value::String(e.clone())),
        );
        map.insert(
            "error_stage".to_owned(),
            self.error_stage
                .as_ref()
                .map_or(Value::Null, |s| Value::String(s.clone())),
        );
        map.insert(
            "entries_written".to_owned(),
            self.entries_written
                .map_or(Value::Null, |c| serde_json::json!(c)),
        );
        map.insert(
            "entities_seeded".to_owned(),
            self.entities_seeded
                .map_or(Value::Null, |c| serde_json::json!(c)),
        );
        map.insert(
            "total_files_created".to_owned(),
            self.total_files_created
                .map_or(Value::Null, |c| serde_json::json!(c)),
        );
        map.insert(
            "duration_ms".to_owned(),
            self.duration_ms
                .map_or(Value::Null, |d| serde_json::json!(d)),
        );
        map.insert(
            "date_range".to_owned(),
            self.date_range
                .as_ref()
                .map_or(Value::Null, |(s, e)| serde_json::json!([s, e])),
        );
        map.insert(
            "days_affected".to_owned(),
            serde_json::json!(self.days_affected),
        );
        map.insert(
            "target_day".to_owned(),
            self.target_day
                .as_ref()
                .map_or(Value::Null, |d| Value::String(d.clone())),
        );
        map.insert(
            "unavailable_description".to_owned(),
            self.unavailable_description
                .as_ref()
                .map_or(Value::Null, |u| Value::String(u.clone())),
        );
        map.insert(
            "unavailable_pages".to_owned(),
            self.unavailable_pages
                .map_or(Value::Null, |p| serde_json::json!(p)),
        );
        map.insert("has_gaps".to_owned(), Value::Bool(self.has_gaps));
        map.insert(
            "task_id".to_owned(),
            self.task_id
                .as_ref()
                .map_or(Value::Null, |t| Value::String(t.clone())),
        );
        map.insert(
            "upload_timestamp".to_owned(),
            self.upload_timestamp
                .map_or(Value::Null, |u| serde_json::json!(u)),
        );
        map.insert(
            "original_filename".to_owned(),
            self.original_filename
                .as_ref()
                .map_or(Value::Null, |f| Value::String(f.clone())),
        );
        map.insert(
            "file_size".to_owned(),
            self.file_size.map_or(Value::Null, |s| serde_json::json!(s)),
        );
        map.insert(
            "mime_type".to_owned(),
            self.mime_type
                .as_ref()
                .map_or(Value::Null, |m| Value::String(m.clone())),
        );
        map.insert(
            "setting".to_owned(),
            self.setting
                .as_ref()
                .map_or(Value::Null, |s| Value::String(s.clone())),
        );
        map.insert(
            "staged_path".to_owned(),
            self.staged_path
                .as_ref()
                .map_or(Value::Null, |p| Value::String(p.clone())),
        );
        map.insert(
            "principal_collision".to_owned(),
            self.principal_collision.clone().unwrap_or(Value::Null),
        );
        map.insert(
            "merge_summary".to_owned(),
            self.merge_summary.clone().unwrap_or(Value::Null),
        );
        map.insert(
            "attempt".to_owned(),
            self.attempt.as_ref().map_or(Value::Null, |a| {
                serde_json::to_value(a).unwrap_or(Value::Null)
            }),
        );
        if let Some(status) = &self.archive_status {
            overlay_archive_status(&mut map, status);
            map.insert(
                "archive_status".to_owned(),
                serde_json::to_value(status).unwrap_or(Value::Null),
            );
        }
        map
    }
}

fn overlay_archive_status(
    map: &mut Map<String, Value>,
    status: &crate::audio_archive::AudioArchiveStatus,
) {
    map.insert(
        "source_display".to_owned(),
        Value::String("audio archive".to_owned()),
    );
    map.insert("saved".to_owned(), serde_json::json!(status.saved_parts));
    map.insert(
        "saved_tiles".to_owned(),
        serde_json::json!(status.saved_tiles),
    );
    map.insert(
        "saved_parts".to_owned(),
        serde_json::json!(status.saved_parts),
    );
    map.insert(
        "remaining".to_owned(),
        serde_json::json!(
            status
                .total_parts
                .saturating_sub(status.saved_parts)
                .saturating_sub(status.rejected_parts)
        ),
    );
    map.insert(
        "left_out".to_owned(),
        serde_json::json!(status.size.left_out.values().sum::<usize>()),
    );
    map.insert(
        "left_out_counts".to_owned(),
        serde_json::json!(status.size.left_out),
    );
    map.insert(
        "processing".to_owned(),
        serde_json::json!(status.pending_processing),
    );
    map.insert(
        "processed_parts".to_owned(),
        serde_json::json!(status.processed_parts),
    );
    map.insert(
        "unavailable_parts".to_owned(),
        serde_json::json!(status.unavailable_parts),
    );
    map.insert(
        "rejected_parts".to_owned(),
        serde_json::json!(status.rejected_parts),
    );
    map.insert(
        "save_complete".to_owned(),
        serde_json::json!(status.save_complete),
    );
}

/// Project an import directory's durable records into an authoritative `ImportProjection`.
///
/// This read-only function inspects:
/// - `imports/<import_id>/import.json` (metadata & attempt facts)
/// - `imports/<import_id>/imported.json` (`PublicationRecord`)
/// - `imports/<import_id>/manifest.json` (Image import manifest)
/// - `imports/<import_id>/content_manifest.jsonl` (Document content manifest)
#[must_use]
pub fn project_import_result(journal_root: &Path, import_id: &str) -> ImportProjection {
    let now_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    project_import_result_with_clock(journal_root, import_id, now_sec)
}

#[must_use]
pub fn project_import_result_with_clock(
    journal_root: &Path,
    import_id: &str,
    now_sec: f64,
) -> ImportProjection {
    project(journal_root, import_id, now_sec, true, true)
}

/// The projection of the records as written, without asking whether a running attempt's
/// producer still holds it.
pub(crate) fn project_recorded_import(journal_root: &Path, import_id: &str) -> ImportProjection {
    let now_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    project(journal_root, import_id, now_sec, false, false)
}

fn project(
    journal_root: &Path,
    import_id: &str,
    now_sec: f64,
    ask_holder: bool,
    allow_reread: bool,
) -> ImportProjection {
    let import_dir = journal_root.join("imports").join(import_id);
    let (metadata, raw_metadata, metadata_corrupted) =
        match read_provenance(journal_root, import_id) {
            Ok(Some(meta)) => {
                let raw = Value::Object(meta.clone());
                (Some(meta), Some(raw), false)
            }
            Ok(None) => (None, None, false),
            Err(_) => (None, None, true),
        };

    let archive_record_path = import_dir.join(crate::audio_archive::AUDIO_ARCHIVE_RECORD_FILENAME);
    let (archive_status, archive_corrupted) = if archive_record_path.is_file() {
        match crate::audio_archive::ArchiveStore::open(journal_root, import_id, false)
            .and_then(|store| store.status())
        {
            Ok(status) => (Some(status), false),
            Err(_) => (None, true),
        }
    } else {
        (None, false)
    };

    let imported_path = import_dir.join("imported.json");
    let (imported_raw_value, imported_json_corrupted) =
        if path_lexists(&imported_path).unwrap_or(false) {
            match fs::read(&imported_path) {
                Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                    Ok(val) => (Some(val), false),
                    Err(_) => (None, true),
                },
                Err(_) => (None, true),
            }
        } else {
            (None, false)
        };

    // Read manifest.json if present
    let manifest_path = import_dir.join("manifest.json");
    let (manifest_value, manifest_corrupted) = if manifest_path.is_file() {
        match fs::read(&manifest_path) {
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(val) => (Some(val), false),
                Err(_) => (None, true),
            },
            Err(_) => (None, true),
        }
    } else {
        (None, false)
    };

    let attempt_read = metadata.as_ref().map(read_attempt_facts);
    let attempt_corrupted = matches!(attempt_read, Some(AttemptRead::Malformed));
    let is_corrupted = metadata_corrupted
        || imported_json_corrupted
        || attempt_corrupted
        || manifest_corrupted
        || archive_corrupted;

    // Read in place: a large import's record runs to tens of megabytes.
    let raw_publication = imported_raw_value;
    let publication = raw_publication
        .as_ref()
        .and_then(|value| PublicationRecord::deserialize(value).ok());

    let attempt = match attempt_read {
        Some(AttemptRead::Present(facts)) => Some(facts),
        _ => None,
    };
    let generation = attempt.as_ref().map(|a| a.generation);
    let attempt_id_str = attempt.as_ref().map(|a| a.attempt_id.clone());

    // Read content_manifest.jsonl if present
    let content_manifest_path = import_dir.join("content_manifest.jsonl");
    let mut content_manifest_lines: Vec<Value> = Vec::new();
    let mut content_manifest_corrupted = false;
    if content_manifest_path.is_file() {
        match fs::read_to_string(&content_manifest_path) {
            Ok(content) => {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    match serde_json::from_str::<Value>(trimmed) {
                        Ok(val) => content_manifest_lines.push(val),
                        Err(_) => {
                            content_manifest_corrupted = true;
                            break;
                        }
                    }
                }
            }
            Err(_) => {
                content_manifest_corrupted = true;
            }
        }
    }
    if content_manifest_corrupted {
        content_manifest_lines.clear();
    }

    // Determine source_type and display name
    let raw_pub_obj = raw_publication.as_ref().and_then(Value::as_object);
    let mut source_type = derive_source_type(
        metadata.as_ref(),
        publication.as_ref(),
        raw_pub_obj,
        manifest_value.as_ref(),
        &content_manifest_lines,
    );
    let mut source_display = derive_source_display(&source_type);
    if archive_status.is_some() {
        source_type = "audio_archive".to_owned();
        source_display = "audio archive".to_owned();
    }

    // Extract metadata fields
    let task_id = metadata
        .as_ref()
        .and_then(|m| m.get("task_id").and_then(Value::as_str))
        .map(ToOwned::to_owned);
    let upload_timestamp = metadata.as_ref().and_then(|m| {
        m.get("upload_timestamp").and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_u64().map(|n| n as f64))
                .or_else(|| v.as_i64().map(|n| n as f64))
        })
    });
    let original_filename = metadata
        .as_ref()
        .and_then(|m| m.get("original_filename").and_then(Value::as_str))
        .map(ToOwned::to_owned);
    let file_size = metadata
        .as_ref()
        .and_then(|m| m.get("file_size").and_then(Value::as_u64));
    let mime_type = metadata
        .as_ref()
        .and_then(|m| m.get("mime_type").and_then(Value::as_str))
        .map(ToOwned::to_owned);
    let setting = metadata
        .as_ref()
        .and_then(|m| m.get("setting").and_then(Value::as_str))
        .map(ToOwned::to_owned);
    let staged_path = metadata
        .as_ref()
        .and_then(|m| m.get("file_path").and_then(Value::as_str))
        .map(ToOwned::to_owned);
    // A journal-archive merge records its results in import.json; earlier builds wrote
    // them to imported.json, which an owner's older imports still carry.
    let merge_result = |key: &str| {
        metadata
            .as_ref()
            .and_then(|m| m.get(key))
            .or_else(|| raw_pub_obj.and_then(|raw| raw.get(key)))
            .filter(|value| !value.is_null())
            .cloned()
    };
    let principal_collision = merge_result("principal_collision");
    let merge_summary = merge_result("merge_summary");

    // Extract gaps from attempt or manifests
    let unavailable_description = attempt
        .as_ref()
        .and_then(|a| a.unavailable_description.clone())
        .or_else(|| {
            metadata.as_ref().and_then(|m| {
                m.get("unavailable_description")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned)
            })
        });

    let unavailable_pages = {
        if content_manifest_corrupted || content_manifest_lines.is_empty() {
            None
        } else {
            let mut sum = 0u64;
            let mut all_present = true;
            for entry in &content_manifest_lines {
                if let Some(pages) = entry
                    .get("meta")
                    .and_then(|meta| meta.get("unavailable_pages"))
                    .and_then(Value::as_u64)
                {
                    sum = sum.saturating_add(pages);
                } else {
                    all_present = false;
                    break;
                }
            }
            if all_present { Some(sum) } else { None }
        }
    };

    let has_gaps = content_manifest_corrupted
        || unavailable_description.is_some()
        || unavailable_pages.is_some_and(|pages| pages > 0)
        || attempt
            .as_ref()
            .and_then(|facts| facts.input_failures)
            .is_some_and(|failed| failed > 0)
        || import_dir.join(AUDIO_GAPS_FILE).is_file();
    let created_at = fs::metadata(&import_dir)
        .and_then(|m| m.created().or_else(|_| m.modified()))
        .map(|t| {
            t.duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64()
        })
        // An unreadable directory has no age: treat it as new rather than as instantly timed out.
        .unwrap_or(now_sec);
    let imported_at = upload_timestamp.map(|ms| ms / 1000.0).unwrap_or(created_at);

    // Determine status & error
    let attempt_and_holder = attempt.as_ref().map(|att| {
        let holder = if ask_holder && att.state == AttemptState::Running {
            attempt_holder(journal_root, import_id)
        } else {
            AttemptHolder::Unknown
        };
        (att, holder)
    });
    if allow_reread
        && ask_holder
        && let Some((att, AttemptHolder::Released)) = attempt_and_holder
        && att.state == AttemptState::Running
    {
        // Producers always write the terminal attempt state in `import.json`
        // before releasing the attempt lock. If a concurrent read observed
        // `Running` just before completion and lock release, re-read once to
        // project the terminal state rather than an interrupted/unconfirmed one.
        let still_same_running = matches!(
            read_provenance(journal_root, import_id),
            Ok(Some(ref refreshed))
                if matches!(
                    read_attempt_facts(refreshed),
                    AttemptRead::Present(ref facts)
                        if facts.state == AttemptState::Running
                            && facts.generation == att.generation
                )
        );
        if !still_same_running {
            return project(journal_root, import_id, now_sec, ask_holder, false);
        }
    }
    let derive = |bound_ms| {
        derive_status_and_errors(
            metadata.as_ref(),
            publication.as_ref(),
            raw_publication.as_ref(),
            attempt_and_holder,
            is_corrupted,
            now_sec,
            created_at,
            bound_ms,
        )
    };
    // The records as written are read once the importer has exited, so their age says nothing.
    let bound_ms = if ask_holder {
        crate::metadata::RUNNING_ATTEMPT_BOUND_MS
    } else {
        u64::MAX
    };
    let (status, error, error_stage) = derive(bound_ms);
    // Asked as the owner asks: a start still queued past the bound is waiting, not lost,
    // until the bound has also passed since another import ran or the start is a day old.
    let now_ms = (now_sec * 1000.0) as u64;
    let queued = metadata
        .as_ref()
        .and_then(queued_task_ms)
        .filter(|at| now_ms.saturating_sub(*at) <= crate::metadata::WAITING_START_BOUND_MS)
        .is_some_and(|at| attempt.as_ref().is_none_or(|att| at > att.started_at_ms));
    let (status, error, error_stage) = if ask_holder
        && queued
        && status == ProjectionStatus::Running
        && task_id
            .as_deref()
            .is_some_and(|task| crate::metadata::lost_queued_start(journal_root, task))
    {
        (
            ProjectionStatus::Failed,
            Some(IMPORT_FAILED_REASON.to_owned()),
            Some("interrupted".into()),
        )
    } else if ask_holder
        && queued
        && error_stage.as_deref() == Some("timeout")
        && crate::metadata::an_attempt_ran_since(journal_root, now_ms.saturating_sub(bound_ms))
    {
        derive(u64::MAX)
    } else {
        (status, error, error_stage)
    };
    // Asked as the owner asks: an audio import that stopped waiting on its segments reads
    // what those segments say now. The record as written is left as written, because the
    // exited-importer settle reads it to decide whether an attempt is still open.
    let (status, error, error_stage) = match (ask_holder, attempt.as_ref(), publication.as_ref()) {
        (true, Some(att), Some(record)) => reconcile_stopped_audio_wait(
            journal_root,
            att,
            record,
            (status, error, error_stage),
            (now_sec * 1000.0) as u64,
        ),
        _ => (status, error, error_stage),
    };

    // Compute metrics
    let duration_ms = attempt.as_ref().and_then(|a| a.duration_ms).or_else(|| {
        metadata
            .as_ref()
            .and_then(|m| m.get("duration_ms").and_then(Value::as_u64))
    });

    let mut metrics = derive_metrics(
        metadata.as_ref(),
        publication.as_ref(),
        raw_publication.as_ref(),
        manifest_value.as_ref(),
        &content_manifest_lines,
    );
    if content_manifest_corrupted || is_corrupted {
        metrics.entries_written = None;
        metrics.total_files_created = None;
    }

    // Entities seeded: 0 for image/pdf/document; None if unknown
    let entities_seeded = if is_corrupted {
        None
    } else {
        match source_type.as_str() {
            "image" | "document" => Some(0),
            _ => metadata
                .as_ref()
                .and_then(|m| m.get("entities_seeded").and_then(Value::as_u64)),
        }
    };

    let staged_entities = metadata
        .as_ref()
        .and_then(|m| m.get("staged_entities"))
        .filter(|v| !v.is_null())
        .and_then(|v| serde_json::from_value::<StagedEntityList>(v.clone()).ok())
        .and_then(|list| {
            let attempt = attempt.as_ref()?;
            if list.attempt_id != attempt.attempt_id {
                return None;
            }
            let total = list.entities.len();
            let (rows, omitted) = if total > MAX_PROJECTED_STAGED_ENTITIES {
                (
                    list.entities[..MAX_PROJECTED_STAGED_ENTITIES].to_vec(),
                    total - MAX_PROJECTED_STAGED_ENTITIES,
                )
            } else {
                (list.entities, 0)
            };
            Some(ProjectedStagedEntities {
                attempt_id: list.attempt_id,
                rows,
                omitted,
            })
        });

    let status = if let Some(status_facts) = &archive_status {
        if status_facts.save_complete && status_facts.pending_processing == 0 {
            ProjectionStatus::Success
        } else if status_facts.save_complete {
            ProjectionStatus::Running
        } else {
            status
        }
    } else {
        status
    };

    ImportProjection {
        import_id: import_id.to_owned(),
        source_type,
        source_display,
        status,
        error,
        error_stage,
        created_at,
        imported_at,
        entries_written: metrics.entries_written,
        entities_seeded,
        total_files_created: metrics.total_files_created,
        duration_ms,
        date_range: metrics.date_range,
        days_affected: metrics.days_affected,
        target_day: metrics.target_day,
        unavailable_description,
        unavailable_pages,
        has_gaps,
        task_id,
        upload_timestamp,
        original_filename,
        file_size,
        mime_type,
        setting,
        staged_path,
        principal_collision,
        merge_summary,
        staged_entities,
        attempt,
        generation,
        attempt_id: attempt_id_str,
        raw_metadata,
        raw_publication,
        archive_status,
    }
}

fn derive_source_type(
    metadata: Option<&Map<String, Value>>,
    publication: Option<&PublicationRecord>,
    raw_publication: Option<&Map<String, Value>>,
    manifest: Option<&Value>,
    content_manifest_lines: &[Value],
) -> String {
    if let Some(st) = manifest
        .and_then(|m| m.get("source_type"))
        .and_then(Value::as_str)
    {
        return st.to_owned();
    }
    if let Some(t) = content_manifest_lines
        .first()
        .and_then(|first| first.get("type"))
        .and_then(Value::as_str)
    {
        return t.to_owned();
    }
    if let Some(pub_rec) = publication {
        for seg in &pub_rec.segments {
            if let Some(suffix) = seg.stream.strip_prefix("import.") {
                return suffix.to_owned();
            }
        }
    }
    if let Some(raw_pub) = raw_publication {
        if let Some(st) = raw_pub.get("source_type").and_then(Value::as_str) {
            return st.to_owned();
        }
        if let Some(imp) = raw_pub.get("importer").and_then(Value::as_str) {
            return imp.to_owned();
        }
    }
    if let Some(meta) = metadata {
        if let Some(st) = meta.get("source_type").and_then(Value::as_str) {
            return st.to_owned();
        }
        if let Some(src) = meta.get("source").and_then(Value::as_str) {
            return src.to_owned();
        }
        // The native producer records the registry source it was started for.
        if let Some(hint) = meta
            .get("source_hint")
            .and_then(Value::as_str)
            .filter(|hint| {
                // Earlier builds stored an absent hint as the literal string "null".
                *hint != "null"
                    && !hint.is_empty()
                    && hint.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            })
        {
            return hint.to_owned();
        }
        if let Some(mime) = meta.get("mime_type").and_then(Value::as_str) {
            let base_mime = mime.split(';').next().unwrap_or(mime).trim();
            if base_mime.starts_with("image/") {
                return "image".to_owned();
            }
            if is_document_mime(base_mime) {
                return "document".to_owned();
            }
        }
        if let Some(name) = meta.get("original_filename").and_then(Value::as_str) {
            let ext = Path::new(name)
                .extension()
                .and_then(|value| value.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();
            if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif") {
                return "image".to_owned();
            }
            if ext == "pdf" || solstone_core_doc_extract::is_unambiguous_document_extension(&ext) {
                return "document".to_owned();
            }
            if ext == "zip" {
                return "archive".to_owned();
            }
        }
    }
    "import".to_owned()
}

fn is_document_mime(mime: &str) -> bool {
    let lower = mime.to_ascii_lowercase();
    lower == "application/pdf"
        || lower == "application/epub+zip"
        || lower == "application/rtf"
        || lower == "text/rtf"
        || lower == "application/x-rtf"
        || lower == "message/rfc822"
        || lower == "application/msword"
        || lower == "application/vnd.ms-excel"
        || lower == "application/vnd.ms-powerpoint"
        || lower.starts_with("application/vnd.oasis.opendocument.")
        || lower.starts_with("application/vnd.openxmlformats-officedocument.")
        || lower.starts_with("application/vnd.ms-word.")
        || lower.starts_with("application/vnd.ms-excel.")
        || lower.starts_with("application/vnd.ms-powerpoint.")
}

fn derive_source_display(source_type: &str) -> String {
    match source_type {
        "image" => "Image".to_owned(),
        "document" => "Document".to_owned(),
        "archive" => "Journal Archive".to_owned(),
        "chatgpt" => "ChatGPT".to_owned(),
        "claude" => "Claude".to_owned(),
        "gemini" => "Gemini".to_owned(),
        "kindle" => "Kindle".to_owned(),
        "obsidian" => "Obsidian".to_owned(),
        "apple_notes" => "Apple Notes".to_owned(),
        "google_takeout" => "Google Takeout".to_owned(),
        "old_blogs" => "old blogs".to_owned(),
        "facebook" => "Facebook".to_owned(),
        "instagram" => "Instagram".to_owned(),
        "linkedin" => "LinkedIn".to_owned(),
        "mem" => "Mem".to_owned(),
        "apple_journal" => "Apple Journal".to_owned(),
        "oura" => "Oura".to_owned(),
        "garmin" => "Garmin".to_owned(),
        "plaud" => "Plaud".to_owned(),
        "audio" => "audio".to_owned(),
        "audio_archive" => "audio archive".to_owned(),
        _ => {
            let mut chars = source_type.chars();
            match chars.next() {
                None => "Import".to_owned(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        }
    }
}

/// The one stream the generic audio importer writes.
const AUDIO_IMPORT_STREAM: &str = "import.audio";
/// The sidecar every audio import chunk's transcript and processing record live in.
const AUDIO_IMPORT_SIDECAR: &str = "imported_audio.jsonl";

/// What an audio import's published segments say now.
enum AudioSegmentsNow {
    /// Every segment holds a terminal transcript record for its own raw media.
    Finished,
    /// A segment's processing failed for good.
    Failed,
    /// Work remains. The newest sidecar write is the last sign of progress.
    Processing { last_progress_ms: Option<u64> },
}

/// Re-read an audio import whose importer stopped waiting while its segments were still
/// processing.
///
/// 🔴 The importer waits a fixed time for transcription, and the only progress it can see is
/// a segment finishing, so a recording that takes longer than that on the owner's computer
/// was recorded `unconfirmed` while it was still processing, and nothing changed the record
/// once the transcript landed. Processing records the importer stopped watching still arrive,
/// so this asks them: all finished reads `success`, a failed one reads `failed`, and work
/// still in progress reads `running` until it has shown no progress for the same bound a
/// running attempt gets. Only the importer's own stall outcome (unconfirmed, no failure
/// reason, publication written) is reconsidered; every other outcome stands.
fn reconcile_stopped_audio_wait(
    journal_root: &Path,
    attempt: &AttemptFacts,
    publication: &PublicationRecord,
    derived: (ProjectionStatus, Option<String>, Option<String>),
    now_ms: u64,
) -> (ProjectionStatus, Option<String>, Option<String>) {
    let stopped_waiting = derived.0 == ProjectionStatus::Unconfirmed
        && derived.2.as_deref() == Some("finalization")
        && attempt.state == AttemptState::Unconfirmed
        && attempt.failure_reason.is_none()
        && publication.status == PublicationStatus::Success;
    if !stopped_waiting {
        return derived;
    }
    match audio_segments_now(journal_root, publication) {
        Some(AudioSegmentsNow::Finished) => (ProjectionStatus::Success, None, None),
        Some(AudioSegmentsNow::Failed) => (
            ProjectionStatus::Failed,
            Some(IMPORT_FAILED_REASON.to_owned()),
            Some("execution".to_owned()),
        ),
        Some(AudioSegmentsNow::Processing { last_progress_ms }) => {
            let last_progress_ms = last_progress_ms
                .into_iter()
                .chain(attempt.finished_at_ms)
                .max()
                .unwrap_or(attempt.started_at_ms);
            if now_ms.saturating_sub(last_progress_ms) > crate::metadata::RUNNING_ATTEMPT_BOUND_MS {
                derived
            } else {
                (ProjectionStatus::Running, None, None)
            }
        }
        None => derived,
    }
}

/// Read each published audio segment's processing record. `None` when the publication is
/// not an audio import's.
fn audio_segments_now(
    journal_root: &Path,
    publication: &PublicationRecord,
) -> Option<AudioSegmentsNow> {
    if publication.segments.is_empty()
        || publication
            .segments
            .iter()
            .any(|segment| segment.stream != AUDIO_IMPORT_STREAM)
    {
        return None;
    }
    let mut finished = true;
    let mut last_progress_ms = None;
    for segment in &publication.segments {
        let directory = journal_root
            .join("chronicle")
            .join(&segment.day)
            .join(&segment.stream)
            .join(&segment.segment);
        let raw = imported_audio_raw(&directory);
        // Filed, and waiting for its language to be offered: the import has nothing left to do.
        if raw.as_ref().is_some_and(|(extension, _)| {
            recording_waits_for_a_change(
                journal_root,
                &directory.join(format!("imported_audio.{extension}")),
            )
        }) {
            continue;
        }
        let sidecar = directory.join(AUDIO_IMPORT_SIDECAR);
        let written_ms = fs::metadata(&sidecar)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|elapsed| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX));
        last_progress_ms = last_progress_ms.max(written_ms);
        let Some(record) = solstone_core_processing_record::read_processing_record_header(&sidecar)
        else {
            finished = false;
            continue;
        };
        if solstone_core_processing_record::is_failure_exhausted(&record) {
            return Some(AudioSegmentsNow::Failed);
        }
        let held = match raw {
            Some((extension, size)) => solstone_core_processing_record::expected_handler(
                &extension,
            )
            .is_some_and(|handler| {
                solstone_core_processing_record::evaluate_terminal_proof(
                    Some(&record),
                    handler,
                    size,
                ) == solstone_core_processing_record::TerminalProofOutcome::Held
            }),
            // A raw released after processing leaves its record as the only proof.
            None => record
                .get("input_size")
                .and_then(Value::as_u64)
                .is_some_and(|size| {
                    solstone_core_processing_record::evaluate_terminal_proof(
                        Some(&record),
                        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
                        size,
                    ) == solstone_core_processing_record::TerminalProofOutcome::Held
                }),
        };
        finished &= held;
    }
    Some(if finished {
        AudioSegmentsNow::Finished
    } else {
        AudioSegmentsNow::Processing { last_progress_ms }
    })
}

/// The extension and size of a segment's `imported_audio.<media>` raw, if it is present.
fn imported_audio_raw(directory: &Path) -> Option<(String, u64)> {
    fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|entry| {
            let path = entry.path();
            let extension = path.extension()?.to_str()?.to_owned();
            (path.file_stem()? == "imported_audio"
                && solstone_core_processing_record::is_media_extension(&extension))
            .then_some(())?;
            Some((extension, entry.metadata().ok()?.len()))
        })
}

#[allow(clippy::too_many_arguments)]
fn derive_status_and_errors(
    metadata: Option<&Map<String, Value>>,
    publication: Option<&PublicationRecord>,
    raw_publication: Option<&Value>,
    attempt: Option<(&AttemptFacts, AttemptHolder)>,
    is_corrupted: bool,
    now_sec: f64,
    created_at: f64,
    bound_ms: u64,
) -> (ProjectionStatus, Option<String>, Option<String>) {
    if is_corrupted {
        return (
            ProjectionStatus::Unavailable,
            Some("import status unavailable".to_owned()),
            Some("storage".to_owned()),
        );
    }

    if metadata.is_none() && publication.is_none() && raw_publication.is_none() {
        return (
            ProjectionStatus::Unavailable,
            Some("import status unavailable".to_owned()),
            Some("storage".to_owned()),
        );
    }

    let now_ms = (now_sec * 1000.0) as u64;
    if let Some((att, holder)) = attempt {
        // A retry queued after this attempt: until its importer admits its own attempt, the
        // import is running again rather than still reading the outcome it is retrying.
        if let Some(queued_ms) = metadata
            .and_then(queued_task_ms)
            .filter(|queued_ms| *queued_ms > att.started_at_ms)
        {
            return if now_ms.saturating_sub(queued_ms) > bound_ms {
                (
                    ProjectionStatus::Unconfirmed,
                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                    Some("timeout".to_owned()),
                )
            } else {
                (ProjectionStatus::Running, None, None)
            };
        }
        match att.state {
            AttemptState::Running => {
                if holder == AttemptHolder::Held {
                    // Its producer still holds the attempt lock, so it is running:
                    // including across the window between writing `imported.json`
                    // and recording completion in `import.json`, and while a retry
                    // runs over a prior generation's `imported.json`.
                    return (ProjectionStatus::Running, None, None);
                }
                if let Some(pub_rec) = publication {
                    if pub_rec.status == PublicationStatus::Failure {
                        return (
                            ProjectionStatus::Failed,
                            Some(IMPORT_FAILED_REASON.to_owned()),
                            Some("publication".to_owned()),
                        );
                    }
                    if pub_rec.status == PublicationStatus::Success {
                        return (
                            ProjectionStatus::Unconfirmed,
                            Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                            Some("finalization".to_owned()),
                        );
                    }
                }
                match holder {
                    AttemptHolder::Held => unreachable!("handled above"),
                    // Its producer is gone (a restart, a crash) without recording an end.
                    AttemptHolder::Released => {
                        return (
                            ProjectionStatus::Unconfirmed,
                            Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                            Some("interrupted".to_owned()),
                        );
                    }
                    AttemptHolder::Unknown => {}
                }
                // Nothing says whether the producer is alive: the wall-clock bound decides.
                if now_ms.saturating_sub(att.started_at_ms) > bound_ms {
                    (
                        ProjectionStatus::Unconfirmed,
                        Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                        Some("timeout".to_owned()),
                    )
                } else {
                    (ProjectionStatus::Running, None, None)
                }
            }
            AttemptState::Unconfirmed => {
                // The producer records Unconfirmed both when it was interrupted and when
                // publication definitively failed; the publication record tells them apart.
                if publication.is_some_and(|record| record.status == PublicationStatus::Failure) {
                    return (
                        ProjectionStatus::Failed,
                        Some(IMPORT_FAILED_REASON.to_owned()),
                        Some("publication".to_owned()),
                    );
                }
                // A producer that knew the import had failed says so with the fixed reason;
                // anything else (an interruption, a completion it could not record, text an
                // earlier build stored) is unconfirmed, and the stored text is never shown.
                let recorded_stage = att
                    .failure_stage
                    .as_deref()
                    .and_then(AttemptFailureStage::from_stored);
                if att.failure_reason.as_deref() == Some(IMPORT_FAILED_REASON) {
                    let stage = match recorded_stage {
                        Some(
                            stage @ (AttemptFailureStage::Execution
                            | AttemptFailureStage::Publication),
                        ) => stage,
                        _ => AttemptFailureStage::Execution,
                    };
                    return (
                        ProjectionStatus::Failed,
                        Some(IMPORT_FAILED_REASON.to_owned()),
                        Some(stage.as_str().to_owned()),
                    );
                }
                let stage = match recorded_stage {
                    Some(
                        stage @ (AttemptFailureStage::Publication
                        | AttemptFailureStage::Finalization
                        | AttemptFailureStage::Interrupted),
                    ) => stage,
                    _ => AttemptFailureStage::Finalization,
                };
                (
                    ProjectionStatus::Unconfirmed,
                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                    Some(stage.as_str().to_owned()),
                )
            }
            AttemptState::Completed => {
                if let Some(pub_rec) = publication {
                    match pub_rec.status {
                        PublicationStatus::Success => (ProjectionStatus::Success, None, None),
                        PublicationStatus::Failure => (
                            ProjectionStatus::Failed,
                            Some(IMPORT_FAILED_REASON.to_owned()),
                            Some("publication".to_owned()),
                        ),
                    }
                } else if let Some(raw) = raw_publication {
                    if let Some(err) = raw.get("error").filter(|v| !v.is_null()) {
                        let err_str = err.as_str().unwrap_or("import failed").to_owned();
                        let stage = raw
                            .get("error_stage")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned);
                        (ProjectionStatus::Failed, Some(err_str), stage)
                    } else if raw.get("processed") == Some(&Value::Bool(true)) {
                        (ProjectionStatus::Success, None, None)
                    } else if att.failure_reason.is_some() {
                        (
                            ProjectionStatus::Failed,
                            Some(IMPORT_FAILED_REASON.to_owned()),
                            None,
                        )
                    } else {
                        (
                            ProjectionStatus::Unconfirmed,
                            Some("import status unavailable".to_owned()),
                            Some("publication".to_owned()),
                        )
                    }
                } else if att.failure_reason.is_some() {
                    (
                        ProjectionStatus::Failed,
                        Some(IMPORT_FAILED_REASON.to_owned()),
                        None,
                    )
                } else {
                    (ProjectionStatus::Success, None, None)
                }
            }
        }
    } else {
        // Historical / legacy import without attempt facts
        if let Some(err_val) = metadata
            .and_then(|meta| meta.get("error"))
            .filter(|v| !v.is_null())
        {
            let err_str = err_val.as_str().unwrap_or("import failed").to_owned();
            let err_stage = metadata
                .and_then(|meta| meta.get("error_stage"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned);
            return (ProjectionStatus::Failed, Some(err_str), err_stage);
        }

        if let Some(pub_rec) = publication {
            match pub_rec.status {
                PublicationStatus::Success => (ProjectionStatus::Success, None, None),
                PublicationStatus::Failure => (
                    ProjectionStatus::Failed,
                    Some("import failed".to_owned()),
                    Some("publication".to_owned()),
                ),
            }
        } else if let Some(raw) = raw_publication {
            if let Some(err) = raw.get("error").filter(|v| !v.is_null()) {
                let err_str = err.as_str().unwrap_or("import failed").to_owned();
                let stage = raw
                    .get("error_stage")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned);
                (ProjectionStatus::Failed, Some(err_str), stage)
            } else if raw.get("processed") == Some(&Value::Bool(true))
                || raw.get("processing_completed") == Some(&Value::Bool(true))
                || raw.get("status") == Some(&Value::String("success".to_owned()))
            {
                (ProjectionStatus::Success, None, None)
            } else if raw.get("status") == Some(&Value::String("failure".to_owned()))
                || raw.get("processed") == Some(&Value::Bool(false))
            {
                (
                    ProjectionStatus::Failed,
                    Some("import failed".to_owned()),
                    None,
                )
            } else if raw.as_object().is_some_and(says_only_when) {
                (ProjectionStatus::OutcomeUnrecorded, None, None)
            } else {
                (
                    ProjectionStatus::Unavailable,
                    Some("import status unavailable".to_owned()),
                    Some("publication".to_owned()),
                )
            }
        } else if let Some(meta) = metadata {
            let processed = meta
                .get("processed")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let completed = meta
                .get("processing_completed")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let has_live_start = queued_task_ms(meta)
                .is_some_and(|queued_ms| now_ms.saturating_sub(queued_ms) <= bound_ms);
            if processed || completed {
                (ProjectionStatus::Success, None, None)
            } else if !has_live_start && says_only_when(meta) {
                (ProjectionStatus::OutcomeUnrecorded, None, None)
            } else if meta
                .get("task_id")
                .is_some_and(|v| !v.is_null() && !v.as_str().is_some_and(|s| s.is_empty()))
            {
                if let Some(queued_ms) = crate::metadata::queued_task_ms(meta) {
                    if now_ms.saturating_sub(queued_ms) > bound_ms {
                        (
                            ProjectionStatus::Failed,
                            Some("Import never completed".to_owned()),
                            Some("timeout".to_owned()),
                        )
                    } else {
                        (ProjectionStatus::Running, None, None)
                    }
                } else {
                    // A non-numeric task id still times out from upload_timestamp, and
                    // imported_at still sorts by it.
                    let imported_at = meta
                        .get("upload_timestamp")
                        .and_then(|v| {
                            v.as_f64()
                                .or_else(|| v.as_u64().map(|n| n as f64))
                                .or_else(|| v.as_i64().map(|n| n as f64))
                        })
                        .map(|ms| ms / 1000.0)
                        .unwrap_or(created_at);
                    #[allow(clippy::cast_precision_loss)]
                    let bound_secs = bound_ms as f64 / 1000.0;
                    if now_sec - imported_at > bound_secs {
                        (
                            ProjectionStatus::Failed,
                            Some("Import never completed".to_owned()),
                            Some("timeout".to_owned()),
                        )
                    } else {
                        (ProjectionStatus::Running, None, None)
                    }
                }
            } else {
                (ProjectionStatus::Pending, None, None)
            }
        } else {
            (ProjectionStatus::Unavailable, None, None)
        }
    }
}

/// Whether an older record gives the time its import finished, and nothing
/// about how: no outcome, and no sign that anything failed. The importers before
/// this one wrote that time as text, and named every segment they couldn't
/// transcribe.
fn says_only_when(record: &Map<String, Value>) -> bool {
    let has_none = |key: &str| match record.get(key) {
        None | Some(Value::Null) => true,
        Some(Value::Array(items)) => items.is_empty(),
        Some(_) => false,
    };
    record
        .get("processing_completed")
        .and_then(Value::as_str)
        .is_some_and(|time| !time.trim().is_empty())
        && [
            "status",
            "processing_failed",
            "error",
            "error_stage",
            "failed_segments",
        ]
        .into_iter()
        .all(has_none)
}

struct DerivedMetrics {
    entries_written: Option<u64>,
    total_files_created: Option<u64>,
    days_affected: Vec<String>,
    date_range: Option<(String, String)>,
    target_day: Option<String>,
}

fn derive_metrics(
    metadata: Option<&Map<String, Value>>,
    publication: Option<&PublicationRecord>,
    raw_publication: Option<&Value>,
    manifest: Option<&Value>,
    content_manifest_lines: &[Value],
) -> DerivedMetrics {
    let mut entries_written: Option<u64> = None;
    let mut total_files_created: Option<u64> = None;
    let mut days: Vec<String> = Vec::new();

    if let Some(m) = manifest {
        if let Some(count) = m.get("entry_count").and_then(Value::as_u64) {
            entries_written = Some(count);
        }
        if let Some(arr) = m.get("files_created").and_then(Value::as_array) {
            total_files_created = Some(arr.len() as u64);
        }
        if let Some(days_arr) = m.get("days_affected").and_then(Value::as_array) {
            for day in days_arr {
                if let Some(s) = day.as_str().filter(|s| !days.iter().any(|d| d == *s)) {
                    days.push(s.to_owned());
                }
            }
        }
    }

    if !content_manifest_lines.is_empty() {
        entries_written = Some(content_manifest_lines.len() as u64);
        for entry in content_manifest_lines {
            if let Some(segments) = entry.get("segments").and_then(Value::as_array) {
                for seg in segments {
                    if let Some(day) = seg
                        .get("day")
                        .and_then(Value::as_str)
                        .filter(|d| !days.iter().any(|x| x == *d))
                    {
                        days.push(day.to_owned());
                    }
                }
            }
            if let Some(date) = entry
                .get("date")
                .and_then(Value::as_str)
                .filter(|d| !days.iter().any(|x| x == *d))
            {
                days.push(date.to_owned());
            }
        }
    }

    if let Some(pub_rec) = publication {
        for seg in &pub_rec.segments {
            if !days.contains(&seg.day) {
                days.push(seg.day.clone());
            }
        }
        // Any publication with segments counts them when nothing more specific did. This
        // was an image/document allow-list, which meant every new source had to remember to
        // add itself to a list it has no reason to know about -- and a source that forgot
        // rendered a successful row with a blank count.
        if entries_written.is_none() {
            entries_written = Some(pub_rec.segments.len() as u64);
        }
    }

    // Fall back to raw_publication / metadata legacy fields if still not set
    if let Some(raw) = raw_publication {
        if entries_written.is_none() {
            entries_written = raw
                .get("entries_written")
                .and_then(Value::as_u64)
                .or_else(|| raw.get("files_written").and_then(Value::as_u64));
        }
        if total_files_created.is_none() {
            total_files_created = raw
                .get("total_files_created")
                .and_then(Value::as_u64)
                .or_else(|| raw.get("files_written").and_then(Value::as_u64));
        }
        if days.is_empty() {
            for day in raw
                .get("days")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(s) = day.as_str().filter(|s| !days.iter().any(|d| d == *s)) {
                    days.push(s.to_owned());
                }
            }
        }
    }

    if entries_written.is_none() {
        entries_written =
            metadata.and_then(|meta| meta.get("entries_written").and_then(Value::as_u64));
    }
    if total_files_created.is_none() {
        total_files_created =
            metadata.and_then(|meta| meta.get("total_files_created").and_then(Value::as_u64));
    }

    days.sort();
    let date_range = if days.is_empty() {
        None
    } else {
        Some((days.first().unwrap().clone(), days.last().unwrap().clone()))
    };
    let target_day = days.first().cloned();

    DerivedMetrics {
        entries_written,
        total_files_created,
        days_affected: days,
        date_range,
        target_day,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    // --- An audio import that stopped waiting reads what its segments say now ----------

    const STALLED_ID: &str = "20260101_120000";
    const SEGMENT: &str = "120000_300";

    /// An audio import as its importer leaves it after its wait ran out: attempt unconfirmed
    /// with no failure reason, publication written, one chunk on disk and no transcript yet.
    fn stalled_audio_import(
        journal: &Path,
        stream: &str,
        finished_at_ms: u64,
    ) -> std::path::PathBuf {
        let import_dir = journal.join("imports").join(STALLED_ID);
        fs::create_dir_all(&import_dir).unwrap();
        let metadata = serde_json::json!({
            "original_filename": "memo.m4a",
            "source": "audio",
            "attempt": {
                "attempt_id": format!("{STALLED_ID}:1"),
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": finished_at_ms - 30_000,
                "finished_at_ms": finished_at_ms,
                "duration_ms": 30_000
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "success",
            "segments": [{
                "day": "20260101", "segment": SEGMENT, "stream": stream,
                "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}
            }],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec(&publication).unwrap(),
        )
        .unwrap();
        let segment = journal
            .join("chronicle/20260101")
            .join(stream)
            .join(SEGMENT);
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("imported_audio.m4a"), b"audio").unwrap();
        segment
    }

    fn write_processing_record(segment: &Path, record: Value) {
        fs::write(
            segment.join("imported_audio.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({ "_solstone_processing": record })
            ),
        )
        .unwrap();
    }

    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
    }

    fn status_at(journal: &Path, at_ms: u64) -> ImportProjection {
        project_import_result_with_clock(journal, STALLED_ID, at_ms as f64 / 1000.0)
    }

    #[test]
    fn a_stopped_audio_wait_reads_running_while_its_segment_processes() {
        let dir = tempdir().unwrap();
        let finished = now_ms();
        stalled_audio_import(dir.path(), "import.audio", finished);
        let projection = status_at(dir.path(), finished + 1_000);
        assert_eq!(projection.status, ProjectionStatus::Running);
        assert_eq!(projection.error, None);
    }

    #[test]
    fn a_stopped_audio_wait_heals_to_success_once_its_transcript_lands() {
        let dir = tempdir().unwrap();
        let finished = now_ms();
        let segment = stalled_audio_import(dir.path(), "import.audio", finished);
        write_processing_record(
            &segment,
            serde_json::json!({
                "schema": "solstone.processing.v1", "state": "analyzed",
                "handler": "transcribe", "input_size": 5
            }),
        );
        let projection = status_at(dir.path(), finished + 1_000);
        assert_eq!(projection.status, ProjectionStatus::Success);
        assert_eq!((projection.error, projection.error_stage), (None, None));
        // Long after: a finished import stays finished.
        let later = status_at(
            dir.path(),
            finished + 10 * crate::metadata::RUNNING_ATTEMPT_BOUND_MS,
        );
        assert_eq!(later.status, ProjectionStatus::Success);
    }

    #[test]
    fn a_stopped_audio_wait_reads_failed_when_its_segment_fails_for_good() {
        let dir = tempdir().unwrap();
        let finished = now_ms();
        let segment = stalled_audio_import(dir.path(), "import.audio", finished);
        write_processing_record(
            &segment,
            serde_json::json!({
                "schema": "solstone.processing.v1", "state": "failed",
                "reason_code": "corrupt_input", "handler": "transcribe", "input_size": 5
            }),
        );
        let projection = status_at(dir.path(), finished + 1_000);
        assert_eq!(projection.status, ProjectionStatus::Failed);
        assert_eq!(projection.error.as_deref(), Some(IMPORT_FAILED_REASON));
    }

    #[test]
    fn a_stopped_audio_wait_with_no_progress_for_the_bound_reads_unconfirmed() {
        let dir = tempdir().unwrap();
        let finished = now_ms();
        stalled_audio_import(dir.path(), "import.audio", finished);
        let projection = status_at(
            dir.path(),
            finished + crate::metadata::RUNNING_ATTEMPT_BOUND_MS + 1_000,
        );
        assert_eq!(projection.status, ProjectionStatus::Unconfirmed);
        assert_eq!(projection.error.as_deref(), Some(IMPORT_UNCONFIRMED_REASON));
    }

    /// A busy journal can bind a recording to its language after its importer stopped waiting.
    #[test]
    fn a_stopped_audio_wait_is_done_while_its_recording_waits_for_its_language() {
        use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
        use solstone_core_system::speech_routing::{
            bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
        };
        for (language, expected) in [
            ("mr", ProjectionStatus::Success),
            // One that doesn't wait still owes its words.
            ("te", ProjectionStatus::Unconfirmed),
        ] {
            let dir = tempdir().unwrap();
            let finished = now_ms();
            let segment = stalled_audio_import(dir.path(), "import.audio", finished);
            fs::create_dir_all(dir.path().join("config")).unwrap();
            fs::write(
                dir.path().join("config/journal.json"),
                serde_json::json!({"identity": {"language": language}}).to_string(),
            )
            .unwrap();
            let raw = "imported_audio.m4a";
            let digest = hash_raw_file(&segment.join(raw)).unwrap();
            bind_intent_at_admission(
                dir.path(),
                &unit_for_segment_raw("20260101", "import.audio", SEGMENT, raw, false).unwrap(),
                raw,
                &digest.sha256,
                digest.size,
                language,
                SpeechLanguageOrigin::JournalFollow,
            )
            .unwrap();
            let months_later = finished + 10 * crate::metadata::RUNNING_ATTEMPT_BOUND_MS;
            assert_eq!(status_at(dir.path(), months_later).status, expected);
        }
    }

    #[test]
    fn only_an_audio_import_that_stopped_waiting_is_reconsidered() {
        // Not the audio stream: the outcome stands, whatever a sidecar says.
        let dir = tempdir().unwrap();
        let finished = now_ms();
        let segment = stalled_audio_import(dir.path(), "import.text", finished);
        write_processing_record(
            &segment,
            serde_json::json!({
                "schema": "solstone.processing.v1", "state": "analyzed",
                "handler": "transcribe", "input_size": 5
            }),
        );
        assert_eq!(
            status_at(dir.path(), finished + 1_000).status,
            ProjectionStatus::Unconfirmed
        );

        // The importer said the import failed: that outcome stands too.
        let dir = tempdir().unwrap();
        let segment = stalled_audio_import(dir.path(), "import.audio", finished);
        write_processing_record(
            &segment,
            serde_json::json!({
                "schema": "solstone.processing.v1", "state": "analyzed",
                "handler": "transcribe", "input_size": 5
            }),
        );
        let path = dir
            .path()
            .join("imports")
            .join(STALLED_ID)
            .join("import.json");
        let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        metadata["attempt"]["failure_reason"] = serde_json::json!(IMPORT_FAILED_REASON);
        fs::write(&path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        assert_eq!(
            status_at(dir.path(), finished + 1_000).status,
            ProjectionStatus::Failed
        );
    }

    /// The record as written is what the exited-importer settle reads. Reading a stopped wait
    /// as running there would make it record a second, failed attempt over a live import.
    #[test]
    fn the_recorded_projection_leaves_a_stopped_audio_wait_as_written() {
        let dir = tempdir().unwrap();
        stalled_audio_import(dir.path(), "import.audio", now_ms());
        assert_eq!(
            project_recorded_import(dir.path(), STALLED_ID).status,
            ProjectionStatus::Unconfirmed
        );
    }

    #[test]
    fn test_publication_failure_yields_failed_status() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_120000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        // Write import.json with completed attempt
        let metadata = serde_json::json!({
            "original_filename": "test.png",
            "attempt": {
                "attempt_id": import_id,
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1000,
                "finished_at_ms": 2000,
                "duration_ms": 1000
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap();

        // Write publication record with Failure
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "failure",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&publication).unwrap(),
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.status, ProjectionStatus::Failed);
    }

    fn write_attempt(journal: &Path, id: &str, state: &str, started_at_ms: u64) {
        let dir = journal.join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let metadata = serde_json::json!({
            "original_filename": "test.png",
            "task_id": id,
            "attempt": {
                "attempt_id": format!("{id}:1"),
                "generation": 1,
                "state": state,
                "started_at_ms": started_at_ms,
                "failure_reason": "publication failed"
            }
        });
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
    }

    fn write_publication(journal: &Path, id: &str, status: &str) {
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": status,
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            journal.join("imports").join(id).join("imported.json"),
            serde_json::to_vec(&publication).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn an_unconfirmed_attempt_over_a_failed_publication_is_failed_not_unconfirmed() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120001");
        write_attempt(journal, id, "unconfirmed", 1000);
        write_publication(journal, id, "failure");
        let projection = project_import_result(journal, id);
        assert_eq!(projection.status, ProjectionStatus::Failed);
        assert_eq!(projection.error_stage.as_deref(), Some("publication"));

        // Control: an interrupted producer (no publication record) is still unconfirmed.
        let other = "20260101_120002";
        write_attempt(journal, other, "unconfirmed", 1000);
        assert_eq!(
            project_import_result(journal, other).status,
            ProjectionStatus::Unconfirmed
        );
    }

    #[test]
    fn an_imports_unread_parts_are_read_as_ranges_and_a_journals_mark_its_row() {
        use serde_json::json;

        let root = tempdir().unwrap();
        let part = |recording: usize, start: f64, long: f64| json!({"recording": recording, "index": 1, "start_offset_seconds": start, "duration_seconds": long, "reason": "cut"});
        let write = |id: &str, name: &str, value: Value| {
            let directory = root.path().join("imports").join(id);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join(name), value.to_string()).unwrap();
        };
        let ranges = |id: &str| {
            audio_gaps(root.path(), id)
                .iter()
                .map(|gap| {
                    (
                        gap.recording,
                        gap.start_offset_seconds,
                        gap.duration_seconds,
                    )
                })
                .collect::<Vec<_>>()
        };
        write(
            "20261201_090000",
            AUDIO_GAPS_FILE,
            json!([
                part(1, 332.5, 267.5),
                part(1, 600.0, 5.0),
                part(2, 0.0, 300.0)
            ]),
        );
        assert_eq!(
            ranges("20261201_090000"),
            [(1, 332.5, 272.5), (2, 0.0, 300.0)]
        );
        assert!(project_import_result(root.path(), "20261201_090000").has_gaps);
        // An audio file's own record, from before this list.
        write(
            "20261201_100000",
            "audio-import.json",
            json!({"dropped_chunks": [{"index": 2, "start_offset_seconds": 600.0, "duration_seconds": 300.0, "reason": "cut"}]}),
        );
        assert_eq!(ranges("20261201_100000"), [(0, 600.0, 300.0)]);
        assert!(ranges("20261201_110000").is_empty());
    }

    #[test]
    fn inputs_that_failed_while_others_imported_read_as_gaps_after_a_reload() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120004");
        write_attempt(journal, id, "running", 1000);
        crate::metadata::record_completed_attempt_with_input_failures_unlocked(
            journal,
            id,
            1,
            2000,
            Some(1000),
            2,
        )
        .unwrap();
        write_publication(journal, id, "success");
        let projection = project_import_result(journal, id);
        assert_eq!(projection.status, ProjectionStatus::Success);
        assert!(projection.has_gaps, "{projection:?}");
        assert_eq!(projection.native_row_overlay()["input_failures"], 2);

        // Control: a clean completion has no gap and no input_failures key.
        let clean = "20260101_120005";
        write_attempt(journal, clean, "running", 1000);
        crate::metadata::record_completed_attempt_unlocked(
            journal,
            clean,
            1,
            2000,
            Some(1000),
            None,
        )
        .unwrap();
        write_publication(journal, clean, "success");
        let clean_projection = project_import_result(journal, clean);
        assert!(!clean_projection.has_gaps, "{clean_projection:?}");
        assert!(
            clean_projection
                .native_row_overlay()
                .get("input_failures")
                .is_none()
        );
    }

    fn write_attempt_with_reason(journal: &Path, id: &str, state: &str, reason: &str) {
        let dir = journal.join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let metadata = serde_json::json!({
            "original_filename": "test.png",
            "source_hint": "image",
            "attempt": {
                "attempt_id": format!("{id}:1"),
                "generation": 1,
                "state": state,
                "started_at_ms": 1000,
                "failure_reason": reason
            }
        });
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn a_definitive_failure_reads_failed_and_no_stored_text_reaches_the_owner() {
        let dir = tempdir().unwrap();
        let journal = dir.path();

        // A producer that knew it failed records the fixed reason: failed, with that reason.
        write_attempt_with_reason(
            journal,
            "20260101_120010",
            "unconfirmed",
            IMPORT_FAILED_REASON,
        );
        let failed = project_import_result(journal, "20260101_120010");
        assert_eq!(failed.status, ProjectionStatus::Failed, "{failed:?}");
        assert_eq!(failed.error.as_deref(), Some(IMPORT_FAILED_REASON));

        // Text an earlier build stored (a raw diagnostic with a path) is unconfirmed and is
        // never shown: the owner sees the fixed sentence instead.
        let raw = "cannot write /home/owner/journal/chronicle/20260101/health/stream.updated";
        write_attempt_with_reason(journal, "20260101_120011", "unconfirmed", raw);
        let unconfirmed = project_import_result(journal, "20260101_120011");
        assert_eq!(
            unconfirmed.status,
            ProjectionStatus::Unconfirmed,
            "{unconfirmed:?}"
        );
        assert_eq!(
            unconfirmed.error.as_deref(),
            Some(IMPORT_UNCONFIRMED_REASON)
        );
        assert!(!unconfirmed.error.unwrap_or_default().contains('/'));

        // A completed attempt carrying stored failure text also shows only the fixed reason.
        write_attempt_with_reason(journal, "20260101_120012", "completed", raw);
        let completed = project_import_result(journal, "20260101_120012");
        assert_eq!(completed.status, ProjectionStatus::Failed, "{completed:?}");
        assert_eq!(completed.error.as_deref(), Some(IMPORT_FAILED_REASON));
    }

    #[test]
    fn an_attempt_only_row_names_its_source_and_carries_its_day() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120013");
        write_attempt(journal, id, "running", 1000);
        // The attempt-only import.json the CLI path writes has a source hint, no source_type.
        let path = journal.join("imports").join(id).join("import.json");
        let mut metadata: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        metadata["source_hint"] = serde_json::json!("image");
        fs::write(&path, serde_json::to_vec(&metadata).unwrap()).unwrap();
        let projection = project_import_result(journal, id);
        assert_eq!(projection.source_type, "image", "{projection:?}");

        let overlay = ImportProjection {
            target_day: Some("20260101".to_owned()),
            ..projection
        }
        .native_row_overlay();
        assert_eq!(overlay["target_day"], "20260101");
        assert!(
            overlay.get("source_display").is_none(),
            "display names are the route's"
        );
    }

    #[test]
    fn a_start_queued_past_the_bound_waits_only_while_another_import_runs() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let (first, retry, running) = ("20260101_120001", "20260101_120002", "20260101_120003");
        let queued_ms = 1_000_000_000_u64;
        write_attempt(journal, retry, "unconfirmed", queued_ms - 5_000);
        crate::write_import_metadata(journal, first, &Map::new()).unwrap();
        for id in [first, retry] {
            crate::record_queued_task(journal, id, &queued_ms.to_string()).unwrap();
        }
        let past = queued_ms as f64 / 1000.0 + 3_601.0;
        let status = |id| project_import_result_with_clock(journal, id, past).status;
        // Nothing else is running, so a queued start this old was lost.
        assert_eq!(status(first), ProjectionStatus::Failed);
        assert_eq!(status(retry), ProjectionStatus::Unconfirmed);
        crate::admit_running_attempt(journal, running, queued_ms, None).unwrap();
        assert_eq!(status(first), ProjectionStatus::Running);
        assert_eq!(status(retry), ProjectionStatus::Running);
        // The next one still has to be read before it is admitted, so the bound starts over
        // when the import ahead of it ends.
        let ended_ms = queued_ms + 3_601_000;
        crate::record_completed_attempt(journal, running, 1, ended_ms, None, None).unwrap();
        crate::metadata::release_attempt(journal, running);
        assert_eq!(status(first), ProjectionStatus::Running);
        assert_eq!(status(retry), ProjectionStatus::Running);
        let later = ended_ms as f64 / 1000.0 + 3_601.0;
        let status = |id| project_import_result_with_clock(journal, id, later).status;
        assert_eq!(status(first), ProjectionStatus::Failed);
        assert_eq!(status(retry), ProjectionStatus::Unconfirmed);
    }

    #[test]
    fn an_exit_settles_a_long_queued_start_even_while_another_import_runs() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let (id, running) = ("20260101_120001", "20260101_120002");
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        crate::write_import_metadata(journal, id, &Map::new()).unwrap();
        crate::record_queued_task(journal, id, &(now_ms - 7_200_000).to_string()).unwrap();
        crate::admit_running_attempt(journal, running, now_ms, None).unwrap();
        assert_eq!(
            project_import_result(journal, id).status,
            ProjectionStatus::Running
        );
        assert!(crate::settle_exited_import(journal, id, 1, now_ms).unwrap());
        assert_eq!(
            project_import_result(journal, id).status,
            ProjectionStatus::Failed
        );
        crate::metadata::release_attempt(journal, running);
    }

    #[test]
    fn a_running_attempt_is_bounded_server_side_by_the_wall_clock() {
        let dir = tempdir().unwrap();
        let (journal, id) = (dir.path(), "20260101_120003");
        let started_ms = 1_000_000_000_u64;
        write_attempt(journal, id, "running", started_ms);
        let started_s = started_ms as f64 / 1000.0;
        // Just inside the bound: still running. Just past it: unconfirmed, with the timeout copy.
        let inside = project_import_result_with_clock(journal, id, started_s + 3_599.0);
        assert_eq!(inside.status, ProjectionStatus::Running, "{inside:?}");
        let past = project_import_result_with_clock(journal, id, started_s + 3_601.0);
        assert_eq!(past.status, ProjectionStatus::Unconfirmed, "{past:?}");
        assert_eq!(
            past.error.as_deref(),
            Some("this import couldn't be confirmed as finished.")
        );
        assert_eq!(past.error_stage.as_deref(), Some("timeout"));
    }

    #[test]
    fn test_unknown_vs_zero_json_encoding() {
        let projection = ImportProjection {
            import_id: "20260101_120000".to_owned(),
            source_type: "image".to_owned(),
            source_display: "Image".to_owned(),
            status: ProjectionStatus::Success,
            error: None,
            error_stage: None,
            created_at: 0.0,
            imported_at: 0.0,
            entries_written: Some(0),  // Measured 0
            entities_seeded: Some(0),  // Measured 0
            total_files_created: None, // Unknown
            duration_ms: None,         // Unknown
            date_range: None,
            days_affected: vec![],
            target_day: None,
            unavailable_description: None,
            unavailable_pages: None,
            has_gaps: false,
            task_id: None,
            upload_timestamp: None,
            original_filename: None,
            file_size: None,
            mime_type: None,
            setting: None,
            staged_path: None,
            principal_collision: None,
            merge_summary: None,
            staged_entities: None,
            attempt: None,
            generation: None,
            attempt_id: None,
            raw_metadata: None,
            raw_publication: None,
            archive_status: None,
        };

        let map = projection.to_json_map();
        assert_eq!(map["entries_written"], serde_json::json!(0));
        assert_eq!(map["entities_seeded"], serde_json::json!(0));
        assert_eq!(map["total_files_created"], Value::Null);
        assert_eq!(map["duration_ms"], Value::Null);
    }

    #[test]
    fn test_corrupted_metadata_yields_unavailable_even_with_publication_success() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_140000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        // Write corrupt import.json
        fs::write(import_dir.join("import.json"), b"corrupted { not json").unwrap();

        // Write publication record with Success
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "success",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&publication).unwrap(),
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.status, ProjectionStatus::Unavailable);
        assert_eq!(projection.error_stage.as_deref(), Some("storage"));
    }

    #[test]
    fn test_corrupted_content_manifest_fails_closed() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_150000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        let metadata = serde_json::json!({
            "original_filename": "doc.pdf",
            "attempt": {
                "attempt_id": format!("{import_id}:1"),
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1000,
                "finished_at_ms": 2000,
                "duration_ms": 1000
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap();

        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "success",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&publication).unwrap(),
        )
        .unwrap();

        // Write content_manifest with one valid line and one corrupt line
        fs::write(
            import_dir.join("content_manifest.jsonl"),
            b"{\"type\": \"document\", \"meta\": {\"unavailable_pages\": 2}}\nnot valid json line\n",
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert!(projection.has_gaps);
        assert_eq!(projection.unavailable_pages, None);
        assert_eq!(projection.entries_written, None);
    }

    #[test]
    fn test_corrupted_imported_json_yields_unavailable() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_160000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        let metadata = serde_json::json!({
            "original_filename": "doc.pdf",
            "attempt": {
                "attempt_id": format!("{import_id}:1"),
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1000,
                "finished_at_ms": 2000,
                "duration_ms": 1000
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap();

        fs::write(import_dir.join("imported.json"), b"{ invalid json").unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.status, ProjectionStatus::Unavailable);
        assert_eq!(projection.entries_written, None);
        assert_eq!(projection.entities_seeded, None);
    }

    #[test]
    fn test_empty_object_imported_json_legacy_yields_unavailable_not_success() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_170000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        // Historical import without attempt
        fs::write(import_dir.join("imported.json"), b"{}").unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.status, ProjectionStatus::Unavailable);
    }

    /// An import's folder with these records, and how it reads.
    fn read_older(metadata: Option<Value>, imported: Option<Value>) -> ImportProjection {
        let dir = tempdir().unwrap();
        let import_id = "20251121_155204";
        let import_dir = dir.path().join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        for (name, record) in [("import.json", metadata), ("imported.json", imported)] {
            if let Some(record) = record {
                fs::write(import_dir.join(name), serde_json::to_vec(&record).unwrap()).unwrap();
            }
        }
        project_import_result(dir.path(), import_id)
    }

    #[test]
    fn an_older_record_that_says_only_when_it_finished_has_no_status() {
        let finished = serde_json::json!({
            "processing_started": "2025-11-21T15:52:04",
            "processing_completed": "2025-11-21T15:53:10.120000",
            "source_type": "generic",
            "source_display": "notes.txt",
            "entries_written": 3,
            "days": ["20251121"],
        });
        let upload = serde_json::json!({
            "original_filename": "notes.txt",
            "task_id": "1763740324000",
            "processing_completed": "2025-11-21T15:53:10.120000",
        });
        for (metadata, imported) in [
            (Some(upload.clone()), Some(finished.clone())),
            (None, Some(finished.clone())),
            // Its results never got written; its upload's record has the time.
            (Some(upload.clone()), None),
        ] {
            let read = read_older(metadata, imported);
            assert_eq!(read.status, ProjectionStatus::OutcomeUnrecorded, "{read:?}");
            assert_eq!(read.status.as_str(), None);
            assert_eq!(read.to_json_map()["status"], Value::Null);
            assert_eq!((read.error, read.error_stage), (None, None));
        }
        let read = read_older(None, Some(finished));
        assert_eq!(read.entries_written, Some(3));
        assert_eq!(read.target_day.as_deref(), Some("20251121"));
    }

    #[test]
    fn an_older_record_with_a_sign_of_failure_or_no_finish_keeps_its_status() {
        let with = |key: &str, value: Value| {
            let mut record = serde_json::json!({
                "processing_completed": "2025-11-21T15:53:10",
                "source_type": "generic",
            });
            record[key] = value;
            record
        };
        for (record, status) in [
            (with("error", "disk full".into()), ProjectionStatus::Failed),
            (with("processed", false.into()), ProjectionStatus::Failed),
            (with("status", "failure".into()), ProjectionStatus::Failed),
            (with("processed", true.into()), ProjectionStatus::Success),
            (
                with("processing_failed", "2025-11-21T15:53:10".into()),
                ProjectionStatus::Unavailable,
            ),
            (
                with("failed_segments", serde_json::json!(["155204_60"])),
                ProjectionStatus::Unavailable,
            ),
            (
                with("status", "something else".into()),
                ProjectionStatus::Unavailable,
            ),
            (
                with("processing_completed", Value::Null),
                ProjectionStatus::Unavailable,
            ),
            (
                with("processing_completed", " ".into()),
                ProjectionStatus::Unavailable,
            ),
        ] {
            let read = read_older(None, Some(record.clone()));
            assert_eq!(read.status, status, "{record}");
        }
    }

    #[test]
    fn a_start_waiting_on_an_older_finished_import_reads_as_running() {
        let now_ms = u64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
        .unwrap();
        let read = read_older(
            Some(serde_json::json!({
                "task_id": now_ms.to_string(),
                "processing_completed": "2025-11-21T15:53:10",
            })),
            None,
        );
        assert_eq!(read.status, ProjectionStatus::Running);
    }

    #[test]
    fn test_content_manifest_missing_unavailable_pages_yields_none_sum() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260101_180000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();

        let metadata = serde_json::json!({
            "original_filename": "doc.pdf",
            "attempt": {
                "attempt_id": format!("{import_id}:1"),
                "generation": 1,
                "state": "completed",
                "started_at_ms": 1000,
                "finished_at_ms": 2000,
                "duration_ms": 1000
            }
        });
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec_pretty(&metadata).unwrap(),
        )
        .unwrap();

        // Row 1 has unavailable_pages, row 2 does not
        fs::write(
            import_dir.join("content_manifest.jsonl"),
            b"{\"type\": \"document\", \"meta\": {\"unavailable_pages\": 2}}\n{\"type\": \"document\", \"meta\": {}}\n",
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.unavailable_pages, None);
    }

    #[test]
    fn chatgpt_imported_json_source_type_is_not_generic_import() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260804_150000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&serde_json::json!({
                "original_filename": "conversations.json",
                "mime_type": "application/json",
                "source": "corpus"
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec(&serde_json::json!({
                "processed": true,
                "source_type": "chatgpt",
                "source_display": "ChatGPT"
            }))
            .unwrap(),
        )
        .unwrap();
        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.source_type, "chatgpt");
        assert_eq!(projection.source_display, "ChatGPT");
        assert_eq!(projection.status, ProjectionStatus::Success);
    }

    #[test]
    fn attempt_only_completed_archive_projects_success_without_imported_json() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_090000";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&serde_json::json!({
                "source_type": "journal_archive",
                "attempt": {
                    "attempt_id": format!("{import_id}:1"),
                    "generation": 1,
                    "state": "completed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 2_000,
                    "duration_ms": 1_000
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.source_type, "journal_archive");
        assert_eq!(projection.status, ProjectionStatus::Success);
        assert_eq!(projection.error, None);
        assert_eq!(projection.error_stage, None);
    }

    #[test]
    fn attempt_only_failed_archive_projects_failed_without_imported_json() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_090001";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&serde_json::json!({
                "source_type": "journal_archive",
                "attempt": {
                    "attempt_id": format!("{import_id}:1"),
                    "generation": 1,
                    "state": "unconfirmed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 2_000,
                    "duration_ms": 1_000,
                    "failure_reason": "import failed"
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.source_type, "journal_archive");
        assert_eq!(projection.status, ProjectionStatus::Failed);
        assert_eq!(projection.error.as_deref(), Some("import failed"));
    }

    #[test]
    fn attempt_only_unconfirmed_archive_projects_unconfirmed() {
        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_090002";
        let import_dir = journal.join("imports").join(import_id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("import.json"),
            serde_json::to_vec(&serde_json::json!({
                "source_type": "journal_archive",
                "attempt": {
                    "attempt_id": format!("{import_id}:1"),
                    "generation": 1,
                    "state": "unconfirmed",
                    "started_at_ms": 1_000,
                    "finished_at_ms": 2_000,
                    "duration_ms": 1_000,
                    "failure_reason": "this import couldn't be confirmed as finished."
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        assert_eq!(projection.source_type, "journal_archive");
        assert_eq!(projection.status, ProjectionStatus::Unconfirmed);
        assert_eq!(
            projection.error.as_deref(),
            Some("this import couldn't be confirmed as finished.")
        );
    }

    #[test]
    fn staged_entities_projection_matches_attempt_and_bounds_count() {
        use crate::metadata::{
            StagedEntityList, StagedEntityRecord, admit_running_attempt,
            journal_archive_result_metadata, record_import_results_unlocked,
        };

        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_090003";

        // Case 1
        let facts = admit_running_attempt(journal, import_id, 1_000, None).unwrap();
        assert_eq!(facts.attempt_id, format!("{import_id}:1"));

        let path1 = journal
            .join("imports")
            .join(import_id)
            .join("staged-entities/qxjvplmzt.json");
        let path2 = journal
            .join("imports")
            .join(import_id)
            .join("staged-entities/qxjvplmzt-1.json");
        let path3 = journal
            .join("imports")
            .join(import_id)
            .join("staged-entities/unnamed.json");
        fs::create_dir_all(path1.parent().unwrap()).unwrap();
        fs::write(&path1, b"{}").unwrap();
        fs::write(&path2, b"{}").unwrap();
        fs::write(&path3, b"{}").unwrap();

        fs::create_dir_all(journal.join("entities/qxjvplmzt")).unwrap();
        fs::write(
            journal.join("entities/qxjvplmzt/entity.json"),
            br#"{"id":"qxjvplmzt","name":"LiveNameOriginal","type":"Person"}"#,
        )
        .unwrap();

        let staged_records = vec![
            StagedEntityRecord {
                source_id: "qxjvplmzt".to_owned(),
                source_name: "Qxjvplmzt".to_owned(),
                staging_path: path1.to_string_lossy().into_owned(),
            },
            StagedEntityRecord {
                source_id: "qxjvplmzt".to_owned(),
                source_name: "Qxjvplmzt-Alternate".to_owned(),
                staging_path: path2.to_string_lossy().into_owned(),
            },
            StagedEntityRecord {
                source_id: "unnamed".to_owned(),
                source_name: "unnamed".to_owned(),
                staging_path: path3.to_string_lossy().into_owned(),
            },
        ];

        let results = journal_archive_result_metadata(
            0,
            0,
            serde_json::json!({"entities_staged": 3}),
            None,
            "decisions.jsonl".to_owned(),
            "staging".to_owned(),
            &[],
            Some(StagedEntityList {
                attempt_id: facts.attempt_id.clone(),
                entities: staged_records.clone(),
            }),
        );
        record_import_results_unlocked(journal, import_id, results).unwrap();

        fs::remove_file(&path1).unwrap();
        fs::remove_file(&path2).unwrap();
        fs::remove_file(&path3).unwrap();
        fs::write(
            journal.join("entities/qxjvplmzt/entity.json"),
            br#"{"id":"qxjvplmzt","name":"LiveNameOverwritten","type":"Person"}"#,
        )
        .unwrap();

        let projection = project_import_result(journal, import_id);
        let staged = projection
            .staged_entities
            .expect("projected staged entities");
        assert_eq!(staged.attempt_id, format!("{import_id}:1"));
        assert_eq!(staged.rows.len(), 3);
        assert_eq!(staged.omitted, 0);
        assert_eq!(staged.rows[0].source_id, "qxjvplmzt");
        assert_eq!(staged.rows[0].source_name, "Qxjvplmzt");
        assert_eq!(staged.rows[0].staging_path, path1.to_string_lossy());
        assert_eq!(staged.rows[1].source_id, "qxjvplmzt");
        assert_eq!(staged.rows[1].source_name, "Qxjvplmzt-Alternate");
        assert_eq!(staged.rows[1].staging_path, path2.to_string_lossy());
        assert_eq!(staged.rows[2].source_id, "unnamed");
        assert_eq!(staged.rows[2].source_name, "unnamed");
        assert_eq!(staged.rows[2].staging_path, path3.to_string_lossy());

        let mismatched_results = journal_archive_result_metadata(
            0,
            0,
            serde_json::json!({"entities_staged": 3}),
            None,
            "decisions.jsonl".to_owned(),
            "staging".to_owned(),
            &[],
            Some(StagedEntityList {
                attempt_id: format!("{import_id}:99"),
                entities: staged_records,
            }),
        );
        record_import_results_unlocked(journal, import_id, mismatched_results).unwrap();
        let proj_mismatched = project_import_result(journal, import_id);
        assert!(proj_mismatched.staged_entities.is_none());
        assert_eq!(
            proj_mismatched.attempt_id.as_deref(),
            Some("20260809_090003:1")
        );

        // Case 2
        let import_id2 = "20260809_090004";
        let facts2 = admit_running_attempt(journal, import_id2, 1_000, None).unwrap();
        let records51: Vec<_> = (0..51)
            .map(|i| StagedEntityRecord {
                source_id: format!("ent-{i}"),
                source_name: format!("Qxjvplmzt-{i}"),
                staging_path: format!("staging/qxjvplmzt-{i}.json"),
            })
            .collect();
        let results51 = journal_archive_result_metadata(
            0,
            0,
            serde_json::json!({"entities_staged": 51}),
            None,
            "decisions.jsonl".to_owned(),
            "staging".to_owned(),
            &[],
            Some(StagedEntityList {
                attempt_id: facts2.attempt_id.clone(),
                entities: records51.clone(),
            }),
        );
        record_import_results_unlocked(journal, import_id2, results51).unwrap();

        let proj51 = project_import_result(journal, import_id2);
        let staged51 = proj51
            .staged_entities
            .expect("projected staged entities 51");
        assert_eq!(staged51.rows.len(), 50);
        assert_eq!(staged51.omitted, 1);
        assert_eq!(
            proj51.merge_summary.as_ref().unwrap()["entities_staged"],
            51
        );
        for i in 0..50 {
            assert_eq!(staged51.rows[i].source_id, format!("ent-{i}"));
            assert_eq!(staged51.rows[i].source_name, format!("Qxjvplmzt-{i}"));
        }
    }

    #[test]
    fn running_attempt_with_held_lock_stays_running_across_finalization_window() {
        use crate::metadata::{admit_running_attempt, record_completed_attempt, release_attempt};

        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_100001";

        let facts = admit_running_attempt(journal, import_id, 1_000, None).unwrap();
        let import_dir = journal.join("imports").join(import_id);
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "success",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&publication).unwrap(),
        )
        .unwrap();

        // Producer still holds the attempt lock after publishing `imported.json`
        // and before recording completion in `import.json`.
        let during_finalization = project_import_result(journal, import_id);
        assert_eq!(during_finalization.status, ProjectionStatus::Running);
        assert_eq!(during_finalization.error, None);
        assert_eq!(during_finalization.error_stage, None);

        // Exited-process settle (`project_recorded_import`, ask_holder=false)
        // still sees the unfinalized record as unconfirmed/finalization.
        let recorded_only = project_recorded_import(journal, import_id);
        assert_eq!(recorded_only.status, ProjectionStatus::Unconfirmed);
        assert_eq!(recorded_only.error_stage.as_deref(), Some("finalization"));

        // Completing the attempt and releasing the lock transitions cleanly to Success.
        record_completed_attempt(
            journal,
            import_id,
            facts.generation,
            2_000,
            Some(1_000),
            None,
        )
        .unwrap();
        let after_complete = project_import_result(journal, import_id);
        assert_eq!(after_complete.status, ProjectionStatus::Success);
        assert_eq!(after_complete.error, None);
        assert_eq!(after_complete.error_stage, None);
        release_attempt(journal, import_id);
    }

    #[test]
    fn running_attempt_with_released_lock_and_success_publication_is_unconfirmed_finalization() {
        use crate::metadata::{admit_running_attempt, release_attempt};

        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_100002";

        let _facts = admit_running_attempt(journal, import_id, 1_000, None).unwrap();
        let import_dir = journal.join("imports").join(import_id);
        let publication = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "success",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&publication).unwrap(),
        )
        .unwrap();
        // Simulate producer crash after writing `imported.json` without recording completion.
        release_attempt(journal, import_id);

        let crashed = project_import_result(journal, import_id);
        assert_eq!(crashed.status, ProjectionStatus::Unconfirmed);
        assert_eq!(crashed.error_stage.as_deref(), Some("finalization"));
    }

    #[test]
    fn running_retry_with_held_lock_over_prior_failed_publication_stays_running() {
        use crate::metadata::{admit_running_attempt, release_attempt};

        let dir = tempdir().unwrap();
        let journal = dir.path();
        let import_id = "20260809_100003";

        let _facts = admit_running_attempt(journal, import_id, 1_000, None).unwrap();
        let import_dir = journal.join("imports").join(import_id);
        let prior_failure = serde_json::json!({
            "schema": "solstone.import.publication.v1",
            "status": "failure",
            "segments": [],
            "indexing": { "published": [], "declined": [], "errored": [] },
            "day_markers": []
        });
        fs::write(
            import_dir.join("imported.json"),
            serde_json::to_vec_pretty(&prior_failure).unwrap(),
        )
        .unwrap();

        let retrying = project_import_result(journal, import_id);
        assert_eq!(retrying.status, ProjectionStatus::Running);
        assert_eq!(retrying.error, None);
        assert_eq!(retrying.error_stage, None);

        release_attempt(journal, import_id);
        let after_crash = project_import_result(journal, import_id);
        assert_eq!(after_crash.status, ProjectionStatus::Failed);
        assert_eq!(after_crash.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn attempt_failure_stage_compat_allowlists_and_unknown_fallback() {
        let dir = tempdir().unwrap();
        let journal = dir.path();

        let write_raw_attempt = |id: &str, attempt: serde_json::Value| {
            let import_dir = journal.join("imports").join(id);
            fs::create_dir_all(&import_dir).unwrap();
            let meta = serde_json::json!({
                "original_filename": "doc.pdf",
                "source_hint": "document",
                "attempt": attempt,
            });
            fs::write(
                import_dir.join("import.json"),
                serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
        };

        // Pre-change legacy JSON without `failure_stage` keeps existing defaults.
        write_raw_attempt(
            "20261213_010001",
            serde_json::json!({
                "attempt_id": "20261213_010001:1",
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": 1_000,
                "failure_reason": IMPORT_FAILED_REASON,
            }),
        );
        let legacy_failed = project_import_result(journal, "20261213_010001");
        assert_eq!(legacy_failed.status, ProjectionStatus::Failed);
        assert_eq!(legacy_failed.error_stage.as_deref(), Some("execution"));

        write_raw_attempt(
            "20261213_010002",
            serde_json::json!({
                "attempt_id": "20261213_010002:1",
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": 1_000,
            }),
        );
        let legacy_unconfirmed = project_import_result(journal, "20261213_010002");
        assert_eq!(legacy_unconfirmed.status, ProjectionStatus::Unconfirmed);
        assert_eq!(
            legacy_unconfirmed.error_stage.as_deref(),
            Some("finalization")
        );

        // Forward-compat unknown or diagnostic `failure_stage` stays Present (never Malformed/Unavailable)
        // and falls back to the status default without leaking the raw string.
        let unknown_raw = "/private/journal/imports/future_stage_xyz";
        write_raw_attempt(
            "20261213_010003",
            serde_json::json!({
                "attempt_id": "20261213_010003:1",
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": 1_000,
                "failure_reason": IMPORT_FAILED_REASON,
                "failure_stage": unknown_raw,
            }),
        );
        let meta = crate::read_import_metadata(journal, "20261213_010003").unwrap();
        assert!(matches!(read_attempt_facts(&meta), AttemptRead::Present(_)));
        let unknown_failed = project_import_result(journal, "20261213_010003");
        assert_eq!(unknown_failed.status, ProjectionStatus::Failed);
        assert_eq!(unknown_failed.error_stage.as_deref(), Some("execution"));

        write_raw_attempt(
            "20261213_010004",
            serde_json::json!({
                "attempt_id": "20261213_010004:1",
                "generation": 1,
                "state": "unconfirmed",
                "started_at_ms": 1_000,
                "failure_reason": IMPORT_UNCONFIRMED_REASON,
                "failure_stage": "future_stage_v9",
            }),
        );
        let unknown_unconfirmed = project_import_result(journal, "20261213_010004");
        assert_eq!(unknown_unconfirmed.status, ProjectionStatus::Unconfirmed);
        assert_eq!(
            unknown_unconfirmed.error_stage.as_deref(),
            Some("finalization")
        );

        // Disallowed pairings fall back to the status default.
        for (id, reason, stage, expected_status, expected_stage) in [
            (
                "20261213_010005",
                Some(IMPORT_FAILED_REASON),
                "interrupted",
                ProjectionStatus::Failed,
                "execution",
            ),
            (
                "20261213_010006",
                Some(IMPORT_FAILED_REASON),
                "finalization",
                ProjectionStatus::Failed,
                "execution",
            ),
            (
                "20261213_010007",
                Some(IMPORT_UNCONFIRMED_REASON),
                "execution",
                ProjectionStatus::Unconfirmed,
                "finalization",
            ),
            // Allowed pairings project accurately.
            (
                "20261213_010008",
                Some(IMPORT_FAILED_REASON),
                "publication",
                ProjectionStatus::Failed,
                "publication",
            ),
            (
                "20261213_010009",
                Some(IMPORT_UNCONFIRMED_REASON),
                "publication",
                ProjectionStatus::Unconfirmed,
                "publication",
            ),
            (
                "20261213_010010",
                Some(IMPORT_UNCONFIRMED_REASON),
                "interrupted",
                ProjectionStatus::Unconfirmed,
                "interrupted",
            ),
            (
                "20261213_010011",
                Some(IMPORT_UNCONFIRMED_REASON),
                "finalization",
                ProjectionStatus::Unconfirmed,
                "finalization",
            ),
        ] {
            write_raw_attempt(
                id,
                serde_json::json!({
                    "attempt_id": format!("{id}:1"),
                    "generation": 1,
                    "state": "unconfirmed",
                    "started_at_ms": 1_000,
                    "failure_reason": reason,
                    "failure_stage": stage,
                }),
            );
            let proj = project_import_result(journal, id);
            assert_eq!(proj.status, expected_status, "{id}");
            assert_eq!(proj.error_stage.as_deref(), Some(expected_stage), "{id}");
        }
    }

    #[test]
    fn non_finalization_unconfirmed_audio_attempt_does_not_heal_as_stopped_wait() {
        for stage in ["publication", "interrupted"] {
            let dir = tempdir().unwrap();
            let finished = now_ms();
            let segment = stalled_audio_import(dir.path(), "import.audio", finished);
            // Set explicit failure_stage while keeping failure_reason: None and PublicationStatus::Success.
            let meta_path = dir
                .path()
                .join("imports")
                .join(STALLED_ID)
                .join("import.json");
            let mut metadata: serde_json::Value =
                serde_json::from_slice(&fs::read(&meta_path).unwrap()).unwrap();
            metadata["attempt"]["failure_stage"] = serde_json::json!(stage);
            fs::write(&meta_path, serde_json::to_vec(&metadata).unwrap()).unwrap();
            write_processing_record(
                &segment,
                serde_json::json!({
                    "schema": "solstone.processing.v1",
                    "state": "analyzed",
                    "handler": "transcribe",
                    "input_size": 5
                }),
            );
            let projection = status_at(dir.path(), finished + 1_000);
            assert_eq!(
                projection.status,
                ProjectionStatus::Unconfirmed,
                "stage {stage} must not heal via reconcile_stopped_audio_wait"
            );
            assert_eq!(projection.error_stage.as_deref(), Some(stage));
        }
    }
}

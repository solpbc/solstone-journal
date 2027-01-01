// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::{Json, Multipart, Path as AxumPath, State},
    http::StatusCode,
    response::Response,
};
use jiff::{Timestamp, tz::TimeZone};
use serde_json::{Map, Value, json};
use solstone_core_import::{
    ImportError, ImportMetadata, ManifestMatch, SourceHash, begin_staged_import,
    find_manifest_by_hash_where, hash_source, read_import_metadata, relocate_import,
    validate_timestamp, write_import_metadata,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, atomic_replace, contained_path, create_directory_with_mode, install_file,
    install_retained_file,
};
use solstone_core_processing_record::MediaKind;
use tempfile::NamedTempFile;

use crate::{
    AppState,
    callosum::{BusError, TaskWatch},
    for_journal,
    http::{error, import_not_found, json as json_response, refusal},
    mobile_import_contract::{
        ImportErrorKind, ImportReasonCode, SavedSource, inprocess_start_response,
        queued_start_response,
    },
    multipart, save_stream,
};

pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_millis() as i64
}

fn import_timestamp(zone: &TimeZone) -> String {
    zone.to_datetime(Timestamp::now())
        .strftime("%Y%m%d_%H%M%S")
        .to_string()
}

fn deterministic_timestamp(path: &Path, filename: &str, zone: &TimeZone) -> Option<String> {
    solstone_core_import_sources::image::detected_creation_stamp(path, Some(filename), zone)
        .map(|ts| ts.as_str().to_owned())
}

pub(crate) const HEIC_REFUSAL_MESSAGE: &str =
    "journal.window.import.response.error.your.journal.can.t.open.heic";

pub(crate) fn is_heic_upload(filename: &str, content_type: Option<&str>) -> bool {
    let ext_heic = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("heic") || ext.eq_ignore_ascii_case("heif"));
    let mime_heic = content_type.is_some_and(|raw| {
        let base = raw.split(';').next().unwrap_or(raw).trim();
        base.eq_ignore_ascii_case("image/heic")
            || base.eq_ignore_ascii_case("image/heif")
            || base.eq_ignore_ascii_case("image/heic-sequence")
            || base.eq_ignore_ascii_case("image/heif-sequence")
    });
    ext_heic || mime_heic
}

struct UploadTimestamp {
    semantic: String,
    method: &'static str,
    no_match_reason: Option<&'static str>,
    utc_offset_seconds: Option<i32>,
    tz: Option<String>,
}

fn photo_timestamp_for_upload(
    path: &Path,
    captured_at: Option<&str>,
    zone: &TimeZone,
) -> UploadTimestamp {
    if let Some(moment) = solstone_core_import_sources::image::detected_photo_capture_moment(
        path, zone,
    )
    .or_else(|| {
        captured_at.and_then(|raw| solstone_core_import::parse_client_captured_at(raw, zone))
    }) {
        return UploadTimestamp {
            semantic: moment.stamp.as_str().to_owned(),
            method: "deterministic",
            no_match_reason: None,
            utc_offset_seconds: moment.utc_offset_seconds,
            tz: moment.tz,
        };
    }
    UploadTimestamp {
        semantic: import_timestamp(zone),
        method: "upload_fallback",
        no_match_reason: Some("no_deterministic_match"),
        utc_offset_seconds: None,
        tz: None,
    }
}

/// The upload's timestamp and how it was found. Saving consults no model: a file with no
/// deterministic timestamp takes the upload time, so its no-match reason names only the
/// deterministic sources and its recorded diagnostics never claim a model was called.
fn timestamp_for_upload(
    path: &Path,
    filename: &str,
    zone: &TimeZone,
) -> (String, &'static str, Option<&'static str>) {
    // A PDF's worker chooses its dates after inspecting the document. A filename alone
    // cannot promise an override before it has been compared with creation metadata.
    if Path::new(filename)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
    {
        return (import_timestamp(zone), "document_dates", None);
    }
    // A photo is dated by what it holds, never by its filename.
    if source_for(filename, None) == SavedSource::Image.as_wire() {
        let placed = photo_timestamp_for_upload(path, None, zone);
        return (placed.semantic, placed.method, placed.no_match_reason);
    }
    if let Some(timestamp) = deterministic_timestamp(path, filename, zone) {
        return (timestamp, "deterministic", None);
    }
    (
        import_timestamp(zone),
        "upload_fallback",
        Some("no_deterministic_match"),
    )
}

/// A trimmed, non-empty string, or nothing. Any other JSON value is absent: rendering a
/// stored `null` as text turned a quick import's missing hint into `--source null`.
fn clean_optional(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

/// The stored importer source hint. Earlier builds stored an absent hint as the literal
/// string "null", which names no importer source, so it reads as absent too.
/// The import card that brings in a Strava download.
pub(crate) const STRAVA_SOURCE: &str = "strava";
/// The import card that brings in an Apple Health export.
pub(crate) const APPLE_SOURCE: &str = "apple_health";

/// Whether a staged import is the Apple Health card's.
pub(crate) fn is_apple_card(metadata: &ImportMetadata) -> bool {
    source_hint(metadata).as_deref() == Some(APPLE_SOURCE)
}

/// Whether an Apple Health card import has run, or (with `stopped_only`) has a
/// recorded stop.
pub(crate) fn apple_card_already_ran(root: &Path, import_id: &str, stopped_only: bool) -> bool {
    let Ok(metadata) = read_import_metadata(root, import_id) else {
        return false;
    };
    if !is_apple_card(&metadata) {
        return false;
    }
    let dir = root.join("imports").join(import_id);
    let latest = match solstone_core_import::metadata::read_attempt_facts(&metadata) {
        solstone_core_import::metadata::AttemptRead::Present(facts) => Some(facts.generation),
        solstone_core_import::metadata::AttemptRead::Absent => None,
        _ => Some(0),
    };
    if stopped_only {
        // A recorded stop for the attempt as it stands, on an import that hasn't
        // finished: a finished one replays as it always has.
        let applies = solstone_core_import_sources::body_status::read(root, import_id).is_some_and(
            |(_, generation)| match latest {
                Some(latest) => generation == latest,
                None => generation == 1,
            },
        );
        return applies
            && solstone_core_import::project_import_result(root, import_id).status
                != solstone_core_import::ProjectionStatus::Success;
    }
    if dir
        .join(solstone_core_import_sources::body_status::STOP_FILE)
        .exists()
    {
        return true;
    }
    let has_attempt = latest.is_some();
    has_attempt
        || [
            "body-touched.jsonl",
            "body-progress.json",
            "summary.md",
            "manifest.json",
        ]
        .iter()
        .any(|name| dir.join(name).exists())
}

fn already_ran() -> Response {
    json_response(
        StatusCode::CONFLICT,
        json!({
            "error": "this import has already run. start a new one from the Apple Health card.",
            "reason_code": "body_already_ran",
        }),
    )
}

/// The arguments an Apple Health card start adds: the go-ahead, only when the
/// start carries the preview token the card showed.
#[cfg(test)]
pub(crate) fn apple_card_arguments_for_tests(
    data: &Value,
    metadata: &ImportMetadata,
) -> Vec<String> {
    apple_card_arguments(data, metadata, "20261010_120000")
}

fn apple_preview_confirmed(data: &Value, metadata: &ImportMetadata) -> bool {
    let shown = metadata
        .get("preview")
        .and_then(|preview| preview.get("token"))
        .and_then(Value::as_str);
    shown.is_some_and(|token| {
        !token.is_empty()
            && data["body_confirmed"].as_str() == Some(token)
            && data["preview_token"].as_str() == Some(token)
    })
}

fn apple_card_arguments(data: &Value, metadata: &ImportMetadata, record_id: &str) -> Vec<String> {
    if !is_apple_card(metadata) {
        return Vec::new();
    }
    // The run takes exactly this import, whatever the upload's detected time.
    let mut arguments = vec!["--import-id".to_owned(), record_id.to_owned()];
    if apple_preview_confirmed(data, metadata) {
        arguments.push("--confirm-body-save".to_owned());
    }
    arguments
}

/// How long a Strava upload may wait to be started before it is removed.
const ABANDONED_STRAVA_UPLOAD: Duration = Duration::from_secs(60 * 60);
const ABANDONED_SWEEP_INTERVAL: Duration = Duration::from_secs(5 * 60);

/// Run the abandoned-upload sweep opportunistically on long-running journals
/// without hammering the imports directory on every read.
pub(crate) fn maybe_sweep_abandoned_uploads(root: &Path) {
    static LAST_SWEEP: OnceLock<Mutex<BTreeMap<PathBuf, Instant>>> = OnceLock::new();
    let table = LAST_SWEEP.get_or_init(|| Mutex::new(BTreeMap::new()));
    let now = Instant::now();
    let should_run = match table.lock() {
        Ok(mut guard) => match guard.get(root) {
            Some(previous) if now.duration_since(*previous) < ABANDONED_SWEEP_INTERVAL => false,
            _ => {
                if guard.len() > 32 {
                    guard.retain(|_, prev| now.duration_since(*prev) < ABANDONED_SWEEP_INTERVAL);
                }
                guard.insert(root.to_path_buf(), now);
                true
            }
        },
        Err(_) => false,
    };
    if should_run {
        sweep_abandoned_strava_uploads(root);
        crate::add_zip::finish_replaced(root);
        crate::uploads::sweep_expired_uploads(root);
        crate::uploads::sweep_orphaned_save_temps(root);
        crate::uploads::sweep_orphaned_stages(root);
    }
}

/// Discard an unstarted staged waiting copy (`POST /app/import/api/{timestamp}/discard`).
///
/// Serialized under `start_lock`, `whole_journal_restore::begin_target_use`, and
/// `hold_import_lock`. Refuses with `409` if the import is active, running,
/// already started/consumed, or has any recorded run artifacts; returns `404`
/// for malformed or absent IDs without touching disk.
pub(crate) async fn discard(
    State(state): State<AppState>,
    AxumPath(timestamp): AxumPath<String>,
) -> Response {
    if validate_timestamp(&timestamp).is_err() {
        return import_not_found("Import not found");
    }
    let guard = crate::start_lock::acquire(&state.root, &timestamp).await;
    let root = state.root.clone();
    let route = state.route.clone();
    match tokio::task::spawn_blocking(move || {
        let _guard = guard;
        discard_sync(&root, route.as_deref(), &timestamp, None)
    })
    .await
    {
        Ok(response) => response,
        Err(_) => metadata_failed("discard worker stopped"),
    }
}

fn discard_conflict(detail: &str, message: &'static str) -> Response {
    refusal(
        StatusCode::CONFLICT,
        json!({
            "error": "",
            "reason_code": "discard_not_allowed",
            "detail": detail,
        }),
        message,
    )
}

/// Whether an import has been left alone since it was staged.
pub(crate) fn still_waiting(root: &Path, id: &str, metadata: &ImportMetadata) -> bool {
    solstone_core_import::saved_start::saved_start_state(metadata, id)
        == solstone_core_import::saved_start::SavedStartState::Eligible
        && !has_run(root, id)
}

fn has_run(root: &Path, id: &str) -> bool {
    let projection = solstone_core_import::project_import_result(root, id);
    projection.status != solstone_core_import::ProjectionStatus::Pending
        || projection.raw_publication.is_some()
        || root.join("imports").join(id).join("imported.json").exists()
        || apple_card_already_ran(root, id, false)
        || solstone_core_import::metadata::attempt_holder(root, id)
            == solstone_core_import::metadata::AttemptHolder::Held
}

/// `uploaded` is when the import meant was brought in, when the caller knows: an
/// id is free to be used again. The caller holds the import's start lock.
pub(crate) fn discard_sync(
    root: &Path,
    route: Option<&crate::ImportRouteSlot>,
    timestamp: &str,
    uploaded: Option<&Value>,
) -> Response {
    if contained_import_file(root, timestamp, "import.json").is_err() {
        return import_not_found("Import not found");
    }
    let dir = root.join("imports").join(timestamp);
    let import_json_path = dir.join("import.json");
    if !import_json_path.exists() {
        return import_not_found("Import not found");
    }
    let _target_use = match solstone_core_journal_io::whole_journal_restore::begin_target_use(root)
    {
        Ok(guard) => guard,
        Err(_) => {
            return discard_conflict(
                "journal is busy",
                "journal.window.import.ox.discard.journal.busy",
            );
        }
    };
    let _lock = match solstone_core_import::hold_import_lock(root, timestamp) {
        Ok(lock) => lock,
        Err(_) => {
            return discard_conflict(
                "import is locked",
                "journal.window.import.ox.discard.import.locked",
            );
        }
    };
    if !import_json_path.exists() {
        return import_not_found("Import not found");
    }
    if route.is_some_and(|slot| slot.retains(timestamp)) {
        return discard_conflict(
            "import is currently active",
            "journal.window.import.ox.discard.import.active",
        );
    }
    let Ok(metadata) = read_import_metadata(root, timestamp) else {
        return discard_conflict(
            "import metadata cannot be verified",
            "journal.window.import.ox.discard.metadata.unverified",
        );
    };
    if uploaded.is_some_and(|at| metadata.get("upload_timestamp") != Some(at)) {
        return import_not_found("Import not found");
    }
    if solstone_core_import::saved_start::saved_start_state(&metadata, timestamp)
        != solstone_core_import::saved_start::SavedStartState::Eligible
    {
        return discard_conflict(
            "import is no longer waiting to start",
            "journal.window.import.ox.discard.not.waiting",
        );
    }
    if has_run(root, timestamp) {
        return discard_conflict(
            "import has already started or processed",
            "journal.window.import.ox.discard.already.started",
        );
    }
    if let Err(err) = solstone_core_import::discard_abandoned_import_records(root, timestamp) {
        return metadata_failed(format!("could not discard staged import: {err}"));
    }
    json_response(
        StatusCode::OK,
        json!({"discarded": true, "import_id": timestamp}),
    )
}

/// Remove Strava downloads uploaded on the Strava card and never imported.
///
/// The card promises the download isn't kept. A run removes its upload when it
/// ends; an upload whose import was never started (the owner left the card) is
/// removed here once it has waited an hour. Best effort: a failure leaves it for
/// the next start.
pub(crate) fn sweep_abandoned_strava_uploads(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root.join("imports")) else {
        return;
    };
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.starts_with('.') || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let Ok(metadata) = read_import_metadata(root, &id) else {
            continue;
        };
        if !matches!(
            source_hint(&metadata).as_deref(),
            Some(STRAVA_SOURCE | APPLE_SOURCE)
        ) {
            continue;
        }
        if source_hint(&metadata).as_deref() == Some(APPLE_SOURCE)
            && discard_ended_apple_upload(root, &id)
        {
            continue;
        }
        let old_enough = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age >= ABANDONED_STRAVA_UPLOAD);
        if old_enough {
            if solstone_core_import::project_import_result(root, &id).status
                == solstone_core_import::ProjectionStatus::Pending
            {
                let _ = solstone_core_import::discard_abandoned_import_records(root, &id);
            } else {
                discard_terminal_strava_download(root, &id);
            }
        }
    }
}

/// Remove the uploads of Apple Health imports that have ended, at any age.
///
/// An Apple Health import that has run never runs again (a start on it is
/// refused), so a run killed after the page restarted leaves an upload nothing
/// will read. The card's preview runs this before it counts free space. An
/// upload whose import never started is left to the hour rule above.
pub(crate) fn sweep_ended_apple_uploads(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root.join("imports")) else {
        return;
    };
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if !id.starts_with('.') && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            discard_ended_apple_upload(root, &id);
        }
    }
}

/// Whether `id` is an Apple Health import that has run, removing its upload if
/// its run has ended. A run that still holds its attempt is never touched.
fn discard_ended_apple_upload(root: &Path, id: &str) -> bool {
    if !apple_card_already_ran(root, id, false) {
        return false;
    }
    // A record that ran reads pending only when a start was refused before its
    // attempt: its words stay, and so does nothing else of the upload.
    let live = solstone_core_import::metadata::attempt_holder(root, id)
        == solstone_core_import::metadata::AttemptHolder::Held
        || solstone_core_import::project_import_result(root, id).status
            == solstone_core_import::ProjectionStatus::Running;
    if !live && let Err(error) = solstone_core_import::snapshot::discard_download(root, id) {
        log::warn!("could not remove the upload for {id}: {error}");
    }
    true
}

/// Preflight can fail before the source producer runs its own cleanup. Keep the
/// terminal record, but never retain its uploaded Strava download or snapshots.
fn discard_terminal_strava_download(root: &Path, id: &str) {
    use solstone_core_import::ProjectionStatus;
    if matches!(
        solstone_core_import::project_import_result(root, id).status,
        ProjectionStatus::Pending | ProjectionStatus::Running
    ) || solstone_core_import::metadata::attempt_holder(root, id)
        == solstone_core_import::metadata::AttemptHolder::Held
    {
        return;
    }
    if read_import_metadata(root, id).is_ok_and(|metadata| {
        matches!(
            source_hint(&metadata).as_deref(),
            Some(STRAVA_SOURCE | APPLE_SOURCE)
        )
    }) && let Err(error) = solstone_core_import::snapshot::discard_download(root, id)
    {
        log::warn!("could not remove the upload for {id}: {error}");
    }
}

pub(crate) fn source_hint(metadata: &ImportMetadata) -> Option<String> {
    clean_optional(metadata.get("source_hint")).filter(|hint| hint != "null")
}

fn text_value(data: &Value, key: &str) -> String {
    data.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn client_bag(value: Option<&Value>) -> Value {
    value
        .filter(|value| value.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}))
}

/// The source a saved file is recorded under. A video file is recorded as audio because that
/// is how it imports: the importer keeps its audio track and transcribes it. Recording it as
/// text hid its imported content, which the content list finds through this field.
fn source_for(filename: &str, content_type: Option<&str>) -> &'static str {
    let extension = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let source = if solstone_core_import_sources::image::is_image_extension(&extension) {
        SavedSource::Image
    } else if extension == "pdf"
        || extension == solstone_core_import_sources::attached_note::EXTENSION
        || solstone_core_doc_extract::is_unambiguous_document_extension(&extension)
    {
        SavedSource::Document
    } else if content_type
        .is_some_and(|value| value.starts_with("audio/") || value.starts_with("video/"))
        || matches!(
            solstone_core_processing_record::media_kind(&extension),
            Some(MediaKind::Audio | MediaKind::Video)
        )
    {
        SavedSource::Audio
    } else {
        SavedSource::Text
    };
    source.as_wire()
}

pub(crate) fn safe_filename(filename: &str) -> Option<String> {
    Path::new(filename)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty() && *value != "." && *value != "..")
        .map(ToOwned::to_owned)
}

pub(crate) fn allowlisted_device_noun(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    crate::mobile_import_contract::DEVICE_NOUN_ALLOWLIST
        .contains(&trimmed)
        .then(|| trimmed.to_owned())
}

fn failure(
    code: ImportReasonCode,
    message: &'static str,
    detail: impl Into<String>,
    kind: Option<ImportErrorKind>,
) -> Response {
    error(code.status(), message, code.as_wire(), detail.into(), kind)
}

pub(crate) fn metadata_failed(detail: impl Into<String>) -> Response {
    failure(
        ImportReasonCode::ImportMetadataFailed,
        "journal.window.import.response.error.that.import.metadata.couldn.t.be",
        detail,
        None,
    )
}

fn missing(detail: impl Into<String>) -> Response {
    failure(
        ImportReasonCode::MissingRequiredField,
        "journal.window.import.response.error.a.required.field.is.missing",
        detail,
        None,
    )
}

pub(crate) fn invalid_state_body(
    detail: impl Into<String>,
    kind: Option<ImportErrorKind>,
) -> Value {
    crate::http::error_body(
        "that action isn't available in the current state.",
        ImportReasonCode::InvalidOperationForState.as_wire(),
        detail.into(),
        kind,
    )
}

fn invalid_state(detail: impl Into<String>, kind: Option<ImportErrorKind>) -> Response {
    failure(
        ImportReasonCode::InvalidOperationForState,
        "journal.window.import.response.error.that.action.isn.t.available.in",
        detail,
        kind,
    )
}

pub(crate) fn resolve_import_id(root: &Path, data: &Value) -> Option<String> {
    let path = text_value(data, "path");
    let timestamp = text_value(data, "timestamp");
    if path.is_empty() || timestamp.is_empty() {
        return None;
    }
    if let Some(id) = data
        .get("import_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        return Some(id.to_owned());
    }
    let imports = root.join("imports");
    let file_path = Path::new(&path);
    let is_local_path = !file_path.starts_with(&imports);
    if is_local_path {
        Some(timestamp)
    } else {
        file_path
            .parent()
            .and_then(|value| value.file_name())
            .and_then(|value| value.to_str())
            .map(ToOwned::to_owned)
            .or(Some(timestamp))
    }
}

pub(crate) type TaskIdHook = dyn Fn(&TaskIdOp) -> Result<(), ImportError> + Send + Sync;

#[derive(Debug, Clone)]
pub(crate) enum TaskIdOp {
    Record {
        new_id: String,
    },
    Restore {
        recorded_id: String,
        previous: Option<String>,
    },
}

fn exchange_task_id(
    root: &Path,
    import_id: &str,
    op: &TaskIdOp,
    hook: Option<&TaskIdHook>,
) -> Result<(), ImportError> {
    if let Some(hook) = hook {
        hook(op)?;
    }
    match op {
        TaskIdOp::Record { new_id } => {
            solstone_core_import::record_queued_task(root, import_id, new_id).map(|_| ())
        }
        TaskIdOp::Restore {
            recorded_id,
            previous,
        } => {
            let _guard = solstone_core_import::hold_import_lock(root, import_id)?;
            let current = solstone_core_import::read_import_metadata(root, import_id).ok();
            let current_task_id = current
                .as_ref()
                .and_then(|m| m.get("task_id"))
                .and_then(Value::as_str);
            if current_task_id == Some(recorded_id.as_str()) {
                let mut results = serde_json::Map::new();
                results.insert(
                    "task_id".to_owned(),
                    match previous {
                        Some(prev) => Value::String(prev.clone()),
                        None => Value::Null,
                    },
                );
                solstone_core_import::record_import_results_unlocked(root, import_id, results)?;
            }
            Ok(())
        }
    }
}

/// Whether an import still in the journal already brought in these bytes.
///
/// Only `imports/` is read: an import in the trash or erased has left it, so
/// the same content imports again and comes back. A fixed-key import with part
/// of it deleted lets the same file through too: a re-import always brings back.
fn manifest_exists(root: &Path, hash: &SourceHash) -> bool {
    imported_manifest(root, hash).is_some()
}

pub(crate) fn imported_manifest(root: &Path, hash: &SourceHash) -> Option<ManifestMatch> {
    find_manifest_by_hash_where(root, hash, |found| {
        !crate::bulk::supported(found.manifest.get("source_type").and_then(Value::as_str))
            && !is_failed_original_import(root, found)
            && !solstone_core_import::import_trash::reimport_brings_back(root, &found.path)
    })
    .ok()
    .and_then(|scan| scan.found)
}

/// A failed image or document import does not make its bytes "already imported".
///
/// Its manifest is written before publication, so a failure leaves it behind.
/// A retry claims the segment that already holds the same original and
/// finishes publishing it, so it adds no second copy. The import is read by its
/// directory, because a started import can be relocated without its manifest's
/// `import_id` changing.
fn is_failed_original_import(root: &Path, found: &ManifestMatch) -> bool {
    if !matches!(
        found.manifest.get("source_type").and_then(Value::as_str),
        Some("image" | "document")
    ) {
        return false;
    }
    let Some(directory) = found
        .path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
    else {
        return false;
    };
    solstone_core_import::project_import_result(root, directory).status
        == solstone_core_import::ProjectionStatus::Failed
}

fn import_is_running_or_successful(
    root: &Path,
    timestamp: &str,
    _metadata: &ImportMetadata,
) -> bool {
    let proj = solstone_core_import::project_import_result(root, timestamp);
    matches!(
        proj.status,
        solstone_core_import::ProjectionStatus::Running
            | solstone_core_import::ProjectionStatus::Success
    )
}

fn recorded_timestamp(metadata: &ImportMetadata, key: &str) -> Option<String> {
    metadata
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| validate_timestamp(value).is_ok())
        .map(ToOwned::to_owned)
}

/// Directory id the start request must address. A historical row stored only
/// `user_timestamp`, which was that directory.
fn recorded_directory_id(metadata: &ImportMetadata) -> Value {
    recorded_timestamp(metadata, "import_id")
        .or_else(|| recorded_timestamp(metadata, "user_timestamp"))
        .map_or(Value::String(String::new()), Value::String)
}

fn recorded_source_timestamp(metadata: &ImportMetadata) -> Value {
    recorded_timestamp(metadata, "source_timestamp")
        .or_else(|| recorded_timestamp(metadata, "user_timestamp"))
        .map_or(Value::String(String::new()), Value::String)
}

/// An explicit choice is independent of the collision-safe staging directory.
pub(crate) fn owner_timestamp_choice(data: &Value, metadata: &ImportMetadata) -> Option<String> {
    let timestamp = data.get("timestamp")?.as_str()?;
    if data
        .get("timestamp_override")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Some(timestamp.to_owned());
    }
    let directory_id = recorded_directory_id(metadata);
    if directory_id.as_str() == Some(timestamp) {
        return None;
    }
    let source = recorded_source_timestamp(metadata);
    source
        .as_str()
        .filter(|source| !source.is_empty())
        .is_some_and(|source| source != timestamp)
        .then(|| timestamp.to_owned())
}

fn resolved_summary(
    mut response: Value,
    path: &Path,
    filename: Option<&str>,
    zone: &TimeZone,
) -> Value {
    let stamp =
        if response.get("source").and_then(Value::as_str) == Some(SavedSource::Image.as_wire()) {
            solstone_core_import_sources::image::detected_photo_capture_moment(path, zone)
                .map(|moment| moment.stamp)
        } else {
            solstone_core_import_sources::image::detected_creation_stamp(
                path,
                filename.or_else(|| path.file_name().and_then(|name| name.to_str())),
                zone,
            )
        };
    response["resolved_timestamp"] = stamp.map_or(Value::Null, |stamp| json!(stamp.as_str()));
    response
}

pub(crate) fn summary(metadata: &ImportMetadata) -> Value {
    let mut body = json!({
        "schema_version": 1,
        "status": "staged",
        "replay": false,
        "path": metadata.get("file_path").cloned().unwrap_or(Value::String(String::new())),
        "timestamp": recorded_directory_id(metadata),
        "source_timestamp": recorded_source_timestamp(metadata),
        "client_item_id": metadata.get("client_item_id").cloned().unwrap_or(Value::String(String::new())),
        "source": metadata.get("source").cloned().unwrap_or_else(|| json!("text")),
        "setting": metadata.get("setting").cloned().unwrap_or(Value::Null),
        "recommended_action": "start",
        "metadata": {
            "original_filename": metadata.get("original_filename").cloned().unwrap_or(Value::Null),
            "mime_type": metadata.get("mime_type").cloned().unwrap_or(Value::Null),
            "imported_via": metadata.get("imported_via").cloned().unwrap_or(Value::Null),
            "observer_handle": metadata.get("observer_handle").cloned().unwrap_or(Value::Null),
            "source_hint": metadata.get("source_hint").cloned().unwrap_or(Value::Null),
            "client": metadata.get("client").cloned().unwrap_or_else(|| json!({})),
        },
        "diagnostics": {
            "timestamp_detection_method": metadata.get("timestamp_detection_method").cloned().unwrap_or_else(|| json!("upload_fallback")),
            "timestamp_detection_model_called": metadata.get("timestamp_detection_model_called").cloned().unwrap_or_else(|| json!(false)),
            "timestamp_detection_no_match_reason": metadata.get("timestamp_detection_no_match_reason").cloned().unwrap_or(Value::Null),
            "source_inference": metadata.get("source_inference").cloned().unwrap_or_else(|| json!("default")),
        },
    });
    if let Some(detected) = metadata.get("detected_source") {
        body["detected_source"] = detected.clone();
        body["compatible_importers"] = metadata
            .get("compatible_importers")
            .cloned()
            .unwrap_or_else(|| json!([]));
        body["requires_review"] =
            json!(crate::bulk::requires_review(metadata) || awaits_document_choice(metadata));
    }
    body
}

pub(crate) fn replay_summary(metadata: &ImportMetadata) -> Value {
    let mut result = summary(metadata);
    result["replay"] = json!(true);
    result["recommended_action"] = json!("start");
    result
}

pub(crate) fn staged_by_client_item(root: &Path, client_item_id: &str) -> Option<ImportMetadata> {
    std::fs::read_dir(root.join("imports"))
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        // A stop can leave the hidden folder an import was staged in.
        .filter(|name| !name.starts_with('.'))
        .find_map(|timestamp| {
            let metadata = read_import_metadata(root, &timestamp).ok()?;
            (metadata.get("client_item_id").and_then(Value::as_str) == Some(client_item_id))
                .then_some(metadata)
        })
}

pub(crate) fn staged_by_source_hash(
    root: &Path,
    source_hash: &SourceHash,
    requested: Option<&str>,
) -> Option<ImportMetadata> {
    std::fs::read_dir(root.join("imports"))
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        // A stop can leave the hidden folder an import was staged in.
        .filter(|name| !name.starts_with('.'))
        .find_map(|timestamp| {
            let metadata = read_import_metadata(root, &timestamp).ok()?;
            let previous = metadata.get("source_hint").and_then(Value::as_str);
            // Content identity alone cannot select a parser when two distinct hints
            // (or a bulk vs non-bulk parser) target the same archive.
            if previous != requested
                && (crate::bulk::supported(previous)
                    || crate::bulk::supported(requested)
                    || (previous.is_some() && requested.is_some()))
            {
                return None;
            }
            // An Apple Health import that has run isn't offered again: the same
            // export uploaded now is a new import.
            (metadata.get("source_hash").and_then(Value::as_str) == Some(source_hash.as_str())
                && !apple_card_already_ran(root, &timestamp, false)
                && (!crate::bulk::requires_review(&metadata)
                    || solstone_core_import::saved_start::saved_start_state(&metadata, &timestamp)
                        == solstone_core_import::saved_start::SavedStartState::Eligible)
                && !ran_and_reads_its_file_again(root, &timestamp, &metadata))
            .then_some(metadata)
        })
}

/// Whether an import has run, and the same file added now is a new import: part
/// of what it brought in is deleted, which only a new one brings back, or it is
/// Strava's, which reads the whole export again and keeps no download. Apple
/// Journal's file isn't one: a note's recordings that are still here would come
/// in a second time beside it.
fn ran_and_reads_its_file_again(root: &Path, timestamp: &str, metadata: &ImportMetadata) -> bool {
    use solstone_core_import::ProjectionStatus;
    let strava = source_hint(metadata).as_deref() == Some(STRAVA_SOURCE);
    match solstone_core_import::project_import_result(root, timestamp).status {
        ProjectionStatus::Success => {
            let manifest = root.join("imports").join(timestamp).join("manifest.json");
            strava
                || (source_hint(metadata).as_deref() != Some("apple_journal")
                    && solstone_core_import::import_trash::reimport_brings_back(root, &manifest))
        }
        ProjectionStatus::Failed => strava,
        _ => false,
    }
}

pub(crate) fn contained_import_file(
    root: &Path,
    timestamp: &str,
    filename: &str,
) -> Result<PathBuf, ImportError> {
    let relative = format!("imports/{timestamp}/{filename}");
    contained_path(root, &relative).map_err(|error| ImportError::PathResolution {
        path: root.join(relative),
        message: error.to_string(),
    })
}

pub(crate) const SAVE_TMP_DIR: &str = ".save-tmp";

fn save_tmp_dir(root: &Path) -> PathBuf {
    root.join("imports").join(SAVE_TMP_DIR)
}

fn ensure_save_tmp(root: &Path) -> Result<PathBuf, String> {
    let directory = save_tmp_dir(root);
    create_directory_with_mode(&directory, 0o700).map_err(|error| error.to_string())?;
    Ok(directory)
}

fn payload_too_large(detail: impl Into<String>) -> Response {
    failure(
        ImportReasonCode::MultipartPartTooLarge,
        "journal.window.import.response.error.that.file.is.too.large.to",
        detail,
        None,
    )
}

/// A request that names a source this journal doesn't offer, from a page left
/// open or a direct call. It would be saved and could never start.
pub(crate) fn names_a_held_source(data: &Value) -> bool {
    solstone_core_import::held::is_held(text_value(data, "source_hint").trim())
}

pub(crate) fn evernote_upload_refusal(data: &Value, bytes: Option<u64>) -> Option<&'static str> {
    if text_value(data, "source_hint").trim() != "evernote" {
        return None;
    }
    let bytes = bytes?;
    solstone_core_import_sources::evernote::exceeds_export_ceiling(bytes)
        .then_some(solstone_core_import_sources::evernote::copy::TOO_BIG)
}

pub(crate) fn parse_and_validate_context(
    raw: Option<&Value>,
) -> Result<Option<Map<String, Value>>, &'static str> {
    let context = match raw {
        None | Some(Value::Null) => None,
        Some(Value::String(encoded)) if encoded.len() <= 16 * 1024 => {
            match serde_json::from_str::<Map<String, Value>>(encoded) {
                Ok(fields) => Some(fields),
                Err(_) => return Err("import context must be a JSON object"),
            }
        }
        Some(Value::String(_)) => return Err("import context is too large"),
        Some(Value::Object(fields)) => {
            let encoded_len = serde_json::to_vec(fields)
                .map(|bytes| bytes.len())
                .unwrap_or(usize::MAX);
            if encoded_len > 16 * 1024 {
                return Err("import context is too large");
            }
            Some(fields.clone())
        }
        Some(_) => return Err("import context must be a JSON object"),
    };
    if let Some(context) = &context {
        for key in ["setting", "timestamp", "notebook"] {
            if context.get(key).is_some_and(|value| !value.is_string()) {
                return Err("invalid import choice");
            }
        }
        if let Some(timestamp) = context.get("timestamp").and_then(Value::as_str)
            && validate_timestamp(timestamp).is_err()
        {
            return Err("invalid import date");
        }
        if let Some(facet) = context.get(solstone_core_import::BODY_FACET_METADATA)
            && !crate::body_facet::valid_import_facet(facet)
        {
            return Err("that isn't a facet choice");
        }
    }
    Ok(context)
}

pub(crate) enum VerifiedSourceFile {
    SaveTemp(save_stream::CountedTemp),
    UploadPart(PathBuf),
}

impl VerifiedSourceFile {
    fn path(&self) -> &Path {
        match self {
            Self::SaveTemp(counted) => counted.path(),
            Self::UploadPart(path) => path,
        }
    }
}

pub(crate) struct VerifiedFileStageInput {
    pub(crate) filename: String,
    pub(crate) original_filename: String,
    pub(crate) mime_type: Option<String>,
    pub(crate) file_size: u64,
    pub(crate) precomputed_hash: Option<SourceHash>,
    pub(crate) source_file: VerifiedSourceFile,
    pub(crate) client_item_id: String,
    pub(crate) data: Value,
    pub(crate) context: Option<Map<String, Value>>,
    /// The waiting import this one takes the place of.
    pub(crate) replaces: Option<crate::add_zip::Replaces>,
}

pub(crate) struct StagedCommitOutcome {
    pub(crate) response: Response,
    pub(crate) import_id: Option<String>,
}

#[cfg(test)]
pub(crate) fn block_next_commit_install_for_root(root: &Path) {
    let set =
        BLOCK_COMMIT_INSTALL_ROOTS.get_or_init(|| Mutex::new(std::collections::BTreeSet::new()));
    let mut guard = match set.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.insert(root.to_path_buf());
}

#[cfg(test)]
static BLOCK_COMMIT_INSTALL_ROOTS: OnceLock<Mutex<std::collections::BTreeSet<PathBuf>>> =
    OnceLock::new();

#[cfg(test)]
pub(crate) fn fail_next_commit_metadata_write_for_root(root: &Path) {
    let set =
        FAIL_COMMIT_METADATA_ROOTS.get_or_init(|| Mutex::new(std::collections::BTreeSet::new()));
    let mut guard = match set.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.insert(root.to_path_buf());
}

#[cfg(test)]
static FAIL_COMMIT_METADATA_ROOTS: OnceLock<Mutex<std::collections::BTreeSet<PathBuf>>> =
    OnceLock::new();

/// Copies of one save can arrive at the same moment: a browser sends a request again by itself
/// when its connection ends without an answer. They take turns, so the second finds what the
/// first one kept. The work holds the turn, because the connection may be gone before it is done.
async fn keep_one(
    state: AppState,
    client_item_id: &str,
    keep: impl FnOnce(&AppState) -> Response + Send + 'static,
) -> Response {
    let turn = crate::start_lock::item_turn(&state.root, client_item_id)
        .lock()
        .await;
    // Hashing, archive recognition and installation may read the entire delivery.
    let kept = tokio::task::spawn_blocking(move || {
        let _turn = turn;
        keep(&state)
    });
    match kept.await {
        Ok(response) => response,
        Err(error) => metadata_failed(error.to_string()),
    }
}

async fn stage_saved_file(state: AppState, input: VerifiedFileStageInput) -> Response {
    let client_item_id = input.client_item_id.clone();
    keep_one(state, &client_item_id, move |state| {
        stage_verified_upload_file(state, input).response
    })
    .await
}

/// Specific non-bulk importers probed when a file is dropped without an explicit `source_hint`.
const SPECIFIC_DROP_DETECTORS: &[(solstone_core_import::RegistrySource, &str)] = &[
    (
        solstone_core_import::RegistrySource::AppleJournal,
        "apple_journal",
    ),
    (
        solstone_core_import::RegistrySource::JournalArchive,
        "journal_archive",
    ),
    (solstone_core_import::RegistrySource::Chatgpt, "chatgpt"),
    (solstone_core_import::RegistrySource::Claude, "claude"),
    (solstone_core_import::RegistrySource::Gemini, "gemini"),
    (solstone_core_import::RegistrySource::Evernote, "evernote"),
    (solstone_core_import::RegistrySource::Ics, "ics"),
];

pub(crate) fn detect_specific_non_bulk(path: &Path) -> Option<&'static str> {
    SPECIFIC_DROP_DETECTORS.iter().find_map(|(source, slug)| {
        solstone_core_import_sources::registry::claims(*source, path)
            .unwrap_or(false)
            .then_some(*slug)
    })
}

fn generic_importer_slug(saved_source: &str) -> &'static str {
    match saved_source {
        "image" => "image",
        "document" => "document",
        "audio" => "recording",
        _ => "text",
    }
}

/// Whether a saved file waits for its owner to say it is a document.
///
/// The document importer reads CSV, TSV and HTML files, but other apps export in those
/// formats too, so one nothing recognizes is never taken as a document on its own. The
/// planner refuses the same files when no source is named.
pub(crate) fn awaits_document_choice(metadata: &ImportMetadata) -> bool {
    source_hint(metadata).is_none()
        && metadata.get("is_local_path").and_then(Value::as_bool) != Some(true)
        && metadata
            .get("file_path")
            .and_then(Value::as_str)
            .is_some_and(|path| reads_only_as_document(Path::new(path)))
}

fn reads_only_as_document(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    solstone_core_doc_extract::is_supported_extension(extension)
        && !solstone_core_doc_extract::is_unambiguous_document_extension(extension)
        && path.metadata().is_ok_and(|file| {
            // Empty or past the reader's limit, it can't come in as a document either.
            let limits = solstone_core_doc_extract::ExtractLimits::for_current_platform();
            file.is_file() && (1..=limits.max_input_bytes).contains(&file.len())
        })
        && solstone_core_import_sources::registry::recognized(path).is_none()
        && !solstone_core_import::detect::is_admitted_structured_export(path)
}

/// Strictly parser-compatible file-importer slugs for pre-start `wrong importer?` override.
/// Lists only importers whose parser actually accepts this file's extension so an owner
/// cannot pick an incompatible override target that would fail downstream at preview/start.
fn compatible_importers_for(
    original_filename: &str,
    mime_type: Option<&str>,
    detected: &str,
    on_phone: bool,
) -> Vec<String> {
    let ext = Path::new(original_filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut list: Vec<String> = match ext.as_str() {
        "zip" => {
            let mut zip_sources = vec![
                "day_one",
                "google_takeout",
                "facebook",
                "linkedin",
                "mem",
                "chatgpt",
                "claude",
                "gemini",
                "old_blogs",
                "strava",
                "apple_journal",
                "journal_archive",
                "ics",
            ];
            if !on_phone {
                zip_sources.insert(10, APPLE_SOURCE);
            }
            zip_sources.retain(|name| !solstone_core_import::held::is_held(name));
            zip_sources
        }
        "csv" => vec!["daylio", "strava", "old_blogs", "document"],
        "xml" | "atom" => vec!["old_blogs"],
        "json" => vec!["gemini"],
        "ics" => vec!["ics"],
        "enex" => vec!["evernote"],
        "png" | "jpg" | "jpeg" | "webp" | "gif" => vec!["image"],
        "mp3" | "m4a" | "wav" | "ogg" | "opus" | "flac" | "mp4" | "mov" | "webm" => {
            vec!["recording"]
        }
        e if e == "pdf"
            || e == solstone_core_import_sources::attached_note::EXTENSION
            || solstone_core_doc_extract::is_unambiguous_document_extension(e)
            || matches!(e, "tsv" | "html" | "htm") =>
        {
            vec!["document"]
        }
        _ => match source_for(original_filename, mime_type) {
            "image" => vec!["image"],
            "document" => vec!["document"],
            "audio" => vec!["recording"],
            _ => Vec::new(),
        },
    }
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Some(pos) = list.iter().position(|slug| slug == detected) {
        let matched = list.remove(pos);
        list.insert(0, matched);
    } else if crate::imports::is_file_source_slug(detected)
        && !(on_phone && crate::imports::is_desktop_only_source(detected))
    {
        list.insert(0, detected.to_owned());
    }
    list
}

/// Shared staging pipeline for both `/app/import/api/save` (`Incoming::File`) and
/// `/app/import/api/uploads/{id}/commit`, ensuring identical refusal order, deduplication,
/// source detection, timestamp placement, and `import.json` creation. The caller holds the
/// item's turn (`start_lock::item_turn`), or for an added ZIP the start lock of the import it is for.
pub(crate) fn stage_verified_upload_file(
    state: &AppState,
    input: VerifiedFileStageInput,
) -> StagedCommitOutcome {
    let VerifiedFileStageInput {
        filename,
        original_filename,
        mime_type,
        file_size,
        precomputed_hash,
        source_file,
        client_item_id,
        mut data,
        context,
        replaces,
    } = input;
    let was_unhinted = text_value(&data, "source_hint").trim().is_empty();
    if let Some(sentence) = evernote_upload_refusal(&data, Some(file_size)) {
        return StagedCommitOutcome {
            response: failure(
                ImportReasonCode::EvernoteExportTooBig,
                "journal.window.import.response.error.this.export.is.over.gb.in",
                sentence,
                None,
            ),
            import_id: None,
        };
    }
    if is_heic_upload(&original_filename, mime_type.as_deref()) {
        return StagedCommitOutcome {
            response: failure(
                ImportReasonCode::UnsupportedImageFormat,
                HEIC_REFUSAL_MESSAGE,
                solstone_core_convey_http::window_catalog::text(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    HEIC_REFUSAL_MESSAGE,
                ),
                None,
            ),
            import_id: None,
        };
    }
    let source_path = source_file.path().to_path_buf();
    let is_strava = solstone_core_import_sources::strava::looks_like_strava_download(
        &source_path,
        Some(&original_filename),
    );
    if is_strava && text_value(&data, "source_hint").trim().is_empty() {
        data["source_hint"] = json!(STRAVA_SOURCE);
    }
    let strava_card = text_value(&data, "source_hint").trim() == STRAVA_SOURCE;
    if is_strava && !strava_card {
        return StagedCommitOutcome {
            response: failure(
                ImportReasonCode::StravaDownload,
                "journal.window.import.response.error.this.looks.like.a.strava.download",
                "this looks like a Strava download, so your journal didn't keep it. use the Strava card so only your workouts are read.",
                None,
            ),
            import_id: None,
        };
    }
    let source_hash = match precomputed_hash {
        Some(hash) => hash,
        None => match hash_source(&source_path) {
            Ok(hash) => hash,
            Err(err) => {
                return StagedCommitOutcome {
                    response: metadata_failed(format!("Failed to stage temporary file: {err}")),
                    import_id: None,
                };
            }
        },
    };
    if let Some(existing) = staged_by_client_item(&state.root, &client_item_id) {
        if existing.get("source_hash").and_then(Value::as_str) == Some(source_hash.as_str()) {
            let existing_id = recorded_directory_id(&existing).as_str().map(str::to_owned);
            return StagedCommitOutcome {
                response: json_response(
                    StatusCode::OK,
                    resolved_summary(
                        replay_summary(&existing),
                        &source_path,
                        Some(original_filename.as_str()),
                        &solstone_core_journal_config::owner_zone(&state.root),
                    ),
                ),
                import_id: existing_id,
            };
        }
        return StagedCommitOutcome {
            response: invalid_state(
                "client_item_id already staged for different content; use a new client_item_id or re-fetch the existing item",
                Some(ImportErrorKind::ClientItemConflict),
            ),
            import_id: None,
        };
    }
    let detected_source = source_for(&original_filename, mime_type.as_deref());
    let zone = solstone_core_journal_config::owner_zone(&state.root);
    let caption = clean_optional(data.get("caption"));
    let captured_at = clean_optional(data.get("captured_at"));
    let placed = if detected_source == SavedSource::Image.as_wire() {
        photo_timestamp_for_upload(&source_path, captured_at.as_deref(), &zone)
    } else {
        let (semantic, method, no_match_reason) =
            timestamp_for_upload(&source_path, &original_filename, &zone);
        UploadTimestamp {
            semantic,
            method,
            no_match_reason,
            utc_offset_seconds: None,
            tz: None,
        }
    };
    let chosen = context
        .as_ref()
        .and_then(|fields| fields.get("timestamp"))
        .and_then(Value::as_str);
    let semantic = chosen.map_or(placed.semantic, str::to_owned);
    let method = if chosen.is_some() {
        "owner"
    } else {
        placed.method
    };
    let no_match_reason = placed.no_match_reason;
    let source_timestamp = match validate_timestamp(&semantic) {
        Ok(ts) => ts,
        Err(error) => {
            return StagedCommitOutcome {
                response: metadata_failed(error.to_string()),
                import_id: None,
            };
        }
    };
    let mut staged = match begin_staged_import(&state.root) {
        Ok(staged) => staged,
        Err(error) => {
            return StagedCommitOutcome {
                response: metadata_failed(error.to_string()),
                import_id: None,
            };
        }
    };
    let stage_target = match contained_path(staged.stage_dir(), &filename) {
        Ok(target) => target,
        Err(error) => {
            return StagedCommitOutcome {
                response: metadata_failed(error.to_string()),
                import_id: None,
            };
        }
    };
    let mut restore_upload_part_to = None;
    match source_file {
        VerifiedSourceFile::SaveTemp(counted) => {
            let (kept, _active_guard) = match counted.keep() {
                Ok(pair) => pair,
                Err(error) => {
                    return StagedCommitOutcome {
                        response: metadata_failed(format!(
                            "Failed to stage temporary file: {error}"
                        )),
                        import_id: None,
                    };
                }
            };
            if let Err(error) = install_file(
                &kept,
                &stage_target,
                AtomicWriteOptions { mode: Some(0o600) },
            ) {
                let _ = std::fs::remove_file(&kept);
                return StagedCommitOutcome {
                    response: metadata_failed(error.to_string()),
                    import_id: None,
                };
            }
        }
        VerifiedSourceFile::UploadPart(part_path) => {
            #[cfg(test)]
            if BLOCK_COMMIT_INSTALL_ROOTS.get().is_some_and(|set| {
                let mut guard = match set.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                guard.remove(&state.root)
            }) {
                let _ = std::fs::create_dir_all(&stage_target);
            }
            if let Err(error) = install_retained_file(
                &part_path,
                &stage_target,
                AtomicWriteOptions { mode: Some(0o600) },
            ) {
                return StagedCommitOutcome {
                    response: metadata_failed(error.to_string()),
                    import_id: None,
                };
            }
            restore_upload_part_to = Some(part_path);
        }
    }
    let selected = data
        .get("source_hint")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    // Someone choosing the blog card may bring a full Takeout ZIP. Start
    // review with Blogger selected and leave the other product switch available.
    let via_blog_card = selected == Some("old_blogs")
        && solstone_core_import_sources::takeout::Archive::open(&stage_target)
            .is_ok_and(|mut zip| solstone_core_import_sources::old_blogs::claims_blogger(&mut zip));
    let bulk_source = match selected {
        Some("old_blogs") if via_blog_card => Some("google_takeout"),
        None | Some("quick") => crate::bulk::detect(&stage_target),
        Some(name) if crate::bulk::supported(Some(name)) => Some(name),
        _ => None,
    };
    let apple_zip_any_name = selected.is_none()
        && solstone_core_import_sources::apple_export::detect_apple_zip_any_name(&stage_target);
    let apple_upload =
        selected == Some(APPLE_SOURCE) || (state.route.is_none() && apple_zip_any_name);
    let infer_apple_raw = selected.is_none()
        && bulk_source.is_none()
        && (apple_zip_any_name
            || solstone_core_import_sources::apple_export::detect_apple_source(&stage_target)
                .is_ok_and(|apple| apple));
    if was_unhinted && state.route.is_some() && infer_apple_raw {
        if let Some(part) = restore_upload_part_to.as_ref() {
            let _ = install_retained_file(
                &stage_target,
                part,
                AtomicWriteOptions { mode: Some(0o600) },
            );
        }
        return StagedCommitOutcome {
            response: crate::http::refusal(
                StatusCode::BAD_REQUEST,
                crate::http::error_body(
                    &solstone_core_convey_http::window_catalog::text(
                        solstone_core_convey_http::window_catalog::ENGLISH,
                        "journal.window.import.response.preview.embedded.body",
                    ),
                    ImportReasonCode::InvalidOperationForState.as_wire(),
                    solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL.to_owned(),
                    Some(ImportErrorKind::PlanFailed),
                ),
                "journal.window.import.response.preview.embedded.body",
            ),
            import_id: None,
        };
    }
    let infer_apple = state.route.is_none() && infer_apple_raw;
    let specific_detected = if selected.is_none() && bulk_source.is_none() && !infer_apple {
        detect_specific_non_bulk(&stage_target)
    } else {
        None
    };
    if was_unhinted
        && specific_detected == Some("evernote")
        && let Some(sentence) =
            evernote_upload_refusal(&json!({"source_hint": "evernote"}), Some(file_size))
    {
        if let Some(part) = restore_upload_part_to.as_ref() {
            let _ = install_retained_file(
                &stage_target,
                part,
                AtomicWriteOptions { mode: Some(0o600) },
            );
        }
        return StagedCommitOutcome {
            response: failure(
                ImportReasonCode::EvernoteExportTooBig,
                "journal.window.import.response.error.this.export.is.over.gb.in",
                sentence,
                None,
            ),
            import_id: None,
        };
    }
    let detected_drop_slug: Option<String> = if was_unhinted {
        Some(
            if is_strava {
                STRAVA_SOURCE
            } else if let Some(source) = bulk_source {
                source
            } else if infer_apple {
                APPLE_SOURCE
            } else if let Some(specific) = specific_detected {
                specific
            } else {
                generic_importer_slug(detected_source)
            }
            .to_owned(),
        )
    } else {
        None
    };
    let compatible_importers = detected_drop_slug.as_deref().map(|detected| {
        compatible_importers_for(
            &original_filename,
            mime_type.as_deref(),
            detected,
            state.route.is_some(),
        )
    });
    let awaits_document_choice =
        was_unhinted && !is_strava && reads_only_as_document(&stage_target);
    // Wait for the verified, correctly named file to identify what this delivery reads.
    let replay = (|| {
        if !strava_card
            && !apple_upload
            && bulk_source.is_none()
            && let Some(found) = imported_manifest(&state.root, &source_hash)
        {
            let mut response = invalid_state_body(
                "content already imported",
                Some(ImportErrorKind::AlreadyImported),
            );
            if let Some(id) = found
                .path
                .parent()
                .and_then(Path::file_name)
                .and_then(|name| name.to_str())
                .filter(|id| validate_timestamp(id).is_ok())
            {
                response["import_id"] = json!(id);
            }
            return Some(StagedCommitOutcome {
                response: crate::http::refusal(
                    StatusCode::BAD_REQUEST,
                    response,
                    "journal.window.import.response.error.that.action.isn.t.available.in",
                ),
                import_id: None,
            });
        }
        if let Some(existing) = staged_by_source_hash(
            &state.root,
            &source_hash,
            bulk_source
                .or(if infer_apple {
                    Some(APPLE_SOURCE)
                } else {
                    None
                })
                .or(specific_detected)
                .or(selected),
        ) {
            let existing_id = recorded_directory_id(&existing).as_str().map(str::to_owned);
            return Some(StagedCommitOutcome {
                response: json_response(
                    StatusCode::OK,
                    resolved_summary(
                        summary(&existing),
                        &stage_target,
                        Some(original_filename.as_str()),
                        &solstone_core_journal_config::owner_zone(&state.root),
                    ),
                ),
                import_id: existing_id,
            });
        }
        None
    })();
    if let Some(outcome) = replay {
        if let Some(part) = restore_upload_part_to.as_ref()
            && let Err(error) = install_retained_file(
                &stage_target,
                part,
                AtomicWriteOptions { mode: Some(0o600) },
            )
        {
            return StagedCommitOutcome {
                response: metadata_failed(error.to_string()),
                import_id: None,
            };
        }
        return outcome;
    }
    let published = staged.publish(&state.root, &source_timestamp, |candidate| {
        let import_id = candidate.as_str();
        let target = contained_import_file(&state.root, import_id, &filename)?;
        let mut metadata = staged_metadata(StagedMetadata {
            zone: &zone,
            timestamp: &semantic,
            original_filename: &original_filename,
            file_path: target.display().to_string(),
            source_hash: source_hash.clone(),
            source: detected_source,
            mime_type: mime_type.clone(),
            client_item_id: client_item_id.clone(),
            data: &data,
            is_local_path: false,
            method,
        });
        solstone_core_import::originals::record_staged_upload(&mut metadata, &target);
        metadata.insert("import_id".to_owned(), json!(import_id));
        metadata.insert("source_timestamp".to_owned(), json!(semantic));
        if method == "deterministic" {
            metadata.insert("detected_timestamp".to_owned(), json!(semantic));
        }
        if let Some(caption) = caption.as_ref() {
            metadata.insert("caption".to_owned(), json!(caption));
        }
        if let Some(captured_at) = captured_at.as_ref() {
            metadata.insert("captured_at".to_owned(), json!(captured_at));
        }
        if let Some(offset) = placed.utc_offset_seconds {
            metadata.insert("capture_utc_offset_seconds".to_owned(), json!(offset));
        }
        if let Some(tz) = placed.tz.as_ref() {
            metadata.insert("capture_tz".to_owned(), json!(tz));
        }
        if let Some(device_noun) =
            allowlisted_device_noun(data.get("device_noun").and_then(Value::as_str))
        {
            metadata.insert("device_noun".to_owned(), json!(device_noun));
        }
        metadata.insert("file_size".to_owned(), json!(file_size));
        if let Some(source) = bulk_source {
            metadata.insert("source_hint".into(), json!(source));
            metadata.insert("confirmation_required".into(), json!(true));
            if was_unhinted {
                metadata.insert("source_inference".into(), json!(source));
            }
            if via_blog_card {
                metadata.insert(
                    "bulk_selection".into(),
                    json!({"product":"no", "blog_product":"yes"}),
                );
            }
        } else if source_hint(&metadata).is_none() && infer_apple {
            metadata.insert("source_hint".to_owned(), json!(APPLE_SOURCE));
            metadata.insert("source_inference".to_owned(), json!(APPLE_SOURCE));
        } else if source_hint(&metadata).is_none()
            && let Some(specific) = specific_detected
        {
            metadata.insert("source_hint".to_owned(), json!(specific));
            metadata.insert("source_inference".to_owned(), json!(specific));
        } else if was_unhinted && is_strava {
            metadata.insert("source_inference".to_owned(), json!(STRAVA_SOURCE));
        }
        if awaits_document_choice {
            metadata.insert("confirmation_required".to_owned(), json!(true));
        }
        if let Some(detected) = detected_drop_slug.as_deref() {
            metadata.insert("detected_source".to_owned(), json!(detected));
            metadata.insert(
                "compatible_importers".to_owned(),
                json!(compatible_importers.as_deref().unwrap_or(&[])),
            );
        }
        if let Some(area) = data
            .get("area")
            .and_then(Value::as_str)
            .filter(|area| !area.is_empty() && area.len() <= 96)
        {
            metadata.insert("area".to_owned(), json!(area));
        }
        if let Some(context) = context.as_ref() {
            let hint = source_hint(&metadata);
            if hint.as_deref() == Some("evernote")
                && let Some(name) = context.get("notebook").and_then(Value::as_str)
                && !name.trim().is_empty()
            {
                metadata.insert("notebook".to_owned(), json!(name.trim()));
            }
            if matches!(hint.as_deref(), Some(STRAVA_SOURCE | APPLE_SOURCE))
                && let Some(facet) = context.get(solstone_core_import::BODY_FACET_METADATA)
            {
                metadata.insert(
                    solstone_core_import::BODY_FACET_METADATA.into(),
                    facet.clone(),
                );
            }
            metadata.insert("context".to_owned(), Value::Object(context.clone()));
        }
        metadata.insert(
            "timestamp_detection_no_match_reason".to_owned(),
            no_match_reason.map_or(Value::Null, |reason| json!(reason)),
        );
        // Before its first check, which reads these.
        if let Some(replaces) = replaces.as_ref() {
            metadata.insert("replaces".to_owned(), json!(replaces.id));
            metadata.insert("replaces_uploaded".to_owned(), replaces.uploaded.clone());
            for (key, value) in &replaces.choices {
                metadata.insert((*key).to_owned(), value.clone());
            }
        }
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, import_id)?;
        let metadata_path = contained_import_file(&state.root, import_id, "import.json")?;
        #[cfg(test)]
        if FAIL_COMMIT_METADATA_ROOTS.get().is_some_and(|set| {
            let mut guard = match set.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.remove(&state.root)
        }) {
            return Err(ImportError::MetadataWriteFailed {
                path: metadata_path,
                message: "simulated transient metadata write failure".to_owned(),
            });
        }
        let _ = metadata_path;
        Ok(metadata)
    });
    match published {
        Ok((allocated, metadata)) => {
            let id = allocated.import_id.as_str().to_owned();
            if crate::bulk::requires_review(&metadata) {
                crate::bulk::begin_check(state.clone(), id.clone());
            }
            StagedCommitOutcome {
                response: json_response(StatusCode::OK, summary(&metadata)),
                import_id: Some(id),
            }
        }
        Err(error) => {
            if let Some(ref part_path) = restore_upload_part_to {
                let _ = install_retained_file(
                    &stage_target,
                    part_path,
                    AtomicWriteOptions { mode: Some(0o600) },
                );
            }
            drop(staged);
            StagedCommitOutcome {
                response: metadata_failed(format!("Failed to write metadata: {error}")),
                import_id: None,
            }
        }
    }
}

fn stream_error_response(error: save_stream::SaveStreamError) -> Response {
    match error {
        save_stream::SaveStreamError::CeilingExceeded => {
            payload_too_large("multipart file exceeds 4 GiB")
        }
        save_stream::SaveStreamError::LengthLimited => {
            payload_too_large("multipart file exceeds request limit")
        }
        save_stream::SaveStreamError::Read => failure(
            ImportReasonCode::IngestNoFiles,
            "journal.window.import.response.error.there.are.no.files.to.bring",
            "cannot read multipart part",
            None,
        ),
        save_stream::SaveStreamError::Io(error) => {
            metadata_failed(format!("Failed to stage temporary file: {error}"))
        }
    }
}

struct UploadedFile {
    filename: Option<String>,
    content_type: Option<String>,
    counted: save_stream::CountedTemp,
}

struct StagedMetadata<'a> {
    timestamp: &'a str,
    original_filename: &'a str,
    file_path: String,
    source_hash: SourceHash,
    source: &'a str,
    mime_type: Option<String>,
    client_item_id: String,
    data: &'a Value,
    is_local_path: bool,
    method: &'a str,
    zone: &'a TimeZone,
}

fn staged_metadata(input: StagedMetadata<'_>) -> ImportMetadata {
    let StagedMetadata {
        timestamp,
        original_filename,
        file_path,
        source_hash,
        source,
        mime_type,
        client_item_id,
        data,
        is_local_path,
        method,
        zone,
    } = input;
    let upload_timestamp = now_ms();
    let imported_via = text_value(data, "imported_via");
    let imported_via = if imported_via.is_empty() {
        "web_dashboard".to_owned()
    } else {
        imported_via
    };
    Map::from_iter([
        ("original_filename".to_owned(), json!(original_filename)),
        ("upload_timestamp".to_owned(), json!(upload_timestamp)),
        (
            "upload_datetime".to_owned(),
            json!(solstone_core_time::civil_display(
                zone.to_datetime(Timestamp::now())
            )),
        ),
        ("user_timestamp".to_owned(), json!(timestamp)),
        ("timestamp_detection_method".to_owned(), json!(method)),
        ("timestamp_detection_model_called".to_owned(), json!(false)),
        (
            "timestamp_detection_no_match_reason".to_owned(),
            Value::Null,
        ),
        ("source_inference".to_owned(), json!("default")),
        ("file_size".to_owned(), Value::Null),
        (
            "mime_type".to_owned(),
            mime_type.map_or(Value::Null, Value::String),
        ),
        (
            "setting".to_owned(),
            clean_optional(data.get("setting")).map_or(Value::Null, Value::String),
        ),
        ("file_path".to_owned(), json!(file_path)),
        ("is_local_path".to_owned(), json!(is_local_path)),
        ("imported_via".to_owned(), json!(imported_via)),
        ("link_id".to_owned(), Value::Null),
        (
            "observer_handle".to_owned(),
            clean_optional(data.get("observer_handle")).map_or(Value::Null, Value::String),
        ),
        ("client_item_id".to_owned(), json!(client_item_id)),
        ("source_hash".to_owned(), json!(source_hash.into_inner())),
        ("source".to_owned(), json!(source)),
        (
            "source_hint".to_owned(),
            clean_optional(data.get("source_hint")).map_or(Value::Null, Value::String),
        ),
        ("client".to_owned(), client_bag(data.get("client"))),
    ])
}

/// Register an already copied native folder using the maintained staging record.
/// The native worker retains its original preparation through this call and
/// temporary-copy cleanup. An error preserves the admitted folder and its id.
#[cfg(unix)]
pub fn register_admitted_folder(
    root: &solstone_core_journal_io::JournalRoot,
    folder: &solstone_core_import::AdmittedFolder,
    source: &str,
    original_filename: &str,
    client_item_id: &str,
    source_timestamp: &solstone_core_import::Timestamp,
    zone: &TimeZone,
) -> Result<Value, solstone_core_import::FolderAdmitError> {
    use solstone_core_import::FolderAdmitError;
    // These are the supported picked-folder routes. Body setup remains held.
    if !matches!(
        source,
        "gemini" | "document" | "audio_archive" | "apple_journal"
    ) || client_item_id.is_empty()
    {
        return Err(FolderAdmitError::Denied);
    }
    let path = root
        .canonical_path()
        .join("imports")
        .join(folder.import_id.as_str())
        .join("tree");
    let data = json!({"source_hint":source,"imported_via":"mobile"});
    let mut metadata = staged_metadata(StagedMetadata {
        timestamp: source_timestamp.as_str(),
        original_filename,
        file_path: path.to_str().ok_or(FolderAdmitError::Denied)?.to_owned(),
        source_hash: SourceHash::new(folder.legacy_hash.clone()),
        source,
        mime_type: None,
        client_item_id: client_item_id.to_owned(),
        data: &data,
        is_local_path: false,
        method: "path_fallback",
        zone,
    });
    metadata.insert("import_id".into(), json!(folder.import_id.as_str()));
    metadata.insert("source_timestamp".into(), json!(source_timestamp.as_str()));
    solstone_core_import::originals::record_new_import(&mut metadata);
    metadata.insert("folder_snapshot".into(), json!(folder.snapshot));
    solstone_core_import::saved_start::initialize_saved_start(
        &mut metadata,
        folder.import_id.as_str(),
    )
    .map_err(|_| FolderAdmitError::Denied)?;
    folder.write_metadata_bound(root, &metadata)?;
    Ok(summary(&metadata))
}

pub(crate) async fn save(State(state): State<AppState>, mut multipart: Multipart) -> Response {
    let mut fields = BTreeMap::new();
    let mut upload = None;
    let mut part_count = 0;
    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(error) if save_stream::is_length_limit(&error) => {
                return payload_too_large("multipart file exceeds request limit");
            }
            Err(_) => {
                return failure(
                    ImportReasonCode::IngestNoFiles,
                    "journal.window.import.response.error.there.are.no.files.to.bring",
                    "invalid multipart body",
                    None,
                );
            }
        };
        if part_count == multipart::MAX_PARTS {
            return failure(
                ImportReasonCode::IngestNoFiles,
                "journal.window.import.response.error.there.are.no.files.to.bring",
                "too many multipart parts",
                None,
            );
        }
        part_count += 1;
        if field.headers().len() > multipart::MAX_HEADERS {
            return failure(
                ImportReasonCode::IngestNoFiles,
                "journal.window.import.response.error.there.are.no.files.to.bring",
                "too many multipart headers",
                None,
            );
        }
        let filename = field.file_name().map(ToOwned::to_owned);
        if filename
            .as_ref()
            .is_some_and(|value| value.len() > multipart::MAX_FILENAME_BYTES)
        {
            return failure(
                ImportReasonCode::IngestNoFiles,
                "journal.window.import.response.error.there.are.no.files.to.bring",
                "multipart filename is too long",
                None,
            );
        }
        let name = field.name().unwrap_or_default().to_owned();
        let content_type = field.content_type().map(ToOwned::to_owned);
        if name == for_journal::FIELD {
            if !for_journal::is_here(&state.root, field).await {
                return for_journal::refuse_rest(multipart).await;
            }
        } else if name == "file" {
            let directory = match ensure_save_tmp(&state.root) {
                Ok(directory) => directory,
                Err(error) => return metadata_failed(error),
            };
            match save_stream::stream_field(field, &directory, multipart::MAX_SAVE_FILE_BYTES).await
            {
                Ok(counted) => {
                    upload = Some(UploadedFile {
                        filename,
                        content_type,
                        counted,
                    });
                }
                Err(error) => return stream_error_response(error),
            }
        } else {
            match multipart::bounded(field).await {
                Ok(bytes) => {
                    if let Ok(value) = String::from_utf8(bytes) {
                        fields.insert(name, value);
                    }
                }
                Err(detail) => {
                    return failure(
                        ImportReasonCode::IngestNoFiles,
                        "journal.window.import.response.error.there.are.no.files.to.bring",
                        detail,
                        None,
                    );
                }
            }
        }
    }
    let mut data = Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key, Value::String(value)))
            .collect(),
    );
    // Keep extension fields nested. Only these owner choices affect import behavior.
    let context = match parse_and_validate_context(data.get("context")) {
        Ok(context) => context,
        Err(detail) => return invalid_state(detail, None),
    };
    if let Some(context) = &context
        && let Some(setting) = context.get("setting")
    {
        data["setting"] = setting.clone();
    }
    if names_a_held_source(&data) {
        return invalid_state("unknown or unsupported importer", None);
    }
    let client_item_id = text_value(&data, "client_item_id");
    if client_item_id.is_empty() {
        return missing("Missing client_item_id");
    }
    let text = text_value(&data, "text");
    if let Some(UploadedFile {
        filename: Some(original),
        content_type,
        counted,
    }) = upload
    {
        let Some(filename) = safe_filename(&original) else {
            return failure(
                ImportReasonCode::IngestNoFiles,
                "journal.window.import.response.error.there.are.no.files.to.bring",
                "No input",
                None,
            );
        };
        let file_size = counted.bytes();
        return stage_saved_file(
            state,
            VerifiedFileStageInput {
                filename,
                original_filename: original,
                mime_type: content_type,
                file_size,
                precomputed_hash: None,
                source_file: VerifiedSourceFile::SaveTemp(counted),
                client_item_id,
                data,
                context,
                replaces: None,
            },
        )
        .await;
    }
    if text.is_empty() {
        return failure(
            ImportReasonCode::IngestNoFiles,
            "journal.window.import.response.error.there.are.no.files.to.bring",
            "No input",
            None,
        );
    }
    let item = client_item_id.clone();
    keep_one(state, &item, move |state| {
        stage_pasted_text(state, client_item_id, data, context, text)
    })
    .await
}

fn stage_pasted_text(
    state: &AppState,
    client_item_id: String,
    data: Value,
    context: Option<Map<String, Value>>,
    text: String,
) -> Response {
    let directory = match ensure_save_tmp(&state.root) {
        Ok(directory) => directory,
        Err(error) => return metadata_failed(error),
    };
    let mut temporary = match NamedTempFile::new_in(directory) {
        Ok(temporary) => temporary,
        Err(error) => {
            return metadata_failed(format!("Failed to stage temporary file: {error}"));
        }
    };
    let _paste_active_guard = save_stream::register_active_save_path(temporary.path());
    if let Err(error) = temporary
        .write_all(text.as_bytes())
        .and_then(|()| temporary.flush())
    {
        return metadata_failed(format!("Failed to stage temporary file: {error}"));
    }
    let bytes = text.into_bytes();
    let is_strava = solstone_core_import_sources::strava::looks_like_strava_csv_bytes(&bytes);
    let strava_card = text_value(&data, "source_hint").trim() == STRAVA_SOURCE;
    if is_strava && !strava_card {
        return failure(
            ImportReasonCode::StravaDownload,
            "journal.window.import.response.error.this.looks.like.a.strava.download",
            "this looks like a Strava download, so your journal didn't keep it. use the Strava card so only your workouts are read.",
            None,
        );
    }
    let source_path = temporary.path().to_path_buf();
    let source_hash = match hash_source(&source_path) {
        Ok(source_hash) => source_hash,
        Err(error) => return metadata_failed(format!("Failed to stage temporary file: {error}")),
    };
    if let Some(existing) = staged_by_client_item(&state.root, &client_item_id) {
        if existing.get("source_hash").and_then(Value::as_str) == Some(source_hash.as_str()) {
            return json_response(
                StatusCode::OK,
                resolved_summary(
                    replay_summary(&existing),
                    &source_path,
                    None,
                    &solstone_core_journal_config::owner_zone(&state.root),
                ),
            );
        }
        return invalid_state(
            "client_item_id already staged for different content; use a new client_item_id or re-fetch the existing item",
            Some(ImportErrorKind::ClientItemConflict),
        );
    }
    let apple_upload = text_value(&data, "source_hint").trim() == APPLE_SOURCE;
    if !strava_card
        && !apple_upload
        && let Some(found) = imported_manifest(&state.root, &source_hash)
    {
        let mut response = invalid_state_body(
            "content already imported",
            Some(ImportErrorKind::AlreadyImported),
        );
        if let Some(id) = found
            .path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .filter(|id| validate_timestamp(id).is_ok())
        {
            response["import_id"] = json!(id);
        }
        return crate::http::refusal(
            StatusCode::BAD_REQUEST,
            response,
            "journal.window.import.response.error.that.action.isn.t.available.in",
        );
    }
    if let Some(existing) =
        staged_by_source_hash(&state.root, &source_hash, data["source_hint"].as_str())
    {
        return json_response(
            StatusCode::OK,
            resolved_summary(
                summary(&existing),
                &source_path,
                None,
                &solstone_core_journal_config::owner_zone(&state.root),
            ),
        );
    }
    let detected_source = source_for("paste.txt", Some("text/plain"));
    let zone = solstone_core_journal_config::owner_zone(&state.root);
    let caption = clean_optional(data.get("caption"));
    let captured_at = clean_optional(data.get("captured_at"));
    let (placed_semantic, placed_method, no_match_reason) =
        timestamp_for_upload(&source_path, "paste.txt", &zone);
    let chosen = context
        .as_ref()
        .and_then(|fields| fields.get("timestamp"))
        .and_then(Value::as_str);
    let semantic = chosen.map_or(placed_semantic, str::to_owned);
    let method = if chosen.is_some() {
        "owner"
    } else {
        placed_method
    };
    let source_timestamp = match validate_timestamp(&semantic) {
        Ok(ts) => ts,
        Err(error) => return metadata_failed(error.to_string()),
    };
    let mut staged = match begin_staged_import(&state.root) {
        Ok(staged) => staged,
        Err(error) => return metadata_failed(error.to_string()),
    };
    let stage_paste = staged.stage_dir().join("paste.txt");
    if let Err(error) = atomic_replace(
        &stage_paste,
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    ) {
        return metadata_failed(error.to_string());
    }
    drop(temporary);
    drop(_paste_active_guard);
    let original_filename = "paste.txt".to_owned();
    let mime_type = Some("text/plain".to_owned());
    let file_size = bytes.len() as u64;
    let published = staged.publish(&state.root, &source_timestamp, |candidate| {
        let import_id = candidate.as_str();
        let file_path = contained_import_file(&state.root, import_id, "paste.txt")?;
        let mut metadata = staged_metadata(StagedMetadata {
            zone: &zone,
            timestamp: &semantic,
            original_filename: &original_filename,
            file_path: file_path.display().to_string(),
            source_hash: source_hash.clone(),
            source: detected_source,
            mime_type: mime_type.clone(),
            client_item_id: client_item_id.clone(),
            data: &data,
            is_local_path: false,
            method,
        });
        solstone_core_import::originals::record_staged_upload(&mut metadata, &file_path);
        metadata.insert("import_id".to_owned(), json!(import_id));
        metadata.insert("source_timestamp".to_owned(), json!(semantic));
        if method == "deterministic" {
            metadata.insert("detected_timestamp".to_owned(), json!(semantic));
        }
        if let Some(caption) = caption.as_ref() {
            metadata.insert("caption".to_owned(), json!(caption));
        }
        if let Some(captured_at) = captured_at.as_ref() {
            metadata.insert("captured_at".to_owned(), json!(captured_at));
        }
        metadata.insert("file_size".to_owned(), json!(file_size));
        if let Some(area) = data
            .get("area")
            .and_then(Value::as_str)
            .filter(|area| !area.is_empty() && area.len() <= 96)
        {
            metadata.insert("area".to_owned(), json!(area));
        }
        if let Some(context) = context.as_ref() {
            let hint = source_hint(&metadata);
            if hint.as_deref() == Some("evernote")
                && let Some(name) = context.get("notebook").and_then(Value::as_str)
                && !name.trim().is_empty()
            {
                metadata.insert("notebook".to_owned(), json!(name.trim()));
            }
            if matches!(hint.as_deref(), Some(STRAVA_SOURCE | APPLE_SOURCE))
                && let Some(facet) = context.get(solstone_core_import::BODY_FACET_METADATA)
            {
                metadata.insert(
                    solstone_core_import::BODY_FACET_METADATA.into(),
                    facet.clone(),
                );
            }
            metadata.insert("context".to_owned(), Value::Object(context.clone()));
        }
        metadata.insert(
            "timestamp_detection_no_match_reason".to_owned(),
            no_match_reason.map_or(Value::Null, |reason| json!(reason)),
        );
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, import_id)?;
        contained_import_file(&state.root, import_id, "import.json")?;
        Ok(metadata)
    });
    let (_, metadata) = match published {
        Ok(pair) => pair,
        Err(error) => return metadata_failed(format!("Failed to write metadata: {error}")),
    };
    json_response(StatusCode::OK, summary(&metadata))
}

pub(crate) async fn save_path(State(state): State<AppState>, Json(data): Json<Value>) -> Response {
    if let Some(refusal) = for_journal::refused(&state.root, &data) {
        return refusal;
    }
    if names_a_held_source(&data) {
        return invalid_state("unknown or unsupported importer", None);
    }
    let client_item_id = text_value(&data, "client_item_id");
    if client_item_id.is_empty() {
        return missing("Missing client_item_id");
    }
    let local_path = text_value(&data, "path");
    if local_path.is_empty() {
        return missing("Missing path");
    }
    let local = Path::new(&local_path);
    if !local.exists() {
        return error(
            StatusCode::NOT_FOUND,
            "journal.window.import.response.error.that.file.isn.t.available",
            "file_not_found",
            format!("Path not found: {local_path}"),
            None,
        );
    }
    if solstone_core_import_sources::strava::looks_like_strava_download(local, None) {
        return failure(
            ImportReasonCode::StravaDownload,
            "journal.window.import.response.error.this.looks.like.a.strava.download",
            "this looks like a Strava download, so your journal didn't keep it. use the Strava card so only your workouts are read.",
            None,
        );
    }
    if crate::bulk::supported(data["source_hint"].as_str())
        || (matches!(data["source_hint"].as_str(), None | Some("" | "quick"))
            && crate::bulk::detect(local).is_some())
    {
        let Some(original) = local
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_owned)
        else {
            return missing("missing filename");
        };
        let Some(filename) = safe_filename(&original) else {
            return missing("invalid filename");
        };
        let directory = match ensure_save_tmp(&state.root) {
            Ok(directory) => directory,
            Err(error) => return metadata_failed(error),
        };
        let owned = local.to_owned();
        let counted = match tokio::task::spawn_blocking(move || {
            save_stream::CountedTemp::copy_local(&owned, &directory)
        })
        .await
        {
            Ok(Ok(counted)) => counted,
            Ok(Err(error)) => return metadata_failed(error.to_string()),
            Err(error) => return metadata_failed(error.to_string()),
        };
        return stage_saved_file(
            state,
            VerifiedFileStageInput {
                filename,
                original_filename: original,
                file_size: counted.bytes(),
                mime_type: None,
                precomputed_hash: None,
                source_file: VerifiedSourceFile::SaveTemp(counted),
                client_item_id,
                data,
                context: None,
                replaces: None,
            },
        )
        .await;
    }
    let item = client_item_id.clone();
    keep_one(state, &item, move |state| {
        stage_local_path(state, client_item_id, data, local_path)
    })
    .await
}

fn stage_local_path(
    state: &AppState,
    client_item_id: String,
    data: Value,
    local_path: String,
) -> Response {
    let local = Path::new(&local_path);
    let source_hash = match hash_source(local) {
        Ok(hash) => hash,
        Err(error) => return metadata_failed(error.to_string()),
    };
    if let Some(existing) = staged_by_client_item(&state.root, &client_item_id) {
        if existing.get("source_hash").and_then(Value::as_str) == Some(source_hash.as_str()) {
            return json_response(
                StatusCode::OK,
                resolved_summary(
                    replay_summary(&existing),
                    local,
                    None,
                    &solstone_core_journal_config::owner_zone(&state.root),
                ),
            );
        }
        return invalid_state(
            "client_item_id already staged for different content; use a new client_item_id or re-fetch the existing item",
            Some(ImportErrorKind::ClientItemConflict),
        );
    }
    if manifest_exists(&state.root, &source_hash) {
        return invalid_state(
            "content already imported",
            Some(ImportErrorKind::AlreadyImported),
        );
    }
    if let Some(existing) =
        staged_by_source_hash(&state.root, &source_hash, data["source_hint"].as_str())
    {
        return json_response(
            StatusCode::OK,
            resolved_summary(
                summary(&existing),
                local,
                None,
                &solstone_core_journal_config::owner_zone(&state.root),
            ),
        );
    }
    let zone = solstone_core_journal_config::owner_zone(&state.root);
    let original_filename = local
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_owned();
    if is_heic_upload(&original_filename, None) {
        return failure(
            ImportReasonCode::UnsupportedImageFormat,
            HEIC_REFUSAL_MESSAGE,
            solstone_core_convey_http::window_catalog::text(
                solstone_core_convey_http::window_catalog::ENGLISH,
                HEIC_REFUSAL_MESSAGE,
            ),
            None,
        );
    }
    let detected_source = source_for(&original_filename, None);
    let caption = clean_optional(data.get("caption"));
    let captured_at = clean_optional(data.get("captured_at"));
    let placed = if detected_source == SavedSource::Image.as_wire() {
        photo_timestamp_for_upload(local, captured_at.as_deref(), &zone)
    } else {
        let (semantic, method, no_match_reason) =
            timestamp_for_upload(local, &original_filename, &zone);
        UploadTimestamp {
            semantic,
            method,
            no_match_reason,
            utc_offset_seconds: None,
            tz: None,
        }
    };
    let semantic = placed.semantic;
    let no_match_reason = placed.no_match_reason;
    let method = if placed.method == "upload_fallback" {
        "path_fallback"
    } else {
        placed.method
    };
    let source_timestamp = match validate_timestamp(&semantic) {
        Ok(ts) => ts,
        Err(error) => return metadata_failed(error.to_string()),
    };
    let mut staged = match begin_staged_import(&state.root) {
        Ok(staged) => staged,
        Err(error) => return metadata_failed(error.to_string()),
    };
    let published = staged.publish(&state.root, &source_timestamp, |candidate| {
        let import_id = candidate.as_str();
        let mut metadata = staged_metadata(StagedMetadata {
            zone: &zone,
            timestamp: &semantic,
            original_filename: &original_filename,
            file_path: local_path.clone(),
            source_hash: source_hash.clone(),
            source: detected_source,
            mime_type: None,
            client_item_id: client_item_id.clone(),
            data: &data,
            is_local_path: true,
            method,
        });
        solstone_core_import::originals::record_new_import(&mut metadata);
        metadata.insert("import_id".to_owned(), json!(import_id));
        metadata.insert("source_timestamp".to_owned(), json!(semantic));
        if method == "deterministic" {
            metadata.insert("detected_timestamp".to_owned(), json!(semantic));
        }
        if let Some(caption) = caption.as_ref() {
            metadata.insert("caption".to_owned(), json!(caption));
        }
        if let Some(captured_at) = captured_at.as_ref() {
            metadata.insert("captured_at".to_owned(), json!(captured_at));
        }
        if let Some(offset) = placed.utc_offset_seconds {
            metadata.insert("capture_utc_offset_seconds".to_owned(), json!(offset));
        }
        if let Some(tz) = placed.tz.as_ref() {
            metadata.insert("capture_tz".to_owned(), json!(tz));
        }
        metadata.insert(
            "timestamp_detection_no_match_reason".to_owned(),
            no_match_reason.map_or(Value::Null, |reason| json!(reason)),
        );
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, import_id)?;
        contained_import_file(&state.root, import_id, "import.json")?;
        Ok(metadata)
    });
    let (_, metadata) = match published {
        Ok(pair) => pair,
        Err(error) => return metadata_failed(format!("Failed to write metadata: {error}")),
    };
    json_response(StatusCode::OK, summary(&metadata))
}

pub(crate) async fn meta(State(state): State<AppState>, Json(data): Json<Value>) -> Response {
    if names_a_held_source(&data) {
        return invalid_state("unknown or unsupported importer", None);
    }
    let raw_path = text_value(&data, "path");
    if raw_path.is_empty() {
        return missing("Missing import path");
    }
    let Some(timestamp) = data.get("import_id").and_then(Value::as_str).or_else(|| {
        Path::new(&raw_path)
            .parent()
            .and_then(|path| path.file_name())
            .and_then(|value| value.to_str())
    }) else {
        return import_not_found("Import metadata not found");
    };
    if contained_import_file(&state.root, timestamp, "import.json").is_err() {
        return import_not_found("Import metadata not found");
    }
    let _guard = crate::start_lock::acquire(&state.root, timestamp).await;
    let mut metadata = match read_import_metadata(&state.root, timestamp) {
        Ok(metadata) => metadata,
        Err(_) => return import_not_found("Import metadata not found"),
    };
    if metadata.get("file_path").and_then(Value::as_str) != Some(raw_path.as_str()) {
        return import_not_found("Import metadata not found");
    }
    if import_is_running_or_successful(&state.root, timestamp, &metadata) {
        return invalid_state("import already started or processed", None);
    }
    // A card's upload is a new import of bytes already brought in: Strava and
    // Apple Health each read the whole export again and change nothing twice.
    if !matches!(
        source_hint(&metadata).as_deref(),
        Some(STRAVA_SOURCE | APPLE_SOURCE)
    ) && !crate::bulk::requires_review(&metadata)
        && metadata
            .get("source_hash")
            .and_then(Value::as_str)
            .is_some_and(|hash| manifest_exists(&state.root, &SourceHash::new(hash.to_owned())))
    {
        return invalid_state("content already imported", None);
    }
    let override_source = data
        .get("override_source")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut changed = Map::new();
    let mut source_overridden = false;
    if override_source {
        if solstone_core_import::saved_start::saved_start_state(&metadata, timestamp)
            != solstone_core_import::saved_start::SavedStartState::Eligible
            || state
                .root
                .join("imports")
                .join(timestamp)
                .join("imported.json")
                .exists()
            || apple_card_already_ran(&state.root, timestamp, false)
        {
            return invalid_state("import already started or processed", None);
        }
        let projection = solstone_core_import::project_import_result(&state.root, timestamp);
        if projection.status != solstone_core_import::ProjectionStatus::Pending
            || projection.raw_publication.is_some()
        {
            return invalid_state("import already started or processed", None);
        }
        let requested_hint = clean_optional(data.get("source_hint"));
        if let Some(ref slug) = requested_hint {
            if !crate::imports::is_file_source_slug(slug) {
                return invalid_state("unknown or unsupported importer", None);
            }
            if state.route.is_some() && crate::imports::is_desktop_only_source(slug) {
                return crate::http::refusal(
                    StatusCode::BAD_REQUEST,
                    crate::http::error_body(
                        &solstone_core_convey_http::window_catalog::text(
                            solstone_core_convey_http::window_catalog::ENGLISH,
                            "journal.window.import.response.preview.embedded.body",
                        ),
                        ImportReasonCode::InvalidOperationForState.as_wire(),
                        solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL.to_owned(),
                        Some(ImportErrorKind::PlanFailed),
                    ),
                    "journal.window.import.response.preview.embedded.body",
                );
            }
            if slug == "evernote"
                && let Some(sentence) = evernote_upload_refusal(
                    &json!({"source_hint": "evernote"}),
                    metadata.get("file_size").and_then(Value::as_u64),
                )
            {
                return failure(
                    ImportReasonCode::EvernoteExportTooBig,
                    "journal.window.import.response.error.this.export.is.over.gb.in",
                    sentence,
                    None,
                );
            }
        }
        let next_is_bulk = crate::bulk::supported(requested_hint.as_deref());
        if !matches!(
            requested_hint.as_deref(),
            Some(STRAVA_SOURCE | APPLE_SOURCE)
        ) && !next_is_bulk
            && metadata
                .get("source_hash")
                .and_then(Value::as_str)
                .is_some_and(|hash| manifest_exists(&state.root, &SourceHash::new(hash.to_owned())))
        {
            return invalid_state("content already imported", None);
        }
        let next_value = requested_hint.clone().map_or(Value::Null, Value::String);
        if metadata.get("source_hint") != Some(&next_value) {
            metadata.insert("source_hint".to_owned(), next_value.clone());
            metadata.insert("source_inference".to_owned(), json!("owner_override"));
            if let Some(ref slug) = requested_hint {
                metadata.insert("detected_source".to_owned(), json!(slug));
            }
            for stale in [
                "preview",
                "bulk_selection",
                "bulk_keep_original",
                "bulk_check_error",
                "notebook",
                solstone_core_import::BODY_FACET_METADATA,
            ] {
                metadata.remove(stale);
            }
            if next_is_bulk {
                metadata.insert("confirmation_required".to_owned(), json!(true));
            } else {
                metadata.remove("confirmation_required");
            }
            changed.insert("source_hint".to_owned(), next_value);
            source_overridden = true;
        }
    } else if crate::bulk::requires_review(&metadata)
        && let Some(hint) = data.get("source_hint")
        && Some(hint) != metadata.get("source_hint")
    {
        return invalid_state("choose a new export to change its source", None);
    }
    if let Some(choice) = data.get("bulk_keep_original") {
        if !crate::bulk::requires_review(&metadata)
            || source_hint(&metadata)
                .is_some_and(|source| solstone_core_import::originals::always_discards(&source))
            || !choice.is_boolean()
        {
            return invalid_state("invalid originals choice", None);
        }
        if metadata.get("bulk_keep_original") != Some(choice) {
            metadata.insert("bulk_keep_original".into(), choice.clone());
            changed.insert("bulk_keep_original".into(), choice.clone());
        }
    }
    if let Some(selection) = data.get("bulk_selection") {
        if !crate::bulk::requires_review(&metadata)
            || solstone_core_import::size::bulk_selection(selection).is_none()
        {
            return invalid_state("invalid bulk import selection", None);
        }
        if metadata.get("bulk_selection") != Some(selection) {
            metadata.insert("bulk_selection".into(), selection.clone());
            changed.insert("bulk_selection".into(), selection.clone());
        }
    }
    for key in [
        "setting",
        "original_filename",
        "mime_type",
        "source_hint",
        "observer_handle",
        "imported_via",
        "client",
    ] {
        if !data.get(key).is_some() {
            continue;
        }
        let value = if matches!(key, "setting" | "source_hint" | "observer_handle") {
            clean_optional(data.get(key)).map_or(Value::Null, Value::String)
        } else if key == "client" {
            client_bag(data.get(key))
        } else {
            data.get(key).cloned().unwrap()
        };
        if metadata.get(key) != Some(&value) {
            metadata.insert(key.to_owned(), value.clone());
            changed.insert(key.to_owned(), value);
        }
    }
    // A named source ends the wait for one, however it was sent.
    if changed.contains_key("source_hint")
        && metadata.get("source_hint").is_some_and(Value::is_string)
        && !crate::bulk::requires_review(&metadata)
    {
        metadata.remove("confirmation_required");
    }
    // The notebook name the owner confirmed for this Evernote export. An empty
    // name keeps the name the file proposed, decided when the import runs.
    if let Some(value) = data.get("notebook")
        && source_hint(&metadata).as_deref() == Some("evernote")
    {
        let text = value.as_str().unwrap_or("").trim().to_owned();
        let stored = if text.is_empty() {
            Value::Null
        } else {
            Value::String(text)
        };
        if metadata.get("notebook") != Some(&stored) {
            if stored.is_null() {
                metadata.remove("notebook");
            } else {
                metadata.insert("notebook".to_owned(), stored.clone());
            }
            changed.insert("notebook".to_owned(), stored);
        }
    }
    // The facet the Strava card chose for this import alone. It is the
    // import's own: the remembered default is never changed here.
    if let Some(value) = data.get(solstone_core_import::BODY_FACET_METADATA) {
        if !matches!(
            source_hint(&metadata).as_deref(),
            Some(STRAVA_SOURCE | APPLE_SOURCE)
        ) {
            return invalid_state(
                "only a Strava or Apple Health import takes a facet here",
                None,
            );
        }
        if !crate::body_facet::valid_import_facet(value) {
            return invalid_state("that isn't a facet choice", None);
        }
        let key = solstone_core_import::BODY_FACET_METADATA;
        let current = metadata.get(key).cloned().unwrap_or(Value::Null);
        if current != *value {
            if value.is_null() {
                metadata.remove(key);
            } else {
                metadata.insert(key.to_owned(), value.clone());
            }
            changed.insert(key.to_owned(), value.clone());
        }
    }
    if crate::bulk::requires_review(&metadata) && !changed.is_empty() && !source_overridden {
        // The bytes still match. Reuse their immutable snapshot on the next preview.
        if let Some(record) = metadata.get_mut("preview").and_then(Value::as_object_mut) {
            record.remove("token");
        }
        metadata.remove("bulk_check_error");
    }
    if !changed.is_empty()
        && let Err(error) = write_import_metadata(&state.root, timestamp, &metadata)
    {
        return metadata_failed(format!("Failed to update metadata: {error}"));
    }
    let needs_bulk_check = source_overridden && crate::bulk::requires_review(&metadata);
    let requires_review = crate::bulk::requires_review(&metadata);
    let current_hint = metadata.get("source_hint").cloned().unwrap_or(Value::Null);
    drop(_guard);
    if needs_bulk_check {
        crate::bulk::begin_check(state.clone(), timestamp.to_owned());
    }
    let mut response = json!({
        "status": "ok",
        "path": raw_path,
        "timestamp": timestamp,
        "updated": changed,
    });
    if override_source {
        response["source_hint"] = current_hint;
        response["requires_review"] = json!(requires_review);
    }
    json_response(StatusCode::OK, response)
}

fn relocation_error(error: ImportError, old_timestamp: &str, timestamp: &str) -> Response {
    match error {
        ImportError::SourceMissing { .. } => {
            import_not_found(&format!("Import directory not found for {old_timestamp}"))
        }
        ImportError::DestinationExists { .. } => failure(
            ImportReasonCode::ImportConflict,
            "journal.window.import.response.error.that.import.couldn.t.be.started",
            format!("Import already exists for timestamp {timestamp}"),
            None,
        ),
        error => metadata_failed(format!("Failed to rename import directory: {error}")),
    }
}

fn queue_error() -> Response {
    failure(
        ImportReasonCode::ImportQueueUnreachable,
        "journal.window.import.response.error.your.journal.s.background.service.isn",
        "your journal's background service isn't running. start it, then try again.",
        None,
    )
}

pub(crate) fn command(
    path: &str,
    timestamp: &str,
    metadata: &ImportMetadata,
    force: bool,
) -> Vec<String> {
    if crate::audio_archive::selected(metadata) {
        return crate::audio_archive::command(path, metadata);
    }
    // This request path is an intentionally unvalidated trust boundary: iOS echoes metadata.file_path.
    let mut cmd = vec![
        "solstone".to_owned(),
        "journal".to_owned(),
        "importer".to_owned(),
        path.to_owned(),
    ];
    let method = metadata
        .get("timestamp_detection_method")
        .and_then(Value::as_str);
    if metadata.contains_key("owner_timestamp") {
        cmd.push(timestamp.to_owned());
    } else if method == Some("deterministic") {
        cmd.extend([
            "--auto".to_owned(),
            "--preview-stamp".to_owned(),
            timestamp.to_owned(),
        ]);
        // A provider capture date was observed on the phone. The native planner cannot
        // rediscover it from the staged image bytes. The image importer still applies its
        // normal EXIF / client-date precedence using the retained metadata.
        if metadata.get("source").and_then(Value::as_str) == Some(SavedSource::Image.as_wire())
            && metadata
                .get("captured_at")
                .and_then(Value::as_str)
                .is_some()
            && let Some(source_stamp) = recorded_timestamp(metadata, "source_timestamp")
        {
            cmd.extend(["--fallback-timestamp".to_owned(), source_stamp]);
        }
    } else if matches!(
        method,
        Some("document_dates" | "upload_fallback" | "path_fallback")
    ) {
        cmd.extend([
            "--fallback-timestamp".to_owned(),
            timestamp.to_owned(),
            "--preview-stamp".to_owned(),
            timestamp.to_owned(),
        ]);
    } else {
        cmd.push(timestamp.to_owned());
    }
    if let Some(setting) = metadata
        .get("setting")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        cmd.extend(["--setting".to_owned(), setting.to_owned()]);
    }
    if let Some(selection) = metadata.get("bulk_selection") {
        cmd.extend(["--bulk-selection".to_owned(), selection.to_string()]);
    }
    if let Some(source_hint) = source_hint(metadata) {
        cmd.extend(["--source".to_owned(), source_hint]);
    }
    cmd.extend(crate::body_facet::command_arguments(
        metadata.get(solstone_core_import::BODY_FACET_METADATA),
    ));
    if force {
        cmd.push("--force".to_owned());
    }
    if let Some(digest) = metadata
        .get("preview")
        .and_then(|value| value.get("digest"))
        .and_then(Value::as_str)
    {
        cmd.extend(["--snapshot-digest".to_owned(), digest.to_owned()]);
        if let Some(token) = metadata["preview"]["token"].as_str() {
            cmd.extend(["--preview-token".to_owned(), token.to_owned()]);
        }
        // What the card showed the owner would move: the run moves no more.
        if metadata.contains_key(solstone_core_import::BODY_FACET_METADATA) {
            let shown = metadata["preview"]["size"]["listed_moves"]["count"]
                .as_u64()
                .unwrap_or(0);
            cmd.extend(["--listed-moves-shown".to_owned(), shown.to_string()]);
        }
    }
    cmd
}

pub(crate) type SendSeam = std::sync::Arc<
    std::sync::Mutex<Box<dyn FnMut(&Path, &str, &[String]) -> Result<(), BusError> + Send>>,
>;
pub(crate) type WriteSeam = std::sync::Arc<
    std::sync::Mutex<
        Box<dyn FnMut(&Path, &str, &ImportMetadata) -> Result<PathBuf, ImportError> + Send>,
    >,
>;
pub(crate) type ProduceSeam = std::sync::Arc<
    std::sync::Mutex<
        Box<
            dyn FnMut(PathBuf, PathBuf, String, solstone_core_import::RegistrySource, bool, u64)
                + Send,
        >,
    >,
>;
pub(crate) type FollowSeam = std::sync::Arc<std::sync::Mutex<Box<dyn FnMut(&str, &str) + Send>>>;
pub(crate) type ConsumeSeam = std::sync::Arc<
    std::sync::Mutex<Box<dyn FnMut(&Path, &str, bool) -> Result<(), ImportError> + Send>>,
>;

#[derive(Clone, Default)]
pub(crate) struct StartSeams {
    pub send: Option<SendSeam>,
    pub write: Option<WriteSeam>,
    pub produce: Option<ProduceSeam>,
    pub follow: Option<FollowSeam>,
    pub task_id_hook: Option<std::sync::Arc<TaskIdHook>>,
    pub consume: Option<ConsumeSeam>,
}

impl StartSeams {
    pub const fn production() -> Self {
        Self {
            send: None,
            write: None,
            produce: None,
            follow: None,
            task_id_hook: None,
            consume: None,
        }
    }
}

#[cfg(test)]
pub(crate) async fn run_start(
    root: &Path,
    data: Value,
    plan: crate::preview::PreviewPlan<'_>,
    seams: StartSeams,
) -> Response {
    run_start_localized(
        solstone_core_convey_http::window_catalog::ENGLISH,
        root,
        data,
        plan,
        seams,
    )
    .await
}

fn bulk_confirmation_required(locale: &str, root: &Path, data: &Value) -> Option<Response> {
    if data.get("preview_token").and_then(Value::as_str).is_some() {
        return None;
    }
    let id = resolve_import_id(root, data)?;
    let metadata = read_import_metadata(root, &id).ok()?;
    if !crate::bulk::requires_review(&metadata)
        || solstone_core_import::saved_start::saved_start_state(&metadata, &id)
            != solstone_core_import::saved_start::SavedStartState::Eligible
    {
        return None;
    }
    Some(ready_to_review(locale, &id))
}

fn ready_to_review(locale: &str, id: &str) -> Response {
    json_response(
        StatusCode::CONFLICT,
        json!({
            "reason_code":"import_preview_required","kind":"confirmation_required","import_id":id,
            "error":solstone_core_convey_http::window_catalog::text(locale,"journal.window.import.ox.status.ready.to.review"),
        }),
    )
}

/// Answers a start for a file only its owner can call a document. The caller holds the
/// import's lock.
async fn document_choice_required(
    locale: &str,
    root: &Path,
    id: Option<&str>,
    data: &Value,
) -> Option<Response> {
    if data.get("preview_token").and_then(Value::as_str).is_some() {
        return None;
    }
    let id = id?.to_owned();
    let journal = root.to_path_buf();
    let (id, mut metadata) = tokio::task::spawn_blocking(move || {
        let metadata = read_import_metadata(&journal, &id).ok()?;
        (solstone_core_import::saved_start::saved_start_state(&metadata, &id)
            == solstone_core_import::saved_start::SavedStartState::Eligible
            && awaits_document_choice(&metadata))
        .then_some((id, metadata))
    })
    .await
    .ok()??;
    // A copy saved by an earlier version isn't listed as waiting yet. Written here, not in
    // the task above, so it can't outlive the caller's lock.
    if metadata.get("confirmation_required") != Some(&json!(true)) {
        metadata.insert("confirmation_required".to_owned(), json!(true));
        if let Err(error) = write_import_metadata(root, &id, &metadata) {
            log::warn!("import {id} waits for its owner but couldn't be listed: {error}");
        }
    }
    Some(ready_to_review(locale, &id))
}

async fn run_start_localized(
    locale: &str,
    root: &Path,
    data: Value,
    plan: crate::preview::PreviewPlan<'_>,
    seams: StartSeams,
) -> Response {
    let embedded = match &plan {
        crate::preview::PreviewPlan::Embedded(slot) => Some(Arc::clone(slot)),
        _ => None,
    };
    let resolved_id = resolve_import_id(root, &data);
    let guard = if let Some(id) = resolved_id.as_deref() {
        Some(crate::start_lock::acquire(root, id).await)
    } else {
        None
    };

    let first_only = match data.get("first_start_only") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return invalid_state("invalid first start permission", None),
    };
    if first_only {
        let eligible = resolved_id.as_deref().is_some_and(|id| {
            !embedded.as_ref().is_some_and(|slot| slot.retains(id))
                && read_import_metadata(root, id).is_ok_and(|metadata| {
                    solstone_core_import::saved_start::saved_start_state(&metadata, id)
                        == solstone_core_import::saved_start::SavedStartState::Eligible
                })
        });
        if !eligible || data.get("force").and_then(Value::as_bool) == Some(true) {
            return invalid_state("saved import first start is not available", None);
        }
    }

    let force = data.get("force").and_then(Value::as_bool).unwrap_or(false);
    if let Some(id) = resolved_id.as_deref()
        && embedded.as_ref().is_some_and(|slot| slot.retains(id))
    {
        return replay_body(root, id);
    }
    // An Apple Health import whose importer has already said why it stopped is
    // never started again, even while its queued task still reads as running.
    if let Some(id) = resolved_id.as_deref()
        && apple_card_already_ran(root, id, true)
    {
        return already_ran();
    }
    if !force && let Some(id) = resolved_id.as_deref() {
        if let Ok(metadata) = read_import_metadata(root, id) {
            match crate::audio_archive::completed_run(root, &data, &metadata) {
                Ok(Some(run_id)) => return replay_body(root, &run_id),
                Ok(None) => (),
                Err(error) => {
                    return crate::preview::preview_error_response(
                        StatusCode::BAD_REQUEST,
                        "import_preview_failed",
                        &error,
                    );
                }
            }
        }
        let projection = solstone_core_import::project_import_result(root, id);
        let should_replay = match projection.status {
            solstone_core_import::ProjectionStatus::Running
            | solstone_core_import::ProjectionStatus::Success => true,
            solstone_core_import::ProjectionStatus::Unconfirmed => projection
                .raw_publication
                .as_ref()
                .and_then(|pub_val| {
                    serde_json::from_value::<solstone_core_import::PublicationRecord>(
                        pub_val.clone(),
                    )
                    .ok()
                })
                .is_some_and(|rec| rec.status == solstone_core_import::PublicationStatus::Success),
            _ => false,
        };
        if should_replay {
            return replay_body(root, id);
        }
    }
    // Any other Apple Health import that has run is never started again: a new
    // start is a new import from the card.
    if let Some(id) = resolved_id.as_deref()
        && apple_card_already_ran(root, id, false)
    {
        return already_ran();
    }
    if let Some(response) = bulk_confirmation_required(locale, root, &data) {
        return response;
    }
    if let Some(response) =
        document_choice_required(locale, root, resolved_id.as_deref(), &data).await
    {
        return response;
    }
    // An unattended sender can stage this export. Only an owner who saw
    // this staged file's preview can start it.
    if let Some(id) = resolved_id.as_deref()
        && let Ok(metadata) = read_import_metadata(root, id)
        && is_apple_card(&metadata)
        && !apple_preview_confirmed(&data, &metadata)
    {
        return json_response(
            StatusCode::CONFLICT,
            json!({
                "reason_code":"import_preview_required", "kind":ImportErrorKind::BodyConfirmationRequired.as_wire(), "import_id":id,
                "error":solstone_core_convey_http::window_catalog::text(locale,"journal.window.import.handoff.health.expiry")
            }),
        );
    }
    // An Apple Health import that no longer fits isn't started: the page may
    // have previewed it when there was room.
    if let Some(id) = resolved_id.as_deref()
        && let Some(words) = crate::apple_card::refuse_start_for_space(root, id, locale)
    {
        return json_response(
            StatusCode::CONFLICT,
            json!({"error": words, "reason_code": "body_space"}),
        );
    }

    let (validated, pending_preview) = match &embedded {
        Some(slot) => {
            match crate::preview::prepare_embedded_start(root, data, Arc::clone(slot)).await {
                Ok(prepared) => prepared,
                Err(err) => {
                    return crate::preview::preview_error_response(
                        ImportReasonCode::ImportPreviewRequired.status(),
                        ImportReasonCode::ImportPreviewRequired.as_wire(),
                        &err,
                    );
                }
            }
        }
        None => match crate::preview::validate_start(root, data, plan).await {
            Ok(data) => (data, None),
            Err(err) => {
                return crate::preview::preview_error_response(
                    ImportReasonCode::ImportPreviewRequired.status(),
                    ImportReasonCode::ImportPreviewRequired.as_wire(),
                    &err,
                );
            }
        },
    };

    let Some(import_id) = resolved_id.as_deref() else {
        return invalid_state("saved import first start is not available", None);
    };
    // A saved first Start cannot be replayed after consumption. Only
    // consume it if we can follow the queued job through to its exit.
    let watch = if embedded.is_some() || seams.send.is_some() {
        None
    } else {
        let watch = TaskWatch::subscribe(root).await;
        if watch.is_none()
            && read_import_metadata(root, import_id).is_ok_and(|metadata| {
                detect_inprocess_source(&metadata, &text_value(&validated, "path")).is_none()
            })
        {
            return queue_error();
        }
        watch
    };

    let consumed = if let Some(consume) = &seams.consume {
        (*consume.lock().unwrap())(root, import_id, first_only)
    } else {
        solstone_core_import::saved_start::consume_saved_start(root, import_id, first_only)
    };
    if let Err(error) = consumed {
        if matches!(error, ImportError::InvalidAttemptState { .. }) {
            return invalid_state("saved import first start is not available", None);
        }
        return metadata_failed(error.to_string());
    }

    let root_path = root.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let _guard = guard;
        let watch = RefCell::new(watch);
        let root = &root_path;
        let data = &validated;
        let hook = seams.task_id_hook.clone();
        start_with(
            root,
            data,
            |r, task_id, cmd| {
                if let Some(send_fn) = seams.send.as_ref() {
                    let mut lock = send_fn.lock().unwrap();
                    (*lock)(r, task_id, cmd)
                } else {
                    match watch.borrow().as_ref() {
                        Some(w) => w.request(task_id, cmd),
                        None => Err(BusError::Unavailable),
                    }
                }
            },
            |r, timestamp, meta| {
                if let Some(write_fn) = seams.write.as_ref() {
                    let mut lock = write_fn.lock().unwrap();
                    (*lock)(r, timestamp, meta)
                } else {
                    write_import_metadata(r, timestamp, meta)
                }
            },
            |r, source, timestamp, source_type, force, generation| {
                if let Some(produce_fn) = seams.produce.as_ref() {
                    let mut lock = produce_fn.lock().unwrap();
                    (*lock)(r, source, timestamp, source_type, force, generation)
                } else {
                    spawn_inprocess_import(r, source, timestamp, source_type, force, generation)
                }
            },
            |task_id, timestamp| {
                if let Some(follow_fn) = seams.follow.as_ref() {
                    let mut lock = follow_fn.lock().unwrap();
                    (*lock)(task_id, timestamp)
                } else if let Some(w) = watch.borrow_mut().take() {
                    settle_on_exit(w, root.to_path_buf(), task_id, timestamp);
                }
            },
            Some(StartDispatch {
                task_id_hook: hook,
                embedded,
                pending_preview,
            }),
        )
    })
    .await
    .unwrap_or_else(|error| metadata_failed(format!("could not start the import: {error}")))
}

pub(crate) async fn start(
    State(state): State<AppState>,
    selected_locale: Option<axum::Extension<solstone_core_convey_http::coalesce::ResponseLocale>>,
    Json(data): Json<Value>,
) -> Response {
    let locale = selected_locale.map_or(
        solstone_core_convey_http::window_catalog::ENGLISH,
        |axum::Extension(locale)| locale.0,
    );
    if let Some(response) = bulk_confirmation_required(locale, &state.root, &data) {
        return response;
    }
    if let Some(slot) = state.route.clone() {
        return run_start_localized(
            locale,
            &state.root,
            data,
            crate::preview::PreviewPlan::Embedded(slot),
            StartSeams::production(),
        )
        .await;
    }
    let program = match crate::preview::planner() {
        Ok(program) => program,
        Err(err) => {
            return crate::preview::preview_error_response(
                ImportReasonCode::ImportPreviewRequired.status(),
                ImportReasonCode::ImportPreviewRequired.as_wire(),
                &err,
            );
        }
    };
    run_start_localized(
        locale,
        &state.root,
        data,
        crate::preview::PreviewPlan::Program(&program),
        StartSeams::production(),
    )
    .await
}

/// When the queued importer exits, settle a record it left running, then tell the page how it
/// ended. Without the settle the owner sees "running" for the full wall-clock bound after an
/// importer that failed at once. Without the event a queued import, which sends no live events
/// of its own, reads "preparing…" until the stall timer and "processing…" on its detail page
/// until a reload, however quickly it finished. The wait has no bound: an import can queue
/// behind another and then run for hours itself.
fn settle_on_exit(watch: TaskWatch, root: PathBuf, task_id: &str, timestamp: &str) {
    let task_id = task_id.to_owned();
    let timestamp = timestamp.to_owned();
    let apple =
        read_import_metadata(&root, &timestamp).is_ok_and(|metadata| is_apple_card(&metadata));
    tokio::spawn(async move {
        let Some(exit_code) = watch.exit_code(&task_id).await else {
            return;
        };
        let _ = tokio::task::spawn_blocking(move || {
            if !read_import_metadata(&root, &timestamp).is_ok_and(|m| {
                solstone_core_import::metadata::task_matches(&m, &task_id, &timestamp)
            }) {
                return;
            }
            settle_watched_exit(&root, &timestamp, exit_code, apple, Some(&task_id));
            if !read_import_metadata(&root, &timestamp).is_ok_and(|m| {
                solstone_core_import::metadata::task_matches(&m, &task_id, &timestamp)
            }) {
                return;
            }
            announce_exit(&root, &timestamp, None);
        })
        .await;
    });
}

pub(crate) enum ExitEvent {
    Completed(Box<solstone_core_import::ImporterCompleted>),
    Error(solstone_core_import::ImporterError),
}

/// Send the terminal event an exited queued import is owed, whether the importer recorded its
/// own outcome or the settle recorded one for it.
/// Settle a start's import once its importer has exited.
#[cfg(test)]
fn settle_exit_record(root: &Path, timestamp: &str, exit_code: i32, apple: bool) {
    settle_watched_exit(root, timestamp, exit_code, apple, None)
}

fn settle_watched_exit(
    root: &Path,
    timestamp: &str,
    exit_code: i32,
    apple: bool,
    task: Option<&str>,
) {
    if apple {
        // An Apple Health import a live run holds (a command-line run that
        // bound it while this one waited) isn't this exit's to settle.
        if solstone_core_import::metadata::attempt_holder(root, timestamp)
            == solstone_core_import::metadata::AttemptHolder::Held
        {
            return;
        }
        // Nor is one whose attempt has already ended: this start never admitted
        // on it (admission would have taken its task id), so that attempt is
        // another run's, finished meanwhile. The record reads as that run left it.
        if let Ok(metadata) = read_import_metadata(root, timestamp)
            && let solstone_core_import::metadata::AttemptRead::Present(facts) =
                solstone_core_import::metadata::read_attempt_facts(&metadata)
            && facts.state != solstone_core_import::metadata::AttemptState::Running
        {
            // Keep a completed importer's begun reference for its terminal event.
            // Only clear the still-queued start, under the metadata lock.
            if let Some(queued) = metadata.get("task_id").and_then(Value::as_str)
                && !queued.starts_with("begun:")
                && task.is_none_or(|task| task == queued)
            {
                let _ = exchange_task_id(
                    root,
                    timestamp,
                    &TaskIdOp::Restore {
                        recorded_id: queued.to_owned(),
                        previous: Some(timestamp.to_owned()),
                    },
                    None,
                );
            }
            return;
        }
    }
    let _ = solstone_core_import::metadata::settle_task(
        root,
        timestamp,
        exit_code,
        u64::try_from(now_ms()).unwrap_or_default(),
        task,
    );
}

fn announce_exit(root: &Path, timestamp: &str, fallback_generation: Option<u64>) {
    discard_terminal_strava_download(root, timestamp);
    let emitter = solstone_core_import::EventEmitter::new(root, None);
    match exit_event_for(root, timestamp) {
        Some(ExitEvent::Completed(value)) => {
            solstone_core_import::emit_importer_completed(&emitter, &value);
        }
        Some(ExitEvent::Error(mut value)) => {
            if value.generation.is_none()
                && let Some(generation) = fallback_generation
            {
                value.generation = Some(generation);
                if value.attempt_id.is_none() {
                    value.attempt_id = Some(format!("{timestamp}:{generation}"));
                }
            }
            solstone_core_import::emit_importer_error(&emitter, &value);
        }
        None => {}
    }
}

/// The event an import's exit sends, from its record as it stands.
pub(crate) fn exit_event_for(root: &Path, timestamp: &str) -> Option<ExitEvent> {
    let projection = solstone_core_import::project_import_result(root, timestamp);
    // An Apple Health import ends as its row reads: finished in full, or with
    // its own words for anything else, never a bare "import failed".
    let apple = crate::body_state::apple_imports(root);
    match crate::body_state::apple_row(root, timestamp, &apple) {
        // A partly saved import finished: what it saved is there, and its row
        // says what didn't, so the page isn't told it failed.
        Some(("partly_saved", _)) => Some(completed_event(timestamp, &projection)),
        Some((state, words)) if state != "saved" => {
            // Keep `status: None` so the workspace renders Apple Health's body-state label
            // from `stage` rather than taking the generic unconfirmed/unavailable branch.
            Some(ExitEvent::Error(solstone_core_import::ImporterError {
                import_id: timestamp.to_owned(),
                status: None,
                stage: state.to_owned(),
                error: words,
                duration_ms: projection.duration_ms.unwrap_or_default(),
                partial_outputs: vec![],
                generation: projection.generation,
                attempt_id: projection.attempt_id.clone(),
            }))
        }
        _ => exit_event(timestamp, &projection),
    }
}

/// The page answers any terminal event with a read of the durable record, so the event names
/// the import and its attempt and carries the record's own counts; it does not re-derive them.
/// A record that still reads running or pending is owed nothing yet, and an older one with
/// no status has no end to tell of.
fn exit_event(
    import_id: &str,
    projection: &solstone_core_import::ImportProjection,
) -> Option<ExitEvent> {
    use solstone_core_import::{ImporterErrorStatus, ProjectionStatus};
    let duration_ms = projection.duration_ms.unwrap_or_default();
    let (status, default_error) = match projection.status {
        ProjectionStatus::Running
        | ProjectionStatus::Pending
        | ProjectionStatus::OutcomeUnrecorded => return None,
        ProjectionStatus::Success => return Some(completed_event(import_id, projection)),
        ProjectionStatus::Failed => (
            ImporterErrorStatus::Failed,
            solstone_core_import::IMPORT_FAILED_REASON,
        ),
        ProjectionStatus::Unconfirmed => (
            ImporterErrorStatus::Unconfirmed,
            solstone_core_import::IMPORT_UNCONFIRMED_REASON,
        ),
        ProjectionStatus::Unavailable => (
            ImporterErrorStatus::Unavailable,
            "import status unavailable",
        ),
    };
    Some(ExitEvent::Error(solstone_core_import::ImporterError {
        import_id: import_id.to_owned(),
        status: Some(status),
        stage: projection.error_stage.clone().unwrap_or_default(),
        error: projection
            .error
            .clone()
            .unwrap_or_else(|| default_error.to_owned()),
        duration_ms,
        partial_outputs: vec![],
        generation: projection.generation,
        attempt_id: projection.attempt_id.clone(),
    }))
}

/// The event for an import that finished, whatever its row reads beside it.
fn completed_event(
    import_id: &str,
    projection: &solstone_core_import::ImportProjection,
) -> ExitEvent {
    let duration_ms = projection.duration_ms.unwrap_or_default();
    ExitEvent::Completed(Box::new(solstone_core_import::ImporterCompleted {
        import_id: import_id.to_owned(),
        stage: "complete".to_owned(),
        duration_ms,
        total_files_created: projection.total_files_created.unwrap_or_default(),
        output_files: vec![],
        metadata_file: String::new(),
        stages_run: vec![],
        segments: vec![],
        stream: String::new(),
        source_type: Some(projection.source_type.clone()),
        source_display: Some(projection.source_display.clone()),
        entries_written: projection.entries_written.unwrap_or_default(),
        entities_seeded: projection.entities_seeded.unwrap_or_default(),
        date_range: projection.date_range.clone(),
        generation: projection.generation,
        attempt_id: projection.attempt_id.clone(),
        errors: vec![],
    }))
}

fn replay_body(root: &Path, id: &str) -> Response {
    let projection = solstone_core_import::project_import_result(root, id);
    let effective_task_id = projection
        .task_id
        .as_deref()
        .filter(|task_id| !task_id.is_empty())
        .unwrap_or(id);
    let mut body = if let Some(attempt) = &projection.attempt {
        inprocess_start_response(
            effective_task_id,
            id,
            attempt.generation,
            &attempt.attempt_id,
        )
    } else {
        queued_start_response(effective_task_id, id)
    };
    body["replay"] = json!(true);
    json_response(StatusCode::OK, body)
}

struct StartDispatch {
    task_id_hook: Option<std::sync::Arc<TaskIdHook>>,
    embedded: Option<Arc<crate::ImportRouteSlot>>,
    pending_preview: Option<crate::preview::PendingPreview>,
}

/// Owner-date effect planned before any rename or metadata write.
struct OwnerDatePlan {
    relocate: bool,
    /// File-path write, recorded before `owner_timestamp` is added.
    relocated: Option<ImportMetadata>,
    owner_write: bool,
    record_id: String,
    command_path: String,
    metadata: ImportMetadata,
}

fn plan_owner_date(
    root: &Path,
    data: &Value,
    path: &str,
    timestamp: &str,
    original_timestamp: &str,
    mut metadata: ImportMetadata,
) -> Result<OwnerDatePlan, Box<Response>> {
    let file_path = Path::new(path);
    let is_local_path =
        solstone_core_import::saved_start::owned_import_source_relative(root, file_path).is_none();
    let mut command_path = path.to_owned();
    let owner_choice = owner_timestamp_choice(data, &metadata);
    let mut record_id = original_timestamp.to_owned();
    let relocate = owner_choice.is_some()
        && original_timestamp != timestamp
        && !root
            .join("imports")
            .join(timestamp)
            .try_exists()
            .unwrap_or(true);
    let mut relocated = None;
    if relocate {
        if let Err(error) = contained_import_file(root, timestamp, "import.json") {
            return Err(Box::new(metadata_failed(error.to_string())));
        }
        let filename = file_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if !is_local_path {
            command_path = match contained_import_file(root, timestamp, filename) {
                Ok(planned) => planned.display().to_string(),
                Err(error) => return Err(Box::new(metadata_failed(error.to_string()))),
            };
        }
        metadata.insert("file_path".to_owned(), json!(command_path));
        metadata.insert("source_timestamp".to_owned(), json!(timestamp));
        record_id = timestamp.to_owned();
        metadata.insert("import_id".to_owned(), json!(record_id.as_str()));
        metadata.insert("user_timestamp".to_owned(), json!(record_id.as_str()));
        relocated = Some(metadata.clone());
    }
    let owner_write = owner_choice.is_some();
    if let Some(owner) = owner_choice {
        metadata.insert("owner_timestamp".to_owned(), json!(owner));
        metadata.insert("source_timestamp".to_owned(), json!(timestamp));
    }
    if let Some(relative) = data.get("_preview_source").and_then(Value::as_str) {
        command_path = match contained_import_file(root, &record_id, relative) {
            Ok(planned) => planned.display().to_string(),
            Err(error) => return Err(Box::new(metadata_failed(error.to_string()))),
        };
    }
    Ok(OwnerDatePlan {
        relocate,
        relocated,
        owner_write,
        record_id,
        command_path,
        metadata,
    })
}

fn capture_originals_choice(root: &Path, plan: &OwnerDatePlan) -> Result<(), Box<Response>> {
    if !solstone_core_import::originals::is_new_import(&plan.metadata) {
        return Ok(());
    }
    let name = source_hint(&plan.metadata).or_else(|| {
        plan.metadata
            .get("source")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if let Some(name) = name {
        solstone_core_import::originals::capture_choice(root, &plan.record_id, &name)
            .map_err(|error| Box::new(metadata_failed(error)))?;
    }
    Ok(())
}

fn apply_owner_date<W>(
    root: &Path,
    plan: &OwnerDatePlan,
    original_timestamp: &str,
    timestamp: &str,
    write: &mut W,
) -> Result<(), Box<Response>>
where
    W: FnMut(&Path, &str, &ImportMetadata) -> Result<PathBuf, ImportError>,
{
    if plan.relocate {
        if let Err(error) = relocate_import(root, original_timestamp, timestamp) {
            return Err(Box::new(relocation_error(
                error,
                original_timestamp,
                timestamp,
            )));
        }
        let relocated = plan
            .relocated
            .as_ref()
            .expect("a relocation records the file-path metadata");
        if let Err(error) = write(root, &plan.record_id, relocated) {
            return Err(Box::new(metadata_failed(format!(
                "Failed to update file path in metadata: {error}"
            ))));
        }
    }
    if plan.owner_write
        && let Err(error) = write(root, &plan.record_id, &plan.metadata)
    {
        return Err(Box::new(metadata_failed(error.to_string())));
    }
    Ok(())
}

/// A preview token names a record already on disk. No token means there is nothing to verify.
fn unverified_preview(
    root: &Path,
    data: &Value,
    command_path: &str,
    timestamp: &str,
    force: bool,
    metadata: &ImportMetadata,
) -> Option<Response> {
    let token = data.get("preview_token").and_then(Value::as_str)?;
    solstone_core_import::snapshot::verify_preview(
        root,
        Path::new(command_path),
        token,
        timestamp,
        force,
        metadata.get("setting").and_then(Value::as_str),
        source_hint(metadata).as_deref(),
    )
    .err()
    .map(|error| invalid_state(&error, None))
}

fn start_with<S, W, P, F>(
    root: &Path,
    data: &Value,
    mut send: S,
    mut write: W,
    mut produce: P,
    mut follow: F,
    dispatch: Option<StartDispatch>,
) -> Response
where
    S: FnMut(&Path, &str, &[String]) -> Result<(), BusError>,
    W: FnMut(&Path, &str, &ImportMetadata) -> Result<PathBuf, ImportError>,
    P: FnMut(PathBuf, PathBuf, String, solstone_core_import::RegistrySource, bool, u64),
    F: FnMut(&str, &str),
{
    let Some(path) = data
        .get("path")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    else {
        return missing("missing params");
    };
    let Some(timestamp) = data
        .get("timestamp")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    else {
        return missing("missing params");
    };
    let force = data.get("force").and_then(Value::as_bool).unwrap_or(false);
    let original_timestamp = match resolve_import_id(root, data) {
        Some(id) => id,
        None => return missing("missing params"),
    };
    if contained_import_file(root, &original_timestamp, "import.json").is_err() {
        return import_not_found(&format!(
            "Import metadata not found for {original_timestamp}"
        ));
    }
    let metadata = match read_import_metadata(root, &original_timestamp) {
        Ok(metadata) => metadata,
        Err(_) => {
            return import_not_found(&format!(
                "Import metadata not found for {original_timestamp}"
            ));
        }
    };
    // A card's upload is a new import of bytes already brought in: Strava and
    // Apple Health each read the whole export again and change nothing twice.
    if !matches!(
        source_hint(&metadata).as_deref(),
        Some(STRAVA_SOURCE | APPLE_SOURCE)
    ) && !crate::bulk::requires_review(&metadata)
        && metadata
            .get("source_hash")
            .and_then(Value::as_str)
            .is_some_and(|hash| manifest_exists(root, &SourceHash::new(hash.to_owned())))
    {
        return invalid_state(
            "content already imported; will not start",
            Some(ImportErrorKind::AlreadyImported),
        );
    }
    // A save of the same bytes replays the staged row, so a source that records no manifest
    // (generic text) would otherwise import a second time. Only `force` re-imports on purpose.
    match solstone_core_import::project_import_result(root, &original_timestamp).status {
        solstone_core_import::ProjectionStatus::Running => {
            return invalid_state("import already started or processed", None);
        }
        solstone_core_import::ProjectionStatus::Success if !force => {
            return invalid_state("content already imported; will not start", None);
        }
        _ => {}
    }
    let (task_id_hook, embedded, pending_preview) = match dispatch {
        Some(dispatch) => (
            dispatch.task_id_hook,
            dispatch.embedded,
            dispatch.pending_preview,
        ),
        None => (None, None, None),
    };
    let mut plan = match plan_owner_date(root, data, path, timestamp, &original_timestamp, metadata)
    {
        Ok(plan) => plan,
        Err(response) => return *response,
    };
    if let Some(slot) = embedded {
        let mut command_metadata = plan.metadata.clone();
        if let Some(pending) = pending_preview.as_ref() {
            command_metadata.insert("preview".to_owned(), pending.record.clone());
        }
        if crate::audio_archive::selected(&command_metadata)
            && let Err(error) = crate::audio_archive::resume_hint(root, &mut command_metadata)
        {
            return crate::preview::preview_error_response(
                StatusCode::BAD_REQUEST,
                "import_preview_failed",
                &error,
            );
        }
        let cmd = command(&plan.command_path, timestamp, &command_metadata, force);
        // Admit the planned command before relocating or writing the owner date.
        let captured = match slot.capture(cmd, crate::embedded_route::source_time(timestamp)) {
            Ok(captured) => captured,
            Err(error) => {
                return crate::preview::preview_error_response(
                    ImportReasonCode::ImportPreviewRequired.status(),
                    ImportReasonCode::ImportPreviewRequired.as_wire(),
                    &crate::preview::PreviewError::PlanFailed(error),
                );
            }
        };
        // Commit a deferred preview on the original id before any date write.
        if let Some(pending) = pending_preview {
            let record = pending.record.clone();
            if let Err(error) = crate::preview::commit_pending_preview(root, pending) {
                drop(captured);
                return crate::preview::preview_error_response(
                    ImportReasonCode::ImportPreviewRequired.status(),
                    ImportReasonCode::ImportPreviewRequired.as_wire(),
                    &error,
                );
            }
            plan.metadata.insert("preview".to_owned(), record.clone());
            if let Some(relocated) = plan.relocated.as_mut() {
                relocated.insert("preview".to_owned(), record);
            }
        }
        if let Err(response) =
            apply_owner_date(root, &plan, &original_timestamp, timestamp, &mut write)
        {
            drop(captured);
            return *response;
        }
        if let Some(response) = unverified_preview(
            root,
            data,
            &plan.command_path,
            timestamp,
            force,
            &plan.metadata,
        ) {
            drop(captured);
            return response;
        }
        if let Err(response) = capture_originals_choice(root, &plan) {
            return *response;
        }
        let task_id = now_ms().to_string();
        let settle_id = plan.record_id.clone();
        let slot_for_done = Arc::clone(&slot);
        slot.remember(&plan.record_id);
        if let Err(error) = slot.run_retained(captured, move |_result| {
            slot_for_done.forget(&settle_id);
        }) {
            slot.forget(&plan.record_id);
            return crate::preview::preview_error_response(
                ImportReasonCode::ImportPreviewRequired.status(),
                ImportReasonCode::ImportPreviewRequired.as_wire(),
                &crate::preview::PreviewError::PlanFailed(error),
            );
        }
        return json_response(
            StatusCode::OK,
            queued_start_response(&task_id, &plan.record_id),
        );
    }
    if let Err(response) = apply_owner_date(root, &plan, &original_timestamp, timestamp, &mut write)
    {
        return *response;
    }
    // A deferred preview exists only in memory. Verify it after it is written.
    if pending_preview.is_none()
        && let Some(response) = unverified_preview(
            root,
            data,
            &plan.command_path,
            timestamp,
            force,
            &plan.metadata,
        )
    {
        return response;
    }
    if let Err(response) = capture_originals_choice(root, &plan) {
        return *response;
    }
    let inprocess_source = detect_inprocess_source(&plan.metadata, &plan.command_path);
    let task_id = now_ms().to_string();
    if let Some(source) = inprocess_source {
        let started_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let source_hint_str = source_hint(&plan.metadata);
        let facts = match solstone_core_import::admit_running_attempt(
            root,
            &plan.record_id,
            started_at_ms,
            source_hint_str.as_deref(),
        ) {
            Ok(facts) => facts,
            Err(error) => {
                return metadata_failed(format!("Failed to record running attempt: {error}"));
            }
        };
        produce(
            root.to_path_buf(),
            PathBuf::from(&plan.command_path),
            plan.record_id.clone(),
            source,
            force,
            facts.generation,
        );
        return json_response(
            StatusCode::OK,
            inprocess_start_response(
                &task_id,
                &plan.record_id,
                facts.generation,
                &facts.attempt_id,
            ),
        );
    }

    let task_id =
        solstone_core_import::metadata::web_task_id(root, &plan.record_id, now_ms() as u64);
    let mut cmd = command(&plan.command_path, timestamp, &plan.metadata, force);
    cmd.extend(apple_card_arguments(data, &plan.metadata, &plan.record_id));
    let previous_task_id = plan
        .metadata
        .get("task_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(ToOwned::to_owned);

    let hook_ref = task_id_hook.as_deref();
    if let Err(error) = exchange_task_id(
        root,
        &plan.record_id,
        &TaskIdOp::Record {
            new_id: task_id.clone(),
        },
        hook_ref,
    ) {
        if matches!(error, ImportError::InvalidAttemptState { .. }) {
            return invalid_state("import already started or processed", None);
        }
        return metadata_failed(format!("Failed to record queued task: {error}"));
    }

    if send(root, &task_id, &cmd).is_err() {
        let _ = exchange_task_id(
            root,
            &plan.record_id,
            &TaskIdOp::Restore {
                recorded_id: task_id,
                previous: previous_task_id,
            },
            hook_ref,
        );
        return queue_error();
    }

    plan.metadata.insert("task_id".to_owned(), json!(task_id));
    let hinted = source_hint(&plan.metadata).map_or(Value::Null, Value::String);
    plan.metadata.insert("source_hint".to_owned(), hinted);
    let _ = write(root, &plan.record_id, &plan.metadata);
    follow(&task_id, &plan.record_id);
    json_response(
        StatusCode::OK,
        queued_start_response(&task_id, &plan.record_id),
    )
}

pub(crate) fn detect_inprocess_source(
    metadata: &ImportMetadata,
    command_path: &str,
) -> Option<solstone_core_import::RegistrySource> {
    let source_hint = source_hint(metadata);
    // An explicit non-image/non-document source_hint (for example an owner override
    // targeting `daylio`, `strava`, `old_blogs`, or `recording`) must never be
    // hijacked back into the in-process image or document shortcut.
    if let Some(hint) = source_hint.as_deref()
        && !matches!(hint, "image" | "document")
    {
        return None;
    }
    let source = clean_optional(metadata.get("source"));
    let extension = Path::new(command_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if source_hint.as_deref() == Some("image")
        || source.as_deref() == Some("image")
        || solstone_core_import_sources::image::is_image_extension(&extension)
    {
        Some(solstone_core_import::RegistrySource::Image)
    } else if source_hint.as_deref() == Some("document")
        || source.as_deref() == Some("document")
        || extension == "pdf"
        || extension == solstone_core_import_sources::attached_note::EXTENSION
        || solstone_core_doc_extract::is_unambiguous_document_extension(&extension)
    {
        Some(solstone_core_import::RegistrySource::Document)
    } else {
        None
    }
}

#[cfg(not(windows))]
fn pdf_worker_sibling() -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let parent = current
        .parent()
        .ok_or_else(|| "current executable has no parent".to_owned())?;
    let path = parent.join(format!("solstone-core-pdf{}", std::env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("missing sibling executable {}", path.display()))
    }
}

fn spawn_inprocess_import(
    root: PathBuf,
    source_path: PathBuf,
    import_id: String,
    source: solstone_core_import::RegistrySource,
    force: bool,
    generation: u64,
) {
    let (producer_root, producer_id) = (root.clone(), import_id.clone());
    run_to_end(root, import_id, generation, move || {
        run_inprocess_import(
            &producer_root,
            &source_path,
            &producer_id,
            source,
            force,
            generation,
        );
    });
}

/// Run an admitted in-process attempt on its own thread; the attempt ends with the thread. A
/// producer that recorded its end is left alone. One that panicked, or returned without
/// recording an end, is settled here for its own generation rather than reading running until
/// the web restarts or interfering with a superseding generation.
fn run_to_end(
    root: PathBuf,
    import_id: String,
    generation: u64,
    run: impl FnOnce() + Send + 'static,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
        let settled = solstone_core_import::settle_exited_generation(
            &root,
            &import_id,
            generation,
            i32::from(run.is_err()),
            u64::try_from(now_ms()).unwrap_or_default(),
        )
        .unwrap_or(false);
        if settled {
            announce_exit(&root, &import_id, Some(generation));
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn inprocess_producer_request<'a>(
    root: &'a Path,
    source_path: &'a Path,
    import_id: &'a str,
    source: solstone_core_import::RegistrySource,
    force: bool,
    generation: u64,
    owner_timestamp: Option<&'a str>,
    fallback_timestamp: Option<&'a str>,
) -> solstone_core_import_sources::NativeProducerRequest<'a> {
    solstone_core_import_sources::NativeProducerRequest {
        journal_root: root,
        source_path,
        import_id,
        source,
        revision: None,
        password: None,
        owner_timestamp,
        fallback_timestamp,
        force,
        expected_generation: Some(generation),
        heartbeat_interval: Some(Duration::from_secs(60)),
    }
}

fn expected_inprocess_preview_timestamp<'a>(
    metadata: &'a ImportMetadata,
    import_id: &'a str,
) -> &'a str {
    match metadata.get("owner_timestamp").and_then(Value::as_str) {
        Some(owner_ts) => owner_ts,
        None => {
            let planned = metadata
                .get("preview")
                .and_then(|value| value.get("options"))
                .and_then(|value| value.get("timestamp"))
                .and_then(Value::as_str);
            if planned == Some(import_id) {
                import_id
            } else {
                metadata
                    .get("source_timestamp")
                    .and_then(Value::as_str)
                    .unwrap_or(import_id)
            }
        }
    }
}

fn run_inprocess_import(
    root: &Path,
    source_path: &Path,
    import_id: &str,
    source: solstone_core_import::RegistrySource,
    force: bool,
    generation: u64,
) {
    let metadata = match read_import_metadata(root, import_id) {
        Ok(metadata) => metadata,
        Err(error) => {
            log::warn!("import {import_id}: {error}");
            announce_exit(root, import_id, Some(generation));
            return;
        }
    };
    let expected_preview_timestamp = expected_inprocess_preview_timestamp(&metadata, import_id);
    if let Some(token) = metadata
        .get("preview")
        .and_then(|value| value.get("token"))
        .and_then(Value::as_str)
        && let Err(error) = solstone_core_import::snapshot::verify_preview(
            root,
            source_path,
            token,
            expected_preview_timestamp,
            force,
            metadata.get("setting").and_then(Value::as_str),
            source_hint(&metadata).as_deref(),
        )
    {
        log::warn!("import {import_id}: {error}");
        match solstone_core_import::record_unconfirmed_attempt(
            root,
            import_id,
            generation,
            now_ms() as u64,
            Some("the source or settings changed; preview again before importing".to_owned()),
            None,
        ) {
            Ok(_) => announce_exit(root, import_id, Some(generation)),
            Err(record_error) => {
                log::warn!("import {import_id}: could not record preview refusal: {record_error}");
            }
        }
        return;
    }
    let wire = solstone_core_import_sources::image::SystemWireClient;
    let publication = solstone_core_import::NativePublicationOperations;
    let owner_timestamp = metadata.get("owner_timestamp").and_then(Value::as_str);
    let fallback_timestamp = if owner_timestamp.is_none()
        && matches!(
            metadata
                .get("timestamp_detection_method")
                .and_then(Value::as_str),
            Some("upload_fallback") | Some("path_fallback")
        ) {
        metadata.get("source_timestamp").and_then(Value::as_str)
    } else {
        None
    };
    let req = inprocess_producer_request(
        root,
        source_path,
        import_id,
        source,
        force,
        generation,
        owner_timestamp,
        fallback_timestamp,
    );

    let res = match source {
        solstone_core_import::RegistrySource::Document
            if !solstone_core_import_sources::document::has_pdf(source_path) =>
        {
            let null_worker = solstone_core_import_sources::NullPdfWorker;
            solstone_core_import_sources::run_native_producer(
                req,
                &wire,
                &null_worker,
                &solstone_core_import_sources::NullDocumentModelClient,
                &publication,
            )
        }
        solstone_core_import::RegistrySource::Document => {
            let timeout = Duration::from_secs(90);
            #[cfg(not(windows))]
            let worker_path = pdf_worker_sibling().unwrap_or_else(|reason| {
                log::warn!("document import {import_id}: PDF worker unavailable: {reason}");
                PathBuf::new()
            });
            #[cfg(not(windows))]
            let worker =
                solstone_core_import_sources::document::SystemPdfWorker::new(worker_path, timeout);
            // Windows runs the PDF worker only from the verified signed package, under a
            // bounded Job. A refusal (no package, failed verification) records the attempt
            // as failed below rather than leaving it running.
            #[cfg(windows)]
            let windows_worker =
                solstone_core_import_sources::document::WindowsPdfWorker::from_verified_package(
                    timeout,
                );
            #[cfg(windows)]
            let worker = match windows_worker {
                Ok(w) => w,
                Err(reason) => {
                    // The owner sees the generic failure; the reason goes to the journal's log.
                    log::warn!("document import {import_id}: PDF worker unavailable: {reason}");
                    let finished_at_ms = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let _ = solstone_core_import::record_unconfirmed_attempt(
                        root,
                        import_id,
                        generation,
                        finished_at_ms,
                        Some(solstone_core_import::IMPORT_FAILED_REASON.to_owned()),
                        Some(solstone_core_import::AttemptFailureStage::Execution),
                    );
                    let emitter = solstone_core_import::events::EventEmitter::new(root, None);
                    solstone_core_import::events::emit_importer_error(
                        &emitter,
                        &solstone_core_import::events::ImporterError {
                            import_id: import_id.to_owned(),
                            status: Some(solstone_core_import::events::ImporterErrorStatus::Failed),
                            stage: "execution".to_owned(),
                            error: solstone_core_import::IMPORT_FAILED_REASON.to_owned(),
                            duration_ms: 0,
                            partial_outputs: vec![],
                            generation: Some(generation),
                            attempt_id: Some(format!("{import_id}:{generation}")),
                        },
                    );
                    return;
                }
            };

            let model = solstone_core_generate::OneShotClient::sibling()
                .ok()
                .map(solstone_core_import_sources::document::SystemDocumentModelClient::new);
            if let Some(ref model) = model {
                let res = solstone_core_import_sources::run_native_producer(
                    req,
                    &wire,
                    &worker,
                    model,
                    &publication,
                );
                model.finish();
                res
            } else {
                solstone_core_import_sources::run_native_producer(
                    req,
                    &wire,
                    &worker,
                    &solstone_core_import_sources::NullDocumentModelClient,
                    &publication,
                )
            }
        }
        _ => {
            let null_worker = solstone_core_import_sources::NullPdfWorker;
            solstone_core_import_sources::run_native_producer(
                req,
                &wire,
                &null_worker,
                &solstone_core_import_sources::NullDocumentModelClient,
                &publication,
            )
        }
    };

    if let Err(err) = res {
        log::warn!("import {import_id}: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::{SendSeam, TaskIdHook, inprocess_producer_request};
    use jiff::tz::TimeZone;
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::{cell::RefCell, fs, rc::Rc, time::Duration};

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
        response::Response,
    };
    use serde_json::{Map, Value, json};
    use sha2::{Digest, Sha256};
    #[cfg(unix)]
    use solstone_core_import::relocate_import;
    #[cfg(feature = "full-tests")]
    use solstone_core_import::{AttemptState, admit_running_attempt, get_attempt_facts};
    use solstone_core_import::{
        ImportError, ImportMetadata, ManifestWriteRequest, SourceHash, hash_source,
        read_import_metadata, write_import_metadata, write_manifest,
    };
    use tempfile::TempDir;
    use tower::ServiceExt;

    use super::{
        BusError, ExitEvent, SAVE_TMP_DIR, StartSeams, TaskIdOp, command, exit_event,
        manifest_exists, run_start, source_for, start_with,
    };
    use crate::multipart;

    /// A video file imports as audio, so it is recorded as audio whether or not the browser
    /// sent a type; so is an audio file saved from a local path, which carries no type at all.
    #[tokio::test]
    async fn choosing_a_date_preserves_row_identity_and_an_occupied_target() {
        for occupied in [false, true] {
            let root = TempDir::new().unwrap();
            let old = "20261011_235959";
            let chosen = "20261012_000000";
            let source = root.path().join(format!("imports/{old}/notes.txt"));
            let mut row = metadata(source.display().to_string(), "hash");
            row.insert("import_id".into(), json!(old));
            row.insert("source_timestamp".into(), json!(old));
            staged(root.path(), old, Value::Object(row));
            fs::write(&source, "source notes").unwrap();
            if occupied {
                fs::create_dir_all(root.path().join(format!("imports/{chosen}"))).unwrap();
                fs::write(
                    root.path().join(format!("imports/{chosen}/owner.txt")),
                    "keep",
                )
                .unwrap();
            }
            let response = start_with(
                root.path(),
                &json!({"path":source,"import_id":old,
                "timestamp":chosen,"timestamp_override":true}),
                |_, _, cmd| {
                    assert_eq!(cmd[4], chosen);
                    Ok(())
                },
                write_import_metadata,
                |_, _, _, _, _, _| panic!("text queues through supervisor"),
                |_, _| {},
                None,
            );
            assert_eq!(response.status(), StatusCode::OK);
            let id = if occupied { old } else { chosen };
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let started: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(started["import_id"], id);
            let stored = read_import_metadata(root.path(), id).unwrap();
            assert_eq!(super::summary(&stored)["timestamp"], id);
            assert_eq!(stored["source_timestamp"], chosen);
            assert_eq!(stored["owner_timestamp"], chosen);
            if occupied {
                assert_eq!(
                    fs::read_to_string(root.path().join(format!("imports/{chosen}/owner.txt")))
                        .unwrap(),
                    "keep"
                );
            }
        }
    }

    #[test]
    fn identical_bytes_keep_the_reviewed_source_and_explicit_calendar_separate() {
        use super::staged_by_source_hash;
        let root = tempfile::tempdir().unwrap();
        let hash = SourceHash::new("a".repeat(64));
        for (id, hint) in [
            ("20261011_120000", "google_takeout"),
            ("20261011_120001", "ics"),
        ] {
            let dir = root.path().join("imports").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("mixed.zip");
            std::fs::write(&file, b"mixed").unwrap();
            let mut m = json!({"import_id":id,"timestamp":id,"file_path":file,"source_hint":hint,
                "source_hash":hash.as_str()})
            .as_object()
            .unwrap()
            .clone();
            solstone_core_import::saved_start::initialize_saved_start(&mut m, id).unwrap();
            write_import_metadata(root.path(), id, &m).unwrap();
        }
        for hint in ["ics", "google_takeout"] {
            let found = staged_by_source_hash(root.path(), &hash, Some(hint)).unwrap();
            assert_eq!(found["source_hint"], hint);
        }
        assert!(staged_by_source_hash(root.path(), &hash, Some("old_blogs")).is_none());
    }

    #[test]
    fn an_explicit_date_equal_to_a_staging_id_still_overrides_the_source() {
        let metadata = json!({"source_timestamp":"20261011_235959", "timestamp_detection_method":"deterministic"});
        let metadata = metadata.as_object().unwrap();
        let data = json!({"timestamp":"20261012_000000", "timestamp_override":true});
        let choice = super::owner_timestamp_choice(&data, metadata).unwrap();
        let mut chosen = metadata.clone();
        chosen.insert("owner_timestamp".into(), json!(choice));
        let cmd = super::command("photo.jpg", &choice, &chosen, false);
        assert_eq!(cmd[4], "20261012_000000");
        assert!(!cmd.iter().any(|arg| arg == "--auto"));
    }

    #[test]
    fn echoing_a_collision_bumped_staging_id_is_not_an_owner_override() {
        let metadata = json!({
            "import_id": "20261112_083001",
            "user_timestamp": "20261112_083001",
            "source_timestamp": "20261112_083000",
            "timestamp_detection_method": "deterministic",
        });
        let metadata = metadata.as_object().unwrap();
        let data = json!({"timestamp": "20261112_083001"});
        assert_eq!(super::owner_timestamp_choice(&data, metadata), None);
    }

    #[test]
    fn a_video_or_audio_file_is_recorded_as_audio() {
        for (filename, content_type) in [
            ("clip.mp4", Some("video/mp4")),
            ("clip.mp4", None),
            ("clip.MOV", Some("video/quicktime")),
            ("clip.webm", Some("video/webm")),
            ("memo.wav", Some("audio/wav")),
            ("memo.wav", None),
            ("memo.m4a", Some("application/octet-stream")),
        ] {
            assert_eq!(
                source_for(filename, content_type),
                "audio",
                "{filename} ({content_type:?})"
            );
        }
        assert_eq!(source_for("notes.txt", Some("text/plain")), "text");
        assert_eq!(source_for("scan.pdf", Some("application/pdf")), "document");
        assert_eq!(source_for("photo.png", Some("image/png")), "image");
        for ext in solstone_core_doc_extract::UNAMBIGUOUS_DOCUMENT_EXTENSIONS {
            let name = format!("report.{ext}");
            assert_eq!(source_for(&name, None), "document", "{name}");
            let empty_meta = ImportMetadata::new();
            assert_eq!(
                super::detect_inprocess_source(&empty_meta, &name),
                Some(solstone_core_import::RegistrySource::Document),
                "{name}"
            );
        }
        // Ambiguous structured extensions stay on text without a hint and route
        // to Document when explicitly chosen via source_hint.
        for ext in ["csv", "tsv", "html", "htm"] {
            let name = format!("report.{ext}");
            assert_eq!(source_for(&name, None), "text", "{name}");
            let empty_meta = ImportMetadata::new();
            assert_eq!(
                super::detect_inprocess_source(&empty_meta, &name),
                None,
                "{name}"
            );
            let mut hinted_meta = ImportMetadata::new();
            hinted_meta.insert("source_hint".to_owned(), serde_json::json!("document"));
            assert_eq!(
                super::detect_inprocess_source(&hinted_meta, &name),
                Some(solstone_core_import::RegistrySource::Document),
                "{name} hinted"
            );
        }
    }

    fn save_tmp_entries(root: &std::path::Path) -> Vec<std::path::PathBuf> {
        let directory = root.join("imports").join(SAVE_TMP_DIR);
        if !directory.exists() {
            return Vec::new();
        }
        fs::read_dir(directory)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .collect()
    }

    fn assert_save_tmp_clean(root: &std::path::Path) {
        assert_eq!(save_tmp_entries(root), Vec::<std::path::PathBuf>::new());
    }

    fn multipart_save(body: String, boundary: &str) -> Request<Body> {
        Request::post("/app/import/api/save")
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap()
    }

    fn staged(root: &std::path::Path, timestamp: &str, metadata: Value) {
        write_import_metadata(root, timestamp, &metadata.as_object().unwrap().clone()).unwrap();
    }

    fn metadata(file_path: String, source_hash: &str) -> ImportMetadata {
        Map::from_iter([
            ("file_path".to_owned(), json!(file_path)),
            ("source_hash".to_owned(), json!(source_hash)),
            ("source".to_owned(), json!("wrong-source")),
            ("source_hint".to_owned(), json!("right-source")),
            ("setting".to_owned(), json!("notes")),
        ])
    }

    #[test]
    fn summary_omits_legacy_facet_and_keeps_setting() {
        let mut legacy = metadata("/client/file.txt".to_owned(), "hash");
        legacy.insert("facet".to_owned(), json!("work"));

        let result = super::summary(&legacy);
        assert!(result.get("facet").is_none());
        assert_eq!(result["setting"], json!("notes"));
    }

    async fn response_json(response: Response) -> (StatusCode, Value) {
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    fn files_below(directory: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files_below(&path, files);
            } else {
                files.push(path);
            }
        }
    }

    #[tokio::test]
    async fn criterion_1_save_path_preserves_owner_material_and_records_a_pointer() {
        let root = TempDir::new().unwrap();
        let owner = root.path().join("owner.txt");
        fs::write(&owner, b"owner bytes").unwrap();
        let before = hash_source(&owner).unwrap();
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"pointer","path":owner}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (_, body) = response_json(response).await;
        let timestamp = body["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), timestamp).unwrap();
        assert_eq!(stored["is_local_path"], true);
        assert_eq!(stored["file_path"], owner.display().to_string());
        assert_eq!(stored["source_hash"], before.as_str());
        assert_eq!(
            solstone_core_import::saved_start::saved_start_state(&stored, timestamp),
            solstone_core_import::saved_start::SavedStartState::Eligible
        );
        assert_eq!(hash_source(&owner).unwrap(), before);
        let mut import_files = Vec::new();
        files_below(&root.path().join("imports"), &mut import_files);
        import_files.sort();
        let expected_json = root
            .path()
            .join("imports")
            .join(timestamp)
            .join("import.json");
        assert!(import_files.contains(&expected_json));
        assert!(import_files.len() <= 2);
        for file in &import_files {
            let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
            assert!(
                name == "import.json" || name == ".lock.lock" || name == ".lock",
                "unexpected file staged in imports: {}",
                file.display()
            );
        }
        assert_eq!(fs::read(&owner).unwrap(), b"owner bytes");
    }

    #[tokio::test]
    async fn save_path_leaves_an_occupied_clock_and_records_source_time() {
        let root = TempDir::new().unwrap();
        let owner = root.path().join("owner.txt");
        fs::write(&owner, b"owner bytes").unwrap();
        let zone = solstone_core_journal_config::owner_zone(root.path());
        let occupied_name = super::import_timestamp(&zone);
        fs::create_dir_all(root.path().join("imports")).unwrap();
        let occupied = root.path().join("imports").join(&occupied_name);
        fs::write(&occupied, b"keep").unwrap();
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"pointer","path":owner}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(fs::read(&occupied).unwrap(), b"keep");
        let timestamp = body["timestamp"].as_str().unwrap();
        let source = body["source_timestamp"].as_str().unwrap();
        assert!(root.path().join("imports").join(timestamp).is_dir());
        if source == occupied_name {
            assert_ne!(timestamp, occupied_name);
        }
        let stored = read_import_metadata(root.path(), timestamp).unwrap();
        assert_eq!(stored["source_timestamp"], source);
        assert_eq!(stored["import_id"], timestamp);
    }

    #[test]
    fn criterion_23_source_hash_is_native_for_files_and_directory_listings() {
        let root = TempDir::new().unwrap();
        let file = root.path().join("source.txt");
        fs::write(&file, b"file-content").unwrap();
        assert_eq!(
            hash_source(&file).unwrap().as_str(),
            format!("{:x}", Sha256::digest(b"file-content"))
        );
        let directory = root.path().join("vault");
        fs::create_dir_all(directory.join("nested")).unwrap();
        fs::write(directory.join("z.txt"), b"z").unwrap();
        fs::write(directory.join("nested/a.txt"), b"abc").unwrap();
        assert_eq!(
            hash_source(&directory).unwrap().as_str(),
            format!("{:x}", Sha256::digest(b"nested/a.txt:3\nz.txt:1"))
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn the_same_apple_health_export_uploaded_again_is_a_new_import_not_a_refusal() {
        use std::io::Write as _;
        let zip_bytes = {
            let mut cursor = std::io::Cursor::new(Vec::new());
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer
                .start_file(
                    "apple_health_export/export.xml",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(b"<HealthData></HealthData>").unwrap();
            writer.finish().unwrap();
            cursor.into_inner()
        };
        let post = |hint: &str, item: &str| {
            let boundary = "again";
            let mut body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{item}\r\n").into_bytes();
            if !hint.is_empty() {
                body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"source_hint\"\r\n\r\n{hint}\r\n").as_bytes());
            }
            body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"export.zip\"\r\nContent-Type: application/zip\r\n\r\n").as_bytes());
            body.extend_from_slice(&zip_bytes);
            body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
            Request::post("/app/import/api/save")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap()
        };
        let root = TempDir::new().unwrap();
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(post("apple_health", "one"))
            .await
            .unwrap();
        let (_, first) = response_json(response).await;
        let first_id = first["timestamp"].as_str().unwrap().to_owned();
        // It ran: its manifest names these bytes, and it stopped with a reason.
        let metadata = read_import_metadata(root.path(), &first_id).unwrap();
        fs::write(
            root.path().join("imports").join(&first_id).join("manifest.json"),
            json!({"import_id": first_id, "source_type": "apple_health", "source_hash": metadata["source_hash"]}).to_string(),
        )
        .unwrap();
        solstone_core_import_sources::body_status::record(root.path(), &first_id, "disk_full", 1);
        let mut last = Value::Null;
        for (hint, item) in [("apple_health", "two"), ("", "three")] {
            let response = crate::routes(root.path().to_path_buf())
                .oneshot(post(hint, item))
                .await
                .unwrap();
            let (status, again) = response_json(response).await;
            assert_eq!(status, StatusCode::OK, "{hint:?}: {again}");
            assert_ne!(
                again["timestamp"], first_id,
                "{hint:?}: a new import, not the one that ran: {again}"
            );
            assert_eq!(again["replay"], false, "{again}");
            assert_eq!(again["metadata"]["source_hint"], "apple_health", "{again}");
            last = again;
        }
        // And it goes on: its details save, and a start isn't refused as
        // already imported (found walking the card in a browser).
        let path = read_import_metadata(root.path(), last["timestamp"].as_str().unwrap()).unwrap()
            ["file_path"]
            .as_str()
            .unwrap()
            .to_owned();
        let meta = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"path": path})).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, meta) = response_json(meta).await;
        assert_eq!(status, StatusCode::OK, "{meta}");
        let start = start_with(
            root.path(),
            &json!({"path": path, "timestamp": last["timestamp"]}),
            |_, _, _| Ok(()),
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        let (_, start) = response_json(start).await;
        assert!(
            !start["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("already imported")),
            "{start}"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn an_apple_health_export_dropped_without_a_card_goes_to_the_apple_card() {
        use std::io::Write as _;
        let zip_bytes = {
            let mut cursor = std::io::Cursor::new(Vec::new());
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer
                .start_file(
                    "apple_health_export/export.xml",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(b"<HealthData></HealthData>").unwrap();
            writer.finish().unwrap();
            cursor.into_inner()
        };
        let post = |filename: &str, bytes: &[u8]| {
            let boundary = "apple";
            let mut body = format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{filename}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/zip\r\n\r\n"
            )
            .into_bytes();
            body.extend_from_slice(bytes);
            body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
            Request::post("/app/import/api/save")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap()
        };
        let root = TempDir::new().unwrap();
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(post("export.zip", &zip_bytes))
            .await
            .unwrap();
        let (_, body) = response_json(response).await;
        assert_eq!(body["metadata"]["source_hint"], "apple_health", "{body}");
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(post("notes.zip", b"PK not an export"))
            .await
            .unwrap();
        let (_, body) = response_json(response).await;
        assert!(body["metadata"]["source_hint"].is_null(), "{body}");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn criterion_2_save_stages_upload_bytes_without_a_surviving_temp_file() {
        let root = TempDir::new().unwrap();
        let boundary = "boundary";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nupload\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nhello upload\r\n--{boundary}--\r\n"
        );
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body, boundary))
            .await
            .unwrap();
        let (_, body) = response_json(response).await;
        let path = std::path::PathBuf::from(body["path"].as_str().unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"hello upload");
        assert_save_tmp_clean(root.path());
    }

    #[tokio::test]
    async fn unhinted_meeting_uploads_keep_caption_and_chat_evidence() {
        use solstone_core_generate::{ClientError, GenerateRequest, GenerateResponse};
        use solstone_core_import::{TextImportOutcome, WireClient, process_transcript_with_wire};

        struct Offline;
        impl WireClient for Offline {
            fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                Err(ClientError::Io {
                    primary: "offline test journal".into(),
                    cleanup: None,
                })
            }
        }

        for (text, reason) in [
            (
                "WEBVTT\n\n00:01.000 --> 00:03.000\nA bell rings.\n",
                "webvtt_cues",
            ),
            (
                "10:07:10 From Ivo : Hold it.\n10:07:12 From Pia to Everyone : Holding.\n",
                "zoom_chat",
            ),
        ] {
            let root = TempDir::new().unwrap();
            let boundary = "meeting";
            let body = format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{reason}\r\n\
                 --{boundary}\r\nContent-Disposition: form-data; name=\"area\"\r\n\r\nquick\r\n\
                 --{boundary}\r\nContent-Disposition: form-data; name=\"context\"\r\n\r\n{{\"setting\":\"studio\",\"collection\":\"meetings\"}}\r\n\
                 --{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"meeting.txt\"\r\nContent-Type: text/plain\r\n\r\n{text}\r\n--{boundary}--\r\n"
            );
            let response = crate::routes(root.path().to_path_buf())
                .oneshot(multipart_save(body, boundary))
                .await
                .unwrap();
            let (status, saved) = response_json(response).await;
            assert_eq!(status, StatusCode::OK, "{saved}");
            let id = saved["timestamp"].as_str().unwrap();
            let meta = read_import_metadata(root.path(), id).unwrap();
            assert_eq!(meta["source"], "text");
            assert!(meta.get("source_hint").is_none_or(Value::is_null));
            assert_eq!(meta["context"]["collection"], "meetings");
            let path = Path::new(meta["file_path"].as_str().unwrap());
            assert!(
                path.canonicalize()
                    .unwrap()
                    .starts_with(root.path().canonicalize().unwrap())
            );
            assert_eq!(fs::read_to_string(path).unwrap(), text);

            let mut command = Vec::new();
            let started = start_with(
                root.path(),
                &json!({"path":path,"timestamp":id}),
                |_, _, args| {
                    command = args.to_vec();
                    Ok(())
                },
                write_import_metadata,
                |_, _, _, _, _, _| panic!("text belongs to the file importer"),
                |_, _| {},
                None,
            );
            assert_eq!(started.status(), StatusCode::OK);
            assert_eq!(&command[..3], ["solstone", "journal", "importer"]);
            let path = Path::new(&command[3]);
            assert_eq!(Some(path), meta["file_path"].as_str().map(Path::new));
            assert!(
                command
                    .windows(2)
                    .any(|args| args == ["--setting", "studio"])
            );
            assert!(!command.iter().any(|arg| arg == "--source"));
            let day = root.path().join("chronicle/20261120");
            fs::create_dir_all(&day).unwrap();
            let result = process_transcript_with_wire(
                path,
                &day,
                "10:00:00",
                id,
                "import.text",
                None,
                meta["setting"].as_str(),
                &Offline,
                None,
            );
            let TextImportOutcome::Success(work) = result else {
                panic!("{result:?}")
            };
            assert_eq!(work.created.len(), 1);
            let bytes = fs::read_to_string(&work.created[0].path).unwrap();
            let header: Value = serde_json::from_str(bytes.lines().next().unwrap()).unwrap();
            assert_eq!(header["imported"]["id"], id);
            assert_eq!(header["imported"]["setting"], "studio");
            assert!(
                header["imported"]["triage"]["reasons"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v == reason)
            );
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn save_replays_same_second_same_name_without_replacing_staged_bytes() {
        let root = TempDir::new().unwrap();
        let boundary = "same-second";
        let upload = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nreplay-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nowner-safe bytes\r\n--{boundary}--\r\n"
        );
        let mut responses = Vec::new();
        for _ in 0..2 {
            let response = crate::routes(root.path().to_path_buf())
                .oneshot(multipart_save(upload.clone(), boundary))
                .await
                .unwrap();
            responses.push(response_json(response).await.1);
        }
        let path = std::path::PathBuf::from(responses[0]["path"].as_str().unwrap());
        assert_eq!(fs::read(path).unwrap(), b"owner-safe bytes");
        assert_eq!(responses[1]["replay"], true);
        assert_eq!(responses[1]["path"], responses[0]["path"]);
        assert_save_tmp_clean(root.path());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn copies_of_a_save_sent_at_the_same_moment_keep_one_import() {
        saves_at_the_same_moment(["same words", "same words"], |item, [one, two]| {
            assert_eq!((one.0, two.0), (StatusCode::OK, StatusCode::OK), "{item}");
            assert_eq!(one.1["timestamp"], two.1["timestamp"], "{item}");
            assert!(
                (one.1["replay"] == true) != (two.1["replay"] == true),
                "{item}"
            );
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn other_content_under_the_same_item_at_the_same_moment_is_refused() {
        saves_at_the_same_moment(["one text", "another text"], |item, answers| {
            let mut statuses = answers.each_ref().map(|answer| answer.0);
            statuses.sort();
            assert_eq!(
                statuses,
                [StatusCode::OK, StatusCode::BAD_REQUEST],
                "{item}"
            );
            let refused = answers.iter().find(|answer| answer.0 != StatusCode::OK);
            assert_eq!(
                refused.unwrap().1["kind"],
                crate::mobile_import_contract::ImportErrorKind::ClientItemConflict.as_wire(),
                "{item}"
            );
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test(flavor = "multi_thread")]
    async fn a_save_and_a_finished_upload_wait_for_their_items_turn() {
        let root = TempDir::new().unwrap();
        let item = "waits-for-its-turn";
        let save = || multipart_save(upload_body("turn", item, "note.txt", "owner bytes"), "turn");
        let commit = finished_upload(root.path(), item, "owner bytes").await;
        let spawn = |request| {
            let routes = crate::routes(root.path().to_path_buf());
            tokio::spawn(async move { response_json(routes.oneshot(request).await.unwrap()).await })
        };
        let kept = || {
            let imports = fs::read_dir(root.path().join("imports"));
            imports
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter_map(|id| read_import_metadata(root.path(), &id).ok())
                .filter(|metadata| metadata["client_item_id"] == item)
                .count()
        };

        let turn = crate::start_lock::item_turn(root.path(), item).lock().await;
        let mut commit = spawn(commit);
        let mut gone = spawn(save());
        let wait = Duration::from_millis(400);
        assert!(tokio::time::timeout(wait, &mut commit).await.is_err());
        assert!(tokio::time::timeout(wait, &mut gone).await.is_err());
        assert_eq!(kept(), 0);

        // One of the two gives up while it waits. The turn still passes on.
        gone.abort();
        assert!(gone.await.unwrap_err().is_cancelled());
        drop(turn);
        let answer = tokio::time::timeout(Duration::from_secs(20), commit).await;
        assert_eq!(answer.unwrap().unwrap().0, StatusCode::OK);
        let again = tokio::time::timeout(Duration::from_secs(20), spawn(save())).await;
        let again = again.unwrap().unwrap();
        assert_eq!(
            (again.0, &again.1["replay"]),
            (StatusCode::OK, &json!(true))
        );
        assert_eq!(kept(), 1);
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn saves_at_the_same_moment(words: [&str; 2], expect: impl Fn(&str, [(StatusCode, Value); 2])) {
        let root = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let send = |way: &str, item: &str, words: &str| match way {
            "text" => multipart_save(
                format!(
                    "--copies\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{item}\r\n--copies\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\n{item} {words}\r\n--copies--\r\n"
                ),
                "copies",
            ),
            "file" => multipart_save(
                upload_body("copies", item, "note.txt", &format!("{item} {words}")),
                "copies",
            ),
            _ => {
                let path = outside.path().join(format!("{item} {words}.txt"));
                fs::write(&path, format!("{item} {words}")).unwrap();
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"client_item_id": item, "path": path}).to_string(),
                    ))
                    .unwrap()
            }
        };
        // The last way is a finished upload, committed while the same item is also saved as a file.
        for ways in [
            ["text", "text"],
            ["file", "file"],
            ["path", "path"],
            ["upload", "file"],
        ] {
            for round in 0..6 {
                let item = format!("{}-{round}", ways[0]);
                let together = std::sync::Barrier::new(2);
                let answers = std::thread::scope(|scope| {
                    [(ways[0], words[0]), (ways[1], words[1])]
                        .map(|(way, words)| {
                            let (together, send, item, root) = (&together, &send, &item, &root);
                            scope.spawn(move || {
                                let runtime = tokio::runtime::Builder::new_current_thread()
                                    .enable_all()
                                    .build()
                                    .unwrap();
                                let routes = crate::routes(root.path().to_path_buf());
                                let request = if way == "upload" {
                                    let bytes = format!("{item} {words}");
                                    runtime.block_on(finished_upload(root.path(), item, &bytes))
                                } else {
                                    send(way, item, words)
                                };
                                together.wait();
                                runtime.block_on(async {
                                    response_json(routes.oneshot(request).await.unwrap()).await
                                })
                            })
                        })
                        .map(|copy| copy.join().unwrap())
                });
                let kept = fs::read_dir(root.path().join("imports"))
                    .unwrap()
                    .flatten()
                    .filter_map(|entry| entry.file_name().into_string().ok())
                    .filter_map(|id| read_import_metadata(root.path(), &id).ok())
                    .filter(|metadata| metadata["client_item_id"] == item.as_str())
                    .count();
                assert_eq!(kept, 1, "{item}");
                expect(&item, answers);
            }
        }
    }

    /// Sends every byte of an upload and returns the request that commits it.
    #[cfg(all(test, feature = "full-tests"))]
    async fn finished_upload(root: &Path, item: &str, bytes: &str) -> Request<Body> {
        let uploads = crate::uploads::UPLOAD_COLLECTION_PATH;
        let json_post = |uri: String, body: Value| {
            Request::post(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap()
        };
        let create = json_post(
            uploads.to_owned(),
            json!({"client_item_id": item, "filename": "note.txt", "mime_type": "text/plain", "total_bytes": bytes.len()}),
        );
        let response = crate::routes(root.to_path_buf()).oneshot(create).await;
        let (status, created) = response_json(response.unwrap()).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        let upload = format!("{uploads}/{}", created["upload_id"].as_str().unwrap());
        let sha256 = format!("{:x}", Sha256::digest(bytes));
        let put = Request::put(format!("{upload}?offset=0"))
            .header("content-type", "application/octet-stream")
            .header("content-length", bytes.len())
            .header("x-chunk-sha256", &sha256)
            .body(Body::from(bytes.to_owned()))
            .unwrap();
        let response = crate::routes(root.to_path_buf()).oneshot(put).await;
        let (status, sent) = response_json(response.unwrap()).await;
        assert_eq!((status, &sent["complete"]), (StatusCode::OK, &json!(true)));
        json_post(format!("{upload}/commit"), json!({"sha256": sha256}))
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn upload_body(boundary: &str, client_item_id: &str, filename: &str, bytes: &str) -> String {
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{client_item_id}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: text/plain\r\n\r\n{bytes}\r\n--{boundary}--\r\n"
        )
    }

    #[cfg(all(test, feature = "full-tests"))]
    async fn upload(
        root: &std::path::Path,
        client_item_id: &str,
        filename: &str,
        bytes: &str,
    ) -> Value {
        let boundary = "stamp";
        let response = crate::routes(root.to_path_buf())
            .oneshot(multipart_save(
                upload_body(boundary, client_item_id, filename, bytes),
                boundary,
            ))
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn same_stamp_uploads_keep_distinct_bytes_and_the_source_time() {
        let root = TempDir::new().unwrap();
        let filename = "note_20260801_120000.txt";
        let stamp = "20260801_120000";
        let first = upload(root.path(), "alpha-item", filename, "alpha-bytes").await;
        let second = upload(root.path(), "bravo-item", filename, "bravo-bytes").await;
        assert_eq!(first["timestamp"], stamp);
        assert_eq!(second["timestamp"], "20260801_120001");
        assert_eq!(first["source_timestamp"], stamp);
        assert_eq!(second["source_timestamp"], stamp);
        let first_path = std::path::PathBuf::from(first["path"].as_str().unwrap());
        let second_path = std::path::PathBuf::from(second["path"].as_str().unwrap());
        assert_eq!(fs::read(&first_path).unwrap(), b"alpha-bytes");
        assert_eq!(fs::read(&second_path).unwrap(), b"bravo-bytes");

        let replay = upload(root.path(), "alpha-item", filename, "alpha-bytes").await;
        assert_eq!(replay["replay"], true);
        assert_eq!(replay["path"], first["path"]);
        assert_eq!(fs::read(&first_path).unwrap(), b"alpha-bytes");

        let same_bytes = upload(root.path(), "echo-item", filename, "alpha-bytes").await;
        assert_eq!(same_bytes["path"], first["path"]);
        assert_eq!(same_bytes["timestamp"], stamp);

        let admitted = admit_running_attempt(root.path(), stamp, 1, Some("text")).unwrap();
        assert_eq!(admitted.generation, 1);
        let third = upload(root.path(), "charlie-item", filename, "charlie-bytes").await;
        assert_eq!(third["timestamp"], "20260801_120002");
        assert_eq!(third["source_timestamp"], stamp);
        assert_eq!(fs::read(&first_path).unwrap(), b"alpha-bytes");
        let first_meta = read_import_metadata(root.path(), stamp).unwrap();
        let facts = get_attempt_facts(&first_meta).unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, AttemptState::Running);

        let captured = Rc::new(RefCell::new(Vec::new()));
        let capture = Rc::clone(&captured);
        let started = start_with(
            root.path(),
            &json!({"path": second_path.display().to_string(), "timestamp": stamp, "import_id": "20260801_120001"}),
            move |_, _, cmd| {
                *capture.borrow_mut() = cmd.to_vec();
                Ok(())
            },
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        assert_eq!(started.status(), StatusCode::OK);
        assert_eq!(captured.borrow()[4], "--auto");
        assert_eq!(captured.borrow()[6], stamp);
        let second_meta = read_import_metadata(root.path(), "20260801_120001").unwrap();
        assert_eq!(second_meta["source_timestamp"], stamp);
        assert!(!second_meta.contains_key("owner_timestamp"));
        assert_eq!(fs::read(&first_path).unwrap(), b"alpha-bytes");
        assert_eq!(fs::read(&second_path).unwrap(), b"bravo-bytes");
        assert!(!root.path().join("imports/20260801_120003").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn new_save_permission_survives_dedupe_but_never_resets_or_upgrades_legacy() {
        use solstone_core_import::saved_start::{
            SAVED_START_KEY, SavedStartState, consume_saved_start, saved_start_state,
        };
        let root = TempDir::new().unwrap();
        let saved = upload(root.path(), "saved-item", "note.txt", "saved bytes").await;
        let id = saved["timestamp"].as_str().unwrap();
        let metadata = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(saved_start_state(&metadata, id), SavedStartState::Eligible);
        let duplicate = upload(root.path(), "saved-item", "note.txt", "saved bytes").await;
        assert_eq!(duplicate["path"], saved["path"]);
        assert_eq!(
            saved_start_state(&read_import_metadata(root.path(), id).unwrap(), id),
            SavedStartState::Eligible
        );
        consume_saved_start(root.path(), id, true).unwrap();
        for client in ["saved-item", "different-client"] {
            let duplicate = upload(root.path(), client, "note.txt", "saved bytes").await;
            assert_eq!(duplicate["path"], saved["path"]);
            assert_eq!(
                saved_start_state(&read_import_metadata(root.path(), id).unwrap(), id),
                SavedStartState::Consumed
            );
        }

        let legacy_root = TempDir::new().unwrap();
        let legacy = upload(legacy_root.path(), "old-item", "old.txt", "old bytes").await;
        let legacy_id = legacy["timestamp"].as_str().unwrap();
        let mut old = read_import_metadata(legacy_root.path(), legacy_id).unwrap();
        old.remove(SAVED_START_KEY);
        fs::write(
            legacy_root
                .path()
                .join("imports")
                .join(legacy_id)
                .join("import.json"),
            serde_json::to_vec(&old).unwrap(),
        )
        .unwrap();
        for client in ["old-item", "another-client"] {
            let duplicate = upload(legacy_root.path(), client, "old.txt", "old bytes").await;
            assert_eq!(duplicate["path"], legacy["path"]);
            assert_eq!(
                saved_start_state(
                    &read_import_metadata(legacy_root.path(), legacy_id).unwrap(),
                    legacy_id
                ),
                SavedStartState::Unknown
            );
        }
        assert!(
            !read_import_metadata(legacy_root.path(), legacy_id)
                .unwrap()
                .contains_key(SAVED_START_KEY)
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn save_pastes_text_field_without_a_file_part() {
        let root = TempDir::new().unwrap();
        let boundary = "paste";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\npaste-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\npasted notes\r\n--{boundary}--\r\n"
        );
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body, boundary))
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK);
        let path = std::path::PathBuf::from(body["path"].as_str().unwrap());
        assert_eq!(path.file_name().unwrap(), "paste.txt");
        assert_eq!(fs::read(&path).unwrap(), b"pasted notes");
        assert_save_tmp_clean(root.path());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn save_conflict_and_already_imported_leave_no_temp() {
        let root = TempDir::new().unwrap();
        let boundary = "first";
        let first = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nkeep-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nfirst bytes\r\n--{boundary}--\r\n"
        );
        let first = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(first, boundary))
            .await
            .unwrap();
        let (_, first) = response_json(first).await;
        let first_path = std::path::PathBuf::from(first["path"].as_str().unwrap());
        let conflict = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nkeep-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"other.txt\"\r\nContent-Type: text/plain\r\n\r\nsecond bytes\r\n--{boundary}--\r\n"
        );
        let conflict = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(conflict, boundary))
            .await
            .unwrap();
        let (status, conflict) = response_json(conflict).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(conflict["reason_code"], "invalid_operation_for_state");
        assert_eq!(fs::read(&first_path).unwrap(), b"first bytes");
        assert_save_tmp_clean(root.path());

        let hash = read_import_metadata(root.path(), first["timestamp"].as_str().unwrap()).unwrap()
            ["source_hash"]
            .as_str()
            .unwrap()
            .to_owned();
        write_manifest(&ManifestWriteRequest {
            journal_root: root.path(),
            import_id: "complete",
            source_type: "text",
            source_hash: &SourceHash::new(hash),
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "test",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();
        let imported = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nnew-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nfirst bytes\r\n--{boundary}--\r\n"
        );
        let imported = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(imported, boundary))
            .await
            .unwrap();
        let (_, imported) = response_json(imported).await;
        assert_eq!(imported["reason_code"], "invalid_operation_for_state");
        assert_save_tmp_clean(root.path());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn save_already_staged_same_hash_leaves_no_temp() {
        let root = TempDir::new().unwrap();
        let boundary = "staged";
        let first = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nfirst-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nshared bytes\r\n--{boundary}--\r\n"
        );
        let first = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(first, boundary))
            .await
            .unwrap();
        let (_, first) = response_json(first).await;
        let again = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nsecond-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nshared bytes\r\n--{boundary}--\r\n"
        );
        let again = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(again, boundary))
            .await
            .unwrap();
        let (_, again) = response_json(again).await;
        assert_eq!(again["path"], first["path"]);
        assert_eq!(again["replay"], false);
        assert_save_tmp_clean(root.path());
    }

    #[tokio::test]
    async fn save_refuses_non_file_part_over_64_mib() {
        let root = TempDir::new().unwrap();
        let boundary = "huge";
        let oversized = "x".repeat(multipart::MAX_PART_BYTES + 1);
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{oversized}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nhello\r\n--{boundary}--\r\n"
        );
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body, boundary))
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["detail"], "multipart part exceeds 64 MiB");
        assert_save_tmp_clean(root.path());
    }

    #[test]
    fn upload_timestamp_prefers_a_valid_deterministic_filename_timestamp() {
        let (timestamp, method, reason) = super::timestamp_for_upload(
            std::path::Path::new("notes.txt"),
            "notes_20260801_120000.txt",
            &TimeZone::UTC,
        );
        assert_eq!(timestamp, "20260801_120000");
        assert_eq!(method, "deterministic");
        assert_eq!(reason, None);
    }

    #[test]
    fn deterministic_filename_timestamp_wins_when_payload_is_only_on_disk() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("payload.bin");
        fs::write(&path, b"not an image and not exif").unwrap();
        let (timestamp, method, reason) =
            super::timestamp_for_upload(&path, "notes_20260801_120000.txt", &TimeZone::UTC);
        assert_eq!(timestamp, "20260801_120000");
        assert_eq!(method, "deterministic");
        assert_eq!(reason, None);
    }

    fn make_test_jpeg_app1(dt: &str, md: &str) -> Vec<u8> {
        let mut data = vec![0xFF, 0xD8];
        data.extend_from_slice(&[0xFF, 0xE1]);

        let mut tiff = Vec::new();
        tiff.extend_from_slice(&[b'I', b'I', 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00]);

        let exif_ifd_offset = 26u32;
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x8769u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&exif_ifd_offset.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());

        let dt_bytes = format!("{dt}\0").into_bytes();
        let mod_bytes = format!("{md}\0").into_bytes();
        let num_entries = 2u16;
        let ifd_len = 2 + (num_entries as usize * 12) + 4;
        let mut string_data_offset = (26 + ifd_len) as u32;

        tiff.extend_from_slice(&num_entries.to_le_bytes());

        // Entry 1: Tag 0x0132 (ModifyDate)
        tiff.extend_from_slice(&0x0132u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&(mod_bytes.len() as u32).to_le_bytes());
        tiff.extend_from_slice(&string_data_offset.to_le_bytes());
        string_data_offset += mod_bytes.len() as u32;

        // Entry 2: Tag 0x9003 (DateTimeOriginal)
        tiff.extend_from_slice(&0x9003u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&(dt_bytes.len() as u32).to_le_bytes());
        tiff.extend_from_slice(&string_data_offset.to_le_bytes());

        tiff.extend_from_slice(&0u32.to_le_bytes());

        tiff.extend_from_slice(&mod_bytes);
        tiff.extend_from_slice(&dt_bytes);

        let app1_len = (2 + 6 + tiff.len()) as u16;
        data.extend_from_slice(&app1_len.to_be_bytes());
        data.extend_from_slice(b"Exif\0\0");
        data.extend_from_slice(&tiff);
        data.extend_from_slice(&[0xFF, 0xD9]);
        data
    }

    fn make_test_mp4_mvhd(creation_secs_since_1904: u32, brand: &[u8; 4]) -> Vec<u8> {
        let mut data = Vec::new();
        // ftyp box
        data.extend_from_slice(&16u32.to_be_bytes());
        data.extend_from_slice(b"ftyp");
        data.extend_from_slice(brand);
        data.extend_from_slice(&0u32.to_be_bytes());

        // mvhd box
        let mut mvhd = Vec::new();
        mvhd.extend_from_slice(&28u32.to_be_bytes());
        mvhd.extend_from_slice(b"mvhd");
        mvhd.push(0); // version 0
        mvhd.extend_from_slice(&[0, 0, 0]); // flags
        mvhd.extend_from_slice(&creation_secs_since_1904.to_be_bytes());
        mvhd.extend_from_slice(&999999u32.to_be_bytes()); // mod time
        mvhd.extend_from_slice(&1000u32.to_be_bytes()); // timescale
        mvhd.extend_from_slice(&0u32.to_be_bytes()); // duration

        // moov box
        let moov_len = (8 + mvhd.len()) as u32;
        data.extend_from_slice(&moov_len.to_be_bytes());
        data.extend_from_slice(b"moov");
        data.extend_from_slice(&mvhd);
        data
    }

    #[test]
    fn creation_stamp_parity() {
        let root = TempDir::new().unwrap();
        let old_mtime = std::time::UNIX_EPOCH + Duration::from_secs(1_704_067_200);

        let jpeg_path = root.path().join("photo.jpg");
        fs::write(
            &jpeg_path,
            make_test_jpeg_app1("2026:05:10 14:30:00", "1999:01:01 00:00:00"),
        )
        .unwrap();

        let m4a_path = root.path().join("audio.m4a");
        fs::write(&m4a_path, make_test_mp4_mvhd(3_861_259_200, b"M4A ")).unwrap();

        let mp4_path = root.path().join("video.mp4");
        fs::write(&mp4_path, make_test_mp4_mvhd(3_861_259_200, b"mp42")).unwrap();

        let txt_path = root.path().join("20260704_090000.txt");
        fs::write(&txt_path, b"some text content").unwrap();

        let wav_path = root
            .path()
            .join("limitless_pendant_2026-01-15T03-30-00_to_2026-01-15T04-00-00.wav");
        fs::write(&wav_path, b"RIFF....WAVEfmt ").unwrap();

        let nodate_path = root.path().join("nodate.bin");
        fs::write(&nodate_path, b"unrecognized random bytes").unwrap();

        for p in [
            &jpeg_path,
            &m4a_path,
            &mp4_path,
            &txt_path,
            &wav_path,
            &nodate_path,
        ] {
            std::fs::File::options()
                .write(true)
                .open(p)
                .unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(old_mtime))
                .unwrap();
        }

        let cases = [
            (&jpeg_path, "photo.jpg", TimeZone::UTC, "20260510_143000"),
            (&m4a_path, "audio.m4a", TimeZone::UTC, "20260510_120000"),
            (&mp4_path, "video.mp4", TimeZone::UTC, "20260510_120000"),
            (
                &txt_path,
                "20260704_090000.txt",
                TimeZone::UTC,
                "20260704_090000",
            ),
            (
                &wav_path,
                "limitless_pendant_2026-01-15T03-30-00_to_2026-01-15T04-00-00.wav",
                solstone_core_time::zone("America/New_York").unwrap(),
                "20260114_223000",
            ),
        ];

        for (path, filename, zone, expected_stamp) in cases {
            let (upload_stamp, method, reason) = super::timestamp_for_upload(path, filename, &zone);
            let detected = solstone_core_import_sources::image::detected_creation_stamp(
                path,
                Some(filename),
                &zone,
            );
            assert_eq!(
                detected.as_ref().map(|t| t.as_str()),
                Some(upload_stamp.as_str()),
                "mismatch for {filename}"
            );
            assert_eq!(
                upload_stamp, expected_stamp,
                "stamp mismatch for {filename}"
            );
            assert_eq!(method, "deterministic", "method mismatch for {filename}");
            assert_eq!(reason, None, "reason mismatch for {filename}");
        }

        let (upload_stamp, method, reason) =
            super::timestamp_for_upload(&nodate_path, "nodate.bin", &TimeZone::UTC);
        assert_eq!(method, "upload_fallback");
        assert_eq!(reason, Some("no_deterministic_match"));
        assert!(!upload_stamp.starts_with("20240101"));
        let detected_none = solstone_core_import_sources::image::detected_creation_stamp(
            &nodate_path,
            Some("nodate.bin"),
            &TimeZone::UTC,
        );
        assert_eq!(detected_none, None);
    }

    /// Saving never consults a model, so an upload that falls back to its upload time must
    /// not record a model attempt or a model no-match, in its response or in import.json.
    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn upload_fallback_records_no_model_attempt() {
        let root = TempDir::new().unwrap();
        let boundary = "fallback";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nfallback-id\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"notes.txt\"\r\nContent-Type: text/plain\r\n\r\nno timestamp here\r\n--{boundary}--\r\n"
        );
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body, boundary))
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK);
        let diagnostics = &body["diagnostics"];
        assert_eq!(diagnostics["timestamp_detection_method"], "upload_fallback");
        assert_eq!(diagnostics["timestamp_detection_model_called"], false);
        assert_eq!(
            diagnostics["timestamp_detection_no_match_reason"],
            "no_deterministic_match"
        );

        let import_id = body["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), import_id).unwrap();
        assert_eq!(stored["timestamp_detection_model_called"], false);
        assert_eq!(
            stored["timestamp_detection_no_match_reason"],
            "no_deterministic_match"
        );
    }

    #[test]
    fn criterion_22_pointer_start_never_renames_owner_material() {
        let root = TempDir::new().unwrap();
        let owner = root.path().join("owner.txt");
        fs::write(&owner, b"only owner copy").unwrap();
        let mut pointer = metadata(owner.display().to_string(), "hash");
        pointer.insert("user_timestamp".to_owned(), json!("old-ts"));
        staged(root.path(), "new-ts", Value::Object(pointer));
        let response = start_with(
            root.path(),
            &json!({"path":owner,"timestamp":"new-ts"}),
            |_, _, _| Ok(()),
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(fs::read(&owner).unwrap(), b"only owner copy");
        assert!(!root.path().join("imports/old-ts").exists());
        assert_eq!(
            read_import_metadata(root.path(), "new-ts").unwrap()["file_path"],
            owner.display().to_string()
        );
    }

    // Owner-only directory modes are Unix permission bits.
    #[cfg(unix)]
    #[test]
    fn criterion_28_relocation_repairs_import_chain_privacy() {
        let root = TempDir::new().unwrap();
        let old = root.path().join("imports/old");
        fs::create_dir_all(&old).unwrap();
        fs::set_permissions(
            root.path().join("imports"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o755)).unwrap();
        relocate_import(root.path(), "old", "new").unwrap();
        assert_eq!(
            fs::metadata(root.path().join("imports"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(root.path().join("imports/new"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
    }

    #[test]
    fn the_page_never_queues_an_apple_save_with_its_go_ahead() {
        for force in [false, true] {
            let cmd = command(
                "export.zip",
                "20261012_120000",
                &ImportMetadata::new(),
                force,
            );
            assert!(
                !cmd.iter().any(|arg| arg.starts_with("--confirm")),
                "{cmd:?}"
            );
            assert_eq!(cmd.contains(&"--force".to_owned()), force, "{cmd:?}");
        }
    }

    #[test]
    fn phone_photo_planner_retains_source_date_even_when_the_import_id_collides() {
        let selected = "20240517_052000";
        let id = "20240517_052001";
        let mut photo = json!({
            "source":"image", "source_timestamp":selected, "timestamp_detection_method":"deterministic",
            "captured_at":"2024-05-17T11:20:00Z"
        }).as_object().unwrap().clone();
        let planned = super::command("/image.png", id, &photo, false);
        assert!(
            planned
                .windows(2)
                .any(|pair| pair == ["--fallback-timestamp", selected])
        );
        assert!(
            planned
                .windows(2)
                .any(|pair| pair == ["--preview-stamp", id])
        );
        photo.insert("owner_timestamp".to_owned(), json!("20260901_110000"));
        let owner = super::command("/image.png", "20260901_110000", &photo, false);
        assert!(owner.iter().any(|arg| arg == "20260901_110000"));
        assert!(!owner.iter().any(|arg| arg == "--fallback-timestamp"));
        photo.remove("owner_timestamp");
        photo.remove("captured_at");
        assert!(
            !super::command("/image.png", id, &photo, false)
                .iter()
                .any(|arg| arg == "--fallback-timestamp")
        );
    }

    #[test]
    fn criterion_21_start_command_keeps_reference_order_and_request_path() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/item.txt");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        let captured = Rc::new(RefCell::new(Vec::new()));
        let capture = Rc::clone(&captured);
        let response = start_with(
            root.path(),
            &json!({"path":"/client/echoed/path.txt","timestamp":"ts","force":true}),
            move |_, _, cmd| {
                *capture.borrow_mut() = cmd.to_vec();
                Ok(())
            },
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        assert_eq!(response.status(), StatusCode::OK);
        // The queued start records its task id durably: without it the row has no clock
        // and no way to time out, and stays pending for good.
        let stored = solstone_core_import::read_import_metadata(root.path(), "ts").unwrap();
        assert!(
            stored
                .get("task_id")
                .is_some_and(|task_id| !task_id.is_null()),
            "{stored:?}"
        );
        assert_eq!(
            *captured.borrow(),
            vec![
                "solstone",
                "journal",
                "importer",
                "/client/echoed/path.txt",
                "ts",
                "--setting",
                "notes",
                "--source",
                "right-source",
                "--force"
            ]
        );
        let mut whitespace = metadata(path.display().to_string(), "hash");
        whitespace.insert("source_hint".to_owned(), json!("  \t "));
        assert!(!command("path", "ts", &whitespace, false).contains(&"--source".to_owned()));
    }

    #[tokio::test]
    async fn a_quick_import_with_no_source_queues_without_one_and_settles_when_it_exits() {
        let root = TempDir::new().unwrap();
        let notes = root.path().join("notes.md");
        fs::write(&notes, b"# meeting notes\n").unwrap();
        // The quick drop-and-validate flow names no source; only the guided flow does.
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"quick","path":notes}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, saved) = response_json(response).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        let timestamp = saved["timestamp"].as_str().unwrap().to_owned();

        let captured = Rc::new(RefCell::new(Vec::new()));
        let capture = Rc::clone(&captured);
        let followed = Rc::new(RefCell::new(None));
        let follow = Rc::clone(&followed);
        let response = start_with(
            root.path(),
            &json!({"path":notes,"timestamp":timestamp}),
            move |_, _, cmd| {
                *capture.borrow_mut() = cmd.to_vec();
                Ok(())
            },
            write_import_metadata,
            |_, _, _, _, _, _| panic!("a text file is not produced in process"),
            move |task_id, timestamp| {
                *follow.borrow_mut() = Some((task_id.to_owned(), timestamp.to_owned()));
            },
            None,
        );
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            *captured.borrow(),
            vec![
                "solstone".to_owned(),
                "journal".to_owned(),
                "importer".to_owned(),
                notes.display().to_string(),
                "--fallback-timestamp".to_owned(),
                timestamp.clone(),
                "--preview-stamp".to_owned(),
                timestamp.clone(),
            ]
        );
        let stored = read_import_metadata(root.path(), &timestamp).unwrap();
        assert_eq!(stored["source_hint"], Value::Null);
        let (task_id, followed_timestamp) = followed.borrow_mut().take().unwrap();
        assert_eq!(stored["task_id"], json!(task_id));
        assert_eq!(followed_timestamp, timestamp);
        let running = solstone_core_import::project_import_result(root.path(), &timestamp);
        assert_eq!(
            running.status,
            solstone_core_import::ProjectionStatus::Running
        );
        assert!(exit_event(&timestamp, &running).is_none());

        // The supervisor reports the importer's non-zero exit: the row is failed now, not
        // after the hour-long running bound, and the page is told so.
        assert!(
            solstone_core_import::settle_exited_import(
                root.path(),
                &timestamp,
                1,
                super::now_ms() as u64
            )
            .unwrap()
        );
        let settled = solstone_core_import::project_import_result(root.path(), &timestamp);
        assert_eq!(
            settled.status,
            solstone_core_import::ProjectionStatus::Failed
        );
        let Some(ExitEvent::Error(error)) = exit_event(&timestamp, &settled) else {
            panic!("a failed import is announced as an importer error");
        };
        assert_eq!(error.import_id, timestamp);
        assert_eq!(error.generation, Some(1));
        assert_eq!(error.attempt_id, Some(format!("{timestamp}:1")));
    }

    #[test]
    fn an_exited_import_that_recorded_its_own_success_is_announced_completed() {
        let root = TempDir::new().unwrap();
        recorded_import(root.path(), "done", "text", Outcome::Succeeded);
        let projection = solstone_core_import::project_import_result(root.path(), "done");
        let Some(ExitEvent::Completed(completed)) = exit_event("done", &projection) else {
            panic!("a recorded success is announced as completed");
        };
        assert_eq!(completed.import_id, "done");
        assert_eq!(completed.generation, projection.generation);
        assert!(completed.generation.is_some());
    }

    enum Outcome {
        Succeeded,
        Failed,
        Unconfirmed,
    }

    fn recorded_import(root: &std::path::Path, dir: &str, source_type: &str, outcome: Outcome) {
        staged(
            root,
            dir,
            Value::Object(metadata(
                root.join(format!("imports/{dir}/photo.png"))
                    .display()
                    .to_string(),
                "same-bytes",
            )),
        );
        write_manifest(&ManifestWriteRequest {
            journal_root: root,
            import_id: dir,
            source_type,
            source_hash: &SourceHash::new("same-bytes".to_owned()),
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "native",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();
        let now = super::now_ms() as u64;
        let attempt = solstone_core_import::admit_running_attempt(root, dir, now, None).unwrap();
        let (reason, expected) = match outcome {
            Outcome::Succeeded => {
                solstone_core_import::record_completed_attempt(
                    root,
                    dir,
                    attempt.generation,
                    now + 1,
                    None,
                    None,
                )
                .unwrap();
                assert_eq!(
                    solstone_core_import::project_import_result(root, dir).status,
                    solstone_core_import::ProjectionStatus::Success
                );
                return;
            }
            Outcome::Failed => (
                solstone_core_import::IMPORT_FAILED_REASON,
                solstone_core_import::ProjectionStatus::Failed,
            ),
            Outcome::Unconfirmed => (
                solstone_core_import::IMPORT_UNCONFIRMED_REASON,
                solstone_core_import::ProjectionStatus::Unconfirmed,
            ),
        };
        solstone_core_import::record_unconfirmed_attempt(
            root,
            dir,
            attempt.generation,
            now + 1,
            Some(reason.to_owned()),
            None,
        )
        .unwrap();
        assert_eq!(
            solstone_core_import::project_import_result(root, dir).status,
            expected
        );
    }

    #[test]
    fn a_failed_original_import_does_not_hold_its_bytes() {
        let hash = SourceHash::new("same-bytes".to_owned());

        for source_type in ["image", "document"] {
            let root = TempDir::new().unwrap();
            recorded_import(root.path(), "failed", source_type, Outcome::Failed);
            assert!(!manifest_exists(root.path(), &hash), "{source_type}");

            for outcome in [Outcome::Unconfirmed, Outcome::Succeeded] {
                let root = TempDir::new().unwrap();
                recorded_import(root.path(), "held", source_type, outcome);
                assert!(manifest_exists(root.path(), &hash), "{source_type}");
            }
        }

        let root = TempDir::new().unwrap();
        recorded_import(root.path(), "failed", "text", Outcome::Failed);
        assert!(manifest_exists(root.path(), &hash));
    }

    #[test]
    fn a_successful_import_holds_its_bytes_beside_a_failed_one_in_either_order() {
        let hash = SourceHash::new("same-bytes".to_owned());
        for source_type in ["image", "document"] {
            for (failed, succeeded) in [("a", "b"), ("b", "a")] {
                let root = TempDir::new().unwrap();
                recorded_import(root.path(), failed, source_type, Outcome::Failed);
                recorded_import(root.path(), succeeded, source_type, Outcome::Succeeded);
                assert!(manifest_exists(root.path(), &hash), "{source_type}");
            }
        }
    }

    #[test]
    fn a_finished_or_running_import_is_not_started_again_without_force() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/notes.md");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        let start = |force: bool| {
            let sent = Rc::new(RefCell::new(false));
            let send = Rc::clone(&sent);
            let status = start_with(
                root.path(),
                &json!({"path":path,"timestamp":"ts","force":force}),
                move |_, _, _| {
                    *send.borrow_mut() = true;
                    Ok(())
                },
                write_import_metadata,
                |_, _, _, _, _, _| {},
                |_, _| {},
                None,
            )
            .status();
            (status, *sent.borrow())
        };

        let now = super::now_ms() as u64;
        let attempt =
            solstone_core_import::admit_running_attempt(root.path(), "ts", now, None).unwrap();
        assert_eq!(start(true), (StatusCode::BAD_REQUEST, false));

        solstone_core_import::record_completed_attempt(
            root.path(),
            "ts",
            attempt.generation,
            now + 1,
            None,
            None,
        )
        .unwrap();
        assert_eq!(start(false), (StatusCode::BAD_REQUEST, false));
        assert_eq!(start(true), (StatusCode::OK, true));
    }

    fn projected(root: &std::path::Path, id: &str) -> solstone_core_import::ProjectionStatus {
        solstone_core_import::project_import_result(root, id).status
    }

    #[test]
    fn an_in_process_import_that_panics_or_stops_short_does_not_read_running() {
        use solstone_core_import::ProjectionStatus::{Failed, Running, Unconfirmed};
        let root = TempDir::new().unwrap();
        for (id, panics, ended) in [("panics", true, Failed), ("returns", false, Unconfirmed)] {
            let path = root.path().join(format!("imports/{id}/scan.pdf"));
            staged(
                root.path(),
                id,
                Value::Object(metadata(path.display().to_string(), "hash")),
            );
            let attempt = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            assert_eq!(projected(root.path(), id), Running, "{id}");
            super::run_to_end(
                root.path().to_path_buf(),
                id.to_owned(),
                attempt.generation,
                move || {
                    assert!(!panics, "the producer panicked");
                },
            )
            .join()
            .unwrap();
            assert_eq!(projected(root.path(), id), ended, "{id}");
        }
    }

    #[test]
    fn an_import_whose_producer_is_gone_reads_unconfirmed_and_starts_again() {
        use solstone_core_import::ProjectionStatus::{Running, Unconfirmed};
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/notes.md");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        // Admitted two hours ago and still held: a slow import is running, not timed out.
        let two_hours_ago = super::now_ms() as u64 - 7_200_000;
        solstone_core_import::admit_running_attempt(root.path(), "ts", two_hours_ago, None)
            .unwrap();
        assert_eq!(projected(root.path(), "ts"), Running);

        // The process running it goes away (a restart) without recording how it ended.
        solstone_core_import::release_attempt(root.path(), "ts");
        assert_eq!(projected(root.path(), "ts"), Unconfirmed);
        let response = start_with(
            root.path(),
            &json!({"path":path,"timestamp":"ts"}),
            |_, _, _| Ok(()),
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(projected(root.path(), "ts"), Running);
    }

    #[test]
    fn a_retried_import_reads_running_until_its_importer_settles_it() {
        use solstone_core_import::ProjectionStatus::{Failed, Running};
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/notes.md");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        let now = super::now_ms() as u64;
        let first =
            solstone_core_import::admit_running_attempt(root.path(), "ts", now - 5000, None)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root.path(),
            "ts",
            first.generation,
            now - 4000,
            Some(solstone_core_import::IMPORT_FAILED_REASON.to_owned()),
            None,
        )
        .unwrap();
        assert_eq!(projected(root.path(), "ts"), Failed);

        // The owner retries; the importer is queued and has not admitted its attempt yet.
        let response = start_with(
            root.path(),
            &json!({"path":path,"timestamp":"ts"}),
            |_, _, _| Ok(()),
            write_import_metadata,
            |_, _, _, _, _, _| panic!("a text file is not produced in process"),
            |_, _| {},
            None,
        );
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(projected(root.path(), "ts"), Running);

        // It exits before admitting: the retry itself failed, as a new attempt.
        assert!(
            solstone_core_import::settle_exited_import(root.path(), "ts", 1, now + 1000).unwrap()
        );
        assert_eq!(projected(root.path(), "ts"), Failed);
        let stored = read_import_metadata(root.path(), "ts").unwrap();
        assert_eq!(
            solstone_core_import::get_attempt_facts(&stored)
                .unwrap()
                .generation,
            first.generation + 1
        );
    }

    #[test]
    fn a_stored_null_hint_never_reaches_the_importer() {
        let mut stored = metadata("path".to_owned(), "hash");
        for value in [Value::Null, json!("null"), json!(7), json!(" ")] {
            stored.insert("source_hint".to_owned(), value.clone());
            assert!(
                !command("path", "ts", &stored, false).contains(&"--source".to_owned()),
                "{value}"
            );
        }
    }

    #[test]
    fn criterion_24_unreachable_bus_writes_no_task_id() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/item.txt");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        let writes = Rc::new(RefCell::new(0));
        let write_count = Rc::clone(&writes);
        let response = start_with(
            root.path(),
            &json!({"path":path,"timestamp":"ts"}),
            |_, _, _| Err(BusError::Unavailable),
            move |root, timestamp, metadata| {
                *write_count.borrow_mut() += 1;
                write_import_metadata(root, timestamp, metadata)
            },
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(*writes.borrow(), 0);
        assert!(
            read_import_metadata(root.path(), "ts")
                .unwrap()
                .get("task_id")
                .is_none()
        );
    }

    #[tokio::test]
    async fn criterion_26_metadata_failure_after_send_returns_ok_with_task_id() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/item.txt");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "hash")),
        );
        let response = start_with(
            root.path(),
            &json!({"path":path,"timestamp":"ts"}),
            |_, _, _| Ok(()),
            |_, _, _| {
                Err(ImportError::MetadataWriteFailed {
                    path: std::path::PathBuf::from("import.json"),
                    message: "disk full".to_owned(),
                })
            },
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        let task_id = body["task_id"].as_str().expect("task_id present");
        assert!(!task_id.is_empty());
        assert_eq!(
            read_import_metadata(root.path(), "ts")
                .unwrap()
                .get("task_id")
                .and_then(Value::as_str),
            Some(task_id)
        );
    }

    #[tokio::test]
    async fn criterion_27_meta_and_start_refuse_manifest_duplicate() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("imports/ts/item.txt");
        staged(
            root.path(),
            "ts",
            Value::Object(metadata(path.display().to_string(), "duplicate-hash")),
        );
        write_manifest(&ManifestWriteRequest {
            journal_root: root.path(),
            import_id: "complete",
            source_type: "text",
            source_hash: &SourceHash::new("duplicate-hash".to_owned()),
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "test",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();
        let meta = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"path":path})).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (_, meta) = response_json(meta).await;
        assert_eq!(meta["reason_code"], "invalid_operation_for_state");
        let start = start_with(
            root.path(),
            &json!({"path":path,"timestamp":"ts"}),
            |_, _, _| Ok(()),
            write_import_metadata,
            |_, _, _, _, _, _| {},
            |_, _| {},
            None,
        );
        let (_, start) = response_json(start).await;
        assert_eq!(start["reason_code"], "invalid_operation_for_state");
    }

    #[tokio::test]
    async fn meta_refuses_running_and_successful_imports_without_retargeting_metadata() {
        let root = TempDir::new().unwrap();
        let valid_pub = json!({
            "schema": "solstone.import.publication.v1",
            "imported_at": 1700000000000_u64,
            "source_type": "image",
            "status": "success",
            "segments": [],
            "files_created": []
        });
        for (timestamp, imported) in [("running", None), ("success", Some(valid_pub))] {
            let path = root.path().join(format!("imports/{timestamp}/item.txt"));
            let mut stored = metadata(path.display().to_string(), "hash");
            stored.insert("upload_timestamp".to_owned(), json!(super::now_ms()));
            if imported.is_none() {
                stored.insert("task_id".to_owned(), json!("active-task"));
            }
            staged(root.path(), timestamp, Value::Object(stored));
            if let Some(imported) = imported {
                fs::write(
                    root.path()
                        .join(format!("imports/{timestamp}/imported.json")),
                    serde_json::to_vec(&imported).unwrap(),
                )
                .unwrap();
            }
            let response = crate::routes(root.path().to_path_buf())
                .oneshot(
                    Request::post("/app/import/api/meta")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            serde_json::to_vec(&json!({"path":path,"source_hint":"retarget"}))
                                .unwrap(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            let (_, body) = response_json(response).await;
            assert_eq!(
                body["reason_code"], "invalid_operation_for_state",
                "{timestamp}"
            );
            assert_eq!(
                read_import_metadata(root.path(), timestamp).unwrap()["source_hint"],
                "right-source",
                "{timestamp} metadata remains unchanged"
            );
        }
    }

    #[tokio::test]
    async fn meta_allows_failed_publication_import_to_update_metadata() {
        let root = TempDir::new().unwrap();
        let timestamp = "failed_import";
        let path = root.path().join(format!("imports/{timestamp}/item.txt"));
        let mut stored = metadata(path.display().to_string(), "hash");
        stored.insert("upload_timestamp".to_owned(), json!(super::now_ms()));
        staged(root.path(), timestamp, Value::Object(stored));

        let failed_pub = json!({
            "schema": "solstone.import.publication.v1",
            "imported_at": 1700000000000_u64,
            "source_type": "image",
            "status": "failure",
            "segments": [],
            "files_created": []
        });
        fs::write(
            root.path()
                .join(format!("imports/{timestamp}/imported.json")),
            serde_json::to_vec(&failed_pub).unwrap(),
        )
        .unwrap();

        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"path":path,"source_hint":"retargeted"}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(
            read_import_metadata(root.path(), timestamp).unwrap()["source_hint"],
            "retargeted"
        );
    }

    #[test]
    fn inprocess_producer_request_heartbeats_every_minute() {
        let root = Path::new("/tmp/test-journal");
        let src = Path::new("/tmp/sample.png");
        let req = inprocess_producer_request(
            root,
            src,
            "20260408_120000",
            solstone_core_import::RegistrySource::Image,
            false,
            1,
            None,
            None,
        );
        assert_eq!(req.heartbeat_interval, Some(Duration::from_secs(60)));
    }

    fn assert_no_claimed_imports(root: &Path) {
        assert_save_tmp_clean(root);
        let imports_dir = root.join("imports");
        if imports_dir.exists() {
            let siblings: Vec<_> = fs::read_dir(&imports_dir)
                .unwrap()
                .flatten()
                .filter(|e| e.file_name() != SAVE_TMP_DIR)
                .collect();
            assert!(
                siblings.is_empty(),
                "expected no claimed import directories, found: {:?}",
                siblings.iter().map(|e| e.path()).collect::<Vec<_>>()
            );
        }
    }

    #[tokio::test]
    async fn save_records_context_and_applies_only_known_owner_choices() {
        let root = TempDir::new().unwrap();
        let context = json!({"setting":"field notes","timestamp":"20261105_094500","future":{"source_hint":"other"}});
        let (boundary, file) =
            multipart_upload_bytes("from-host", "notes.txt", "text/plain", b"notes");
        let mut body = Vec::new();
        for (name, value) in [
            ("context", context.to_string()),
            ("area", "quick".to_owned()),
            ("imported_via", "linux".to_owned()),
        ] {
            write!(
                &mut body,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .unwrap();
        }
        body.extend(file);
        let request = Request::post("/app/import/api/save")
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap();
        let (status, reply) = response_json(
            crate::routes(root.path().to_owned())
                .oneshot(request)
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{reply}");
        let stored =
            read_import_metadata(root.path(), reply["timestamp"].as_str().unwrap()).unwrap();
        assert_eq!(stored["context"], context);
        assert_eq!(stored["area"], "quick");
        assert_eq!(stored["source_timestamp"], "20261105_094500");
        assert_eq!(stored["setting"], "field notes");
        assert_eq!(stored["imported_via"], "linux");
        assert_eq!(super::source_hint(&stored), None);
    }

    fn multipart_upload_bytes(
        client_item_id: &str,
        filename: &str,
        content_type: &str,
        bytes: &[u8],
    ) -> (String, Vec<u8>) {
        let boundary = "testboundary123";
        let mut body = Vec::new();
        write!(
            &mut body,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{client_item_id}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .unwrap();
        body.extend_from_slice(bytes);
        write!(&mut body, "\r\n--{boundary}--\r\n").unwrap();
        (boundary.to_owned(), body)
    }

    #[tokio::test]
    async fn a_photo_keeps_its_own_date_whatever_its_name_says() {
        let root = TempDir::new().unwrap();
        let save = |via: &'static str, item: &'static str, exif: &'static str| {
            let root = root.path().to_path_buf();
            async move {
                let (boundary, upload) = multipart_upload_bytes(
                    item,
                    "20190304_120000.jpg",
                    "image/jpeg",
                    &make_test_jpeg_app1(exif, exif),
                );
                let mut body = Vec::new();
                write!(
                    &mut body,
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"imported_via\"\r\n\r\n{via}\r\n"
                )
                .unwrap();
                body.extend_from_slice(&upload);
                let request = Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap();
                let (status, saved) =
                    response_json(crate::routes(root).oneshot(request).await.unwrap()).await;
                assert_eq!(status, StatusCode::OK, "{saved}");
                saved
            }
        };

        let photo = save("mobile_photos", "photo", "2026:05:10 14:30:00").await;
        let id = photo["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(stored["source_timestamp"], "20260510_143000");
        assert_eq!(stored["detected_timestamp"], "20260510_143000");
        assert_eq!(stored["timestamp_detection_method"], "deterministic");
        assert!(!stored.contains_key("owner_timestamp"));
        assert_eq!(stored["original_filename"], "20190304_120000.jpg");
        assert_eq!(stored["source"], "image");
        assert!(
            root.path()
                .join("imports")
                .join(id)
                .join("20190304_120000.jpg")
                .is_file()
        );

        // Every door dates a photo from its EXIF, never from a conflicting filename.
        let shared = save("mobile_share", "shared", "2026:05:11 14:30:00").await;
        let id = shared["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(stored["source_timestamp"], "20260511_143000");
        assert_eq!(stored["detected_timestamp"], "20260511_143000");
        assert_eq!(stored["timestamp_detection_method"], "deterministic");
        assert!(!stored.contains_key("owner_timestamp"));

        let web = save("web_dashboard", "web", "2026:05:12 14:30:00").await;
        let id = web["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(stored["source_timestamp"], "20260512_143000");
        assert_eq!(stored["timestamp_detection_method"], "deterministic");
    }

    #[tokio::test]
    async fn save_and_save_path_refuse_heic_and_heif_uploads() {
        let root = TempDir::new().unwrap();
        for (filename, content_type, item) in [
            ("IMG_0001.HEIC", "image/heic", "heic-item"),
            ("IMG_0002.heif", "application/octet-stream", "heif-item"),
            ("mystery.bin", "image/heic", "heic-mime-item"),
        ] {
            let (boundary, upload) =
                multipart_upload_bytes(item, filename, content_type, b"fake heic bytes");
            let request = Request::post("/app/import/api/save")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(upload))
                .unwrap();
            let (status, body) = response_json(
                crate::routes(root.path().to_path_buf())
                    .oneshot(request)
                    .await
                    .unwrap(),
            )
            .await;
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{filename}: {body}"
            );
            assert_eq!(body["reason_code"], "unsupported_image_format");
        }

        let heic_file = root.path().join("photo.heic");
        fs::write(&heic_file, b"fake heic bytes").unwrap();
        let request = Request::post("/app/import/api/save-path")
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"client_item_id": "heic-path", "path": heic_file}).to_string(),
            ))
            .unwrap();
        let (status, body) = response_json(
            crate::routes(root.path().to_path_buf())
                .oneshot(request)
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["reason_code"], "unsupported_image_format");
    }

    #[tokio::test]
    async fn save_persists_photo_caption_and_captured_at_with_offset() {
        let root = TempDir::new().unwrap();
        let (boundary, upload) = multipart_upload_bytes(
            "captioned-photo",
            "20261119_120000.jpg",
            "image/jpeg",
            b"\xff\xd8\xff\xd9",
        );
        let mut body = Vec::new();
        write!(
            &mut body,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"imported_via\"\r\n\r\nmobile_share\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"caption\"\r\n\r\nsunset from the porch\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"captured_at\"\r\n\r\n2026-11-12T08:30:00+09:00\r\n"
        )
        .unwrap();
        body.extend_from_slice(&upload);
        let request = Request::post("/app/import/api/save")
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap();
        let (status, saved) = response_json(
            crate::routes(root.path().to_path_buf())
                .oneshot(request)
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        let id = saved["timestamp"].as_str().unwrap();
        let stored = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(stored["source_timestamp"], "20261112_083000");
        assert_eq!(stored["timestamp_detection_method"], "deterministic");
        assert_eq!(stored["capture_utc_offset_seconds"], 32400);
        assert_eq!(stored["caption"], "sunset from the porch");
        assert_eq!(stored["captured_at"], "2026-11-12T08:30:00+09:00");
    }

    #[tokio::test]
    async fn same_second_burst_photo_verifies_preview_with_bumped_staging_id() {
        let root = TempDir::new().unwrap();
        let app = crate::routes(root.path().to_path_buf());
        let save_photo = |cid: &str, bytes: &[u8]| {
            let (boundary, upload) = multipart_upload_bytes(cid, "burst.jpg", "image/jpeg", bytes);
            let mut body = Vec::new();
            write!(
                &mut body,
                "--{boundary}\r\nContent-Disposition: form-data; name=\"captured_at\"\r\n\r\n2026-11-12T08:30:00+09:00\r\n"
            )
            .unwrap();
            body.extend_from_slice(&upload);
            Request::post("/app/import/api/save")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap()
        };

        let (s1, first) = response_json(
            app.clone()
                .oneshot(save_photo("burst-1", b"\xff\xd8\xff\xfe\x00\x04aa\xff\xd9"))
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s1, StatusCode::OK, "{first}");
        assert_eq!(first["timestamp"], "20261112_083000");

        let (s2, second) = response_json(
            app.clone()
                .oneshot(save_photo("burst-2", b"\xff\xd8\xff\xfe\x00\x04bb\xff\xd9"))
                .await
                .unwrap(),
        )
        .await;
        assert_eq!(s2, StatusCode::OK, "{second}");
        let bumped_id = second["timestamp"].as_str().unwrap();
        assert_eq!(bumped_id, "20261112_083001");
        let second_path = second["path"].as_str().unwrap();

        let produced = std::sync::Arc::new(std::sync::Mutex::new(Vec::<(PathBuf, String)>::new()));
        let produced_ref = std::sync::Arc::clone(&produced);
        let plan = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(
            move |_path, _options, _meta| {
                Box::pin(async move {
                    Ok(json!({"schema": "solstone.import.size.v1", "recordings": 1}))
                })
            },
        ));
        let seams = StartSeams {
            produce: Some(std::sync::Arc::new(std::sync::Mutex::new(Box::new(
                move |_r, src: PathBuf, id: String, _src_type, _force, _gen| {
                    produced_ref.lock().unwrap().push((src, id));
                },
            )))),
            ..Default::default()
        };
        let start_res = run_start(
            root.path(),
            json!({"path": second_path, "timestamp": bumped_id}),
            plan,
            seams,
        )
        .await;
        let (sp, started) = response_json(start_res).await;
        assert_eq!(sp, StatusCode::OK, "{started}");
        assert_eq!(produced.lock().unwrap().len(), 1);
        let (produced_src, produced_id) = produced.lock().unwrap()[0].clone();
        assert_eq!(produced_id, bumped_id);

        let stored = read_import_metadata(root.path(), bumped_id).unwrap();
        assert_eq!(stored["source_timestamp"], "20261112_083000");
        assert!(stored.get("owner_timestamp").is_none());
        assert_eq!(stored["capture_utc_offset_seconds"], 32400);
        let token = stored["preview"]["token"].as_str().unwrap();

        let expected = super::expected_inprocess_preview_timestamp(&stored, bumped_id);
        assert_eq!(expected, bumped_id);
        solstone_core_import::snapshot::verify_preview(
            root.path(),
            &produced_src,
            token,
            expected,
            false,
            None,
            None,
        )
        .expect("collision-bumped staging id must verify its own preview cleanly");
    }

    fn strava_card_upload(client_item_id: &str, bytes: &[u8]) -> (String, Vec<u8>) {
        let boundary = "testboundary123";
        let mut body = Vec::new();
        write!(
            &mut body,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"source_hint\"\r\n\r\nstrava\r\n"
        )
        .unwrap();
        let (_, upload) =
            multipart_upload_bytes(client_item_id, "export.zip", "application/zip", bytes);
        body.extend_from_slice(&upload);
        (boundary.to_owned(), body)
    }

    #[tokio::test]
    async fn old_blogs_card_routes_a_blogger_takeout_to_product_review() {
        let root = TempDir::new().unwrap();
        let xml=br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>diary</id><entry><id>1</id><b:type>POST</b:type><published>2010-01-01T00:00:00Z</published><content>first entry</content></entry></feed>"#;
        let zip = make_zip_bytes("Takeout/Blogger/Blogs/diary/feed.atom", xml);
        let (boundary, upload) =
            multipart_upload_bytes("blog-upload", "takeout.zip", "application/zip", &zip);
        let mut body=format!("--{boundary}\r\nContent-Disposition: form-data; name=\"source_hint\"\r\n\r\nold_blogs\r\n").into_bytes();
        body.extend(upload);
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, reply) = response_json(response).await;
        assert_eq!(status, StatusCode::OK, "{reply}");
        let id = reply["timestamp"].as_str().unwrap();
        let meta = read_import_metadata(root.path(), id).unwrap();
        assert_eq!(meta["source_hint"], "google_takeout");
        assert_eq!(meta["confirmation_required"], true);
        assert_eq!(
            meta["bulk_selection"],
            json!({"product":"no","blog_product":"yes"})
        );
        assert!(!root.path().join("chronicle").exists());
    }

    #[tokio::test]
    async fn the_strava_card_takes_a_strava_download_and_takes_it_again() {
        let root = TempDir::new().unwrap();
        let zip = make_zip_bytes("activities.csv", b"Activity ID,Activity Date\n1,2\n");
        for item in ["card-1", "card-2"] {
            let (boundary, body) = strava_card_upload(item, &zip);
            let resp = crate::routes(root.path().to_path_buf())
                .oneshot(
                    Request::post("/app/import/api/save")
                        .header(
                            "content-type",
                            format!("multipart/form-data; boundary={boundary}"),
                        )
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap();
            let (status, json) = response_json(resp).await;
            assert_eq!(status, StatusCode::OK, "{item}: {json}");
            // A finished Strava run records a manifest with the download's hash; the
            // same download is still taken, because importing it again is how a
            // deleted import comes back.
            let download = root.path().join("download.zip");
            std::fs::write(&download, &zip).unwrap();
            let hash = hash_source(&download).unwrap();
            std::fs::remove_file(&download).unwrap();
            let manifest_dir = root.path().join("imports").join("20260801_000000");
            std::fs::create_dir_all(&manifest_dir).unwrap();
            std::fs::write(
                manifest_dir.join("manifest.json"),
                serde_json::json!({"source_hash": hash.as_str(), "source_type": "strava"})
                    .to_string(),
            )
            .unwrap();
            assert!(manifest_exists(root.path(), &hash));
        }
    }

    #[test]
    fn terminal_strava_cleanup_covers_preflight_failure_without_removing_history() {
        let root = TempDir::new().unwrap();
        let id = "20261011_120000";
        let directory = root.path().join("imports").join(id);
        std::fs::create_dir_all(&directory).unwrap();
        let source = directory.join("export.zip");
        std::fs::write(&source, b"download").unwrap();
        write_import_metadata(
            root.path(),
            id,
            json!({"source_hint":"strava","file_path":source})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        let snapshot = solstone_core_import::snapshot::create(root.path(), id, &source).unwrap();
        let copy = directory.join(&snapshot.relative);
        snapshot.persist();
        super::discard_terminal_strava_download(root.path(), id);
        assert!(
            source.exists(),
            "pending uploads remain available to preview"
        );
        let attempt =
            solstone_core_import::record_running_attempt(root.path(), id, super::now_ms() as u64)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root.path(),
            id,
            attempt.generation,
            super::now_ms() as u64,
            Some("preflight failed".to_owned()),
            None,
        )
        .unwrap();
        super::announce_exit(root.path(), id, None);
        assert!(!source.exists());
        assert!(!copy.exists());
        assert!(directory.join("import.json").exists());
    }

    #[test]
    fn a_command_line_run_that_finished_the_cards_import_meanwhile_isnt_overwritten() {
        let root = TempDir::new().unwrap();
        let id = "20261011_120000";
        let dir = root.path().join("imports").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        write_import_metadata(
            root.path(),
            id,
            json!({"source_hint": "apple_health", "file_path": dir.join("export.zip")})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        // A command-line run admits and finishes on it while the page's start
        // is queued; the page's queued task id is the newer write.
        let now = super::now_ms() as u64;
        let attempt = solstone_core_import::record_running_attempt(root.path(), id, now).unwrap();
        solstone_core_import::record_completed_attempt(
            root.path(),
            id,
            attempt.generation,
            now + 1,
            None,
            None,
        )
        .unwrap();
        solstone_core_import::metadata::record_queued_task(root.path(), id, &(now + 2).to_string())
            .unwrap();
        // The page's importer then exits refused ("already run").
        super::settle_exit_record(root.path(), id, 1, true);
        let metadata = read_import_metadata(root.path(), id).unwrap();
        match solstone_core_import::metadata::read_attempt_facts(&metadata) {
            solstone_core_import::metadata::AttemptRead::Present(facts) => {
                assert_eq!(
                    facts.generation, attempt.generation,
                    "no attempt written over it"
                );
                assert_eq!(
                    facts.state,
                    solstone_core_import::metadata::AttemptState::Completed
                );
            }
            other => panic!("{other:?}"),
        }
        assert_ne!(
            solstone_core_import::project_import_result(root.path(), id).status,
            solstone_core_import::ProjectionStatus::Running,
            "it reads as that run left it"
        );
        // Another source's exit settles as it always has.
        let other = "20261011_130000";
        std::fs::create_dir_all(root.path().join("imports").join(other)).unwrap();
        write_import_metadata(
            root.path(),
            other,
            json!({"source_hint": "strava"}).as_object().unwrap(),
        )
        .unwrap();
        solstone_core_import::metadata::record_queued_task(root.path(), other, &now.to_string())
            .unwrap();
        super::settle_exit_record(root.path(), other, 1, false);
        assert!(matches!(
            solstone_core_import::metadata::read_attempt_facts(
                &read_import_metadata(root.path(), other).unwrap()
            ),
            solstone_core_import::metadata::AttemptRead::Present(_)
        ));
    }

    #[test]
    fn an_ended_apple_health_upload_goes_at_once_and_a_live_one_stays() {
        let root = TempDir::new().unwrap();
        let stage = |id: &str| {
            let dir = root.path().join("imports").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            let upload = dir.join("export.zip");
            std::fs::write(&upload, b"zip").unwrap();
            write_import_metadata(
                root.path(),
                id,
                json!({"source_hint": "apple_health", "file_path": upload, "original_filename": "export.zip"})
                    .as_object()
                    .unwrap(),
            )
            .unwrap();
            upload
        };
        let now = super::now_ms() as u64;
        let ended = stage("20261011_120000");
        let attempt =
            solstone_core_import::record_running_attempt(root.path(), "20261011_120000", now)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root.path(),
            "20261011_120000",
            attempt.generation,
            now,
            None,
            None,
        )
        .unwrap();
        let live = stage("20261011_130000");
        solstone_core_import::record_running_attempt(root.path(), "20261011_130000", now).unwrap();
        let refused = stage("20261011_140000");
        solstone_core_import_sources::body_status::record(
            root.path(),
            "20261011_140000",
            "facet",
            1,
        );
        let unstarted = stage("20261011_150000");
        super::sweep_ended_apple_uploads(root.path());
        assert!(
            !ended.exists(),
            "an ended import's upload goes, within the hour"
        );
        assert!(
            live.exists(),
            "a run that holds its import keeps its upload"
        );
        assert!(!refused.exists(), "a refused start's upload goes");
        assert!(
            refused
                .with_file_name(solstone_core_import_sources::body_status::STOP_FILE)
                .exists(),
            "and its words stay"
        );
        assert!(
            unstarted.exists(),
            "an upload not yet started waits for its start"
        );
        super::sweep_abandoned_strava_uploads(root.path());
        assert!(
            live.exists() && unstarted.exists(),
            "the start-up sweep agrees"
        );
        solstone_core_import::metadata::release_attempt(root.path(), "20261011_130000");
    }

    #[test]
    fn a_strava_upload_left_unstarted_for_an_hour_is_removed() {
        let root = TempDir::new().unwrap();
        let stage = |id: &str, hint: &str, age_secs: u64| {
            let dir = root.path().join("imports").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("export.zip"), b"zip").unwrap();
            std::fs::write(
                dir.join("import.json"),
                serde_json::json!({"source_hint": hint, "original_filename": "export.zip"})
                    .to_string(),
            )
            .unwrap();
            let when = std::time::SystemTime::now() - Duration::from_secs(age_secs);
            filetime::set_file_mtime(&dir, filetime::FileTime::from_system_time(when)).unwrap();
            dir
        };
        let abandoned = stage("20260801_000000", "strava", 2 * 60 * 60);
        let fresh = stage("20260801_010000", "strava", 60);
        let other = stage("20260801_020000", "chatgpt", 2 * 60 * 60);
        super::sweep_abandoned_strava_uploads(root.path());
        assert!(
            !abandoned.exists(),
            "an abandoned Strava upload is not kept"
        );
        assert!(fresh.is_dir(), "an upload still within its hour stays");
        assert!(other.is_dir(), "other sources are untouched");
    }

    fn make_zip_bytes(entry_path: &str, contents: &[u8]) -> Vec<u8> {
        let mut cur = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cur);
            zip.start_file(entry_path, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(contents).unwrap();
            zip.finish().unwrap();
        }
        cur.into_inner()
    }

    #[tokio::test]
    async fn generic_zip_has_an_independent_review_after_an_explicit_calendar_delivery() {
        let root = TempDir::new().unwrap();
        let mut bytes = std::io::Cursor::new(Vec::new());
        {
            let mut archive = zip::ZipWriter::new(&mut bytes);
            for (name, contents) in [
                (
                    "Calendar.ics",
                    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VCALENDAR",
                ),
                (
                    "Memories.json",
                    r#"{"metadata":{"version":"1.0"},"entries":[{"uuid":"00000000000000000000000000000001","isPinned":true,"creationDate":"2025-01-02T12:00:00Z","text":"a note"}]}"#,
                ),
            ] {
                archive
                    .start_file(name, zip::write::SimpleFileOptions::default())
                    .unwrap();
                archive.write_all(contents.as_bytes()).unwrap();
            }
            archive.finish().unwrap();
        }
        let mut ids = Vec::new();
        for (item, hint, expected) in [
            ("calendar", Some("ics"), "ics"),
            ("generic", None, "day_one"),
            ("calendar-again", Some("ics"), "ics"),
        ] {
            let (boundary, upload) =
                multipart_upload_bytes(item, "mixed.zip", "application/zip", bytes.get_ref());
            let mut body = Vec::new();
            if let Some(hint) = hint {
                write!(&mut body,"--{boundary}\r\nContent-Disposition: form-data; name=\"source_hint\"\r\n\r\n{hint}\r\n").unwrap();
            }
            body.extend(upload);
            let reply = crate::routes(root.path().into())
                .oneshot(
                    Request::post("/app/import/api/save")
                        .header(
                            "content-type",
                            format!("multipart/form-data; boundary={boundary}"),
                        )
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap();
            let (status, body) = response_json(reply).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["metadata"]["source_hint"], expected, "{body}");
            ids.push(body["timestamp"].clone());
            if expected == "day_one" {
                let stored =
                    read_import_metadata(root.path(), body["timestamp"].as_str().unwrap()).unwrap();
                assert_eq!(stored["confirmation_required"], true);
                assert!(!root.path().join("chronicle").exists());
            }
        }
        assert_ne!(ids[0], ids[1]);
        assert_eq!(ids[0], ids[2]);
    }

    #[tokio::test]
    async fn save_door_strava_refusals_and_controls() {
        let root = TempDir::new().unwrap();
        let zip1 = make_zip_bytes("activities.csv", b"dummy");
        let (boundary, body) =
            multipart_upload_bytes("item-1", "export.zip", "application/zip", &zip1);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        assert_eq!(json["metadata"]["source_hint"], "strava");

        let root = TempDir::new().unwrap();
        let zip2 = make_zip_bytes("export_1/activities.csv", b"dummy");
        let (boundary, body) =
            multipart_upload_bytes("item-2", "export_nested.zip", "application/zip", &zip2);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        assert_eq!(json["metadata"]["source_hint"], "strava");

        let root = TempDir::new().unwrap();
        let (boundary, body) = multipart_upload_bytes(
            "item-3",
            "workouts.csv",
            "text/csv",
            b"Activity ID,Activity Date\n1,2\n",
        );
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        assert_eq!(json["metadata"]["source_hint"], "strava");

        let root = TempDir::new().unwrap();
        let (boundary, body) = multipart_upload_bytes(
            "item-4",
            "activities.csv",
            "text/csv",
            b"Title,Body\nNote,Content\n",
        );
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        assert_eq!(json["metadata"]["source_hint"], "strava");

        let root = TempDir::new().unwrap();
        let boundary = "paste-boundary";
        let paste_body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\npaste-1\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nActivity ID,Activity Date\r\n1,2026-01-01\r\n--{boundary}--\r\n"
        );
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(paste_body, boundary))
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(json["reason_code"], "strava_download");
        assert_no_claimed_imports(root.path());

        let root = TempDir::new().unwrap();
        let zip_bytes = make_zip_bytes("activities.csv", b"dummy");
        let temp_zip_path = root.path().join("source_for_hash.zip");
        fs::write(&temp_zip_path, &zip_bytes).unwrap();
        let hash = hash_source(&temp_zip_path).unwrap();
        let manifest_dir = root.path().join("imports/20260101_100000");
        fs::create_dir_all(&manifest_dir).unwrap();
        fs::write(
            manifest_dir.join("manifest.json"),
            serde_json::to_vec(&json!({
                "source_hash": hash.as_str(),
                "source_type": "ics",
                "import_id": "20260101_100000"
            }))
            .unwrap(),
        )
        .unwrap();
        let (boundary, body) =
            multipart_upload_bytes("item-order", "export.zip", "application/zip", &zip_bytes);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{json}");
        assert_eq!(json["metadata"]["source_hint"], "strava");

        let root = TempDir::new().unwrap();
        let (boundary, body) =
            multipart_upload_bytes("ctrl-upload", "note.txt", "text/plain", b"regular text");
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "staged");
        let ts = json["timestamp"].as_str().unwrap();
        assert!(root.path().join("imports").join(ts).is_dir());

        let root = TempDir::new().unwrap();
        let boundary = "paste-ctrl";
        let paste_body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\npaste-ctrl\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nJust some notes\r\n--{boundary}--\r\n"
        );
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(paste_body, boundary))
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "staged");
        let ts = json["timestamp"].as_str().unwrap();
        assert!(root.path().join("imports").join(ts).is_dir());
    }

    #[tokio::test]
    async fn save_path_door_cases() {
        let root = TempDir::new().unwrap();
        let local_zip = root.path().join("owner_export.zip");
        let zip_bytes = make_zip_bytes("activities.csv", b"owner data");
        fs::write(&local_zip, &zip_bytes).unwrap();
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p1","path":local_zip}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(json["reason_code"], "strava_download");
        assert_no_claimed_imports(root.path());
        assert_eq!(fs::read(&local_zip).unwrap(), zip_bytes);

        let root = TempDir::new().unwrap();
        let local_dir = root.path().join("strava_folder");
        fs::create_dir_all(&local_dir).unwrap();
        let csv_path = local_dir.join("activities.csv");
        let csv_bytes = b"Activity ID,Activity Date\n1,2026-01-01\n";
        fs::write(&csv_path, csv_bytes).unwrap();
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p2","path":local_dir}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(json["reason_code"], "strava_download");
        assert_no_claimed_imports(root.path());
        assert_eq!(fs::read(&csv_path).unwrap(), csv_bytes);

        let root = TempDir::new().unwrap();
        let local_file = root.path().join("notes.txt");
        fs::write(&local_file, b"regular note").unwrap();
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p3","path":local_file}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "staged");
        let ts = json["timestamp"].as_str().unwrap();
        assert!(root.path().join("imports").join(ts).is_dir());

        let root = TempDir::new().unwrap();
        let vault_dir = root.path().join("vault");
        fs::create_dir_all(vault_dir.join("notes")).unwrap();
        fs::write(vault_dir.join("notes/activities.csv"), b"Title,Body\n1,2\n").unwrap();
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p4","path":vault_dir}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "staged");
        let ts = json["timestamp"].as_str().unwrap();
        assert!(root.path().join("imports").join(ts).is_dir());
    }

    /// The phone's share sheet saves an item, then starts it with `{path, timestamp}` alone: it
    /// has no size step and sends no preview token. The journal previews that start itself and
    /// admits it, for an image (imported in process) and an audio file (queued for the importer),
    /// and either way the import reads the private copy the preview is bound to.
    #[cfg(all(unix, feature = "full-tests"))]
    #[tokio::test]
    async fn a_phone_share_starts_without_a_preview_token() {
        let root = crate::test_support::phase_root("empty");
        let tools = TempDir::new().unwrap();
        let planner = tools.path().join("solstone-core");
        fs::write(
            &planner,
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$0.args\"\nprintf '%s\\n' '{\"schema\":\"solstone.import.size.v1\",\"recordings\":1,\"days\":1,\"skipped\":0,\"other_units\":null}'\n",
        )
        .unwrap();
        fs::set_permissions(&planner, fs::Permissions::from_mode(0o700)).unwrap();
        for (filename, content_type, item) in [
            (
                "IMG_4821.png",
                "image/png",
                "6f1c2a52-0d8e-4c55-9d38-2f3b8a1e0001",
            ),
            (
                "Voice Memo 12.m4a",
                "audio/mp4",
                "6f1c2a52-0d8e-4c55-9d38-2f3b8a1e0002",
            ),
        ] {
            let boundary = "phone-share";
            let body = format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"imported_via\"\r\n\r\nmobile_share\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\n{item}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n{filename} bytes\r\n--{boundary}--\r\n"
            );
            let response = crate::routes(root.path().to_path_buf())
                .oneshot(multipart_save(body, boundary))
                .await
                .unwrap();
            let (status, saved) = response_json(response).await;
            assert_eq!(status, StatusCode::OK, "{filename}: {saved}");
            let path = saved["path"].as_str().unwrap().to_owned();
            let timestamp = saved["timestamp"].as_str().unwrap().to_owned();

            // What `start` runs, with the planner, the queue and the in-process importer stood in.
            let data = crate::preview::validate_start(
                root.path(),
                json!({"path": path, "timestamp": timestamp}),
                crate::preview::PreviewPlan::Program(&planner),
            )
            .await
            .unwrap_or_else(|error| panic!("{filename}: {}", error.detail()));
            let planned = fs::read_to_string(tools.path().join("solstone-core.args")).unwrap();
            let planned_as = planned.lines().skip_while(|arg| *arg != "--source").nth(1);
            let expected = (content_type == "image/png").then_some("image");
            assert_eq!(planned_as, expected, "{filename}: {planned}");
            let queued = Rc::new(RefCell::new(Vec::new()));
            let produced = Rc::new(RefCell::new(None));
            let (queue, producer) = (Rc::clone(&queued), Rc::clone(&produced));
            let response = start_with(
                root.path(),
                &data,
                move |_, _, cmd| {
                    *queue.borrow_mut() = cmd.to_vec();
                    Ok(())
                },
                write_import_metadata,
                move |_, source, _, kind, _, _| *producer.borrow_mut() = Some((source, kind)),
                |_, _| {},
                None,
            );
            assert_eq!(response.status(), StatusCode::OK, "{filename}");

            let preview = read_import_metadata(root.path(), &timestamp).unwrap()["preview"].clone();
            let snapshot = root
                .path()
                .join("imports")
                .join(&timestamp)
                .join(preview["relative"].as_str().unwrap());
            assert_ne!(snapshot, Path::new(&path));
            assert_eq!(
                fs::read_to_string(&snapshot).unwrap(),
                format!("{filename} bytes")
            );
            if content_type == "image/png" {
                assert_eq!(
                    *produced.borrow(),
                    Some((snapshot, solstone_core_import::RegistrySource::Image))
                );
                assert!(queued.borrow().is_empty());
            } else {
                let cmd = queued.borrow().clone();
                assert_eq!(cmd[3], snapshot.display().to_string());
                let token = preview["token"].as_str().unwrap();
                assert!(
                    cmd.windows(2)
                        .any(|pair| pair[0] == "--preview-token" && pair[1] == token)
                );
                assert!(produced.borrow().is_none());
            }
        }
        assert!(!root.path().join("chronicle").exists());
    }

    fn composition_fixture_with_id(id: &str) -> (TempDir, Value) {
        let root = TempDir::new().unwrap();
        let dir = root.path().join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("notes.txt");
        fs::write(&source, "note content").unwrap();
        let hash = solstone_core_import::hash_source(&source)
            .unwrap()
            .as_str()
            .to_owned();
        let mut metadata = json!({
            "file_path": source,
            "source_hash": hash,
            "import_id": id,
            "user_timestamp": id,
            "source_timestamp": id,
        })
        .as_object()
        .unwrap()
        .clone();
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, id).unwrap();
        write_import_metadata(root.path(), id, &metadata).unwrap();
        (
            root,
            json!({"path": source, "timestamp": id, "import_id": id}),
        )
    }

    fn composition_fixture() -> (TempDir, Value) {
        composition_fixture_with_id("20261019_120000")
    }

    fn composition_image_fixture_with_id(id: &str) -> (TempDir, Value) {
        let root = TempDir::new().unwrap();
        let dir = root.path().join("imports").join(id);
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("photo.jpg");
        fs::write(
            &source,
            b"\xff\xd8\xff\xe0\x00\x10JFIF\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00\xff\xdb",
        )
        .unwrap();
        let hash = solstone_core_import::hash_source(&source)
            .unwrap()
            .as_str()
            .to_owned();
        let mut metadata = json!({
            "file_path": source,
            "source_hash": hash,
            "import_id": id,
            "user_timestamp": id,
            "source_timestamp": id,
            "source_hint": "image",
        })
        .as_object()
        .unwrap()
        .clone();
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata, id).unwrap();
        write_import_metadata(root.path(), id, &metadata).unwrap();
        (
            root,
            json!({"path": source, "timestamp": id, "import_id": id}),
        )
    }

    fn immediate_plan(recordings: usize) -> crate::preview::PreviewPlan<'static> {
        crate::preview::PreviewPlan::Stub(std::sync::Arc::new(move |_path, _options, _meta| {
            Box::pin(async move {
                Ok(json!({
                    "schema": "solstone.import.size.v1",
                    "recordings": recordings,
                }))
            })
        }))
    }

    fn mock_send<F>(f: F) -> SendSeam
    where
        F: FnMut(&Path, &str, &[String]) -> Result<(), BusError> + Send + 'static,
    {
        std::sync::Arc::new(std::sync::Mutex::new(Box::new(f)))
    }

    fn noop_send_seams() -> StartSeams {
        StartSeams {
            send: Some(mock_send(|_r, _t, _c| Ok(()))),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn bulk_start_requires_review_and_rejects_a_different_plan_with_equal_counts() {
        let (root, mut request) = composition_fixture();
        let id = request["import_id"].as_str().unwrap().to_owned();
        let mut metadata = read_import_metadata(root.path(), &id).unwrap();
        metadata.insert("confirmation_required".into(), json!(true));
        metadata.insert("source_hint".into(), json!("day_one"));
        write_import_metadata(root.path(), &id, &metadata).unwrap();
        let planner = |digit: char| {
            crate::preview::PreviewPlan::Stub(std::sync::Arc::new(move |_, _, _| {
                Box::pin(async move {
                    Ok(
                        json!({"schema":"solstone.import.size.v1","entries":1,"recordings":1,"days":1,"estimated_thoughts":1,"plan_digest":digit.to_string().repeat(64)}),
                    )
                })
            }))
        };
        let result = run_start(
            root.path(),
            request.clone(),
            planner('a'),
            noop_send_seams(),
        )
        .await;
        let (status, body) = response_json(result).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["kind"], "confirmation_required");
        assert_eq!(body["import_id"], id);
        assert!(
            !read_import_metadata(root.path(), &id)
                .unwrap()
                .contains_key("preview")
        );
        let mut reviewed =
            crate::preview::validate_start(root.path(), request.clone(), planner('a'))
                .await
                .unwrap();
        request["preview_token"] = reviewed["preview_token"].take();
        let stale = run_start(root.path(), request, planner('b'), noop_send_seams()).await;
        assert_eq!(stale.status(), StatusCode::CONFLICT);
        assert!(!root.path().join("chronicle").exists());
    }

    #[tokio::test]
    async fn daylio_web_current_token_409_regression() {
        let (root, mut request) = composition_fixture();
        let id = request["import_id"].as_str().unwrap().to_owned();
        let mut metadata = read_import_metadata(root.path(), &id).unwrap();
        metadata.insert("confirmation_required".into(), json!(true));
        metadata.insert("source_hint".into(), json!("daylio"));
        write_import_metadata(root.path(), &id, &metadata).unwrap();

        let plan_digest = "a".repeat(64);
        let digest_clone = plan_digest.clone();
        let planner = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(move |_, _, _| {
            let pd = digest_clone.clone();
            Box::pin(async move {
                Ok(json!({
                    "schema": "solstone.import.size.v1",
                    "entries": 2,
                    "recordings": 1,
                    "days": 1,
                    "estimated_thoughts": 1,
                    "ready": true,
                    "plan_digest": pd,
                    "review_lines": ["2 entries to add."],
                    "window_snapshots": {
                        "20260407/091500_300": "absent"
                    }
                }))
            })
        }));

        let preview1 =
            crate::preview::validate_start(root.path(), request.clone(), planner.clone())
                .await
                .unwrap();
        let token1 = preview1["preview_token"].as_str().unwrap().to_owned();

        let preview2 =
            crate::preview::validate_start(root.path(), request.clone(), planner.clone())
                .await
                .unwrap();
        let token2 = preview2["preview_token"].as_str().unwrap().to_owned();

        assert_eq!(token1, token2);

        request["preview_token"] = json!(token1);
        let start_res = run_start(root.path(), request, planner, noop_send_seams()).await;
        let status = start_res.status();
        assert_ne!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn daylio_web_staging_and_start_lifecycle() {
        let (root, mut request) = composition_fixture();
        let id = request["import_id"].as_str().unwrap().to_owned();
        let mut metadata = read_import_metadata(root.path(), &id).unwrap();
        metadata.insert("confirmation_required".into(), json!(true));
        metadata.insert("source_hint".into(), json!("daylio"));
        write_import_metadata(root.path(), &id, &metadata).unwrap();
        let planner = |digit: char| {
            crate::preview::PreviewPlan::Stub(std::sync::Arc::new(move |_, _, _| {
                Box::pin(async move {
                    Ok(
                        json!({"schema":"solstone.import.size.v1","entries":2,"recordings":1,"days":1,"estimated_thoughts":1,"plan_digest":digit.to_string().repeat(64)}),
                    )
                })
            }))
        };
        let result = run_start(
            root.path(),
            request.clone(),
            planner('a'),
            noop_send_seams(),
        )
        .await;
        let (status, body) = response_json(result).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["kind"], "confirmation_required");
        assert_eq!(body["import_id"], id);

        let mut reviewed =
            crate::preview::validate_start(root.path(), request.clone(), planner('a'))
                .await
                .unwrap();
        request["preview_token"] = reviewed["preview_token"].take();
        let stale = run_start(root.path(), request, planner('b'), noop_send_seams()).await;
        assert_eq!(stale.status(), StatusCode::CONFLICT);
        assert!(!root.path().join("chronicle").exists());
    }

    #[tokio::test]
    async fn composition_second_queued_start_replays() {
        let (root, data) = composition_fixture();
        let planner_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let pc = planner_count.clone();
        let plan = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(
            move |_path, _options, _meta| {
                let pc = pc.clone();
                Box::pin(async move {
                    pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(json!({"schema": "solstone.import.size.v1", "recordings": 1}))
                })
            },
        ));

        let sc = send_count.clone();
        let seams = StartSeams {
            send: Some(mock_send(move |_root, _task_id, _cmd| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };

        let res1 = run_start(root.path(), data.clone(), plan.clone(), seams.clone()).await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        let task_id1 = body1["task_id"]
            .as_str()
            .expect("task_id present")
            .to_owned();
        assert!(!task_id1.is_empty());

        let res2 = run_start(root.path(), data.clone(), plan, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["replay"], true);
        assert_eq!(body2["task_id"], task_id1);
        assert_eq!(body2["import_id"], data["import_id"]);
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(planner_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn composition_admitted_attempt_replay() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap();
        let now = super::now_ms() as u64;
        let attempt =
            solstone_core_import::admit_running_attempt(root.path(), id, now, None).unwrap();

        let plan = immediate_plan(1);
        let seams = noop_send_seams();

        let res = run_start(root.path(), data.clone(), plan, seams).await;
        let (status, body) = response_json(res).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["replay"], true);
        assert_eq!(body["task_id"], id);
        assert_eq!(body["generation"], attempt.generation);
        assert_eq!(body["attempt_id"], attempt.attempt_id);
    }

    #[tokio::test]
    async fn composition_success_without_task_id_replays_queued_shape() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap();
        let dir = root.path().join("imports").join(id);
        fs::write(
            dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "imported_at": 1700000000000_u64,
                "source_type": "notes",
                "status": "success",
                "segments": [],
                "indexing": {"published": [], "declined": [], "errored": []},
                "day_markers": [],
            })
            .to_string(),
        )
        .unwrap();

        let plan = immediate_plan(1);
        let seams = noop_send_seams();

        let res = run_start(root.path(), data.clone(), plan, seams).await;
        let (status, body) = response_json(res).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["replay"], true);
        assert_eq!(body["status"], "ok");
        assert_eq!(body["task_id"], id);
        assert_eq!(body["import_id"], id);
        assert!(body.get("generation").is_none());
        assert!(body.get("attempt_id").is_none());
    }

    #[tokio::test]
    async fn composition_image_produces_once_and_replays() {
        let (root, data) = composition_image_fixture_with_id("20261019_120000");
        let produce_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let plan = immediate_plan(1);

        let pc = produce_count.clone();
        let seams = StartSeams {
            send: Some(mock_send(|_r, _t, _c| Ok(()))),
            produce: Some(std::sync::Arc::new(std::sync::Mutex::new(Box::new(
                move |_root, _source, _id, _reg_source, _force, _gen| {
                    pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                },
            )))),
            ..Default::default()
        };

        let res1 = run_start(root.path(), data.clone(), plan.clone(), seams.clone()).await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        let gen1 = body1["generation"].as_u64().expect("generation present");
        let attempt1 = body1["attempt_id"]
            .as_str()
            .expect("attempt_id present")
            .to_owned();
        assert_eq!(produce_count.load(std::sync::atomic::Ordering::SeqCst), 1);

        let res2 = run_start(root.path(), data.clone(), plan, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["replay"], true);
        assert_eq!(body2["generation"], gen1);
        assert_eq!(body2["attempt_id"], attempt1);
        assert_eq!(produce_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn composition_upload_timestamp_older_than_bound_projects_running() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap();
        let old_time = (super::now_ms() as u64)
            .saturating_sub(solstone_core_import::RUNNING_ATTEMPT_BOUND_MS + 60_000);
        let mut meta = read_import_metadata(root.path(), id).unwrap();
        meta.insert("upload_timestamp".to_owned(), json!(old_time));
        write_import_metadata(root.path(), id, &meta).unwrap();

        let plan = immediate_plan(1);

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();
        let seams = StartSeams {
            send: Some(mock_send(move |_root, _task_id, _cmd| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };

        let res1 = run_start(root.path(), data.clone(), plan.clone(), seams.clone()).await;
        let (status1, _) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);

        let projection = solstone_core_import::project_import_result(root.path(), id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Running
        );

        let res2 = run_start(root.path(), data.clone(), plan, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["replay"], true);
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    /// Whichever of a start and a delete comes first wins, and the other finds
    /// out: never an import that runs with its files in the trash.
    #[tokio::test]
    async fn a_start_and_a_delete_of_one_import_have_one_winner() {
        use tower::ServiceExt;
        for start_first in [true, false] {
            let (root, data) = composition_fixture();
            let id = data["import_id"].as_str().unwrap().to_owned();
            // As one from before saved starts were kept.
            let record = root.path().join(format!("imports/{id}/import.json"));
            let mut metadata = read_import_metadata(root.path(), &id).unwrap();
            metadata.remove(solstone_core_import::saved_start::SAVED_START_KEY);
            fs::write(record, serde_json::to_vec(&metadata).unwrap()).unwrap();
            let sent = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let count = sent.clone();
            let seams = StartSeams {
                send: Some(mock_send(move |_, _, _| {
                    count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(())
                })),
                ..Default::default()
            };
            let path = root.path().to_path_buf();
            let start = async move { run_start(&path, data, immediate_plan(1), seams).await };
            let request = axum::http::Request::builder()
                .method("DELETE")
                .uri(format!("/app/import/api/imports/{id}"))
                .body(axum::body::Body::empty())
                .unwrap();
            let app = crate::routes(root.path().to_path_buf());
            let delete = async move { app.oneshot(request).await.unwrap() };

            // Both wait for the lock, and take it in the order they came.
            let held = crate::start_lock::acquire(root.path(), &id).await;
            let waiting = |count| {
                let (root, id) = (root.path().to_path_buf(), id.clone());
                async move { crate::start_lock::wait_for_start_lock_waiters(&root, &id, count).await }
            };
            let (start, delete) = if start_first {
                let start = tokio::spawn(start);
                waiting(1).await;
                let delete = tokio::spawn(delete);
                waiting(2).await;
                (start, delete)
            } else {
                let delete = tokio::spawn(delete);
                waiting(1).await;
                let start = tokio::spawn(start);
                waiting(2).await;
                (start, delete)
            };
            drop(held);
            let (started, _) = response_json(start.await.unwrap()).await;
            let (deleted, answer) = response_json(delete.await.unwrap()).await;

            let here = root.path().join("imports").join(&id).is_dir();
            let runs = sent.load(std::sync::atomic::Ordering::SeqCst);
            let trashed = solstone_core_trash::list(root.path()).unwrap().len();
            if start_first {
                assert_eq!((started, deleted), (StatusCode::OK, StatusCode::CONFLICT));
                assert_eq!(answer["key"], "importing");
                assert_eq!((here, runs, trashed), (true, 1, 0));
            } else {
                assert_eq!(deleted, StatusCode::OK, "{answer}");
                assert!(started.is_client_error(), "{started}");
                assert_eq!((here, runs, trashed), (false, 0, 1));
            }
        }
    }

    #[tokio::test]
    async fn composition_two_tokenless_starts_of_one_import() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap().to_owned();

        let send_cmd = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let notify_a_started = std::sync::Arc::new(tokio::sync::Notify::new());
        let notify_release_a = std::sync::Arc::new(tokio::sync::Notify::new());
        let na = notify_a_started.clone();
        let nr = notify_release_a.clone();

        let plan1 = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(
            move |_path, _options, _meta| {
                let na = na.clone();
                let nr = nr.clone();
                Box::pin(async move {
                    na.notify_one();
                    nr.notified().await;
                    Ok(json!({"schema": "solstone.import.size.v1", "recordings": 1}))
                })
            },
        ));
        let plan2 = immediate_plan(1);

        let sc = send_count.clone();
        let scmd = send_cmd.clone();
        let seams = StartSeams {
            send: Some(mock_send(move |_root, _task_id, cmd| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                *scmd.lock().unwrap() = cmd.to_vec();
                Ok(())
            })),
            ..Default::default()
        };

        let r1 = root.path().to_path_buf();
        let d1 = data.clone();
        let s1 = seams.clone();
        let h1 = tokio::spawn(async move { run_start(&r1, d1, plan1, s1).await });

        notify_a_started.notified().await;

        let r2 = root.path().to_path_buf();
        let d2 = data.clone();
        let s2 = seams;
        let h2 = tokio::spawn(async move { run_start(&r2, d2, plan2, s2).await });

        crate::start_lock::wait_for_start_lock_waiters(root.path(), &id, 1).await;
        assert!(crate::start_lock::start_lock_waiters(root.path(), &id) > 0);

        notify_release_a.notify_one();

        let res1 = h1.await.unwrap();
        let res2 = h2.await.unwrap();
        let (status1, body1) = response_json(res1).await;
        let (status2, body2) = response_json(res2).await;

        assert!(
            !status1.is_client_error(),
            "res1 was client error: {status1}"
        );
        assert!(
            !status2.is_client_error(),
            "res2 was client error: {status2}"
        );
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(status2, StatusCode::OK);

        let replay1 = body1
            .get("replay")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let replay2 = body2
            .get("replay")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        assert!(replay1 ^ replay2, "exactly one should be replay: true");

        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
        let cmd = send_cmd.lock().unwrap().clone();
        let token_arg = cmd
            .windows(2)
            .find(|pair| pair[0] == "--preview-token")
            .map(|pair| pair[1].clone())
            .expect("--preview-token found in cmd");

        let meta = read_import_metadata(root.path(), &id).unwrap();
        let stored_token = meta["preview"]["token"]
            .as_str()
            .expect("preview token stored");
        assert_eq!(stored_token, token_arg);
    }

    #[tokio::test]
    async fn composition_second_import_completes_while_first_blocked_in_planner() {
        let (root1, data1) = composition_fixture_with_id("20261019_100001");
        let id2 = "20261019_100002";
        let dir2 = root1.path().join("imports").join(id2);
        fs::create_dir_all(&dir2).unwrap();
        let source2 = dir2.join("notes.txt");
        fs::write(&source2, "note 2").unwrap();
        let hash2 = solstone_core_import::hash_source(&source2)
            .unwrap()
            .as_str()
            .to_owned();
        let mut metadata2 = json!({
            "file_path": source2,
            "source_hash": hash2,
            "import_id": id2,
            "user_timestamp": id2,
            "source_timestamp": id2,
        })
        .as_object()
        .unwrap()
        .clone();
        solstone_core_import::saved_start::initialize_saved_start(&mut metadata2, id2).unwrap();
        write_import_metadata(root1.path(), id2, &metadata2).unwrap();
        let data2 = json!({"path": source2, "timestamp": id2, "import_id": id2});

        let notify_b_done = std::sync::Arc::new(tokio::sync::Notify::new());
        let notify_a_started = std::sync::Arc::new(tokio::sync::Notify::new());

        let nb = notify_b_done.clone();
        let na = notify_a_started.clone();
        let plan1 = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(
            move |_path, _options, _meta| {
                let na = na.clone();
                let nb = nb.clone();
                Box::pin(async move {
                    na.notify_one();
                    nb.notified().await;
                    Ok(json!({"schema": "solstone.import.size.v1", "recordings": 1}))
                })
            },
        ));

        let plan2 = immediate_plan(1);
        let seams = noop_send_seams();

        let r1 = root1.path().to_path_buf();
        let s1 = seams.clone();
        let h1 = tokio::spawn(async move { run_start(&r1, data1, plan1, s1).await });

        notify_a_started.notified().await;

        let res2 = run_start(root1.path(), data2, plan2, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["status"], "ok");

        notify_b_done.notify_one();

        let res1 = h1.await.unwrap();
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(body1["status"], "ok");
    }

    #[tokio::test]
    async fn composition_failed_and_unconfirmed_and_timeout_start_again() {
        let plan = immediate_plan(1);

        // Case 1: Failed starts again (new send, no replay)
        let (root1, data1) = composition_fixture_with_id("20261019_100001");
        let id1 = data1["import_id"].as_str().unwrap();
        let now = super::now_ms() as u64;
        let first =
            solstone_core_import::admit_running_attempt(root1.path(), id1, now - 5000, None)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root1.path(),
            id1,
            first.generation,
            now - 4000,
            Some(solstone_core_import::IMPORT_FAILED_REASON.to_owned()),
            None,
        )
        .unwrap();
        let send_count1 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc1 = send_count1.clone();
        let seams1 = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };
        let res1 = run_start(root1.path(), data1, plan.clone(), seams1).await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        assert_ne!(body1.get("replay"), Some(&Value::Bool(true)));
        assert_eq!(send_count1.load(std::sync::atomic::Ordering::SeqCst), 1);

        // Case 2: Unconfirmed with attempt released and no successful publication starts again
        let (root2, data2) = composition_fixture_with_id("20261019_100002");
        let id2 = data2["import_id"].as_str().unwrap();
        solstone_core_import::admit_running_attempt(root2.path(), id2, now - 5000, None).unwrap();
        solstone_core_import::release_attempt(root2.path(), id2);
        let send_count2 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc2 = send_count2.clone();
        let seams2 = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };
        let res2 = run_start(root2.path(), data2, plan.clone(), seams2).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_ne!(body2.get("replay"), Some(&Value::Bool(true)));
        assert_eq!(send_count2.load(std::sync::atomic::Ordering::SeqCst), 1);

        // Case 3: The existing retry of a queued task older than bound is preserved.
        let (root3, data3) = composition_fixture_with_id("20261019_100003");
        let id3 = data3["import_id"].as_str().unwrap();
        let old_task_id =
            (now - solstone_core_import::RUNNING_ATTEMPT_BOUND_MS - 10_000).to_string();
        let mut meta3 = read_import_metadata(root3.path(), id3).unwrap();
        meta3.insert("task_id".to_owned(), json!(old_task_id));
        write_import_metadata(root3.path(), id3, &meta3).unwrap();
        let send_count3 = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc3 = send_count3.clone();
        let seams3 = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc3.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };
        let res3 = run_start(root3.path(), data3, plan.clone(), seams3).await;
        let (status3, body3) = response_json(res3).await;
        assert_eq!(status3, StatusCode::OK);
        assert_ne!(body3.get("replay"), Some(&Value::Bool(true)));
        assert_eq!(send_count3.load(std::sync::atomic::Ordering::SeqCst), 1);

        // Case 4: force: true on Running is 409 import_preview_required, kind already_running
        let (root4, mut data4) = composition_fixture_with_id("20261019_100004");
        let id4 = data4["import_id"].as_str().unwrap();
        solstone_core_import::admit_running_attempt(root4.path(), id4, now, None).unwrap();
        data4["force"] = json!(true);
        let res4 = run_start(root4.path(), data4, plan, noop_send_seams()).await;
        let (status4, body4) = response_json(res4).await;
        assert_eq!(status4, StatusCode::CONFLICT);
        assert_eq!(body4["reason_code"], "import_preview_required");
        assert_eq!(body4["kind"], "already_running");
    }

    #[tokio::test]
    async fn composition_drop_future_while_hook_blocks_second_replays() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap().to_owned();

        let (entry_tx, mut entry_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        let release_rx = std::sync::Arc::new(std::sync::Mutex::new(release_rx));

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();

        let hook: std::sync::Arc<TaskIdHook> = std::sync::Arc::new(move |op| {
            if let TaskIdOp::Record { .. } = op {
                let _ = entry_tx.send(());
                let _ = release_rx.lock().unwrap().recv();
            }
            Ok(())
        });

        let seams1 = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            task_id_hook: Some(hook),
            ..Default::default()
        };

        let r1 = root.path().to_path_buf();
        let d1 = data.clone();
        let p1 = immediate_plan(1);
        let task1 = tokio::spawn(async move { run_start(&r1, d1, p1, seams1).await });

        entry_rx.recv().await.unwrap();

        let r2 = root.path().to_path_buf();
        let d2 = data.clone();
        let sc2 = send_count.clone();
        let p2 = immediate_plan(1);
        let seams2 = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };
        let task2 = tokio::spawn(async move { run_start(&r2, d2, p2, seams2).await });

        crate::start_lock::wait_for_start_lock_waiters(root.path(), &id, 1).await;
        assert!(crate::start_lock::start_lock_waiters(root.path(), &id) > 0);
        assert!(!task2.is_finished());

        task1.abort();

        let _ = release_tx.send(());

        let res2 = task2.await.unwrap();
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["replay"], true);
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn composition_preview_route_waits_while_tokenless_start_in_planner() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap().to_owned();

        let notify_start_in_planner = std::sync::Arc::new(tokio::sync::Notify::new());
        let notify_release_planner = std::sync::Arc::new(tokio::sync::Notify::new());
        let n_in = notify_start_in_planner.clone();
        let n_rel = notify_release_planner.clone();

        let plan = crate::preview::PreviewPlan::Stub(std::sync::Arc::new(
            move |_path, _options, _meta| {
                let n_in = n_in.clone();
                let n_rel = n_rel.clone();
                Box::pin(async move {
                    n_in.notify_one();
                    n_rel.notified().await;
                    Ok(json!({"schema": "solstone.import.size.v1", "recordings": 1}))
                })
            },
        ));

        let sent_token = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let st = sent_token.clone();

        let seams = StartSeams {
            send: Some(mock_send(move |_r, _t, cmd| {
                let token = cmd
                    .windows(2)
                    .find(|p| p[0] == "--preview-token")
                    .map(|p| p[1].clone())
                    .unwrap_or_default();
                *st.lock().unwrap() = token;
                Ok(())
            })),
            ..Default::default()
        };

        let r1 = root.path().to_path_buf();
        let d1 = data.clone();
        let start_task = tokio::spawn(async move { run_start(&r1, d1, plan, seams).await });

        notify_start_in_planner.notified().await;

        let preview_app = crate::routes(root.path().to_path_buf());
        let d2 = data.clone();
        let preview_task = tokio::spawn(async move {
            preview_app
                .oneshot(
                    Request::post("/app/import/api/preview")
                        .header("content-type", "application/json")
                        .body(Body::from(serde_json::to_vec(&d2).unwrap()))
                        .unwrap(),
                )
                .await
                .unwrap()
        });

        crate::start_lock::wait_for_start_lock_waiters(root.path(), &id, 1).await;
        assert!(crate::start_lock::start_lock_waiters(root.path(), &id) > 0);

        notify_release_planner.notify_one();

        let start_res = start_task.await.unwrap();
        let (start_status, _) = response_json(start_res).await;
        assert!(
            !start_status.is_client_error(),
            "Start failed with {start_status}"
        );
        assert_eq!(start_status, StatusCode::OK);

        let preview_res = preview_task.await.unwrap();
        let (preview_status, preview_body) = response_json(preview_res).await;
        assert_eq!(preview_status, StatusCode::BAD_REQUEST);
        assert_eq!(preview_body["reason_code"], "import_preview_failed");
        assert_eq!(preview_body["kind"], "already_running");
        assert!(
            preview_body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("this import is already running")
        );

        let meta = read_import_metadata(root.path(), &id).unwrap();
        assert_eq!(meta["preview"]["token"], *sent_token.lock().unwrap());
    }

    #[tokio::test]
    async fn composition_retry_of_failed_import_blocked_in_send_projects_running() {
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap();
        let now = super::now_ms() as u64;

        let first =
            solstone_core_import::admit_running_attempt(root.path(), id, now - 50_000, None)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root.path(),
            id,
            first.generation,
            now - 40_000,
            Some(solstone_core_import::IMPORT_FAILED_REASON.to_owned()),
            None,
        )
        .unwrap();

        let old_task_id = (now - 60_000).to_string();
        let mut meta = read_import_metadata(root.path(), id).unwrap();
        meta.insert("task_id".to_owned(), json!(old_task_id));
        write_import_metadata(root.path(), id, &meta).unwrap();

        let plan = immediate_plan(1);

        let (entry_tx, mut entry_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        let release_rx = std::sync::Arc::new(std::sync::Mutex::new(release_rx));
        let sent_task_id = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let stid = sent_task_id.clone();

        let seams = StartSeams {
            send: Some(mock_send(move |_r, task_id, _cmd| {
                *stid.lock().unwrap() = task_id.to_owned();
                let _ = entry_tx.send(task_id.to_owned());
                let _ = release_rx.lock().unwrap().recv();
                Ok(())
            })),
            ..Default::default()
        };

        let r = root.path().to_path_buf();
        let d = data.clone();
        let h = tokio::spawn(async move { run_start(&r, d, plan, seams).await });

        let received_task_id = entry_rx.recv().await.unwrap();

        let cur_meta = read_import_metadata(root.path(), id).unwrap();
        let on_disk_id = cur_meta.get("task_id").and_then(Value::as_str).unwrap();
        assert_eq!(on_disk_id, received_task_id);
        assert_eq!(on_disk_id, *sent_task_id.lock().unwrap());

        let projection = solstone_core_import::project_import_result(root.path(), id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Running
        );

        let _ = release_tx.send(());
        let res = h.await.unwrap();
        let (status, _) = response_json(res).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn composition_unconfirmed_with_publication_success_replays_unless_force() {
        let (root, mut data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap();
        let dir = root.path().join("imports").join(id);
        fs::write(
            dir.join("imported.json"),
            json!({
                "schema": "solstone.import.publication.v1",
                "imported_at": 1700000000000_u64,
                "source_type": "notes",
                "status": "success",
                "segments": [],
                "indexing": {"published": [], "declined": [], "errored": []},
                "day_markers": [],
            })
            .to_string(),
        )
        .unwrap();

        let now = super::now_ms() as u64;
        solstone_core_import::admit_running_attempt(root.path(), id, now - 5000, None).unwrap();
        solstone_core_import::release_attempt(root.path(), id);

        let plan = immediate_plan(1);

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();
        let seams = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };

        let res1 = run_start(root.path(), data.clone(), plan.clone(), seams.clone()).await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        assert_eq!(body1["replay"], true);
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 0);

        data["force"] = json!(true);
        let res2 = run_start(root.path(), data, plan, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_ne!(body2.get("replay"), Some(&Value::Bool(true)));
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn web_start_cannot_replace_a_native_attempt_that_won_the_record_lock() {
        use solstone_core_import::metadata::{admit_running_attempt, record_completed_attempt};
        let (root, data) = composition_fixture();
        let id = data["import_id"].as_str().unwrap().to_owned();
        let native = id.clone();
        let path = root.path().to_owned();
        let hook: std::sync::Arc<TaskIdHook> = std::sync::Arc::new(move |op| {
            if let TaskIdOp::Record { .. } = op {
                admit_running_attempt(&path, &native, 100, None)?;
            }
            Ok(())
        });
        let seams = StartSeams {
            send: Some(mock_send(|_, _, _| {
                panic!("web start replaced a live import")
            })),
            task_id_hook: Some(hook),
            ..Default::default()
        };
        let response = run_start(root.path(), data, immediate_plan(1), seams).await;
        assert_eq!(
            response.status(),
            super::ImportReasonCode::InvalidOperationForState.status()
        );
        assert_eq!(
            read_import_metadata(root.path(), &id).unwrap()["task_id"],
            id
        );
        record_completed_attempt(root.path(), &id, 1, 200, None, None).unwrap();
    }

    #[tokio::test]
    async fn composition_pre_send_record_hook_error_returns_500() {
        let (root, data) = composition_fixture();
        let plan = immediate_plan(1);

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();

        let hook: std::sync::Arc<TaskIdHook> = std::sync::Arc::new(move |op| {
            if let TaskIdOp::Record { .. } = op {
                return Err(ImportError::MetadataWriteFailed {
                    path: PathBuf::from("import.json"),
                    message: "simulated disk failure".to_owned(),
                });
            }
            Ok(())
        });

        let seams = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            task_id_hook: Some(hook),
            ..Default::default()
        };

        let res = run_start(root.path(), data, plan, seams).await;
        let (status, body) = response_json(res).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "import_metadata_failed");
        assert!(body.get("task_id").is_none());
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn missing_listener_leaves_a_saved_first_start_available() {
        let (root, mut data) = composition_fixture();
        data["first_start_only"] = json!(true);
        let response = run_start(
            root.path(),
            data.clone(),
            immediate_plan(1),
            StartSeams::default(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let retry = run_start(root.path(), data, immediate_plan(1), noop_send_seams()).await;
        assert_eq!(retry.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn composition_send_fails_503_restores_prior_state() {
        let plan = immediate_plan(1);

        let failing_send_seams = || StartSeams {
            send: Some(mock_send(|_r, _t, _c| Err(BusError::Unavailable))),
            ..Default::default()
        };

        // 1. Pending first start:
        let (root1, data1) = composition_fixture_with_id("20261019_100001");
        let id1 = data1["import_id"].as_str().unwrap().to_owned();
        let res1 = run_start(
            root1.path(),
            data1.clone(),
            plan.clone(),
            failing_send_seams(),
        )
        .await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body1["reason_code"], "import_queue_unreachable");
        let meta1 = read_import_metadata(root1.path(), &id1).unwrap();
        assert!(meta1.get("task_id").is_none());

        let ok_send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let osc = ok_send_count.clone();
        let ok_seams = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                osc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            ..Default::default()
        };
        let retry_res = run_start(root1.path(), data1, plan.clone(), ok_seams).await;
        let (retry_status, _) = response_json(retry_res).await;
        assert_eq!(retry_status, StatusCode::OK);
        assert_eq!(ok_send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(
            solstone_core_import::saved_start::saved_start_state(
                &read_import_metadata(root1.path(), &id1).unwrap(),
                &id1
            ),
            solstone_core_import::saved_start::SavedStartState::Consumed
        );

        // 2. Attempt-based Failed retry:
        let (root2, data2) = composition_fixture_with_id("20261019_100002");
        let id2 = data2["import_id"].as_str().unwrap().to_owned();
        let now = super::now_ms() as u64;
        let attempt =
            solstone_core_import::admit_running_attempt(root2.path(), &id2, now - 50_000, None)
                .unwrap();
        solstone_core_import::record_unconfirmed_attempt(
            root2.path(),
            &id2,
            attempt.generation,
            now - 40_000,
            Some(solstone_core_import::IMPORT_FAILED_REASON.to_owned()),
            None,
        )
        .unwrap();
        solstone_core_import::record_queued_task(root2.path(), &id2, "prior_task_id").unwrap();

        let res2 = run_start(root2.path(), data2, plan.clone(), failing_send_seams()).await;
        let (status2, _) = response_json(res2).await;
        assert_eq!(status2, StatusCode::SERVICE_UNAVAILABLE);
        let meta2_after = read_import_metadata(root2.path(), &id2).unwrap();
        assert_eq!(
            meta2_after.get("task_id").and_then(Value::as_str),
            Some("prior_task_id")
        );

        // 3. Legacy timeout-Failed row (old numeric task id, no attempt):
        let (root3, data3) = composition_fixture_with_id("20261019_100003");
        let id3 = data3["import_id"].as_str().unwrap().to_owned();
        let old_numeric_id =
            (now - solstone_core_import::RUNNING_ATTEMPT_BOUND_MS - 20_000).to_string();
        let mut meta3 = read_import_metadata(root3.path(), &id3).unwrap();
        meta3.insert("task_id".to_owned(), json!(old_numeric_id));
        write_import_metadata(root3.path(), &id3, &meta3).unwrap();

        let res3 = run_start(root3.path(), data3, plan.clone(), failing_send_seams()).await;
        let (status3, _) = response_json(res3).await;
        assert_eq!(status3, StatusCode::SERVICE_UNAVAILABLE);
        let meta3_after = read_import_metadata(root3.path(), &id3).unwrap();
        assert_eq!(
            meta3_after.get("task_id").and_then(Value::as_str),
            Some(old_numeric_id.as_str())
        );

        // 4. If on-disk id was changed before restore, that id is left as changed:
        let (root4, data4) = composition_fixture_with_id("20261019_100004");
        let id4 = data4["import_id"].as_str().unwrap().to_owned();
        let r4_path = root4.path().to_path_buf();
        let id4_str = id4.clone();

        let hook: std::sync::Arc<TaskIdHook> = std::sync::Arc::new(move |op| {
            if let TaskIdOp::Restore { .. } = op {
                solstone_core_import::record_queued_task(&r4_path, &id4_str, "externally_changed")
                    .unwrap();
            }
            Ok(())
        });

        let mut seams4 = failing_send_seams();
        seams4.task_id_hook = Some(hook);

        let res4 = run_start(root4.path(), data4, plan, seams4).await;
        let (status4, _) = response_json(res4).await;
        assert_eq!(status4, StatusCode::SERVICE_UNAVAILABLE);
        let meta4_after = read_import_metadata(root4.path(), &id4).unwrap();
        assert_eq!(
            meta4_after.get("task_id").and_then(Value::as_str),
            Some("externally_changed")
        );
    }

    #[tokio::test]
    async fn composition_write_closure_failure_returns_200_and_replays() {
        let (root, data) = composition_fixture();
        let plan = immediate_plan(1);

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();

        let seams = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })),
            write: Some(std::sync::Arc::new(std::sync::Mutex::new(Box::new(
                |_r, _t, _m| {
                    Err(ImportError::MetadataWriteFailed {
                        path: PathBuf::from("import.json"),
                        message: "disk full".to_owned(),
                    })
                },
            )))),
            ..Default::default()
        };

        let res1 = run_start(root.path(), data.clone(), plan.clone(), seams.clone()).await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::OK);
        let task_id1 = body1["task_id"].as_str().expect("task_id present");
        assert!(!task_id1.is_empty());
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);

        let res2 = run_start(root.path(), data, plan, seams).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::OK);
        assert_eq!(body2["replay"], true);
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn composition_send_fails_and_restore_hook_fails_returns_503() {
        let (root, data) = composition_fixture();
        let plan = immediate_plan(1);

        let send_count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sc = send_count.clone();

        let hook: std::sync::Arc<TaskIdHook> = std::sync::Arc::new(|op| {
            if let TaskIdOp::Restore { .. } = op {
                return Err(ImportError::MetadataWriteFailed {
                    path: PathBuf::from("import.json"),
                    message: "restore failed".to_owned(),
                });
            }
            Ok(())
        });

        let seams = StartSeams {
            send: Some(mock_send(move |_r, _t, _c| {
                sc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Err(BusError::Unavailable)
            })),
            task_id_hook: Some(hook),
            ..Default::default()
        };

        let res = run_start(root.path(), data, plan, seams).await;
        let (status, body) = response_json(res).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "import_queue_unreachable");
        assert_eq!(send_count.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn composition_refusal_kinds_and_error_codes() {
        let (root, data) = composition_fixture();

        // 1. Missing path: 409 import_preview_required, kind invalid_request
        let mut missing_path_data = data.clone();
        missing_path_data.as_object_mut().unwrap().remove("path");
        let plan_ok = immediate_plan(1);
        let res1 = run_start(
            root.path(),
            missing_path_data,
            plan_ok.clone(),
            noop_send_seams(),
        )
        .await;
        let (status1, body1) = response_json(res1).await;
        assert_eq!(status1, StatusCode::CONFLICT);
        assert_eq!(body1["reason_code"], "import_preview_required");
        assert_eq!(body1["kind"], "invalid_request");

        // 2. Nothing to import: kind nothing_to_import
        let plan_zero = immediate_plan(0);
        let res2 = run_start(root.path(), data.clone(), plan_zero, noop_send_seams()).await;
        let (status2, body2) = response_json(res2).await;
        assert_eq!(status2, StatusCode::CONFLICT);
        assert_eq!(body2["reason_code"], "import_preview_required");
        assert_eq!(body2["kind"], "nothing_to_import");

        // 3. Missing staged import: kind not_found
        let missing_staged_data = json!({
            "path": "/imports/nonexistent/notes.txt",
            "timestamp": "20261019_130000",
            "import_id": "20261019_130000",
        });
        let res3 = run_start(root.path(), missing_staged_data, plan_ok, noop_send_seams()).await;
        let (status3, body3) = response_json(res3).await;
        assert_eq!(status3, StatusCode::CONFLICT);
        assert_eq!(body3["reason_code"], "import_preview_required");
        assert_eq!(body3["kind"], "not_found");

        // 4. Planner stub returning PlanFailed("marker-solstone-preview"): marker in detail not error
        let plan_fail =
            crate::preview::PreviewPlan::Stub(std::sync::Arc::new(|_path, _options, _meta| {
                Box::pin(async {
                    Err(crate::preview::PreviewError::PlanFailed(
                        "marker-solstone-preview".to_owned(),
                    ))
                })
            }));
        let res4 = run_start(root.path(), data, plan_fail, noop_send_seams()).await;
        let (status4, body4) = response_json(res4).await;
        assert_eq!(status4, StatusCode::CONFLICT);
        assert_eq!(body4["reason_code"], "import_preview_required");
        assert_eq!(body4["kind"], "plan_failed");
        let detail = body4["detail"].as_str().unwrap_or_default();
        let error = body4["error"].as_str().unwrap_or_default();
        assert!(detail.contains("marker-solstone-preview"));
        assert!(!error.contains("marker-solstone-preview"));
    }

    #[tokio::test]
    async fn composition_save_and_save_path_refusal_details_and_kinds() {
        // 1. save (/app/import/api/save):
        let root = TempDir::new().unwrap();
        let b = "boundary18";
        let body1 = format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nitem1\r\n--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"doc1.txt\"\r\nContent-Type: text/plain\r\n\r\ncontent A\r\n--{b}--\r\n"
        );
        let resp1 = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body1, b))
            .await
            .unwrap();
        let (s1, _) = response_json(resp1).await;
        assert_eq!(s1, StatusCode::OK);

        let body2 = format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nitem1\r\n--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"doc1.txt\"\r\nContent-Type: text/plain\r\n\r\ncontent B different\r\n--{b}--\r\n"
        );
        let resp2 = crate::routes(root.path().to_path_buf())
            .oneshot(multipart_save(body2, b))
            .await
            .unwrap();
        let (s2, b2) = response_json(resp2).await;
        assert_eq!(s2, StatusCode::BAD_REQUEST);
        assert_eq!(b2["reason_code"], "invalid_operation_for_state");
        assert_eq!(b2["kind"], "client_item_conflict");
        assert_eq!(
            b2["detail"],
            "client_item_id already staged for different content; use a new client_item_id or re-fetch the existing item"
        );

        let root_ai = TempDir::new().unwrap();
        let body_ai_1 = format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nitem_first\r\n--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"doc.txt\"\r\nContent-Type: text/plain\r\n\r\nalready imported content\r\n--{b}--\r\n"
        );
        let resp_ai_1 = crate::routes(root_ai.path().to_path_buf())
            .oneshot(multipart_save(body_ai_1, b))
            .await
            .unwrap();
        let (_, b_ai_1) = response_json(resp_ai_1).await;
        let stamp = b_ai_1["timestamp"].as_str().unwrap();
        let hash_ai = read_import_metadata(root_ai.path(), stamp).unwrap()["source_hash"]
            .as_str()
            .unwrap()
            .to_owned();

        write_manifest(&ManifestWriteRequest {
            journal_root: root_ai.path(),
            import_id: "complete",
            source_type: "text",
            source_hash: &SourceHash::new(hash_ai),
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "test",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();

        let body_ai = format!(
            "--{b}\r\nContent-Disposition: form-data; name=\"client_item_id\"\r\n\r\nitem_ai\r\n--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"doc.txt\"\r\nContent-Type: text/plain\r\n\r\nalready imported content\r\n--{b}--\r\n"
        );
        let resp_ai = crate::routes(root_ai.path().to_path_buf())
            .oneshot(multipart_save(body_ai, b))
            .await
            .unwrap();
        let (s_ai, b_ai) = response_json(resp_ai).await;
        assert_eq!(s_ai, StatusCode::BAD_REQUEST);
        assert_eq!(b_ai["reason_code"], "invalid_operation_for_state");
        assert_eq!(b_ai["kind"], "already_imported");
        assert_eq!(b_ai["detail"], "content already imported");

        // 2. save_path (/app/import/api/save-path):
        let root_sp = TempDir::new().unwrap();
        let file_a = root_sp.path().join("a.txt");
        let file_b = root_sp.path().join("b.txt");
        fs::write(&file_a, "content A").unwrap();
        fs::write(&file_b, "content B different").unwrap();

        let resp_spa = crate::routes(root_sp.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p1","path":file_a})).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (s_spa, _) = response_json(resp_spa).await;
        assert_eq!(s_spa, StatusCode::OK);

        let resp_spb = crate::routes(root_sp.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p1","path":file_b})).unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (s_spb, b_spb) = response_json(resp_spb).await;
        assert_eq!(s_spb, StatusCode::BAD_REQUEST);
        assert_eq!(b_spb["reason_code"], "invalid_operation_for_state");
        assert_eq!(b_spb["kind"], "client_item_conflict");
        assert_eq!(
            b_spb["detail"],
            "client_item_id already staged for different content; use a new client_item_id or re-fetch the existing item"
        );

        let root_spai = TempDir::new().unwrap();
        let file_ai = root_spai.path().join("ai.txt");
        fs::write(&file_ai, "manifest content").unwrap();
        let hash_spai = solstone_core_import::hash_source(&file_ai)
            .unwrap()
            .as_str()
            .to_owned();
        write_manifest(&ManifestWriteRequest {
            journal_root: root_spai.path(),
            import_id: "complete_sp",
            source_type: "text",
            source_hash: &SourceHash::new(hash_spai),
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "test",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();

        let resp_spai = crate::routes(root_spai.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save-path")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"client_item_id":"p_ai","path":file_ai}))
                            .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (s_spai, b_spai) = response_json(resp_spai).await;
        assert_eq!(s_spai, StatusCode::BAD_REQUEST);
        assert_eq!(b_spai["reason_code"], "invalid_operation_for_state");
        assert_eq!(b_spai["kind"], "already_imported");
        assert_eq!(b_spai["detail"], "content already imported");
    }

    #[test]
    fn an_evernote_export_over_two_gigabytes_is_refused_on_this_route() {
        use solstone_core_import_sources::evernote::{MAX_EXPORT_BYTES, exceeds_export_ceiling};
        let evernote = json!({"source_hint": "evernote"});
        let other = json!({"source_hint": "image"});
        assert_eq!(
            super::evernote_upload_refusal(&evernote, Some(MAX_EXPORT_BYTES + 1)),
            Some(solstone_core_import_sources::evernote::copy::TOO_BIG)
        );
        assert_eq!(
            super::evernote_upload_refusal(&evernote, Some(MAX_EXPORT_BYTES)),
            None
        );
        assert_eq!(
            super::evernote_upload_refusal(&evernote, Some(64 * 1024 * 1024 + 1)),
            None
        );
        assert_eq!(
            super::evernote_upload_refusal(&other, Some(MAX_EXPORT_BYTES + 1)),
            None
        );
        assert!(!exceeds_export_ceiling(
            crate::multipart::MAX_PART_BYTES as u64 + 1
        ));
        assert!((crate::multipart::MAX_PART_BYTES as u64) < MAX_EXPORT_BYTES);
    }

    #[tokio::test]
    async fn an_evernote_export_that_is_too_big_is_refused_as_the_contract_says() {
        use crate::test_support::{assert_refusal_in_contract, populated_root};
        let oversized = solstone_core_import_sources::evernote::MAX_EXPORT_BYTES + 1;
        let export: &[u8] = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><en-export><note><title>Test</title></note></en-export>";

        // A create refuses it by the size it is told, before any of it is sent.
        let root = populated_root();
        let response = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/uploads")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "client_item_id": "too-big",
                            "filename": "notes.enex",
                            "total_bytes": oversized,
                            "source_hint": "evernote",
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = response_json(response).await;
        assert_eq!(body["reason_code"], "evernote_export_too_big", "{body}");
        assert_refusal_in_contract("upload_error_response", status, &body);

        // A save and a commit share this step. It refuses a chosen card at once,
        // and without one as soon as it has looked into the file.
        for hint in [json!("evernote"), Value::Null] {
            let root = populated_root();
            let part = root.path().join("notes.part");
            fs::write(&part, export).unwrap();
            let outcome = super::stage_verified_upload_file(
                &super::AppState {
                    root: root.path().to_path_buf(),
                    route: None,
                },
                super::VerifiedFileStageInput {
                    filename: "notes.enex".to_owned(),
                    original_filename: "notes.enex".to_owned(),
                    mime_type: None,
                    file_size: oversized,
                    precomputed_hash: None,
                    source_file: super::VerifiedSourceFile::UploadPart(part.clone()),
                    client_item_id: "too-big".to_owned(),
                    data: json!({"client_item_id": "too-big", "source_hint": hint}),
                    context: None,
                    replaces: None,
                },
            );
            assert!(outcome.import_id.is_none(), "{hint}");
            assert!(part.exists(), "{hint}: the upload is kept");
            let (status, body) = response_json(outcome.response).await;
            assert_eq!(
                body["reason_code"], "evernote_export_too_big",
                "{hint}: {body}"
            );
            assert_refusal_in_contract("error_response", status, &body);
            assert_refusal_in_contract("upload_error_response", status, &body);
        }
    }

    // Waits out the import lock's ten seconds, so it runs in the full gate.
    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn discard_refuses_while_the_import_lock_is_held() {
        let root = TempDir::new().unwrap();
        let make_staged = |id: &str, extra: Value| {
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let file_path = dir.join("export.zip");
            fs::write(&file_path, b"PK\x03\x04dummy").unwrap();
            let mut meta: ImportMetadata = serde_json::from_value(json!({
                "import_id": id,
                "original_filename": "export.zip",
                "file_path": file_path.to_string_lossy(),
                "file_size": 9,
                "source_hash": "0123456789abcdef",
                "source_timestamp": id,
                "source_hint": "apple_health",
                "is_local_path": false,
            }))
            .unwrap();
            solstone_core_import::saved_start::initialize_saved_start(&mut meta, id).unwrap();
            if let Some(src) = extra.as_object() {
                for (k, v) in src {
                    meta.insert(k.clone(), v.clone());
                }
            }
            fs::write(dir.join("import.json"), serde_json::to_vec(&meta).unwrap()).unwrap();
            dir
        };

        // Refuses 409 while the import lock is held (an active run).
        let active_id = "20261122_140005";
        let active_dir = make_staged(active_id, json!({}));
        let held_lock = solstone_core_import::hold_import_lock(root.path(), active_id).unwrap();
        let resp_active = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{active_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        drop(held_lock);
        assert_eq!(resp_active.status(), StatusCode::CONFLICT);
        assert!(active_dir.exists());
    }

    #[tokio::test]
    async fn discard_removes_eligible_saved_upload_and_refuses_invalid_or_active_states() {
        let root = TempDir::new().unwrap();
        let make_staged = |id: &str, extra: Value| {
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let file_path = dir.join("export.zip");
            fs::write(&file_path, b"PK\x03\x04dummy").unwrap();
            let mut meta: ImportMetadata = serde_json::from_value(json!({
                "import_id": id,
                "original_filename": "export.zip",
                "file_path": file_path.to_string_lossy(),
                "file_size": 9,
                "source_hash": "0123456789abcdef",
                "source_timestamp": id,
                "source_hint": "apple_health",
                "is_local_path": false,
            }))
            .unwrap();
            solstone_core_import::saved_start::initialize_saved_start(&mut meta, id).unwrap();
            if let Some(src) = extra.as_object() {
                for (k, v) in src {
                    meta.insert(k.clone(), v.clone());
                }
            }
            fs::write(dir.join("import.json"), serde_json::to_vec(&meta).unwrap()).unwrap();
            dir
        };

        // 1. Eligible staged upload -> 200 and removes directory.
        let ok_id = "20261122_140001";
        let ok_dir = make_staged(ok_id, json!({}));
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{ok_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
        assert_eq!(body["discarded"], true);
        assert_eq!(body["import_id"], ok_id);
        assert!(
            !ok_dir.exists(),
            "staged import directory should be deleted"
        );

        // 2. Second discard on same ID -> 404.
        let resp_gone = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{ok_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_gone.status(), StatusCode::NOT_FOUND);

        // 3. Invalid / non-ASCII timestamp -> 404 without touching disk.
        let resp_bad = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/not-a-timestamp/discard")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_bad.status(), StatusCode::NOT_FOUND);

        // 4. Refuses 409 when imported.json exists (already completed).
        let done_id = "20261122_140002";
        let done_dir = make_staged(done_id, json!({}));
        fs::write(done_dir.join("imported.json"), br#"{"status":"success"}"#).unwrap();
        let resp_done = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{done_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_done.status(), StatusCode::CONFLICT);
        assert!(done_dir.exists());

        // 5. Refuses 409 when raw_publication is present (partial imported.json with no status).
        let pub_id = "20261122_140003";
        let pub_dir = make_staged(pub_id, json!({}));
        fs::write(pub_dir.join("imported.json"), br#"{"entries_written":0}"#).unwrap();
        let resp_pub = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{pub_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_pub.status(), StatusCode::CONFLICT);
        assert!(pub_dir.exists());

        // 6. Refuses 409 when attempt is already started/consumed.
        let started_id = "20261122_140004";
        let started_dir = make_staged(
            started_id,
            json!({
                "attempt": {
                    "attempt_id": format!("{started_id}:1"),
                    "generation": 1,
                    "state": "running",
                    "started_at_ms": 1_000,
                }
            }),
        );
        let resp_started = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{started_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_started.status(), StatusCode::CONFLICT);
        assert!(started_dir.exists());

        // 8. Refuses 409 when apple_card_already_ran (body-progress.json present).
        let ran_id = "20261122_140006";
        let ran_dir = make_staged(ran_id, json!({}));
        fs::write(ran_dir.join("body-progress.json"), br#"{"phase":"write"}"#).unwrap();
        let resp_ran = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!("/app/import/api/{ran_id}/discard"))
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_ran.status(), StatusCode::CONFLICT);
        assert!(ran_dir.exists());

        // 9. Discard 409 conflicts pass through render_refusal for locale translation while
        // preserving exact English text in en-US.
        let private = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let mut req_en = Request::post(format!("/app/import/api/{ran_id}/discard"))
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        req_en
            .extensions_mut()
            .insert(solstone_core_convey_http::coalesce::ResponseLocale(
                solstone_core_convey_http::window_catalog::ENGLISH,
            ));
        let resp_en = crate::routes(root.path().to_path_buf())
            .oneshot(req_en)
            .await
            .unwrap();
        assert_eq!(resp_en.status(), StatusCode::CONFLICT);
        let body_en: Value =
            serde_json::from_slice(&to_bytes(resp_en.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body_en["error"], "import has already started or processed");
        if private != solstone_core_convey_http::window_catalog::ENGLISH {
            let mut req_xa = Request::post(format!("/app/import/api/{ran_id}/discard"))
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap();
            req_xa
                .extensions_mut()
                .insert(solstone_core_convey_http::coalesce::ResponseLocale(private));
            let resp_xa = crate::routes(root.path().to_path_buf())
                .oneshot(req_xa)
                .await
                .unwrap();
            let body_xa: Value =
                serde_json::from_slice(&to_bytes(resp_xa.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(
                body_xa["error"],
                solstone_core_convey_http::window_catalog::text(
                    private,
                    "journal.window.import.ox.discard.already.started"
                )
            );
        }
    }

    fn assert_matches_save_response_schema(body: &Value) {
        let schema = crate::mobile_import_contract::schema_json();
        let save_def = &schema["$defs"]["save_response"];
        for required in save_def["required"].as_array().expect("required list") {
            let key = required.as_str().expect("required key");
            assert!(
                body.get(key).is_some(),
                "save_response missing required field `{key}` in {body}"
            );
        }
        assert_eq!(body["schema_version"], 1);
        assert_eq!(body["status"], "staged");
        assert!(body["replay"].is_boolean());
        assert_eq!(body["recommended_action"], "start");
        let valid_sources: Vec<&str> = schema["$defs"]["source"]["enum"]
            .as_array()
            .expect("source enum")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let source = body["source"].as_str().expect("source string");
        assert!(
            valid_sources.contains(&source),
            "unexpected wire source `{source}`"
        );
    }

    #[tokio::test]
    async fn unhinted_save_and_uploads_commit_return_detected_source_compatible_importers_and_satisfy_save_schema()
     {
        let root = TempDir::new().unwrap();

        // 1. Unhinted .ics -> detected_source = "ics", compatible_importers omits "document".
        let ics_bytes = b"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:u1\r\nDTSTART:20250101T120000Z\r\nSUMMARY:Lunch\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let (boundary, body) =
            multipart_upload_bytes("drop-ics", "calendar.ics", "text/calendar", ics_bytes);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, ics_json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{ics_json}");
        assert_matches_save_response_schema(&ics_json);
        assert_eq!(ics_json["detected_source"], "ics");
        assert_eq!(ics_json["requires_review"], false);
        let ics_compat: Vec<&str> = ics_json["compatible_importers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(ics_compat, vec!["ics"]);
        assert!(!ics_compat.contains(&"document"));

        // 2. Unhinted .enex -> detected_source = "evernote", compatible_importers omits "document".
        let enex_bytes = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><en-export><note><title>Test</title><content><![CDATA[<en-note>Hello</en-note>]]></content><created>20250101T120000Z</created></note></en-export>";
        let (boundary, body) =
            multipart_upload_bytes("drop-enex", "notes.enex", "application/xml", enex_bytes);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, enex_json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{enex_json}");
        assert_matches_save_response_schema(&enex_json);
        assert_eq!(enex_json["detected_source"], "evernote");
        let enex_compat: Vec<&str> = enex_json["compatible_importers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(enex_compat, vec!["evernote"]);
        assert!(!enex_compat.contains(&"document"));

        // 3. Unhinted .png -> detected_source = "image", compatible_importers omits "recording".
        let png_bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90wS\xde";
        let (boundary, body) =
            multipart_upload_bytes("drop-png", "photo.png", "image/png", png_bytes);
        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, png_json) = response_json(resp).await;
        assert_eq!(status, StatusCode::OK, "{png_json}");
        assert_matches_save_response_schema(&png_json);
        assert_eq!(png_json["detected_source"], "image");
        let png_compat: Vec<&str> = png_json["compatible_importers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(png_compat, vec!["image"]);
        assert!(!png_compat.contains(&"recording"));

        // 4. Unhinted resumable upload commit (/uploads/{id}/commit) for a Day One zip.
        let day_one_zip = make_zip_bytes(
            "Journal.json",
            br#"{"metadata":{"version":"1.0"},"entries":[{"uuid":"00000000000000000000000000000001","isPinned":true,"creationDate":"2025-01-02T12:00:00Z","text":"hello journal"}]}"#,
        );
        let full_sha = format!("{:x}", Sha256::digest(&day_one_zip));
        let create_resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(crate::uploads::UPLOAD_COLLECTION_PATH)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "client_item_id": "drop-chunk-dayone",
                            "filename": "dayone.zip",
                            "mime_type": "application/zip",
                            "total_bytes": day_one_zip.len(),
                            "imported_via": "web_dashboard",
                            "device_noun": "browser",
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (create_status, created) = response_json(create_resp).await;
        assert_eq!(create_status, StatusCode::CREATED, "{created}");
        let upload_id = created["upload_id"].as_str().unwrap().to_owned();

        let put_resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::put(format!(
                    "{}/{upload_id}?offset=0",
                    crate::uploads::UPLOAD_COLLECTION_PATH
                ))
                .header("content-type", "application/octet-stream")
                .header("content-length", day_one_zip.len().to_string())
                .header("x-chunk-sha256", &full_sha)
                .body(Body::from(day_one_zip.clone()))
                .unwrap(),
            )
            .await
            .unwrap();
        let (put_status, put_json) = response_json(put_resp).await;
        assert_eq!(put_status, StatusCode::OK, "{put_json}");

        let commit_resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post(format!(
                    "{}/{upload_id}/commit",
                    crate::uploads::UPLOAD_COLLECTION_PATH
                ))
                .header("content-type", "application/json")
                .body(Body::from(json!({ "sha256": full_sha }).to_string()))
                .unwrap(),
            )
            .await
            .unwrap();
        let (commit_status, committed) = response_json(commit_resp).await;
        assert_eq!(commit_status, StatusCode::OK, "{committed}");
        assert_matches_save_response_schema(&committed);
        assert_eq!(committed["detected_source"], "day_one");
        assert_eq!(committed["requires_review"], true);
        let zip_compat: Vec<&str> = committed["compatible_importers"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(zip_compat.contains(&"day_one"));
        assert!(zip_compat.contains(&"old_blogs"));
        assert!(zip_compat.contains(&"google_takeout"));
    }

    #[tokio::test]
    async fn unhinted_refusals_cover_embedded_mobile_apple_health_and_evernote_size_ceiling() {
        let root = TempDir::new().unwrap();
        let route = std::sync::Arc::new(crate::ImportRouteSlot::new());

        // 1. Embedded mobile refuses an unhinted Apple Health zip cleanly instead of staging as text.
        let apple_zip = make_zip_bytes(
            "apple_health_export/export.xml",
            br#"<?xml version="1.0" encoding="UTF-8"?><HealthData locale="en_US"></HealthData>"#,
        );
        let (boundary, body) =
            multipart_upload_bytes("drop-apple", "export.zip", "application/zip", &apple_zip);
        let resp = crate::routes_with_embedded(root.path().to_path_buf(), route.clone())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, refused) = response_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert_eq!(refused["kind"], "plan_failed");

        // 2. Unhinted Evernote size ceiling check fires both in stage_verified_upload_file helper
        //    and in override_source: true to "evernote".
        let oversized = solstone_core_import_sources::evernote::MAX_EXPORT_BYTES + 1;
        assert!(
            super::evernote_upload_refusal(&json!({"source_hint": "evernote"}), Some(oversized))
                .is_some()
        );
        let staged_id = "20261204_120001";
        let staged_dir = root.path().join("imports").join(staged_id);
        fs::create_dir_all(&staged_dir).unwrap();
        let file_path = staged_dir.join("notes.enex");
        fs::write(&file_path, b"<en-export></en-export>").unwrap();
        let mut meta: ImportMetadata = serde_json::from_value(json!({
            "import_id": staged_id,
            "original_filename": "notes.enex",
            "file_path": file_path.to_string_lossy(),
            "file_size": oversized,
            "source_hash": "d".repeat(64),
            "source_timestamp": staged_id,
            "source_hint": "old_blogs",
            "is_local_path": false,
        }))
        .unwrap();
        solstone_core_import::saved_start::initialize_saved_start(&mut meta, staged_id).unwrap();
        write_import_metadata(root.path(), staged_id, &meta).unwrap();

        let resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": file_path,
                            "source_hint": "evernote",
                            "override_source": true,
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (status, body) = response_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "evernote_export_too_big");
    }

    #[tokio::test]
    async fn override_source_switches_importers_clears_stale_preview_and_enforces_guards() {
        let root = TempDir::new().unwrap();
        let day_one_zip = make_zip_bytes(
            "Journal.json",
            br#"{"metadata":{"version":"1.0"},"entries":[{"uuid":"00000000000000000000000000000002","isPinned":true,"creationDate":"2025-01-03T12:00:00Z","text":"entry"}]}"#,
        );
        let (boundary, body) =
            multipart_upload_bytes("ov-dayone", "export.zip", "application/zip", &day_one_zip);
        let save_resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (save_status, saved) = response_json(save_resp).await;
        assert_eq!(save_status, StatusCode::OK, "{saved}");
        let ts = saved["timestamp"].as_str().unwrap().to_owned();
        let path = saved["path"].as_str().unwrap().to_owned();

        // Seed a stale preview on the staged day_one metadata.
        let mut stored = read_import_metadata(root.path(), &ts).unwrap();
        stored.insert("preview".to_owned(), json!({"days": 3, "entries": 4}));
        write_import_metadata(root.path(), &ts, &stored).unwrap();

        // 1. Default POST /meta without override_source preserves bulk guard.
        let guard_resp = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "path": path, "source_hint": "old_blogs" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(guard_resp.status(), StatusCode::BAD_REQUEST);

        // 2. override_source: true switches day_one -> old_blogs, clears stale preview, keeps requires_review.
        let ov_blog = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": path,
                            "source_hint": "old_blogs",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (st_blog, body_blog) = response_json(ov_blog).await;
        assert_eq!(st_blog, StatusCode::OK, "{body_blog}");
        assert_eq!(body_blog["source_hint"], "old_blogs");
        assert_eq!(body_blog["requires_review"], true);
        let after_blog = read_import_metadata(root.path(), &ts).unwrap();
        assert_eq!(after_blog["source_hint"], "old_blogs");
        assert_eq!(after_blog["source_inference"], "owner_override");
        assert!(after_blog.get("preview").is_none());
        assert_eq!(after_blog["confirmation_required"], true);

        // 3. Invalid / non-file / mobile-desktop-only slugs are refused.
        for bad_slug in ["not_real", "quick", "audio_archive"] {
            let bad = crate::routes(root.path().to_path_buf())
                .oneshot(
                    Request::post("/app/import/api/meta")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({
                                "path": path,
                                "source_hint": bad_slug,
                                "override_source": true
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(bad.status(), StatusCode::BAD_REQUEST, "slug {bad_slug}");
        }
        let mobile_route = std::sync::Arc::new(crate::ImportRouteSlot::new());
        let mobile_ah = crate::routes_with_embedded(root.path().to_path_buf(), mobile_route)
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": path,
                            "source_hint": "apple_health",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(mobile_ah.status(), StatusCode::BAD_REQUEST);

        // 4. override_source: true switches old_blogs -> chatgpt and clears confirmation_required.
        let ov_chat = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": path,
                            "source_hint": "chatgpt",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (st_chat, body_chat) = response_json(ov_chat).await;
        assert_eq!(st_chat, StatusCode::OK, "{body_chat}");
        assert_eq!(body_chat["source_hint"], "chatgpt");
        assert_eq!(body_chat["requires_review"], false);
        let after_chat = read_import_metadata(root.path(), &ts).unwrap();
        assert!(after_chat.get("confirmation_required").is_none());

        // 5. CSV override daylio -> document -> strava verifies detect_inprocess_source respects explicit hint.
        let csv_bytes = b"full_date,date,weekday,time,mood,activities,note_title,note\n2025-01-01,Jan 1,Wednesday,09:00,good,reading,Morning,Hello\n";
        let (boundary, body) =
            multipart_upload_bytes("ov-csv", "daylio_export.csv", "text/csv", csv_bytes);
        let csv_save = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/save")
                    .header(
                        "content-type",
                        format!("multipart/form-data; boundary={boundary}"),
                    )
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (csv_st, csv_saved) = response_json(csv_save).await;
        assert_eq!(csv_st, StatusCode::OK, "{csv_saved}");
        let csv_ts = csv_saved["timestamp"].as_str().unwrap().to_owned();
        let csv_path = csv_saved["path"].as_str().unwrap().to_owned();
        assert_eq!(csv_saved["detected_source"], "daylio");

        // Override to document -> detect_inprocess_source returns Document.
        let ov_doc = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": csv_path,
                            "source_hint": "document",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ov_doc.status(), StatusCode::OK);
        let csv_meta_doc = read_import_metadata(root.path(), &csv_ts).unwrap();
        assert_eq!(
            super::detect_inprocess_source(&csv_meta_doc, &csv_path),
            Some(solstone_core_import::RegistrySource::Document)
        );

        // Override to strava -> detect_inprocess_source returns None (never hijacked back to Document).
        let ov_strava = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": csv_path,
                            "source_hint": "strava",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ov_strava.status(), StatusCode::OK);
        let csv_meta_strava = read_import_metadata(root.path(), &csv_ts).unwrap();
        assert_eq!(
            super::detect_inprocess_source(&csv_meta_strava, &csv_path),
            None
        );

        // 6. Previously-imported content cannot be overridden from bulk to a non-bulk importer.
        let dup_id = "20261204_120055";
        let dup_dir = root.path().join("imports").join(dup_id);
        fs::create_dir_all(&dup_dir).unwrap();
        let dup_file = dup_dir.join("dup.zip");
        fs::write(&dup_file, &day_one_zip).unwrap();
        let dup_hash = hash_source(&dup_file).unwrap();
        write_manifest(&ManifestWriteRequest {
            journal_root: root.path(),
            import_id: "20261201_000000",
            source_type: "chatgpt",
            source_hash: &dup_hash,
            entry_count: 1,
            days_affected: &[],
            files_created: &[],
            imported_via: "test",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
        .unwrap();
        let mut dup_meta: ImportMetadata = serde_json::from_value(json!({
            "import_id": dup_id,
            "original_filename": "dup.zip",
            "file_path": dup_file.to_string_lossy(),
            "file_size": day_one_zip.len(),
            "source_hash": dup_hash.as_str(),
            "source_timestamp": dup_id,
            "source_hint": "day_one",
            "confirmation_required": true,
            "is_local_path": false,
        }))
        .unwrap();
        solstone_core_import::saved_start::initialize_saved_start(&mut dup_meta, dup_id).unwrap();
        write_import_metadata(root.path(), dup_id, &dup_meta).unwrap();

        let dup_ov = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": dup_file,
                            "source_hint": "chatgpt",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (dup_st, dup_body) = response_json(dup_ov).await;
        assert_eq!(dup_st, StatusCode::BAD_REQUEST, "{dup_body}");

        // 7. Refuses override once imported.json exists (already processed).
        fs::write(
            root.path().join("imports").join(&ts).join("imported.json"),
            br#"{"status":"success"}"#,
        )
        .unwrap();
        let after_done = crate::routes(root.path().to_path_buf())
            .oneshot(
                Request::post("/app/import/api/meta")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "path": path,
                            "source_hint": "claude",
                            "override_source": true
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(after_done.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn an_import_that_ran_is_not_offered_for_a_file_that_can_come_again() {
        use super::staged_by_source_hash;
        for (hint, live, offered) in [
            // Both events are there: nothing to bring back.
            ("ics", ["090000_300", "100000_300"].as_slice(), true),
            // One was deleted, so the file is a new import.
            ("ics", &["090000_300"], false),
            ("strava", &["090000_300", "100000_300"], false),
            // A repeat of these would copy what is still there.
            ("text", &["090000_300"], true),
            ("apple_journal", &["090000_300"], true),
        ] {
            let root = tempfile::tempdir().unwrap();
            let id = "20261204_130000";
            let hash = SourceHash::new("e".repeat(64));
            let stream = format!("import.{hint}");
            staged(
                root.path(),
                id,
                json!({
                    "import_id": id,
                    "file_path": root.path().join("imports").join(id).join("export"),
                    "source_hint": hint,
                    "source_hash": hash.as_str(),
                }),
            );
            let segments: Vec<Value> = ["090000_300", "100000_300"]
                .iter()
                .map(|key| json!({"day": "20260101", "stream": stream, "segment": key}))
                .collect();
            fs::write(
                root.path().join("imports").join(id).join("imported.json"),
                serde_json::to_vec(&json!({
                    "schema": "solstone.import.publication.v1",
                    "imported_at": 1_700_000_000_000_u64,
                    "source_type": hint,
                    "status": "success",
                    "segments": segments,
                    "files_created": [],
                }))
                .unwrap(),
            )
            .unwrap();
            for key in live {
                let place = root.path().join("chronicle/20260101").join(&stream);
                fs::create_dir_all(place.join(key)).unwrap();
            }
            assert_eq!(
                solstone_core_import::project_import_result(root.path(), id).status,
                solstone_core_import::ProjectionStatus::Success
            );
            let found = staged_by_source_hash(root.path(), &hash, Some(hint));
            assert_eq!(found.is_some(), offered, "{hint} {live:?}");
        }
    }

    #[test]
    fn only_a_file_nothing_else_reads_waits_to_be_called_a_document() {
        let root = tempfile::tempdir().unwrap();
        let limit = solstone_core_doc_extract::ExtractLimits::for_current_platform();
        for (name, content, waits) in [
            ("table.csv", "item,qty\nbolts,12\n", true),
            ("TABLE.TSV", "item\tqty\nbolts\t12\n", true),
            ("page.html", "<html><body><p>Oak.</p></body></html>", true),
            ("page.htm", "<html><body><p>Oak.</p></body></html>", true),
            // Known exports in the same formats.
            (
                "meeting.csv",
                "Speaker,Start Time,End Time,Sentence\nMira,00:00:01,00:00:02,Ready?\nTheo,00:00:03,00:00:04,Yes.\n",
                false,
            ),
            (
                "whisper.tsv",
                "start\tend\ttext\n0\t1200\tReady?\n1300\t2400\tYes.\n",
                false,
            ),
            // Not a document, always one, and nothing to read.
            ("config.json", "{\"a\":1}", false),
            ("note.txt", "Oak.", false),
            ("letter.rtf", "{\\rtf1 Oak.}", false),
            ("empty.csv", "", false),
        ] {
            let path = root.path().join(name);
            fs::write(&path, content).unwrap();
            assert_eq!(super::reads_only_as_document(&path), waits, "{name}");
        }
        let large = root.path().join("large.csv");
        let file = fs::File::create(&large).unwrap();
        file.set_len(limit.max_input_bytes + 1).unwrap();
        assert!(!super::reads_only_as_document(&large));
        assert!(!super::reads_only_as_document(
            &root.path().join("gone.csv")
        ));
    }

    #[test]
    fn staged_by_source_hash_separates_distinct_non_bulk_source_hints() {
        use super::staged_by_source_hash;
        let root = tempfile::tempdir().unwrap();
        let hash = SourceHash::new("e".repeat(64));
        for (id, hint) in [
            ("20261204_130000", "chatgpt"),
            ("20261204_130001", "claude"),
        ] {
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let file = dir.join("export.zip");
            fs::write(&file, b"archive").unwrap();
            let mut m = json!({
                "import_id": id,
                "timestamp": id,
                "file_path": file,
                "source_hint": hint,
                "source_hash": hash.as_str(),
            })
            .as_object()
            .unwrap()
            .clone();
            solstone_core_import::saved_start::initialize_saved_start(&mut m, id).unwrap();
            write_import_metadata(root.path(), id, &m).unwrap();
        }
        for hint in ["chatgpt", "claude"] {
            let found = staged_by_source_hash(root.path(), &hash, Some(hint)).unwrap();
            assert_eq!(found["source_hint"], hint);
        }
        assert!(staged_by_source_hash(root.path(), &hash, Some("gemini")).is_none());
    }

    #[test]
    fn exit_event_preserves_status_empty_stage_and_apple_body_omits_status() {
        use solstone_core_import::{
            IMPORT_FAILED_REASON, IMPORT_UNCONFIRMED_REASON, ImporterErrorStatus, ProjectionStatus,
        };

        let make_proj =
            |status: ProjectionStatus, error: Option<&str>, error_stage: Option<&str>| {
                let mut proj = solstone_core_import::project_import_result(
                    std::path::Path::new("/nonexistent"),
                    "20261213_060000",
                );
                proj.status = status;
                proj.error = error.map(ToOwned::to_owned);
                proj.error_stage = error_stage.map(ToOwned::to_owned);
                proj.generation = Some(2);
                proj.attempt_id = Some("20261213_060000:2".to_owned());
                proj
            };

        for (status, err_in, stage_in, expected_status, expected_stage, expected_error) in [
            (
                ProjectionStatus::Failed,
                None,
                None,
                ImporterErrorStatus::Failed,
                "",
                IMPORT_FAILED_REASON,
            ),
            (
                ProjectionStatus::Failed,
                Some(IMPORT_FAILED_REASON),
                Some("publication"),
                ImporterErrorStatus::Failed,
                "publication",
                IMPORT_FAILED_REASON,
            ),
            (
                ProjectionStatus::Unconfirmed,
                None,
                Some("finalization"),
                ImporterErrorStatus::Unconfirmed,
                "finalization",
                IMPORT_UNCONFIRMED_REASON,
            ),
            (
                ProjectionStatus::Unconfirmed,
                None,
                None,
                ImporterErrorStatus::Unconfirmed,
                "",
                IMPORT_UNCONFIRMED_REASON,
            ),
            (
                ProjectionStatus::Unavailable,
                None,
                Some("storage"),
                ImporterErrorStatus::Unavailable,
                "storage",
                "import status unavailable",
            ),
            (
                ProjectionStatus::Unavailable,
                None,
                None,
                ImporterErrorStatus::Unavailable,
                "",
                "import status unavailable",
            ),
        ] {
            let proj = make_proj(status, err_in, stage_in);
            let Some(ExitEvent::Error(ev)) = exit_event("20261213_060000", &proj) else {
                panic!("expected ExitEvent::Error for {status:?}");
            };
            assert_eq!(ev.status, Some(expected_status), "{status:?}");
            assert_eq!(ev.stage, expected_stage, "{status:?}");
            assert_eq!(ev.error, expected_error, "{status:?}");
        }

        // Apple Health body exit event omits `status` so workspace.html uses bodyStateLabel(stage).
        let root = TempDir::new().unwrap();
        let apple_id = "20261213_060001";
        let dir = root.path().join("imports").join(apple_id);
        fs::create_dir_all(&dir).unwrap();
        let upload = dir.join("export.zip");
        fs::write(&upload, b"zip").unwrap();
        write_import_metadata(
            root.path(),
            apple_id,
            json!({
                "source_hint": "apple_health",
                "file_path": upload,
                "original_filename": "export.zip",
            })
            .as_object()
            .unwrap(),
        )
        .unwrap();
        solstone_core_import_sources::body_status::record(root.path(), apple_id, "facet", 1);
        let Some(ExitEvent::Error(apple_ev)) = super::exit_event_for(root.path(), apple_id) else {
            panic!("expected Apple Health body exit error event");
        };
        assert_eq!(apple_ev.status, None);
        assert_ne!(apple_ev.stage, "saved");
    }

    #[cfg(feature = "full-tests")]
    async fn start_callosum_recorder(
        root: &std::path::Path,
    ) -> (
        solstone_core_callosum::CallosumSocketServer,
        tokio::sync::mpsc::UnboundedReceiver<solstone_core_callosum::CallosumEnvelope>,
        tokio::task::JoinHandle<()>,
    ) {
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
            CallosumSocketServer,
        };
        let sock = root.join("health").join("callosum.sock");
        let server = CallosumSocketServer::bind(sock.clone()).await.unwrap();
        let mut conn = CallosumSocketConnection::new(sock, serde_json::Map::new());
        conn.start();
        while !matches!(
            conn.next_event().await,
            Some(CallosumReceiveEvent::Continuity {
                phase: CallosumConnectionPhase::Connected,
                ..
            })
        ) {}
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = tokio::spawn(async move {
            while let Some(ev) = conn.next_event().await {
                if let CallosumReceiveEvent::Envelope { envelope, .. } = ev {
                    let _ = tx.send(envelope);
                }
            }
        });
        (server, rx, handle)
    }

    #[cfg(feature = "full-tests")]
    async fn collect_importer_events(
        rx: &mut tokio::sync::mpsc::UnboundedReceiver<solstone_core_callosum::CallosumEnvelope>,
    ) -> Vec<solstone_core_callosum::CallosumEnvelope> {
        tokio::time::sleep(Duration::from_millis(80)).await;
        let mut out = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            if ev.tract == "importer" {
                out.push(ev);
            }
        }
        out
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn inprocess_step4_failure_and_cleanup_error_do_not_clobber_sse() {
        let root = TempDir::new().unwrap();
        #[cfg(windows)]
        let _namespace = solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(
            root.path().join("health").join("callosum.sock"),
        );
        let (server, mut rx, reader) = start_callosum_recorder(root.path()).await;

        // 1. Step 4 manifest failure emits ONE importer/error (publication), never a second execution error.
        {
            let id = "20261213_061001";
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let note = dir.join("note.html");
            fs::write(
                &note,
                "<html><body><p>A plain document with enough words to import cleanly into the journal.</p></body></html>",
            )
            .unwrap();
            // Obstruct content_manifest.jsonl with a non-empty directory so Step 4 manifest write fails
            // across crates and platforms without relying on cfg(test) hooks in another crate.
            fs::create_dir_all(dir.join("content_manifest.jsonl")).unwrap();
            fs::write(dir.join("content_manifest.jsonl/blocker"), b"1").unwrap();
            write_import_metadata(
                root.path(),
                id,
                json!({
                    "original_filename": "note.html",
                    "file_path": note,
                    "source_hint": "document",
                })
                .as_object()
                .unwrap(),
            )
            .unwrap();
            let attempt = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            let r = root.path().to_path_buf();
            let src = note.clone();
            let id_owned = id.to_owned();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r.clone(), id_owned.clone(), attempt.generation, move || {
                    super::run_inprocess_import(
                        &r,
                        &src,
                        &id_owned,
                        solstone_core_import::RegistrySource::Document,
                        false,
                        attempt.generation,
                    );
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            let events = collect_importer_events(&mut rx).await;
            let errs: Vec<_> = events
                .iter()
                .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                .collect();
            assert_eq!(errs.len(), 1, "expected 1 error event, got {errs:?}");
            assert_eq!(errs[0].extra["status"], "failed");
            assert_eq!(errs[0].extra["stage"], "publication");
        }

        // 2. Post-completion upload cleanup error emits only importer/completed and zero importer/error.
        {
            let id = "20261213_061002";
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let note = dir.join("note.html");
            fs::write(
                &note,
                "<html><body><p>A second plain document whose upload fingerprint mismatches on cleanup.</p></body></html>",
            )
            .unwrap();
            write_import_metadata(
                root.path(),
                id,
                json!({
                    "original_filename": "note.html",
                    "file_path": note,
                    "source_hint": "document",
                    "originals_policy_v1": true,
                    "staged_original_v1": "note.html",
                    "source_hash": "0".repeat(64),
                })
                .as_object()
                .unwrap(),
            )
            .unwrap();
            let attempt = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            let r = root.path().to_path_buf();
            let src = note.clone();
            let id_owned = id.to_owned();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r.clone(), id_owned.clone(), attempt.generation, move || {
                    super::run_inprocess_import(
                        &r,
                        &src,
                        &id_owned,
                        solstone_core_import::RegistrySource::Document,
                        false,
                        attempt.generation,
                    );
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            let events = collect_importer_events(&mut rx).await;
            let completed: Vec<_> = events
                .iter()
                .filter(|e| e.event == "completed" && e.extra["import_id"] == id)
                .collect();
            let errs: Vec<_> = events
                .iter()
                .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                .collect();
            assert_eq!(completed.len(), 1, "expected completed event: {events:?}");
            assert!(
                errs.is_empty(),
                "cleanup failure after completion must emit zero error events: {errs:?}"
            );
            assert_eq!(
                solstone_core_import::project_import_result(root.path(), id).status,
                solstone_core_import::ProjectionStatus::Success
            );
        }

        reader.abort();
        server.stop().await;
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn run_to_end_and_inprocess_early_exits_announce_accurately_and_guard_generations() {
        use solstone_core_import::{AttemptHolder, ProjectionStatus, attempt_holder};

        let root = TempDir::new().unwrap();
        #[cfg(windows)]
        let _namespace = solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(
            root.path().join("health").join("callosum.sock"),
        );
        let (server, mut rx, reader) = start_callosum_recorder(root.path()).await;

        // 1. Panic announces Failed; unhandled early return announces Unconfirmed.
        for (id, panics, expected_status, expected_wire) in [
            ("20261213_062001", true, ProjectionStatus::Failed, "failed"),
            (
                "20261213_062002",
                false,
                ProjectionStatus::Unconfirmed,
                "unconfirmed",
            ),
        ] {
            let path = root.path().join(format!("imports/{id}/scan.pdf"));
            staged(
                root.path(),
                id,
                Value::Object(metadata(path.display().to_string(), "hash")),
            );
            let attempt = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            let r = root.path().to_path_buf();
            let id_owned = id.to_owned();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r, id_owned, attempt.generation, move || {
                    assert!(!panics, "simulated panic");
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            assert_eq!(projected(root.path(), id), expected_status, "{id}");
            let events = collect_importer_events(&mut rx).await;
            let errs: Vec<_> = events
                .iter()
                .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                .collect();
            assert_eq!(errs.len(), 1, "{id}: {errs:?}");
            assert_eq!(errs[0].extra["status"], expected_wire, "{id}");
            assert_eq!(errs[0].extra["generation"], 1, "{id}");
        }

        // 2. Superseded gen 1 exiting (return or panic) leaves gen 2 Running, Held, and silent.
        for (id, panics) in [("20261213_062003", false), ("20261213_062004", true)] {
            let path = root.path().join(format!("imports/{id}/scan.pdf"));
            staged(
                root.path(),
                id,
                Value::Object(metadata(path.display().to_string(), "hash")),
            );
            let g1 = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            let g2 = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            assert_eq!((g1.generation, g2.generation), (1, 2));
            let r = root.path().to_path_buf();
            let id_owned = id.to_owned();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r, id_owned, g1.generation, move || {
                    assert!(!panics, "superseded panic");
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            assert_eq!(
                projected(root.path(), id),
                ProjectionStatus::Running,
                "{id}"
            );
            assert_eq!(attempt_holder(root.path(), id), AttemptHolder::Held, "{id}");
            let events = collect_importer_events(&mut rx).await;
            assert!(
                events
                    .iter()
                    .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                    .count()
                    == 0,
                "superseded gen 1 must not emit error over active gen 2"
            );
            solstone_core_import::release_attempt(root.path(), id);
        }

        // 3. Unreadable import.json inside run_to_end + run_inprocess_import announces
        // Unavailable/storage with fallback generation and releases the holder.
        {
            let id = "20261213_062005";
            let path = root.path().join(format!("imports/{id}/note.txt"));
            staged(
                root.path(),
                id,
                Value::Object(metadata(path.display().to_string(), "hash")),
            );
            let _g1 = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            let g2 = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            fs::write(
                root.path().join("imports").join(id).join("import.json"),
                b"{corrupt",
            )
            .unwrap();
            let r = root.path().to_path_buf();
            let id_owned = id.to_owned();
            let src = path.clone();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r.clone(), id_owned.clone(), g2.generation, move || {
                    super::run_inprocess_import(
                        &r,
                        &src,
                        &id_owned,
                        solstone_core_import::RegistrySource::Document,
                        false,
                        g2.generation,
                    );
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            assert_ne!(
                attempt_holder(root.path(), id),
                AttemptHolder::Held,
                "corrupt import.json exit must release holder"
            );
            let events = collect_importer_events(&mut rx).await;
            let errs: Vec<_> = events
                .iter()
                .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                .collect();
            assert_eq!(errs.len(), 1, "{errs:?}");
            assert_eq!(errs[0].extra["status"], "unavailable");
            assert_eq!(errs[0].extra["stage"], "storage");
            assert_eq!(errs[0].extra["generation"], 2);
        }

        // 4. Preview refusal announces Unconfirmed when active, and stays silent when superseded.
        for (id, supersede) in [("20261213_062006", false), ("20261213_062007", true)] {
            let dir = root.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            let note = dir.join("note.txt");
            fs::write(&note, "hello preview world").unwrap();
            write_import_metadata(
                root.path(),
                id,
                json!({
                    "original_filename": "note.txt",
                    "file_path": note,
                    "source_hint": "document",
                    "preview": { "token": "bad-token-that-fails-verify" },
                })
                .as_object()
                .unwrap(),
            )
            .unwrap();
            let g1 = solstone_core_import::admit_running_attempt(
                root.path(),
                id,
                super::now_ms() as u64,
                Some("document"),
            )
            .unwrap();
            if supersede {
                solstone_core_import::admit_running_attempt(
                    root.path(),
                    id,
                    super::now_ms() as u64,
                    Some("document"),
                )
                .unwrap();
            }
            let r = root.path().to_path_buf();
            let id_owned = id.to_owned();
            let src = note.clone();
            tokio::task::spawn_blocking(move || {
                super::run_to_end(r.clone(), id_owned.clone(), g1.generation, move || {
                    super::run_inprocess_import(
                        &r,
                        &src,
                        &id_owned,
                        solstone_core_import::RegistrySource::Document,
                        false,
                        g1.generation,
                    );
                })
                .join()
                .unwrap();
            })
            .await
            .unwrap();
            let events = collect_importer_events(&mut rx).await;
            let errs: Vec<_> = events
                .iter()
                .filter(|e| e.event == "error" && e.extra["import_id"] == id)
                .collect();
            if supersede {
                assert_eq!(projected(root.path(), id), ProjectionStatus::Running);
                assert!(
                    errs.is_empty(),
                    "superseded preview refusal must stay silent: {errs:?}"
                );
                solstone_core_import::release_attempt(root.path(), id);
            } else {
                assert_eq!(projected(root.path(), id), ProjectionStatus::Unconfirmed);
                assert_eq!(errs.len(), 1, "{errs:?}");
                assert_eq!(errs[0].extra["status"], "unconfirmed");
                assert_eq!(errs[0].extra["generation"], 1);
            }
        }

        reader.abort();
        server.stop().await;
    }
}

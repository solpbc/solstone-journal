// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::multipart::MultipartError;
use axum::extract::{DefaultBodyLimit, Extension, FromRequest, Multipart, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Map, Value, json};
use solstone_core_callosum::{
    CallosumEnvelope, CallosumOneShotSender, DeviceIngestEvent, DurableEvent, FileDescriptor,
    append_durable_event,
};
use solstone_core_convey_http::envelope::{error_envelope, not_found_fallback};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_format::calendar::{
    CALENDAR_SOURCE, names_calendar_file, validate_calendar_file,
};
use solstone_core_format::obsidian::{
    NOTE_TRANSCRIPT_FILE, NoteChange, OBSIDIAN_SOURCE, names_obsidian_file, validate_obsidian_file,
};
use solstone_core_ingest_contract::{
    CONNECTION_BODY_LIMIT, MAX_PART_BYTES, validate_browser_jsonl,
};
use solstone_core_ingest_resolve::{
    AppliedDisposition, AppliedFile, ApplyError, ApplyResult, ConflictPlan, FailedPlan, IngestFile,
    IngestNotice, IngestNotifier, Resolution, apply_plan, quarantine_failed, resolve_ingest,
};
use solstone_core_journal_io::hold_daily_location_admission;
use solstone_core_segment::photo_receipt::PhotoReceiptStore;
use solstone_core_segment::{
    ContentName, Kind, SegmentDir, StreamHints, advance_bound_stream, hold_source_mutation,
    retry_bound_stream,
};
use solstone_core_sol_link::ledger::{AcceptedSegment, AuthorizationLedger};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use tower_http::limit::RequestBodyLimitLayer;

use crate::model::{IncomingFile, ReasonCode};
use crate::read_routes::ingest_segments;
use crate::stream_identity::bind_ingest_stream;
use crate::validation::{
    validate_access, validate_day, validate_protocol, validate_segment, validate_source,
};

// A terminal segment carries one screen file per tmux session, so an upload
// has to fit a computer with many sessions open. Bytes stay bounded by
// `CONNECTION_BODY_LIMIT`.
const MAX_FILES: usize = 64;
const MAX_PARTS: usize = MAX_FILES + 4;
const MAX_FILENAME_BYTES: usize = 128;
const MAX_HEADERS: usize = 16;
#[derive(Clone)]
pub(crate) struct IngestState {
    pub(crate) journal_root: PathBuf,
    pub(crate) notifier: Arc<dyn IngestNotifier>,
    pub(crate) now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    pub(crate) pdf_reader: Arc<dyn crate::folder::FolderPdfReader>,
    pub(crate) photo_receipts: Arc<dyn PhotoReceiptStore + Send + Sync>,
}

struct CallosumIngestNotifier {
    journal: PathBuf,
    sender: CallosumOneShotSender,
}

impl CallosumIngestNotifier {
    fn new(journal_root: impl AsRef<Path>) -> Self {
        Self {
            journal: journal_root.as_ref().to_path_buf(),
            sender: CallosumOneShotSender::new(
                journal_root.as_ref().join("health/callosum.sock"),
                Duration::from_secs(1),
            ),
        }
    }
}

/// Announce a committed source segment through the same dispatcher as device uploads.
pub fn notify_ingested_files(
    journal: &Path,
    cid: &str,
    source: &str,
    day: &str,
    stream: &str,
    segment: &str,
    files: &[String],
) -> Result<(), Box<dyn Error + Send + Sync>> {
    CallosumIngestNotifier::new(journal).notify(&IngestNotice {
        cid,
        source,
        day,
        stream,
        segment,
        files,
        meta: &Map::new(),
    })
}

impl IngestNotifier for CallosumIngestNotifier {
    fn notify(&self, notice: &IngestNotice<'_>) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut extra = Map::new();
        extra.insert("day".to_owned(), Value::String(notice.day.to_owned()));
        if !notice.cid.is_empty() {
            extra.insert("cid".to_owned(), Value::String(notice.cid.to_owned()));
        }
        extra.insert("source".to_owned(), Value::String(notice.source.to_owned()));
        extra.insert("stream".to_owned(), Value::String(notice.stream.to_owned()));
        extra.insert(
            "segment".to_owned(),
            Value::String(notice.segment.to_owned()),
        );
        extra.insert(
            "files".to_owned(),
            Value::Array(notice.files.iter().cloned().map(Value::String).collect()),
        );
        // A syncing-source arrival from an earlier day is history arriving, not
        // something happening now: the daily catch-up takes it in Band 4, as it
        // does an import's. Calendar notes reach search only and stay `false`.
        extra.insert(
            "batch".to_owned(),
            Value::Bool(
                solstone_core_segment::is_syncing_source_name(notice.source)
                    && notice.source != solstone_core_format::calendar::CALENDAR_SOURCE
                    && notice.day < today(&self.journal, now_ms()).as_str(),
            ),
        );
        extra.insert("meta".to_owned(), Value::Object(notice.meta.clone()));
        let envelope = CallosumEnvelope {
            tract: "observe".to_owned(),
            event: "observing".to_owned(),
            ts: None,
            extra,
        };
        let mut line = serde_json::to_string(&envelope)?;
        line.push('\n');
        // Text families can reach search without waiting for sense or a thinking engine.
        // Calendar notes reach search only: they are not something the owner
        // did, so no processing is asked for them.
        for file in notice.files {
            let path = format!(
                "{}/{}/{}/{}",
                notice.day, notice.stream, notice.segment, file
            );
            if solstone_core_format::content::resolve_spec(&path).is_some() {
                solstone_core_indexer_todo::enqueue_path(&self.journal, Path::new(&path))?;
            }
        }
        if marks_owner_activity(notice.source) {
            self.sender.send_line(&line)?;
        }
        Ok(())
    }

    fn owner_notice(&self, line: &str) {
        let _ = self.sender.send_line(line);
    }
}

#[cfg(test)]
struct TestIngestNotifier;

#[cfg(test)]
impl IngestNotifier for TestIngestNotifier {
    fn notify(&self, _notice: &IngestNotice<'_>) -> Result<(), Box<dyn Error + Send + Sync>> {
        Ok(())
    }
}

/// Whether content from this bound source is something the owner did. A
/// calendar stream holds notes about the owner's calendar, so its arrival
/// neither asks for processing nor marks its day as changed.
fn marks_owner_activity(source: &str) -> bool {
    source != CALENDAR_SOURCE
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn wall_clock_ms() -> Arc<dyn Fn() -> i64 + Send + Sync> {
    Arc::new(now_ms)
}

/// The journal's own day at this moment, in the owner's zone.
pub(crate) fn today(journal: &Path, now_ms: i64) -> String {
    let instant = jiff::Timestamp::from_millisecond(now_ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    solstone_core_time::day_key(
        instant
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
            .date(),
    )
}

/// Build the mergeable linked-device segment-arrival routes.
pub fn api_router(journal_root: impl AsRef<Path>) -> Router {
    let journal_root = journal_root.as_ref();
    api_router_with_notifier(
        journal_root,
        Arc::new(CallosumIngestNotifier::new(journal_root)),
    )
}

fn api_router_with_notifier(
    journal_root: impl AsRef<Path>,
    notifier: Arc<dyn IngestNotifier>,
) -> Router {
    api_router_with(journal_root, notifier, wall_clock_ms())
}

fn api_router_with(
    journal_root: impl AsRef<Path>,
    notifier: Arc<dyn IngestNotifier>,
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
) -> Router {
    api_router_with_pdf(
        journal_root,
        notifier,
        now_ms,
        Arc::new(crate::folder::SystemFolderPdfReader),
    )
}

/// Build the mergeable linked-device segment-arrival routes with a custom
/// [`PhotoReceiptStore`] (for testing or wiring an external store instance).
pub fn api_router_with_receipts(
    journal_root: impl AsRef<Path>,
    photo_receipts: Arc<dyn PhotoReceiptStore + Send + Sync>,
) -> Router {
    let journal_root = journal_root.as_ref();
    api_router_with_pdf_and_receipts(
        journal_root,
        Arc::new(CallosumIngestNotifier::new(journal_root)),
        wall_clock_ms(),
        Arc::new(crate::folder::SystemFolderPdfReader),
        photo_receipts,
    )
}

pub(crate) fn api_router_with_pdf(
    journal_root: impl AsRef<Path>,
    notifier: Arc<dyn IngestNotifier>,
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    pdf_reader: Arc<dyn crate::folder::FolderPdfReader>,
) -> Router {
    let receipts = solstone_core_photos_library::default_photo_receipt_store(journal_root.as_ref());
    api_router_with_pdf_and_receipts(journal_root, notifier, now_ms, pdf_reader, receipts)
}

pub(crate) fn api_router_with_pdf_and_receipts(
    journal_root: impl AsRef<Path>,
    notifier: Arc<dyn IngestNotifier>,
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    pdf_reader: Arc<dyn crate::folder::FolderPdfReader>,
    photo_receipts: Arc<dyn PhotoReceiptStore + Send + Sync>,
) -> Router {
    use crate::folder_photos::{
        FINISH_BODY_LIMIT, SCAN_BODY_LIMIT, SMALL_BODY_LIMIT, configure, non_copy, scan_batch,
        scan_changes, scan_finish, scan_start, status, wanted,
    };
    let folder_photo_scan_routes = Router::new()
        .route(
            "/app/devices/ingest/folder/photos/scan/start",
            post(scan_start),
        )
        .route(
            "/app/devices/ingest/folder/photos/scan/batch",
            post(scan_batch),
        )
        .route(
            "/app/devices/ingest/folder/photos/scan/changes",
            post(scan_changes),
        )
        .layer(DefaultBodyLimit::max(SCAN_BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(SCAN_BODY_LIMIT));
    let folder_photo_finish_routes = Router::new()
        .route(
            "/app/devices/ingest/folder/photos/scan/finish",
            post(scan_finish),
        )
        .layer(DefaultBodyLimit::max(FINISH_BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(FINISH_BODY_LIMIT));
    let folder_photo_small_routes = Router::new()
        .route("/app/devices/ingest/folder/photos/status", post(status))
        .route(
            "/app/devices/ingest/folder/photos/configure",
            post(configure),
        )
        .route("/app/devices/ingest/folder/photos/wanted", get(wanted))
        .route("/app/devices/ingest/folder/photos/non-copy", post(non_copy))
        .layer(DefaultBodyLimit::max(SMALL_BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(SMALL_BODY_LIMIT));
    let folder_photo_routes = Router::new()
        .merge(folder_photo_scan_routes)
        .merge(folder_photo_finish_routes)
        .merge(folder_photo_small_routes);
    Router::new()
        .route("/app/devices/ingest", post(ingest_upload))
        .route("/app/devices/ingest/glow/bundle", get(glow_request))
        .route("/app/devices/ingest/glow/words", get(glow_request))
        .route("/app/devices/ingest/glow/part", post(glow_request))
        .route("/app/devices/ingest/glow/finish", post(glow_request))
        .route("/app/devices/ingest/segments/{day}", get(ingest_segments))
        .route(
            "/app/devices/ingest/obsidian/vaults",
            get(crate::obsidian::obsidian_vaults),
        )
        .route(
            "/app/devices/ingest/folder/supported",
            get(crate::folder::folder_supported),
        )
        .route(
            "/app/devices/ingest/folder/estimate",
            post(crate::folder::folder_estimate),
        )
        .route(
            "/app/devices/ingest/folder/facets",
            get(crate::folder::folder_facets),
        )
        .merge(folder_photo_routes)
        .layer(DefaultBodyLimit::max(CONNECTION_BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(CONNECTION_BODY_LIMIT))
        .with_state(IngestState {
            journal_root: journal_root.as_ref().to_path_buf(),
            notifier,
            now_ms,
            pdf_reader,
            photo_receipts,
        })
}

// Crate-local: a public fallback would swallow the shell's unmatched surface on merge.
#[allow(dead_code)]
#[cfg(not(test))]
pub(crate) fn router(journal_root: impl AsRef<Path>) -> Router {
    api_router(journal_root).fallback(not_found_fallback)
}

#[allow(dead_code)]
#[cfg(test)]
pub(crate) fn router(journal_root: impl AsRef<Path>) -> Router {
    api_router_with_notifier(journal_root, Arc::new(TestIngestNotifier))
        .fallback(not_found_fallback)
}

pub(crate) fn refusal(code: ReasonCode, status: StatusCode, detail: impl Into<String>) -> Response {
    error_envelope(code.as_str(), "Ingest request refused", detail, status).into_response()
}

async fn glow_request(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    request: Request,
) -> Response {
    let cid = match validate_access(&basis) {
        Ok(cid) => cid,
        Err((code, status, detail)) => return refusal(code, status, detail),
    };
    #[cfg(not(feature = "glow-dev"))]
    {
        let _ = (cid, state, request);
        (
            StatusCode::NOT_FOUND,
            Json(
                json!({"status":"failed","error":"Not found","reason_code":"feature_unavailable"}),
            ),
        )
            .into_response()
    }
    #[cfg(feature = "glow-dev")]
    {
        if let Err((code, status, detail)) = validate_protocol(request.headers()) {
            return refusal(code, status, detail);
        }
        crate::glow::handle(state, cid, request).await
    }
}

async fn ingest_upload(
    Extension(basis): Extension<AccessBasis>,
    work: crate::DeviceJob,
    State(state): State<IngestState>,
    request: Request,
) -> Response {
    let cid = match validate_access(&basis) {
        Ok(cid) => cid,
        // The only arm that touches nothing: no ledger write, so it may answer
        // from the async worker.
        Err((code, status, detail)) => return refusal(code, status, detail),
    };
    let protocol = validate_protocol(request.headers());
    // Reading the request body is the one part that must stay on the async
    // worker. Everything after it touches the journal: the durable write takes
    // the source-mutation lock and writes multiple megabytes, and every refusal
    // arm below records activity through the authorization ledger, which takes
    // two nested advisory locks of its own. Convey shares its two async workers
    // with the carrier driver that answers this very device's keepalive PING,
    // so none of that may run here.
    let read = match protocol {
        Ok(()) => Ok(parse_multipart(request).await),
        Err(refusal) => Err(refusal),
    };
    #[cfg(test)]
    let carried_hook = carried_before_apply_hook();
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        let Ok(_writer) = crate::start_device_write(&work) else {
            return StatusCode::FORBIDDEN.into_response();
        };
        #[cfg(test)]
        let _carried_hook = CarriedBeforeApplyHook::install(carried_hook);
        let parsed = match read {
            Err((code, status, detail)) => {
                return refusal_with_activity(&state, &cid, code, status, detail);
            }
            Ok(Err(MultipartFailure::BodyIncomplete)) => {
                // The device's connection dropped while it was still sending.
                // It holds the segment and sends it again, so this is no
                // rejection: recording one would show its owner a failing
                // device until the next upload lands. The answer is the same
                // refusal the wire has always given; the device rarely sees it.
                log::warn!("ingest_body_incomplete cid={cid}");
                return refusal(
                    ReasonCode::MultipartMalformed,
                    StatusCode::BAD_REQUEST,
                    "upload ended before its body was complete",
                );
            }
            Ok(Err(MultipartFailure::Refused(code, detail))) => {
                return refusal_with_activity(&state, &cid, code, StatusCode::BAD_REQUEST, detail);
            }
            Ok(Ok(parsed)) => parsed,
        };
        let envelope = match parse_envelope(parsed.envelope, parsed.files) {
            Ok(envelope) => envelope,
            Err((code, detail, source)) => {
                return finish_ingest_completion(
                    &state,
                    &cid,
                    IngestCompletion::rejected(
                        code,
                        refusal(code, StatusCode::BAD_REQUEST, detail),
                    )
                    .with_source(source),
                );
            }
        };
        write_envelope(&state, &cid, envelope)
    })
    .await
}

struct MultipartInput {
    envelope: String,
    files: Vec<RawFile>,
}
struct RawFile {
    filename: String,
    bytes: Vec<u8>,
}

/// Why a multipart body could not be read: what arrived is refused, or the
/// body stopped arriving before it was complete.
enum MultipartFailure {
    Refused(ReasonCode, String),
    BodyIncomplete,
}

impl From<(ReasonCode, String)> for MultipartFailure {
    fn from((code, detail): (ReasonCode, String)) -> Self {
        Self::Refused(code, detail)
    }
}

/// axum answers 500 for a multipart read only when the request body stream
/// itself failed for a reason other than the size limit: the bytes stopped
/// arriving. Everything it answers 4xx for is about bytes that did arrive.
fn multipart_read_failure(error: &MultipartError, detail: &str) -> MultipartFailure {
    if error.status() == StatusCode::INTERNAL_SERVER_ERROR {
        MultipartFailure::BodyIncomplete
    } else {
        MultipartFailure::Refused(ReasonCode::MultipartMalformed, detail.to_owned())
    }
}

async fn parse_multipart(request: Request) -> Result<MultipartInput, MultipartFailure> {
    let mut multipart = Multipart::from_request(request, &()).await.map_err(|_| {
        (
            ReasonCode::MultipartMalformed,
            "invalid multipart body".to_owned(),
        )
    })?;
    let mut parts = 0usize;
    let mut envelope = None;
    let mut files = Vec::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| multipart_read_failure(&error, "cannot parse multipart part"))?
    {
        parts += 1;
        if parts > MAX_PARTS {
            return Err((
                ReasonCode::MultipartTooManyParts,
                "too many multipart parts".to_owned(),
            )
                .into());
        }
        if field.headers().len() > MAX_HEADERS {
            return Err((
                ReasonCode::MultipartTooManyHeaders,
                "too many multipart headers".to_owned(),
            )
                .into());
        }
        let name = field.name().unwrap_or_default().to_owned();
        let filename = field.file_name().map(ToOwned::to_owned);
        let bytes = bounded_part(field).await?;
        if name == "envelope" {
            if envelope.is_some() {
                return Err((
                    ReasonCode::FieldDuplicate,
                    "envelope appears more than once".to_owned(),
                )
                    .into());
            }
            if filename.is_some() {
                return Err((
                    ReasonCode::MultipartMalformed,
                    "envelope must be a text field".to_owned(),
                )
                    .into());
            }
            envelope = Some(String::from_utf8(bytes).map_err(|_| {
                (
                    ReasonCode::MultipartMalformed,
                    "envelope is not UTF-8".to_owned(),
                )
            })?);
        } else if name == "files" {
            if files.len() == MAX_FILES {
                return Err((
                    ReasonCode::MultipartTooManyFiles,
                    "too many file parts".to_owned(),
                )
                    .into());
            }
            let filename = filename.ok_or_else(|| {
                (
                    ReasonCode::FileNameInvalid,
                    "file part has no filename".to_owned(),
                )
            })?;
            if filename.len() > MAX_FILENAME_BYTES {
                return Err((
                    ReasonCode::MultipartFilenameTooLong,
                    "filename is too long".to_owned(),
                )
                    .into());
            }
            files.push(RawFile { filename, bytes });
        }
    }
    let envelope =
        envelope.ok_or_else(|| (ReasonCode::FieldMissing, "envelope is required".to_owned()))?;
    if files.is_empty() {
        return Err((ReasonCode::FieldMissing, "files are required".to_owned()).into());
    }
    Ok(MultipartInput { envelope, files })
}

async fn bounded_part(
    mut field: axum::extract::multipart::Field<'_>,
) -> Result<Vec<u8>, MultipartFailure> {
    let mut bytes = Vec::new();
    while let Some(chunk) = field
        .chunk()
        .await
        .map_err(|error| multipart_read_failure(&error, "cannot read multipart part"))?
    {
        if bytes
            .len()
            .checked_add(chunk.len())
            .is_none_or(|len| len > MAX_PART_BYTES)
        {
            return Err((
                ReasonCode::MultipartPartTooLarge,
                "multipart part exceeds 64 MiB".to_owned(),
            )
                .into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

mod agent_sessions;

#[derive(Debug)]
struct Envelope {
    day: String,
    segment: String,
    source: String,
    meta: Map<String, Value>,
    files: Vec<IncomingFile>,
    /// The checked lines of an Obsidian upload.
    note_changes: Option<Vec<NoteChange>>,
    /// The checked screenshot of a screenshots upload.
    screenshot: Option<crate::screenshots::CheckedScreenshot>,
    /// The checked folder activity and content parts of a folder upload.
    folder: Option<crate::folder::CheckedFolderUpload>,
    /// The checked asset of a library photo upload.
    photo: Option<crate::photos::CheckedPhoto>,
    /// How a calendar upload's answer names the files it did not write as
    /// sent.
    calendar: Option<crate::calendar::Receipt>,
}

fn parse_envelope(
    text: String,
    raw_files: Vec<RawFile>,
) -> Result<Envelope, (ReasonCode, String, Option<String>)> {
    let Value::Object(mut root) = serde_json::from_str::<Value>(&text).map_err(|_| {
        (
            ReasonCode::EnvelopeInvalid,
            "envelope is not JSON object".to_owned(),
            None,
        )
    })?
    else {
        return Err((
            ReasonCode::EnvelopeInvalid,
            "envelope is not an object".to_owned(),
            None,
        ));
    };
    let raw_source = match root.remove("source") {
        None => String::new(),
        Some(Value::String(source)) => source,
        Some(_) => {
            return Err((
                ReasonCode::SourceInvalidCharacter,
                "source must be a string".to_owned(),
                None,
            ));
        }
    };
    let source = validate_source(raw_source.as_bytes())
        .map_err(|code| (code, "invalid source".to_owned(), None))?;
    parse_envelope_body(root, source.clone(), raw_files)
        .map_err(|(code, detail)| (code, detail, Some(source)))
}

fn parse_envelope_body(
    mut root: Map<String, Value>,
    source: String,
    raw_files: Vec<RawFile>,
) -> Result<Envelope, (ReasonCode, String)> {
    // A generic sender cannot create or amend an owner-marked recording.
    if source.eq_ignore_ascii_case("glow")
        || source.eq_ignore_ascii_case("watch-glow")
        || raw_files.iter().any(|raw| {
            let name = raw.filename.to_ascii_lowercase();
            name.starts_with("glow.")
                || name.starts_with("glow-")
                || name.ends_with(".gwav")
                || name.ends_with(".gframe")
        })
        || root
            .get("meta")
            .and_then(Value::as_object)
            .is_some_and(|meta| meta.keys().any(|key| key.eq_ignore_ascii_case("glow")))
    {
        return Err((ReasonCode::EnvelopeInvalid, "reserved source".to_owned()));
    }
    if root.contains_key("observer") {
        return Err((
            ReasonCode::LegacyObserverField,
            "legacy observer field is not accepted".to_owned(),
        ));
    }
    if root.contains_key("stream") {
        return Err((
            ReasonCode::LegacyStreamField,
            "legacy stream field is not accepted".to_owned(),
        ));
    }
    let day = required_string(&mut root, "day")?;
    validate_day(&day).map_err(|code| (code, "day must be YYYYMMDD".to_owned()))?;
    let segment = required_string(&mut root, "segment")?;
    validate_segment(&segment).map_err(|code| (code, "segment must be HHMMSS_LEN".to_owned()))?;
    let meta = match root.remove("meta") {
        None => Map::new(),
        Some(Value::Object(meta)) => meta,
        Some(_) => {
            return Err((
                ReasonCode::EnvelopeInvalid,
                "meta must be an object".to_owned(),
            ));
        }
    };
    let Value::Array(entries) = root
        .remove("files")
        .ok_or_else(|| (ReasonCode::FieldMissing, "files are required".to_owned()))?
    else {
        return Err((
            ReasonCode::FileMetadataInvalid,
            "files metadata must be an array".to_owned(),
        ));
    };
    if entries.len() != raw_files.len() {
        return Err((
            ReasonCode::FileNameMismatch,
            "envelope files do not match file parts".to_owned(),
        ));
    }
    let mut raw_by_name: BTreeMap<String, RawFile> = BTreeMap::new();
    for raw in raw_files {
        if raw_by_name.insert(raw.filename.clone(), raw).is_some() {
            return Err((
                ReasonCode::FileNameDuplicate,
                "duplicate multipart filename".to_owned(),
            ));
        }
    }
    let mut seen = HashSet::new();
    let mut files = Vec::new();
    for entry in entries {
        let Value::Object(mut entry) = entry else {
            return Err((
                ReasonCode::FileMetadataInvalid,
                "file metadata must be an object".to_owned(),
            ));
        };
        let submitted = match entry.remove("submitted") {
            Some(Value::String(value)) => value,
            Some(_) => {
                return Err((
                    ReasonCode::FileMetadataInvalid,
                    "submitted must be a string".to_owned(),
                ));
            }
            None => {
                return Err((
                    ReasonCode::FieldMissing,
                    "file submitted is required".to_owned(),
                ));
            }
        };
        if !seen.insert(submitted.clone()) {
            return Err((
                ReasonCode::FileNameDuplicate,
                "duplicate submitted filename".to_owned(),
            ));
        }
        ContentName::new(&submitted).map_err(|_| {
            (
                ReasonCode::FileNameInvalid,
                "invalid submitted filename".to_owned(),
            )
        })?;
        let raw = raw_by_name.remove(&submitted).ok_or_else(|| {
            (
                ReasonCode::FileNameMismatch,
                "missing matching file part".to_owned(),
            )
        })?;
        entry.remove("written");
        entry.remove("size");
        entry.remove("sha256");
        files.push(IncomingFile {
            submitted,
            bytes: raw.bytes,
            descriptor_extra: entry,
        });
    }
    agent_sessions::validate(&source, &day, &segment, &files)?;
    crate::photos::reserve_library_photo(&source, &files)?;
    for file in &files {
        if file.submitted.starts_with("browser_") && file.submitted.ends_with(".jsonl") {
            validate_browser_jsonl(&file.bytes)
                .map_err(|error| (ReasonCode::BrowserRecordInvalid, error.to_string()))?;
        }
        validate_calendar_upload(&source, &day, &segment, file)?;
    }
    let note_changes = validate_obsidian_upload(&source, &day, &segment, &files)?;
    let screenshot =
        crate::screenshots::validate_screenshot_upload(&source, &day, &segment, &meta, &files)?;
    let folder = crate::folder::validate_folder_upload(&source, &day, &segment, &meta, &files)?;
    // After every other source's reserved names, so a photos upload carrying
    // one is refused with that source's own code.
    let photo = crate::photos::validate_photos_upload(&source, &meta, &files)?;
    Ok(Envelope {
        day,
        segment,
        source,
        meta,
        files,
        note_changes,
        screenshot,
        folder,
        photo,
        calendar: None,
    })
}

/// Calendar note files arrive only under the calendar source, and that source
/// carries nothing else. Each file is checked line by line before it is kept.
fn validate_calendar_upload(
    source: &str,
    day: &str,
    segment: &str,
    file: &IncomingFile,
) -> Result<(), (ReasonCode, String)> {
    let calendar_source = source == CALENDAR_SOURCE;
    let calendar_name = names_calendar_file(&file.submitted);
    if !calendar_source && !calendar_name {
        return Ok(());
    }
    if !calendar_source {
        return Err((
            ReasonCode::CalendarNoteInvalid,
            "calendar note files are accepted only from the calendar source".to_owned(),
        ));
    }
    if !calendar_name {
        return Err((
            ReasonCode::CalendarNoteInvalid,
            "the calendar source carries only calendar note files".to_owned(),
        ));
    }
    validate_calendar_file(&file.submitted, &file.bytes, day, segment)
        .map(|_| ())
        .map_err(|error| (ReasonCode::CalendarNoteInvalid, error.to_string()))
}

/// Note files arrive only under the Obsidian source, one to an upload, and
/// that source carries nothing else.
fn validate_obsidian_upload(
    source: &str,
    day: &str,
    segment: &str,
    files: &[IncomingFile],
) -> Result<Option<Vec<NoteChange>>, (ReasonCode, String)> {
    let invalid = |detail: &str| (ReasonCode::ObsidianNoteInvalid, detail.to_owned());
    if source != OBSIDIAN_SOURCE {
        if files
            .iter()
            .any(|file| names_obsidian_file(&file.submitted))
        {
            return Err(invalid(
                "note files are accepted only from the obsidian source",
            ));
        }
        return Ok(None);
    }
    let [file] = files else {
        return Err(invalid(
            "the obsidian source carries one note file per upload",
        ));
    };
    if !names_obsidian_file(&file.submitted) {
        return Err(invalid("the obsidian source carries only note files"));
    }
    validate_obsidian_file(&file.submitted, &file.bytes, day, segment)
        .map(Some)
        .map_err(|error| (ReasonCode::ObsidianNoteInvalid, error.to_string()))
}

fn stream_kind(source: &str) -> Kind {
    if source == "browser" {
        Kind::Browser
    } else {
        Kind::Observed
    }
}

fn required_string(
    root: &mut Map<String, Value>,
    name: &str,
) -> Result<String, (ReasonCode, String)> {
    match root.remove(name) {
        None => Err((ReasonCode::FieldMissing, format!("{name} is required"))),
        Some(Value::String(value)) => Ok(value),
        Some(_) => Err((
            if name == "day" {
                ReasonCode::DayInvalid
            } else {
                ReasonCode::SegmentInvalid
            },
            format!("{name} must be a string"),
        )),
    }
}

/// Write one multipart envelope through the resolve/apply segment boundary.
///
/// `solstone-core-segment` deliberately offers exclusive writes per file, not
/// a batch transaction. A multi-file request can therefore hold earlier files
/// before a later conflict. A non-Stale apply failure still emits a
/// `device_ingest` event scoped to the files that landed, then returns the
/// failure response. This is bounded and self-healing: resolution re-enters
/// exactly once when apply detects drift, so earlier idempotent writes become
/// held files on the fresh plan. A second consecutive drift surfaces honestly
/// as an error; it is not silently retried a third time. A transactional repair
/// requires a new segment-crate batch primitive and is out of scope here.
///
/// The stream identity is bound once, up front, and advanced once, for
/// whichever segment key the content actually lands under. A rare
/// `StreamBindingConflict` at advance time (a non-native writer hijacked the
/// binding between the bind-time check and this call) surfaces as a `failed`
/// outcome; it is self-healing the same way, since the content and its event
/// are already durably written and idempotent by the time it can occur.
fn write_envelope(state: &IngestState, cid: &str, mut envelope: Envelope) -> Response {
    let _restore_use = match solstone_core_journal_io::whole_journal_restore::begin_target_use(
        &state.journal_root,
    ) {
        Ok(guard) => guard,
        Err(_) => {
            if let Some(photo) = envelope.photo.as_ref() {
                return crate::photos::restore_pending_response(photo);
            }
            return refusal(
                ReasonCode::JournalWriteFailed,
                StatusCode::CONFLICT,
                "whole-journal restore is pending",
            );
        }
    };
    // A library photo takes no source lock: its receipt holds the photos
    // holding lock across the whole receipt, which serializes every photo.
    if let Some(photo) = envelope.photo.take() {
        let jpeg = envelope
            .files
            .first()
            .map_or(&[][..], |file| file.bytes.as_slice());
        return crate::photos::write_photo(state, cid, &photo, jpeg);
    }
    // Location uploads share the daily admission lock with place, accuracy,
    // removal, and publication writers. Other sources do not take it. It is
    // acquired before the source lock and is not taken again inside the write.
    let _location_admission = if envelope.source == "location" {
        match hold_daily_location_admission(&state.journal_root) {
            Ok(lock) => Some(lock),
            Err(error) => {
                log::warn!("location admission lock unavailable: {error}");
                return finish_ingest_completion(
                    state,
                    cid,
                    IngestCompletion::rejected(
                        ReasonCode::LocationLockUnavailable,
                        outcome_error(
                            "retryable",
                            ReasonCode::LocationLockUnavailable,
                            StatusCode::SERVICE_UNAVAILABLE,
                            "location uploads are temporarily unavailable; try again",
                        ),
                    )
                    .with_source(Some(envelope.source.clone())),
                );
            }
        }
    } else {
        None
    };
    // Keep resolve/apply and notification receipts in one source mutation.
    // Stream, registry, segment and manifest locks are acquired inside this
    // existing source-lock boundary, never before it.
    let _source_mutation_lock = match hold_source_mutation(&state.journal_root, &envelope.source) {
        Ok(lock) => lock,
        Err(error) => {
            log::warn!("ingest source mutation lock unavailable: {error}");
            let (code, detail) = if envelope.source == "location" {
                (
                    ReasonCode::LocationLockUnavailable,
                    "location uploads are temporarily unavailable; try again",
                )
            } else {
                (
                    ReasonCode::JournalWriteFailed,
                    "cannot resolve or write journal content",
                )
            };
            return finish_ingest_completion(
                state,
                cid,
                IngestCompletion::rejected(
                    code,
                    outcome_error("retryable", code, StatusCode::SERVICE_UNAVAILABLE, detail),
                )
                .with_source(Some(envelope.source.clone())),
            );
        }
    };
    let source = Some(envelope.source.clone());
    let completion = if agent_sessions::handles(&envelope.source) {
        agent_sessions::receive(state, cid, envelope)
    } else if envelope.note_changes.is_some() {
        write_note_changes(state, cid, envelope)
    } else if envelope.screenshot.is_some() {
        write_screenshot(state, cid, envelope)
    } else if envelope.folder.is_some() {
        let mut envelope = envelope;
        let upload = envelope.folder.take().expect("folder upload checked");
        crate::folder::write_folder(
            state,
            cid,
            envelope.day,
            envelope.segment,
            envelope.meta,
            upload,
        )
    } else if envelope.source == CALENDAR_SOURCE {
        write_calendar(state, cid, envelope)
    } else {
        write_envelope_inner(state, cid, envelope, None)
    }
    .with_source(source);
    finish_ingest_completion(state, cid, completion)
}

/// Turn an Obsidian upload into its window's memory and write that the
/// ordinary way. The note's text never reaches the segment; only what changed
/// does. The caller holds the source lock, so uploads apply one at a time.
fn write_note_changes(state: &IngestState, cid: &str, mut envelope: Envelope) -> IngestCompletion {
    let write_failed = |detail: &str| {
        IngestCompletion::rejected(
            ReasonCode::JournalWriteFailed,
            outcome_error(
                "failed",
                ReasonCode::JournalWriteFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                detail,
            ),
        )
    };
    // Nothing may be dated after the journal's today. The device holds the
    // file and sends it again once the journal's day has caught up.
    if envelope.day > today(&state.journal_root, (state.now_ms)()) {
        return IngestCompletion::rejected(
            ReasonCode::ObsidianNoteAhead,
            refusal(
                ReasonCode::ObsidianNoteAhead,
                StatusCode::CONFLICT,
                "this window is later than the journal's today; send it again later",
            ),
        );
    }
    let changes = envelope.note_changes.take().unwrap_or_default();
    let prepared = match crate::obsidian::prepare(&state.journal_root, changes) {
        Ok(prepared) => prepared,
        Err(error) => {
            log::warn!("obsidian note state unreadable: {error}");
            return write_failed("cannot read note state");
        }
    };
    let Some(transcript) = prepared.transcript.as_ref() else {
        // Nothing here is new: a resend, or a second device reporting what
        // the journal already has.
        if let Err(error) = prepared.commit(&state.journal_root, cid) {
            log::warn!("obsidian note state not saved: {error}");
            return write_failed("cannot save note state");
        }
        let body = json!({
            "status": "duplicate",
            "existing_segment": envelope.segment,
            "message": "Nothing new in this file",
            "file_descriptors": [],
            "meta": envelope.meta,
        });
        return IngestCompletion::accepted(
            envelope.day,
            envelope.segment,
            Json(body).into_response(),
        );
    };
    envelope.files = vec![IncomingFile {
        submitted: NOTE_TRANSCRIPT_FILE.to_owned(),
        bytes: transcript.as_bytes().to_vec(),
        descriptor_extra: Map::new(),
    }];
    let completion = write_envelope_inner(state, cid, envelope, Some(transcript));
    if !matches!(completion.activity, IngestActivity::Accepted(_)) {
        return completion;
    }
    if let Err(error) = prepared.commit(&state.journal_root, cid) {
        log::warn!("obsidian note state not saved: {error}");
        return write_failed("cannot save note state");
    }
    completion
}

/// Keep one screenshot, once. The caller holds the screenshots source lock, so
/// uploads from every device apply one at a time against the source's record
/// of what it received.
fn write_screenshot(state: &IngestState, cid: &str, mut envelope: Envelope) -> IngestCompletion {
    // Nothing may be dated after the journal's today. The device holds the
    // screenshot and sends it again once the journal's day has caught up.
    if envelope.day > today(&state.journal_root, (state.now_ms)()) {
        return IngestCompletion::rejected(
            ReasonCode::ScreenshotAhead,
            refusal(
                ReasonCode::ScreenshotAhead,
                StatusCode::CONFLICT,
                "this screenshot is later than the journal's today; send it again later",
            ),
        );
    }
    let Some(screenshot) = envelope.screenshot.take() else {
        return write_envelope_inner(state, cid, envelope, None);
    };
    match crate::screenshots::lookup(&state.journal_root, &screenshot.id) {
        Ok(Some(received)) => {
            // Already taken in, from this device or another, and still in the
            // journal or not: the owner may have deleted it, and a sync never
            // brings that back.
            let body = json!({
                "status": "duplicate",
                "existing_segment": received.segment,
                "message": "This screenshot is already in the journal",
                "file_descriptors": [],
                "meta": envelope.meta,
            });
            return IngestCompletion::accepted(
                envelope.day,
                envelope.segment,
                Json(body).into_response(),
            );
        }
        Ok(None) => {}
        Err(error) => {
            log::warn!("screenshots received record unreadable: {error}");
            return IngestCompletion::rejected(
                ReasonCode::JournalReadFailed,
                outcome_error(
                    "retryable",
                    ReasonCode::JournalReadFailed,
                    StatusCode::SERVICE_UNAVAILABLE,
                    "cannot read what this source has received; try again",
                ),
            );
        }
    }
    let completion = write_envelope_inner(state, cid, envelope, None);
    // Remember it only once it is durably in the journal. A crash in between
    // is answered by the segment's own duplicate on the resend, which then
    // records it here.
    let IngestActivity::Accepted(landed) = &completion.activity else {
        return completion;
    };
    let received = crate::screenshots::Received {
        day: landed.day.clone(),
        segment: landed.name.clone(),
        received_at: activity_timestamp((state.now_ms)()),
    };
    if let Err(error) = crate::screenshots::record(&state.journal_root, &screenshot.id, &received) {
        log::warn!("screenshots received record not saved: {error}");
        return IngestCompletion::rejected(
            ReasonCode::JournalWriteFailed,
            outcome_error(
                "failed",
                ReasonCode::JournalWriteFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot record what this source has received",
            ),
        );
    }
    completion
}

/// Write only what is new in a calendar upload. The caller holds the calendar
/// source lock, so uploads from every device apply one at a time against the
/// source's record of what it took in.
fn write_calendar(state: &IngestState, cid: &str, mut envelope: Envelope) -> IngestCompletion {
    let write_failed = || {
        IngestCompletion::rejected(
            ReasonCode::JournalWriteFailed,
            outcome_error(
                "failed",
                ReasonCode::JournalWriteFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot record what this source has received",
            ),
        )
    };
    let files = std::mem::take(&mut envelope.files);
    let prepared = match crate::calendar::prepare(&state.journal_root, files) {
        Ok(prepared) => prepared,
        Err(error) => {
            log::warn!("calendar received record unreadable: {error}");
            return IngestCompletion::rejected(
                ReasonCode::JournalReadFailed,
                outcome_error(
                    "retryable",
                    ReasonCode::JournalReadFailed,
                    StatusCode::SERVICE_UNAVAILABLE,
                    "cannot read what this source has received; try again",
                ),
            );
        }
    };
    if prepared.files.is_empty() {
        // Every event here is already in the journal as these notes say: a
        // resend, or a second device reporting what the journal already has.
        if let Err(error) = prepared.commit(&state.journal_root) {
            log::warn!("calendar received record not saved: {error}");
            return write_failed();
        }
        let body = json!({
            "status": "duplicate",
            "existing_segment": envelope.segment,
            "message": "Nothing new in this file",
            "file_descriptors": prepared.receipt.held(),
            "meta": envelope.meta,
        });
        return IngestCompletion::accepted(
            envelope.day,
            envelope.segment,
            Json(body).into_response(),
        );
    }
    envelope.files = prepared.files.clone();
    envelope.calendar = Some(prepared.receipt.clone());
    let completion = write_envelope_inner(state, cid, envelope, None);
    if !matches!(completion.activity, IngestActivity::Accepted(_)) {
        return completion;
    }
    if let Err(error) = prepared.commit(&state.journal_root) {
        log::warn!("calendar received record not saved: {error}");
        return write_failed();
    }
    completion
}

fn write_envelope_inner(
    state: &IngestState,
    cid: &str,
    envelope: Envelope,
    note_display: Option<&solstone_core_format::stored_markdown::Document>,
) -> IngestCompletion {
    let hints = StreamHints {
        kind: Some(stream_kind(&envelope.source)),
        host: None,
        platform: None,
    };
    // Bind the (cid, source)-owned stream identity once, up front. The chain
    // is advanced separately, below, only once we know which segment key the
    // content actually landed under — never once per collision-retry attempt.
    let bound = match bind_ingest_stream(
        &state.journal_root,
        &envelope.day,
        &envelope.segment,
        cid,
        &envelope.source,
        &hints,
    ) {
        Ok(bound) => bound,
        Err((code, status, detail)) if status.is_client_error() => {
            return IngestCompletion::rejected(code, refusal(code, status, detail));
        }
        Err((code, status, detail)) => {
            return IngestCompletion::rejected(
                code,
                outcome_error("failed", code, status, &detail),
            );
        }
    };
    let requested = envelope.segment.clone();
    let files = match envelope
        .files
        .iter()
        .map(|file| {
            ContentName::new(&file.submitted)
                .map(|name| IngestFile {
                    name,
                    bytes: file.bytes.as_slice(),
                })
                .map_err(|_| ())
        })
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(files) => files,
        Err(()) => {
            return IngestCompletion::rejected(
                ReasonCode::FileNameInvalid,
                outcome_error(
                    "failed",
                    ReasonCode::FileNameInvalid,
                    StatusCode::BAD_REQUEST,
                    "invalid file name",
                ),
            );
        }
    };
    // A segment the owner removed and a device sends again is new data and comes
    // back: its tombstone gives way and the segment is written as it arrives.
    // Only a removal still part-way through refuses, with the answer this case
    // always had (a 500 `failed` outcome), so devices in the field retry later.
    match segment_removed(
        &state.journal_root,
        &envelope.day,
        &bound.stream,
        &requested,
    ) {
        Ok(false) => {}
        Ok(true) => {
            return IngestCompletion::rejected(
                ReasonCode::SegmentRemoved,
                outcome_error(
                    "failed",
                    ReasonCode::SegmentRemoved,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "this segment is being removed",
                ),
            );
        }
        Err(()) => {
            return IngestCompletion::rejected(
                ReasonCode::JournalReadFailed,
                outcome_error(
                    "failed",
                    ReasonCode::JournalReadFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot read segment",
                ),
            );
        }
    }
    let applied = match resolve_and_apply(
        state,
        &envelope.day,
        &bound.stream,
        &requested,
        &files,
        true,
    ) {
        Ok(ApplyPhase::Applied(result)) => result,
        Ok(ApplyPhase::Conflict(_plan)) => {
            return IngestCompletion::rejected(
                ReasonCode::ContentConflict,
                outcome_error(
                    "conflict",
                    ReasonCode::ContentConflict,
                    StatusCode::CONFLICT,
                    "held sidecar bytes conflict",
                ),
            );
        }
        Ok(ApplyPhase::Failed(plan)) => {
            if quarantine_failed(&state.journal_root, &envelope.day, &plan, &files).is_err() {
                return IngestCompletion::rejected(
                    ReasonCode::JournalWriteFailed,
                    outcome_error(
                        "failed",
                        ReasonCode::JournalWriteFailed,
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "cannot quarantine failed ingest",
                    ),
                );
            }
            return IngestCompletion::rejected(
                ReasonCode::SegmentAllocationFailed,
                outcome_error(
                    "failed",
                    ReasonCode::SegmentAllocationFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "segment allocation attempts exhausted",
                ),
            );
        }
        Ok(ApplyPhase::Partial(partial)) => {
            return append_partial_and_fail(state, cid, &envelope, &bound.stream, partial);
        }
        Err(_) => {
            return IngestCompletion::rejected(
                ReasonCode::JournalWriteFailed,
                outcome_error(
                    "failed",
                    ReasonCode::JournalWriteFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot resolve or write journal content",
                ),
            );
        }
    };
    if let Some(document) = note_display
        && applied.files.iter().any(|file| {
            file.name.as_str() == NOTE_TRANSCRIPT_FILE
                && file.disposition == AppliedDisposition::Written
        })
        && let Err(error) = crate::obsidian_display::save(applied.segment.path(), document)
    {
        log::warn!("obsidian display receipt could not be saved: {error}");
    }
    let mut descriptors = descriptors(&envelope.files, &applied.files);
    if let Some(receipt) = &envelope.calendar {
        descriptors = receipt.restore(descriptors);
    }
    // Re-announce retained bytes only until a successful send is recorded. Replaying
    // every successful duplicate would dirty the day again in the consumer.
    let announced_files = match solstone_core_ingest_resolve::pending_ingest_notifications(
        &applied.segment,
        &applied.files,
    ) {
        Ok(files) => files,
        Err(_) => {
            return IngestCompletion::rejected(
                ReasonCode::JournalWriteFailed,
                outcome_error(
                    "failed",
                    ReasonCode::JournalWriteFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot read ingest notification receipts",
                ),
            );
        }
    };
    let outcome = match applied.status {
        solstone_core_ingest_resolve::PlanStatus::Ok => "ok",
        solstone_core_ingest_resolve::PlanStatus::Collision => "collision",
        solstone_core_ingest_resolve::PlanStatus::Duplicate => "duplicate",
    };
    let any_written = applied
        .files
        .iter()
        .any(|file| file.disposition == AppliedDisposition::Written);
    let all_unwritten = applied
        .files
        .iter()
        .all(|file| file.disposition == AppliedDisposition::Unwritten);
    // A receipt is appended only after the dirty marker succeeds, so when this
    // upload wrote nothing new the receipts already on the segment are the
    // evidence for both decisions below.
    let prior_receipts = if any_written || all_unwritten {
        Vec::new()
    } else {
        match crate::listing::segment_events(
            &state.journal_root,
            applied.segment.path(),
            &envelope.day,
            &bound.stream,
            &applied.landed_segment,
            cid,
            &envelope.source,
        ) {
            Ok(receipts) => receipts,
            Err(_) => {
                return IngestCompletion::rejected(
                    ReasonCode::EventAppendFailed,
                    outcome_error(
                        "failed",
                        ReasonCode::EventAppendFailed,
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "cannot read ingest receipts",
                    ),
                );
            }
        }
    };
    // Reuse that evidence on a held-byte retry instead of invalidating a
    // completed day.
    let needs_dirty_marker = any_written
        || applied
            .files
            .iter()
            .filter(|file| file.disposition == AppliedDisposition::AlreadyHeld)
            .any(|file| {
                !prior_receipts.iter().any(|receipt| {
                    matches!(receipt.outcome.as_str(), "accepted" | "duplicate")
                        && receipt.files.iter().any(|held| {
                            held.written == file.name.as_str()
                                && held.size == file.size
                                && held.sha256 == file.sha256
                        })
                })
            });
    if needs_dirty_marker && marks_owner_activity(&envelope.source) {
        // A later custody failure intentionally leaves this day dirty.
        if solstone_core_ingest_resolve::bump_stream_marker(&state.journal_root, &envelope.day)
            .is_err()
        {
            return IngestCompletion::rejected(
                ReasonCode::StreamMarkerBumpFailed,
                outcome_error(
                    "failed",
                    ReasonCode::StreamMarkerBumpFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot advance stream marker",
                ),
            );
        }
    }
    let receipt = device_ingest_event(
        cid,
        &envelope,
        &bound.stream,
        &applied.landed_segment,
        descriptors.clone(),
        if outcome == "duplicate" {
            "duplicate"
        } else {
            "accepted"
        },
    );
    // A device that re-sends a segment the journal already holds gets the same
    // answer each time. Recording every repeat added one identical row per retry
    // and no custody evidence, so a receipt already on the segment is not
    // appended again.
    let already_recorded = prior_receipts.iter().any(|prior| prior == &receipt);
    if !already_recorded
        && append_durable_event(applied.segment.path(), &DurableEvent::DeviceIngest(receipt))
            .is_err()
    {
        return IngestCompletion::rejected(
            ReasonCode::EventAppendFailed,
            outcome_error(
                "failed",
                ReasonCode::EventAppendFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot append ingest event",
            ),
        );
    }
    let complete_stream = if applied.should_advance {
        advance_bound_stream
    } else {
        retry_bound_stream
    };
    if complete_stream(
        &bound.stream,
        &envelope.day,
        &applied.landed_segment,
        &applied.segment,
        hints.clone(),
        cid,
        &envelope.source,
    )
    .is_err()
    {
        return IngestCompletion::rejected(
            ReasonCode::StreamAdvanceFailed,
            outcome_error(
                "failed",
                ReasonCode::StreamAdvanceFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot advance stream",
            ),
        );
    }
    if solstone_core_ingest_resolve::complete_stream_advance(&applied.segment).is_err() {
        return IngestCompletion::rejected(
            ReasonCode::JournalWriteFailed,
            outcome_error(
                "failed",
                ReasonCode::JournalWriteFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot complete ingest stream metadata",
            ),
        );
    }
    if !announced_files.is_empty() {
        let notice = IngestNotice {
            cid,
            source: &envelope.source,
            day: &envelope.day,
            stream: &bound.stream,
            segment: &applied.landed_segment,
            files: &announced_files,
            meta: &envelope.meta,
        };
        if let Err(error) = state.notifier.notify(&notice) {
            log::warn!("ingest notification failed: {error}");
            return IngestCompletion::rejected(
                ReasonCode::NotifyFailed,
                outcome_error(
                    "failed",
                    ReasonCode::NotifyFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot notify ingest listeners",
                ),
            );
        }
        if solstone_core_ingest_resolve::record_ingest_notification(
            &applied.segment,
            &applied.files,
            &announced_files,
        )
        .is_err()
        {
            return IngestCompletion::rejected(
                ReasonCode::JournalWriteFailed,
                outcome_error(
                    "failed",
                    ReasonCode::JournalWriteFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot record ingest notification receipt",
                ),
            );
        }
    }
    let written_names: Vec<String> = descriptors
        .iter()
        .map(|file| file.written.clone())
        .collect();
    let accepted_day = envelope.day.clone();
    let accepted_segment = applied.landed_segment.clone();
    let body = match outcome {
        "duplicate" => {
            json!({"status":"duplicate", "existing_segment": applied.landed_segment, "message":"All files already received", "file_descriptors":descriptors, "meta": envelope.meta})
        }
        "collision" => {
            json!({"status":"collision", "segment":applied.landed_segment, "segment_original":requested, "files":written_names, "bytes":total_size(&envelope.files), "file_descriptors":descriptors, "meta":envelope.meta})
        }
        _ => {
            json!({"status":"ok", "segment":applied.landed_segment, "files":written_names, "bytes":total_size(&envelope.files), "file_descriptors":descriptors, "meta":envelope.meta})
        }
    };
    IngestCompletion::accepted(accepted_day, accepted_segment, Json(body).into_response())
}

enum ApplyPhase {
    Applied(ApplyResult),
    Conflict(ConflictPlan),
    Failed(FailedPlan),
    Partial(PartialApply),
}

struct PartialApply {
    applied: Vec<AppliedFile>,
    landed_segment: String,
    segment: SegmentDir,
}

fn append_partial_and_fail(
    state: &IngestState,
    cid: &str,
    envelope: &Envelope,
    stream: &str,
    partial: PartialApply,
) -> IngestCompletion {
    let descriptors = written_descriptors(&partial.applied);
    let announced_files = descriptors
        .iter()
        .map(|file| file.written.clone())
        .collect::<Vec<_>>();
    if !announced_files.is_empty()
        && marks_owner_activity(&envelope.source)
        && solstone_core_ingest_resolve::bump_stream_marker(&state.journal_root, &envelope.day)
            .is_err()
    {
        return IngestCompletion::rejected(
            ReasonCode::StreamMarkerBumpFailed,
            outcome_error(
                "failed",
                ReasonCode::StreamMarkerBumpFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot advance stream marker",
            ),
        );
    }
    let receipt = device_ingest_event(
        cid,
        envelope,
        stream,
        &partial.landed_segment,
        descriptors,
        "accepted",
    );
    if append_durable_event(partial.segment.path(), &DurableEvent::DeviceIngest(receipt)).is_err() {
        return IngestCompletion::rejected(
            ReasonCode::EventAppendFailed,
            outcome_error(
                "failed",
                ReasonCode::EventAppendFailed,
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot append ingest event",
            ),
        );
    }
    if !announced_files.is_empty() {
        let notice = IngestNotice {
            cid,
            source: &envelope.source,
            day: &envelope.day,
            stream,
            segment: &partial.landed_segment,
            files: &announced_files,
            meta: &envelope.meta,
        };
        match state.notifier.notify(&notice) {
            Err(error) => log::warn!("partial ingest notification failed: {error}"),
            Ok(()) => {
                if let Err(error) = solstone_core_ingest_resolve::record_ingest_notification(
                    &partial.segment,
                    &partial.applied,
                    &announced_files,
                ) {
                    log::warn!("partial ingest notification receipt failed: {error}");
                }
            }
        }
    }
    IngestCompletion::rejected(
        ReasonCode::JournalWriteFailed,
        outcome_error(
            "failed",
            ReasonCode::JournalWriteFailed,
            StatusCode::INTERNAL_SERVER_ERROR,
            "cannot resolve or write journal content",
        ),
    )
}

fn device_ingest_event(
    cid: &str,
    envelope: &Envelope,
    stream: &str,
    landed_segment: &str,
    files: Vec<FileDescriptor>,
    outcome: &str,
) -> DeviceIngestEvent {
    DeviceIngestEvent {
        record_type: "device_ingest".to_owned(),
        record_version: 1,
        outcome: outcome.to_owned(),
        protocol_version: 3,
        cid: cid.to_owned(),
        source: envelope.source.clone(),
        stream: stream.to_owned(),
        day: envelope.day.clone(),
        segment: landed_segment.to_owned(),
        files,
        meta: envelope.meta.clone(),
        extra: Map::new(),
    }
}

fn written_descriptors(applied: &[AppliedFile]) -> Vec<FileDescriptor> {
    applied
        .iter()
        .filter(|file| file.disposition == AppliedDisposition::Written)
        .map(|file| {
            let mut extra = Map::new();
            extra.insert(
                "disposition".to_owned(),
                Value::String("written".to_owned()),
            );
            FileDescriptor {
                submitted: file.name.as_str().to_owned(),
                written: file.name.as_str().to_owned(),
                size: file.size,
                sha256: file.sha256.clone(),
                extra,
            }
        })
        .collect()
}

// The hook stays thread-local: cargo runs these tests in one process, in
// parallel, and a process-global would let one test's fault fire inside
// another's upload. It is shared behind an `Arc` rather than owned so the
// installing thread can hand a handle to the blocking-pool thread that now
// performs the durable write, without giving it up — a test that drives the
// route twice still has its hook installed for the second call.
#[cfg(test)]
type BeforeApplyHook =
    std::sync::Arc<std::sync::Mutex<dyn FnMut(&solstone_core_ingest_resolve::ApplyPlan) + Send>>;

#[cfg(test)]
thread_local! {
    static BEFORE_APPLY_HOOK: std::cell::RefCell<Option<BeforeApplyHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn set_before_apply_hook(
    hook: impl FnMut(&solstone_core_ingest_resolve::ApplyPlan) + Send + 'static,
) {
    BEFORE_APPLY_HOOK.with(|slot| {
        assert!(
            slot.borrow().is_none(),
            "test apply hook is already installed"
        );
        *slot.borrow_mut() = Some(std::sync::Arc::new(std::sync::Mutex::new(hook)));
    });
}

#[cfg(test)]
fn clear_before_apply_hook() {
    BEFORE_APPLY_HOOK.with(|slot| *slot.borrow_mut() = None);
}

#[cfg(test)]
fn run_before_apply_hook(plan: &solstone_core_ingest_resolve::ApplyPlan) {
    let hook = BEFORE_APPLY_HOOK.with(|slot| slot.borrow().clone());
    if let Some(hook) = hook {
        (hook.lock().expect("test apply hook"))(plan);
    }
}

/// A handle to the installed hook, for the thread that will run the write.
#[cfg(test)]
fn carried_before_apply_hook() -> Option<BeforeApplyHook> {
    BEFORE_APPLY_HOOK.with(|slot| slot.borrow().clone())
}

/// Installs a carried hook for the duration of one blocking task and removes it
/// again, so a pooled thread never keeps a fault armed for the next task on it.
#[cfg(test)]
struct CarriedBeforeApplyHook;

#[cfg(test)]
impl CarriedBeforeApplyHook {
    fn install(hook: Option<BeforeApplyHook>) -> Self {
        BEFORE_APPLY_HOOK.with(|slot| *slot.borrow_mut() = hook);
        Self
    }
}

#[cfg(test)]
impl Drop for CarriedBeforeApplyHook {
    fn drop(&mut self) {
        BEFORE_APPLY_HOOK.with(|slot| *slot.borrow_mut() = None);
    }
}

fn segment_removed(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Result<bool, ()> {
    let segment = SegmentDir::resolve(journal_root, day, segment, stream).map_err(|_| ())?;
    // Only a removal still in progress refuses; a removed segment's tombstone
    // gives way to the segment arriving again.
    solstone_core_segment::reclaim_for_arrival(segment.path())
        .map(|arrival| arrival == solstone_core_segment::Arrival::Removing)
        .map_err(|_| ())
}

fn resolve_and_apply(
    state: &IngestState,
    day: &str,
    stream: &str,
    requested_segment: &str,
    files: &[IngestFile<'_>],
    retry_stale: bool,
) -> Result<ApplyPhase, ()> {
    let resolve = if matches!(files,[file] if matches!(file.name.as_str(),"claude_code_transcript.jsonl"|"codex_transcript.jsonl"))
    {
        solstone_core_ingest_resolve::resolve_reserved
    } else {
        resolve_ingest
    };
    match resolve(&state.journal_root, day, stream, requested_segment, files).map_err(|_| ())? {
        Resolution::Conflict(plan) => Ok(ApplyPhase::Conflict(plan)),
        Resolution::Failed(plan) => Ok(ApplyPhase::Failed(plan)),
        Resolution::Apply(plan) => {
            #[cfg(test)]
            run_before_apply_hook(&plan);
            match apply_plan(&plan, files) {
                Ok(result) => Ok(ApplyPhase::Applied(result)),
                Err(failure) if matches!(failure.error, ApplyError::Stale) && retry_stale => {
                    resolve_and_apply(state, day, stream, requested_segment, files, false)
                }
                Err(failure)
                    if failure
                        .applied
                        .iter()
                        .any(|file| file.disposition == AppliedDisposition::Written) =>
                {
                    Ok(ApplyPhase::Partial(PartialApply {
                        applied: failure.applied,
                        landed_segment: plan.landed_segment,
                        segment: plan.segment,
                    }))
                }
                Err(_) => Err(()),
            }
        }
    }
}

fn descriptors(files: &[IncomingFile], applied: &[AppliedFile]) -> Vec<FileDescriptor> {
    files
        .iter()
        .zip(applied)
        .map(|(file, applied)| {
            let mut extra = file.descriptor_extra.clone();
            extra.insert(
                "disposition".to_owned(),
                Value::String(
                    match applied.disposition {
                        AppliedDisposition::Written => "written",
                        AppliedDisposition::AlreadyHeld => "already_held",
                        AppliedDisposition::Unwritten => "received_not_written",
                    }
                    .to_owned(),
                ),
            );
            FileDescriptor {
                submitted: file.submitted.clone(),
                written: applied.name.as_str().to_owned(),
                size: applied.size,
                sha256: applied.sha256.clone(),
                extra,
            }
        })
        .collect()
}
fn total_size(files: &[IncomingFile]) -> u64 {
    files.iter().map(|file| file.bytes.len() as u64).sum()
}
pub(crate) fn outcome_error(
    outcome: &str,
    code: ReasonCode,
    status: StatusCode,
    detail: &str,
) -> Response {
    (status, Json(json!({"status":outcome,"error":"Ingest request failed","reason_code":code.as_str(),"detail":detail}))).into_response()
}

pub(crate) enum IngestActivity {
    Accepted(AcceptedSegment),
    Rejected(ReasonCode),
}

pub(crate) struct IngestCompletion {
    response: Response,
    activity: IngestActivity,
    source: Option<String>,
}

impl IngestCompletion {
    pub(crate) fn accepted(day: String, name: String, response: Response) -> Self {
        Self {
            response,
            activity: IngestActivity::Accepted(AcceptedSegment { day, name }),
            source: None,
        }
    }

    pub(crate) fn rejected(code: ReasonCode, response: Response) -> Self {
        Self {
            response,
            activity: IngestActivity::Rejected(code),
            source: None,
        }
    }

    pub(crate) fn with_source(mut self, source: Option<String>) -> Self {
        self.source = source;
        self
    }
}

fn refusal_with_activity(
    state: &IngestState,
    cid: &str,
    code: ReasonCode,
    status: StatusCode,
    detail: impl Into<String>,
) -> Response {
    finish_ingest_completion(
        state,
        cid,
        IngestCompletion::rejected(code, refusal(code, status, detail)),
    )
}

pub(crate) fn finish_ingest_completion(
    state: &IngestState,
    cid: &str,
    completion: IngestCompletion,
) -> Response {
    let IngestCompletion {
        response,
        activity,
        source,
    } = completion;
    record_ingest_activity(state, cid, activity, source.as_deref());
    response
}

fn record_ingest_activity(
    state: &IngestState,
    cid: &str,
    activity: IngestActivity,
    source: Option<&str>,
) {
    let now_ms = (state.now_ms)();
    let timestamp = activity_timestamp(now_ms);
    let mut ledger = AuthorizationLedger::new(&state.journal_root);
    let (operation, result) = match activity {
        IngestActivity::Accepted(segment) => (
            "ingest_success",
            ledger.record_accepted_ingest(cid, &timestamp, segment, source),
        ),
        IngestActivity::Rejected(code) => {
            // A rejection previously landed only in the per-client ledger (devices.json),
            // never in the log stream — a rejected segment upload was invisible to anyone
            // reading convey.log, indistinguishable from an upload that was never attempted
            // at all. Every rejection now gets a visible line regardless of ledger outcome.
            log::warn!("ingest_rejection reason={} cid={cid}", code.as_str());
            (
                "ingest_rejection",
                ledger.record_ingest_rejection(cid, &timestamp, code.as_str(), source),
            )
        }
    };
    match result {
        // The device is still paired and its streak is written: say what the
        // record now holds, so a missed line is repaired by the next upload.
        Ok(true) => {
            if let Some(line) =
                crate::rejection_notice::announcement(&state.journal_root, cid, now_ms)
            {
                state.notifier.owner_notice(&line);
            }
        }
        Ok(false) => {}
        Err(_) => log::warn!("client_activity_write_failed operation={operation}"),
    }
}

pub(crate) fn activity_timestamp(now_ms: i64) -> String {
    let timestamp = OffsetDateTime::from_unix_timestamp_nanos(i128::from(now_ms) * 1_000_000)
        .unwrap_or(OffsetDateTime::UNIX_EPOCH);
    timestamp
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
    #[cfg(feature = "full-tests")]
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex, Once};
    #[cfg(feature = "full-tests")]
    use std::thread;
    #[cfg(feature = "full-tests")]
    use std::time::Duration;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use serde_json::{Map, Value, json};
    use sha2::Digest;
    #[cfg(feature = "full-tests")]
    use solstone_core_callosum::{CallosumSocketConnection, CallosumSocketServer};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
    use solstone_core_convey_http::serve::{mux_builder, serve_connection};
    use tempfile::TempDir;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tower::ServiceExt;

    #[cfg(feature = "full-tests")]
    use super::api_router;
    use super::{
        ApplyPhase, Envelope, IngestState, MAX_FILES, MAX_PART_BYTES, MAX_PARTS,
        TestIngestNotifier, api_router_with, api_router_with_notifier, clear_before_apply_hook,
        resolve_and_apply, router, set_before_apply_hook, wall_clock_ms, write_envelope,
    };
    use crate::model::IncomingFile;
    #[cfg(feature = "full-tests")]
    use solstone_core_journal_io::hold_daily_location_admission;
    use solstone_core_segment::{SegmentError, hold_source_mutation};
    use solstone_core_sol_link::ledger::{
        AuthorizationLedger, ClientEntry, ClientRole, DeviceActivityRead, SourceRecord,
        read_device_activity,
    };

    const CID_A: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const CID_B: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    struct SpyNotifier {
        calls: AtomicUsize,
        fail_next: AtomicBool,
        notices: Mutex<Vec<SpyNotice>>,
        metas: Mutex<Vec<Map<String, Value>>>,
    }

    #[derive(Debug, Eq, PartialEq)]
    struct SpyNotice {
        files: Vec<String>,
        cid: String,
        source: String,
    }

    impl SpyNotifier {
        fn succeeding() -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                fail_next: AtomicBool::new(false),
                notices: Mutex::new(Vec::new()),
                metas: Mutex::new(Vec::new()),
            })
        }

        fn fail_next() -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                fail_next: AtomicBool::new(true),
                notices: Mutex::new(Vec::new()),
                metas: Mutex::new(Vec::new()),
            })
        }
    }

    impl solstone_core_ingest_resolve::IngestNotifier for SpyNotifier {
        fn notify(
            &self,
            notice: &solstone_core_ingest_resolve::IngestNotice<'_>,
        ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.notices.lock().unwrap().push(SpyNotice {
                files: notice.files.to_vec(),
                cid: notice.cid.to_owned(),
                source: notice.source.to_owned(),
            });
            self.metas.lock().unwrap().push(notice.meta.clone());
            if self.fail_next.swap(false, Ordering::SeqCst) {
                Err(Box::new(std::io::Error::other("bus unavailable")))
            } else {
                Ok(())
            }
        }
    }

    struct CapturedLogger {
        messages: Mutex<Vec<String>>,
    }

    impl log::Log for CapturedLogger {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() == log::Level::Warn
        }

        fn log(&self, record: &log::Record<'_>) {
            if self.enabled(record.metadata()) {
                self.messages
                    .lock()
                    .unwrap()
                    .push(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    static ACTIVITY_LOGGER: CapturedLogger = CapturedLogger {
        messages: Mutex::new(Vec::new()),
    };
    static ACTIVITY_LOGGER_INIT: Once = Once::new();

    fn root() -> tempfile::TempDir {
        let directory = tempfile::TempDir::new().unwrap();
        seed_authorized_client(directory.path(), CID_A);
        seed_authorized_client(directory.path(), CID_B);
        directory
    }

    fn seed_authorized_client(root: &Path, cid: &str) {
        AuthorizationLedger::new(root)
            .add(ClientEntry::new(
                cid,
                "Test device",
                "2026-01-01T00:00:00Z",
                "test-instance",
                ClientRole::Roleless,
            ))
            .unwrap();
    }

    fn seed_authorized_client_with_label(root: &Path, cid: &str, label: &str) {
        let mut entry = ClientEntry::new(
            cid,
            "Test device",
            "2026-01-01T00:00:00Z",
            "test-instance",
            ClientRole::Roleless,
        );
        entry.client_label = label.to_owned();
        AuthorizationLedger::new(root).add(entry).unwrap();
    }

    fn activity_for(root: &Path, cid: &str) -> solstone_core_sol_link::ledger::ClientActivity {
        let DeviceActivityRead::Present(activity) =
            read_device_activity(&root.join("link/devices.json"))
        else {
            panic!("expected device activity for {cid}");
        };
        activity.get(cid).cloned().expect("activity for client")
    }

    /// Held for the whole of a test that clears and reads the process-wide
    /// activity capture, so another such test cannot clear it partway through.
    static ACTIVITY_LOG_CAPTURE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    fn clear_activity_logs() {
        ACTIVITY_LOGGER_INIT.call_once(|| {
            log::set_logger(&ACTIVITY_LOGGER).expect("install test logger");
            log::set_max_level(log::LevelFilter::Warn);
        });
        ACTIVITY_LOGGER.messages.lock().unwrap().clear();
    }

    mod glow_tests {
        include!("glow_tests.rs");
    }

    fn basis(cid: &str) -> AccessBasis {
        AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid).unwrap(),
            leaf_spki: vec![0x30, 0x00],
        }
    }

    fn multipart_parts(parts: &[(&str, Option<&str>, &[u8], usize)]) -> (String, Vec<u8>) {
        let boundary = "ingest-boundary";
        let mut body = Vec::new();
        for (name, filename, bytes, extra_headers) in parts {
            body.extend_from_slice(
                format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"")
                    .as_bytes(),
            );
            if let Some(filename) = filename {
                body.extend_from_slice(format!("; filename=\"{filename}\"").as_bytes());
            }
            body.extend_from_slice(b"\r\n");
            for index in 0..*extra_headers {
                body.extend_from_slice(format!("X-Test-{index}: value\r\n").as_bytes());
            }
            body.extend_from_slice(b"\r\n");
            body.extend_from_slice(bytes);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        (format!("multipart/form-data; boundary={boundary}"), body)
    }

    fn multipart(envelope: Value, name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
        let envelope = envelope.to_string();
        multipart_parts(&[
            ("envelope", None, envelope.as_bytes(), 0),
            ("files", Some(name), bytes, 1),
        ])
    }

    #[allow(clippy::too_many_arguments)]
    async fn call(
        app: &axum::Router,
        method: &str,
        uri: &str,
        content_type: Option<String>,
        body: Vec<u8>,
        basis: AccessBasis,
        version: Option<&str>,
        extra_headers: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::from(body))
            .unwrap();
        if let Some(content_type) = content_type {
            request
                .headers_mut()
                .insert(header::CONTENT_TYPE, content_type.parse().unwrap());
        }
        if let Some(version) = version {
            request
                .headers_mut()
                .insert("X-Solstone-Protocol-Version", version.parse().unwrap());
        }
        for (name, value) in extra_headers {
            request.headers_mut().insert(
                name.parse::<header::HeaderName>().unwrap(),
                value.parse().unwrap(),
            );
        }
        request.extensions_mut().insert(basis);
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    async fn call_upload(
        app: &axum::Router,
        envelope: Value,
        name: &str,
        bytes: &[u8],
    ) -> (StatusCode, Value) {
        call_upload_as(app, CID_A, envelope, name, bytes).await
    }

    async fn call_upload_as(
        app: &axum::Router,
        cid: &str,
        envelope: Value,
        name: &str,
        bytes: &[u8],
    ) -> (StatusCode, Value) {
        let (content_type, body) = multipart(envelope, name, bytes);
        call(
            app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(cid),
            Some("3"),
            &[],
        )
        .await
    }

    fn envelope(day: &str, segment: &str, files: Value) -> Value {
        json!({"day": day, "segment": segment, "files": files})
    }

    fn direct_state(root: &Path) -> IngestState {
        IngestState {
            journal_root: root.to_path_buf(),
            notifier: Arc::new(TestIngestNotifier),
            now_ms: Arc::new(|| 0),
            pdf_reader: Arc::new(crate::folder::SystemFolderPdfReader),
            photo_receipts: solstone_core_photos_library::default_photo_receipt_store(root),
        }
    }

    fn direct_envelope(source: &str, submitted: &str) -> Envelope {
        Envelope {
            day: "20260804".to_owned(),
            segment: "120000_1".to_owned(),
            source: source.to_owned(),
            meta: Map::new(),
            files: vec![IncomingFile {
                submitted: submitted.to_owned(),
                bytes: b"upload".to_vec(),
                descriptor_extra: Map::new(),
            }],
            note_changes: None,
            screenshot: None,
            folder: None,
            photo: None,
            calendar: None,
        }
    }

    fn stream_record_count(root: &Path) -> usize {
        fs::read_dir(root.join("streams"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.ends_with(".json"))
            })
            .count()
    }

    fn stream_record(root: &Path, name: &str) -> Value {
        serde_json::from_str(
            &fs::read_to_string(root.join("streams").join(format!("{name}.json"))).unwrap(),
        )
        .unwrap()
    }

    fn stream_marker_path(root: &Path, day: &str) -> std::path::PathBuf {
        root.join("chronicle")
            .join(day)
            .join("health/stream.updated")
    }

    fn stream_marker_generation(root: &Path, day: &str) -> u64 {
        serde_json::from_slice::<Value>(&fs::read(stream_marker_path(root, day)).unwrap()).unwrap()
            ["generation"]
            .as_u64()
            .expect("stream marker generation")
    }

    #[cfg(feature = "full-tests")]
    async fn wait_for_callosum_client(server: &CallosumSocketServer) {
        for _ in 0..50 {
            if server.client_count() >= 1 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("callosum peer did not connect");
    }

    #[cfg(feature = "full-tests")]
    async fn next_observing(
        peer: &mut CallosumSocketConnection,
    ) -> solstone_core_callosum::CallosumEnvelope {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let message = peer.next_message().await.expect("callosum peer");
                if message.tract == "observe" && message.event == "observing" {
                    break message;
                }
            }
        })
        .await
        .expect("observe.observing event")
    }

    fn frozen_clock(start: i64) -> (Arc<AtomicI64>, Arc<dyn Fn() -> i64 + Send + Sync>) {
        let now = Arc::new(AtomicI64::new(start));
        let clock_now = now.clone();
        (now, Arc::new(move || clock_now.load(Ordering::SeqCst)))
    }

    async fn call_upload_files(
        app: &axum::Router,
        envelope: Value,
        files: &[(&str, &[u8])],
    ) -> (StatusCode, Value) {
        let envelope = envelope.to_string();
        let mut parts: Vec<(&str, Option<&str>, &[u8], usize)> =
            vec![("envelope", None, envelope.as_bytes(), 0)];
        parts.extend(
            files
                .iter()
                .map(|(name, bytes)| ("files", Some(*name), *bytes, 1)),
        );
        let (content_type, body) = multipart_parts(&parts);
        call(
            app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await
    }

    async fn call_segments(app: &axum::Router, source: &str) -> (StatusCode, Value) {
        let uri = if source.is_empty() {
            "/app/devices/ingest/segments/20260804".to_owned()
        } else {
            format!("/app/devices/ingest/segments/20260804?source={source}")
        };
        call(
            app,
            "GET",
            &uri,
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await
    }

    #[test]
    fn resolve_and_apply_reenters_once_after_stale_drift() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let state = IngestState {
            journal_root: root.clone(),
            notifier: SpyNotifier::succeeding(),
            now_ms: wall_clock_ms(),
            pdf_reader: Arc::new(crate::folder::SystemFolderPdfReader),
            photo_receipts: solstone_core_photos_library::default_photo_receipt_store(&root),
        };
        let files = [solstone_core_ingest_resolve::IngestFile {
            name: solstone_core_segment::ContentName::new("audio.flac").unwrap(),
            bytes: b"upload",
        }];
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_for_hook = attempts.clone();
        set_before_apply_hook(move |plan| {
            if attempts_for_hook.fetch_add(1, Ordering::SeqCst) == 0 {
                fs::create_dir_all(plan.segment.path()).unwrap();
                fs::write(plan.segment.path().join("audio.flac"), b"racer").unwrap();
            }
        });

        let result = resolve_and_apply(&state, "20260804", "device", "120000_1", &files, true);
        clear_before_apply_hook();
        let ApplyPhase::Applied(result) = result.expect("one fresh re-resolution must succeed")
        else {
            panic!("expected applied result after re-resolution");
        };
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert_eq!(
            result.status,
            solstone_core_ingest_resolve::PlanStatus::Collision
        );
        assert_eq!(result.landed_segment, "120000_2");
        assert_eq!(
            fs::read(root.join("chronicle/20260804/device/120000_1/audio.flac")).unwrap(),
            b"racer"
        );
        assert_eq!(
            fs::read(root.join("chronicle/20260804/device/120000_2/audio.flac")).unwrap(),
            b"upload"
        );
    }

    #[test]
    fn resolve_and_apply_does_not_retry_a_second_stale_plan() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let state = IngestState {
            journal_root: root.clone(),
            notifier: SpyNotifier::succeeding(),
            now_ms: wall_clock_ms(),
            pdf_reader: Arc::new(crate::folder::SystemFolderPdfReader),
            photo_receipts: solstone_core_photos_library::default_photo_receipt_store(&root),
        };
        let files = [solstone_core_ingest_resolve::IngestFile {
            name: solstone_core_segment::ContentName::new("audio.flac").unwrap(),
            bytes: b"upload",
        }];
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_for_hook = attempts.clone();
        set_before_apply_hook(move |plan| {
            attempts_for_hook.fetch_add(1, Ordering::SeqCst);
            fs::create_dir_all(plan.segment.path()).unwrap();
            fs::write(plan.segment.path().join("audio.flac"), b"racer").unwrap();
        });

        assert!(resolve_and_apply(&state, "20260804", "device", "120000_1", &files, true).is_err());
        clear_before_apply_hook();
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert!(
            !root
                .join("chronicle/20260804/device/120000_3/audio.flac")
                .exists()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn source_writes_serialize_before_the_second_stream_bind() {
        for source in ["location", "audio", ""] {
            let directory = root();
            let journal = directory.path().to_path_buf();
            let state = direct_state(&journal);
            let (first_at_apply_sender, first_at_apply) = mpsc::channel();
            let (release_first_sender, release_first) = mpsc::channel();
            let first_state = state.clone();
            let first = thread::spawn(move || {
                set_before_apply_hook(move |_| {
                    first_at_apply_sender.send(()).unwrap();
                    release_first.recv().unwrap();
                });
                write_envelope(&first_state, CID_A, direct_envelope(source, "first.json")).status()
            });
            first_at_apply
                .recv_timeout(Duration::from_secs(1))
                .expect("first source ingest reached apply while holding its source lock");

            let (second_started_sender, second_started) = mpsc::channel();
            let (second_at_apply_sender, second_at_apply) = mpsc::channel();
            let second_state = state.clone();
            let second = thread::spawn(move || {
                set_before_apply_hook(move |_| second_at_apply_sender.send(()).unwrap());
                second_started_sender.send(()).unwrap();
                write_envelope(&second_state, CID_B, direct_envelope(source, "second.json"))
                    .status()
            });
            second_started
                .recv_timeout(Duration::from_secs(1))
                .expect("second source ingest started");

            assert!(matches!(
                second_at_apply.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ));
            assert_eq!(
                stream_record_count(&journal),
                1,
                "the second ingest must not bind a stream while the first holds the source lock"
            );

            release_first_sender.send(()).unwrap();
            assert_eq!(first.join().unwrap(), StatusCode::OK);
            second_at_apply
                .recv_timeout(Duration::from_secs(1))
                .expect("second source ingest reaches apply after the first releases the lock");
            assert_eq!(second.join().unwrap(), StatusCode::OK);
        }
    }

    #[test]
    fn non_location_write_bypasses_a_held_location_lock() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        let _location_lock = hold_source_mutation(&journal, "location").unwrap();

        let response = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio.flac"),
        );

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(stream_record_count(&journal), 1);
    }

    #[test]
    fn pending_restore_refuses_a_write_and_clearing_it_writes_again() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        let source =
            solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
                repository: "repo".into(),
                backend: "s3".into(),
            };
        let snapshot = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let absent = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio-a.flac"),
        );
        assert_eq!(absent.status(), StatusCode::OK);
        assert!(chronicle_has(&journal, "audio-a.flac"));

        #[cfg(unix)]
        let record =
            solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
                &journal, &source, snapshot, "/journal",
            )
            .expect("obligation");
        #[cfg(windows)]
        {
            // Seed reader state independently of the Unix mobile writer.
            use solstone_core_journal_io::whole_journal_restore::{
                WholeJournalRestore, WholeJournalRestoreReadiness, read_whole_journal_restore,
            };
            let bound = solstone_core_journal_io::JournalRoot::open(&journal).unwrap();
            let record = WholeJournalRestore {
                settings_lineage: Vec::new(),
                v: 1,
                attempt: 1,
                root: bound.canonical_path().to_string_lossy().into_owned(),
                root_identity: bound.identity().observation_id(),
                source,
                snapshot_id: snapshot.into(),
                subtree: "/journal".into(),
            };
            std::fs::create_dir_all(journal.join("health")).unwrap();
            std::fs::write(
                journal.join("health").join("whole-journal-restore.json"),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
            assert!(matches!(
                read_whole_journal_restore(&journal),
                WholeJournalRestoreReadiness::Pending(_)
            ));
        }
        let pending = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio-b.flac"),
        );
        assert_eq!(pending.status(), StatusCode::CONFLICT);
        assert!(!chronicle_has(&journal, "audio-b.flac"));

        #[cfg(unix)]
        solstone_core_journal_io::whole_journal_restore::clear_whole_journal_restore(
            &journal, &record,
        )
        .expect("clear");
        #[cfg(windows)]
        std::fs::remove_file(journal.join("health").join("whole-journal-restore.json")).unwrap();
        let resumed = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio-c.flac"),
        );
        assert_eq!(resumed.status(), StatusCode::OK);
        assert!(chronicle_has(&journal, "audio-c.flac"));
    }

    fn chronicle_has(root: &Path, name: &str) -> bool {
        fn walk(dir: &Path, name: &str) -> bool {
            let Ok(entries) = fs::read_dir(dir) else {
                return false;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if walk(&path, name) {
                        return true;
                    }
                } else if path.file_name().and_then(|item| item.to_str()) == Some(name) {
                    return true;
                }
            }
            false
        }
        walk(&root.join("chronicle"), name)
    }

    #[cfg(feature = "full-tests")]
    fn chronicle_named(root: &Path, name: &str) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        fn walk(dir: &Path, name: &str, found: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, name, found);
                } else if path.file_name().and_then(|item| item.to_str()) == Some(name) {
                    found.push(path);
                }
            }
        }
        walk(&root.join("chronicle"), name, &mut found);
        found
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn location_upload_waits_for_the_admission_guard_and_other_sources_do_not() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        let guard = hold_daily_location_admission(&journal).unwrap();
        let (started_sender, started) = mpsc::channel();
        let (done_sender, done) = mpsc::channel();
        let location_state = direct_state(&journal);
        let location = thread::spawn(move || {
            started_sender.send(()).unwrap();
            let status = write_envelope(
                &location_state,
                CID_A,
                direct_envelope("location", "location.jsonl"),
            )
            .status();
            done_sender.send(()).unwrap();
            status
        });
        started
            .recv_timeout(Duration::from_secs(2))
            .expect("location upload started");
        assert!(matches!(
            done.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        let audio = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio.flac"),
        );
        assert_eq!(audio.status(), StatusCode::OK);
        assert!(!chronicle_named(&journal, "audio.flac").is_empty());
        assert!(
            chronicle_named(&journal, "location.jsonl").is_empty(),
            "location bytes landed while the admission guard was held"
        );
        drop(guard);
        assert_eq!(location.join().unwrap(), StatusCode::OK);
        assert_eq!(chronicle_named(&journal, "location.jsonl").len(), 1);
    }

    #[tokio::test]
    async fn accepted_ingest_records_the_landed_segment_and_clears_rejection() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        AuthorizationLedger::new(&journal)
            .record_ingest_rejection(CID_A, "2026-01-02T00:00:00Z", "event_append_failed", None)
            .unwrap();
        let (_now, clock) = frozen_clock(1_700_000_000_000);
        let app = api_router_with(&journal, Arc::new(TestIngestNotifier), clock);
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": "audio",
            "files": [{"submitted": "audio.flac"}],
        });

        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;

        assert_eq!(status, StatusCode::OK);
        let activity = activity_for(&journal, CID_A);
        assert!(activity.last_accepted_ingest_at.is_some());
        assert_eq!(
            activity.last_accepted_segment.as_ref().unwrap().day,
            "20260804"
        );
        assert_eq!(
            activity.last_accepted_segment.as_ref().unwrap().name,
            body["segment"].as_str().unwrap()
        );
        assert_eq!(activity.ingest_rejection, None);
        match activity.sources.get("audio") {
            Some(SourceRecord::Valid(source)) => {
                assert_eq!(
                    source.last_accepted_ingest_at,
                    activity.last_accepted_ingest_at
                );
                assert_eq!(source.last_accepted_segment, activity.last_accepted_segment);
                assert_eq!(source.ingest_rejection, None);
            }
            other => panic!("audio source recorded, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn sourced_accept_and_rejection_record_independent_source_activity() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        let (_now, clock) = frozen_clock(1_700_000_000_000);
        let app = api_router_with(&journal, Arc::new(TestIngestNotifier), clock);
        let audio = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": "audio",
            "files": [{"submitted": "audio.flac"}],
        });
        let (status, _) = call_upload(&app, audio, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);

        fs::remove_dir_all(journal.join("streams")).unwrap();
        fs::write(journal.join("streams"), b"not a directory").unwrap();
        let location = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": "location",
            "files": [{"submitted": "location.json"}],
        });
        let (status, body) = call_upload(&app, location, "location.json", b"location").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["reason_code"], "location_lock_unavailable");

        let activity = activity_for(&journal, CID_A);
        match activity.sources.get("audio") {
            Some(SourceRecord::Valid(source)) => {
                assert!(source.last_accepted_ingest_at.is_some());
                assert_eq!(source.ingest_rejection, None);
            }
            other => panic!("audio source accepted, got {other:?}"),
        }
        match activity.sources.get("location") {
            Some(SourceRecord::Valid(source)) => {
                assert_eq!(
                    source.ingest_rejection.as_ref().unwrap().reason_code,
                    "location_lock_unavailable"
                );
                assert_eq!(source.last_accepted_ingest_at, None);
            }
            other => panic!("location source rejected, got {other:?}"),
        }
        assert_eq!(
            activity.ingest_rejection.as_ref().unwrap().reason_code,
            "location_lock_unavailable"
        );
    }

    #[tokio::test]
    async fn protocol_refusal_records_the_existing_reason_code() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        let app = router(&journal);

        let (status, body) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            None,
            Vec::new(),
            basis(CID_A),
            None,
            &[],
        )
        .await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "protocol_version_required");
        let activity = activity_for(&journal, CID_A);
        assert_eq!(
            activity.ingest_rejection.as_ref().unwrap().reason_code,
            "protocol_version_required"
        );
        assert!(
            activity.sources.is_empty(),
            "pre-parse refusal must not invent a source key"
        );
    }

    #[tokio::test]
    async fn rejection_for_an_unpaired_cid_leaves_the_refusal_unchanged() {
        let directory = tempfile::TempDir::new().unwrap();
        let journal = directory.path().to_path_buf();
        let app = router(&journal);

        let (status, body) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            None,
            Vec::new(),
            basis(CID_A),
            None,
            &[],
        )
        .await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "protocol_version_required");
        assert!(!journal.join("link/devices.json").exists());
    }

    #[test]
    fn activity_write_failure_keeps_the_accepted_ingest_outcome() {
        let _capture = ACTIVITY_LOG_CAPTURE.blocking_lock();
        let directory = root();
        let journal = directory.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        fs::create_dir(journal.join("link/devices.json")).unwrap();
        clear_activity_logs();

        let response = write_envelope(
            &direct_state(&journal),
            CID_A,
            direct_envelope("audio", "audio.flac"),
        );

        assert_eq!(response.status(), StatusCode::OK);
        assert!(journal.join("chronicle").exists());
        assert!(
            ACTIVITY_LOGGER
                .messages
                .lock()
                .unwrap()
                .iter()
                .any(|message| message == "client_activity_write_failed operation=ingest_success")
        );
    }

    #[tokio::test]
    async fn location_lock_failure_is_retryable_before_any_durable_ingest_mutation() {
        let directory = root();
        let journal = directory.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        fs::write(journal.join("streams"), b"not a directory").unwrap();
        let app = router(&journal);
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": "location",
            "files": [{"submitted": "location.json"}],
        });

        let (status, body) = call_upload(&app, request, "location.json", b"location").await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["status"], "retryable");
        assert_eq!(body["reason_code"], "location_lock_unavailable");
        assert!(!journal.join("streams/device.json").exists());
        assert!(!journal.join("chronicle").exists());
        assert_eq!(
            activity_for(&journal, CID_A)
                .ingest_rejection
                .as_ref()
                .unwrap()
                .reason_code,
            "location_lock_unavailable"
        );
    }

    #[tokio::test]
    async fn identity_is_from_access_basis_not_envelope_meta() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let envelope = json!({"day":"20260804","segment":"120000_1","meta":{"did":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},"files":[{"submitted":"audio.flac","forward":"kept"}]});
        let app = router(&root);
        let (status, body) = call_upload(&app, envelope, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        let event: Value = serde_json::from_str(&events).unwrap();
        assert_eq!(event["cid"], CID_A);
        assert_eq!(event["meta"]["did"], CID_B);
    }

    #[tokio::test]
    async fn duplicate_records_event_without_second_stream_advance() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let envelope = json!({"day":"20260804","segment":"120000_1","meta":{"unknown":true},"files":[{"submitted":"audio.flac","extension":{"a":1}}]});
        let app = router(&root);
        assert_eq!(
            call_upload(&app, envelope.clone(), "audio.flac", b"sound")
                .await
                .1["status"],
            "ok"
        );
        let (_, body) = call_upload(&app, envelope, "audio.flac", b"sound").await;
        assert_eq!(body["status"], "duplicate");
        assert_eq!(body["meta"]["unknown"], true);
        assert_eq!(body["file_descriptors"][0]["extension"], json!({"a": 1}));
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        assert_eq!(events.lines().count(), 2);
        let last: Value = serde_json::from_str(events.lines().last().unwrap()).unwrap();
        assert_eq!(last["meta"]["unknown"], true);
        assert_eq!(last["files"][0]["extension"], json!({"a": 1}));
        assert_eq!(
            last["files"][0]["sha256"],
            format!("{:x}", sha2::Sha256::digest(b"sound"))
        );
        assert_eq!(last["files"][0]["disposition"], "already_held");
        let stream_record: Value =
            serde_json::from_str(&fs::read_to_string(root.join("streams/device.json")).unwrap())
                .unwrap();
        assert_eq!(
            stream_record["seq"], 1,
            "a byte-identical duplicate upload must not advance the stream chain a second time"
        );
        let (_, segments) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(segments["total"], 1);
        assert_eq!(segments["items"][0]["key"], "120000_1");
        assert_eq!(
            segments["items"][0]["files"][0]["sha256"],
            format!("{:x}", sha2::Sha256::digest(b"sound"))
        );
        assert_eq!(segments["items"][0]["files"][0]["status"], "present");
    }

    #[tokio::test]
    async fn screen_only_upload_preserves_audio_capture_evidence_and_acknowledges() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let meta: Value = serde_json::from_str(include_str!(
            "../../solstone-core-transcripts-web/tests/fixtures/audio-capture-v1.example.json"
        ))
        .unwrap();
        let request = json!({"day": "20260804", "segment": "120000_1", "meta": meta,
            "files": [{"submitted": "screen.mp4"}]});
        let app = router(&root);
        let (status, body) = call_upload(&app, request.clone(), "screen.mp4", b"video").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(body["meta"], request["meta"]);
        let segment = root.join("chronicle/20260804/device/120000_1");
        let report = solstone_core_callosum::read_device_ingest_events(&segment).unwrap();
        assert_eq!(
            report.records[0].meta["audio_capture"],
            request["meta"]["audio_capture"]
        );
        assert_eq!(report.records[0].files.len(), 1);
        let mut duplicate = request;
        duplicate["meta"] = json!({});
        let (status, body) = call_upload(&app, duplicate, "screen.mp4", b"video").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        let report = solstone_core_callosum::read_device_ingest_events(&segment).unwrap();
        assert_eq!(report.records[0].meta["audio_capture"]["state"], "partial");
        assert_eq!(report.records.len(), 2);
    }

    #[tokio::test]
    async fn audio_capture_duplicate_evidence_survives_real_ingest_and_reopened_projection() {
        for mode in ["partial", "healthy", "zero", "legacy"] {
            let dir = root();
            let root = dir.path().to_path_buf();
            let frames = if mode == "zero" { 0 } else { 960 };
            let source = json!({"source_id":"system", "kind":"system", "expected":true,
                "started":true, "state":"finished", "received_frames":frames,
                "accepted_frames":frames, "dropped_frames":0, "writer_status":"completed",
                "failures":[], "statistics_available":true, "statistics_complete":true,
                "generated_frames":0, "gap_count":0, "timeline_origin_seconds":0.0});
            let mut first = json!({"audio_capture":{"version":1,"timeline_version":1,
                "state":"finished","sources":[source],"remix":[]}});
            if mode == "partial" {
                first["audio_capture"]["state"] = json!("partial");
                let source = &mut first["audio_capture"]["sources"][0];
                source["state"] = json!("partial");
                source["statistics_complete"] = json!(false);
                source["generated_frames"] = json!(1200);
                source["gap_count"] = json!(1);
                source["failures"] =
                    json!([{"stage":"append","domain":"fixture","code":7,"count":1}]);
            } else if mode == "legacy" {
                first = json!({});
            }
            let mut later = first.clone();
            later["resend_note"] = json!("enriched metadata");
            if mode == "partial" {
                later["audio_capture"]["state"] = json!("finished");
                let source = &mut later["audio_capture"]["sources"][0];
                source["received_frames"] = json!(1920);
                source["accepted_frames"] = json!(1920);
                source["statistics_complete"] = json!(true);
                source["state"] = json!("finished");
                source["failures"] = json!([]);
                later["audio_capture"]["remix"] =
                    json!([{"source_id":"system","state":"complete","frames_copied":3120}]);
            }
            let app = router(&root);
            for (meta, expected) in [(first.clone(), "ok"), (later.clone(), "duplicate")] {
                let request = json!({"day":"20260804","segment":"120000_1", "meta":meta,
                    "files":[{"submitted":"screen.mp4"}]});
                let (status, response) = call_upload(&app, request, "screen.mp4", b"video").await;
                assert_eq!(status, StatusCode::OK, "{mode}: {response}");
                assert_eq!(response["status"], expected, "{mode}: {response}");
            }
            drop(app);
            let segment = root.join("chronicle/20260804/device/120000_1");
            let report = solstone_core_callosum::read_device_ingest_events(&segment).unwrap();
            assert_eq!(report.records.len(), 2, "{mode}");
            assert_eq!(&report.records[0].meta, first.as_object().unwrap());
            assert_eq!(&report.records[1].meta, later.as_object().unwrap());
            let stream: Value =
                serde_json::from_slice(&fs::read(root.join("streams/device.json")).unwrap())
                    .unwrap();
            assert_eq!(
                stream["seq"], 1,
                "duplicate metadata does not advance the stream"
            );
            for _ in 0..2 {
                let reopened = solstone_core_transcripts_web::router(
                    root.clone(),
                    solstone_core_transcripts_web::Clock::system(),
                    || axum::response::Response::new(Body::empty()),
                );
                let response = reopened
                    .oneshot(
                        Request::builder()
                            .uri("/app/transcripts/api/segment/20260804/device/120000_1")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::OK);
                let value: Value = serde_json::from_slice(
                    &to_bytes(response.into_body(), usize::MAX).await.unwrap(),
                )
                .unwrap();
                if mode == "legacy" {
                    assert!(value.get("audio_capture").is_none());
                    continue;
                }
                let capture = &value["audio_capture"];
                assert_eq!(
                    capture["state"],
                    if mode == "partial" {
                        "partial"
                    } else {
                        "finished"
                    },
                    "{mode}: {capture}"
                );
                let source = &capture["sources"][0];
                assert_eq!(source["statistics_available"], true);
                assert_eq!(source["statistics_complete"], true);
                assert_eq!(
                    source["accepted_frames"],
                    if mode == "partial" { 1920 } else { frames }
                );
                assert_eq!(source["timeline_origin_seconds"], 0.0);
                if mode == "partial" {
                    assert_eq!(source["generated_frames"], 1200);
                    assert_eq!(source["gap_count"], 1);
                    assert_eq!(source["failures"][0]["code"], 7);
                    assert_eq!(source["state"], "partial");
                    assert_eq!(capture["remix"][0]["state"], "complete");
                }
            }
        }
    }

    #[tokio::test]
    async fn a_resend_into_a_removed_segment_comes_back() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let removed =
            json!({"day":"20260804","segment":"120000_1","files":[{"submitted":"audio.flac"}]});
        assert_eq!(
            call_upload(&app, removed.clone(), "audio.flac", b"sound")
                .await
                .1["status"],
            "ok"
        );
        // What the owner's removal leaves behind: the segment holds only its tombstone.
        let segment = root.join("chronicle/20260804/device/120000_1");
        for entry in fs::read_dir(&segment).unwrap() {
            let entry = entry.unwrap();
            if entry.path().is_dir() {
                fs::remove_dir_all(entry.path()).unwrap();
            } else {
                fs::remove_file(entry.path()).unwrap();
            }
        }
        fs::write(segment.join("tombstone.json"), b"{}").unwrap();

        // The device sends it again: new data, and it comes back.
        let (status, body) = call_upload(&app, removed, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["status"], "ok");
        assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"sound");
        assert!(!segment.join("tombstone.json").exists());
    }

    #[tokio::test]
    async fn a_resend_into_a_segment_mid_removal_is_refused_as_removed() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let removing =
            json!({"day":"20260804","segment":"140000_1","files":[{"submitted":"audio.flac"}]});
        let kept =
            json!({"day":"20260804","segment":"150000_1","files":[{"submitted":"audio.flac"}]});
        assert_eq!(
            call_upload(&app, removing.clone(), "audio.flac", b"sound")
                .await
                .1["status"],
            "ok"
        );
        // What an owner's removal looks like while it runs: the segment has been
        // moved aside under its staged name and nothing sits at its own name.
        let parent = root.join("chronicle/20260804/device");
        fs::rename(parent.join("140000_1"), parent.join(".removing_140000_1")).unwrap();

        let (status, body) = call_upload(&app, removing, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "segment_removed");
        assert!(
            !parent.join("140000_1").exists(),
            "nothing is created where a removal is running"
        );

        let (status, body) = call_upload(&app, kept, "audio.flac", b"other").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn tombstone_presence_refuses_resend_across_all_tombstone_shapes() {
        let dir = TempDir::new().unwrap();
        seed_authorized_client(dir.path(), CID_A);
        seed_authorized_client(dir.path(), CID_B);
        let root = dir.path().to_path_buf();
        let app = router(&root);

        // W3C Ed25519 standard test vector for did:key
        let bodies: [&[u8]; 8] = [
            br#"{"reason":"owner_segment_delete","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
            br#"{"reason":"owner_segment_delete","cid":"did:key:z6MkhaXgBZDvotDkL5257faiztiGiC2QtKLGpbnnEGta2doK"}"#,
            br#"{"reason":"owner_segment_delete","cid":"unknown"}"#,
            br#"{"reason":"owner_segment_delete","cid":"owner"}"#,
            br#"{"reason":"owner_location_data_delete","cid":"unknown"}"#,
            br#"{"reason":"retention_policy","cid":"unknown"}"#,
            b"",
            b"not-json",
        ];

        for (idx, body_bytes) in bodies.iter().enumerate() {
            let seg_key = format!("120000_{}", idx + 1);
            let envelope =
                json!({"day":"20260804","segment":seg_key,"files":[{"submitted":"audio.flac"}]});
            let sound_bytes = format!("sound-{}", idx + 1).into_bytes();

            let (status, body) =
                call_upload(&app, envelope.clone(), "audio.flac", &sound_bytes).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok");

            let seg_dir = root.join("chronicle/20260804/device").join(&seg_key);
            let audio_path = seg_dir.join("audio.flac");
            let tombstone_path = seg_dir.join("tombstone.json");

            fs::write(&tombstone_path, body_bytes).unwrap();

            let snap_audio = fs::read(&audio_path).unwrap();
            let snap_tombstone = fs::read(&tombstone_path).unwrap();

            let (status, body) = call_upload(&app, envelope, "audio.flac", &sound_bytes).await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body["status"], "failed");
            assert_eq!(body["reason_code"], "segment_removed");

            assert_eq!(fs::read(&audio_path).unwrap(), snap_audio);
            assert_eq!(fs::read(&tombstone_path).unwrap(), snap_tombstone);
        }
    }

    #[tokio::test]
    async fn duplicate_upload_retains_media_without_tombstone() {
        let dir = TempDir::new().unwrap();
        seed_authorized_client(dir.path(), CID_A);
        seed_authorized_client(dir.path(), CID_B);
        let root = dir.path().to_path_buf();
        let app = router(&root);

        let envelope =
            json!({"day":"20260804","segment":"130000_1","files":[{"submitted":"audio.flac"}]});
        let (status, body) = call_upload(&app, envelope.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");

        let seg_dir = root.join("chronicle/20260804/device/130000_1");
        let audio_path = seg_dir.join("audio.flac");
        assert_eq!(fs::read(&audio_path).unwrap(), b"sound");

        let (status, body) = call_upload(&app, envelope, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert_ne!(body["status"], "collision");
        assert_eq!(body["existing_segment"], "130000_1");
        assert_eq!(body["file_descriptors"][0]["disposition"], "already_held");

        assert_eq!(fs::read(&audio_path).unwrap(), b"sound");
    }

    #[tokio::test]
    async fn a_repeated_duplicate_appends_no_further_receipt() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let envelope =
            json!({"day":"20260804","segment":"120000_1","files":[{"submitted":"audio.flac"}]});
        let app = router(&root);
        assert_eq!(
            call_upload(&app, envelope.clone(), "audio.flac", b"sound")
                .await
                .1["status"],
            "ok"
        );
        for _ in 0..3 {
            let (_, body) = call_upload(&app, envelope.clone(), "audio.flac", b"sound").await;
            assert_eq!(body["status"], "duplicate");
            assert_eq!(
                body["file_descriptors"][0]["sha256"],
                format!("{:x}", sha2::Sha256::digest(b"sound")),
                "every repeat still answers with the custody descriptor"
            );
            assert_eq!(body["file_descriptors"][0]["disposition"], "already_held");
        }
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        let outcomes = events
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap()["outcome"].clone())
            .collect::<Vec<_>>();
        assert_eq!(
            outcomes,
            vec![json!("accepted"), json!("duplicate")],
            "the first duplicate records once; identical repeats record nothing"
        );

        // A duplicate that differs from every receipt on the segment still records.
        let changed = json!({"day":"20260804","segment":"120000_1","meta":{"retry":1},"files":[{"submitted":"audio.flac"}]});
        assert_eq!(
            call_upload(&app, changed, "audio.flac", b"sound").await.1["status"],
            "duplicate"
        );
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        assert_eq!(events.lines().count(), 3);
    }

    #[tokio::test]
    async fn stream_advance_follows_segment_creation_not_plan_status() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let stream = root.join("streams/device.json");
        let state = || -> Value {
            serde_json::from_str(&fs::read_to_string(&stream).expect("stream record"))
                .expect("stream json")
        };

        // Ok mint advances.
        assert_eq!(
            call_upload(
                &app,
                envelope("20260804", "120000_61", json!([{"submitted":"audio.flac"}])),
                "audio.flac",
                b"first",
            )
            .await
            .1["status"],
            "ok"
        );
        assert_eq!(state()["seq"], 1);
        assert_eq!(state()["last_segment"], "120000_61");
        // Ok heal does not advance.
        assert_eq!(
            call_upload(
                &app,
                envelope("20260804", "120000_61", json!([{"submitted":"notes.json"}])),
                "notes.json",
                b"notes",
            )
            .await
            .1["status"],
            "ok"
        );
        assert_eq!(state()["seq"], 1);
        assert_eq!(state()["last_segment"], "120000_61");
        // Collision heal finds the existing 120000_61 candidate for requested
        // 120000_60, writes its new file there, and still does not advance.
        assert_eq!(
            call_upload(
                &app,
                envelope("20260804", "120000_60", json!([{"submitted":"other.json"}])),
                "other.json",
                b"other",
            )
            .await
            .1["status"],
            "collision"
        );
        assert_eq!(state()["seq"], 1);
        assert_eq!(state()["last_segment"], "120000_61");
        // Collision mint advances because it creates 120000_62 after the
        // content conflict at 120000_61.
        assert_eq!(
            call_upload(
                &app,
                envelope("20260804", "120000_61", json!([{"submitted":"audio.flac"}])),
                "audio.flac",
                b"second",
            )
            .await
            .1["status"],
            "collision"
        );
        assert_eq!(state()["seq"], 2);
        assert_eq!(state()["last_segment"], "120000_62");
        // Duplicate never advances.
        assert_eq!(
            call_upload(
                &app,
                envelope("20260804", "120000_61", json!([{"submitted":"audio.flac"}])),
                "audio.flac",
                b"first",
            )
            .await
            .1["status"],
            "duplicate"
        );
        assert_eq!(state()["seq"], 2);
        assert_eq!(state()["last_segment"], "120000_62");
    }

    #[tokio::test]
    async fn second_segment_pre_advance_failures_retry_even_after_newer_admission() {
        for fault in ["dirty", "receipt", "registry"] {
            for newer in [false, true] {
                let dir = root();
                let root = dir.path().to_path_buf();
                let spy = SpyNotifier::succeeding();
                let app = api_router_with_notifier(&root, spy.clone());
                let request = |key| envelope("20260804", key, json!([{"submitted":"audio.flac"}]));
                assert_eq!(
                    call_upload(&app, request("120000_1"), "audio.flac", b"first")
                        .await
                        .0,
                    StatusCode::OK
                );
                let health = stream_marker_path(&root, "20260804");
                let health_before = fs::read(&health).unwrap();
                let registry = root.join("streams/device.json");
                let registry_before = fs::read(&registry).unwrap();
                let hook_root = root.clone();
                set_before_apply_hook(move |plan| match fault {
                    "dirty" => {
                        fs::write(stream_marker_path(&hook_root, "20260804"), b"bad-json").unwrap()
                    }
                    "receipt" => {
                        fs::create_dir_all(plan.segment.path().join("events.jsonl")).unwrap()
                    }
                    "registry" => {
                        let path = hook_root.join("streams/device.json");
                        fs::remove_file(&path).unwrap();
                        fs::create_dir(&path).unwrap();
                    }
                    _ => unreachable!(),
                });
                let second = request("120001_1");
                let (status, body) =
                    call_upload(&app, second.clone(), "audio.flac", b"second").await;
                clear_before_apply_hook();
                assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{fault}");
                assert_eq!(
                    body["reason_code"],
                    match fault {
                        "dirty" => "stream_marker_bump_failed",
                        "receipt" => "event_append_failed",
                        _ => "stream_advance_failed",
                    }
                );
                let segment = root.join("chronicle/20260804/device/120001_1");
                let manifest = || -> Value {
                    serde_json::from_slice(&fs::read(segment.join("ingest.json")).unwrap()).unwrap()
                };
                assert_eq!(manifest()["stream_advance_pending"], true);
                assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"second");
                assert!(!segment.join("stream.json").exists());
                match fault {
                    "dirty" => fs::write(&health, &health_before).unwrap(),
                    "receipt" => fs::remove_dir(segment.join("events.jsonl")).unwrap(),
                    "registry" => {
                        fs::remove_dir(&registry).unwrap();
                        fs::write(&registry, &registry_before).unwrap();
                    }
                    _ => unreachable!(),
                }
                assert_eq!(stream_record(&root, "device")["seq"], 1);
                if newer {
                    assert_eq!(
                        call_upload(&app, request("120002_1"), "audio.flac", b"newer")
                            .await
                            .0,
                        StatusCode::OK
                    );
                }
                let app = api_router_with_notifier(&root, spy.clone());
                let (status, body) =
                    call_upload(&app, second.clone(), "audio.flac", b"second").await;
                assert_eq!(status, StatusCode::OK, "{fault}, newer={newer}: {body}");
                assert_eq!(body["status"], "duplicate");
                let sequence = if newer { 3 } else { 2 };
                assert_eq!(stream_record(&root, "device")["seq"], sequence);
                let marker: Value =
                    serde_json::from_slice(&fs::read(segment.join("stream.json")).unwrap())
                        .unwrap();
                assert_eq!(marker["seq"], sequence);
                assert_eq!(
                    marker["prev_segment"],
                    if newer {
                        Value::Null
                    } else {
                        Value::String("120000_1".to_owned())
                    }
                );
                if newer {
                    let prior_marker: Value = serde_json::from_slice(
                        &fs::read(root.join("chronicle/20260804/device/120002_1/stream.json"))
                            .unwrap(),
                    )
                    .unwrap();
                    assert_eq!(prior_marker["seq"], 2);
                    assert_eq!(prior_marker["prev_segment"], "120000_1");
                }
                assert_eq!(manifest()["stream_advance_pending"], false);
                assert_eq!(
                    call_upload(&app, second, "audio.flac", b"second").await.0,
                    StatusCode::OK
                );
                assert_eq!(stream_record(&root, "device")["seq"], sequence);
                assert_eq!(spy.calls.load(Ordering::SeqCst), if newer { 3 } else { 2 });
            }
        }
    }

    #[tokio::test]
    async fn older_unmarked_retry_refuses_without_appending_the_segment_again() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(root, spy.clone());
        let first = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let second = envelope("20260804", "120001_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, first.clone(), "audio.flac", b"first")
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(
            call_upload(&app, second, "audio.flac", b"second").await.0,
            StatusCode::OK
        );
        let marker = root.join("chronicle/20260804/device/120000_1/stream.json");
        fs::remove_file(&marker).unwrap();
        let before = fs::read(root.join("streams/device.json")).unwrap();
        let (status, body) = call_upload(&app, first, "audio.flac", b"first").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "stream_advance_failed");
        assert_eq!(fs::read(root.join("streams/device.json")).unwrap(), before);
        assert!(!marker.exists());
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        assert_eq!(stream_marker_generation(root, "20260804"), 2);
    }

    #[tokio::test]
    async fn successful_notification_settles_identical_upload_across_router_restart() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"screen.jsonl"}]),
        );
        let app = api_router_with_notifier(root, spy.clone());
        assert_eq!(
            call_upload(&app, request.clone(), "screen.jsonl", b"screen")
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        let marker = stream_marker_generation(root, "20260804");
        // A restarted producer must remember successful delivery after the
        // consumer has finished and discarded its in-memory active segment.
        let app = api_router_with_notifier(root, spy.clone());
        for _ in 0..3 {
            let (status, body) =
                call_upload(&app, request.clone(), "screen.jsonl", b"screen").await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["status"], "duplicate");
        }
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_marker_generation(root, "20260804"), marker);
    }

    #[tokio::test]
    async fn held_upload_without_notification_receipt_is_announced_once() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"sound")
                .await
                .0,
            StatusCode::OK
        );
        let path = root.join("chronicle/20260804/device/120000_1/ingest.json");
        let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        manifest.as_object_mut().unwrap().remove("notified_files");
        fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let app = api_router_with_notifier(root, spy.clone());
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"sound")
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn subset_retry_does_not_acknowledge_another_pending_file() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::fail_next();
        let app = api_router_with_notifier(root, spy.clone());
        let both = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        assert_eq!(
            call_upload_files(
                &app,
                both.clone(),
                &[("audio.flac", b"sound"), ("notes.json", b"notes")]
            )
            .await
            .0,
            StatusCode::INTERNAL_SERVER_ERROR
        );
        let audio = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, audio, "audio.flac", b"sound").await.0,
            StatusCode::OK
        );
        let app = api_router_with_notifier(root, spy.clone());
        assert_eq!(
            call_upload_files(
                &app,
                both.clone(),
                &[("audio.flac", b"sound"), ("notes.json", b"notes")]
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            spy.notices.lock().unwrap().last().unwrap().files,
            ["notes.json"]
        );
        assert_eq!(
            call_upload_files(
                &app,
                both,
                &[("audio.flac", b"sound"), ("notes.json", b"notes")]
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn completed_absent_media_is_not_announced_without_a_receipt() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"sound")
                .await
                .0,
            StatusCode::OK
        );
        let segment = root.join("chronicle/20260804/device/120000_1");
        fs::remove_file(segment.join("audio.flac")).unwrap();
        fs::write(segment.join("audio.jsonl"), json!({"_solstone_processing":{"schema":"solstone.processing.v1","state":"analyzed","handler":"transcribe","input_size":5}}).to_string() + "\n").unwrap();
        let path = segment.join("ingest.json");
        let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        manifest.as_object_mut().unwrap().remove("notified_files");
        fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert!(!segment.join("audio.flac").exists());
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn concurrent_identical_uploads_share_one_successful_notification() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let barrier = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            let mut tasks = Vec::new();
            for _ in 0..4 {
                let spy = spy.clone();
                let barrier = &barrier;
                tasks.push(scope.spawn(move || {
                    let app = api_router_with_notifier(root, spy);
                    let request = envelope(
                        "20260804",
                        "120000_1",
                        json!([{"submitted":"screen.jsonl"}]),
                    );
                    barrier.wait();
                    tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .unwrap()
                        .block_on(call_upload(&app, request, "screen.jsonl", b"screen"))
                        .0
                }));
            }
            for task in tasks {
                assert_eq!(task.join().unwrap(), StatusCode::OK);
            }
        });
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_record(root, "device")["seq"], 1);
    }

    #[tokio::test]
    async fn restored_bytes_are_announced_again_and_then_settle() {
        let dir = root();
        let root = dir.path();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"sound")
                .await
                .0,
            StatusCode::OK
        );
        fs::remove_file(root.join("chronicle/20260804/device/120000_1/audio.flac")).unwrap();
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"sound")
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn notification_failure_is_5xx_and_leaves_durable_writes() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::fail_next();
        let app = api_router_with_notifier(&root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "notify_failed");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert!(
            root.join("chronicle/20260804/device/120000_1/events.jsonl")
                .exists()
        );
        assert_eq!(stream_record(&root, "device")["seq"], 1);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);

        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        // Retry re-announces durable bytes without invalidating a completed day.
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        assert_eq!(stream_record(&root, "device")["seq"], 1);
        let app = api_router_with_notifier(&root, spy.clone());
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.0,
            StatusCode::OK
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn an_unnamed_upload_says_what_it_carried() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = api_router_with_notifier(&root, SpyNotifier::succeeding());
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"center_screen.webm"}]),
        );
        let (status, _) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("center_screen.webm", b"pixels"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let carried = crate::carried_kinds(&root, CID_A, "", "20260804", "120000_1");
        assert_eq!(
            carried.into_iter().collect::<Vec<_>>(),
            [crate::CarriedKind::Audio, crate::CarriedKind::Screen]
        );
        // Another device, another source, or another segment reads nothing.
        assert!(crate::carried_kinds(&root, CID_B, "", "20260804", "120000_1").is_empty());
        assert!(crate::carried_kinds(&root, CID_A, "browser", "20260804", "120000_1").is_empty());
        assert!(crate::carried_kinds(&root, CID_A, "", "20260804", "130000_1").is_empty());
    }

    #[tokio::test]
    async fn partial_apply_appends_event_for_written_file_only() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "journal_write_failed");
        // The written prefix is announced despite the later partial failure.
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        assert_eq!(
            spy.notices.lock().unwrap().as_slice(),
            [SpyNotice {
                files: vec!["audio.flac".to_owned()],
                cid: CID_A.to_owned(),
                source: String::new(),
            }]
        );
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        let event: Value = serde_json::from_str(events.lines().next().unwrap()).unwrap();
        assert_eq!(event["record_type"], "device_ingest");
        let names: Vec<&str> = event["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["written"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["audio.flac"]);
        let (listing_status, listing) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(listing_status, StatusCode::CONFLICT);
        assert_eq!(listing["reason_code"], "stream_binding_incomplete");
    }

    #[tokio::test]
    async fn first_binding_content_fault_then_retry_converges_once() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let source = "witness";
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": source,
            "files": [{"submitted":"audio.flac"},{"submitted":"notes.json"}],
        });
        let (status, body) = call_upload_files(
            &app,
            request.clone(),
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "journal_write_failed");

        let stream = solstone_core_segment::lookup_stream(&root, CID_A, source)
            .unwrap()
            .expect("first-binding reservation exists after partial apply");
        assert_ne!(stream, "device");
        assert_ne!(stream, "device_tmux");
        assert_eq!(stream_record(&root, &stream)["seq"], 0);
        let segment = root.join(format!("chronicle/20260804/{stream}/120000_1"));
        assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"sound");
        assert!(segment.join("notes.json").is_dir());
        let events = fs::read_to_string(segment.join("events.jsonl")).unwrap();
        assert_eq!(events.lines().count(), 1);
        let event: Value = serde_json::from_str(events.lines().next().unwrap()).unwrap();
        assert_eq!(event["record_type"], "device_ingest");
        let names: Vec<&str> = event["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["written"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["audio.flac"]);
        let (listing_status, listing) = call_segments(&app, source).await;
        assert_eq!(listing_status, StatusCode::CONFLICT);
        assert_eq!(listing["reason_code"], "stream_binding_incomplete");

        fs::remove_dir(segment.join("notes.json")).unwrap();
        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(
            stream_record(&root, &stream)["seq"],
            1,
            "retry must chain-advance the first-binding reservation exactly once"
        );
        let events = fs::read_to_string(segment.join("events.jsonl")).unwrap();
        assert_eq!(events.lines().count(), 2);
        let last: Value = serde_json::from_str(events.lines().last().unwrap()).unwrap();
        assert_eq!(last["record_type"], "device_ingest");
        let names: Vec<&str> = last["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["written"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["audio.flac", "notes.json"]);
        assert_eq!(fs::read(segment.join("notes.json")).unwrap(), b"notes");
        let (listing_status, listing) = call_segments(&app, source).await;
        assert_eq!(listing_status, StatusCode::OK);
        assert_eq!(listing["total"], 1);
        assert_eq!(listing["items"][0]["files"][0]["status"], "present");
    }

    #[tokio::test]
    async fn first_binding_chain_advance_fault_then_retry_converges_once() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path().to_path_buf();
        seed_authorized_client_with_label(&root, CID_A, "studio-mac");
        let app = router(&root);
        let source = "chain";
        let stream = "studio-mac_chain";
        // Inject after resolve so the segment is still treated as newly minted
        // (`should_advance`); pre-creating the path would skip chain advance.
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("stream.json")).unwrap();
        });
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        clear_before_apply_hook();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "stream_advance_failed");

        assert_eq!(
            solstone_core_segment::lookup_stream(&root, CID_A, source)
                .unwrap()
                .as_deref(),
            Some(stream)
        );
        assert_eq!(stream_record(&root, stream)["seq"], 1);
        let segment = root.join(format!("chronicle/20260804/{stream}/120000_1"));
        assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"sound");
        assert!(segment.join("stream.json").is_dir());
        let events = fs::read_to_string(segment.join("events.jsonl")).unwrap();
        assert_eq!(events.lines().count(), 1);
        let (listing_status, listing) = call_segments(&app, source).await;
        assert_eq!(listing_status, StatusCode::OK);
        assert_ne!(listing["reason_code"], "stream_binding_incomplete");
        assert_eq!(listing["items"][0]["files"][0]["status"], "present");

        // Recreate the router to prove the recovery authority is on disk.
        let app = router(&root);
        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert_eq!(stream_record(&root, stream)["seq"], 1);

        // A newer upload must finish the old marker before replacing its tail.
        let mut newer = request.clone();
        newer["segment"] = json!("120001_1");
        let (status, _) = call_upload(&app, newer, "audio.flac", b"newer").await;
        assert_eq!(status, StatusCode::OK);
        let marker: Value =
            serde_json::from_slice(&fs::read(segment.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker["seq"], 1);
        assert_eq!(marker["prev_day"], Value::Null);
        assert_eq!(marker["prev_segment"], Value::Null);
        let newer_marker: Value = serde_json::from_slice(
            &fs::read(root.join(format!("chronicle/20260804/{stream}/120001_1/stream.json")))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(newer_marker["seq"], 2);
        assert_eq!(newer_marker["prev_segment"], "120000_1");

        let (status, body) = call_upload(&router(&root), request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert_eq!(stream_record(&root, stream)["seq"], 2);
        assert_eq!(stream_record(&root, stream)["last_segment"], "120001_1");
        assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"sound");
    }

    #[tokio::test]
    async fn backward_or_noncomparable_capture_stores_a_null_predecessor() {
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path().to_path_buf();
        seed_authorized_client_with_label(&root, CID_A, "desk-mic");
        let app = router(&root);
        let source = "mic";
        let stream = "desk-mic_mic";

        // 1. 20260805 / 246000_60 — seq 1, prev_day and prev_segment JSON null.
        let req1 = json!({
            "day": "20260805",
            "segment": "246000_60",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes1 = b"audio 1";
        let (status1, _) = call_upload(&app, req1.clone(), "audio.flac", bytes1).await;
        assert_eq!(status1, StatusCode::OK);
        let seg1 = root.join(format!("chronicle/20260805/{stream}/246000_60"));
        assert_eq!(fs::read(seg1.join("audio.flac")).unwrap(), bytes1);
        let marker1_bytes_before = fs::read(seg1.join("stream.json")).unwrap();
        let marker1: Value = serde_json::from_slice(&marker1_bytes_before).unwrap();
        assert_eq!(marker1["seq"], 1);
        assert_eq!(marker1["prev_day"], Value::Null);
        assert_eq!(marker1["prev_segment"], Value::Null);

        // 2. 20260805 / 150000_60 — null predecessor, seq 2. Step 1 marker bytes unchanged.
        let req2 = json!({
            "day": "20260805",
            "segment": "150000_60",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes2 = b"audio 2";
        let (status2, _) = call_upload(&app, req2.clone(), "audio.flac", bytes2).await;
        assert_eq!(status2, StatusCode::OK);
        let seg2 = root.join(format!("chronicle/20260805/{stream}/150000_60"));
        assert_eq!(fs::read(seg2.join("audio.flac")).unwrap(), bytes2);
        assert_eq!(
            fs::read(seg1.join("stream.json")).unwrap(),
            marker1_bytes_before
        );
        let marker2: Value =
            serde_json::from_slice(&fs::read(seg2.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker2["seq"], 2);
        assert_eq!(marker2["prev_day"], Value::Null);
        assert_eq!(marker2["prev_segment"], Value::Null);

        // 3. 20260805 / 150000_61 — predecessor day 20260805, segment 150000_60, seq 3.
        let req3 = json!({
            "day": "20260805",
            "segment": "150000_61",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes3 = b"audio 3";
        let (status3, _) = call_upload(&app, req3.clone(), "audio.flac", bytes3).await;
        assert_eq!(status3, StatusCode::OK);
        let seg3 = root.join(format!("chronicle/20260805/{stream}/150000_61"));
        assert_eq!(fs::read(seg3.join("audio.flac")).unwrap(), bytes3);
        let marker3: Value =
            serde_json::from_slice(&fs::read(seg3.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker3["seq"], 3);
        assert_eq!(marker3["prev_day"], "20260805");
        assert_eq!(marker3["prev_segment"], "150000_60");

        // 4. 20260805 / 150100_60 — predecessor 150000_61, seq 4.
        let req4 = json!({
            "day": "20260805",
            "segment": "150100_60",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes4 = b"audio 4";
        let (status4, _) = call_upload(&app, req4.clone(), "audio.flac", bytes4).await;
        assert_eq!(status4, StatusCode::OK);
        let seg4 = root.join(format!("chronicle/20260805/{stream}/150100_60"));
        assert_eq!(fs::read(seg4.join("audio.flac")).unwrap(), bytes4);
        let marker4_bytes_before = fs::read(seg4.join("stream.json")).unwrap();
        let marker4: Value = serde_json::from_slice(&marker4_bytes_before).unwrap();
        assert_eq!(marker4["seq"], 4);
        assert_eq!(marker4["prev_day"], "20260805");
        assert_eq!(marker4["prev_segment"], "150000_61");

        // 5. 20260805 / 140000_60 — null predecessor, seq 5. Step 4 marker bytes unchanged.
        let req5 = json!({
            "day": "20260805",
            "segment": "140000_60",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes5 = b"audio 5";
        let (status5, _) = call_upload(&app, req5.clone(), "audio.flac", bytes5).await;
        assert_eq!(status5, StatusCode::OK);
        let seg5 = root.join(format!("chronicle/20260805/{stream}/140000_60"));
        assert_eq!(fs::read(seg5.join("audio.flac")).unwrap(), bytes5);
        assert_eq!(
            fs::read(seg4.join("stream.json")).unwrap(),
            marker4_bytes_before
        );
        let marker5_bytes_before = fs::read(seg5.join("stream.json")).unwrap();
        let marker5: Value = serde_json::from_slice(&marker5_bytes_before).unwrap();
        assert_eq!(marker5["seq"], 5);
        assert_eq!(marker5["prev_day"], Value::Null);
        assert_eq!(marker5["prev_segment"], Value::Null);

        // 6. 20260804 / 230000_60 — null predecessor, seq 6. Step 5 marker bytes unchanged.
        let req6 = json!({
            "day": "20260804",
            "segment": "230000_60",
            "source": source,
            "files": [{"submitted":"audio.flac"}],
        });
        let bytes6 = b"audio 6";
        let (status6, _) = call_upload(&app, req6.clone(), "audio.flac", bytes6).await;
        assert_eq!(status6, StatusCode::OK);
        let seg6 = root.join(format!("chronicle/20260804/{stream}/230000_60"));
        assert_eq!(fs::read(seg6.join("audio.flac")).unwrap(), bytes6);
        assert_eq!(
            fs::read(seg5.join("stream.json")).unwrap(),
            marker5_bytes_before
        );
        let marker6: Value =
            serde_json::from_slice(&fs::read(seg6.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker6["seq"], 6);
        assert_eq!(marker6["prev_day"], Value::Null);
        assert_eq!(marker6["prev_segment"], Value::Null);

        // 7. Retry step 5 with the same bytes. Response status is duplicate. Marker stays seq 5 with null predecessor. Stream record seq stays 6 and last_segment stays 230000_60.
        let (status7, body7) = call_upload(&app, req5, "audio.flac", bytes5).await;
        assert_eq!(status7, StatusCode::OK);
        assert_eq!(body7["status"], "duplicate");
        let marker5_after: Value =
            serde_json::from_slice(&fs::read(seg5.join("stream.json")).unwrap()).unwrap();
        assert_eq!(marker5_after["seq"], 5);
        assert_eq!(marker5_after["prev_day"], Value::Null);
        assert_eq!(marker5_after["prev_segment"], Value::Null);
        let stream_rec = stream_record(&root, stream);
        assert_eq!(stream_rec["seq"], 6);
        assert_eq!(stream_rec["last_segment"], "230000_60");

        // Assert a single streams/*.json for that source.
        assert_eq!(stream_record_count(&root), 1);
    }

    #[tokio::test]
    async fn partial_notify_failure_keeps_journal_write_failed() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::fail_next();
        let app = api_router_with_notifier(&root, spy.clone());
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "journal_write_failed");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        let events =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        let event: Value = serde_json::from_str(events.lines().next().unwrap()).unwrap();
        let names: Vec<&str> = event["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["written"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["audio.flac"]);
    }

    #[tokio::test]
    async fn partial_append_failure_leaves_day_dirty_without_notification() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("events.jsonl")).unwrap();
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "event_append_failed");
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn partial_notice_keeps_reserved_meta_keys_nested() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let socket = root.join("health/callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let server = CallosumSocketServer::bind(&socket).await.unwrap();
        let mut peer = CallosumSocketConnection::new(&socket, Map::new());
        peer.start();
        wait_for_callosum_client(&server).await;
        let app = api_router(&root);
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let meta = json!({
            "tract": "caller-tract",
            "event": "caller-event",
            "day": "caller-day",
            "segment": "caller-segment",
            "stream": "caller-stream",
            "batch": "caller-batch",
            "observer": "caller-observer",
            "files": ["caller-file"],
        });
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "meta": meta.clone(),
            "files": [{"submitted":"audio.flac"},{"submitted":"notes.json"}],
        });
        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "journal_write_failed");

        let notice = next_observing(&mut peer).await;
        assert_eq!(notice.tract, "observe");
        assert_eq!(notice.event, "observing");
        assert_eq!(notice.extra["day"], "20260804");
        assert_eq!(notice.extra["segment"], "120000_1");
        assert_eq!(notice.extra["cid"], CID_A);
        assert_eq!(notice.extra["source"], "");
        assert_eq!(notice.extra["stream"], "device");
        assert_eq!(notice.extra["files"], json!(["audio.flac"]));
        assert_eq!(notice.extra["batch"], false);
        assert!(notice.extra.get("observer").is_none());
        assert_eq!(notice.extra["meta"]["event"], "caller-event");
        assert_eq!(notice.extra["meta"]["batch"], "caller-batch");
        assert_eq!(notice.extra["meta"], meta);
        peer.stop().await;
        server.stop().await;
    }

    #[tokio::test]
    async fn ingest_notifies_without_registry_state() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert!(!root.join("apps/observer/observers").exists());
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn production_router_sends_observing_to_callosum() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let socket = root.join("health/callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let server = CallosumSocketServer::bind(&socket).await.unwrap();
        let mut peer = CallosumSocketConnection::new(&socket, Map::new());
        peer.start();
        wait_for_callosum_client(&server).await;
        let app = api_router(&root);
        let request = json!({
            "day": "20260804",
            "segment": "120000_1",
            "source": "mobile",
            "meta": {"kind": "v3"},
            "files": [{"submitted":"audio.flac"}],
        });
        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");

        let notice = next_observing(&mut peer).await;
        assert_eq!(notice.tract, "observe");
        assert_eq!(notice.event, "observing");
        assert_eq!(notice.extra["day"], "20260804");
        assert_eq!(notice.extra["cid"], CID_A);
        assert_eq!(notice.extra["source"], "mobile");
        assert_eq!(notice.extra["stream"], "device_mobile");
        assert_eq!(notice.extra["segment"], "120000_1");
        assert_eq!(notice.extra["files"], json!(["audio.flac"]));
        assert_eq!(notice.extra["batch"], false);
        assert!(notice.extra.get("observer").is_none());
        assert_eq!(notice.extra["meta"], json!({"kind": "v3"}));
        peer.stop().await;
        server.stop().await;
    }

    #[cfg(feature = "full-tests")]
    mod browser_indexing {
        use super::*;
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumEnvelope, CallosumReceiveEvent,
        };
        use solstone_core_indexer_query::{Order, OwnerBoundary, SearchRequest, search};
        const TEXT: &[u8] = b"{\"t\":\"segment_start\",\"ts\":1000,\"blocks\":[{\"text\":\"browser searchable content\"}]}\n";

        async fn wait_for_browser_peer(
            server: &CallosumSocketServer,
            peer: &mut CallosumSocketConnection,
        ) {
            wait_for_callosum_client(server).await;
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    match peer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => break,
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connecting { .. },
                            ..
                        }) => {}
                        event => panic!("browser peer not ready: {event:?}"),
                    }
                }
            })
            .await
            .expect("browser peer connected continuity");
        }

        async fn messages(
            peer: &mut CallosumSocketConnection,
            count: usize,
            context: &str,
        ) -> Vec<CallosumEnvelope> {
            let mut messages = Vec::new();
            let completed = tokio::time::timeout(Duration::from_secs(5), async {
                while messages.len() < count {
                    let message = peer.next_message().await.expect("callosum peer");
                    if (message.tract == "observe" && message.event == "observing")
                        || (message.tract == "supervisor" && message.event == "request")
                    {
                        messages.push(message);
                    }
                }
            })
            .await;
            assert!(
                completed.is_ok(),
                "{context}: expected {count} ingest notifications, received {messages:?}"
            );
            messages
        }

        /// Owner notices about the device are not ingest notifications.
        async fn no_more_messages(peer: &mut CallosumSocketConnection) {
            let next = tokio::time::timeout(Duration::from_millis(200), async {
                loop {
                    let message = peer.next_message().await.expect("callosum peer");
                    if message.tract != "owner_notice" {
                        break message;
                    }
                }
            })
            .await;
            assert!(next.is_err(), "unexpected ingest notification: {next:?}");
        }

        fn drain_and_find(root: &Path, path: &str, text: &str) {
            let report =
                solstone_core_indexer_store::todo::drain(root, Default::default()).unwrap();
            assert_eq!(report.failed, 0);
            let response = search(
                root,
                OwnerBoundary,
                &SearchRequest::new(text, Order::Relevance),
                jiff::civil::date(2026, 8, 4),
            )
            .unwrap();
            assert!(
                response
                    .results
                    .iter()
                    .any(|hit| hit.metadata.path == path && hit.text.contains(text))
            );
            let check = solstone_core_indexer_store::scan::scan_journal(root, false).unwrap();
            assert_eq!((check.indexed, check.removed), (0, 0));
        }

        #[tokio::test]
        async fn accepted_browser_ingest_queues_retained_files_without_waiting_for_sqlite() {
            let dir = root();
            let root = dir.path();
            let socket = root.join("health/callosum.sock");
            #[cfg(windows)]
            let _namespace =
                solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
            let server = CallosumSocketServer::bind(&socket).await.unwrap();
            let mut peer = CallosumSocketConnection::new(&socket, Map::new());
            peer.start();
            wait_for_browser_peer(&server, &mut peer).await;
            let app = api_router(root);
            let held = solstone_core_journal_io::hold_lock(
                solstone_core_indexer_store::db::db_path(root),
                Default::default(),
            )
            .unwrap();
            let request = json!({"day":"20260804", "segment":"120000_1", "source":"browser", "files":[{"submitted":"browser_pages.jsonl"},{"submitted":"browser_other.jsonl"},{"submitted":"notes.json"}]});
            let (status, _) = call_upload_files(
                &app,
                request.clone(),
                &[
                    ("browser_pages.jsonl", TEXT),
                    ("browser_other.jsonl", TEXT),
                    ("notes.json", b"notes"),
                ],
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                messages(&mut peer, 1, "observing").await[0].tract,
                "observe"
            );
            no_more_messages(&mut peer).await;
            let keys = solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys;
            assert_eq!(keys.len(), 2);
            assert!(
                keys.iter()
                    .all(|key| key.starts_with("20260804/device_browser/120000_1/browser_"))
            );
            assert!(!solstone_core_indexer_store::db::db_path(root).exists());
            drop(held);
            for key in &keys {
                drain_and_find(root, key, "browser searchable content");
            }
            let (status, body) = call_upload_files(
                &app,
                request,
                &[
                    ("browser_pages.jsonl", TEXT),
                    ("browser_other.jsonl", TEXT),
                    ("notes.json", b"notes"),
                ],
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["status"], "duplicate");
            no_more_messages(&mut peer).await;
            peer.stop().await;
            server.stop().await;
        }

        #[tokio::test]
        async fn a_browser_collision_queues_the_retained_destination() {
            let dir = root();
            let root = dir.path();
            let reserved = crate::stream_identity::bind_ingest_stream(
                root,
                "20260804",
                "120000_1",
                CID_B,
                "browser",
                &solstone_core_segment::StreamHints::default(),
            )
            .unwrap();
            assert_eq!(reserved.stream, "device_browser");
            let socket = root.join("health/callosum.sock");
            #[cfg(windows)]
            let _namespace =
                solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
            let server = CallosumSocketServer::bind(&socket).await.unwrap();
            let app = api_router(root);
            let request = json!({"day":"20260804", "segment":"120000_1", "source":"browser", "files":[{"submitted":"browser_pages.jsonl"}]});
            let (status, _) = call_upload(&app, request.clone(), "browser_pages.jsonl", TEXT).await;
            assert_eq!(status, StatusCode::OK);
            let first = solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys
                .remove(0);
            assert!(!first.contains("/device_browser/"));
            drain_and_find(root, &first, "browser searchable content");
            let changed = b"{\"t\":\"segment_start\",\"ts\":1000,\"blocks\":[{\"text\":\"different browser text\"}]}\n";
            let (status, body) = call_upload(&app, request, "browser_pages.jsonl", changed).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["status"], "collision");
            let second = solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys
                .remove(0);
            assert!(second.contains(body["segment"].as_str().unwrap()));
            assert_ne!(first, second);
            assert_eq!(fs::read(root.join("chronicle").join(&first)).unwrap(), TEXT);
            assert_eq!(
                fs::read(root.join("chronicle").join(&second)).unwrap(),
                changed
            );
            drain_and_find(root, &second, "different browser text");
            server.stop().await;
        }

        #[tokio::test]
        async fn failed_enqueue_is_reported_and_duplicate_retry_queues_the_saved_bytes() {
            let dir = root();
            let root = dir.path();
            let socket = root.join("health/callosum.sock");
            #[cfg(windows)]
            let _namespace =
                solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
            let server = CallosumSocketServer::bind(&socket).await.unwrap();
            fs::create_dir_all(root.join("indexer")).unwrap();
            fs::write(root.join("indexer/todo"), "blocked directory").unwrap();
            let app = api_router(root);
            let request = json!({"day":"20260804", "segment":"120000_1", "source":"browser", "files":[{"submitted":"browser_pages.jsonl"}]});
            let (status, body) =
                call_upload(&app, request.clone(), "browser_pages.jsonl", TEXT).await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body["reason_code"], "notify_failed");
            assert_eq!(
                fs::read(
                    root.join("chronicle/20260804/device_browser/120000_1/browser_pages.jsonl")
                )
                .unwrap(),
                TEXT
            );
            fs::remove_file(root.join("indexer/todo")).unwrap();
            let (status, body) = call_upload(&app, request, "browser_pages.jsonl", TEXT).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["status"], "duplicate");
            let keys = solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys;
            assert_eq!(keys.len(), 1);
            drain_and_find(root, &keys[0], "browser searchable content");
            server.stop().await;
        }

        #[tokio::test]
        async fn other_sources_and_refused_browser_uploads_emit_no_index_request() {
            let dir = root();
            let root = dir.path();
            let socket = root.join("health/callosum.sock");
            #[cfg(windows)]
            let _namespace =
                solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
            let server = CallosumSocketServer::bind(&socket).await.unwrap();
            let mut peer = CallosumSocketConnection::new(&socket, Map::new());
            peer.start();
            wait_for_browser_peer(&server, &mut peer).await;
            let app = api_router(root);
            let request = json!({"day":"20260804", "segment":"120000_1", "source":"screen", "files":[{"submitted":"browser_pages.jsonl"}]});
            let (status, _) = call_upload(&app, request, "browser_pages.jsonl", TEXT).await;
            assert_eq!(status, StatusCode::OK);
            let observed = next_observing(&mut peer).await;
            assert_eq!(observed.extra["source"], "screen");
            no_more_messages(&mut peer).await;

            for (filename, bytes, reason) in [
                (
                    "browser_pages.jsonl",
                    b"{broken\n".as_slice(),
                    "browser_record_invalid",
                ),
                ("browser_../pages.jsonl", TEXT, "file_name_invalid"),
            ] {
                let request = json!({"day":"20260804", "segment":"130000_1", "source":"browser", "files":[{"submitted":filename}]});
                let (status, body) = call_upload(&app, request, filename, bytes).await;
                assert_eq!(status, StatusCode::BAD_REQUEST);
                assert_eq!(body["reason_code"], reason);
            }
            let request = json!({"day":"20260804", "segment":"130000_1", "source":"browser", "files":[{"submitted":"browser_pages.jsonl"}]});
            let (content_type, body) = multipart(request, "browser_pages.jsonl", TEXT);
            let (status, body) = call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                AccessBasis::Localhost,
                Some("3"),
                &[],
            )
            .await;
            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(body["reason_code"], "linked_device_required");
            assert!(!root.join("chronicle/20260804/device_browser").exists());
            no_more_messages(&mut peer).await;
            peer.stop().await;
            server.stop().await;
        }
    }

    #[tokio::test]
    async fn mixed_written_and_already_held_files_bump_once_and_announce_new_bytes() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        let first = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, first, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);

        let second = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        let (status, body) = call_upload_files(
            &app,
            second,
            &[("audio.flac", b"sound"), ("notes.json", b"notes")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        assert_eq!(stream_marker_generation(&root, "20260804"), 2);
        assert_eq!(spy.calls.load(Ordering::SeqCst), 2);
        assert_eq!(
            spy.notices.lock().unwrap().last().unwrap(),
            &SpyNotice {
                files: vec!["notes.json".to_owned()],
                cid: CID_A.to_owned(),
                source: String::new(),
            }
        );
    }

    #[tokio::test]
    async fn exhausted_resolution_quarantines_without_history_or_notification() {
        let dir = root();
        let root = dir.path().to_path_buf();
        for offset in 0..solstone_core_ingest_resolve::MAX_INGEST_SEGMENT_ATTEMPTS {
            let directory = root
                .join("chronicle/20260804/device")
                .join(format!("120000_{}", 1 + offset));
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("audio.flac"), b"old").unwrap();
        }
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, request, "audio.flac", b"new").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["status"], "failed");
        let quarantines: Vec<_> =
            fs::read_dir(root.join("chronicle/20260804/observer/failed/120000_1"))
                .unwrap()
                .collect();
        assert_eq!(quarantines.len(), 1);
        assert_eq!(
            fs::read(quarantines[0].as_ref().unwrap().path().join("audio.flac")).unwrap(),
            b"new"
        );
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
        assert!(!stream_marker_path(&root, "20260804").exists());
        assert!(
            fs::read_dir(root.join("chronicle/20260804/device"))
                .unwrap()
                .all(|entry| !entry.unwrap().path().join("events.jsonl").exists())
        );
    }

    #[tokio::test]
    async fn append_failure_is_a_hard_error_and_never_notifies() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let segment = root.join("chronicle/20260804/device/120000_1");
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("events.jsonl")).unwrap();
        });
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        clear_before_apply_hook();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "event_append_failed");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        fs::remove_dir(segment.join("events.jsonl")).unwrap();
        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_record(&root, "device")["seq"], 1);
        let generation = stream_marker_generation(&root, "20260804");
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.0,
            StatusCode::OK
        );
        assert_eq!(stream_marker_generation(&root, "20260804"), generation);
    }

    #[tokio::test]
    async fn held_retry_refuses_corrupt_or_foreign_custody_receipts() {
        for foreign in [false, true] {
            let dir = root();
            let root = dir.path();
            let spy = SpyNotifier::succeeding();
            let app = api_router_with_notifier(root, spy.clone());
            let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
            assert_eq!(
                call_upload(&app, request.clone(), "audio.flac", b"sound")
                    .await
                    .0,
                StatusCode::OK
            );
            let path = root.join("chronicle/20260804/device/120000_1/events.jsonl");
            if foreign {
                let mut event: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                event["cid"] = json!(CID_B);
                fs::write(&path, serde_json::to_vec(&event).unwrap()).unwrap();
            } else {
                fs::write(&path, b"not-json\n").unwrap();
            }
            let before = fs::read(&path).unwrap();
            let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body["reason_code"], "event_append_failed");
            assert_eq!(fs::read(&path).unwrap(), before);
            assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
            assert_eq!(stream_marker_generation(root, "20260804"), 1);
        }
    }

    #[tokio::test]
    async fn malformed_stream_marker_refuses_held_retry_until_repaired() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let marker = stream_marker_path(&root, "20260804");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"not-json").unwrap();
        let before = fs::read(&marker).unwrap();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));

        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "stream_marker_bump_failed");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
        assert!(
            !root
                .join("chronicle/20260804/device/120000_1/events.jsonl")
                .exists()
        );
        assert_eq!(fs::read(&marker).unwrap(), before);

        let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "stream_marker_bump_failed");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
        assert_eq!(fs::read(&marker).unwrap(), before);
        fs::remove_file(&marker).unwrap();
        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "duplicate");
        assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
        assert_eq!(stream_marker_generation(&root, "20260804"), 1);
        assert_eq!(stream_record(&root, "device")["seq"], 1);
    }

    #[tokio::test]
    async fn malformed_stream_marker_refuses_partial_custody_and_notification() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let marker = stream_marker_path(&root, "20260804");
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, b"not-json").unwrap();
        let before = fs::read(&marker).unwrap();
        let spy = SpyNotifier::succeeding();
        let app = api_router_with_notifier(&root, spy.clone());
        set_before_apply_hook(|plan| {
            fs::create_dir_all(plan.segment.path().join("notes.json")).unwrap();
        });
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );

        let (status, body) = call_upload_files(
            &app,
            request,
            &[
                ("audio.flac", b"sound".as_slice()),
                ("notes.json", b"notes"),
            ],
        )
        .await;
        clear_before_apply_hook();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "stream_marker_bump_failed");
        assert_eq!(fs::read(&marker).unwrap(), before);
        assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
        let segment = root.join("chronicle/20260804/device/120000_1");
        assert_eq!(fs::read(segment.join("audio.flac")).unwrap(), b"sound");
        assert!(!segment.join("events.jsonl").exists());
    }

    #[tokio::test]
    async fn resolution_io_failure_has_no_history_or_manifest() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let stream = root.join("chronicle/20260804/device");
        fs::create_dir_all(stream.parent().unwrap()).unwrap();
        fs::write(&stream, b"blocked").unwrap();
        let app = router(&root);
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["status"], "failed");
        assert!(!stream.join("120000_1/events.jsonl").exists());
        assert!(!stream.join("120000_1/ingest.json").exists());
        assert!(!root.join("chronicle/20260804/observer/failed").exists());
    }

    #[tokio::test]
    async fn legacy_key_route_is_not_registered() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let mut request = Request::builder()
            .uri("/app/observer/api/deadbeef/key")
            .body(Body::empty())
            .unwrap();
        request.extensions_mut().insert(basis(CID_A));
        let response = router(&root).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn observer_ingest_prefix_is_not_aliased_after_the_devices_rename() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        for path in [
            "/app/observer/ingest",
            "/app/observer/ingest/manifest",
            "/app/observer/ingest/manifest/20260804",
            "/app/observer/ingest/segments/20260804",
        ] {
            let method = if path == "/app/observer/ingest" {
                "POST"
            } else {
                "GET"
            };
            let (status, _) = call(
                &app,
                method,
                path,
                None,
                Vec::new(),
                basis(CID_A),
                Some("3"),
                &[],
            )
            .await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
        }
    }

    #[tokio::test]
    async fn oversized_multipart_part_has_its_own_refusal() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let encoded =
            envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}])).to_string();
        let large = vec![b'x'; MAX_PART_BYTES + 1];
        let (content_type, body) = multipart_parts(&[
            ("envelope", None, encoded.as_bytes(), 0),
            ("files", Some("audio.flac"), &large, 1),
        ]);
        assert_eq!(
            call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                Some("3"),
                &[]
            )
            .await
            .1["reason_code"],
            "multipart_part_too_large"
        );
    }

    #[tokio::test]
    async fn coding_sessions_are_filtered_messages_with_stable_receipts() {
        use sha2::{Digest, Sha256};
        let dir = root();
        let app = router(dir.path());
        let batch: Value = serde_json::from_str(include_str!("router/agent-session.json")).unwrap();
        let send = async |batch: &Value, source: &str| {
            let bytes = serde_json::to_vec(batch).unwrap();
            let name = format!(
                "agent_20260804-120000_300-{:x}.json",
                Sha256::digest(&bytes)
            );
            call_upload(&app,json!({"day":"20260804","segment":"120000_300","source":source,"files":[{"submitted":name}]}),&name,&bytes).await
        };
        let mut raw = batch.clone();
        raw["turns"][0]["tools"] = json!("excluded");
        assert!(send(&raw, "codex").await.0.is_client_error());
        assert!(send(&batch, "browser").await.0.is_client_error());
        let (status, body) = send(&batch, "codex").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(send(&batch, "codex").await.1["status"], "duplicate");
        let stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "codex")
            .unwrap()
            .unwrap();
        let path = format!("20260804/{stream}/120000_300/codex_transcript.jsonl");
        let rows = |name: &str| {
            std::fs::read_to_string(dir.path().join("chronicle").join(name))
                .unwrap()
                .lines()
                .map(|s| serde_json::from_str::<Value>(s).unwrap())
                .collect::<Vec<_>>()
        };
        let saved = rows(&path);
        use solstone_core_indexer_query::{Order, OwnerBoundary, SearchRequest, search};
        let drain =
            || solstone_core_indexer_store::todo::drain(dir.path(), Default::default()).unwrap();
        let find = || {
            search(
                dir.path(),
                OwnerBoundary,
                &SearchRequest::new("continue", Order::Relevance),
                jiff::civil::date(2026, 8, 4),
            )
            .unwrap()
        };
        assert_eq!(drain().failed, 0);
        assert!(find().results.iter().any(|hit| hit.metadata.path == path));
        assert_eq!(saved.len(), 3);
        assert_eq!(saved[1]["text"], "first answer");
        assert_eq!(saved[1]["is_owner"], false);
        assert_eq!(saved[2]["is_owner"], true);
        assert_eq!(saved[2]["text"], "continue");
        assert_eq!(saved[2]["source_ms"], batch["turns"][0]["ms"]);
        let id = saved[0]["imported"]["id"].as_str().unwrap();
        let mut next = batch.clone();
        next["import"] = Value::Null;
        next["turns"][0]["id"] = json!("d".repeat(64));
        let (status, body) = send(&next, "codex").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let synced = path.replace("120000_300", body["segment"].as_str().unwrap());
        assert_ne!(synced, path);
        assert_eq!(drain().failed, 0);
        assert!(find().results.iter().any(|hit| hit.metadata.path == synced));
        assert!(rows(&synced)[0].get("imported").is_none());
        let manifest: Value = serde_json::from_slice(
            &std::fs::read(dir.path().join(format!("imports/{id}/manifest.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(
            manifest["files_created"],
            json!([format!("chronicle/{path}")])
        );
        let removed = dir.path().join("chronicle").join(path);
        use solstone_core_removals::{Action, Page, Surface};
        solstone_core_import::import_trash::Imports::new(
            &solstone_core_retention::NoIndex,
            &solstone_core_retention::made_from::NothingMade,
        )
        .trash(
            dir.path(),
            id,
            Action::ImportDelete,
            Surface::Web { page: Page::Import },
        )
        .unwrap();
        assert_eq!(send(&batch, "codex").await.1["status"], "duplicate");
        assert!(!removed.exists());
        let mut late = batch.clone();
        late["turns"][0]["id"] = json!("1".repeat(64));
        assert_eq!(send(&late, "codex").await.1["status"], "duplicate");
        assert!(!dir.path().join(format!("imports/{id}")).exists());
        let mut live = next.clone();
        live["turns"][0]["id"] = json!("2".repeat(64));
        let (code, body) = send(&live, "codex").await;
        assert_eq!(code, StatusCode::OK, "{body}");
        assert_eq!(rows(&synced).len(), 3);
    }

    #[tokio::test]
    async fn a_sessions_last_reply_arrives_alone_at_its_own_time() {
        use sha2::{Digest, Sha256};
        let dir = root();
        let app = router(dir.path());
        let send = async |batch: &Value| {
            let bytes = serde_json::to_vec(batch).unwrap();
            let name = format!(
                "agent_20260804-120000_300-{:x}.json",
                Sha256::digest(&bytes)
            );
            call_upload(&app,json!({"day":"20260804","segment":"120000_300","source":"claude_code","files":[{"submitted":name}]}),&name,&bytes).await
        };
        // The bytes the desktop reader stages for a session's last reply.
        let batch: Value =
            serde_json::from_str(include_str!("router/agent-session-final.json")).unwrap();
        for (input, reply) in [(" ", json!("answer")), ("", Value::Null), ("", json!(" "))] {
            let mut bad = batch.clone();
            bad["turns"][0]["input"] = json!(input);
            bad["turns"][0]["reply"] = reply;
            assert!(send(&bad).await.0.is_client_error(), "{input:?}");
        }
        let (status, body) = send(&batch).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "claude_code")
            .unwrap()
            .unwrap();
        let saved: Vec<Value> = std::fs::read_to_string(dir.path().join(format!(
            "chronicle/20260804/{stream}/{}/claude_code_transcript.jsonl",
            body["segment"].as_str().unwrap()
        )))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[1]["text"], "The last unit fails: beep.h is missing.");
        assert_eq!(saved[1]["is_owner"], false);
        assert!(saved[1]["start"].is_string());
        assert_eq!(saved[1]["sent_at"], saved[0]["first_sent_at"]);
    }

    #[tokio::test]
    async fn overlapping_agent_batch_completes_old_receipt_on_original_device() {
        use sha2::{Digest, Sha256};
        let dir = root();
        let app = router(dir.path());
        let mut old: Value =
            serde_json::from_str(include_str!("router/agent-session.json")).unwrap();
        old["import"] = Value::Null;
        let send = async |cid: &str, batch: &Value| {
            let bytes = serde_json::to_vec(batch).unwrap();
            let name = format!(
                "agent_20260804-120000_300-{:x}.json",
                Sha256::digest(&bytes)
            );
            call_upload_as(&app,cid,json!({"day":"20260804","segment":"120000_300","source":"codex","files":[{"submitted":name}]}),&name,&bytes).await
        };
        let todo = dir.path().join("indexer/todo");
        std::fs::create_dir_all(todo.parent().unwrap()).unwrap();
        std::fs::write(&todo, b"blocked").unwrap();
        assert!(send(CID_A, &old).await.0.is_server_error());
        std::fs::remove_file(todo).unwrap();
        let mut overlap = old.clone();
        let mut second = old["turns"][0].clone();
        second["id"] = json!("e".repeat(64));
        second["input"] = json!("another input");
        overlap["turns"].as_array_mut().unwrap().push(second);
        assert_eq!(send(CID_B, &overlap).await.0, StatusCode::OK);
        for (cid, expected) in [(CID_A, "continue"), (CID_B, "another input")] {
            let stream = solstone_core_segment::lookup_stream(dir.path(), cid, "codex")
                .unwrap()
                .unwrap();
            let file = dir.path().join(format!(
                "chronicle/20260804/{stream}/120000_300/codex_transcript.jsonl"
            ));
            let data = std::fs::read_to_string(file).unwrap();
            assert_eq!(data.lines().count(), 3);
            assert_eq!(
                serde_json::from_str::<Value>(data.lines().last().unwrap()).unwrap()["text"],
                expected
            );
        }
    }
    #[tokio::test]
    async fn deleted_coding_segments_cannot_be_recovered_by_delivery() {
        use sha2::{Digest, Sha256};
        use solstone_core_removals::{Action, Page, Surface};
        for interrupted in [false, true] {
            let dir = root();
            let app = router(dir.path());
            let mut batch: Value =
                serde_json::from_str(include_str!("router/agent-session.json")).unwrap();
            let send = async |day: &str, batch: &Value| {
                let bytes = serde_json::to_vec(batch).unwrap();
                let name = format!("agent_{day}-120000_300-{:x}.json", Sha256::digest(&bytes));
                call_upload(&app,json!({"day":day,"segment":"120000_300","source":"codex","files":[{"submitted":name}]}),&name,&bytes).await
            };
            assert!(send("20261332", &batch).await.0.is_client_error());
            let todo = dir.path().join("indexer/todo");
            if interrupted {
                batch["import"] = Value::Null;
                std::fs::create_dir_all(todo.parent().unwrap()).unwrap();
                std::fs::write(&todo, b"blocked").unwrap();
            }
            assert_eq!(
                send("20260804", &batch).await.0.is_server_error(),
                interrupted
            );
            let stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "codex")
                .unwrap()
                .unwrap();
            let base = dir.path().join("chronicle/20260804").join(stream);
            let first = base.join("120000_300");
            let file = "codex_transcript.jsonl";
            let data = std::fs::read_to_string(first.join(file)).unwrap();
            let header: Value = serde_json::from_str(data.lines().next().unwrap()).unwrap();
            // Reproduce the segment removal marker left by the direct trash route.
            std::fs::remove_dir_all(&first).unwrap();
            std::fs::create_dir(&first).unwrap();
            std::fs::write(first.join("tombstone.json"), b"{}").unwrap();
            if interrupted {
                std::fs::remove_file(todo).unwrap();
            }
            assert_eq!(send("20260804", &batch).await.1["status"], "duplicate");
            let mut sync = batch.clone();
            sync["import"] = Value::Null;
            sync["turns"][0]["id"] = json!("f".repeat(64));
            let (status, reply) = send("20260804", &sync).await;
            assert_eq!(status, StatusCode::OK, "{reply}");
            let second = base.join(reply["segment"].as_str().unwrap());
            assert_ne!(first, second);
            if !interrupted {
                solstone_core_import::import_trash::Imports::new(
                    &solstone_core_retention::NoIndex,
                    &solstone_core_retention::made_from::NothingMade,
                )
                .trash(
                    dir.path(),
                    header["imported"]["id"].as_str().unwrap(),
                    Action::ImportDelete,
                    Surface::Web { page: Page::Import },
                )
                .unwrap();
            }
            assert!(!first.join(file).exists());
            assert!(second.join(file).is_file());
        }
    }

    #[tokio::test]
    async fn coding_import_cannot_be_trashed_between_write_and_publication() {
        use sha2::{Digest, Sha256};
        use solstone_core_removals::{Action, Page, Surface};
        let dir = root();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        let set_zone = |zone: &str| {
            use solstone_core_journal_config::{owner_zone, zone_name};
            std::fs::write(
                dir.path().join("config/journal.json"),
                json!({"identity":{"timezone":zone}}).to_string(),
            )
            .unwrap();
            assert_eq!(zone_name(&owner_zone(dir.path())), Some(zone));
        };
        set_zone("UTC");
        let app = router(dir.path());
        let mut batch: Value =
            serde_json::from_str(include_str!("router/agent-session.json")).unwrap();
        let send = async |batch: &Value| {
            let bytes = serde_json::to_vec(batch).unwrap();
            let name = format!(
                "agent_20260804-120000_300-{:x}.json",
                Sha256::digest(&bytes)
            );
            call_upload(&app,json!({"day":"20260804","segment":"120000_300","source":"codex","files":[{"submitted":name}]}),&name,&bytes).await
        };
        assert_eq!(send(&batch).await.0, StatusCode::OK);
        let stream = solstone_core_segment::lookup_stream(dir.path(), CID_A, "codex")
            .unwrap()
            .unwrap();
        let base = dir.path().join("chronicle/20260804").join(stream);
        let file = "codex_transcript.jsonl";
        let data = std::fs::read_to_string(base.join("120000_300").join(file)).unwrap();
        let header: Value = serde_json::from_str(data.lines().next().unwrap()).unwrap();
        let trash = || {
            solstone_core_import::import_trash::Imports::new(
                &solstone_core_retention::NoIndex,
                &solstone_core_retention::made_from::NothingMade,
            )
            .trash(
                dir.path(),
                header["imported"]["id"].as_str().unwrap(),
                Action::ImportDelete,
                Surface::Web { page: Page::Import },
            )
        };
        let todo = dir.path().join("indexer/todo");
        let held = dir.path().join("indexer/held");
        std::fs::rename(&todo, &held).unwrap();
        std::fs::write(&todo, b"blocked").unwrap();
        batch["turns"][0]["id"] = json!("3".repeat(64));
        assert!(send(&batch).await.0.is_server_error());
        assert!(base.join("120000_301").join(file).is_file());
        assert!(trash().is_err());
        std::fs::remove_file(&todo).unwrap();
        std::fs::rename(held, todo).unwrap();
        set_zone("Pacific/Auckland");
        assert_eq!(send(&batch).await.0, StatusCode::OK);
        trash().unwrap();
        assert_eq!(send(&batch).await.1["status"], "duplicate");
        for key in ["120000_300", "120000_301"] {
            assert!(!base.join(key).join(file).exists());
        }
    }
    async fn upload_terminal_sessions(app: &axum::Router, sessions: usize) -> (StatusCode, Value) {
        let mut names = vec!["112409_desktop_activity.jsonl".to_owned()];
        names.extend((0..sessions).map(|index| format!("tmux_session{index}_screen.jsonl")));
        let files = Value::Array(names.iter().map(|name| json!({"submitted":name})).collect());
        let mut encoded = envelope("20260804", "112409_300", files);
        encoded["source"] = json!("tmux");
        let encoded = encoded.to_string();
        let mut parts = vec![("envelope".to_owned(), None, encoded.into_bytes(), 0)];
        for name in &names {
            parts.push(("files".to_owned(), Some(name.clone()), b"{}\n".to_vec(), 1));
        }
        let refs: Vec<_> = parts
            .iter()
            .map(|(name, filename, bytes, headers)| {
                (
                    name.as_str(),
                    filename.as_deref(),
                    bytes.as_slice(),
                    *headers,
                )
            })
            .collect();
        let (content_type, body) = multipart_parts(&refs);
        call(
            app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await
    }

    #[tokio::test]
    async fn a_terminal_segment_with_many_sessions_goes_in() {
        let dir = root();
        let app = router(dir.path());
        let (status, body) = upload_terminal_sessions(&app, 12).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn excess_multipart_files_have_their_own_refusal() {
        let dir = root();
        let app = router(dir.path());
        assert_eq!(
            upload_terminal_sessions(&app, MAX_FILES).await.1["reason_code"],
            "multipart_too_many_files"
        );
    }

    #[tokio::test]
    async fn excess_multipart_parts_have_their_own_refusal() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let encoded =
            envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}])).to_string();
        let mut parts = vec![
            ("envelope".to_owned(), None, encoded.into_bytes(), 0),
            (
                "files".to_owned(),
                Some("audio.flac".to_owned()),
                b"x".to_vec(),
                1,
            ),
        ];
        for _ in 0..MAX_PARTS - 1 {
            parts.push(("ignored".to_owned(), None, b"x".to_vec(), 0));
        }
        let refs: Vec<_> = parts
            .iter()
            .map(|(name, filename, bytes, headers)| {
                (
                    name.as_str(),
                    filename.as_deref(),
                    bytes.as_slice(),
                    *headers,
                )
            })
            .collect();
        let (content_type, body) = multipart_parts(&refs);
        assert_eq!(
            call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                Some("3"),
                &[]
            )
            .await
            .1["reason_code"],
            "multipart_too_many_parts"
        );
    }

    #[tokio::test]
    async fn oversized_filename_has_its_own_refusal() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let name = "a".repeat(129);
        let encoded = envelope("20260804", "120002_1", json!([{"submitted":name}])).to_string();
        let (content_type, body) = multipart_parts(&[
            ("envelope", None, encoded.as_bytes(), 0),
            ("files", Some(&name), b"x", 1),
        ]);
        assert_eq!(
            call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                Some("3"),
                &[]
            )
            .await
            .1["reason_code"],
            "multipart_filename_too_long"
        );
    }

    #[tokio::test]
    async fn excess_multipart_headers_have_their_own_refusal() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let encoded =
            envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}])).to_string();
        let (content_type, body) = multipart_parts(&[
            ("envelope", None, encoded.as_bytes(), 16),
            ("files", Some("audio.flac"), b"x", 1),
        ]);
        assert_eq!(
            call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                Some("3"),
                &[]
            )
            .await
            .1["reason_code"],
            "multipart_too_many_headers"
        );
    }

    #[tokio::test]
    async fn collision_preserves_original_content_and_remaps_segment() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, request.clone(), "audio.flac", b"first")
                .await
                .1["status"],
            "ok"
        );
        let (_, body) = call_upload(&app, request, "audio.flac", b"second").await;
        assert_eq!(body["status"], "collision");
        assert_ne!(body["segment"], body["segment_original"]);
        assert_eq!(
            fs::read(root.join("chronicle/20260804/device/120000_1/audio.flac")).unwrap(),
            b"first"
        );
        assert_eq!(
            fs::read(
                root.join("chronicle/20260804/device")
                    .join(body["segment"].as_str().unwrap())
                    .join("audio.flac")
            )
            .unwrap(),
            b"second"
        );
        let remapped = body["segment"].as_str().unwrap();
        let stream_record: Value =
            serde_json::from_str(&fs::read_to_string(root.join("streams/device.json")).unwrap())
                .unwrap();
        assert_eq!(
            stream_record["seq"], 2,
            "the collision-remapped write is not a duplicate, so it advances the chain"
        );
        assert_eq!(
            stream_record["last_segment"], remapped,
            "the chain must advance for the segment that actually received the write, not the \
             originally requested one"
        );
        let marker: Value = serde_json::from_str(
            &fs::read_to_string(
                root.join("chronicle/20260804/device")
                    .join(remapped)
                    .join("stream.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(marker["seq"], 2);
        assert_eq!(marker["prev_day"], "20260804");
        assert_eq!(marker["prev_segment"], "120000_1");
        let (_, segments) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        let remapped_item = segments["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["key"] == remapped)
            .expect("remapped item present");
        assert_eq!(remapped_item["files"][0]["name"], "audio.flac");
    }

    #[tokio::test]
    async fn sidecar_conflict_is_distinct_from_media_collision() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac"},{"submitted":"notes.json"}]),
        );
        let raw = request.to_string();
        let (content_type, body) = multipart_parts(&[
            ("envelope", None, raw.as_bytes(), 0),
            ("files", Some("audio.flac"), b"sound", 1),
            ("files", Some("notes.json"), b"one", 1),
        ]);
        assert_eq!(
            call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                Some("3"),
                &[]
            )
            .await
            .1["status"],
            "ok"
        );
        let raw = request.to_string();
        let (content_type, body) = multipart_parts(&[
            ("envelope", None, raw.as_bytes(), 0),
            ("files", Some("audio.flac"), b"sound", 1),
            ("files", Some("notes.json"), b"two", 1),
        ]);
        let (status, body) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["status"], "conflict");
        assert_eq!(body["reason_code"], "content_conflict");
    }

    #[tokio::test]
    async fn localhost_and_bearer_headers_do_not_supply_identity() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        let (content_type, body) = multipart(request.clone(), "audio.flac", b"sound");
        let (status, body) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            AccessBasis::Localhost,
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "linked_device_required");
        let (content_type, body) = multipart(request, "audio.flac", b"sound");
        let (status, body) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(CID_A),
            Some("3"),
            &[
                ("Authorization", "Bearer spoofed"),
                ("X-Solstone-Observer", "spoofed"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
        let event: Value = serde_json::from_str(
            &fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(event["cid"], CID_A);
        let (_, read_body) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            AccessBasis::Localhost,
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(read_body["reason_code"], "linked_device_required");
    }

    #[tokio::test]
    async fn legacy_fields_and_protocol_versions_are_refused() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        for (field, code) in [
            ("stream", "legacy_stream_field"),
            ("observer", "legacy_observer_field"),
        ] {
            let mut request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
            request
                .as_object_mut()
                .unwrap()
                .insert(field.to_owned(), json!("legacy"));
            let (status, body) = call_upload(&app, request, "audio.flac", b"sound").await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["reason_code"], code);
        }
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        for (version, code, status) in [
            (None, "protocol_version_required", StatusCode::BAD_REQUEST),
            (
                Some("three"),
                "protocol_version_malformed",
                StatusCode::BAD_REQUEST,
            ),
            (
                Some("2"),
                "protocol_version_legacy",
                StatusCode::UPGRADE_REQUIRED,
            ),
            (
                Some("4"),
                "protocol_version_future",
                StatusCode::UPGRADE_REQUIRED,
            ),
        ] {
            let (content_type, body) = multipart(request.clone(), "audio.flac", b"sound");
            let (actual, body) = call(
                &app,
                "POST",
                "/app/devices/ingest",
                Some(content_type),
                body,
                basis(CID_A),
                version,
                &[],
            )
            .await;
            assert_eq!(actual, status);
            assert_eq!(body["reason_code"], code);
        }
    }

    #[tokio::test]
    async fn identity_is_independent_for_each_request() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        for (cid, day, segment) in [
            (CID_A, "20260804", "120000_1"),
            (CID_B, "20260805", "120001_1"),
        ] {
            let request = envelope(day, segment, json!([{"submitted":"audio.flac"}]));
            let (content_type, body) = multipart(request, "audio.flac", b"sound");
            assert_eq!(
                call(
                    &app,
                    "POST",
                    "/app/devices/ingest",
                    Some(content_type),
                    body,
                    basis(cid),
                    Some("3"),
                    &[]
                )
                .await
                .1["status"],
                "ok"
            );
        }
        let first =
            fs::read_to_string(root.join("chronicle/20260804/device/120000_1/events.jsonl"))
                .unwrap();
        let second_stream = solstone_core_segment::lookup_stream(&root, CID_B, "")
            .unwrap()
            .expect("second device has its own stream");
        assert_ne!(second_stream, "device");
        let second = fs::read_to_string(root.join(format!(
            "chronicle/20260805/{second_stream}/120001_1/events.jsonl"
        )))
        .unwrap();
        assert!(first.contains(CID_A));
        assert!(!first.contains(CID_B));
        assert!(second.contains(CID_B));
        assert!(!second.contains(CID_A));
    }

    #[tokio::test]
    async fn read_routes_return_event_provenance_and_present_custody() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let request = envelope(
            "20260804",
            "120000_1",
            json!([{"submitted":"audio.flac","forward":{"version":1}}]),
        );
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.1["status"],
            "ok"
        );
        let (_, segments) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        let file = &segments["items"][0]["files"][0];
        assert_eq!(file["name"], "audio.flac");
        assert!(file.get("submitted_name").is_none());
        assert_eq!(file["size"], 5);
        assert!(file["sha256"].is_string());
        assert_eq!(file["status"], "present");
        let (status, refusal) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            None,
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(refusal["reason_code"], "protocol_version_required");
    }

    #[tokio::test]
    async fn malformed_receipt_refuses_segments_read_and_manifest_routes_are_not_found() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let request = envelope("20260804", "120000_1", json!([{"submitted":"audio.flac"}]));
        assert_eq!(
            call_upload(&app, request, "audio.flac", b"sound").await.1["status"],
            "ok"
        );
        // Simulate the event log becoming malformed after a valid write, so
        // the bound stream directory it lives under genuinely exists.
        fs::write(
            root.join("chronicle/20260804/device/120000_1/events.jsonl"),
            "{\"record_type\":\"device_ingest\"}\n",
        )
        .unwrap();
        for path in [
            "/app/devices/ingest/manifest",
            "/app/devices/ingest/manifest/20260804",
        ] {
            let (status, _) = call(
                &app,
                "GET",
                path,
                None,
                Vec::new(),
                basis(CID_A),
                Some("3"),
                &[],
            )
            .await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        }
        let (status, refusal) = call(
            &app,
            "GET",
            "/app/devices/ingest/segments/20260804",
            None,
            Vec::new(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(refusal["reason_code"], "journal_read_failed");
    }

    #[tokio::test]
    async fn shared_connection_limit_rejects_oversized_declared_body() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let (server, mut client) = tokio::io::duplex(128 * 1024);
        let task = tokio::spawn(async move {
            serve_connection(server, router(&root), basis(CID_A), &mux_builder())
                .await
                .unwrap();
        });
        let request = format!(
            "POST /app/devices/ingest HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            super::CONNECTION_BODY_LIMIT + 1
        );
        client.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        client.read_to_end(&mut response).await.unwrap();
        task.await.unwrap();
        assert!(
            String::from_utf8(response)
                .unwrap()
                .starts_with("HTTP/1.1 413")
        );
    }

    fn recorded_rejection(root: &Path, cid: &str) -> Option<String> {
        match read_device_activity(&root.join("link/devices.json")) {
            DeviceActivityRead::Present(activity) => activity
                .get(cid)
                .and_then(|activity| activity.ingest_rejection.as_ref())
                .map(|rejection| rejection.reason_code.clone()),
            DeviceActivityRead::Missing => None,
            other => panic!("device activity unreadable: {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_upload_cut_off_mid_body_records_no_rejection() {
        let _capture = ACTIVITY_LOG_CAPTURE.lock().await;
        // A phone whose connection drops partway through an upload keeps the
        // segment and sends it again. Recording that as a rejection marked the
        // device as failing to reach the journal until its next upload landed,
        // overnight when the phone then slept.
        let dir = root();
        let root = dir.path().to_path_buf();
        clear_activity_logs();
        let (content_type, body) = multipart(json!({}), "audio.flac", &[7u8; 4096]);
        let (server, mut client) = tokio::io::duplex(128 * 1024);
        let served_root = root.clone();
        let task = tokio::spawn(async move {
            // The connection ends early, so serving it is allowed to fail.
            let _ =
                serve_connection(server, router(&served_root), basis(CID_A), &mux_builder()).await;
        });
        let head = format!(
            "POST /app/devices/ingest HTTP/1.1\r\nHost: localhost\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nX-Solstone-Protocol-Version: 3\r\nConnection: close\r\n\r\n",
            body.len()
        );
        client.write_all(head.as_bytes()).await.unwrap();
        client.write_all(&body[..body.len() / 2]).await.unwrap();
        client.shutdown().await.unwrap();
        let mut response = Vec::new();
        let _ = client.read_to_end(&mut response).await;
        task.await.unwrap();

        assert_eq!(recorded_rejection(&root, CID_A), None);
        assert!(
            ACTIVITY_LOGGER
                .messages
                .lock()
                .unwrap()
                .iter()
                .any(|message| message == &format!("ingest_body_incomplete cid={CID_A}"))
        );
    }

    #[tokio::test]
    async fn a_complete_body_with_a_truncated_multipart_is_still_a_rejection() {
        // The negative control: every byte the device sent arrived, and what it
        // sent is not a whole multipart body. That is a device defect the owner
        // should see.
        let dir = root();
        let root = dir.path().to_path_buf();
        let app = router(&root);
        let (content_type, body) = multipart(json!({}), "audio.flac", &[7u8; 4096]);
        let truncated = body[..body.len() / 2].to_vec();

        let (status, refusal) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            truncated,
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(refusal["reason_code"], "multipart_malformed");
        assert_eq!(
            recorded_rejection(&root, CID_A).as_deref(),
            Some("multipart_malformed")
        );
    }

    #[test]
    fn named_bind_conflict_keeps_foreign_stream_refusal() {
        let error =
            crate::stream_identity::map_named_bind(Err(SegmentError::StreamBindingConflict {
                name: "device".to_owned(),
            }))
            .expect_err("foreign stream binding is refused");
        assert_eq!(error.0, crate::model::ReasonCode::ForeignStreamBinding);
        assert_eq!(error.1, StatusCode::CONFLICT);
    }

    #[test]
    fn named_bind_input_keeps_malformed_evidence_refusal() {
        let error = crate::stream_identity::map_named_bind(Err(SegmentError::StreamInput(
            "invalid stream component",
        )))
        .expect_err("invalid named stream input is refused");
        assert_eq!(error.0, crate::model::ReasonCode::MalformedEvidenceRow);
        assert_eq!(error.1, StatusCode::CONFLICT);
    }

    #[test]
    fn stream_kind_identifies_browser_vs_observed() {
        assert_eq!(
            super::stream_kind("browser"),
            solstone_core_segment::Kind::Browser
        );
        assert_eq!(
            super::stream_kind("mic"),
            solstone_core_segment::Kind::Observed
        );
        assert_eq!(
            super::stream_kind(""),
            solstone_core_segment::Kind::Observed
        );
    }

    #[test]
    fn parse_envelope_validates_browser_jsonl_content() {
        use super::RawFile;
        use crate::model::ReasonCode;
        let envelope_json = r#"{
            "day": "20260804",
            "segment": "120000_10",
            "source": "browser",
            "files": [
                {"submitted": "browser_pages.jsonl"}
            ]
        }"#;

        // Valid browser JSONL
        let valid_payload =
            "{\"t\":\"segment_start\",\"ts\":1700000000,\"blocks\":[{\"text\":\"hello\"}]}\n";
        let raw_files = vec![RawFile {
            filename: "browser_pages.jsonl".to_owned(),
            bytes: valid_payload.as_bytes().to_vec(),
        }];
        let parsed = super::parse_envelope(envelope_json.to_owned(), raw_files);
        assert!(parsed.is_ok());

        // Invalid browser JSONL (empty)
        let raw_files_empty = vec![RawFile {
            filename: "browser_pages.jsonl".to_owned(),
            bytes: Vec::new(),
        }];
        let err = super::parse_envelope(envelope_json.to_owned(), raw_files_empty)
            .expect_err("empty browser_pages.jsonl rejected");
        assert_eq!(err.0, ReasonCode::BrowserRecordInvalid);

        // Invalid browser JSONL (malformed record)
        let raw_files_bad = vec![RawFile {
            filename: "browser_pages.jsonl".to_owned(),
            bytes: b"{\"t\":1700000000}\n".to_vec(),
        }];
        let err = super::parse_envelope(envelope_json.to_owned(), raw_files_bad)
            .expect_err("bad browser_pages.jsonl rejected");
        assert_eq!(err.0, ReasonCode::BrowserRecordInvalid);

        // Non-browser JSONL is not validated by browser schema
        let non_browser_envelope = r#"{
            "day": "20260804",
            "segment": "120000_10",
            "source": "other",
            "files": [
                {"submitted": "notes.jsonl"}
            ]
        }"#;
        let non_browser_files = vec![RawFile {
            filename: "notes.jsonl".to_owned(),
            bytes: b"{\"arbitrary\": 123}\n".to_vec(),
        }];
        let parsed = super::parse_envelope(non_browser_envelope.to_owned(), non_browser_files);
        assert!(parsed.is_ok());
    }

    #[test]
    fn browser_envelope_admission_checks_all_files_and_preserves_bytes() {
        let valid = b"{\"t\":\"segment_start\",\"ts\":1000,\"blocks\":[{\"text\":\"synthetic content\"}]}\n".to_vec();
        let mut malformed_second = valid.clone();
        malformed_second.extend_from_slice(b"{broken\n");
        let invalid = vec![
            vec![0xff],
            b"{broken\n".to_vec(),
            b"[]\n".to_vec(),
            b"{}\n".to_vec(),
            b"{\"t\":\"unknown\",\"ts\":1}\n".to_vec(),
            serde_json::to_vec(&serde_json::json!({"t":"segment_start", "ts":1,
                "blocks":vec![serde_json::json!({"text":"x"});1501]}))
            .unwrap(),
            serde_json::to_vec(&serde_json::json!({"t":"segment_start", "ts":1,
                "blocks":[{"text":"x".repeat(2002)}]}))
            .unwrap(),
            malformed_second,
        ];
        for source in ["browser", "screen"] {
            let envelope = serde_json::json!({
                "day":"20260804", "segment":"120000_10", "source":source,
                "files":[{"submitted":"notes.jsonl"},{"submitted":"browser_pages.jsonl"}]
            })
            .to_string();
            let files = |payload: Vec<u8>| {
                vec![
                    super::RawFile {
                        filename: "notes.jsonl".into(),
                        bytes: b"arbitrary sibling bytes".to_vec(),
                    },
                    super::RawFile {
                        filename: "browser_pages.jsonl".into(),
                        bytes: payload,
                    },
                ]
            };
            let accepted = super::parse_envelope(envelope.clone(), files(valid.clone())).unwrap();
            assert_eq!(accepted.source, source);
            assert_eq!(accepted.files[1].bytes, valid);
            for payload in &invalid {
                let error =
                    super::parse_envelope(envelope.clone(), files(payload.clone())).unwrap_err();
                assert_eq!(error.0, crate::model::ReasonCode::BrowserRecordInvalid);
                assert!(!error.1.contains("synthetic content"));
            }
            let error = super::parse_envelope(envelope, files(invalid.last().unwrap().clone()))
                .unwrap_err();
            assert!(error.1.contains("row=2"));
        }
    }

    mod calendar_admission {
        use sha2::Digest;

        use super::super::{Envelope, RawFile, parse_envelope};
        use crate::model::ReasonCode;

        pub(super) const GOLDEN: &str =
            include_str!("../../../fixtures/calendar_notes/golden.jsonl");

        pub(super) fn golden(index: usize) -> &'static str {
            GOLDEN.lines().nth(index).unwrap()
        }

        /// A device's file for these lines, named by its digest.
        pub(super) fn calendar_file(lines: &[&str]) -> (String, Vec<u8>) {
            let mut bytes = lines.join("\n").into_bytes();
            bytes.push(b'\n');
            (
                format!("calendar_{:x}.jsonl", sha2::Sha256::digest(&bytes)),
                bytes,
            )
        }

        fn parse(
            source: &str,
            day: &str,
            segment: &str,
            name: &str,
            bytes: &[u8],
        ) -> Result<Envelope, (ReasonCode, String)> {
            let envelope = serde_json::json!({
                "day": day, "segment": segment, "source": source,
                "files": [{"submitted": name}],
            })
            .to_string();
            parse_envelope(
                envelope,
                vec![RawFile {
                    filename: name.to_owned(),
                    bytes: bytes.to_vec(),
                }],
            )
            .map_err(|(code, detail, _)| (code, detail))
        }

        #[test]
        fn each_golden_line_is_admitted_from_the_calendar_source_as_sent() {
            for (index, day, segment) in [
                (0, "20261019", "094000_300"),
                (1, "20261020", "163000_300"),
                (2, "20261020", "163000_300"),
                (3, "20261020", "163000_300"),
                (4, "20261022", "080500_300"),
            ] {
                let (name, bytes) = calendar_file(&[golden(index)]);
                let envelope = parse("calendar", day, segment, &name, &bytes).unwrap();
                assert_eq!(envelope.source, "calendar");
                assert_eq!(envelope.files[0].submitted, name);
                assert_eq!(envelope.files[0].bytes, bytes);
            }
            let (name, bytes) = calendar_file(&[golden(1), golden(2), golden(3)]);
            assert!(parse("calendar", "20261020", "163000_300", &name, &bytes).is_ok());
        }

        #[test]
        fn calendar_files_and_the_calendar_source_go_only_together() {
            let (name, bytes) = calendar_file(&[golden(0)]);
            for (source, file, expected) in [
                ("calendar", name.as_str(), None),
                (
                    "audio",
                    name.as_str(),
                    Some(ReasonCode::CalendarNoteInvalid),
                ),
                ("", name.as_str(), Some(ReasonCode::CalendarNoteInvalid)),
                (
                    "calendar",
                    "notes.jsonl",
                    Some(ReasonCode::CalendarNoteInvalid),
                ),
                (
                    "calendar",
                    "audio.flac",
                    Some(ReasonCode::CalendarNoteInvalid),
                ),
                ("audio", "notes.jsonl", None),
            ] {
                let outcome = parse(source, "20261019", "094000_300", file, &bytes);
                assert_eq!(
                    outcome.err().map(|error| error.0),
                    expected,
                    "{source} {file}"
                );
            }
        }

        #[test]
        fn one_invalid_note_refuses_the_whole_file_with_the_registered_reason() {
            let wrong_type =
                golden(0).replace(r#""attendees":[{"#, r#""attendees":"x","ignored":[{"#);
            let bad_v = golden(2).replace(r#""v":1"#, r#""v":2"#);
            let shifted = golden(1).replace("16:30:00-06:00", "16:35:00-06:00");
            for lines in [
                vec![golden(1), golden(2), bad_v.as_str()],
                vec![golden(1), shifted.as_str()],
                vec![wrong_type.as_str()],
            ] {
                let day = if lines[0].contains("2026-10-19") {
                    "20261019"
                } else {
                    "20261020"
                };
                let segment = if day == "20261019" {
                    "094000_300"
                } else {
                    "163000_300"
                };
                let (name, bytes) = calendar_file(&lines);
                let error = parse("calendar", day, segment, &name, &bytes).unwrap_err();
                assert_eq!(error.0, ReasonCode::CalendarNoteInvalid);
                assert_eq!(error.0.as_str(), "calendar_note_invalid");
                assert!(!error.1.is_empty());
            }
            // An empty file or a name that is not the contract's is refused too.
            let (empty_name, _) = calendar_file(&[]);
            let empty = parse("calendar", "20261019", "094000_300", &empty_name, b"");
            assert_eq!(empty.unwrap_err().0, ReasonCode::CalendarNoteInvalid);
            let (_, bytes) = calendar_file(&[golden(0)]);
            let misnamed = parse(
                "calendar",
                "20261019",
                "094000_300",
                "calendar_1.jsonl",
                &bytes,
            );
            assert_eq!(misnamed.unwrap_err().0, ReasonCode::CalendarNoteInvalid);
        }
        #[test]
        fn a_file_off_the_grid_or_over_its_limits_is_refused() {
            let (name, bytes) = calendar_file(&[golden(0)]);
            assert!(parse("calendar", "20261019", "094000_300", &name, &bytes).is_ok());
            for segment in ["094100_300", "093500_600", "094000_60"] {
                let error = parse("calendar", "20261019", segment, &name, &bytes).unwrap_err();
                assert_eq!(error.0, ReasonCode::CalendarNoteInvalid, "{segment}");
            }
            let lines = (0..5_001)
                .map(|index| {
                    golden(2).replace(
                        "48fa6175-2399-3bac-960a-fff947563ba7",
                        &format!("event-{index:05}"),
                    )
                })
                .collect::<Vec<_>>();
            let refs = lines.iter().map(String::as_str).collect::<Vec<_>>();
            let (name, bytes) = calendar_file(&refs);
            let error = parse("calendar", "20261020", "163000_300", &name, &bytes).unwrap_err();
            assert_eq!(error.0, ReasonCode::CalendarNoteInvalid);
            let (name, bytes) = calendar_file(&refs[..5_000]);
            assert!(parse("calendar", "20261020", "163000_300", &name, &bytes).is_ok());
            let notes = "x".repeat(1_100_000);
            let big = (0..8)
                .map(|index| {
                    lines[index].replace(r#""notes":null"#, &format!(r#""notes":"{notes}""#))
                })
                .collect::<Vec<_>>();
            let refs = big.iter().map(String::as_str).collect::<Vec<_>>();
            let (name, bytes) = calendar_file(&refs);
            assert!(bytes.len() > 8 * 1024 * 1024);
            let error = parse("calendar", "20261020", "163000_300", &name, &bytes).unwrap_err();
            assert_eq!(error.0, ReasonCode::CalendarNoteInvalid);
        }
    }

    // What the calendar source already took in is not written again.
    mod calendar_resend {
        use super::calendar_admission::{calendar_file, golden};
        use super::*;

        /// A golden line with some fields changed, keeping its key order.
        fn noted(index: usize, changes: Value) -> String {
            let Value::Object(mut record) = serde_json::from_str::<Value>(golden(index)).unwrap()
            else {
                panic!("golden line is an object");
            };
            for (key, value) in changes.as_object().unwrap() {
                record.insert(key.clone(), value.clone());
            }
            Value::Object(record).to_string()
        }

        fn upload(day: &str, segment: &str, source: &str, name: &str) -> Value {
            json!({"day": day, "segment": segment, "source": source, "files": [{"submitted": name}]})
        }

        /// Every calendar note file in the chronicle, by its journal key.
        fn calendar_files(root: &Path) -> Vec<String> {
            fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
                let Ok(entries) = fs::read_dir(dir) else {
                    return;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, base, out);
                    } else if path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            name.starts_with("calendar_") && name.ends_with(".jsonl")
                        })
                    {
                        let relative = path.strip_prefix(base).unwrap();
                        out.push(
                            relative
                                .iter()
                                .map(|part| part.to_str().unwrap())
                                .collect::<Vec<_>>()
                                .join("/"),
                        );
                    }
                }
            }
            let mut files = Vec::new();
            walk(&root.join("chronicle"), &root.join("chronicle"), &mut files);
            files.sort();
            files
        }

        // A phone paired again sends its calendar again, noticed at a new
        // moment and from a new stream. The journal already has every event.
        #[tokio::test]
        async fn a_resend_of_events_the_journal_has_writes_nothing() {
            let dir = root();
            let root = dir.path();
            let app = router(root);
            let first = [golden(1), golden(2)];
            let (name, bytes) = calendar_file(&first);
            let (status, body) = call_upload(
                &app,
                upload("20261020", "163000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok");

            let later = json!({"change": "added", "changed_at": "2026-11-02T10:01:00-07:00"});
            let again = [noted(1, later.clone()), noted(2, later)];
            let again = again.iter().map(String::as_str).collect::<Vec<_>>();
            let (resent, resent_bytes) = calendar_file(&again);
            let (status, body) = call_upload_as(
                &app,
                CID_B,
                upload("20261102", "100000_300", "calendar", &resent),
                &resent,
                &resent_bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "duplicate", "{body}");
            let descriptor = &body["file_descriptors"][0];
            assert_eq!(descriptor["submitted"], resent.as_str());
            assert_eq!(descriptor["disposition"], "already_held");
            assert_eq!(descriptor["size"], resent_bytes.len() as u64);
            assert_eq!(
                descriptor["sha256"],
                format!("{:x}", sha2::Sha256::digest(&resent_bytes))
            );
            assert_eq!(
                calendar_files(root),
                vec![format!("20261020/device_calendar/163000_300/{name}")]
            );
            assert!(!root.join("chronicle/20261102").exists());
        }

        #[tokio::test]
        async fn a_resend_keeps_only_the_events_that_changed() {
            let dir = root();
            let root = dir.path();
            let app = router(root);
            let (name, bytes) = calendar_file(&[golden(1), golden(2)]);
            let (status, body) = call_upload(
                &app,
                upload("20261020", "163000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");

            let at = "2026-11-02T10:01:00-07:00";
            let moved = noted(1, json!({"changed_at": at, "location": "room 9"}));
            let same = noted(2, json!({"changed_at": at}));
            let (resent, resent_bytes) = calendar_file(&[&moved, &same]);
            let (status, body) = call_upload_as(
                &app,
                CID_B,
                upload("20261102", "100000_300", "calendar", &resent),
                &resent,
                &resent_bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok", "{body}");
            let descriptor = &body["file_descriptors"][0];
            assert_eq!(descriptor["submitted"], resent.as_str());
            assert_eq!(descriptor["disposition"], "written");
            assert_eq!(descriptor["size"], resent_bytes.len() as u64);
            assert_eq!(
                descriptor["sha256"],
                format!("{:x}", sha2::Sha256::digest(&resent_bytes))
            );
            let written = descriptor["written"].as_str().unwrap().to_owned();
            let stored = calendar_files(root)
                .into_iter()
                .find(|file| file.starts_with("20261102/"))
                .expect("the changed event is kept");
            assert!(stored.ends_with(&written), "{stored} {written}");
            assert_eq!(
                fs::read_to_string(root.join("chronicle").join(&stored)).unwrap(),
                format!("{moved}\n")
            );
        }

        // A journal that took in calendar notes before it kept a record of
        // them still answers a resend as already held.
        #[tokio::test]
        async fn a_journal_from_before_the_record_knows_its_events() {
            let dir = root();
            let root = dir.path();
            let app = router(root);
            let (name, bytes) = calendar_file(&[golden(0)]);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            fs::remove_dir_all(root.join("config/calendar")).unwrap();

            let again = noted(0, json!({"changed_at": "2026-11-02T10:01:00-07:00"}));
            let (resent, resent_bytes) = calendar_file(&[&again]);
            let (status, body) = call_upload_as(
                &app,
                CID_B,
                upload("20261102", "100000_300", "calendar", &resent),
                &resent,
                &resent_bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "duplicate", "{body}");
            assert_eq!(calendar_files(root).len(), 1);
        }

        // An event the owner deleted from the journal stays deleted when the
        // phone sends it again unchanged.
        #[tokio::test]
        async fn a_resend_does_not_bring_back_a_deleted_event() {
            let dir = root();
            let root = dir.path();
            let app = router(root);
            let (name, bytes) = calendar_file(&[golden(0)]);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            fs::remove_dir_all(root.join("chronicle/20261019/device_calendar/094000_300")).unwrap();

            let again = noted(0, json!({"changed_at": "2026-11-02T10:01:00-07:00"}));
            let (resent, resent_bytes) = calendar_file(&[&again]);
            let (status, body) = call_upload_as(
                &app,
                CID_B,
                upload("20261102", "100000_300", "calendar", &resent),
                &resent,
                &resent_bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "duplicate", "{body}");
            assert!(calendar_files(root).is_empty());
        }
    }

    #[cfg(feature = "full-tests")]
    mod calendar_ingest {
        use super::calendar_admission::{calendar_file, golden};
        use super::*;
        use solstone_core_callosum::{CallosumConnectionPhase, CallosumReceiveEvent};

        /// The last value keeps the Windows pipe registration for `socket`
        /// alive; it ends when dropped, so callers hold it for the whole test.
        async fn listening_peer(
            root: &Path,
        ) -> (
            CallosumSocketServer,
            CallosumSocketConnection,
            Box<dyn std::any::Any>,
        ) {
            let socket = root.join("health/callosum.sock");
            #[cfg(windows)]
            let namespace: Box<dyn std::any::Any> = Box::new(
                solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket),
            );
            #[cfg(not(windows))]
            let namespace: Box<dyn std::any::Any> = Box::new(());
            let server = CallosumSocketServer::bind(&socket).await.unwrap();
            let mut peer = CallosumSocketConnection::new(&socket, Map::new());
            peer.start();
            wait_for_callosum_client(&server).await;
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    match peer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => break,
                        Some(CallosumReceiveEvent::Continuity { .. }) => {}
                        event => panic!("peer not ready: {event:?}"),
                    }
                }
            })
            .await
            .expect("peer connected");
            (server, peer, namespace)
        }

        async fn no_processing_event(peer: &mut CallosumSocketConnection) {
            let waited =
                tokio::time::timeout(Duration::from_millis(300), next_observing(peer)).await;
            assert!(waited.is_err(), "unexpected processing event");
        }

        fn upload(day: &str, segment: &str, source: &str, name: &str) -> Value {
            json!({"day": day, "segment": segment, "source": source, "files": [{"submitted": name}]})
        }

        fn chronicle_files(root: &Path) -> Vec<String> {
            fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
                let Ok(entries) = fs::read_dir(dir) else {
                    return;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, base, out);
                    } else {
                        // Journal keys use '/' on every platform.
                        let relative = path.strip_prefix(base).unwrap();
                        out.push(
                            relative
                                .iter()
                                .map(|part| part.to_str().unwrap())
                                .collect::<Vec<_>>()
                                .join("/"),
                        );
                    }
                }
            }
            let mut files = Vec::new();
            walk(&root.join("chronicle"), &root.join("chronicle"), &mut files);
            files.sort();
            files
        }

        #[tokio::test]
        async fn a_calendar_file_is_kept_as_sent_and_queued_for_search_with_no_processing_event() {
            let dir = root();
            let root = dir.path();
            let (server, mut peer, _namespace) = listening_peer(root).await;
            let app = api_router(root);
            let (name, bytes) = calendar_file(&[golden(0)]);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok");
            let stored = format!("20261019/device_calendar/094000_300/{name}");
            assert_eq!(
                fs::read(root.join("chronicle").join(&stored)).unwrap(),
                bytes
            );
            let keys = solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys;
            assert_eq!(keys, vec![stored.clone()]);
            no_processing_event(&mut peer).await;
            // The day is not marked as changed.
            assert!(!stream_marker_path(root, "20261019").exists());
            // Nothing derived from the note is written to the chronicle.
            let files = chronicle_files(root);
            assert!(
                files.iter().all(|file| !file.contains("/talents/")),
                "{files:?}"
            );
            assert_eq!(
                files
                    .iter()
                    .filter(|file| file.contains("/calendar_") && file.ends_with(".jsonl"))
                    .count(),
                1,
                "{files:?}"
            );

            // The twin: a capture upload on the same day still asks for
            // processing and marks the day.
            let (status, body) = call_upload(
                &app,
                upload("20261019", "100000_300", "audio", "audio.flac"),
                "audio.flac",
                b"sound",
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let observed = next_observing(&mut peer).await;
            assert_eq!(observed.extra["source"], "audio");
            assert_eq!(stream_marker_generation(root, "20261019"), 1);
            peer.stop().await;
            server.stop().await;
        }

        #[tokio::test]
        async fn an_earlier_day_arrives_as_history_and_today_as_it_happens() {
            use sha2::Digest as _;
            let dir = root();
            let root = dir.path();
            let (server, mut peer, _namespace) = listening_peer(root).await;
            let app = api_router(root);
            let text = "words\n";
            let line = format!(
                "{}\n",
                json!({"v":1,"change":"changed","vault":"Notes","path":"a.md","previous_path":null,
                       "changed_at":"2026-10-19T09:42:10-07:00","observed_at":"2026-10-19T09:42:10-07:00",
                       "text":text,"content_hash":format!("{:x}", sha2::Sha256::digest(text.as_bytes()))})
            );
            let name = format!("obsidian_{:x}.jsonl", sha2::Sha256::digest(line.as_bytes()));
            let bytes = line.into_bytes();
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let observed = next_observing(&mut peer).await;
            assert_eq!(observed.extra["batch"], true);
            assert_eq!(stream_marker_generation(root, "20261019"), 1);
            peer.stop().await;
            server.stop().await;
        }

        #[tokio::test]
        async fn the_window_is_read_in_each_note_s_own_offset_never_the_journal_zone_or_meta() {
            let dir = root();
            let root = dir.path();
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("config/journal.json"),
                json!({"identity": {"timezone": "Asia/Tokyo"}}).to_string(),
            )
            .unwrap();
            let app = api_router_with_notifier(root, SpyNotifier::succeeding());
            let (name, bytes) = calendar_file(&[golden(0)]);
            // Shifted by the zone difference, the window is Tokyo's wall clock.
            let mut shifted = upload("20261020", "004000_300", "calendar", &name);
            shifted["meta"] = json!({"time_zone": "Asia/Tokyo"});
            let (status, body) = call_upload(&app, shifted, &name, &bytes).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["reason_code"], "calendar_note_invalid");
            assert!(!root.join("chronicle/20261020").exists());
            // In the note's own offset it is accepted, even with meta naming
            // a different zone, and with no zone in meta at all.
            let mut own = upload("20261019", "094000_300", "calendar", &name);
            own["meta"] = json!({"time_zone": "Asia/Tokyo", "utc_offset": 32400});
            let (status, body) = call_upload(&app, own, &name, &bytes).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let (name, bytes) = calendar_file(&[golden(4)]);
            let (status, body) = call_upload(
                &app,
                upload("20261022", "080500_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            // The night the clocks go back: both 01:32s are in 01:30's window.
            let first = golden(0).replace("2026-10-19T09:42:00-06:00", "2026-11-01T01:32:00-06:00");
            let second =
                golden(2).replace("2026-10-20T16:31:00-06:00", "2026-11-01T01:32:00-07:00");
            let (name, bytes) = calendar_file(&[first.as_str(), second.as_str()]);
            let (status, body) = call_upload(
                &app,
                upload("20261101", "013000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            // One second past the window end is refused.
            let late = golden(0).replace("09:42:00-06:00", "09:45:00-06:00");
            let (name, bytes) = calendar_file(&[late.as_str()]);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["reason_code"], "calendar_note_invalid");
        }

        #[tokio::test]
        async fn calendar_files_from_elsewhere_and_other_files_from_the_calendar_are_refused() {
            let dir = root();
            let root = dir.path();
            let spy = SpyNotifier::succeeding();
            let app = api_router_with_notifier(root, spy.clone());
            let (name, bytes) = calendar_file(&[golden(0)]);
            let wrong_type = golden(0).replace(r#""title":"design review""#, r#""title":{}"#);
            let (bad_name, bad_bytes) = calendar_file(&[wrong_type.as_str()]);
            for (source, file, contents) in [
                ("audio", name.as_str(), bytes.as_slice()),
                ("calendar", "notes.jsonl", bytes.as_slice()),
                ("calendar", bad_name.as_str(), bad_bytes.as_slice()),
            ] {
                let (status, body) = call_upload(
                    &app,
                    upload("20261019", "094000_300", source, file),
                    file,
                    contents,
                )
                .await;
                assert_eq!(status, StatusCode::BAD_REQUEST, "{source} {file}");
                assert_eq!(body["reason_code"], "calendar_note_invalid");
            }
            assert!(!root.join("chronicle").exists());
            assert_eq!(spy.calls.load(Ordering::SeqCst), 0);
            // The twin: the same file from the calendar source is kept.
            let (status, _) = call_upload(
                &app,
                upload("20261019", "094000_300", "calendar", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(spy.calls.load(Ordering::SeqCst), 1);
            assert_eq!(spy.notices.lock().unwrap()[0].source, "calendar");
        }
    }

    /// Keeps the owner-notice lines the router announces, in order.
    #[derive(Default)]
    struct OwnerNoticeSpy {
        lines: Mutex<Vec<Value>>,
    }

    impl OwnerNoticeSpy {
        fn events(&self) -> Vec<(String, String)> {
            self.lines
                .lock()
                .unwrap()
                .iter()
                .map(|line| {
                    (
                        line["event"].as_str().unwrap().to_owned(),
                        line["key"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        }
    }

    impl solstone_core_ingest_resolve::IngestNotifier for OwnerNoticeSpy {
        fn notify(
            &self,
            _notice: &solstone_core_ingest_resolve::IngestNotice<'_>,
        ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            Ok(())
        }

        fn owner_notice(&self, line: &str) {
            assert!(line.ends_with('\n'));
            self.lines
                .lock()
                .unwrap()
                .push(serde_json::from_str(line).unwrap());
        }
    }

    mod obsidian_ingest {
        use sha2::{Digest, Sha256};

        use super::*;

        fn upload(day: &str, segment: &str, source: &str, name: &str) -> Value {
            json!({"day": day, "segment": segment, "source": source, "files": [{"submitted": name}]})
        }

        fn chronicle_files(root: &Path) -> Vec<String> {
            fn walk(dir: &Path, out: &mut Vec<String>) {
                let Ok(entries) = fs::read_dir(dir) else {
                    return;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, out);
                    } else {
                        out.push(path.display().to_string());
                    }
                }
            }
            let mut files = Vec::new();
            walk(&root.join("chronicle"), &mut files);
            files.sort();
            files
        }

        fn note_line(path: &str, changed_at: &str, text: &str) -> String {
            let hash = format!("{:x}", Sha256::digest(text.as_bytes()));
            format!(
                "{}\n",
                json!({"v":1,"change":"changed","vault":"Notes","path":path,"previous_path":null,
                       "changed_at":changed_at,"observed_at":changed_at,"text":text,"content_hash":hash})
            )
        }

        fn note_file(line: &str) -> (String, Vec<u8>) {
            let name = format!("obsidian_{:x}.jsonl", Sha256::digest(line.as_bytes()));
            (name, line.as_bytes().to_vec())
        }

        #[tokio::test]
        async fn a_change_becomes_a_memory_and_only_what_changed_is_stored() {
            let dir = root();
            let root = dir.path();
            let app = api_router_with_notifier(root, SpyNotifier::succeeding());
            let line = note_line("a.md", "2026-10-19T09:42:10-07:00", "first words\n");
            let (name, bytes) = note_file(&line);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok");
            let memory = "20261019/device_obsidian/094000_300/note_transcript.md";
            assert_eq!(
                fs::read_to_string(root.join("chronicle").join(memory)).unwrap(),
                "## a\nSource: a.md\n\nfirst words\n"
            );
            assert!(solstone_core_format::content::resolve_spec(memory).is_some());

            // The edit: what's stored holds the new words and never the old ones,
            // and the upload itself, a whole note, is stored nowhere in the chronicle.
            let line = note_line(
                "a.md",
                "2026-10-19T10:02:10-07:00",
                "first words\nand second words\n",
            );
            let (name, bytes) = note_file(&line);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "100000_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let edit = fs::read_to_string(
                root.join("chronicle/20261019/device_obsidian/100000_300/note_transcript.md"),
            )
            .unwrap();
            assert!(edit.contains("and second words"), "{edit}");
            assert!(!edit.contains("first words"), "{edit}");
            let files = chronicle_files(root);
            assert!(
                files.iter().all(|file| !file.contains("/obsidian_")),
                "{files:?}"
            );

            // A resend is recognised, and writes nothing.
            let count = chronicle_files(root).len();
            let (status, body) = call_upload(
                &app,
                upload("20261019", "100000_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "duplicate");
            assert_eq!(chronicle_files(root).len(), count);
        }

        #[tokio::test]
        async fn a_window_later_than_the_journal_s_today_is_held_not_stored() {
            let dir = root();
            let root = dir.path();
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("config/journal.json"),
                json!({"identity": {"timezone": "UTC"}}).to_string(),
            )
            .unwrap();
            // 2026-10-19 12:00 UTC.
            let noon = 1_792_411_200_000_i64;
            let app = api_router_with(root, SpyNotifier::succeeding(), Arc::new(move || noon));
            let line = note_line("a.md", "2026-10-20T09:42:10-07:00", "words\n");
            let (name, bytes) = note_file(&line);
            let (status, body) = call_upload(
                &app,
                upload("20261020", "094000_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["reason_code"], "obsidian_note_ahead", "{body}");
            assert!(chronicle_files(root).is_empty());
        }

        #[tokio::test]
        async fn a_note_file_elsewhere_and_a_broken_file_are_refused_whole() {
            let dir = root();
            let root = dir.path();
            let app = api_router_with_notifier(root, SpyNotifier::succeeding());
            let line = note_line("a.md", "2026-10-19T09:42:10-07:00", "words\n");
            let (name, bytes) = note_file(&line);
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094000_300", "audio", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(body["reason_code"], "obsidian_note_invalid", "{body}");
            let (status, body) = call_upload(
                &app,
                upload("20261019", "094500_300", "obsidian", &name),
                &name,
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(body["reason_code"], "obsidian_note_invalid", "{body}");
            assert!(chronicle_files(root).is_empty());
        }
    }

    async fn upload_with_version(
        app: &axum::Router,
        cid: &str,
        segment: &str,
        version: &str,
    ) -> StatusCode {
        let request = envelope("20260804", segment, json!([{"submitted":"audio.flac"}]));
        let (content_type, body) = multipart(request, "audio.flac", b"sound");
        call(
            app,
            "POST",
            "/app/devices/ingest",
            Some(content_type),
            body,
            basis(cid),
            Some(version),
            &[],
        )
        .await
        .0
    }

    #[tokio::test]
    async fn an_app_too_old_raises_on_the_second_refusal_and_clears_when_an_upload_lands() {
        let dir = root();
        let spy = Arc::new(OwnerNoticeSpy::default());
        let app = api_router_with_notifier(dir.path(), spy.clone());
        let key = format!("ingest_rejected:{CID_A}");

        assert_eq!(
            upload_with_version(&app, CID_A, "120000_1", "2").await,
            StatusCode::UPGRADE_REQUIRED
        );
        assert!(spy.events().is_empty(), "one refusal says nothing");

        assert_eq!(
            upload_with_version(&app, CID_A, "120000_1", "2").await,
            StatusCode::UPGRADE_REQUIRED
        );
        assert_eq!(spy.events(), vec![("raise".to_owned(), key.clone())]);
        let raised = spy.lines.lock().unwrap()[0].clone();
        assert_eq!(raised["tract"], "owner_notice");
        assert_eq!(raised["action"], "/app/health/#registeredClientsCard");
        assert!(raised["title"].as_str().unwrap().contains("Test device"));

        // While it lasts the router keeps saying so; the episode record keeps
        // it to one notice.
        upload_with_version(&app, CID_A, "120000_1", "2").await;
        assert_eq!(spy.events().len(), 2);
        assert_eq!(spy.events()[1].0, "raise");

        assert_eq!(
            upload_with_version(&app, CID_A, "120000_1", "3").await,
            StatusCode::OK
        );
        assert_eq!(spy.events()[2], ("clear".to_owned(), key));
        assert_eq!(spy.events().len(), 3);
    }

    #[tokio::test]
    async fn a_single_refusal_the_next_upload_fixes_never_raises() {
        let dir = root();
        let spy = Arc::new(OwnerNoticeSpy::default());
        let app = api_router_with_notifier(dir.path(), spy.clone());
        upload_with_version(&app, CID_A, "120000_1", "2").await;
        assert_eq!(
            upload_with_version(&app, CID_A, "120000_1", "3").await,
            StatusCode::OK
        );
        assert!(spy.events().iter().all(|(event, _)| event == "clear"));
    }

    #[tokio::test]
    async fn refusals_about_the_upload_itself_never_raise() {
        let dir = root();
        let spy = Arc::new(OwnerNoticeSpy::default());
        let app = api_router_with_notifier(dir.path(), spy.clone());
        let request = envelope(
            "2026-08-04",
            "120000_1",
            json!([{"submitted":"audio.flac"}]),
        );
        for _ in 0..4 {
            let (status, body) = call_upload(&app, request.clone(), "audio.flac", b"sound").await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["reason_code"], "day_invalid");
        }
        assert!(spy.events().is_empty());
    }

    #[tokio::test]
    async fn an_unpaired_device_announces_nothing() {
        let dir = root();
        let spy = Arc::new(OwnerNoticeSpy::default());
        let app = api_router_with_notifier(dir.path(), spy.clone());
        let stranger = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        for _ in 0..3 {
            upload_with_version(&app, stranger, "120000_1", "2").await;
        }
        assert!(spy.events().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn the_raise_reaches_the_bus_from_the_shipped_router() {
        let dir = root();
        let root = dir.path().to_path_buf();
        let socket = root.join("health/callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let server = CallosumSocketServer::bind(&socket).await.unwrap();
        let mut peer = CallosumSocketConnection::new(&socket, Map::new());
        peer.start();
        wait_for_callosum_client(&server).await;
        let app = api_router(&root);
        upload_with_version(&app, CID_A, "120000_1", "2").await;
        upload_with_version(&app, CID_A, "120000_1", "2").await;
        let notice = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let message = peer.next_message().await.expect("callosum peer");
                if message.tract == "owner_notice" {
                    break message;
                }
            }
        })
        .await
        .expect("owner_notice event");
        assert_eq!(notice.event, "raise");
        assert_eq!(notice.extra["key"], format!("ingest_rejected:{CID_A}"));
        assert_eq!(notice.extra["action"], "/app/health/#registeredClientsCard");
    }

    mod screenshots_admission {
        use super::*;

        const PHONE: &str =
            "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        const TABLET: &str =
            "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

        pub(super) fn png(width: u32, height: u32, shade: u8) -> Vec<u8> {
            let image = image::RgbImage::from_pixel(width, height, image::Rgb([shade, 40, 90]));
            let mut bytes = std::io::Cursor::new(Vec::new());
            image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
            bytes.into_inner()
        }

        fn shot(captured_at: &str) -> Value {
            let at = solstone_core_time::parse_rfc3339(captured_at).unwrap();
            let (day, segment) = solstone_core_format::screenshots::placement(&at);
            json!({
                "day": day,
                "segment": segment,
                "source": "screenshots",
                "files": [{"submitted": "screenshot_screen.png"}],
                "meta": {"screenshot": {"v": 1, "captured_at": captured_at, "taken_from": "platform"}},
            })
        }

        fn journal() -> TempDir {
            let directory = TempDir::new().unwrap();
            seed_authorized_client_with_label(directory.path(), PHONE, "jer's iphone");
            seed_authorized_client_with_label(directory.path(), TABLET, "jer's ipad");
            directory
        }

        fn erase_segment(root: &Path, day: &str, segment: &str) {
            for stream in fs::read_dir(root.join("chronicle").join(day)).unwrap() {
                let path = stream.unwrap().path().join(segment);
                if path.is_dir() {
                    fs::remove_dir_all(path).unwrap();
                }
            }
        }

        #[tokio::test]
        async fn a_screenshot_lands_at_its_capture_second_in_its_devices_stream() {
            let dir = journal();
            let app = router(dir.path());
            let bytes = png(9, 19, 10);
            let (status, body) = call_upload_as(
                &app,
                PHONE,
                shot("2026-11-03T14:32:07-07:00"),
                "screenshot_screen.png",
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "ok");
            assert_eq!(body["segment"], "143207_1");
            let stream = stream_record(dir.path(), "jer_s_iphone_screenshots");
            assert_eq!(stream["source"], "screenshots");
            let kept = dir
                .path()
                .join("chronicle/20261103/jer_s_iphone_screenshots/143207_1/screenshot_screen.png");
            assert_eq!(fs::read(kept).unwrap(), bytes, "kept exactly as sent");
            assert!(!dir.path().join("imports").exists(), "no import copy");
        }

        #[tokio::test]
        async fn each_published_golden_envelope_is_admitted_as_sent() {
            let dir = journal();
            let app = router(dir.path());
            let golden = include_str!(
                "../../../../docs/openapi/client-ingest-contract/fixtures/screenshots-golden.jsonl"
            );
            for (shade, line) in golden.lines().enumerate() {
                let envelope: Value = serde_json::from_str(line).unwrap();
                let name = envelope["files"][0]["submitted"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                let format = match name.rsplit_once('.').unwrap().1 {
                    "png" => image::ImageFormat::Png,
                    "webp" => image::ImageFormat::WebP,
                    _ => image::ImageFormat::Jpeg,
                };
                let mut bytes = std::io::Cursor::new(Vec::new());
                image::RgbImage::from_pixel(8, 8, image::Rgb([shade as u8, 1, 2]))
                    .write_to(&mut bytes, format)
                    .unwrap();
                let (status, body) =
                    call_upload_as(&app, PHONE, envelope.clone(), &name, &bytes.into_inner()).await;
                assert_eq!(status, StatusCode::OK, "{line} {body}");
                assert_eq!(body["status"], "ok", "{body}");
                assert_eq!(body["segment"], envelope["segment"]);
            }
        }

        #[tokio::test]
        async fn a_second_devices_copy_is_already_there() {
            let dir = journal();
            let app = router(dir.path());
            let bytes = png(16, 9, 20);
            let first = shot("2026-11-03T09:00:01-07:00");
            assert_eq!(
                call_upload_as(&app, PHONE, first.clone(), "screenshot_screen.png", &bytes)
                    .await
                    .1["status"],
                "ok"
            );
            // iCloud hands the tablet the same bytes; its clock may differ.
            let (status, body) = call_upload_as(
                &app,
                TABLET,
                shot("2026-11-03T09:00:03-07:00"),
                "screenshot_screen.png",
                &bytes,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(body["status"], "duplicate");
            assert_eq!(body["existing_segment"], "090001_1");
            assert!(
                !dir.path()
                    .join("chronicle/20261103/jer_s_ipad_screenshots")
                    .exists(),
                "the tablet wrote nothing"
            );
        }

        #[tokio::test]
        async fn a_sync_never_brings_back_a_deleted_screenshot() {
            let dir = journal();
            let app = router(dir.path());
            let bytes = png(9, 19, 30);
            let upload = shot("2026-11-02T22:10:00-07:00");
            assert_eq!(
                call_upload_as(&app, PHONE, upload.clone(), "screenshot_screen.png", &bytes)
                    .await
                    .1["status"],
                "ok"
            );
            erase_segment(dir.path(), "20261102", "221000_1");
            for cid in [PHONE, TABLET] {
                let (status, body) =
                    call_upload_as(&app, cid, upload.clone(), "screenshot_screen.png", &bytes)
                        .await;
                assert_eq!(status, StatusCode::OK, "{body}");
                assert_eq!(body["status"], "duplicate", "{body}");
            }
            assert!(
                !dir.path()
                    .join("chronicle/20261102/jer_s_iphone_screenshots/221000_1")
                    .exists()
            );
        }

        #[tokio::test]
        async fn an_unreadable_record_refuses_rather_than_taking_it_in_again() {
            let dir = journal();
            let app = router(dir.path());
            let bytes = png(9, 19, 40);
            let upload = shot("2026-11-02T08:00:00-07:00");
            call_upload_as(&app, PHONE, upload.clone(), "screenshot_screen.png", &bytes).await;
            erase_segment(dir.path(), "20261102", "080000_1");
            let id = format!("{:x}", sha2::Sha256::digest(&bytes));
            fs::write(
                dir.path()
                    .join("config/screenshots/received")
                    .join(&id[..2])
                    .join(format!("{id}.json")),
                b"not json",
            )
            .unwrap();
            let (status, body) =
                call_upload_as(&app, PHONE, upload, "screenshot_screen.png", &bytes).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
            assert_eq!(body["reason_code"], "journal_read_failed");
            assert!(
                !dir.path()
                    .join("chronicle/20261102/jer_s_iphone_screenshots/080000_1")
                    .exists()
            );
        }

        #[tokio::test]
        async fn a_resend_after_a_crash_before_the_record_heals_it() {
            let dir = journal();
            let app = router(dir.path());
            let bytes = png(9, 19, 50);
            let upload = shot("2026-11-02T08:30:00-07:00");
            call_upload_as(&app, PHONE, upload.clone(), "screenshot_screen.png", &bytes).await;
            fs::remove_dir_all(dir.path().join("config/screenshots")).unwrap();
            let (_, body) =
                call_upload_as(&app, PHONE, upload.clone(), "screenshot_screen.png", &bytes).await;
            assert_eq!(body["status"], "duplicate", "{body}");
            // Now remembered: another device's copy is already there.
            let (_, body) =
                call_upload_as(&app, TABLET, upload, "screenshot_screen.png", &bytes).await;
            assert_eq!(body["status"], "duplicate", "{body}");
            assert!(
                !dir.path()
                    .join("chronicle/20261102/jer_s_ipad_screenshots")
                    .exists()
            );
        }

        #[tokio::test]
        async fn a_screenshot_later_than_today_waits_on_the_device() {
            let dir = journal();
            let app = router(dir.path());
            let (status, body) = call_upload_as(
                &app,
                PHONE,
                shot("2099-01-01T00:00:00Z"),
                "screenshot_screen.png",
                &png(4, 4, 1),
            )
            .await;
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["reason_code"], "screenshot_ahead");
        }

        #[tokio::test]
        async fn uploads_that_break_the_contract_are_refused_whole() {
            let dir = journal();
            let app = router(dir.path());
            let good = png(4, 4, 2);
            let mut wrong_place = shot("2026-11-03T14:32:07-07:00");
            wrong_place["segment"] = json!("143208_1");
            let mut no_meta = shot("2026-11-03T14:32:07-07:00");
            no_meta.as_object_mut().unwrap().remove("meta");
            let mut heic = shot("2026-11-03T14:32:07-07:00");
            heic["files"] = json!([{"submitted": "screenshot_screen.heic"}]);
            let mut jpeg_named = shot("2026-11-03T14:32:07-07:00");
            jpeg_named["files"] = json!([{"submitted": "screenshot_screen.jpg"}]);
            let mut other_source = shot("2026-11-03T14:32:07-07:00");
            other_source["source"] = json!("camera");
            let cases: Vec<(Value, &str, &[u8])> = vec![
                (wrong_place, "screenshot_screen.png", &good),
                (no_meta, "screenshot_screen.png", &good),
                (heic, "screenshot_screen.heic", &good),
                (jpeg_named, "screenshot_screen.jpg", &good),
                (other_source, "screenshot_screen.png", &good),
                (
                    shot("2026-11-03T14:32:07-07:00"),
                    "screenshot_screen.png",
                    b"not an image",
                ),
            ];
            for (envelope, name, bytes) in cases {
                let (status, body) = call_upload_as(&app, PHONE, envelope, name, bytes).await;
                assert_eq!(status, StatusCode::BAD_REQUEST, "{name} {body}");
                assert_eq!(body["reason_code"], "screenshot_invalid", "{body}");
            }
            let mut photo = shot("2026-11-03T14:32:07-07:00");
            photo["files"] = json!([{"submitted": "photo.png"}]);
            let (status, body) = call_upload_as(&app, PHONE, photo, "photo.png", &good).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(body["reason_code"], "screenshot_invalid");
            assert!(!dir.path().join("chronicle").exists(), "nothing was kept");
        }
    }

    #[tokio::test]
    async fn envelope_and_payload_rejections_attribute_validated_source_including_empty() {
        let dir = root();
        let journal = dir.path().to_path_buf();
        seed_authorized_client(&journal, CID_A);
        let (_now, clock) = frozen_clock(1_700_000_000_000);
        let app = api_router_with(&journal, Arc::new(TestIngestNotifier), clock);

        // Pre-source rejections (malformed multipart and invalid "source" field) record only top-level activity.
        let (status, _) = call(
            &app,
            "POST",
            "/app/devices/ingest",
            Some("multipart/form-data; boundary=broken".to_owned()),
            b"--broken\r\nnot-a-valid-part".to_vec(),
            basis(CID_A),
            Some("3"),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(activity_for(&journal, CID_A).sources.is_empty());

        for bad_source in [json!(42), json!("bad/source")] {
            let (status, _) = call_upload(
                &app,
                json!({
                    "day": "20260804",
                    "segment": "120000_1",
                    "source": bad_source,
                    "files": [{"submitted": "audio.flac"}],
                }),
                "audio.flac",
                b"sound",
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert!(
                activity_for(&journal, CID_A).sources.is_empty(),
                "invalid source field must not populate per-source rejections"
            );
        }

        // Valid sources (including "" unnamed capture) failing day, segment, meta, or files
        // record ingest_rejection on both top-level activity and activity.sources[source].
        for source in ["obsidian", "browser", "calendar", "screenshots", ""] {
            let envelope_failures = [
                (
                    json!({
                        "day": "not-a-day",
                        "segment": "120000_1",
                        "source": source,
                        "files": [{"submitted": "audio.flac"}],
                    }),
                    "day_invalid",
                ),
                (
                    json!({
                        "day": "20260804",
                        "segment": "bad_segment",
                        "source": source,
                        "files": [{"submitted": "audio.flac"}],
                    }),
                    "segment_invalid",
                ),
                (
                    json!({
                        "day": "20260804",
                        "segment": "120000_1",
                        "source": source,
                        "meta": "not-an-object",
                        "files": [{"submitted": "audio.flac"}],
                    }),
                    "envelope_invalid",
                ),
                (
                    json!({
                        "day": "20260804",
                        "segment": "120000_1",
                        "source": source,
                        "files": "not-an-array",
                    }),
                    "file_metadata_invalid",
                ),
            ];
            for (bad_envelope, expected_code) in envelope_failures {
                let (status, body) = call_upload(&app, bad_envelope, "audio.flac", b"sound").await;
                assert_eq!(status, StatusCode::BAD_REQUEST, "{source}: {body}");
                assert_eq!(body["reason_code"], expected_code);
                let activity = activity_for(&journal, CID_A);
                assert_eq!(
                    activity.ingest_rejection.as_ref().unwrap().reason_code,
                    expected_code
                );
                match activity.sources.get(source) {
                    Some(SourceRecord::Valid(source_row)) => {
                        assert_eq!(
                            source_row.ingest_rejection.as_ref().unwrap().reason_code,
                            expected_code,
                            "source '{source}' must retain {expected_code}"
                        );
                    }
                    other => panic!("expected valid source record for '{source}', got {other:?}"),
                }
            }
        }

        // Source-specific payload validator 400s attribute to their validated source key.
        let payload_cases: [(&str, Value, &str, &[u8], &str); 4] = [
            (
                "browser",
                json!({
                    "day": "20260804",
                    "segment": "120000_1",
                    "source": "browser",
                    "files": [{"submitted": "browser_history.jsonl"}],
                }),
                "browser_history.jsonl",
                b"{not-valid-browser-jsonl}\n",
                "browser_record_invalid",
            ),
            (
                "calendar",
                json!({
                    "day": "20260804",
                    "segment": "120000_1",
                    "source": "calendar",
                    "files": [{"submitted": "calendar_events.jsonl"}],
                }),
                "calendar_events.jsonl",
                b"{not-valid-calendar-jsonl}\n",
                "calendar_note_invalid",
            ),
            (
                "obsidian",
                json!({
                    "day": "20260804",
                    "segment": "120000_1",
                    "source": "obsidian",
                    "files": [{"submitted": "notes.md"}],
                }),
                "notes.md",
                b"missing obsidian manifest",
                "obsidian_note_invalid",
            ),
            (
                "screenshots",
                json!({
                    "day": "20260804",
                    "segment": "120000_1",
                    "source": "screenshots",
                    "files": [{"submitted": "screenshot_screen.png"}],
                }),
                "screenshot_screen.png",
                b"not-a-png",
                "screenshot_invalid",
            ),
        ];
        for (source, bad_envelope, filename, bytes, expected_code) in payload_cases {
            let (status, body) = call_upload(&app, bad_envelope, filename, bytes).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{source}: {body}");
            assert_eq!(body["reason_code"], expected_code);
            let activity = activity_for(&journal, CID_A);
            assert_eq!(
                activity.ingest_rejection.as_ref().unwrap().reason_code,
                expected_code
            );
            match activity.sources.get(source) {
                Some(SourceRecord::Valid(source_row)) => {
                    assert_eq!(
                        source_row.ingest_rejection.as_ref().unwrap().reason_code,
                        expected_code
                    );
                }
                other => panic!("expected valid source record for '{source}', got {other:?}"),
            }
        }
    }
}

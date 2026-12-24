// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native importer contracts and journal-host grammar seams.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

pub mod allocate;
pub mod audio_archive;
pub mod audio_originals;
pub mod bluesky;
pub mod body_ingest_error;
pub mod body_trash;
pub mod cli_render;
pub mod connect;
pub mod contract;
pub mod creation;
pub mod dedupe;
pub mod detect;
pub mod email_delete;
pub mod events;
pub mod folder_admit;
pub mod folder_erasure;
pub mod force_notice;
pub mod garmin;
pub mod granola;
pub mod heartbeat;
pub mod held;
pub mod home_assistant;
pub mod import_trash;
pub mod lunchmoney;
pub mod made_from;
pub mod merged_zip_trash;
pub mod metadata;
pub mod originals;
pub mod oura_connect;
pub mod oura_fetched;
pub mod oura_http;
pub mod plaud;
pub mod projection;
pub mod publish;
pub mod saved_start;
pub mod segment_trash;
pub mod size;
pub mod snapshot;
mod source_database;
pub mod staging;
pub mod strava_names;
pub mod strava_refile;
pub mod stream_name;
pub mod stretch_trash;
mod structured_exports;
pub mod sync_plaud;
pub mod sync_state;
pub mod takeout_photos;
pub mod text;
pub mod thinking;
pub mod timestamp;
pub mod trash_kinds;
pub mod triage;
pub mod work_stop;

pub use allocate::{
    AllocatedImport, BoundImport, IMPORT_ID_PROBE_LIMIT, StagedImportAllocation,
    allocate_import_id, begin_staged_import, bind_exact_import_record, bind_import_record,
    bind_import_record_where, existing_import_record, remember_source_hash,
    source_timestamp_for_preview, stored_source_timestamp, stored_source_timestamp_for_hash,
};
pub use body_ingest_error::{BodyIngestError, BodyIngestErrorKind};
pub use connect::{
    OuraApp, OuraCallbackCopy, OuraConnectOutcome, OuraConnectRequest, connect_oura,
    connect_oura_with_copy, disconnect_oura, needs_oura_app,
};
pub use contract::{
    ImportPreview, ImportResult, OwnerSource, OwnerSourceMetadata, PreviewRequest, SaveRequest,
    SourceHash, SourceImmutabilityReport, SyncBackendRequest, SyncGuidance, SyncPreviewRequest,
    SyncSaveRequest, observe_source_immutability, should_write_manifest,
};
pub use creation::{
    CaptureLocation, CaptureMoment, decide, detect_creation, detect_creation_with_exif,
    detect_photo_capture_location, detect_photo_capture_moment, exif_creation_candidates,
    exif_photo_capture_location, exif_photo_capture_moment, owner_instant,
    parse_client_captured_at, reduced_photo_exif_is_raster_only,
};
pub use dedupe::{
    ManifestMatch, ManifestScan, ManifestSkip, ManifestSkipReason, ManifestWriteRequest,
    find_manifest_by_hash, find_manifest_by_hash_where, hash_source, windowed_source_hash,
    write_manifest,
};
pub use detect::{
    ManifestSummary, ModelDetectionError, RegistrySource, ResolutionError, ResolutionOptions,
    ResolutionOutcome, ResolutionSeams, ResolvedSource, SkipReason,
};
pub use events::{
    EnrichmentReady, EventEmitter, FileImported, ImporterCompleted, ImporterError,
    ImporterErrorStatus, ImporterStarted, ImporterStatus, ObservedSegment, ObservingMeta,
    ObservingSegment, emit_enrichment_ready, emit_file_imported, emit_importer_completed,
    emit_importer_error, emit_importer_started, emit_importer_status, emit_observe_observed,
    emit_observe_observing, emit_supervisor_drain,
};
pub use folder_admit::{
    AdmittedFolder, FOLDER_COPY_AGGREGATE_BUFFER_BYTES, FOLDER_COPY_BUFFER_BYTES,
    FOLDER_COPY_MAX_DESCRIPTORS, FolderAdmitError, ReimportPolicy, ReimportSource, admit_folder,
    admit_folder_bound, folder_preview_current, reimport_policy, release_abandoned_folder_attempt,
    release_folder_attempt, reserve_buffer,
};
pub use force_notice::{flush_force_notice, flush_force_notice_then, force_day_notice};
pub use heartbeat::{HeartbeatExit, ImportHeartbeat};
pub use metadata::{
    AttemptFacts, AttemptFailureStage, AttemptHolder, AttemptRead, AttemptState,
    BODY_FACET_METADATA, FIRST_SAVED_AT_MS, IMPORT_FAILED_REASON, IMPORT_UNCONFIRMED_REASON,
    ImportMetadata, RUNNING_ATTEMPT_BOUND_MS, StagedEntityList, StagedEntityRecord,
    admit_running_attempt, attempt_holder, get_attempt_facts, hold_import_lock, import_time_ms,
    journal_archive_result_metadata, queued_task_ms, read_attempt_facts, read_import_metadata,
    read_provenance, record_completed_attempt, record_completed_attempt_unlocked,
    record_completed_attempt_with_input_failures_unlocked, record_import_results_unlocked,
    record_queued_task, record_running_attempt, record_unconfirmed_attempt,
    record_unconfirmed_attempt_unlocked, refuse_if_live_running, release_attempt,
    resume_running_attempt, settle_exited_generation, settle_exited_import, write_import_metadata,
};
pub use projection::{
    ImportProjection, MAX_PROJECTED_STAGED_ENTITIES, ProjectedStagedEntities, ProjectionStatus,
    project_import_result,
};
pub use publish::{
    CreatedSegment, DayMarkerOutcome, DayMarkerStatus, IndexPublicationOutcomes, IndexedFileError,
    NativePublicationOperations, PublicationInput, PublicationOperations, PublicationRecord,
    PublicationStatus, PublishError, QueueFileOutcome, QueuedFile, SegmentBindingOutcome,
    SegmentPublicationOutcome, publish, publish_with_operations, read_publication_record,
    write_publication_record,
};
pub use staging::{
    SourceLocation, StageOutcome, StageRequest, classify_source_location,
    discard_abandoned_import_records, relocate_import, remove_import_records, stage_source,
};
pub use sync_state::{
    BackendName, SYNC_BACKEND_INVENTORY, SyncState, SyncStateRead, SyncStateReadClass,
    SyncStateWriteError, read_sync_state, state_path, write_sync_state,
};
pub use text::{
    SystemWireClient, TextCreated, TextImportError, TextImportOutcome, TextImportWork, WireClient,
    process_transcript, process_transcript_with_wire,
};
pub use timestamp::{
    AutoTimestamp, DetectedTimestamp, Timestamp, TimestampError, validate_timestamp,
};
pub use work_stop::{WorkStop, WorkStopGuard, installed_stop, work_continues};

/// Error returned by an importer seam that has no implementation yet.
#[derive(Debug)]
pub enum ImportError {
    Unimplemented {
        module: &'static str,
    },
    ExistingImportDirectory {
        path: PathBuf,
    },
    MetadataMismatchOnForce {
        path: PathBuf,
        key: &'static str,
    },
    ImportDirectoryIsSymlink {
        path: PathBuf,
    },
    ImportDirectoryEscapesImports {
        path: PathBuf,
        imports: PathBuf,
    },
    SourceMissing {
        path: PathBuf,
    },
    SourceNotFile {
        path: PathBuf,
    },
    NonUtf8DirectoryEntry {
        path: PathBuf,
    },
    DestinationExists {
        path: PathBuf,
    },
    PromotionFailed {
        path: PathBuf,
        message: String,
    },
    AuditSinkFailed {
        message: String,
    },
    RemovalFailed {
        path: PathBuf,
        message: String,
    },
    MetadataCorrupt {
        path: PathBuf,
        message: String,
    },
    MetadataWriteFailed {
        path: PathBuf,
        message: String,
    },
    ManifestWriteFailed {
        path: PathBuf,
        message: String,
    },
    PathResolution {
        path: PathBuf,
        message: String,
    },
    RelocationFailed {
        path: PathBuf,
        message: String,
    },
    InvalidImportId {
        import_id: String,
    },
    InvalidDestinationName {
        name: OsString,
    },
    AudioDurationUnavailable {
        path: PathBuf,
        detail: String,
    },
    AudioInputUnreadable {
        path: PathBuf,
        detail: String,
    },
    AudioSliceRejected {
        path: PathBuf,
        chunk_index: u64,
        start_offset_seconds: f64,
        duration_seconds: f64,
        detail: String,
    },
    AudioSegmentDirectory {
        path: PathBuf,
        message: String,
    },
    AudioSegmentCollision {
        day: String,
        stream: String,
        start: String,
        attempts: u32,
    },
    AudioSegmentDayOverflow {
        day: String,
        stream: String,
        start: String,
    },
    NoAudioSegmentsCreated {
        path: PathBuf,
    },
    AudioRecordRead {
        path: PathBuf,
        message: String,
    },
    AudioRecordWrite {
        path: PathBuf,
        message: String,
    },
    StreamMarkerWrite {
        path: PathBuf,
        message: String,
    },
    InvalidAttemptState {
        message: String,
    },
    LockFailed {
        path: PathBuf,
        message: String,
    },
    AudioProcessingWait {
        detail: String,
    },
    ImportIdExhausted {
        attempts: u32,
    },
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unimplemented { module } => write!(formatter, "import: unimplemented: {module}"),
            Self::ExistingImportDirectory { path } => {
                write!(formatter, "import already exists: {}", path.display())
            }
            Self::MetadataMismatchOnForce { path, key } => write!(
                formatter,
                "import metadata mismatch for {key}: {}",
                path.display()
            ),
            Self::ImportDirectoryIsSymlink { path } => write!(
                formatter,
                "import directory is a symlink: {}",
                path.display()
            ),
            Self::ImportDirectoryEscapesImports { path, imports } => write!(
                formatter,
                "import directory escapes imports root {}: {}",
                imports.display(),
                path.display()
            ),
            Self::SourceMissing { path } => {
                write!(formatter, "import source is missing: {}", path.display())
            }
            Self::SourceNotFile { path } => {
                write!(formatter, "import source is not a file: {}", path.display())
            }
            Self::NonUtf8DirectoryEntry { path } => write!(
                formatter,
                "directory source contains a non-UTF-8 entry: {}",
                path.display()
            ),
            Self::DestinationExists { path } => write!(
                formatter,
                "import destination already exists: {}",
                path.display()
            ),
            Self::PromotionFailed { path, message }
            | Self::MetadataWriteFailed { path, message }
            | Self::ManifestWriteFailed { path, message }
            | Self::PathResolution { path, message }
            | Self::RelocationFailed { path, message }
            | Self::AudioRecordRead { path, message }
            | Self::AudioRecordWrite { path, message }
            | Self::StreamMarkerWrite { path, message } => {
                write!(formatter, "{}: {message}", path.display())
            }
            Self::AuditSinkFailed { message } => {
                write!(formatter, "import audit failed: {message}")
            }
            Self::RemovalFailed { path, message } => {
                write!(formatter, "{}: {message}", path.display())
            }
            Self::MetadataCorrupt { path, message } => write!(
                formatter,
                "invalid import metadata {}: {message}",
                path.display()
            ),
            Self::InvalidImportId { import_id } => {
                write!(formatter, "invalid import id: {import_id}")
            }
            Self::InvalidDestinationName { name } => {
                write!(
                    formatter,
                    "invalid import destination name: {}",
                    name.to_string_lossy()
                )
            }
            Self::AudioDurationUnavailable { path, detail } => {
                write!(
                    formatter,
                    "could not determine audio duration {}: {detail}",
                    path.display()
                )
            }
            Self::AudioInputUnreadable { path, detail } => {
                write!(
                    formatter,
                    "could not read audio input {}: {detail}",
                    path.display()
                )
            }
            Self::AudioSliceRejected {
                path,
                chunk_index,
                start_offset_seconds,
                duration_seconds,
                detail,
            } => write!(
                formatter,
                "audio slice rejected for chunk {chunk_index} [{start_offset_seconds}, {}) of {}: {detail}",
                start_offset_seconds + duration_seconds,
                path.display()
            ),
            Self::AudioSegmentDirectory { path, message } => {
                write!(
                    formatter,
                    "could not create audio segment directory {}: {message}",
                    path.display()
                )
            }
            Self::AudioSegmentCollision {
                day,
                stream,
                start,
                attempts,
            } => write!(
                formatter,
                "audio segment collision for {day}/{stream} at {start} after {attempts} attempts"
            ),
            Self::AudioSegmentDayOverflow { day, stream, start } => write!(
                formatter,
                "audio segment collision probe crosses day boundary for {day}/{stream} at {start}"
            ),
            Self::NoAudioSegmentsCreated { path } => {
                write!(
                    formatter,
                    "no audio segments created from {}",
                    path.display()
                )
            }
            Self::InvalidAttemptState { message } => {
                write!(formatter, "invalid attempt state: {message}")
            }
            Self::LockFailed { path, message } => {
                write!(
                    formatter,
                    "failed to acquire import lock for {}: {message}",
                    path.display()
                )
            }
            Self::AudioProcessingWait { detail } => {
                write!(formatter, "audio processing wait failed: {detail}")
            }
            Self::ImportIdExhausted { attempts } => {
                write!(formatter, "import id exhausted after {attempts} candidates")
            }
        }
    }
}

impl std::error::Error for ImportError {}

/// One importer module name and its reserved skeleton seam.
pub type ModuleStub = (&'static str, fn() -> Result<(), ImportError>);

/// The importer crate has no remaining reserved module seams.
pub const MODULE_STUBS: &[ModuleStub] = &[];

/// Ordered metadata retained for one staged import.
pub type OrderedMetadata = Map<String, Value>;

/// Record of a force-reimport audit action.
#[derive(Debug, Clone)]
pub struct ForceReimportAudit {
    pub import_dir: PathBuf,
    pub inventory: Value,
    pub days_affected: Vec<String>,
    pub dry_run: bool,
}

impl ForceReimportAudit {
    #[must_use]
    pub fn params(&self) -> Value {
        let mut params = Map::new();
        params.insert(
            "import_dir".to_owned(),
            Value::String(self.import_dir.display().to_string()),
        );
        params.insert("inventory".to_owned(), self.inventory.clone());
        params.insert(
            "days_affected".to_owned(),
            Value::Array(
                self.days_affected
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect(),
            ),
        );
        params.insert("dry_run".to_owned(), Value::Bool(self.dry_run));
        Value::Object(params)
    }
}

/// Failure returned by the force-reimport audit sink.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AuditSinkError {
    pub message: String,
}

impl fmt::Display for AuditSinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for AuditSinkError {}

/// Failure returned while removing a force-reimport directory.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RemovalError {
    pub message: String,
}

impl fmt::Display for RemovalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RemovalError {}

/// Ordered effects for a forced reimport.
///
/// The production journal-action sink is wired by a later owner-facing verb.
/// Keeping both effects in this port makes their order testable without adding a
/// production dependency on the facets writer.
pub trait ImportForceEffects {
    fn append_force_reimport(&self, audit: &ForceReimportAudit) -> Result<(), AuditSinkError>;

    fn remove_import_directory(&self, import_dir: &Path) -> Result<(), RemovalError>;
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unified lifecycle producer for native Image and PDF/Document imports.

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use solstone_core_generate::{ClientError, GenerateRequest, GenerateResponse};
use solstone_core_import::RegistrySource;
use solstone_core_import::events::{
    EventEmitter, ImporterCompleted, ImporterError, ImporterErrorStatus, ImporterStarted,
    emit_importer_completed, emit_importer_error, emit_importer_started,
};
use solstone_core_import::heartbeat::{HeartbeatExit, ImportHeartbeat};
use solstone_core_import::metadata::{
    AttemptFailureStage, AttemptRead, AttemptState, IMPORT_FAILED_REASON,
    IMPORT_UNCONFIRMED_REASON, admit_running_attempt, get_attempt_facts, read_attempt_facts,
    read_provenance, record_completed_attempt_unlocked,
    record_completed_attempt_with_input_failures_unlocked, record_unconfirmed_attempt,
    record_unconfirmed_attempt_unlocked,
};
use solstone_core_import::publish::{
    PublicationInput, PublicationOperations, PublicationRecord, PublicationStatus,
    publish_with_operations,
};

use crate::document::{
    self, DocumentImportRequest, DocumentInstallOutcome, DocumentModelClient, DocumentStep4Failure,
    PdfWorker,
};
use crate::image::{self, DescriptionOutcome, WireClient};

/// Null wire client for non-vision execution paths or tests.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullWireClient;

impl WireClient for NullWireClient {
    fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        Err(ClientError::Resolve(
            "NullWireClient does not execute requests".to_owned(),
        ))
    }
}

/// Null PDF worker for image execution paths or tests.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullPdfWorker;

impl PdfWorker for NullPdfWorker {
    fn execute(
        &self,
        _request: &document::PdfWorkerRequest,
    ) -> Result<document::PdfPayload, document::WorkerFailure> {
        Err(document::WorkerFailure::Process {
            exit_code: Some(1),
            error: "NullPdfWorker does not execute worker requests".to_owned(),
            detail: None,
        })
    }
}

/// Null document model client for non-document execution paths or tests.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullDocumentModelClient;

impl DocumentModelClient for NullDocumentModelClient {
    fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        Err(ClientError::Resolve(
            "NullDocumentModelClient does not execute model requests".to_owned(),
        ))
    }
}

#[derive(Clone)]
pub struct NativeProducerRequest<'a> {
    pub journal_root: &'a Path,
    pub source_path: &'a Path,
    pub import_id: &'a str,
    pub source: RegistrySource,
    pub revision: Option<&'a str>,
    pub password: Option<&'a str>,
    pub force: bool,
    pub expected_generation: Option<u64>,
    pub heartbeat_interval: Option<std::time::Duration>,
    pub owner_timestamp: Option<&'a str>,
    pub fallback_timestamp: Option<&'a str>,
    #[cfg(test)]
    pub before_publication: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

impl<'a> std::fmt::Debug for NativeProducerRequest<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeProducerRequest")
            .field("journal_root", &self.journal_root)
            .field("source_path", &self.source_path)
            .field("import_id", &self.import_id)
            .field("source", &self.source)
            .field("revision", &self.revision)
            .field("force", &self.force)
            .field("expected_generation", &self.expected_generation)
            .field("heartbeat_interval", &self.heartbeat_interval)
            .field("owner_timestamp", &self.owner_timestamp)
            .field("fallback_timestamp", &self.fallback_timestamp)
            .finish()
    }
}

#[derive(Debug)]
pub struct NativeProducerOutcome {
    pub import_id: String,
    pub entries_written: u64,
    pub total_files_created: u64,
    pub files_created: Vec<PathBuf>,
    pub duration_ms: u64,
    pub days_affected: Vec<String>,
    pub unavailable_description: Option<String>,
    pub unavailable_pages: Option<u64>,
    pub publication: Option<PublicationRecord>,
    pub errors: Vec<String>,
    input_complete: bool,
    folder_outputs: Vec<(PathBuf, String)>,
}

#[derive(Debug)]
pub enum NativeProducerError {
    AttemptInitFailed { detail: String },
    SourceFailed { detail: String },
    PublicationFailed { detail: String },
    UnsupportedSource { source: RegistrySource },
}

impl std::fmt::Display for NativeProducerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttemptInitFailed { detail } => {
                write!(f, "failed to record running attempt: {detail}")
            }
            Self::SourceFailed { detail } => write!(f, "source processing failed: {detail}"),
            Self::PublicationFailed { detail } => write!(f, "publication failed: {detail}"),
            Self::UnsupportedSource { source } => {
                write!(f, "unsupported native source: {}", source.name())
            }
        }
    }
}

impl std::error::Error for NativeProducerError {}

impl From<NativeProducerError> for HeartbeatExit<NativeProducerError> {
    fn from(error: NativeProducerError) -> Self {
        // The lock's `?` converts through this. It does not stop the heartbeat; Drop does.
        HeartbeatExit::residual(error)
    }
}

fn resolve_unbound_import_id(request: &NativeProducerRequest<'_>) -> Result<String, String> {
    let requested = solstone_core_import::validate_timestamp(request.import_id)
        .map_err(|error| error.to_string())?;
    let bound = solstone_core_import::bind_import_record(
        request.journal_root,
        &requested,
        Some(request.source_path),
    )
    .map_err(|error| error.to_string())?;
    Ok(bound.import_id.as_str().to_owned())
}

fn emit_pre_publication_abort_event(
    emitter: &EventEmitter<'_>,
    import_id: &str,
    generation: u64,
    attempt_id: &str,
    provenance: &Result<
        Option<solstone_core_import::ImportMetadata>,
        solstone_core_import::ImportError,
    >,
) {
    match provenance
        .as_ref()
        .ok()
        .and_then(|opt| opt.as_ref())
        .map(read_attempt_facts)
    {
        Some(AttemptRead::Present(facts)) => {
            if facts.generation > generation
                || (facts.generation == generation && facts.state == AttemptState::Completed)
            {
                return;
            }
            if facts.generation == generation
                && facts.state == AttemptState::Unconfirmed
                && facts.failure_reason.as_deref() == Some(IMPORT_FAILED_REASON)
            {
                let stage = match facts
                    .failure_stage
                    .as_deref()
                    .and_then(AttemptFailureStage::from_stored)
                {
                    Some(AttemptFailureStage::Publication) => "publication",
                    _ => "execution",
                };
                emit_importer_error(
                    emitter,
                    &ImporterError {
                        import_id: import_id.to_owned(),
                        status: Some(ImporterErrorStatus::Failed),
                        stage: stage.to_owned(),
                        error: IMPORT_FAILED_REASON.to_owned(),
                        duration_ms: 0,
                        partial_outputs: vec![],
                        generation: Some(generation),
                        attempt_id: Some(attempt_id.to_owned()),
                    },
                );
                return;
            }
            emit_importer_error(
                emitter,
                &ImporterError {
                    import_id: import_id.to_owned(),
                    status: Some(ImporterErrorStatus::Unconfirmed),
                    stage: "interrupted".to_owned(),
                    error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                    duration_ms: 0,
                    partial_outputs: vec![],
                    generation: Some(generation),
                    attempt_id: Some(attempt_id.to_owned()),
                },
            );
        }
        None | Some(AttemptRead::Absent | AttemptRead::Malformed) => {
            emit_importer_error(
                emitter,
                &ImporterError {
                    import_id: import_id.to_owned(),
                    status: Some(ImporterErrorStatus::Unavailable),
                    stage: "storage".to_owned(),
                    error: "import status unavailable".to_owned(),
                    duration_ms: 0,
                    partial_outputs: vec![],
                    generation: Some(generation),
                    attempt_id: Some(attempt_id.to_owned()),
                },
            );
        }
    }
}

pub fn run_native_producer(
    request: NativeProducerRequest<'_>,
    wire: &dyn WireClient,
    pdf_worker: &dyn PdfWorker,
    doc_model: &dyn DocumentModelClient,
    publication: &dyn PublicationOperations,
) -> Result<NativeProducerOutcome, NativeProducerError> {
    if request.source != RegistrySource::Image && request.source != RegistrySource::Document {
        return Err(NativeProducerError::UnsupportedSource {
            source: request.source,
        });
    }

    // Callers that already admitted pass `expected_generation` and the selected
    // id. Without that, a different byte string must not resume or rewrite the
    // record addressed by the request.
    let resolved_import_id = if request.expected_generation.is_none() {
        match resolve_unbound_import_id(&request) {
            Ok(import_id) => import_id,
            Err(detail) => return Err(NativeProducerError::AttemptInitFailed { detail }),
        }
    } else {
        request.import_id.to_owned()
    };
    let request = NativeProducerRequest {
        import_id: &resolved_import_id,
        ..request
    };

    let started_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    // Step 1: Ensure running attempt is admitted and matches expected generation (fail closed)
    let (generation, attempt_id) = {
        let provenance_res = read_provenance(request.journal_root, request.import_id);
        let existing = provenance_res
            .as_ref()
            .ok()
            .and_then(|opt| opt.as_ref())
            .and_then(get_attempt_facts);
        if let Some(expected) = request.expected_generation {
            let Some(f) =
                existing.filter(|f| f.state == AttemptState::Running && f.generation == expected)
            else {
                let emitter = EventEmitter::new(request.journal_root, None);
                emit_pre_publication_abort_event(
                    &emitter,
                    request.import_id,
                    expected,
                    &format!("{}:{expected}", request.import_id),
                    &provenance_res,
                );
                return Err(NativeProducerError::AttemptInitFailed {
                    detail: format!(
                        "running attempt generation mismatch for {}: expected generation {}",
                        request.import_id, expected
                    ),
                });
            };
            (f.generation, f.attempt_id)
        } else if let Some(f) = existing.filter(|f| f.state == AttemptState::Running) {
            // Carrying on with it means holding it, or it reads as abandoned while this runs.
            if let Err(err) = solstone_core_import::resume_running_attempt(
                request.journal_root,
                request.import_id,
            ) {
                return Err(NativeProducerError::AttemptInitFailed {
                    detail: err.to_string(),
                });
            }
            (f.generation, f.attempt_id)
        } else {
            match admit_running_attempt(
                request.journal_root,
                request.import_id,
                started_at_ms,
                Some(request.source.name()),
            ) {
                Ok(f) => (f.generation, f.attempt_id),
                Err(err) => {
                    return Err(NativeProducerError::AttemptInitFailed {
                        detail: err.to_string(),
                    });
                }
            }
        }
    };

    if request.source == RegistrySource::Document {
        solstone_core_import::originals::capture_choice(
            request.journal_root,
            request.import_id,
            request.source.name(),
        )
        .map_err(|detail| NativeProducerError::AttemptInitFailed { detail })?;
    }
    let stream = match request.source {
        RegistrySource::Image => "import.image".to_owned(),
        RegistrySource::Document => "import.document".to_owned(),
        _ => "import".to_owned(),
    };

    // Step 2: Emit importer.started
    let emitter = EventEmitter::new(request.journal_root, None);
    emit_importer_started(
        &emitter,
        &ImporterStarted {
            import_id: request.import_id.to_owned(),
            input_file: request.source_path.to_string_lossy().into_owned(),
            file_type: request.source.name().to_owned(),
            day: String::new(),
            facet: None,
            setting: None,
            options: serde_json::Map::new(),
            stage: "execution".to_owned(),
            stream: stream.clone(),
            generation: Some(generation),
            attempt_id: Some(attempt_id.clone()),
        },
    );

    let started = Instant::now();
    let heartbeat = ImportHeartbeat::start(
        request.heartbeat_interval,
        request.journal_root.to_path_buf(),
        request.import_id.to_owned(),
        generation,
        attempt_id.clone(),
        "execution".to_owned(),
        started,
    );

    let exit: Result<HeartbeatExit<NativeProducerOutcome>, HeartbeatExit<NativeProducerError>> =
        (|| {
            // Step 3: Source heavy processing OUTSIDE publication lock
            enum PreparedSource {
                Image(Box<image::PreparedImage>),
                AttachedPhoto(
                    Box<image::PreparedPhotoAttachment>,
                    image::ImageImportOptions,
                ),
                Document(document::PreparedDocumentImport),
            }

            let prepared_source = match request.source {
                RegistrySource::Image => {
                    let provenance = read_provenance(request.journal_root, request.import_id)
                        .ok()
                        .flatten();
                    let str_field = |key: &str| {
                        provenance
                            .as_ref()
                            .and_then(|meta| meta.get(key))
                            .and_then(serde_json::Value::as_str)
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(ToOwned::to_owned)
                    };
                    let options = image::ImageImportOptions {
                        caption: str_field("caption"),
                        client_captured_at: str_field("captured_at"),
                        original_filename: str_field("original_filename"),
                        ..Default::default()
                    };
                    match image::find_matching_live_photo_for_direct_import(
                        request.journal_root,
                        request.source_path,
                        &options,
                    ) {
                        Ok(Some(attachment)) => {
                            PreparedSource::AttachedPhoto(Box::new(attachment), options)
                        }
                        Ok(None) => match image::prepare_manual_image_with_options(
                            request.source_path,
                            wire,
                            &solstone_core_journal_config::owner_zone(request.journal_root),
                            request.owner_timestamp,
                            request.fallback_timestamp,
                            options,
                        ) {
                            Ok(prep) => PreparedSource::Image(Box::new(prep)),
                            Err(err) => {
                                let finished_at_ms = SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_millis()
                                    as u64;
                                let duration_ms = finished_at_ms.saturating_sub(started_at_ms);
                                let _ = record_unconfirmed_attempt(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_FAILED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Execution),
                                );
                                return heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Failed),
                                            stage: "execution".to_owned(),
                                            error: IMPORT_FAILED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::SourceFailed {
                                        detail: err.to_string(),
                                    })
                                });
                            }
                        },
                        Err(err) => {
                            let finished_at_ms = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_millis()
                                as u64;
                            let duration_ms = finished_at_ms.saturating_sub(started_at_ms);
                            let _ = record_unconfirmed_attempt(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_FAILED_REASON.to_owned()),
                                Some(AttemptFailureStage::Execution),
                            );
                            return heartbeat.finish_then(|| {
                                emit_importer_error(
                                    &emitter,
                                    &ImporterError {
                                        import_id: request.import_id.to_owned(),
                                        status: Some(ImporterErrorStatus::Failed),
                                        stage: "execution".to_owned(),
                                        error: IMPORT_FAILED_REASON.to_owned(),
                                        duration_ms,
                                        partial_outputs: vec![],
                                        generation: Some(generation),
                                        attempt_id: Some(attempt_id.clone()),
                                    },
                                );
                                Err(NativeProducerError::SourceFailed {
                                    detail: err.to_string(),
                                })
                            });
                        }
                    }
                }
                RegistrySource::Document => {
                    let import_dir = request.journal_root.join("imports").join(request.import_id);
                    let doc_req = DocumentImportRequest {
                        source: request.source_path,
                        journal_root: request.journal_root,
                        import_dir: &import_dir,
                        import_id: request.import_id,
                        revision: request.revision,
                        password: request.password,
                        force: request.force,
                        now: SystemTime::now(),
                        owner_timestamp: request.owner_timestamp,
                        fallback_timestamp: request.fallback_timestamp,
                    };
                    let prep = document::prepare_document_import(&doc_req, pdf_worker, doc_model);
                    if prep.items.is_empty() && !prep.hard_failures.is_empty() {
                        let finished_at_ms = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_millis() as u64;
                        let duration_ms = finished_at_ms.saturating_sub(started_at_ms);
                        let err_msg = prep.hard_failures.join("; ");
                        if !solstone_core_import::work_continues() {
                            let _ = record_unconfirmed_attempt(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                Some(AttemptFailureStage::Interrupted),
                            );
                            return heartbeat.finish_then(|| {
                                Err(NativeProducerError::SourceFailed { detail: err_msg })
                            });
                        }
                        let _ = record_unconfirmed_attempt(
                            request.journal_root,
                            request.import_id,
                            generation,
                            finished_at_ms,
                            Some(IMPORT_FAILED_REASON.to_owned()),
                            Some(AttemptFailureStage::Execution),
                        );
                        return heartbeat.finish_then(|| {
                            emit_importer_error(
                                &emitter,
                                &ImporterError {
                                    import_id: request.import_id.to_owned(),
                                    status: Some(ImporterErrorStatus::Failed),
                                    stage: "execution".to_owned(),
                                    error: IMPORT_FAILED_REASON.to_owned(),
                                    duration_ms,
                                    partial_outputs: vec![],
                                    generation: Some(generation),
                                    attempt_id: Some(attempt_id.clone()),
                                },
                            );
                            Err(NativeProducerError::SourceFailed { detail: err_msg })
                        });
                    }
                    PreparedSource::Document(prep)
                }
                _ => unreachable!(),
            };

            // Test hook before taking publication lock
            #[cfg(test)]
            if let Some(hook) = &request.before_publication {
                hook();
            }

            // Step 4: Publication Critical Section under hold_import_lock
            let mut lock = solstone_core_import::metadata::hold_import_lock(
                request.journal_root,
                request.import_id,
            )
            .map_err(|error| NativeProducerError::PublicationFailed {
                detail: format!("the import is busy: {error}"),
            })?;

            // Check generation under lock
            let provenance_res = read_provenance(request.journal_root, request.import_id);
            let current_facts = provenance_res
                .as_ref()
                .ok()
                .and_then(|opt| opt.as_ref())
                .and_then(get_attempt_facts);
            if current_facts.as_ref().map(|f| (f.generation, f.state))
                != Some((generation, AttemptState::Running))
            {
                // Interrupted, superseded, or unreadable: do NOT write publication record or imported.json.
                return heartbeat.finish_then(|| {
                    emit_pre_publication_abort_event(
                        &emitter,
                        request.import_id,
                        generation,
                        &attempt_id,
                        &provenance_res,
                    );
                    Err(NativeProducerError::PublicationFailed {
                        detail: IMPORT_UNCONFIRMED_REASON.to_owned(),
                    })
                });
            }

            match prepared_source {
                PreparedSource::Image(_) | PreparedSource::AttachedPhoto(_, _) => {
                    let image_result: Result<image::ImageImportResult, image::ImageImportError> =
                        match prepared_source {
                            PreparedSource::Image(prep_img) => image::install_and_publish_image(
                                &prep_img,
                                request.journal_root,
                                request.import_id,
                                publication,
                                None,
                            ),
                            PreparedSource::AttachedPhoto(att, fallback_options) => {
                                match image::attach_direct_import_to_existing_photo(
                                    &att,
                                    request.journal_root,
                                    request.import_id,
                                    None,
                                ) {
                                    Ok(Some(attached)) => Ok(attached),
                                    Ok(None) => {
                                        // Matched segment vanished before Step 4: release the
                                        // import publication lock BEFORE invoking vision inference,
                                        // then re-acquire and re-check generation before publish.
                                        drop(lock);
                                        let prepared =
                                            match image::prepare_manual_image_with_options(
                                                request.source_path,
                                                wire,
                                                &solstone_core_journal_config::owner_zone(
                                                    request.journal_root,
                                                ),
                                                request.owner_timestamp,
                                                request.fallback_timestamp,
                                                fallback_options,
                                            ) {
                                                Ok(prep) => prep,
                                                Err(err) => {
                                                    let finished_at_ms = SystemTime::now()
                                                        .duration_since(UNIX_EPOCH)
                                                        .unwrap_or_default()
                                                        .as_millis()
                                                        as u64;
                                                    let duration_ms = finished_at_ms
                                                        .saturating_sub(started_at_ms);
                                                    let _ = record_unconfirmed_attempt(
                                                        request.journal_root,
                                                        request.import_id,
                                                        generation,
                                                        finished_at_ms,
                                                        Some(IMPORT_FAILED_REASON.to_owned()),
                                                        Some(AttemptFailureStage::Execution),
                                                    );
                                                    return heartbeat.finish_then(|| {
                                                        emit_importer_error(
                                                            &emitter,
                                                            &ImporterError {
                                                                import_id: request
                                                                    .import_id
                                                                    .to_owned(),
                                                                status: Some(
                                                                    ImporterErrorStatus::Failed,
                                                                ),
                                                                stage: "execution".to_owned(),
                                                                error: IMPORT_FAILED_REASON
                                                                    .to_owned(),
                                                                duration_ms,
                                                                partial_outputs: vec![],
                                                                generation: Some(generation),
                                                                attempt_id: Some(
                                                                    attempt_id.clone(),
                                                                ),
                                                            },
                                                        );
                                                        Err(NativeProducerError::SourceFailed {
                                                            detail: err.to_string(),
                                                        })
                                                    });
                                                }
                                            };
                                        lock = solstone_core_import::metadata::hold_import_lock(
                                            request.journal_root,
                                            request.import_id,
                                        )
                                        .map_err(
                                            |error| NativeProducerError::PublicationFailed {
                                                detail: format!("the import is busy: {error}"),
                                            },
                                        )?;
                                        let rechecked_res = read_provenance(
                                            request.journal_root,
                                            request.import_id,
                                        );
                                        let rechecked = rechecked_res
                                            .as_ref()
                                            .ok()
                                            .and_then(|opt| opt.as_ref())
                                            .and_then(get_attempt_facts);
                                        if rechecked.as_ref().map(|f| (f.generation, f.state))
                                            != Some((generation, AttemptState::Running))
                                        {
                                            return heartbeat.finish_then(|| {
                                                emit_pre_publication_abort_event(
                                                    &emitter,
                                                    request.import_id,
                                                    generation,
                                                    &attempt_id,
                                                    &rechecked_res,
                                                );
                                                Err(NativeProducerError::PublicationFailed {
                                                    detail: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                                })
                                            });
                                        }
                                        image::install_and_publish_image(
                                            &prepared,
                                            request.journal_root,
                                            request.import_id,
                                            publication,
                                            None,
                                        )
                                    }
                                    Err(err) => Err(err),
                                }
                            }
                            PreparedSource::Document(_) => unreachable!(),
                        };
                    let _lock_guard = &lock;
                    let image_outcome = match image_result {
                        Ok(out) => out,
                        Err(err) => {
                            let finished_at_ms = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_millis()
                                as u64;
                            let duration_ms = finished_at_ms.saturating_sub(started_at_ms);
                            let stopped = matches!(err, image::ImageImportError::Stopped);
                            let _ = record_unconfirmed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(
                                    if stopped {
                                        IMPORT_UNCONFIRMED_REASON
                                    } else {
                                        IMPORT_FAILED_REASON
                                    }
                                    .to_owned(),
                                ),
                                Some(if stopped {
                                    AttemptFailureStage::Interrupted
                                } else {
                                    AttemptFailureStage::Publication
                                }),
                            );
                            return heartbeat.finish_then(|| {
                                if !stopped {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Failed),
                                            stage: "publication".to_owned(),
                                            error: IMPORT_FAILED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                }
                                Err(NativeProducerError::PublicationFailed {
                                    detail: err.to_string(),
                                })
                            });
                        }
                    };

                    let import_dir = request.journal_root.join("imports").join(request.import_id);
                    let may_write = || {
                        read_provenance(request.journal_root, request.import_id)
                            .ok()
                            .flatten()
                            .and_then(|m| get_attempt_facts(&m))
                            .map(|f| f.generation == generation)
                            .unwrap_or(false)
                    };
                    let attached_to_photos = image_outcome.created_segment.stream
                        == solstone_core_segment::PHOTOS_SOURCE;
                    let owned_segments = if attached_to_photos {
                        Vec::new()
                    } else {
                        vec![image_outcome.created_segment.clone()]
                    };
                    let emitted_stream = if attached_to_photos {
                        image_outcome.created_segment.stream.clone()
                    } else {
                        stream
                    };
                    let pub_rec_res = publish_with_operations(
                        PublicationInput {
                            journal: request.journal_root,
                            import_dir: Some(&import_dir),
                            import_id: request.import_id,
                            importer: "image",
                            revision: request.revision,
                            segments: &owned_segments,
                            files_created: &image_outcome.files_created,
                            index_only: &[],
                            may_write_record: Some(&may_write),
                        },
                        publication,
                    );

                    let finished_at_ms = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let duration_ms = finished_at_ms.saturating_sub(started_at_ms);

                    let unavailable_description = match &image_outcome.description {
                        DescriptionOutcome::Unavailable { reason } => Some(reason.clone()),
                        _ => None,
                    };

                    match pub_rec_res {
                        Err(
                            solstone_core_import::publish::PublishError::NotAdmitted
                            | solstone_core_import::publish::PublishError::Superseded,
                        ) => {
                            let _ = record_unconfirmed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                Some(AttemptFailureStage::Interrupted),
                            );
                            heartbeat.finish_then(|| {
                                Err(NativeProducerError::PublicationFailed {
                                    detail: "one or more publication operations failed".to_owned(),
                                })
                            })
                        }
                        Ok(pub_rec) if pub_rec.status == PublicationStatus::Success => {
                            if let Err(meta_err) = record_completed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(duration_ms),
                                unavailable_description.clone(),
                            ) {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Finalization),
                                );
                                return heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Unconfirmed),
                                            stage: "finalization".to_owned(),
                                            error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::PublicationFailed {
                                        detail: meta_err.to_string(),
                                    })
                                });
                            }
                            heartbeat.finish_then(|| {
                                emit_importer_completed(
                                    &emitter,
                                    &ImporterCompleted {
                                        import_id: request.import_id.to_owned(),
                                        stage: "complete".to_owned(),
                                        duration_ms,
                                        total_files_created: image_outcome.files_created.len()
                                            as u64,
                                        output_files: image_outcome
                                            .files_created
                                            .iter()
                                            .map(|p| p.to_string_lossy().into_owned())
                                            .collect(),
                                        metadata_file: import_dir
                                            .join("import.json")
                                            .to_string_lossy()
                                            .into_owned(),
                                        stages_run: vec![
                                            "execution".to_owned(),
                                            "publication".to_owned(),
                                        ],
                                        segments: vec![image_outcome.created_segment.segment],
                                        stream: emitted_stream,
                                        source_type: Some("image".to_owned()),
                                        source_display: Some("Image".to_owned()),
                                        entries_written: 1,
                                        entities_seeded: 0,
                                        date_range: Some((
                                            image_outcome
                                                .days_affected
                                                .first()
                                                .cloned()
                                                .unwrap_or_default(),
                                            image_outcome
                                                .days_affected
                                                .last()
                                                .cloned()
                                                .unwrap_or_default(),
                                        )),
                                        generation: Some(generation),
                                        attempt_id: Some(attempt_id.clone()),
                                        errors: Vec::new(),
                                    },
                                );
                                Ok(NativeProducerOutcome {
                                    import_id: request.import_id.to_owned(),
                                    entries_written: 1,
                                    total_files_created: image_outcome.files_created.len() as u64,
                                    files_created: image_outcome.files_created.clone(),
                                    duration_ms,
                                    days_affected: image_outcome.days_affected,
                                    unavailable_description,
                                    unavailable_pages: None,
                                    publication: Some(pub_rec),
                                    errors: Vec::new(),
                                    input_complete: true,
                                    folder_outputs: Vec::new(),
                                })
                            })
                        }
                        Ok(_) => {
                            let _ = record_unconfirmed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_FAILED_REASON.to_owned()),
                                Some(AttemptFailureStage::Publication),
                            );
                            heartbeat.finish_then(|| {
                                emit_importer_error(
                                    &emitter,
                                    &ImporterError {
                                        import_id: request.import_id.to_owned(),
                                        status: Some(ImporterErrorStatus::Failed),
                                        stage: "publication".to_owned(),
                                        error: IMPORT_FAILED_REASON.to_owned(),
                                        duration_ms,
                                        partial_outputs: vec![],
                                        generation: Some(generation),
                                        attempt_id: Some(attempt_id.clone()),
                                    },
                                );
                                Err(NativeProducerError::PublicationFailed {
                                    detail: "one or more publication operations failed".to_owned(),
                                })
                            })
                        }
                        Err(pub_err) => {
                            let _ = record_unconfirmed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                Some(AttemptFailureStage::Publication),
                            );
                            heartbeat.finish_then(|| {
                                emit_importer_error(
                                    &emitter,
                                    &ImporterError {
                                        import_id: request.import_id.to_owned(),
                                        status: Some(ImporterErrorStatus::Unconfirmed),
                                        stage: "publication".to_owned(),
                                        error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                        duration_ms,
                                        partial_outputs: vec![],
                                        generation: Some(generation),
                                        attempt_id: Some(attempt_id.clone()),
                                    },
                                );
                                Err(NativeProducerError::PublicationFailed {
                                    detail: pub_err.to_string(),
                                })
                            })
                        }
                    }
                }
                PreparedSource::Document(prep_doc) => {
                    let import_dir = request.journal_root.join("imports").join(request.import_id);
                    let doc_req = DocumentImportRequest {
                        source: request.source_path,
                        journal_root: request.journal_root,
                        import_dir: &import_dir,
                        import_id: request.import_id,
                        revision: request.revision,
                        password: request.password,
                        force: request.force,
                        now: SystemTime::now(),
                        owner_timestamp: request.owner_timestamp,
                        fallback_timestamp: request.fallback_timestamp,
                    };
                    let may_write = || {
                        read_provenance(request.journal_root, request.import_id)
                            .ok()
                            .flatten()
                            .and_then(|m| get_attempt_facts(&m))
                            .map(|f| f.generation == generation)
                            .unwrap_or(false)
                    };
                    let DocumentInstallOutcome {
                        result: import_res,
                        step4_failure,
                    } = document::install_and_publish_document_outcome(
                        &prep_doc,
                        &doc_req,
                        publication,
                        Some(&may_write),
                    );

                    let finished_at_ms = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let duration_ms = finished_at_ms.saturating_sub(started_at_ms);

                    let proj = solstone_core_import::project_import_result(
                        request.journal_root,
                        request.import_id,
                    );

                    let is_success = import_res.entries_written > 0
                        && import_res.hard_failures.is_empty()
                        && proj.entries_written == Some(import_res.entries_written)
                        && step4_failure.is_none();

                    if is_success {
                        // Inputs that failed while others imported are recorded on the attempt, so a
                        // reload still shows a partial outcome instead of a clean success.
                        let completion = if import_res.errors.is_empty() {
                            record_completed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(duration_ms),
                                None,
                            )
                        } else {
                            record_completed_attempt_with_input_failures_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(duration_ms),
                                import_res.errors.len() as u64,
                            )
                        };
                        if let Err(meta_err) = completion {
                            let _ = record_unconfirmed_attempt_unlocked(
                                request.journal_root,
                                request.import_id,
                                generation,
                                finished_at_ms,
                                Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                Some(AttemptFailureStage::Finalization),
                            );
                            return heartbeat.finish_then(|| {
                                emit_importer_error(
                                    &emitter,
                                    &ImporterError {
                                        import_id: request.import_id.to_owned(),
                                        status: Some(ImporterErrorStatus::Unconfirmed),
                                        stage: "finalization".to_owned(),
                                        error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                        duration_ms,
                                        partial_outputs: vec![],
                                        generation: Some(generation),
                                        attempt_id: Some(attempt_id.clone()),
                                    },
                                );
                                Err(NativeProducerError::PublicationFailed {
                                    detail: meta_err.to_string(),
                                })
                            });
                        }

                        heartbeat.finish_then(|| {
                            emit_importer_completed(
                                &emitter,
                                &ImporterCompleted {
                                    import_id: request.import_id.to_owned(),
                                    stage: "complete".to_owned(),
                                    duration_ms,
                                    total_files_created: import_res.files_created.len() as u64,
                                    output_files: import_res.files_created.clone(),
                                    metadata_file: import_dir
                                        .join("import.json")
                                        .to_string_lossy()
                                        .into_owned(),
                                    stages_run: vec![
                                        "execution".to_owned(),
                                        "publication".to_owned(),
                                    ],
                                    segments: import_res
                                        .segments
                                        .as_ref()
                                        .map(|segs| segs.iter().map(|(_, s)| s.clone()).collect())
                                        .unwrap_or_default(),
                                    stream,
                                    source_type: Some("document".to_owned()),
                                    source_display: Some("Document".to_owned()),
                                    entries_written: proj
                                        .entries_written
                                        .unwrap_or(import_res.entries_written),
                                    entities_seeded: 0,
                                    date_range: proj
                                        .date_range
                                        .clone()
                                        .or(import_res.date_range.clone()),
                                    generation: Some(generation),
                                    attempt_id: Some(attempt_id.clone()),
                                    errors: import_res.errors.clone(),
                                },
                            );
                            Ok(NativeProducerOutcome {
                                import_id: request.import_id.to_owned(),
                                entries_written: proj
                                    .entries_written
                                    .unwrap_or(import_res.entries_written),
                                total_files_created: proj
                                    .total_files_created
                                    .unwrap_or(import_res.files_created.len() as u64),
                                files_created: import_res
                                    .files_created
                                    .iter()
                                    .map(PathBuf::from)
                                    .collect(),
                                duration_ms,
                                days_affected: proj.days_affected,
                                unavailable_description: proj.unavailable_description,
                                unavailable_pages: proj.unavailable_pages,
                                publication: None,
                                input_complete: request.source_path.is_file()
                                    && prep_doc.items.len() == 1
                                    && prep_doc.items[0].prepared.extraction_complete()
                                    && import_res.entries_written == 1,
                                folder_outputs: if request.source_path.is_dir()
                                    && import_res.entries_written as usize == prep_doc.items.len()
                                    && import_res.errors.is_empty()
                                    && prep_doc
                                        .items
                                        .iter()
                                        .all(|item| item.prepared.extraction_complete())
                                {
                                    prep_doc
                                        .items
                                        .iter()
                                        .map(|item| (item.source.clone(), item.source_hash.clone()))
                                        .collect()
                                } else {
                                    Vec::new()
                                },
                                errors: import_res.errors,
                            })
                        })
                    } else {
                        let detail = if import_res.hard_failures.is_empty() {
                            "the document import produced no entries".to_owned()
                        } else {
                            import_res.hard_failures.join("; ")
                        };
                        match step4_failure {
                            Some(DocumentStep4Failure::Interrupted) => {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Interrupted),
                                );
                                heartbeat.finish_then(|| {
                                    Err(NativeProducerError::SourceFailed { detail })
                                })
                            }
                            Some(DocumentStep4Failure::PublicationUnconfirmed) => {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Publication),
                                );
                                heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Unconfirmed),
                                            stage: "publication".to_owned(),
                                            error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::PublicationFailed { detail })
                                })
                            }
                            Some(DocumentStep4Failure::PublicationFailed) => {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_FAILED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Publication),
                                );
                                heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Failed),
                                            stage: "publication".to_owned(),
                                            error: IMPORT_FAILED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::PublicationFailed { detail })
                                })
                            }
                            None if import_res.entries_written > 0
                                && import_res.hard_failures.is_empty() =>
                            {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Publication),
                                );
                                heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Unconfirmed),
                                            stage: "publication".to_owned(),
                                            error: IMPORT_UNCONFIRMED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::PublicationFailed { detail })
                                })
                            }
                            None => {
                                let _ = record_unconfirmed_attempt_unlocked(
                                    request.journal_root,
                                    request.import_id,
                                    generation,
                                    finished_at_ms,
                                    Some(IMPORT_FAILED_REASON.to_owned()),
                                    Some(AttemptFailureStage::Execution),
                                );
                                heartbeat.finish_then(|| {
                                    emit_importer_error(
                                        &emitter,
                                        &ImporterError {
                                            import_id: request.import_id.to_owned(),
                                            status: Some(ImporterErrorStatus::Failed),
                                            stage: "execution".to_owned(),
                                            error: IMPORT_FAILED_REASON.to_owned(),
                                            duration_ms,
                                            partial_outputs: vec![],
                                            generation: Some(generation),
                                            attempt_id: Some(attempt_id.clone()),
                                        },
                                    );
                                    Err(NativeProducerError::SourceFailed { detail })
                                })
                            }
                        }
                    }
                }
            }
        })();
    let outcome = exit
        .map(HeartbeatExit::into_inner)
        .map_err(HeartbeatExit::into_inner)?;
    if outcome.input_complete {
        solstone_core_import::originals::discard_finished_upload(
            request.journal_root,
            request.import_id,
            request.source_path,
            generation,
            true,
        )
        .map_err(|detail| NativeProducerError::SourceFailed { detail })?;
    }
    if !outcome.folder_outputs.is_empty() {
        solstone_core_import::originals::discard_folder_members(
            request.journal_root,
            request.import_id,
            generation,
            &outcome.folder_outputs,
            true,
        )
        .map_err(|detail| NativeProducerError::SourceFailed { detail })?;
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use solstone_core_import::QueueFileOutcome;
    use solstone_core_import::publish::CreatedSegment;
    use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};
    use std::fs;
    use std::path::PathBuf;

    pub(super) const TINY_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    pub(super) struct FakePdfWorker {
        payload: document::PdfPayload,
    }

    impl FakePdfWorker {
        pub(super) fn new(payload: document::PdfPayload) -> Self {
            Self { payload }
        }
    }

    impl document::PdfWorker for FakePdfWorker {
        fn execute(
            &self,
            _request: &document::PdfWorkerRequest,
        ) -> Result<document::PdfPayload, document::WorkerFailure> {
            Ok(self.payload.clone())
        }
    }

    pub(super) struct FailingPublicationOps;

    impl PublicationOperations for FailingPublicationOps {
        fn advance_stream(
            &self,
            _journal: &Path,
            _segment: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            Err(UnboundStreamAdvanceError::MarkerWrite {
                path: PathBuf::new(),
                source: solstone_core_journal_io::AtomicWriteError::Io {
                    path: PathBuf::new(),
                    source: std::io::Error::other("forced failure"),
                },
            })
        }

        fn enqueue_path(&self, _journal: &Path, _path: &Path) -> Result<QueueFileOutcome, String> {
            Ok(QueueFileOutcome::Queued)
        }

        fn touch_stream_health_marker(&self, _journal: &Path, _day: &str) -> Result<(), String> {
            Err("forced health marker failure".to_owned())
        }

        fn emit_observed(
            &self,
            _journal: &Path,
            _revision: Option<&str>,
            _day: &str,
            _segment: &str,
            _stream: &str,
        ) {
        }

        fn emit_enrichment_ready(
            &self,
            _journal: &Path,
            _revision: Option<&str>,
            _import_id: &str,
            _importer: &str,
            _days: &[String],
            _entries_written: u64,
        ) {
        }

        fn emit_drain(&self, _journal: &Path, _revision: Option<&str>, _day: &str) {}
    }

    /// Real publication operations, except that the day's health marker can be touched
    /// only once: the touch when the original is installed succeeds and the one during
    /// publication fails, the way a marker blocked after install would.
    struct MarkerFailsAtPublication {
        touches: std::sync::atomic::AtomicUsize,
    }

    impl PublicationOperations for MarkerFailsAtPublication {
        fn advance_stream(
            &self,
            journal: &Path,
            segment: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            solstone_core_import::NativePublicationOperations.advance_stream(journal, segment)
        }

        fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
            solstone_core_import::NativePublicationOperations.enqueue_path(journal, path)
        }

        fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
            if self
                .touches
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                == 0
            {
                solstone_core_import::NativePublicationOperations
                    .touch_stream_health_marker(journal, day)
            } else {
                Err("blocked publication marker".to_owned())
            }
        }

        fn emit_observed(
            &self,
            journal: &Path,
            revision: Option<&str>,
            day: &str,
            segment: &str,
            stream: &str,
        ) {
            solstone_core_import::NativePublicationOperations
                .emit_observed(journal, revision, day, segment, stream);
        }

        fn emit_enrichment_ready(
            &self,
            journal: &Path,
            revision: Option<&str>,
            import_id: &str,
            importer: &str,
            days: &[String],
            entries_written: u64,
        ) {
            solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                journal,
                revision,
                import_id,
                importer,
                days,
                entries_written,
            );
        }

        fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
            solstone_core_import::NativePublicationOperations.emit_drain(journal, revision, day);
        }
    }

    #[test]
    fn a_marker_blocked_at_install_is_a_failed_import_with_no_diagnostic_shown_to_the_owner() {
        let temp = tempfile::Builder::new()
            .prefix("test-marker-at-install-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();
        let id = "20260408_184000";

        let result = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &FailingPublicationOps,
        );
        // The operator's error carries the real cause...
        let error = result
            .expect_err("a blocked marker is not success")
            .to_string();
        assert!(error.contains("forced health marker failure"), "{error}");

        // ...and the owner-visible projection is a definitive failure with the fixed text only.
        let projection = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Failed,
            "{projection:?}"
        );
        assert_eq!(projection.error.as_deref(), Some("import failed"));
        assert_eq!(projection.error_stage.as_deref(), Some("publication"));
        let shown = format!("{:?} {:?}", projection.error, projection.error_stage);
        assert!(!shown.contains("forced health marker failure"), "{shown}");
        assert!(!shown.contains(root.to_str().unwrap()), "{shown}");
    }

    #[test]
    fn a_day_marker_that_fails_at_publication_is_terminal_after_the_content_is_installed() {
        let temp = tempfile::Builder::new()
            .prefix("test-marker-at-publication-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();
        let id = "20260408_183000";

        let result = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &MarkerFailsAtPublication {
                touches: std::sync::atomic::AtomicUsize::new(0),
            },
        );
        assert!(
            result.is_err(),
            "a blocked publication marker is not success"
        );

        // The owner's original stays installed, the publication is recorded as a failure,
        // and the projection calls it failed (not merely unconfirmed).
        let installed = fs::read_dir(root.join("chronicle"))
            .unwrap()
            .flatten()
            .flat_map(|day| {
                fs::read_dir(day.path().join("import.image"))
                    .unwrap()
                    .flatten()
            })
            .any(|segment| segment.path().join("original.png").is_file());
        assert!(installed, "original must remain installed");
        let record: Value = serde_json::from_slice(
            &fs::read(root.join("imports").join(id).join("imported.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(record["status"], "failure");
        assert_eq!(record["day_markers"][0]["outcome"]["status"], "failed");
        let projection = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Failed,
            "{projection:?}"
        );
        assert_eq!(projection.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn direct_photo_keeps_one_copy_after_its_segment_is_published() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let id = "20260408_140000";
        let directory = root.join("imports").join(id);
        fs::create_dir_all(&directory).unwrap();
        let upload = directory.join("photo.png");
        fs::write(&upload, TINY_PNG).unwrap();
        let sha = solstone_core_import::hash_source(&upload).unwrap();
        let mut metadata = serde_json::json!({
            "import_id": id,
            "source_timestamp": id,
            "source_hash": sha.as_str(),
            "file_path": upload,
            "original_filename": "photo.png",
        })
        .as_object()
        .unwrap()
        .clone();
        solstone_core_import::originals::record_staged_upload(&mut metadata, &upload);
        solstone_core_import::write_import_metadata(&root, id, &metadata).unwrap();
        let outcome = run_native_producer(
            NativeProducerRequest {
                journal_root: &root,
                source_path: &upload,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                owner_timestamp: Some(id),
                fallback_timestamp: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .unwrap();
        assert!(!upload.exists());
        assert_eq!(outcome.files_created.len(), 1);
        let original = outcome.files_created[0].with_file_name("original.png");
        assert_eq!(solstone_core_import::hash_source(&original).unwrap(), sha);
        assert!(outcome.files_created[0].is_file());
    }

    #[test]
    fn direct_screenshot_keeps_one_copy_after_its_segment_is_published() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path().canonicalize().unwrap();
        let id = "20260408_140000";
        let directory = root.join("imports").join(id);
        fs::create_dir_all(&directory).unwrap();
        let name = "Screenshot_20260408-140000.png";
        let upload = directory.join(name);
        fs::write(&upload, TINY_PNG).unwrap();
        let hash = solstone_core_import::hash_source(&upload).unwrap();
        let mut metadata = serde_json::json!({
            "import_id": id,
            "source_timestamp": id,
            "source_hash": hash.as_str(),
            "file_path": upload,
            "original_filename": name,
        })
        .as_object()
        .unwrap()
        .clone();
        solstone_core_import::originals::record_staged_upload(&mut metadata, &upload);
        solstone_core_import::write_import_metadata(&root, id, &metadata).unwrap();

        let outcome = run_native_producer(
            NativeProducerRequest {
                journal_root: &root,
                source_path: &upload,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                owner_timestamp: Some(id),
                fallback_timestamp: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .unwrap();
        assert!(!upload.exists());
        let [description] = outcome.files_created.as_slice() else {
            panic!("expected one published description");
        };
        assert!(description.ends_with("screenshot_transcript.md"));
        assert!(description.is_file());
        let original = description.with_file_name("original.screenshot.png");
        assert_eq!(solstone_core_import::hash_source(&original).unwrap(), hash);
        assert!(!description.with_file_name("original.png").exists());
    }

    #[test]
    fn test_native_producer_image_lifecycle_success() {
        let temp = tempfile::Builder::new()
            .prefix("test-native-producer-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("test.png");
        fs::write(&img_path, TINY_PNG).unwrap();

        let id = "20260408_140000";
        let wire = NullWireClient;
        let worker = NullPdfWorker;
        let model = crate::NullDocumentModelClient;
        let publication = solstone_core_import::NativePublicationOperations;

        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };

        let outcome =
            run_native_producer(req, &wire, &worker, &model, &publication).expect("import success");
        assert_eq!(outcome.import_id, id);
        assert_eq!(outcome.entries_written, 1);
        assert!(outcome.publication.is_some());

        // Verify attempt completed on disk
        let meta = solstone_core_import::read_import_metadata(root, id).unwrap();
        let attempt = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(
            attempt.state,
            solstone_core_import::metadata::AttemptState::Completed
        );
        assert!(attempt.unavailable_description.is_some());
    }

    #[test]
    fn test_native_producer_image_writes_manifest_imported_and_transcript() {
        let temp = tempfile::Builder::new()
            .prefix("test-native-img-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();

        let id = "20260408_150000";
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };

        run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("image producer run success");

        let import_dir = root.join("imports").join(id);
        let manifest_file = import_dir.join("manifest.json");
        let imported_file = import_dir.join("imported.json");
        assert!(manifest_file.exists());
        assert!(imported_file.exists());

        let imported_text = fs::read_to_string(imported_file).unwrap();
        let imported: Value = serde_json::from_str(&imported_text).unwrap();
        assert_eq!(
            imported.get("schema").and_then(Value::as_str),
            Some(solstone_core_import::publish::PUBLICATION_SCHEMA)
        );

        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert_eq!(proj.entries_written, Some(1));
    }

    #[test]
    fn pdf_import_keeps_extraction_and_the_chosen_original() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let bytes = b"%PDF-1.4 fixture for extraction";
        let text = "This page has a complete text layer and asks nothing of the image model.";
        let worker = FakePdfWorker::new(document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        });
        for (index, (id, keep, folder)) in [
            ("20260408_160000", false, false),
            ("20260409_160000", true, false),
            ("20260410_160000", false, true),
            ("20260411_160000", true, true),
        ]
        .into_iter()
        .enumerate()
        {
            let directory = root.join("imports").join(id);
            let source = if folder {
                directory.join("tree")
            } else {
                directory.clone()
            };
            fs::create_dir_all(&source).unwrap();
            let upload = source.join("document.pdf");
            fs::write(&upload, bytes).unwrap();
            fs::File::options()
                .write(true)
                .open(&upload)
                .unwrap()
                .set_modified(
                    UNIX_EPOCH
                        + std::time::Duration::from_secs(1_776_000_000 + index as u64 * 86_400),
                )
                .unwrap();
            let sha = solstone_core_import::hash_source(&upload).unwrap();
            let media = if folder { &source } else { &upload };
            let source_hash = solstone_core_import::hash_source(media).unwrap();
            let mut metadata = serde_json::json!({
                "import_id": id, "source_timestamp": id, "source_hash": source_hash.as_str(),
                "file_path": media, "original_filename": "document.pdf",
            })
            .as_object()
            .unwrap()
            .clone();
            if folder {
                solstone_core_import::originals::record_new_import(&mut metadata);
                metadata.insert(
                    "folder_snapshot".to_owned(),
                    serde_json::json!(
                        solstone_core_import::snapshot::fingerprint(&source).unwrap()
                    ),
                );
            } else {
                solstone_core_import::originals::record_staged_upload(&mut metadata, &upload);
            }
            solstone_core_import::write_import_metadata(&root, id, &metadata).unwrap();
            solstone_core_import::originals::set_preference(&root, "document", keep).unwrap();
            let outcome = run_native_producer(
                NativeProducerRequest {
                    journal_root: &root,
                    source_path: media,
                    import_id: id,
                    source: RegistrySource::Document,
                    revision: None,
                    password: None,
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    owner_timestamp: (!folder).then_some(id),
                    fallback_timestamp: None,
                    before_publication: None,
                },
                &NullWireClient,
                &worker,
                &NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            )
            .unwrap();
            assert_eq!(outcome.import_id, id);
            assert!(!upload.exists(), "staged file remains for {id}");
            let transcript = &outcome.files_created[0];
            assert!(fs::read_to_string(transcript).unwrap().contains(text));
            let original = transcript.with_file_name("original.pdf");
            if keep {
                assert_eq!(fs::read(original).unwrap(), bytes);
            } else {
                assert!(!original.exists());
                let reference: Value = serde_json::from_slice(
                    &fs::read(transcript.with_file_name("document_source.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(reference["source_sha256"], sha.as_str());
                assert_eq!(reference["source_name"], "document.pdf");
            }
        }
    }

    #[test]
    fn test_native_producer_pdf_writes_content_manifest_and_no_manifest_json() {
        let temp = tempfile::Builder::new()
            .prefix("test-native-pdf-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let pdf_path = root.join("doc.pdf");
        fs::write(&pdf_path, b"%PDF-1.4 fake").unwrap();

        let id = "20260408_160000";
        let text =
            "Hello world! This is a valid document page with more than fifty characters of text.";
        let payload = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let worker = FakePdfWorker::new(payload);
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &pdf_path,
            import_id: id,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };

        run_native_producer(
            req,
            &NullWireClient,
            &worker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("pdf producer run success");

        let import_dir = root.join("imports").join(id);
        assert!(import_dir.join("content_manifest.jsonl").exists());
        assert!(import_dir.join("imported.json").exists());
        assert!(!import_dir.join("manifest.json").exists());

        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert_eq!(proj.entries_written, Some(1));
    }

    #[test]
    fn test_native_producer_invalid_bound_attempt_no_chronicle_mutation() {
        let temp = tempfile::Builder::new()
            .prefix("test-native-fail-attempt-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();

        let id = "20260408_170000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(import_dir.join("import.json"), b"invalid json").unwrap();

        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(1),
            heartbeat_interval: None,
            before_publication: None,
        };

        let res = run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res.is_err());
        assert!(!root.join("chronicle").exists());
        assert_eq!(
            fs::read(import_dir.join("import.json")).unwrap(),
            b"invalid json"
        );
    }

    #[test]
    fn unbound_producer_preserves_a_malformed_occupant_and_allocates_a_fresh_record() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let image = root.join("sample.png");
        fs::write(&image, TINY_PNG).unwrap();
        let requested = "20260408_170000";
        let occupant = root.join("imports").join(requested);
        fs::create_dir_all(&occupant).unwrap();
        fs::write(occupant.join("import.json"), b"invalid json").unwrap();
        let result = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &image,
                import_id: requested,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(requested),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("unbound source gets a fresh record");
        assert_ne!(result.import_id, requested);
        assert_eq!(
            fs::read(occupant.join("import.json")).unwrap(),
            b"invalid json"
        );
        let projection = solstone_core_import::project_import_result(root, &result.import_id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Success
        );
    }

    #[test]
    fn unbound_producer_allocates_for_a_different_byte_string_while_the_first_is_running() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let first = root.join("first.png");
        let second = root.join("second.png");
        fs::write(&first, TINY_PNG).unwrap();
        fs::write(
            &second,
            [
                137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0,
                1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 96,
                96, 248, 255, 31, 0, 3, 2, 1, 255, 230, 119, 11, 174, 0, 0, 0, 0, 73, 69, 78, 68,
                174, 66, 96, 130,
            ],
        )
        .unwrap();
        let requested = "20260408_120000";
        solstone_core_import::bind_import_record(
            root,
            &solstone_core_import::validate_timestamp(requested).unwrap(),
            Some(&first),
        )
        .unwrap();
        let admitted =
            solstone_core_import::admit_running_attempt(root, requested, 1, Some("image")).unwrap();
        assert_eq!(admitted.generation, 1);
        let first_hash = solstone_core_import::hash_source(&first).unwrap();

        let outcome = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &second,
                import_id: requested,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(requested),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("different bytes allocate a new record");
        assert_eq!(outcome.import_id, "20260408_120001");
        let first_meta = solstone_core_import::read_import_metadata(root, requested).unwrap();
        let after = solstone_core_import::get_attempt_facts(&first_meta).unwrap();
        assert_eq!(after.generation, 1);
        assert_eq!(after.state, AttemptState::Running);
        assert_eq!(first_meta["source_hash"], first_hash.as_str());
        assert_eq!(fs::read(&first).unwrap(), TINY_PNG);
    }

    #[test]
    fn test_native_producer_expected_generation_mismatch_fails_closed() {
        let temp = tempfile::Builder::new()
            .prefix("test-expected-gen-mismatch-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();

        let id = "20260408_175000";
        let facts =
            solstone_core_import::admit_running_attempt(root, id, 1000, Some("image")).unwrap();
        assert_eq!(facts.generation, 1);

        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(2), // Generation mismatch
            heartbeat_interval: None,
            before_publication: None,
        };

        let res = run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res.is_err());
        assert!(!root.join("chronicle").exists());
    }

    #[test]
    fn test_native_producer_publication_failure_is_not_success() {
        let temp = tempfile::Builder::new()
            .prefix("test-native-pub-fail-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let img_path = root.join("sample.png");
        fs::write(&img_path, TINY_PNG).unwrap();

        let id = "20260408_180000";
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &img_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };

        let res = run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &FailingPublicationOps,
        );
        assert!(res.is_err());

        let meta = solstone_core_import::read_import_metadata(root, id).unwrap();
        let attempt = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(
            attempt.state,
            solstone_core_import::metadata::AttemptState::Unconfirmed
        );
    }

    #[test]
    fn test_native_producer_completed_attempt_failure_projection_unconfirmed() {
        let temp = tempfile::Builder::new()
            .prefix("test-proj-unconf-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let image_path = root.join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        let id = "20260408_190000";
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        let res = run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &FailingPublicationOps,
        );
        assert!(
            res.is_err(),
            "FailingPublicationOps must cause producer to fail"
        );

        let proj = solstone_core_import::project_import_result(root, id);
        assert_ne!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert!(
            proj.status == solstone_core_import::ProjectionStatus::Unconfirmed
                || proj.status == solstone_core_import::ProjectionStatus::Failed
        );
    }

    #[test]
    fn test_native_producer_pdf_unavailable_pages_comparison() {
        // Run 1: with 1 unavailable page (page 0 is damaged) and 1 available page (page 1)
        let temp1 = tempfile::Builder::new()
            .prefix("test-pdf-unavail1-")
            .tempdir()
            .unwrap();
        let root1 = temp1.path();
        let pdf_path1 = root1.join("doc1.pdf");
        fs::write(&pdf_path1, b"%PDF-1.4 fake 1").unwrap();

        let id1 = "20260408_200000";
        let text1 =
            "Page one has plenty of text to exceed the required fifty character minimum threshold.";
        let payload1 = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            page_count: 2,
            pages: vec![
                document::PdfPage {
                    index: 0,
                    error: Some("damage".to_owned()),
                    text: None,
                    ..Default::default()
                },
                document::PdfPage {
                    index: 1,
                    chars: text1.len(),
                    text: Some(text1.to_owned()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let req1 = NativeProducerRequest {
            journal_root: root1,
            source_path: &pdf_path1,
            import_id: id1,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        run_native_producer(
            req1,
            &NullWireClient,
            &FakePdfWorker::new(payload1),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .unwrap();
        let proj1 = solstone_core_import::project_import_result(root1, id1);
        assert_eq!(proj1.unavailable_pages, Some(1));

        // Run 2: twin with 0 unavailable pages
        let temp2 = tempfile::Builder::new()
            .prefix("test-pdf-unavail2-")
            .tempdir()
            .unwrap();
        let root2 = temp2.path();
        let pdf_path2 = root2.join("doc2.pdf");
        fs::write(&pdf_path2, b"%PDF-1.4 fake 2").unwrap();

        let id2 = "20260408_210000";
        let text2 =
            "This clean page also contains well over fifty characters of good plain text content.";
        let payload2 = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text2.len(),
                text: Some(text2.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let req2 = NativeProducerRequest {
            journal_root: root2,
            source_path: &pdf_path2,
            import_id: id2,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        run_native_producer(
            req2,
            &NullWireClient,
            &FakePdfWorker::new(payload2),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .unwrap();
        let proj2 = solstone_core_import::project_import_result(root2, id2);
        assert_eq!(proj2.unavailable_pages, Some(0));
    }

    #[test]
    fn test_document_zero_entries_no_errors_fails_source() {
        let temp = tempfile::Builder::new()
            .prefix("test-pdf-zero-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let empty_dir = root.join("empty_source_dir");
        fs::create_dir_all(&empty_dir).unwrap();

        let id = "20260408_220000";
        let payload = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            engine: "test".to_owned(),
            page_count: 0,
            pages: vec![],
            ..Default::default()
        };
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &empty_dir,
            import_id: id,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        let res = run_native_producer(
            req,
            &NullWireClient,
            &FakePdfWorker::new(payload),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(matches!(res, Err(NativeProducerError::SourceFailed { .. })));
        let proj = solstone_core_import::project_import_result(root, id);
        assert_ne!(proj.status, solstone_core_import::ProjectionStatus::Success);
    }

    #[test]
    fn test_manifest_or_content_manifest_missing_is_not_completed() {
        let temp = tempfile::Builder::new()
            .prefix("test-missing-manifest-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_230000";
        let pdf_path = root.join("doc.pdf");
        fs::write(&pdf_path, b"%PDF-1.4 valid test pdf").unwrap();

        let text = "First producer page text content with enough characters for parsing.";
        let payload1 = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            engine: "test".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };

        let req1 = NativeProducerRequest {
            journal_root: root,
            source_path: &pdf_path,
            import_id: id,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };

        // First producer succeeds and writes content_manifest.jsonl
        let res1 = run_native_producer(
            req1,
            &NullWireClient,
            &FakePdfWorker::new(payload1),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res1.is_ok(), "{res1:?}");
        let proj1 = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            proj1.status,
            solstone_core_import::ProjectionStatus::Success
        );

        // Ensure manifest persistence failure leaves previous file in place but fails second attempt
        let import_dir = root.join("imports").join(id);
        let cm_path = import_dir.join("content_manifest.jsonl");
        assert!(
            cm_path.is_file(),
            "attempt 1 content manifest exists as a file"
        );
        fs::write(import_dir.join(".fail_manifest_write"), b"1").unwrap();

        // Second producer runs (e.g. force rerun or new attempt)
        let payload2 = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            engine: "test".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let req2 = NativeProducerRequest {
            journal_root: root,
            source_path: &pdf_path,
            import_id: id,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: true,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        let res2 = run_native_producer(
            req2,
            &NullWireClient,
            &FakePdfWorker::new(payload2),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );

        assert!(
            res2.is_err(),
            "Second producer must fail when content_manifest write fails even if previous file exists"
        );
        assert!(
            cm_path.is_file(),
            "attempt 1 content manifest file is still in place"
        );

        let proj2 = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj2.status, solstone_core_import::ProjectionStatus::Failed);
        assert_eq!(proj2.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn test_late_generation_cannot_complete_over_newer_admission() {
        let temp = tempfile::Builder::new()
            .prefix("test-gen-race-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_233000";
        let image_path = root.join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        // Attempt 1 admitted
        let facts1 =
            solstone_core_import::admit_running_attempt(root, id, 1700000000000, Some("image"))
                .unwrap();
        assert_eq!(facts1.generation, 1);

        // Attempt 2 admitted later for the same import
        let facts2 =
            solstone_core_import::admit_running_attempt(root, id, 1700000005000, Some("image"))
                .unwrap();
        assert_eq!(facts2.generation, 2);

        // Attempt 1 runs native producer with expected_generation: Some(1)
        let req1 = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(1),
            heartbeat_interval: None,
            before_publication: None,
        };
        let res1 = run_native_producer(
            req1,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res1.is_err());

        // Producer with expected 2 can succeed
        let req2 = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(2),
            heartbeat_interval: None,
            before_publication: None,
        };
        let res2 = run_native_producer(
            req2,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res2.is_ok(), "{res2:?}");

        // Assertion: projection generation is 2 and status is not failed-from-loser (i.e. it is Success)
        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj.generation, Some(2));
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
    }

    #[test]
    fn test_superseded_producer_does_not_overwrite_winner_publication() {
        let temp = tempfile::Builder::new()
            .prefix("test-superseded-producer-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_234000";
        let image_path = root.join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        // Admit generation 1
        let facts1 =
            solstone_core_import::admit_running_attempt(root, id, 1700000000000, Some("image"))
                .unwrap();
        assert_eq!(facts1.generation, 1);

        let root_clone = root.to_path_buf();
        let image_path_clone = image_path.clone();
        let id_str = id.to_owned();
        let winner_bytes = std::sync::Arc::new(std::sync::Mutex::new(None::<Vec<u8>>));
        let winner_bytes_hook = winner_bytes.clone();

        // Hook for producer 1: right before publication critical section, admit gen 2 and run producer 2 to completion
        let hook = std::sync::Arc::new(move || {
            let facts2 = solstone_core_import::admit_running_attempt(
                &root_clone,
                &id_str,
                1700000005000,
                Some("image"),
            )
            .unwrap();
            assert_eq!(facts2.generation, 2);

            let req2 = NativeProducerRequest {
                journal_root: &root_clone,
                source_path: &image_path_clone,
                import_id: &id_str,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(&id_str),
                force: false,
                expected_generation: Some(2),
                heartbeat_interval: None,
                before_publication: None,
            };
            let res2 = run_native_producer(
                req2,
                &NullWireClient,
                &NullPdfWorker,
                &crate::NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            );
            assert!(res2.is_ok(), "Producer 2 must complete successfully");
            let imported = root_clone
                .join("imports")
                .join(&id_str)
                .join("imported.json");
            let bytes = fs::read(&imported).unwrap();
            *winner_bytes_hook.lock().unwrap() = Some(bytes);
            fs::write(
                &imported,
                br#"{"schema":"solstone.import.publication.v1","status":"success","sentinel":"winner-gen-2","segments":[],"indexing":{"published":[],"declined":[],"errored":[]},"day_markers":[]}"#,
            )
            .unwrap();
        });

        let req1 = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(1),
            heartbeat_interval: None,
            before_publication: Some(hook),
        };

        let res1 = run_native_producer(
            req1,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res1.is_err(), "Superseded Producer 1 must fail");

        // Read imported.json and import.json
        let imported_path = root.join("imports").join(id).join("imported.json");
        let imported_bytes = fs::read(&imported_path).unwrap();
        assert!(
            winner_bytes.lock().unwrap().is_some(),
            "winner publication bytes captured"
        );
        let imported: Value = serde_json::from_slice(&imported_bytes).unwrap();
        assert_eq!(imported["status"], "success");
        assert_eq!(
            imported["sentinel"], "winner-gen-2",
            "superseded producer must not replace the winner publication record"
        );

        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert_eq!(proj.generation, Some(2));
    }

    #[test]
    fn test_image_import_does_not_require_pdf_worker() {
        struct PanickingPdfWorker;
        impl document::PdfWorker for PanickingPdfWorker {
            fn execute(
                &self,
                _request: &document::PdfWorkerRequest,
            ) -> Result<document::PdfPayload, document::WorkerFailure> {
                panic!("PDF worker should not be called for image import!");
            }
        }

        let temp = tempfile::Builder::new()
            .prefix("test-img-null-worker-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let image_path = root.join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        let id = "20260408_234500";
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        let res = run_native_producer(
            req,
            &NullWireClient,
            &PanickingPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(res.is_ok());
    }

    #[test]
    fn test_malformed_attempt_bytes_preserved_and_projection_unavailable() {
        let temp = tempfile::Builder::new()
            .prefix("test-malformed-attempt-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_235000";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();

        let import_json_path = import_dir.join("import.json");
        let malformed_bytes = br#"{"source_type":"image","attempt":{"generation":"two"}}"#;
        fs::write(&import_json_path, malformed_bytes).unwrap();

        let image_path = root.join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        // 1. admit_running_attempt refuses and bytes remain unchanged
        let admit_res = solstone_core_import::admit_running_attempt(root, id, 1000, Some("image"));
        assert!(
            admit_res.is_err(),
            "admit must refuse malformed attempt bytes"
        );
        assert_eq!(
            fs::read(&import_json_path).unwrap(),
            malformed_bytes,
            "bytes must be preserved verbatim"
        );

        // 2. run_native_producer with expected_generation fails closed and bytes remain unchanged
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &image_path,
            import_id: id,
            source: RegistrySource::Image,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: Some(id),
            force: false,
            expected_generation: Some(1),
            heartbeat_interval: None,
            before_publication: None,
        };
        let res = run_native_producer(
            req,
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(
            res.is_err(),
            "producer must fail closed on malformed attempt bytes"
        );
        assert_eq!(
            fs::read(&import_json_path).unwrap(),
            malformed_bytes,
            "bytes must remain untouched after failed producer run"
        );

        // 3. Projection is Unavailable, not Success or Running with generation 1
        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            proj.status,
            solstone_core_import::ProjectionStatus::Unavailable
        );
        assert_ne!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert_ne!(proj.generation, Some(1));
    }

    #[test]
    fn test_dangling_import_json_projection_unavailable_never_success() {
        let temp = tempfile::Builder::new()
            .prefix("test-dangling-import-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_235500";
        let import_dir = root.join("imports").join(id);
        fs::create_dir_all(&import_dir).unwrap();

        // Put a directory where import.json is expected (or dangling link)
        let import_json_dir = import_dir.join("import.json");
        fs::create_dir(&import_json_dir).unwrap();

        // Put a successful-looking imported.json
        let imported_json_path = import_dir.join("imported.json");
        let fake_imported =
            br#"{"schema":"sol-imported/1","importer":"image","status":"success","segments":[]}"#;
        fs::write(&imported_json_path, fake_imported).unwrap();

        // project_import_result driven by read_provenance must return Unavailable, never Success
        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            proj.status,
            solstone_core_import::ProjectionStatus::Unavailable
        );
        assert_ne!(proj.status, solstone_core_import::ProjectionStatus::Success);
    }

    #[test]
    fn a_slow_attempt_reads_running_while_held_and_unconfirmed_once_abandoned() {
        let temp = tempfile::Builder::new()
            .prefix("test-stalled-attempt-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let id = "20260408_235900";

        // A document import that has been working for two hours, past the old one-hour bound.
        let two_hours_ago_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
            - 7_200_000;
        let facts =
            solstone_core_import::admit_running_attempt(root, id, two_hours_ago_ms, Some("image"))
                .unwrap();
        assert_eq!(facts.generation, 1);

        // Its producer still holds it: it is running, not "couldn't be confirmed".
        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Running);

        // Its producer goes away without recording an end (the process that ran it died).
        solstone_core_import::release_attempt(root, id);
        let proj = solstone_core_import::project_import_result(root, id);
        assert_eq!(
            proj.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(proj.error_stage.as_deref(), Some("interrupted"));
    }

    #[test]
    fn test_document_success_forwards_per_input_errors() {
        let temp = tempfile::Builder::new()
            .prefix("test-doc-errors-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let pdf_path = root.join("doc.pdf");
        fs::write(&pdf_path, b"%PDF-1.4 warning case").unwrap();
        let text = "Warning-bearing page text with enough characters for a document import.";
        let mut payload = document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            engine: "test".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        };
        payload.warnings.push("page render glitch".to_owned());
        let id = "20260408_235900";
        let req = NativeProducerRequest {
            journal_root: root,
            source_path: &pdf_path,
            import_id: id,
            source: RegistrySource::Document,
            revision: None,
            password: None,
            owner_timestamp: None,
            fallback_timestamp: None,
            force: false,
            expected_generation: None,
            heartbeat_interval: None,
            before_publication: None,
        };
        let res = run_native_producer(
            req,
            &NullWireClient,
            &FakePdfWorker::new(payload),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        let outcome = res.expect("partial document import with warnings is still success");
        assert!(
            !outcome.errors.is_empty(),
            "per-input warnings must reach NativeProducerOutcome.errors"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    struct StoppingImageWire {
        stop: solstone_core_import::WorkStop,
        calls: std::cell::Cell<usize>,
    }

    #[cfg(all(test, feature = "full-tests"))]
    impl WireClient for StoppingImageWire {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            self.calls.set(self.calls.get() + 1);
            self.stop.request();
            Ok(solstone_core_generate::GenerateResponse::Generated(
                Box::new(solstone_core_generate::GeneratedResponse {
                    id: None,
                    text: "secret description".to_owned(),
                    model: "test".to_owned(),
                    usage: serde_json::json!({}),
                    finish_reason: "stop".to_owned(),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: Vec::new(),
                }),
            ))
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn files_named(root: &Path, name: &str) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(directory) = pending.pop() {
            let Ok(entries) = fs::read_dir(&directory) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.file_name().is_some_and(|item| item == name) {
                    found.push(path);
                }
            }
        }
        found.sort();
        found
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_stopped_image_records_unconfirmed_and_keeps_the_admitted_original() {
        let temp = tempfile::Builder::new()
            .prefix("test-image-stop-")
            .tempdir()
            .unwrap();
        let root = temp.path();
        let first = root.join("first.png");
        let second = root.join("second.png");
        fs::write(&first, TINY_PNG).unwrap();
        fs::write(&second, TINY_PNG).unwrap();
        let first_id = "20260408_140000";
        let second_id = "20260408_150000";
        run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &first,
                import_id: first_id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(first_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("first image installs");
        let originals = files_named(root, "original.png");
        assert_eq!(originals.len(), 1);
        let kept_original = fs::read(&originals[0]).unwrap();
        let transcripts = files_named(root, "image_transcript.md");
        let kept_transcript = fs::read(&transcripts[0]).unwrap();

        let stop = solstone_core_import::WorkStop::new();
        let _guard = solstone_core_import::WorkStopGuard::install(&stop);
        let wire = StoppingImageWire {
            stop: stop.clone(),
            calls: std::cell::Cell::new(0),
        };
        let error = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &second,
                import_id: second_id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(second_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &wire,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect_err("stopped image does not publish");
        assert!(matches!(
            error,
            NativeProducerError::PublicationFailed { ref detail } if detail == "import stopped"
        ));
        assert_eq!(wire.calls.get(), 1);
        assert_eq!(files_named(root, "original.png"), originals);
        assert_eq!(fs::read(&originals[0]).unwrap(), kept_original);
        assert_eq!(fs::read(&transcripts[0]).unwrap(), kept_transcript);
        assert!(
            !root
                .join("imports")
                .join(second_id)
                .join("manifest.json")
                .exists()
        );
        assert!(
            !root
                .join("imports")
                .join(second_id)
                .join("imported.json")
                .exists()
        );
        let projection = solstone_core_import::project_import_result(root, second_id);
        assert_eq!(
            projection.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(
            projection.error.as_deref(),
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON)
        );
        for path in files_named(root, "image_transcript.md") {
            let text = fs::read_to_string(&path).unwrap_or_default();
            assert!(!text.contains("secret description"), "{}", path.display());
        }
    }

    pub(super) struct StopOnFirstMarkerOps {
        pub(super) stop: solstone_core_import::WorkStop,
    }

    impl PublicationOperations for StopOnFirstMarkerOps {
        fn advance_stream(
            &self,
            journal: &Path,
            segment: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            solstone_core_import::NativePublicationOperations.advance_stream(journal, segment)
        }

        fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
            solstone_core_import::NativePublicationOperations.enqueue_path(journal, path)
        }

        fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
            let res = solstone_core_import::NativePublicationOperations
                .touch_stream_health_marker(journal, day);
            self.stop.request();
            res
        }

        fn emit_observed(
            &self,
            journal: &Path,
            revision: Option<&str>,
            day: &str,
            segment: &str,
            stream: &str,
        ) {
            solstone_core_import::NativePublicationOperations
                .emit_observed(journal, revision, day, segment, stream);
        }

        fn emit_enrichment_ready(
            &self,
            journal: &Path,
            revision: Option<&str>,
            import_id: &str,
            importer: &str,
            days: &[String],
            entries_written: u64,
        ) {
            solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                journal,
                revision,
                import_id,
                importer,
                days,
                entries_written,
            );
        }

        fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
            solstone_core_import::NativePublicationOperations.emit_drain(journal, revision, day);
        }
    }

    struct StopDuringAdvanceOps {
        stop: solstone_core_import::WorkStop,
        fail_enqueue: bool,
    }

    impl PublicationOperations for StopDuringAdvanceOps {
        fn advance_stream(
            &self,
            journal: &Path,
            segment: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            self.stop.request();
            solstone_core_import::NativePublicationOperations.advance_stream(journal, segment)
        }

        fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
            if self.fail_enqueue {
                Err("forced enqueue failure".to_owned())
            } else {
                solstone_core_import::NativePublicationOperations.enqueue_path(journal, path)
            }
        }

        fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
            solstone_core_import::NativePublicationOperations
                .touch_stream_health_marker(journal, day)
        }

        fn emit_observed(
            &self,
            journal: &Path,
            revision: Option<&str>,
            day: &str,
            segment: &str,
            stream: &str,
        ) {
            solstone_core_import::NativePublicationOperations
                .emit_observed(journal, revision, day, segment, stream);
        }

        fn emit_enrichment_ready(
            &self,
            journal: &Path,
            revision: Option<&str>,
            import_id: &str,
            importer: &str,
            days: &[String],
            entries_written: u64,
        ) {
            solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                journal,
                revision,
                import_id,
                importer,
                days,
                entries_written,
            );
        }

        fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
            solstone_core_import::NativePublicationOperations.emit_drain(journal, revision, day);
        }
    }

    fn sample_pdf_payload() -> document::PdfPayload {
        let text = "Document body text with plenty of words for extraction and indexing.";
        document::PdfPayload {
            schema: "sol-pdf/1".to_owned(),
            engine: "test".to_owned(),
            page_count: 1,
            pages: vec![document::PdfPage {
                index: 0,
                chars: text.len(),
                text: Some(text.to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn record_write_failure_projects_unconfirmed_publication_for_image_and_document() {
        // Image: obstruct imported.json with a directory so write_publication_record fails
        // after advance_stream/enqueue_path already mutated the journal.
        let img_temp = tempfile::Builder::new()
            .prefix("test-img-recwrite-")
            .tempdir()
            .unwrap();
        let img_root = img_temp.path();
        let img_path = img_root.join("photo.png");
        fs::write(&img_path, TINY_PNG).unwrap();
        let img_id = "20261213_020001";
        let img_dir = img_root.join("imports").join(img_id);
        let img_hook_dir = img_dir.clone();
        let img_res = run_native_producer(
            NativeProducerRequest {
                journal_root: img_root,
                source_path: &img_path,
                import_id: img_id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(img_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: Some(std::sync::Arc::new(move || {
                    fs::create_dir_all(img_hook_dir.join("imported.json")).unwrap();
                })),
            },
            &NullWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(img_res.is_err());
        fs::remove_dir(img_dir.join("imported.json")).unwrap();
        let img_proj = solstone_core_import::project_import_result(img_root, img_id);
        assert_eq!(
            img_proj.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(img_proj.error.as_deref(), Some(IMPORT_UNCONFIRMED_REASON));
        assert_eq!(img_proj.error_stage.as_deref(), Some("publication"));

        // Document: same RecordWrite failure leaves durable Unconfirmed / publication.
        let doc_temp = tempfile::Builder::new()
            .prefix("test-doc-recwrite-")
            .tempdir()
            .unwrap();
        let doc_root = doc_temp.path();
        let pdf_path = doc_root.join("scan.pdf");
        fs::write(&pdf_path, b"%PDF-1.4 valid test pdf").unwrap();
        let doc_id = "20261213_020002";
        let doc_dir = doc_root.join("imports").join(doc_id);
        let doc_hook_dir = doc_dir.clone();
        let doc_res = run_native_producer(
            NativeProducerRequest {
                journal_root: doc_root,
                source_path: &pdf_path,
                import_id: doc_id,
                source: RegistrySource::Document,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(doc_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: Some(std::sync::Arc::new(move || {
                    fs::create_dir_all(doc_hook_dir.join("imported.json")).unwrap();
                })),
            },
            &NullWireClient,
            &FakePdfWorker::new(sample_pdf_payload()),
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        );
        assert!(doc_res.is_err());
        fs::remove_dir(doc_dir.join("imported.json")).unwrap();
        let doc_proj = solstone_core_import::project_import_result(doc_root, doc_id);
        assert_eq!(
            doc_proj.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(doc_proj.error.as_deref(), Some(IMPORT_UNCONFIRMED_REASON));
        assert_eq!(doc_proj.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn document_step3_and_step4_cancellation_and_post_admission_commit_semantics() {
        // 1. Step 3 cancellation with zero items prepared projects Unconfirmed / interrupted.
        {
            let temp = tempfile::Builder::new()
                .prefix("test-doc-step3-cancel-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            let pdf_path = root.join("doc.pdf");
            fs::write(&pdf_path, b"%PDF-1.4 valid test pdf").unwrap();
            let id = "20261213_020101";
            let stop = solstone_core_import::WorkStop::new();
            stop.request();
            let _guard = solstone_core_import::WorkStopGuard::install(&stop);
            let res = run_native_producer(
                NativeProducerRequest {
                    journal_root: root,
                    source_path: &pdf_path,
                    import_id: id,
                    source: RegistrySource::Document,
                    revision: None,
                    password: None,
                    owner_timestamp: None,
                    fallback_timestamp: Some(id),
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    before_publication: None,
                },
                &NullWireClient,
                &FakePdfWorker::new(sample_pdf_payload()),
                &crate::NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            );
            assert!(res.is_err());
            let proj = solstone_core_import::project_import_result(root, id);
            assert_eq!(
                proj.status,
                solstone_core_import::ProjectionStatus::Unconfirmed
            );
            assert_eq!(proj.error_stage.as_deref(), Some("interrupted"));
        }

        // 2. Step 4 mid-loop cancellation after item 1 installed must NOT mark Completed.
        {
            let temp = tempfile::Builder::new()
                .prefix("test-doc-midloop-cancel-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            let folder = root.join("batch");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("a.pdf"), b"%PDF-1.4 file one").unwrap();
            fs::write(folder.join("b.pdf"), b"%PDF-1.4 file two").unwrap();
            let id = "20261213_020102";
            solstone_core_import::originals::set_preference(root, "document", true).unwrap();
            let stop = solstone_core_import::WorkStop::new();
            let _guard = solstone_core_import::WorkStopGuard::install(&stop);
            let ops = StopOnFirstMarkerOps { stop: stop.clone() };
            let res = run_native_producer(
                NativeProducerRequest {
                    journal_root: root,
                    source_path: &folder,
                    import_id: id,
                    source: RegistrySource::Document,
                    revision: None,
                    password: None,
                    owner_timestamp: None,
                    fallback_timestamp: Some(id),
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    before_publication: None,
                },
                &NullWireClient,
                &FakePdfWorker::new(sample_pdf_payload()),
                &crate::NullDocumentModelClient,
                &ops,
            );
            assert!(res.is_err());
            let proj = solstone_core_import::project_import_result(root, id);
            assert_eq!(
                proj.status,
                solstone_core_import::ProjectionStatus::Unconfirmed
            );
            assert_eq!(proj.error_stage.as_deref(), Some("interrupted"));
        }

        // 3. Post-admission negative twins: stop arriving during publish_with_operations
        // preserves committed Success and committed Failure outcomes.
        for (id, fail_enqueue, expected_status, expected_stage) in [
            (
                "20261213_020103",
                false,
                solstone_core_import::ProjectionStatus::Success,
                None,
            ),
            (
                "20261213_020104",
                true,
                solstone_core_import::ProjectionStatus::Failed,
                Some("publication"),
            ),
        ] {
            let temp = tempfile::Builder::new()
                .prefix("test-doc-post-admit-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            let pdf_path = root.join("doc.pdf");
            fs::write(&pdf_path, b"%PDF-1.4 valid test pdf").unwrap();
            let stop = solstone_core_import::WorkStop::new();
            let _guard = solstone_core_import::WorkStopGuard::install(&stop);
            let ops = StopDuringAdvanceOps {
                stop: stop.clone(),
                fail_enqueue,
            };
            let res = run_native_producer(
                NativeProducerRequest {
                    journal_root: root,
                    source_path: &pdf_path,
                    import_id: id,
                    source: RegistrySource::Document,
                    revision: None,
                    password: None,
                    owner_timestamp: None,
                    fallback_timestamp: Some(id),
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    before_publication: None,
                },
                &NullWireClient,
                &FakePdfWorker::new(sample_pdf_payload()),
                &crate::NullDocumentModelClient,
                &ops,
            );
            assert_eq!(res.is_ok(), !fail_enqueue, "{id}: {res:?}");
            let proj = solstone_core_import::project_import_result(root, id);
            assert_eq!(proj.status, expected_status, "{id}");
            assert_eq!(proj.error_stage.as_deref(), expected_stage, "{id}");
            if fail_enqueue {
                let meta = solstone_core_import::read_import_metadata(root, id).unwrap();
                let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
                assert_eq!(facts.state, AttemptState::Unconfirmed, "{id}");
                assert_eq!(
                    facts.failure_reason.as_deref(),
                    Some(IMPORT_FAILED_REASON),
                    "{id}"
                );
                assert_eq!(facts.failure_stage.as_deref(), Some("publication"), "{id}");
            }
        }

        // 4. Empty document folder still projects Failed / execution.
        {
            let temp = tempfile::Builder::new()
                .prefix("test-doc-empty-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            let empty_dir = root.join("empty");
            fs::create_dir_all(&empty_dir).unwrap();
            let id = "20261213_020105";
            let res = run_native_producer(
                NativeProducerRequest {
                    journal_root: root,
                    source_path: &empty_dir,
                    import_id: id,
                    source: RegistrySource::Document,
                    revision: None,
                    password: None,
                    owner_timestamp: None,
                    fallback_timestamp: Some(id),
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    before_publication: None,
                },
                &NullWireClient,
                &FakePdfWorker::new(sample_pdf_payload()),
                &crate::NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            );
            assert!(res.is_err());
            let proj = solstone_core_import::project_import_result(root, id);
            assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Failed);
            assert_eq!(proj.error_stage.as_deref(), Some("execution"));
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod heartbeat_wire {
    #[cfg(unix)]
    mod unix {
        use std::fs;
        use std::io::{BufRead, BufReader};
        use std::os::unix::net::UnixListener;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::mpsc;
        use std::sync::{Arc, Mutex};
        use std::thread::Builder;
        use std::time::Duration;

        use serde_json::Value;
        use solstone_core_generate::{ClientError, GenerateRequest, GenerateResponse};
        use solstone_core_import::QueueFileOutcome;
        use solstone_core_import::publish::CreatedSegment;
        use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};

        use super::super::tests::{
            FailingPublicationOps, FakePdfWorker, StopOnFirstMarkerOps, TINY_PNG,
        };
        use super::super::*;

        struct BlockingWireClient {
            release_rx: Mutex<mpsc::Receiver<()>>,
        }

        impl WireClient for BlockingWireClient {
            fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                let rx = self.release_rx.lock().unwrap();
                let _ = rx.recv();
                Err(ClientError::Decode("forced vision unavailable".to_owned()))
            }
        }

        fn start_callosum_listener(
            sock_path: std::path::PathBuf,
            stop_flag: Arc<AtomicBool>,
            events: Arc<Mutex<Vec<Value>>>,
        ) {
            let listener = UnixListener::bind(&sock_path).expect("bind callosum socket");
            listener
                .set_nonblocking(true)
                .expect("set nonblocking socket");

            Builder::new()
                .name("callosum-mock".to_owned())
                .spawn(move || {
                    while !stop_flag.load(Ordering::Relaxed) {
                        match listener.accept() {
                            Ok((stream, _)) => {
                                let mut reader = BufReader::new(stream);
                                let mut line = String::new();
                                if let Some(val) = reader
                                    .read_line(&mut line)
                                    .ok()
                                    .and_then(|_| serde_json::from_str::<Value>(&line).ok())
                                {
                                    events.lock().unwrap().push(val);
                                }
                            }
                            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                                std::thread::sleep(Duration::from_millis(5));
                            }
                            Err(_) => break,
                        }
                    }
                })
                .expect("spawn listener thread");
        }

        #[test]
        fn test_heartbeat_wire_success_flow() {
            let temp = tempfile::Builder::new()
                .prefix("test-hb-wire-success-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let sock_path = root.join("health/callosum.sock");

            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(sock_path, Arc::clone(&stop_flag), Arc::clone(&events));

            let img_path = root.join("test.png");
            fs::write(&img_path, TINY_PNG).unwrap();

            let (release_tx, release_rx) = mpsc::channel();
            let wire = BlockingWireClient {
                release_rx: Mutex::new(release_rx),
            };

            let id = "20260408_200000";
            let root_clone = root.to_path_buf();
            let img_path_clone = img_path.clone();
            let id_str = id.to_owned();
            let producer_handle = Builder::new()
                .name("producer-worker".to_owned())
                .spawn(move || {
                    let r = NativeProducerRequest {
                        journal_root: &root_clone,
                        source_path: &img_path_clone,
                        import_id: &id_str,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(&id_str),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: Some(Duration::from_millis(20)),
                        before_publication: None,
                    };
                    run_native_producer(
                        r,
                        &wire,
                        &NullPdfWorker,
                        &crate::NullDocumentModelClient,
                        &solstone_core_import::NativePublicationOperations,
                    )
                })
                .unwrap();

            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while std::time::Instant::now() < deadline {
                let evts = events.lock().unwrap().clone();
                let status_count = evts
                    .iter()
                    .filter(|e| e["tract"] == "importer" && e["event"] == "status")
                    .count();
                if status_count >= 2 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }

            let _ = release_tx.send(());
            let outcome = producer_handle.join().unwrap().expect("producer succeeds");
            assert_eq!(outcome.import_id, id);

            std::thread::sleep(Duration::from_millis(50));
            stop_flag.store(true, Ordering::Relaxed);

            let all_events = events.lock().unwrap().clone();
            let importer_events: Vec<&Value> = all_events
                .iter()
                .filter(|e| e["tract"] == "importer")
                .collect();

            let started_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "started")
                .collect();
            let status_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "status")
                .collect();
            let completed_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "completed")
                .collect();
            let error_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "error")
                .collect();

            assert_eq!(started_events.len(), 1, "exactly one started event");
            assert!(
                status_events.len() >= 2,
                "at least two status events, got {}",
                status_events.len()
            );
            assert_eq!(completed_events.len(), 1, "exactly one completed event");
            assert_eq!(error_events.len(), 0, "zero error events");

            let started_gen = started_events[0]["generation"].as_u64();
            let started_att = started_events[0]["attempt_id"].as_str();

            let mut prev_elapsed = 0;
            for status in &status_events {
                assert_eq!(status["import_id"], id);
                assert_eq!(status["generation"].as_u64(), started_gen);
                assert_eq!(status["attempt_id"].as_str(), started_att);
                assert_eq!(status["stage"], "execution");
                assert_eq!(status["items_processed"], 0);
                assert_eq!(status["items_total"], 0);
                assert_eq!(status["entities_found"], 0);
                let elapsed = status["elapsed_ms"].as_u64().unwrap();
                let stage_elapsed = status["stage_elapsed_ms"].as_u64().unwrap();
                assert_eq!(elapsed, stage_elapsed);
                assert!(elapsed > 0);
                assert!(
                    elapsed >= prev_elapsed,
                    "elapsed should be non-decreasing: {} vs {}",
                    elapsed,
                    prev_elapsed
                );
                prev_elapsed = elapsed;
            }

            // Confirm no status event occurred after completed
            let last_completed_idx = importer_events
                .iter()
                .rposition(|e| e["event"] == "completed")
                .unwrap();
            let any_status_after = importer_events[last_completed_idx + 1..]
                .iter()
                .any(|e| e["event"] == "status");
            assert!(
                !any_status_after,
                "no status events must follow completed event"
            );
        }

        #[test]
        fn test_heartbeat_wire_error_flow() {
            let temp = tempfile::Builder::new()
                .prefix("test-hb-wire-err-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let sock_path = root.join("health/callosum.sock");

            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(sock_path, Arc::clone(&stop_flag), Arc::clone(&events));

            let img_path = root.join("test.png");
            fs::write(&img_path, TINY_PNG).unwrap();

            let (release_tx, release_rx) = mpsc::channel();
            let wire = BlockingWireClient {
                release_rx: Mutex::new(release_rx),
            };

            let id = "20260408_210000";
            let root_clone = root.to_path_buf();
            let img_path_clone = img_path.clone();
            let id_str = id.to_owned();

            let producer_handle = Builder::new()
                .name("producer-err-worker".to_owned())
                .spawn(move || {
                    let r = NativeProducerRequest {
                        journal_root: &root_clone,
                        source_path: &img_path_clone,
                        import_id: &id_str,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(&id_str),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: Some(Duration::from_millis(20)),
                        before_publication: None,
                    };
                    run_native_producer(
                        r,
                        &wire,
                        &NullPdfWorker,
                        &crate::NullDocumentModelClient,
                        &FailingPublicationOps,
                    )
                })
                .unwrap();

            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while std::time::Instant::now() < deadline {
                let evts = events.lock().unwrap().clone();
                let status_count = evts
                    .iter()
                    .filter(|e| e["tract"] == "importer" && e["event"] == "status")
                    .count();
                if status_count >= 2 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }

            let _ = release_tx.send(());
            let res = producer_handle.join().unwrap();
            assert!(
                res.is_err(),
                "producer must fail with FailingPublicationOps"
            );

            std::thread::sleep(Duration::from_millis(50));
            stop_flag.store(true, Ordering::Relaxed);

            let all_events = events.lock().unwrap().clone();
            let importer_events: Vec<&Value> = all_events
                .iter()
                .filter(|e| e["tract"] == "importer")
                .collect();

            let started_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "started")
                .collect();
            let status_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "status")
                .collect();
            let completed_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "completed")
                .collect();
            let error_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "error")
                .collect();

            assert_eq!(started_events.len(), 1, "exactly one started event");
            assert!(
                status_events.len() >= 2,
                "at least two status events, got {}",
                status_events.len()
            );
            assert_eq!(completed_events.len(), 0, "zero completed events");
            assert_eq!(error_events.len(), 1, "exactly one error event");

            let started_gen = started_events[0]["generation"].as_u64();
            let started_att = started_events[0]["attempt_id"].as_str();

            let mut prev_elapsed = 0;
            for status in &status_events {
                assert_eq!(status["import_id"], id);
                assert_eq!(status["generation"].as_u64(), started_gen);
                assert_eq!(status["attempt_id"].as_str(), started_att);
                assert_eq!(status["stage"], "execution");
                assert_eq!(status["items_processed"], 0);
                assert_eq!(status["items_total"], 0);
                assert_eq!(status["entities_found"], 0);
                let elapsed = status["elapsed_ms"].as_u64().unwrap();
                let stage_elapsed = status["stage_elapsed_ms"].as_u64().unwrap();
                assert_eq!(elapsed, stage_elapsed);
                assert!(elapsed > 0);
                assert!(
                    elapsed >= prev_elapsed,
                    "elapsed should be non-decreasing: {} vs {}",
                    elapsed,
                    prev_elapsed
                );
                prev_elapsed = elapsed;
            }

            // Confirm no status event occurred after error
            let last_error_idx = importer_events
                .iter()
                .rposition(|e| e["event"] == "error")
                .unwrap();
            let any_status_after = importer_events[last_error_idx + 1..]
                .iter()
                .any(|e| e["event"] == "status");
            assert!(
                !any_status_after,
                "no status events must follow error event"
            );
        }

        #[test]
        fn test_heartbeat_wire_off_flow() {
            let temp = tempfile::Builder::new()
                .prefix("test-hb-wire-off-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let sock_path = root.join("health/callosum.sock");

            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(sock_path, Arc::clone(&stop_flag), Arc::clone(&events));

            let img_path = root.join("test.png");
            fs::write(&img_path, TINY_PNG).unwrap();

            let id = "20260408_220000";
            let req = NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            };

            let outcome = run_native_producer(
                req,
                &NullWireClient,
                &NullPdfWorker,
                &crate::NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            )
            .expect("producer succeeds");
            assert_eq!(outcome.import_id, id);

            std::thread::sleep(Duration::from_millis(50));
            stop_flag.store(true, Ordering::Relaxed);

            let all_events = events.lock().unwrap().clone();
            let importer_events: Vec<&Value> = all_events
                .iter()
                .filter(|e| e["tract"] == "importer")
                .collect();

            let started_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "started")
                .collect();
            let status_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "status")
                .collect();
            let completed_events: Vec<&Value> = importer_events
                .iter()
                .copied()
                .filter(|e| e["event"] == "completed")
                .collect();

            assert_eq!(started_events.len(), 1, "exactly one started event");
            assert_eq!(status_events.len(), 0, "zero status events when off");
            assert_eq!(completed_events.len(), 1, "exactly one completed event");
        }

        #[test]
        fn test_attached_photo_emits_photos_stream_completed_event() {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let sock_path = root.join("health/callosum.sock");
            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(sock_path, Arc::clone(&stop_flag), Arc::clone(&events));

            let (png, jpg, png_sha) = super::super::photo_attach_tests::make_photo_pair();
            super::super::photo_attach_tests::seed_live_photos_preview_segment(
                root,
                "20261206",
                "100000_0",
                &jpg,
                &png_sha,
                png.len() as u64,
            );
            let img_path = root.join("upload_attach_wire.png");
            fs::write(&img_path, &png).unwrap();

            let win_id = "20261206_110150";
            let outcome = run_native_producer(
                NativeProducerRequest {
                    journal_root: root,
                    source_path: &img_path,
                    import_id: win_id,
                    source: RegistrySource::Image,
                    revision: None,
                    password: None,
                    owner_timestamp: None,
                    fallback_timestamp: Some(win_id),
                    force: false,
                    expected_generation: None,
                    heartbeat_interval: None,
                    before_publication: None,
                },
                &super::super::photo_attach_tests::PanicWireClient,
                &NullPdfWorker,
                &crate::NullDocumentModelClient,
                &solstone_core_import::NativePublicationOperations,
            )
            .expect("winning attach succeeds with zero vision calls");
            assert_eq!(outcome.entries_written, 1);

            std::thread::sleep(Duration::from_millis(50));
            stop_flag.store(true, Ordering::Relaxed);
            let completed = events
                .lock()
                .unwrap()
                .iter()
                .find(|e| {
                    e["tract"] == "importer"
                        && e["event"] == "completed"
                        && e["import_id"] == win_id
                })
                .cloned()
                .expect("completed event for attached import");
            assert_eq!(completed["stream"].as_str(), Some("photos"));
        }

        struct EnqueueFailingPublicationOps;

        impl PublicationOperations for EnqueueFailingPublicationOps {
            fn advance_stream(
                &self,
                journal: &Path,
                segment: &CreatedSegment,
            ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
                solstone_core_import::NativePublicationOperations.advance_stream(journal, segment)
            }

            fn enqueue_path(
                &self,
                _journal: &Path,
                _path: &Path,
            ) -> Result<QueueFileOutcome, String> {
                Err("forced enqueue failure".to_owned())
            }

            fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
                solstone_core_import::NativePublicationOperations
                    .touch_stream_health_marker(journal, day)
            }

            fn emit_observed(
                &self,
                journal: &Path,
                revision: Option<&str>,
                day: &str,
                segment: &str,
                stream: &str,
            ) {
                solstone_core_import::NativePublicationOperations
                    .emit_observed(journal, revision, day, segment, stream);
            }

            fn emit_enrichment_ready(
                &self,
                journal: &Path,
                revision: Option<&str>,
                import_id: &str,
                importer: &str,
                days: &[String],
                entries_written: u64,
            ) {
                solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                    journal,
                    revision,
                    import_id,
                    importer,
                    days,
                    entries_written,
                );
            }

            fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
                solstone_core_import::NativePublicationOperations
                    .emit_drain(journal, revision, day);
            }
        }

        struct FailCompletionOnDrainOps {
            import_id: String,
        }

        impl PublicationOperations for FailCompletionOnDrainOps {
            fn advance_stream(
                &self,
                journal: &Path,
                segment: &CreatedSegment,
            ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
                solstone_core_import::NativePublicationOperations.advance_stream(journal, segment)
            }

            fn enqueue_path(
                &self,
                journal: &Path,
                path: &Path,
            ) -> Result<QueueFileOutcome, String> {
                solstone_core_import::NativePublicationOperations.enqueue_path(journal, path)
            }

            fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
                solstone_core_import::NativePublicationOperations
                    .touch_stream_health_marker(journal, day)
            }

            fn emit_observed(
                &self,
                journal: &Path,
                revision: Option<&str>,
                day: &str,
                segment: &str,
                stream: &str,
            ) {
                solstone_core_import::NativePublicationOperations
                    .emit_observed(journal, revision, day, segment, stream);
            }

            fn emit_enrichment_ready(
                &self,
                journal: &Path,
                revision: Option<&str>,
                import_id: &str,
                importer: &str,
                days: &[String],
                entries_written: u64,
            ) {
                solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                    journal,
                    revision,
                    import_id,
                    importer,
                    days,
                    entries_written,
                );
            }

            fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
                solstone_core_import::NativePublicationOperations
                    .emit_drain(journal, revision, day);
                let _ = record_unconfirmed_attempt_unlocked(
                    journal,
                    &self.import_id,
                    1,
                    1_700_000_000_000,
                    Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                    Some(AttemptFailureStage::Finalization),
                );
            }
        }

        struct SupersedeDuringAdvanceOps {
            import_id: String,
        }

        impl PublicationOperations for SupersedeDuringAdvanceOps {
            fn advance_stream(
                &self,
                journal: &Path,
                segment: &CreatedSegment,
            ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
                let res = solstone_core_import::NativePublicationOperations
                    .advance_stream(journal, segment);
                let meta_path = journal
                    .join("imports")
                    .join(&self.import_id)
                    .join("import.json");
                let mut meta: Value =
                    serde_json::from_slice(&fs::read(&meta_path).unwrap()).unwrap();
                if let Some(attempt) = meta.get_mut("attempt").and_then(Value::as_object_mut) {
                    attempt.insert("generation".to_owned(), serde_json::json!(2));
                    attempt.insert(
                        "attempt_id".to_owned(),
                        serde_json::json!(format!("{}:2", self.import_id)),
                    );
                    attempt.insert("state".to_owned(), serde_json::json!("running"));
                    attempt.remove("finished_at_ms");
                    attempt.remove("failure_reason");
                    attempt.remove("failure_stage");
                }
                fs::write(&meta_path, serde_json::to_vec(&meta).unwrap()).unwrap();
                res
            }

            fn enqueue_path(
                &self,
                journal: &Path,
                path: &Path,
            ) -> Result<QueueFileOutcome, String> {
                solstone_core_import::NativePublicationOperations.enqueue_path(journal, path)
            }

            fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
                solstone_core_import::NativePublicationOperations
                    .touch_stream_health_marker(journal, day)
            }

            fn emit_observed(
                &self,
                journal: &Path,
                revision: Option<&str>,
                day: &str,
                segment: &str,
                stream: &str,
            ) {
                solstone_core_import::NativePublicationOperations
                    .emit_observed(journal, revision, day, segment, stream);
            }

            fn emit_enrichment_ready(
                &self,
                journal: &Path,
                revision: Option<&str>,
                import_id: &str,
                importer: &str,
                days: &[String],
                entries_written: u64,
            ) {
                solstone_core_import::NativePublicationOperations.emit_enrichment_ready(
                    journal,
                    revision,
                    import_id,
                    importer,
                    days,
                    entries_written,
                );
            }

            fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
                solstone_core_import::NativePublicationOperations
                    .emit_drain(journal, revision, day);
            }
        }

        fn wire_pdf_payload() -> document::PdfPayload {
            let text = "Document body text with plenty of words for extraction and indexing.";
            document::PdfPayload {
                schema: "sol-pdf/1".to_owned(),
                engine: "test".to_owned(),
                page_count: 1,
                pages: vec![document::PdfPage {
                    index: 0,
                    chars: text.len(),
                    text: Some(text.to_owned()),
                    ..Default::default()
                }],
                ..Default::default()
            }
        }

        fn error_events_for(events: &Arc<Mutex<Vec<Value>>>, import_id: &str) -> Vec<Value> {
            events
                .lock()
                .unwrap()
                .iter()
                .filter(|e| {
                    e["tract"] == "importer" && e["event"] == "error" && e["import_id"] == import_id
                })
                .cloned()
                .collect()
        }

        #[test]
        fn wire_publish_failure_vs_record_write_and_finalization_errors_carry_truthful_status() {
            let temp = tempfile::Builder::new()
                .prefix("test-wire-pub-status-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(
                root.join("health/callosum.sock"),
                Arc::clone(&stop_flag),
                Arc::clone(&events),
            );

            let img_path = root.join("photo.png");
            fs::write(&img_path, TINY_PNG).unwrap();
            let make_pdf = |id: &str| {
                let p = root.join(format!("doc_{id}.pdf"));
                fs::write(&p, format!("%PDF-1.4 valid test pdf {id}")).unwrap();
                p
            };

            // 1. Ok(PublicationStatus::Failure) -> SSE status "failed", stage "publication" (image & doc).
            for (id, source, src_path) in [
                ("20261213_030001", RegistrySource::Image, img_path.clone()),
                (
                    "20261213_030002",
                    RegistrySource::Document,
                    make_pdf("20261213_030002"),
                ),
            ] {
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &src_path,
                        import_id: id,
                        source,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &EnqueueFailingPublicationOps,
                );
                assert!(res.is_err(), "{id}");
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Failed,
                    "{id}"
                );
                assert_eq!(proj.error_stage.as_deref(), Some("publication"), "{id}");
            }

            // 2. Err(RecordWrite) -> SSE status "unconfirmed", stage "publication" (image & doc).
            for (id, source, src_path) in [
                ("20261213_030003", RegistrySource::Image, img_path.clone()),
                (
                    "20261213_030004",
                    RegistrySource::Document,
                    make_pdf("20261213_030004"),
                ),
            ] {
                let import_dir = root.join("imports").join(id);
                let hook_dir = import_dir.clone();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &src_path,
                        import_id: id,
                        source,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: Some(Arc::new(move || {
                            fs::create_dir_all(hook_dir.join("imported.json")).unwrap();
                        })),
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err(), "{id}");
                fs::remove_dir(import_dir.join("imported.json")).unwrap();
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Unconfirmed,
                    "{id}"
                );
                assert_eq!(proj.error_stage.as_deref(), Some("publication"), "{id}");
            }

            // 3. record_completed_attempt* Err after PublicationStatus::Success -> SSE unconfirmed/finalization (image & doc).
            for (id, source, src_path) in [
                ("20261213_030005", RegistrySource::Image, img_path.clone()),
                (
                    "20261213_030006",
                    RegistrySource::Document,
                    make_pdf("20261213_030006"),
                ),
            ] {
                let ops = FailCompletionOnDrainOps {
                    import_id: id.to_owned(),
                };
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &src_path,
                        import_id: id,
                        source,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &ops,
                );
                assert!(res.is_err(), "{id}");
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Unconfirmed,
                    "{id}"
                );
                assert_eq!(proj.error_stage.as_deref(), Some("finalization"), "{id}");
            }

            // 4. Document manifest write failure (.fail_manifest_write) -> SSE failed/publication.
            {
                let id = "20261213_030007";
                let pdf_path = make_pdf(id);
                let hook_dir = root.join("imports").join(id);
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &pdf_path,
                        import_id: id,
                        source: RegistrySource::Document,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: Some(Arc::new(move || {
                            fs::write(hook_dir.join(".fail_manifest_write"), b"1").unwrap();
                        })),
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Failed,
                    "{id}"
                );
                assert_eq!(proj.error_stage.as_deref(), Some("publication"), "{id}");
            }

            // 5. Document install marker failure (install_hard_failed) -> durable & SSE failed/publication.
            {
                let id = "20261213_030008";
                let pdf_path = make_pdf(id);
                solstone_core_import::originals::set_preference(root, "document", true).unwrap();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &pdf_path,
                        import_id: id,
                        source: RegistrySource::Document,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &FailingPublicationOps,
                );
                assert!(res.is_err());
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Failed,
                    "{id}"
                );
                assert_eq!(proj.error.as_deref(), Some(IMPORT_FAILED_REASON), "{id}");
                assert_eq!(proj.error_stage.as_deref(), Some("publication"), "{id}");
            }

            std::thread::sleep(Duration::from_millis(80));
            stop_flag.store(true, Ordering::Relaxed);

            for (id, expected_status, expected_stage, expected_error) in [
                (
                    "20261213_030001",
                    "failed",
                    "publication",
                    IMPORT_FAILED_REASON,
                ),
                (
                    "20261213_030002",
                    "failed",
                    "publication",
                    IMPORT_FAILED_REASON,
                ),
                (
                    "20261213_030003",
                    "unconfirmed",
                    "publication",
                    IMPORT_UNCONFIRMED_REASON,
                ),
                (
                    "20261213_030004",
                    "unconfirmed",
                    "publication",
                    IMPORT_UNCONFIRMED_REASON,
                ),
                (
                    "20261213_030005",
                    "unconfirmed",
                    "finalization",
                    IMPORT_UNCONFIRMED_REASON,
                ),
                (
                    "20261213_030006",
                    "unconfirmed",
                    "finalization",
                    IMPORT_UNCONFIRMED_REASON,
                ),
                (
                    "20261213_030007",
                    "failed",
                    "publication",
                    IMPORT_FAILED_REASON,
                ),
                (
                    "20261213_030008",
                    "failed",
                    "publication",
                    IMPORT_FAILED_REASON,
                ),
            ] {
                let errs = error_events_for(&events, id);
                assert_eq!(errs.len(), 1, "{id}: expected 1 error event, got {errs:?}");
                assert_eq!(errs[0]["status"].as_str(), Some(expected_status), "{id}");
                assert_eq!(errs[0]["stage"].as_str(), Some(expected_stage), "{id}");
                assert_eq!(errs[0]["error"].as_str(), Some(expected_error), "{id}");
            }
        }

        #[test]
        fn wire_pre_publication_and_step1_abort_events_match_durable_state() {
            let temp = tempfile::Builder::new()
                .prefix("test-wire-prepub-abort-")
                .tempdir()
                .unwrap();
            let root = temp.path();
            fs::create_dir_all(root.join("health")).unwrap();
            let stop_flag = Arc::new(AtomicBool::new(false));
            let events = Arc::new(Mutex::new(Vec::new()));
            start_callosum_listener(
                root.join("health/callosum.sock"),
                Arc::clone(&stop_flag),
                Arc::clone(&events),
            );

            let img_path = root.join("photo.png");
            fs::write(&img_path, TINY_PNG).unwrap();

            // 1. Pre-Step-4 interrupted (same gen settled Unconfirmed) -> SSE unconfirmed/interrupted.
            {
                let id = "20261213_030101";
                let root_hook = root.to_path_buf();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: Some(Arc::new(move || {
                            record_unconfirmed_attempt(
                                &root_hook,
                                id,
                                1,
                                1_700_000_000_000,
                                Some(IMPORT_UNCONFIRMED_REASON.to_owned()),
                                Some(AttemptFailureStage::Interrupted),
                            )
                            .unwrap();
                        })),
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
            }

            // 2. Pre-Step-4 corrupt import.json -> SSE unavailable/storage.
            {
                let id = "20261213_030102";
                let root_hook = root.to_path_buf();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: Some(Arc::new(move || {
                            fs::write(
                                root_hook.join("imports").join(id).join("import.json"),
                                b"{corrupt",
                            )
                            .unwrap();
                        })),
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
            }

            // 3. Pre-Step-4 superseded by gen 2 -> zero importer/error events.
            {
                let id = "20261213_030103";
                let root_hook = root.to_path_buf();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: Some(Arc::new(move || {
                            admit_running_attempt(&root_hook, id, 1_700_000_005_000, Some("image"))
                                .unwrap();
                        })),
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
                solstone_core_import::release_attempt(root, id);
            }

            // 4. Step 1 expected_generation mismatch: corrupt import.json -> unavailable/storage;
            // externally settled Failed -> failed/publication; superseded -> zero events.
            {
                let id = "20261213_030104";
                let dir = root.join("imports").join(id);
                fs::create_dir_all(&dir).unwrap();
                fs::write(dir.join("import.json"), b"{corrupt").unwrap();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: Some(1),
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
            }
            {
                let id = "20261213_030105";
                admit_running_attempt(root, id, 1_700_000_000_000, Some("image")).unwrap();
                record_unconfirmed_attempt(
                    root,
                    id,
                    1,
                    1_700_000_001_000,
                    Some(IMPORT_FAILED_REASON.to_owned()),
                    Some(AttemptFailureStage::Publication),
                )
                .unwrap();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: Some(1),
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
            }
            {
                let id = "20261213_030106";
                admit_running_attempt(root, id, 1_700_000_000_000, Some("image")).unwrap();
                admit_running_attempt(root, id, 1_700_000_005_000, Some("image")).unwrap();
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &img_path,
                        import_id: id,
                        source: RegistrySource::Image,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: Some(1),
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &NullPdfWorker,
                    &crate::NullDocumentModelClient,
                    &solstone_core_import::NativePublicationOperations,
                );
                assert!(res.is_err());
                solstone_core_import::release_attempt(root, id);
            }

            // 5. Document Step 4 PublishError::NotAdmitted (stop arrives during item 1 install
            // so the loop completes without setting interrupted, then publish_with_operations
            // refuses admission) -> Unconfirmed/interrupted, no imported.json, zero SSE error.
            {
                let id = "20261213_030107";
                let pdf_not_admitted = root.join("doc_030107.pdf");
                fs::write(&pdf_not_admitted, b"%PDF-1.4 valid test pdf 030107").unwrap();
                solstone_core_import::originals::set_preference(root, "document", true).unwrap();
                let stop = solstone_core_import::WorkStop::new();
                let _guard = solstone_core_import::WorkStopGuard::install(&stop);
                let ops = StopOnFirstMarkerOps { stop: stop.clone() };
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &pdf_not_admitted,
                        import_id: id,
                        source: RegistrySource::Document,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &ops,
                );
                assert!(res.is_err());
                assert!(
                    !root.join("imports").join(id).join("imported.json").exists(),
                    "NotAdmitted must not write imported.json"
                );
                let proj = solstone_core_import::project_import_result(root, id);
                assert_eq!(
                    proj.status,
                    solstone_core_import::ProjectionStatus::Unconfirmed
                );
                assert_eq!(proj.error_stage.as_deref(), Some("interrupted"));
            }

            // 6. Document Step 4 PublishError::Superseded (generation 2 takes over during
            // advance_stream before may_write_record) -> gen 2 stays Running, no imported.json,
            // zero SSE error.
            {
                let id = "20261213_030108";
                let pdf_superseded = root.join("doc_030108.pdf");
                fs::write(&pdf_superseded, b"%PDF-1.4 valid test pdf 030108").unwrap();
                let ops = SupersedeDuringAdvanceOps {
                    import_id: id.to_owned(),
                };
                let res = run_native_producer(
                    NativeProducerRequest {
                        journal_root: root,
                        source_path: &pdf_superseded,
                        import_id: id,
                        source: RegistrySource::Document,
                        revision: None,
                        password: None,
                        owner_timestamp: None,
                        fallback_timestamp: Some(id),
                        force: false,
                        expected_generation: None,
                        heartbeat_interval: None,
                        before_publication: None,
                    },
                    &NullWireClient,
                    &FakePdfWorker::new(wire_pdf_payload()),
                    &crate::NullDocumentModelClient,
                    &ops,
                );
                assert!(res.is_err());
                assert!(
                    !root.join("imports").join(id).join("imported.json").exists(),
                    "Superseded must not write imported.json"
                );
                let meta = solstone_core_import::read_import_metadata(root, id).unwrap();
                let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
                assert_eq!(facts.generation, 2);
                assert_eq!(facts.state, AttemptState::Running);
            }

            std::thread::sleep(Duration::from_millis(80));
            stop_flag.store(true, Ordering::Relaxed);

            let e1 = error_events_for(&events, "20261213_030101");
            assert_eq!(e1.len(), 1, "{e1:?}");
            assert_eq!(e1[0]["status"].as_str(), Some("unconfirmed"));
            assert_eq!(e1[0]["stage"].as_str(), Some("interrupted"));
            assert_eq!(e1[0]["error"].as_str(), Some(IMPORT_UNCONFIRMED_REASON));

            let e2 = error_events_for(&events, "20261213_030102");
            assert_eq!(e2.len(), 1, "{e2:?}");
            assert_eq!(e2[0]["status"].as_str(), Some("unavailable"));
            assert_eq!(e2[0]["stage"].as_str(), Some("storage"));
            assert_eq!(e2[0]["error"].as_str(), Some("import status unavailable"));

            assert!(
                error_events_for(&events, "20261213_030103").is_empty(),
                "superseded pre-step-4 must stay silent"
            );

            let e4 = error_events_for(&events, "20261213_030104");
            assert_eq!(e4.len(), 1, "{e4:?}");
            assert_eq!(e4[0]["status"].as_str(), Some("unavailable"));
            assert_eq!(e4[0]["stage"].as_str(), Some("storage"));

            let e5 = error_events_for(&events, "20261213_030105");
            assert_eq!(e5.len(), 1, "{e5:?}");
            assert_eq!(e5[0]["status"].as_str(), Some("failed"));
            assert_eq!(e5[0]["stage"].as_str(), Some("publication"));

            assert!(
                error_events_for(&events, "20261213_030106").is_empty(),
                "superseded step-1 must stay silent"
            );
            assert!(
                error_events_for(&events, "20261213_030107").is_empty(),
                "NotAdmitted doc step-4 must stay silent"
            );
            assert!(
                error_events_for(&events, "20261213_030108").is_empty(),
                "Superseded doc step-4 must stay silent"
            );
        }
    }
}

#[cfg(test)]
mod photo_attach_tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use serde_json::Value;

    use super::*;

    pub(super) fn make_photo_pair() -> (Vec<u8>, Vec<u8>, String) {
        use ::image::{ColorType, DynamicImage, ImageBuffer, ImageEncoder, Rgb};
        use sha2::{Digest, Sha256};

        let pixels = ImageBuffer::from_fn(64, 48, |x, y| {
            Rgb([
                (x as u8).wrapping_mul(3).wrapping_add(20),
                (y as u8).wrapping_mul(5).wrapping_add(40),
                90,
            ])
        });
        let mut png = Vec::new();
        ::image::codecs::png::PngEncoder::new(&mut png)
            .write_image(pixels.as_raw(), 64, 48, ColorType::Rgb8.into())
            .unwrap();
        let mut jpg = Vec::new();
        ::image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 85)
            .encode_image(&DynamicImage::ImageRgb8(pixels))
            .unwrap();
        let png_sha = format!("{:x}", Sha256::digest(&png));
        (png, jpg, png_sha)
    }

    pub(super) fn seed_live_photos_preview_segment(
        root: &Path,
        day: &str,
        seg: &str,
        preview_jpg: &[u8],
        sender_orig_sha: &str,
        orig_len: u64,
    ) {
        use sha2::{Digest, Sha256};
        use solstone_core_format::photo_collection::{
            DigestEvidence, DigestTrust, IdentityResolutionState, OriginalDigest,
            OriginalDigestTrust, PhotoSegmentCoordinate, RenditionIdentity, RenditionKind,
            TypedDigest,
        };
        use solstone_core_segment::photo_observation::{
            AttributedText, PhotoObservation, PhotoObservationSource, PhotoObservationState,
            PhotoObservationTime, PhotoTimePrecision, PhotoTimeProvenance, write_photo_observation,
        };
        use solstone_core_segment::photo_receipt::{
            JournalPhotoReceiptStore, PhotoReceiptRequest, PhotoReceiptStore, PhotoSourceRef,
            ReceiptAliasKey,
        };

        let seg_dir = root.join("chronicle").join(day).join("photos").join(seg);
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(seg_dir.join("original.jpg"), preview_jpg).unwrap();
        fs::write(
            seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept","receipt_id":"rcpt-seed"}"#,
        )
        .unwrap();
        let prev_sha = format!("{:x}", Sha256::digest(preview_jpg));
        let obs = PhotoObservation {
            schema: 1,
            observation_revision: 1,
            source: PhotoObservationSource {
                day: day.to_owned(),
                stream: "photos".to_owned(),
                segment: seg.to_owned(),
                artifact_selector: "original.jpg".to_owned(),
                source_sha256: Some(prev_sha.clone()),
                original_filename: Some("seed.jpg".to_owned()),
                asset_id: None,
                import_id: None,
                retained_original_selector: None,
                retained_original_sha256: None,
            },
            width: Some(64),
            height: Some(48),
            format: Some("JPEG".to_owned()),
            time: PhotoObservationTime {
                captured_at: Some("2026-12-06T10:00:00Z".to_owned()),
                placed_at: "2026-12-06T10:00:00Z".to_owned(),
                utc_offset_seconds: Some(0),
                tz: Some("UTC".to_owned()),
                precision: PhotoTimePrecision::Second,
                provenance: PhotoTimeProvenance::Exif,
                time_source: "capture".to_owned(),
            },
            state: PhotoObservationState::Ready,
            state_reason: None,
            retry_count: 0,
            owner_caption: None,
            description: Some(AttributedText::model("Seeded trail photo")),
            visible_text: None,
            belonging_class: None,
            faces: Vec::new(),
            faces_checked: true,
            updated_at: "2026-12-06T10:00:00Z".to_owned(),
        };
        write_photo_observation(&seg_dir, &obs).unwrap();

        let store = JournalPhotoReceiptStore::new(root);
        store
            .record_photo_receipt(
                &PhotoReceiptRequest {
                    source_ref: PhotoSourceRef {
                        alias: ReceiptAliasKey::FolderItem {
                            device_cid: "cid-seed".to_owned(),
                            folder_id: "folder-seed".to_owned(),
                            item_id: "cand-seed".to_owned(),
                        },
                        collection: None,
                        coordinate: PhotoSegmentCoordinate {
                            day: day.to_owned(),
                            stream: "photos".to_owned(),
                            segment: seg.to_owned(),
                        },
                        facet: None,
                        folder_event: None,
                    },
                    additional_aliases: Vec::new(),
                    received_at: "2026-12-06T10:00:00Z".to_owned(),
                    receipt_id: Some("rcpt-seed".to_owned()),
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Preview,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    digests: DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: sender_orig_sha.to_owned(),
                            bytes: Some(orig_len),
                            trust: OriginalDigestTrust::SenderReportedOriginal,
                        }),
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: prev_sha,
                            bytes: Some(preview_jpg.len() as u64),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                    },
                },
                &|_| true,
            )
            .unwrap();
    }

    pub(super) struct PanicWireClient;
    impl image::WireClient for PanicWireClient {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            panic!("vision must not run when attaching to an existing live photos segment");
        }
    }

    #[test]
    fn producer_image_attaches_to_live_photos_and_respects_superseded_generation() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        let (png, jpg, png_sha) = make_photo_pair();
        seed_live_photos_preview_segment(
            root,
            "20261206",
            "100000_0",
            &jpg,
            &png_sha,
            png.len() as u64,
        );
        let seg_dir = root.join("chronicle/20261206/photos/100000_0");
        let img_path = root.join("upload_attach.png");
        fs::write(&img_path, &png).unwrap();

        // 1. Superseded attempt before Step 4 generation check leaves photos segment
        // and JournalPhotoReceiptStore completely untouched!
        let superseded_id = "20261206_110000";
        let root_for_hook = root.to_path_buf();
        let before_pub = move || {
            let _ = solstone_core_import::metadata::record_running_attempt(
                &root_for_hook,
                superseded_id,
                1_765_000_000_000,
            )
            .expect("supersede generation 1 with generation 2");
        };
        let sup_err = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: superseded_id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(superseded_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: Some(Arc::new(before_pub)),
            },
            &PanicWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .unwrap_err();
        assert!(
            matches!(sup_err, NativeProducerError::PublicationFailed { .. }),
            "expected PublicationFailed (superseded), got {sup_err:?}"
        );
        assert!(
            !seg_dir.join("retained_original.png").exists(),
            "superseded attempt must not mutate live photos segment"
        );
        let store = solstone_core_segment::photo_receipt::JournalPhotoReceiptStore::new(root);
        let seed_rec = store
            .lookup_raw_alias(
                &solstone_core_segment::photo_receipt::ReceiptAliasKey::FolderItem {
                    device_cid: "cid-seed".to_owned(),
                    folder_id: "folder-seed".to_owned(),
                    item_id: "cand-seed".to_owned(),
                },
            )
            .unwrap()
            .unwrap();
        assert!(
            seed_rec.verified_original_sha256().is_none(),
            "superseded attempt must not promote receipt store"
        );

        // 2. Winning attempt attaches with zero vision calls, emits stream == "photos",
        // does NOT create streams/photos.json, and retains untouched retained_original.png!
        let win_id = "20261206_110100";
        let outcome = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: win_id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(win_id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: None,
            },
            &PanicWireClient,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("winning attach succeeds with zero vision calls");
        assert_eq!(outcome.entries_written, 1);
        assert_eq!(
            fs::read(seg_dir.join("retained_original.png")).unwrap(),
            png
        );
        assert_eq!(fs::read(seg_dir.join("original.jpg")).unwrap(), jpg);
        assert!(
            !root.join("streams/photos.json").exists(),
            "attaching to photos must never advance unbound streams/photos.json"
        );
        let imported_json: Value = serde_json::from_slice(
            &fs::read(root.join("imports").join(win_id).join("imported.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(imported_json["segments"].as_array().unwrap().len(), 0);
    }

    struct LockCheckingWireClient {
        journal_root: PathBuf,
        lock_was_free: Arc<AtomicBool>,
    }

    impl image::WireClient for LockCheckingWireClient {
        fn execute(
            &self,
            _request: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            let opts = solstone_core_journal_io::locking::LockOptions {
                timeout: Duration::from_millis(50),
                ..Default::default()
            };
            if let Ok(_guard) = solstone_core_journal_io::locking::hold_lock(
                self.journal_root.join("imports/.lock"),
                opts,
            ) {
                self.lock_was_free.store(true, Ordering::SeqCst);
            }
            Ok(solstone_core_generate::GenerateResponse::Generated(Box::new(
                solstone_core_generate::GeneratedResponse {
                    id: None,
                    text: r#"{"description":"Fallback photo.","visible_text":null,"belonging_class":"lived_moment"}"#.to_owned(),
                    model: "test".to_owned(),
                    usage: serde_json::json!({}),
                    finish_reason: "stop".to_owned(),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: Vec::new(),
                },
            )))
        }
    }

    #[test]
    fn producer_image_vanished_match_fallback_drops_import_lock_before_vision() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (png, jpg, png_sha) = make_photo_pair();
        seed_live_photos_preview_segment(
            root,
            "20261206",
            "120000_0",
            &jpg,
            &png_sha,
            png.len() as u64,
        );
        let seg_dir = root.join("chronicle/20261206/photos/120000_0");
        let img_path = root.join("upload_vanish.png");
        fs::write(&img_path, &png).unwrap();

        let seg_for_hook = seg_dir.clone();
        let vanish_before_step4 = move || {
            fs::write(seg_for_hook.join("tombstone.json"), br#"{"deleted":true}"#).unwrap();
        };

        let lock_was_free = Arc::new(AtomicBool::new(false));
        let wire = LockCheckingWireClient {
            journal_root: root.to_path_buf(),
            lock_was_free: Arc::clone(&lock_was_free),
        };
        let id = "20261206_120100";
        let outcome = run_native_producer(
            NativeProducerRequest {
                journal_root: root,
                source_path: &img_path,
                import_id: id,
                source: RegistrySource::Image,
                revision: None,
                password: None,
                owner_timestamp: None,
                fallback_timestamp: Some(id),
                force: false,
                expected_generation: None,
                heartbeat_interval: None,
                before_publication: Some(Arc::new(vanish_before_step4)),
            },
            &wire,
            &NullPdfWorker,
            &crate::NullDocumentModelClient,
            &solstone_core_import::NativePublicationOperations,
        )
        .expect("vanished match fallback succeeds");
        assert_eq!(outcome.entries_written, 1);
        assert!(
            lock_was_free.load(Ordering::SeqCst),
            "imports/.lock MUST be dropped before calling wire.execute on vanished-segment fallback!"
        );
    }
}

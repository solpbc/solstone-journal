// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Preview and start share a source snapshot and normalized options. Planning
//! runs in the native importer process, away from the web executor.

use crate::{
    AppState,
    http::json as json_response,
    lifecycle::{command, contained_import_file, detect_inprocess_source, source_hint},
    mobile_import_contract::ImportErrorKind,
};
use axum::{
    Extension,
    extract::{Json, State},
    http::StatusCode,
    response::Response,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::{
    coalesce::ResponseLocale,
    window_catalog::{ENGLISH, strings, text},
};
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::{ImportMetadata, read_import_metadata, write_import_metadata};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, mpsc},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewError {
    AlreadyRunning,
    NothingToImport,
    SourceChanged(String),
    InvalidRequest(String),
    NotFound(String),
    PlanFailed(String),
    /// The importer's own words for what the page can't start, shown as they are.
    Refused(String),
    EmbeddedBodyRefused,
    PreviewRefused {
        words: String,
        copy: &'static str,
    },
}

impl PreviewError {
    pub const fn kind(&self) -> ImportErrorKind {
        match self {
            Self::AlreadyRunning => ImportErrorKind::AlreadyRunning,
            Self::NothingToImport => ImportErrorKind::NothingToImport,
            Self::SourceChanged(_) => ImportErrorKind::SourceChanged,
            Self::InvalidRequest(_) => ImportErrorKind::InvalidRequest,
            Self::NotFound(_) => ImportErrorKind::NotFound,
            Self::PlanFailed(_)
            | Self::Refused(_)
            | Self::EmbeddedBodyRefused
            | Self::PreviewRefused { .. } => ImportErrorKind::PlanFailed,
        }
    }

    pub fn owner_message(&self) -> &'static str {
        match self {
            Self::AlreadyRunning => {
                "journal.window.import.response.error.this.import.has.already.started"
            }
            Self::NothingToImport => {
                "journal.window.import.response.error.there.is.nothing.new.in.this"
            }
            Self::SourceChanged(_) => {
                "journal.window.import.response.error.something.changed.so.choose.the.source"
            }
            Self::InvalidRequest(_) => {
                "journal.window.import.response.error.this.import.s.source.or.date"
            }
            Self::NotFound(_) => {
                "journal.window.import.response.error.this.import.or.its.source.wasn"
            }
            Self::EmbeddedBodyRefused => "journal.window.import.response.preview.embedded.body",
            Self::PreviewRefused { copy, .. } => copy,
            Self::PlanFailed(_) | Self::Refused(_) => {
                "journal.window.import.response.error.the.import.could.not.be.prepared"
            }
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::AlreadyRunning => "this import is already running",
            Self::NothingToImport => "there are no recordings to import from this source",
            Self::EmbeddedBodyRefused => solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL,
            Self::PreviewRefused { words, .. } => words,
            Self::SourceChanged(s)
            | Self::InvalidRequest(s)
            | Self::NotFound(s)
            | Self::PlanFailed(s)
            | Self::Refused(s) => s.as_str(),
        }
    }
}

pub(crate) fn preview_error_body(reason_code: &str, error: &PreviewError) -> Value {
    let sentence = match error {
        PreviewError::Refused(words) | PreviewError::PreviewRefused { words, .. } => words.clone(),
        other => text(ENGLISH, other.owner_message()),
    };
    crate::http::error_body(
        &sentence,
        reason_code,
        error.detail().to_owned(),
        Some(error.kind()),
    )
}

pub(crate) fn preview_error_response(
    status: StatusCode,
    reason_code: &str,
    error: &PreviewError,
) -> Response {
    let body = preview_error_body(reason_code, error);
    match error {
        PreviewError::Refused(_) => json_response(status, body),
        other => crate::http::refusal(status, body, other.owner_message()),
    }
}

pub(crate) type PreviewPlanStub = dyn Fn(
        &Path,
        &Value,
        &ImportMetadata,
    )
        -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value, PreviewError>> + Send>>
    + Send
    + Sync;

#[derive(Clone)]
pub(crate) enum PreviewPlan<'a> {
    Program(&'a Path),
    #[cfg_attr(not(test), allow(dead_code))]
    Stub(std::sync::Arc<PreviewPlanStub>),
    Embedded(Arc<crate::ImportRouteSlot>),
}

struct Input {
    id: String,
    source: PathBuf,
    metadata: ImportMetadata,
    options: Value,
}

fn input(root: &Path, data: &Value) -> Result<Input, PreviewError> {
    let path = data
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| PreviewError::InvalidRequest("choose a source first".to_owned()))?;
    let timestamp = data
        .get("timestamp")
        .and_then(Value::as_str)
        .ok_or_else(|| PreviewError::InvalidRequest("choose an import date first".to_owned()))?;
    solstone_core_import::validate_timestamp(timestamp)
        .map_err(|error| PreviewError::InvalidRequest(error.to_string()))?;
    let id = crate::lifecycle::resolve_import_id(root, data)
        .ok_or_else(|| PreviewError::NotFound("missing staged import".to_owned()))?;
    solstone_core_import::validate_timestamp(&id)
        .map_err(|error| PreviewError::InvalidRequest(error.to_string()))?;
    contained_import_file(root, &id, "import.json")
        .map_err(|error| PreviewError::NotFound(error.to_string()))?;
    let mut metadata = read_import_metadata(root, &id)
        .map_err(|error| PreviewError::NotFound(error.to_string()))?;
    if metadata.get("file_path").and_then(Value::as_str) != Some(path) {
        return Err(PreviewError::SourceChanged(
            "the staged source changed; choose it again".to_owned(),
        ));
    }
    if matches!(
        solstone_core_import::project_import_result(root, &id).status,
        solstone_core_import::ProjectionStatus::Running
    ) {
        return Err(PreviewError::AlreadyRunning);
    }
    let mut options = json!({
        "timestamp": timestamp,
        "timestamp_override": crate::lifecycle::owner_timestamp_choice(data, &metadata).is_some(),
        "resolved_timestamp": data.get("resolved_timestamp").and_then(Value::as_str),
        "force": data.get("force").and_then(Value::as_bool).unwrap_or(false),
        "source": source_hint(&metadata),
        "setting": metadata.get("setting"),
        "zone": solstone_core_journal_config::owner_zone(root).iana_name(),
    });
    // A Strava import's own facet is bound by its preview, so a change after
    // it asks for a new one.
    if let Some(facet) = metadata.get(solstone_core_import::BODY_FACET_METADATA) {
        options[solstone_core_import::BODY_FACET_METADATA] = facet.clone();
    }
    if crate::bulk::requires_review(&metadata) {
        let settings = solstone_core_import::size::thinking_settings(root)
            .map_err(PreviewError::PlanFailed)?;
        options["thinking_digest"] = json!(settings.digest);
        options["backfill_paused"] = json!(settings.backfill_paused);
        options["bulk_selection"] = json!(metadata.get("bulk_selection"));
        options["keep_original"] = json!(
            metadata
                .get("bulk_keep_original")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        );
    }
    crate::audio_archive::configure_options(root, data, &mut metadata, &mut options)?;
    Ok(Input {
        id,
        source: PathBuf::from(path),
        metadata,
        options,
    })
}

/// The native importer beside this executable, which plans every preview.
pub(crate) fn planner() -> Result<PathBuf, PreviewError> {
    let executable =
        std::env::current_exe().map_err(|error| PreviewError::PlanFailed(error.to_string()))?;
    Ok(executable
        .parent()
        .ok_or_else(|| PreviewError::PlanFailed("cannot locate the importer".to_owned()))?
        .join(if cfg!(windows) {
            "solstone-core.exe"
        } else {
            "solstone-core"
        }))
}

fn planned_command(
    path: &Path,
    options: &Value,
    metadata: &ImportMetadata,
) -> Result<Vec<String>, PreviewError> {
    let mut metadata = metadata.clone();
    metadata.remove("preview");
    if crate::audio_archive::selected(&metadata) {
        metadata.insert("archive_options".into(), options.clone());
    }
    if options["timestamp_override"].as_bool().unwrap_or(false) {
        metadata.insert("owner_timestamp".to_owned(), options["timestamp"].clone());
    }
    let path = path
        .to_str()
        .ok_or_else(|| PreviewError::InvalidRequest("the source path is not UTF-8".to_owned()))?;
    // Start imports an image or document by the kind it was saved as, with or without a source
    // hint. The planner only recognizes those kinds when told, so it is told the same kind.
    if source_hint(&metadata).is_none()
        && let Some(source) = detect_inprocess_source(&metadata, path)
    {
        metadata.insert("source_hint".to_owned(), json!(source.name()));
    }
    Ok(command(
        path,
        options["timestamp"]
            .as_str()
            .ok_or_else(|| PreviewError::InvalidRequest("missing timestamp".to_owned()))?,
        &metadata,
        options["force"].as_bool().unwrap_or(false),
    ))
}

fn preview_command(
    path: &Path,
    options: &Value,
    metadata: &ImportMetadata,
) -> Result<Vec<String>, PreviewError> {
    let mut args = planned_command(path, options, metadata)?;
    if crate::audio_archive::selected(metadata) {
        // Library preview maps an explicit resume to read-only archive status.
        if metadata
            .get("_archive_run_id")
            .and_then(Value::as_str)
            .is_none()
        {
            args.push("--dry-run".into());
        }
        return Ok(args);
    }
    let zone = options["zone"]
        .as_str()
        .ok_or_else(|| PreviewError::PlanFailed("missing time zone".to_owned()))?;
    args.extend([
        "--dry-run".to_owned(),
        "--json".to_owned(),
        "--preview-zone".to_owned(),
        zone.to_owned(),
    ]);
    Ok(args)
}

fn size_from_preview(run: CliRun) -> Result<Value, PreviewError> {
    if run.exit_code != 0 {
        if run.stderr.trim() == solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL {
            return Err(PreviewError::EmbeddedBodyRefused);
        }
        return Err(PreviewError::PlanFailed(run.stderr));
    }
    let size: Value = serde_json::from_str(&run.stdout).map_err(|_| {
        PreviewError::PlanFailed("the importer did not return a size preview".to_owned())
    })?;
    refuse_what_the_page_cant_start(&size, false)?;
    require_size_preview(size)
}

fn snapshot_failure(error: String) -> PreviewError {
    match error.as_str() {
        "choose a source outside its import staging folder" | "source has no filename" => {
            PreviewError::InvalidRequest(error)
        }
        "the source changed while preparing its preview; try again" => {
            PreviewError::SourceChanged(error)
        }
        _ => PreviewError::PlanFailed(error),
    }
}

fn checked_input(root: &Path, data: &Value) -> Result<Input, PreviewError> {
    let input = input(root, data)?;
    let hash = solstone_core_import::hash_source(&input.source)
        .map_err(|error| PreviewError::NotFound(error.to_string()))?;
    if input.metadata.get("source_hash").and_then(Value::as_str) != Some(hash.as_str()) {
        return Err(PreviewError::SourceChanged(
            "the staged source changed; choose it again before previewing".to_owned(),
        ));
    }
    Ok(input)
}

/// What the page can't start says so here: a queued run's own words don't reach
/// the page, only that it failed. An export the importer refuses is refused on
/// every page. A save that needs the owner's go-ahead is refused unless the
/// Apple Health card asked, because only the card carries that go-ahead.
fn refuse_what_the_page_cant_start(size: &Value, from_card: bool) -> Result<(), PreviewError> {
    if let Some(words) = size.get("page_refusal").and_then(Value::as_str) {
        if size.get("source").and_then(Value::as_str) == Some("apple_health")
            && let Some(code) = size.get("refusal").and_then(Value::as_str)
        {
            let copy = solstone_core_import_sources::body_status::words_id(code);
            return Err(PreviewError::PreviewRefused {
                words: words.to_owned(),
                copy,
            });
        }
        if size.get("schema").and_then(Value::as_str) == Some("solstone.import.evernote.preview.v1")
            && let Some(copy) = solstone_core_import_sources::evernote::preview_refusal_id(words)
        {
            return Err(PreviewError::PreviewRefused {
                words: words.to_owned(),
                copy,
            });
        }
        return Err(PreviewError::Refused(words.to_owned()));
    }
    match size.get("go_ahead").and_then(Value::as_str) {
        Some(words) if !from_card => Err(PreviewError::Refused(words.to_owned())),
        _ => Ok(()),
    }
}

/// Whether a staged import was previewed from the Apple Health card, which
/// names its source when it stages the export.
pub(crate) fn from_body_card(metadata: &ImportMetadata) -> bool {
    crate::lifecycle::is_apple_card(metadata)
}

fn require_size_preview(size: Value) -> Result<Value, PreviewError> {
    if let Some(size) = crate::audio_archive::size(&size) {
        return Ok(size);
    }
    if size.get("schema").and_then(Value::as_str) == Some("solstone.import.evernote.preview.v1") {
        return Ok(size);
    }
    if size.get("schema").and_then(Value::as_str) != Some("solstone.import.size.v1") {
        return Err(PreviewError::PlanFailed(
            "this source does not provide a recording preview".to_owned(),
        ));
    }
    Ok(size)
}

type Captured = Arc<dyn crate::CapturedImport>;

async fn plan(
    program: PreviewPlan<'_>,
    path: &Path,
    options: &Value,
    metadata: &ImportMetadata,
) -> Result<(Value, Option<Captured>), PreviewError> {
    match program {
        PreviewPlan::Program(prog) => Ok((
            plan_using(prog, path, options, metadata, Duration::from_secs(600)).await?,
            None,
        )),
        PreviewPlan::Stub(stub) => Ok((stub(path, options, metadata).await?, None)),
        PreviewPlan::Embedded(slot) => {
            let (size, captured) = plan_embedded(slot, path, options, metadata).await?;
            Ok((size, Some(captured)))
        }
    }
}

async fn plan_embedded(
    slot: Arc<crate::ImportRouteSlot>,
    path: &Path,
    options: &Value,
    metadata: &ImportMetadata,
) -> Result<(Value, Captured), PreviewError> {
    let args = preview_command(path, options, metadata)?;
    let source_time =
        crate::embedded_route::source_time(options["timestamp"].as_str().unwrap_or(""));
    let captured = slot
        .capture(args, source_time)
        .map_err(PreviewError::PlanFailed)?;
    let preview_slot = Arc::clone(&slot);
    tokio::task::spawn_blocking(move || plan_embedded_on_worker(preview_slot, captured))
        .await
        .map_err(|error| PreviewError::PlanFailed(error.to_string()))?
}

fn plan_embedded_on_worker(
    slot: Arc<crate::ImportRouteSlot>,
    captured: Captured,
) -> Result<(Value, Captured), PreviewError> {
    let (sender, receiver) = mpsc::channel();
    slot.retain(move |run| {
        if !run {
            drop(captured);
            let _ = sender.send(Err(PreviewError::PlanFailed(
                "importer unavailable".to_owned(),
            )));
            return;
        }
        let previewed = match captured.preview() {
            Ok(run) => run,
            Err(error) => {
                drop(captured);
                let _ = sender.send(Err(PreviewError::PlanFailed(error)));
                return;
            }
        };
        match size_from_preview(previewed) {
            Ok(size) => {
                let _ = sender.send(Ok((size, captured)));
            }
            Err(error) => {
                drop(captured);
                let _ = sender.send(Err(error));
            }
        }
    })
    .map_err(PreviewError::PlanFailed)?;
    receiver
        .recv()
        .map_err(|_| PreviewError::PlanFailed("importer unavailable".to_owned()))?
}

/// Prepare, snapshot, preview, and parse the size on the retained worker.
///
/// The async task receives the size and a release handle. It does not receive
/// the snapshot. Dropping the handle signals that worker to delete a fresh tree
/// before it drops the captured import. Keeping the handle waits until that
/// worker has persisted the snapshot and dropped the captured import.
async fn embedded_snapshot(
    slot: Arc<crate::ImportRouteSlot>,
    root: &Path,
    input: &Input,
) -> Result<EmbeddedReady, PreviewError> {
    let job = SnapshotJob {
        slot,
        journal: root.to_path_buf(),
        import_id: input.id.clone(),
        source: input.source.clone(),
        options: input.options.clone(),
        metadata: input.metadata.clone(),
        source_time: crate::embedded_route::source_time(
            input.options["timestamp"].as_str().unwrap_or(""),
        ),
    };
    tokio::task::spawn_blocking(move || embedded_snapshot_on_worker(job))
        .await
        .map_err(|error| PreviewError::PlanFailed(error.to_string()))?
}

struct SnapshotJob {
    slot: Arc<crate::ImportRouteSlot>,
    journal: PathBuf,
    import_id: String,
    source: PathBuf,
    options: Value,
    metadata: ImportMetadata,
    source_time: u64,
}

enum SnapshotFate {
    Keep,
    Discard,
}

struct SnapshotRelease {
    command: Option<mpsc::Sender<SnapshotFate>>,
    done: Option<mpsc::Receiver<()>>,
}

impl SnapshotRelease {
    fn keep(mut self) {
        if let Some(command) = self.command.take() {
            let _ = command.send(SnapshotFate::Keep);
        }
        if let Some(done) = self.done.take() {
            let _ = done.recv();
        }
    }
}

impl Drop for SnapshotRelease {
    fn drop(&mut self) {
        if let Some(command) = self.command.take() {
            let _ = command.send(SnapshotFate::Discard);
        }
    }
}

struct EmbeddedReady {
    size: Value,
    relative: PathBuf,
    digest: String,
    release: SnapshotRelease,
}

fn embedded_snapshot_on_worker(job: SnapshotJob) -> Result<EmbeddedReady, PreviewError> {
    let (sender, receiver) = mpsc::channel();
    let retain_slot = Arc::clone(&job.slot);
    retain_slot
        .retain(move |run| prepare_retained_snapshot(job, run, sender))
        .map_err(PreviewError::PlanFailed)?;
    receiver
        .recv()
        .map_err(|_| PreviewError::PlanFailed("importer unavailable".to_owned()))?
}

fn prepare_retained_snapshot(
    job: SnapshotJob,
    run: bool,
    sender: mpsc::Sender<Result<EmbeddedReady, PreviewError>>,
) {
    let SnapshotJob {
        slot,
        journal,
        import_id,
        source,
        options,
        metadata,
        source_time,
    } = job;
    if !run {
        let _ = sender.send(Err(PreviewError::PlanFailed(
            "importer unavailable".to_owned(),
        )));
        return;
    }
    let admission = match slot.prepare(source_time) {
        Ok(admission) => admission,
        Err(error) => {
            let _ = sender.send(Err(PreviewError::PlanFailed(error)));
            return;
        }
    };
    if let Err(error) = admission.checkpoint() {
        drop(admission);
        let _ = sender.send(Err(PreviewError::PlanFailed(error)));
        return;
    }
    let snapshot = match solstone_core_import::snapshot::create(&journal, &import_id, &source) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            drop(admission);
            let _ = sender.send(Err(snapshot_failure(error)));
            return;
        }
    };
    let relative = match snapshot.relative.to_str() {
        Some(relative) => relative.to_owned(),
        None => {
            discard_retained(
                &slot,
                snapshot,
                None,
                admission,
                &sender,
                PreviewError::PlanFailed("invalid snapshot path".to_owned()),
            );
            return;
        }
    };
    let contained = match contained_import_file(&journal, &import_id, &relative) {
        Ok(path) => path,
        Err(error) => {
            discard_retained(
                &slot,
                snapshot,
                None,
                admission,
                &sender,
                PreviewError::NotFound(error.to_string()),
            );
            return;
        }
    };
    let args = match preview_command(&contained, &options, &metadata) {
        Ok(args) => args,
        Err(error) => {
            discard_retained(&slot, snapshot, None, admission, &sender, error);
            return;
        }
    };
    let captured = match slot.bind(Arc::clone(&admission), args) {
        Ok(captured) => captured,
        Err(error) => {
            discard_retained(
                &slot,
                snapshot,
                None,
                admission,
                &sender,
                PreviewError::PlanFailed(error),
            );
            return;
        }
    };
    let previewed = match captured.preview() {
        Ok(run) => run,
        Err(error) => {
            discard_retained(
                &slot,
                snapshot,
                Some(captured),
                admission,
                &sender,
                PreviewError::PlanFailed(error),
            );
            return;
        }
    };
    let size = match size_from_preview(previewed) {
        Ok(size) => size,
        Err(error) => {
            discard_retained(&slot, snapshot, Some(captured), admission, &sender, error);
            return;
        }
    };
    let (command_sender, command_receiver) = mpsc::channel();
    let (done_sender, done_receiver) = mpsc::channel();
    let ready = EmbeddedReady {
        size,
        relative: snapshot.relative.clone(),
        digest: snapshot.digest.clone(),
        release: SnapshotRelease {
            command: Some(command_sender),
            done: Some(done_receiver),
        },
    };
    if sender.send(Ok(ready)).is_err() {
        discard_retained_parts(&slot, snapshot, Some(captured), admission);
        return;
    }
    let fate = command_receiver.recv().unwrap_or(SnapshotFate::Discard);
    match fate {
        SnapshotFate::Keep => snapshot.persist(),
        SnapshotFate::Discard => {
            slot.wait_before_snapshot_delete();
            snapshot.delete_unkept();
        }
    }
    drop(captured);
    drop(admission);
    let _ = done_sender.send(());
}

fn discard_retained(
    slot: &crate::ImportRouteSlot,
    snapshot: solstone_core_import::snapshot::Snapshot,
    captured: Option<Captured>,
    admission: Arc<dyn crate::ImportAdmission>,
    sender: &mpsc::Sender<Result<EmbeddedReady, PreviewError>>,
    error: PreviewError,
) {
    discard_retained_parts(slot, snapshot, captured, admission);
    let _ = sender.send(Err(error));
}

fn discard_retained_parts(
    slot: &crate::ImportRouteSlot,
    snapshot: solstone_core_import::snapshot::Snapshot,
    captured: Option<Captured>,
    admission: Arc<dyn crate::ImportAdmission>,
) {
    slot.wait_before_snapshot_delete();
    snapshot.delete_unkept();
    drop(captured);
    drop(admission);
}

async fn plan_using(
    program: &Path,
    path: &Path,
    options: &Value,
    metadata: &ImportMetadata,
    bound: Duration,
) -> Result<Value, PreviewError> {
    let args = preview_command(path, options, metadata)?;
    let mut child = tokio::process::Command::new(program);
    // A new importer must not inherit the web process's consumed admission.
    #[cfg(windows)]
    for name in solstone_core_system::process::launch_only_environment_names() {
        child.env_remove(name);
    }
    #[cfg(unix)]
    solstone_core_system::process::remove_launch_only_environment(child.as_std_mut());
    child
        .args(&args[2..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let output = tokio::time::timeout(bound, child.output())
        .await
        .map_err(|_| {
            PreviewError::PlanFailed(
                "the import preview timed out; try a smaller source".to_owned(),
            )
        })?
        .map_err(|error| {
            PreviewError::PlanFailed(format!("could not prepare the import preview: {error}"))
        })?;
    if !output.status.success() {
        return Err(PreviewError::PlanFailed(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    let size: Value = serde_json::from_slice(&output.stdout).map_err(|_| {
        PreviewError::PlanFailed("the importer did not return a size preview".to_owned())
    })?;
    refuse_what_the_page_cant_start(&size, from_body_card(metadata))?;
    require_size_preview(size)
}

pub(crate) async fn preview(
    State(state): State<AppState>,
    selected_locale: Option<Extension<ResponseLocale>>,
    Json(data): Json<Value>,
) -> Response {
    let locale = selected_locale.map_or(ENGLISH, |Extension(locale)| locale.0);
    let resolved_id = crate::lifecycle::resolve_import_id(&state.root, &data);
    let _guard = if let Some(id) = resolved_id.as_deref() {
        Some(crate::start_lock::acquire(&state.root, id).await)
    } else {
        None
    };
    let root = state.root.clone();
    let previewed = prepare_for_review(&state, locale, data).await;
    match previewed {
        Ok(mut preview) => {
            if let Some(id) = resolved_id.as_deref() {
                crate::apple_card::add_space(&root, id, &mut preview, locale);
            }
            json_response(StatusCode::OK, preview)
        }
        Err(error) => {
            preview_error_response(StatusCode::BAD_REQUEST, "import_preview_failed", &error)
        }
    }
}

pub(crate) async fn prepare_for_review(
    state: &AppState,
    locale: &str,
    data: Value,
) -> Result<Value, PreviewError> {
    if let Some(slot) = state.route.clone() {
        create_preview(
            locale,
            state.root.clone(),
            data,
            PreviewPlan::Embedded(slot),
        )
        .await
    } else {
        let program = planner()?;
        create_preview(
            locale,
            state.root.clone(),
            data,
            PreviewPlan::Program(&program),
        )
        .await
    }
}

/// A preview record known in memory and not yet written.
pub(crate) struct PendingPreview {
    pub(crate) record: Value,
    id: String,
    snapshot: Option<solstone_core_import::snapshot::Snapshot>,
    release: Option<SnapshotRelease>,
    hold: Option<Captured>,
    setting: Option<Value>,
    source_hint: Option<String>,
}

impl Drop for PendingPreview {
    fn drop(&mut self) {
        drop(self.snapshot.take());
        drop(self.release.take());
        drop(self.hold.take());
    }
}

struct AssembledPreview {
    response: Value,
    pending: PendingPreview,
}

/// Write a preview record. The planning lease is held until this returns.
pub(crate) fn commit_pending_preview(
    root: &Path,
    mut pending: PendingPreview,
) -> Result<(), PreviewError> {
    let committed = (|| {
        let mut metadata = read_import_metadata(root, &pending.id)
            .map_err(|error| PreviewError::NotFound(error.to_string()))?;
        // A settings edit during planning must not bless the earlier options.
        if metadata.get("setting") != pending.setting.as_ref()
            || source_hint(&metadata) != pending.source_hint
        {
            return Err(PreviewError::SourceChanged(
                "the import settings changed; preview again".to_owned(),
            ));
        }
        metadata.remove("bulk_check_error");
        metadata.insert("preview".to_owned(), pending.record.clone());
        write_import_metadata(root, &pending.id, &metadata)
            .map_err(|error| PreviewError::PlanFailed(error.to_string()))?;
        if let Some(snapshot) = pending.snapshot.take() {
            snapshot.persist();
        }
        if let Some(release) = pending.release.take() {
            release.keep();
        }
        Ok(())
    })();
    drop(pending.snapshot.take());
    drop(pending.release.take());
    drop(pending.hold.take());
    committed
}

async fn assemble_preview(
    locale: &str,
    root: &Path,
    data: Value,
    program: PreviewPlan<'_>,
) -> Result<AssembledPreview, PreviewError> {
    let snapshot_root = root.to_path_buf();
    let input = tokio::task::spawn_blocking(move || checked_input(&snapshot_root, &data))
        .await
        .map_err(|error| PreviewError::PlanFailed(error.to_string()))??;
    // Desktop still snapshots, then plans. Embedded prepares on the retained worker.
    let prepared = match program {
        PreviewPlan::Embedded(slot) => {
            let ready = embedded_snapshot(slot, root, &input).await?;
            AssembledParts {
                size: ready.size,
                relative: ready.relative,
                digest: ready.digest,
                hold: None,
                snapshot: None,
                release: Some(ready.release),
            }
        }
        other => {
            let snapshot_root = root.to_path_buf();
            let source = input.source.clone();
            let id = input.id.clone();
            let snapshot = tokio::task::spawn_blocking(move || {
                solstone_core_import::snapshot::create(&snapshot_root, &id, &source)
                    .map_err(snapshot_failure)
            })
            .await
            .map_err(|error| PreviewError::PlanFailed(error.to_string()))??;
            let relative_str = snapshot
                .relative
                .to_str()
                .ok_or_else(|| PreviewError::PlanFailed("invalid snapshot path".to_owned()))?;
            let source = contained_import_file(root, &input.id, relative_str)
                .map_err(|error| PreviewError::NotFound(error.to_string()))?;
            let (size, hold) = plan(other, &source, &input.options, &input.metadata).await?;
            AssembledParts {
                size,
                relative: snapshot.relative.clone(),
                digest: snapshot.digest.clone(),
                hold,
                snapshot: Some(snapshot),
                release: None,
            }
        }
    };
    if crate::bulk::requires_review(&input.metadata)
        && (prepared.size["entries"].as_u64().is_none()
            || prepared.size["days"].as_u64().is_none()
            || (prepared.size["estimated_thoughts"].as_u64().is_none()
                && !(prepared.size["ready"] == false
                    && prepared.size["review_lines"]
                        .as_array()
                        .is_some_and(|lines| !lines.is_empty())))
            || !prepared.size["plan_digest"]
                .as_str()
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())))
    {
        return Err(PreviewError::PlanFailed(
            "the source did not supply a complete bulk review".into(),
        ));
    }
    let record = json!({"source": input.source, "relative": prepared.relative, "digest": prepared.digest, "options": input.options, "size": prepared.size});
    let token = format!("{:x}", Sha256::digest(record.to_string().as_bytes()));
    let mut record = record;
    record["token"] = json!(token);
    let notice = if input.options["force"].as_bool() == Some(true) {
        let previous = input
            .metadata
            .get("source_timestamp")
            .and_then(Value::as_str)
            .unwrap_or(&input.id);
        let planned = input.options["timestamp"]
            .as_str()
            .ok_or_else(|| PreviewError::InvalidRequest("missing timestamp".to_owned()))?;
        let fresh = input.options["resolved_timestamp"]
            .as_str()
            .unwrap_or(planned);
        match (
            solstone_core_import::validate_timestamp(fresh),
            solstone_core_import::validate_timestamp(previous),
            solstone_core_import::validate_timestamp(planned),
        ) {
            (Ok(fresh), Ok(previous), Ok(planned)) if fresh.day() != previous.day() => {
                Some(strings(
                    locale,
                    "journal.window.import.response.preview.force.day",
                    [
                        ("fileday", fresh.day()),
                        ("previous", previous.day()),
                        ("planned", planned.day()),
                    ],
                ))
            }
            _ => None,
        }
    } else {
        None
    };
    let mut size = prepared.size;
    if let Some(units) = size.get_mut("other_units").and_then(Value::as_array_mut)
        && let Some(unit) = units.first_mut()
    {
        let label = match unit.as_str() {
            Some("other archive files") => {
                Some("journal.window.import.response.preview.archive.other.files")
            }
            Some("Apple Health records") => {
                Some("journal.window.import.response.preview.apple.other.records")
            }
            _ => None,
        };
        if let Some(label) = label {
            *unit = json!(text(locale, label));
        }
    }
    if locale != ENGLISH
        && size.get("schema").and_then(Value::as_str) == Some("solstone.import.evernote.preview.v1")
        && let Some(lines) = size.get_mut("lines").and_then(Value::as_array_mut)
    {
        for line in lines {
            if let Some(localized) = line.as_str().and_then(|line| {
                solstone_core_import_sources::evernote::project_preview_line(locale, line)
            }) {
                *line = json!(localized);
            }
        }
    }
    let mut response = json!({"preview_token": token, "import_id": input.id, "size": size, "force_notice": notice});
    if let Some(paused) = input.options.get("backfill_paused") {
        response["backfill_paused"] = paused.clone();
    }
    Ok(AssembledPreview {
        response,
        pending: PendingPreview {
            id: input.id,
            record,
            snapshot: prepared.snapshot,
            release: prepared.release,
            hold: prepared.hold,
            setting: input.metadata.get("setting").cloned(),
            source_hint: source_hint(&input.metadata),
        },
    })
}

struct AssembledParts {
    size: Value,
    relative: PathBuf,
    digest: String,
    hold: Option<Captured>,
    snapshot: Option<solstone_core_import::snapshot::Snapshot>,
    release: Option<SnapshotRelease>,
}

async fn create_preview(
    locale: &str,
    root: PathBuf,
    data: Value,
    program: PreviewPlan<'_>,
) -> Result<Value, PreviewError> {
    let assembled = assemble_preview(locale, &root, data, program).await?;
    let response = assembled.response.clone();
    tokio::task::spawn_blocking(move || {
        commit_pending_preview(&root, assembled.pending)?;
        Ok::<_, PreviewError>(response)
    })
    .await
    .map_err(|error| PreviewError::PlanFailed(error.to_string()))?
}

fn accept_record(
    root: &Path,
    data: &Value,
    input: &Input,
    record: &Value,
) -> Result<PathBuf, PreviewError> {
    let token = data
        .get("preview_token")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            PreviewError::InvalidRequest("preview the import before starting".to_owned())
        })?;
    if record.get("token").and_then(Value::as_str) != Some(token)
        || record["options"] != input.options
        || record["source"] != json!(input.source)
    {
        return Err(PreviewError::SourceChanged(
            "the source or settings changed; preview again before starting".to_owned(),
        ));
    }
    let digest = record["digest"]
        .as_str()
        .ok_or_else(|| PreviewError::PlanFailed("the saved preview is unreadable".to_owned()))?;
    solstone_core_import::snapshot::verify(&input.source, digest)
        .map_err(PreviewError::SourceChanged)?;
    let relative = record["relative"]
        .as_str()
        .ok_or_else(|| PreviewError::PlanFailed("the saved preview is unreadable".to_owned()))?;
    let snapshot = contained_import_file(root, &input.id, relative)
        .map_err(|error| PreviewError::NotFound(error.to_string()))?;
    solstone_core_import::snapshot::verify(&snapshot, digest)
        .map_err(PreviewError::SourceChanged)?;
    Ok(snapshot)
}

fn reject_empty(size: &Value) -> Result<(), PreviewError> {
    if size.get("plan_digest").is_some()
        && let Some(ready) = size["ready"].as_bool()
    {
        return if ready {
            Ok(())
        } else {
            Err(PreviewError::NothingToImport)
        };
    }
    if size["schema"] == crate::audio_archive::SIZE_SCHEMA && size["tiles"].as_u64() == Some(0) {
        return Err(PreviewError::NothingToImport);
    }
    if size["recordings"].as_u64() == Some(0) && size["other_units"].is_null() {
        return Err(PreviewError::NothingToImport);
    }
    Ok(())
}

fn load_saved_preview(root: &Path, data: &Value) -> Result<(Input, Value, PathBuf), PreviewError> {
    let input = input(root, data)?;
    let record = input.metadata.get("preview").cloned().ok_or_else(|| {
        PreviewError::InvalidRequest("preview the import before starting".to_owned())
    })?;
    let snapshot = accept_record(root, data, &input, &record)?;
    Ok((input, record, snapshot))
}

async fn confirm_existing_preview(
    root: &Path,
    mut data: Value,
    program: PreviewPlan<'_>,
    previewed_here: bool,
) -> Result<Value, PreviewError> {
    let checked_root = root.to_path_buf();
    let checked_data = data.clone();
    let (input, record, snapshot) =
        tokio::task::spawn_blocking(move || load_saved_preview(&checked_root, &checked_data))
            .await
            .map_err(|error| PreviewError::PlanFailed(error.to_string()))??;
    let (current, hold) = if previewed_here {
        (record["size"].clone(), None)
    } else {
        plan(program, &snapshot, &input.options, &input.metadata).await?
    };
    if current != record["size"] {
        drop(hold);
        return Err(PreviewError::SourceChanged(
            "the import size changed as your journal changed; preview it again".to_owned(),
        ));
    }
    drop(hold);
    reject_empty(&current)?;
    data["import_id"] = json!(input.id);
    data["_preview_source"] = record["relative"].clone();
    Ok(data)
}

pub(crate) async fn validate_start(
    root: &Path,
    mut data: Value,
    program: PreviewPlan<'_>,
) -> Result<Value, PreviewError> {
    // No client can supply the private, already-validated start fields.
    if let Some(object) = data.as_object_mut() {
        object.remove("_preview_source");
    }
    // A start without a token is the owner's start instruction from a client with no size
    // step, such as a share from the phone. It is previewed here, under the same snapshot,
    // settings and size binding as a preview the owner saw.
    let previewed_here = data.get("preview_token").and_then(Value::as_str).is_none();
    if previewed_here {
        let preview =
            create_preview(ENGLISH, root.to_path_buf(), data.clone(), program.clone()).await?;
        data["preview_token"] = preview["preview_token"].clone();
    }
    confirm_existing_preview(root, data, program, previewed_here).await
}

/// Prepare an embedded start. A start that still needs a preview keeps that
/// record in memory so the caller can capture the final command before writing it.
pub(crate) async fn prepare_embedded_start(
    root: &Path,
    mut data: Value,
    slot: Arc<crate::ImportRouteSlot>,
) -> Result<(Value, Option<PendingPreview>), PreviewError> {
    if let Some(object) = data.as_object_mut() {
        object.remove("_preview_source");
    }
    let previewed_here = data.get("preview_token").and_then(Value::as_str).is_none();
    if !previewed_here {
        let data = confirm_existing_preview(root, data, PreviewPlan::Embedded(slot), false).await?;
        return Ok((data, None));
    }
    let validation = Arc::clone(&slot);
    let assembled =
        assemble_preview(ENGLISH, root, data.clone(), PreviewPlan::Embedded(slot)).await?;
    data["preview_token"] = assembled.response["preview_token"].clone();
    let checked_root = root.to_path_buf();
    let checked_data = data.clone();
    // The preview moves into the blocking reader. Cancelling this await detaches
    // that reader and must not signal cleanup before the reader returns.
    let pending = assembled.pending;
    let (input, pending) = tokio::task::spawn_blocking(move || {
        validation.wait_before_validation();
        let input = match input(&checked_root, &checked_data) {
            Ok(input) => input,
            Err(error) => {
                drop(pending);
                return Err(error);
            }
        };
        if let Err(error) = accept_record(&checked_root, &checked_data, &input, &pending.record) {
            drop(pending);
            return Err(error);
        }
        Ok((input, pending))
    })
    .await
    .map_err(|error| PreviewError::PlanFailed(error.to_string()))??;
    reject_empty(&pending.record["size"])?;
    data["import_id"] = json!(input.id);
    data["_preview_source"] = pending.record["relative"].clone();
    Ok((data, Some(pending)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Re-enter this test in a parent with a consumed launch descriptor, then
    /// run the real preview subprocess path. No process-global environment is
    /// changed in the test harness that runs the rest of the suite.
    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn a_preview_child_does_not_receive_its_parents_launch_admission() {
        const CHILD: &str = "SOLSTONE_PREVIEW_INHERITANCE_TEST";
        const VALUE: &str = "SOLSTONE_PREVIEW_PARENT_VALUE";
        #[cfg(windows)]
        const LAUNCH: &str = "SOL_WINDOWS_LAUNCH";
        #[cfg(unix)]
        const LAUNCH: &str = solstone_core_system::lifecycle::HOSTED_GENERATION_ENV;

        if std::env::var_os(CHILD).is_none() {
            let output = tokio::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "preview::tests::a_preview_child_does_not_receive_its_parents_launch_admission",
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .env(LAUNCH, "consumed-parent-admission")
                .env(VALUE, "kept")
                .output()
                .await
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed"),
                "{stdout}\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        assert_eq!(std::env::var(LAUNCH).unwrap(), "consumed-parent-admission");
        let root = tempfile::tempdir().unwrap();
        let size = json!({"schema": "solstone.import.size.v1", "recordings": 1, "days": 1});
        #[cfg(windows)]
        let program = {
            let program = root.path().join("importer.cmd");
            fs::write(
                &program,
                format!(
                    "@echo off\r\nif defined {LAUNCH} exit /b 70\r\nif not \"%{VALUE}%\"==\"kept\" exit /b 71\r\necho {size}\r\n"
                ),
            )
            .unwrap();
            program
        };
        #[cfg(unix)]
        let program = {
            use std::os::unix::fs::PermissionsExt as _;
            let program = root.path().join("importer");
            fs::write(
                &program,
                format!(
                    "#!/bin/sh\n[ -z \"${{{LAUNCH}:-}}\" ] || exit 70\n[ \"${{{VALUE}:-}}\" = kept ] || exit 71\nprintf '%s\\n' '{size}'\n"
                ),
            )
            .unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
            program
        };
        let actual = plan_written(
            &program,
            root.path(),
            &json!({"zone": "UTC", "timestamp": "20261111_120000"}),
            &ImportMetadata::new(),
            Duration::from_secs(10),
        )
        .await
        .unwrap();
        assert_eq!(actual, size);
    }

    /// `plan_using` on a script the test just wrote. Under parallel tests a
    /// sibling's fork can still hold the script's write handle when it is run
    /// (`Text file busy`), so only that is tried again, briefly.
    #[cfg(any(unix, feature = "full-tests"))]
    async fn plan_written(
        program: &Path,
        path: &Path,
        options: &Value,
        metadata: &ImportMetadata,
        bound: Duration,
    ) -> Result<Value, PreviewError> {
        let mut tries = 0;
        loop {
            let result = plan_using(program, path, options, metadata, bound).await;
            match &result {
                Err(error) if tries < 50 && format!("{error:?}").contains("Text file busy") => {
                    tries += 1;
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                _ => return result,
            }
        }
    }

    /// The route a desktop page takes: the importer as its own process.
    #[cfg(unix)]
    #[tokio::test]
    async fn the_programs_refusal_reaches_the_page_on_the_desktop_route() {
        use std::os::unix::fs::PermissionsExt as _;
        const WORDS: &str = "saving an Apple Health export needs your go-ahead";
        let root = tempfile::tempdir().unwrap();
        let program = root.path().join("importer");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' '{{\"source\":\"apple_health\",\"page_refusal\":\"{WORDS}\"}}'\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let options = json!({"zone": "UTC", "timestamp": "20261012_120000"});
        let error = plan_written(
            &program,
            root.path(),
            &options,
            &ImportMetadata::new(),
            Duration::from_secs(10),
        )
        .await
        .unwrap_err();
        let body = preview_error_body("import_preview_failed", &error);
        assert_eq!(body["error"], WORDS, "{body}");
    }

    /// The route the phone takes: the importer in process, refused before it previews.
    #[test]
    fn the_phones_refusal_is_what_the_page_shows() {
        let words = solstone_core_import::cli_render::EMBEDDED_BODY_REFUSAL;
        let run = CliRun {
            stdout: String::new(),
            stderr: format!("{words}\n"),
            exit_code: 1,
        };
        let error = size_from_preview(run).unwrap_err();
        let body = preview_error_body("import_preview_failed", &error);
        assert_eq!(body["error"], words, "{body}");
    }

    #[test]
    fn a_preview_the_page_cant_start_shows_the_importers_own_words() {
        const WORDS: &str =
            "saving an Apple Health export needs your go-ahead, so nothing was saved.";
        let run = CliRun {
            stdout: format!(
                "{}\n",
                json!({"source": "apple_health", "page_refusal": WORDS})
            ),
            stderr: String::new(),
            exit_code: 0,
        };
        let error = size_from_preview(run).unwrap_err();
        let body = preview_error_body("import_preview_failed", &error);
        assert_eq!(body["error"], WORDS, "{body}");
    }
    #[test]
    fn only_the_apple_card_can_start_a_save_that_needs_the_go_ahead() {
        let needs = json!({"schema": "solstone.import.size.v1", "source": "apple_health",
            "other_units": ["Apple Health records", 1], "go_ahead": "needs your go-ahead"});
        let Err(PreviewError::Refused(words)) = refuse_what_the_page_cant_start(&needs, false)
        else {
            panic!("another page started a save that needs the go-ahead");
        };
        assert_eq!(words, "needs your go-ahead");
        assert!(refuse_what_the_page_cant_start(&needs, true).is_ok());
        // An export the importer refuses is refused on the card too.
        let refused = json!({"source": "apple_health", "page_refusal": "looks incomplete",
            "go_ahead": "needs your go-ahead"});
        let Err(PreviewError::Refused(words)) = refuse_what_the_page_cant_start(&refused, true)
        else {
            panic!("the card started a refused export");
        };
        assert_eq!(words, "looks incomplete");
        let mut card = ImportMetadata::new();
        assert!(!from_body_card(&card));
        card.insert("source_hint".to_owned(), json!("apple_health"));
        assert!(from_body_card(&card));
    }

    const ID: &str = "20261011_120000";
    fn fixture() -> (tempfile::TempDir, Value) {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("imports").join(ID);
        fs::create_dir_all(&directory).unwrap();
        let source = directory.join("notes.txt");
        fs::write(&source, "a note").unwrap();
        write_import_metadata(
            root.path(),
            ID,
            json!({"file_path":source, "setting":"office", "source_hash":solstone_core_import::hash_source(&source).unwrap().as_str()})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        (root, json!({"path":source, "timestamp":ID, "import_id":ID}))
    }
    #[tokio::test]
    async fn settings_for_a_local_pointer_use_its_import_id_and_check_the_source() {
        let (root, _) = fixture();
        let source = root.path().join("owner-notes.txt");
        fs::write(&source, "owner material").unwrap();
        let mut metadata = read_import_metadata(root.path(), ID).unwrap();
        metadata.insert("file_path".into(), json!(source));
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        let state = AppState {
            root: root.path().to_path_buf(),
            route: None,
        };
        let response = crate::lifecycle::meta(
            State(state.clone()),
            Json(json!({"path":source,"import_id":ID,"setting":"home"})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            read_import_metadata(root.path(), ID).unwrap()["setting"],
            "home"
        );
        let response = crate::lifecycle::meta(
            State(state),
            Json(
                json!({"path":root.path().join("different.txt"),"import_id":ID,"setting":"wrong"}),
            ),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            read_import_metadata(root.path(), ID).unwrap()["setting"],
            "home"
        );
        assert_eq!(fs::read_to_string(source).unwrap(), "owner material");
    }
    #[tokio::test]
    async fn a_start_that_cannot_be_previewed_is_refused_without_admission_or_outputs() {
        let (root, data) = fixture();
        let error = validate_start(
            root.path(),
            data,
            PreviewPlan::Program(&root.path().join("no-importer")),
        )
        .await
        .unwrap_err();
        assert!(
            error
                .detail()
                .contains("could not prepare the import preview"),
            "{:?}",
            error
        );
        assert!(!root.path().join("chronicle").exists());
        assert!(
            read_import_metadata(root.path(), ID)
                .unwrap()
                .get("preview")
                .is_none()
        );
        assert_eq!(
            solstone_core_import::project_import_result(root.path(), ID).status,
            solstone_core_import::ProjectionStatus::Pending
        );
    }
    #[tokio::test]
    async fn changed_source_settings_and_date_refuse_before_planning() {
        let (root, mut data) = fixture();
        let input = input(root.path(), &data).unwrap();
        let snapshot =
            solstone_core_import::snapshot::create(root.path(), ID, &input.source).unwrap();
        let mut metadata = input.metadata.clone();
        metadata.insert(
            "preview".into(),
            json!({"token":"token", "source":input.source,"relative":snapshot.relative,"digest":snapshot.digest,"options":input.options,"size":{"recordings":1,"days":1}}),
        );
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        snapshot.persist();
        data["preview_token"] = json!("token");
        let mut changed = data.clone();
        changed["timestamp"] = json!("20261012_120000");
        assert!(
            validate_start(
                root.path(),
                changed,
                PreviewPlan::Program(Path::new("unused")),
            )
            .await
            .unwrap_err()
            .detail()
            .contains("settings changed")
        );
        metadata.insert("setting".into(), json!("home"));
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        assert!(
            validate_start(
                root.path(),
                data.clone(),
                PreviewPlan::Program(Path::new("unused")),
            )
            .await
            .unwrap_err()
            .detail()
            .contains("settings changed")
        );
        metadata.insert("setting".into(), json!("office"));
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        fs::write(input.source, "a changed note").unwrap();
        assert!(
            validate_start(root.path(), data, PreviewPlan::Program(Path::new("unused")),)
                .await
                .unwrap_err()
                .detail()
                .contains("source changed")
        );
        assert!(!root.path().join("chronicle").exists());
    }
    #[cfg(all(unix, feature = "full-tests"))]
    #[tokio::test]
    async fn a_blocked_preview_keeps_the_executor_responsive_and_times_out() {
        use std::os::unix::fs::PermissionsExt;
        let (root, data) = fixture();
        let input = input(root.path(), &data).unwrap();
        let program = root.path().join("blocked-preview");
        fs::write(&program, "#!/bin/sh\nexec sleep 60\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
        let preview = plan_using(
            &program,
            &input.source,
            &input.options,
            &input.metadata,
            Duration::from_millis(100),
        );
        tokio::pin!(preview);
        tokio::select! {
            result = &mut preview => panic!("the preview should still be blocked: {result:?}"),
            () = tokio::time::sleep(Duration::from_millis(10)) => {},
        }
        assert!(preview.await.unwrap_err().detail().contains("timed out"));
    }

    struct HoldWatch {
        path: PathBuf,
        expect_present: bool,
        dropped: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl Drop for HoldWatch {
        fn drop(&mut self) {
            assert_eq!(self.path.exists(), self.expect_present);
            self.dropped
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }

    impl crate::CapturedImport for HoldWatch {
        fn preview(&self) -> Result<CliRun, String> {
            Err("unused".to_owned())
        }

        fn run(&self) -> Result<CliRun, String> {
            Err("unused".to_owned())
        }
    }

    fn settings_refusal(
        root: &Path,
        snapshot: solstone_core_import::snapshot::Snapshot,
        present: bool,
    ) {
        let directory = root
            .join("imports")
            .join(ID)
            .join(snapshot.relative.parent().expect("snapshot directory"));
        let dropped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let pending = PendingPreview {
            record: json!({}),
            id: ID.to_owned(),
            snapshot: Some(snapshot),
            release: None,
            hold: Some(Arc::new(HoldWatch {
                path: directory.clone(),
                expect_present: present,
                dropped: Arc::clone(&dropped),
            })),
            setting: Some(json!("office")),
            source_hint: None,
        };
        let mut metadata = read_import_metadata(root, ID).unwrap();
        metadata.insert("setting".into(), json!("home"));
        write_import_metadata(root, ID, &metadata).unwrap();
        match commit_pending_preview(root, pending) {
            Err(PreviewError::SourceChanged(message)) => {
                assert_eq!(message, "the import settings changed; preview again");
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(dropped.load(std::sync::atomic::Ordering::Acquire));
        assert_eq!(directory.exists(), present);
    }

    #[test]
    fn a_settings_change_drops_a_fresh_snapshot_before_the_hold_and_keeps_a_reused_one() {
        let (root, data) = fixture();
        let input = input(root.path(), &data).unwrap();
        let fresh = solstone_core_import::snapshot::create(root.path(), ID, &input.source).unwrap();
        settings_refusal(root.path(), fresh, false);

        let mut metadata = read_import_metadata(root.path(), ID).unwrap();
        metadata.insert("setting".into(), json!("office"));
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        let prepared =
            solstone_core_import::snapshot::create(root.path(), ID, &input.source).unwrap();
        let relative = prepared.relative.clone();
        let digest = prepared.digest.clone();
        prepared.persist();
        metadata.insert(
            "preview".into(),
            json!({
                "source": input.source.to_str().unwrap(),
                "digest": digest,
                "relative": relative.to_str().unwrap(),
            }),
        );
        write_import_metadata(root.path(), ID, &metadata).unwrap();
        let reused =
            solstone_core_import::snapshot::create(root.path(), ID, &input.source).unwrap();
        assert_eq!(reused.relative, relative);
        settings_refusal(root.path(), reused, true);
    }
}

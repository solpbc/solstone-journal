// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native backup Convey routes. Engine POSTs start restic/rclone work and
//! report a page-native operation on GET status.

#![allow(clippy::result_large_err)] // Route handlers return the exact HTTP refusal envelope on the Err path.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    Router,
    body::Bytes,
    routing::{get, post},
};
use serde_json::{Map, Value, json};
use solstone_core_backup::{
    Destination, HostedBinding, delete_hosted_binding_if, get_destination, get_keys,
    load_hosted_binding, save_hosted_binding, set_enabled, set_mode,
};
use solstone_core_backup_runtime::engine::KEY_LABEL_TIMEOUT_SECONDS;
use solstone_core_backup_runtime::hosted_runtime::fetch_hosted_credentials;
use solstone_core_backup_runtime::restore::{
    MobileRestoreIdentity, MobileSelection, restore_mobile_journal,
};
use solstone_core_backup_runtime::{
    BackupServices, Clock, ClosedToolError, DestinationEditRefusal, EditConfirmations,
    HttpTransport, JournalMaintenance, LOOK_LIMIT, NativeJournalMaintenance, NativeRestoreRecorder,
    OwnKeys, OwnSetupRefusal, ResolvedTools, RestoreOutcome, RestoreRecorder, SystemToolRunner,
    ToolRunner, UreqHttpTransport, destination_usable, init_own_repository, log_key_label_outcome,
    neutralize_key_labels, operated_destination, own_repository, resolve_operational_tools,
    supervisor, validate_destination,
};

pub mod archive_operation;
pub mod archive_worker;
mod assets;
pub mod creator_recovery;
mod first_restore;
mod hosted_transfer;
pub mod init_restore;
pub use first_restore::PausedRestore;
#[cfg(windows)]
mod cleanup;
mod config;
mod handoff_poll;
mod keys;
mod last_counted;
pub mod maintenance;
mod measurement;
mod offload_enable;
mod offload_report;
mod offload_support;
mod operation;
mod pause;
mod recovery_owner;
pub mod removal_report;
mod response;
mod restore_prepare;
pub mod restore_report;
mod status;
pub use status::{home_backup_observation, restore_left_open};
mod teardown_report;
mod validation;

pub mod route_lifetime;

pub use operation::{AdmitWrite, WriteGuard, admit_write};
pub use response::result_message as guidance_message;
pub(crate) use route_lifetime::LifetimeRunner;
pub use route_lifetime::{BackupRouteDrain, BackupRouteLifetime, BackupRouteStop};
pub use validation::{HandoffFieldError, require_https_portal_url};

use measurement::SharedMeasurementCache;
use operation::{SharedOperationSlot, Terminal};
use restore_prepare::SharedRestorePrepare;

pub fn invalid_operation_response() -> axum::response::Response {
    response::error(
        axum::http::StatusCode::BAD_REQUEST,
        response::Wording::Catalog(
            "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
        ),
        "invalid_operation_for_state",
        "",
    )
}

/// The service is stopping: running archive children are killed and reaped
/// rather than left behind. False if some remain after `timeout`.
pub fn stop_archive_work(timeout: std::time::Duration) -> bool {
    solstone_core_backup::archive_admission::stop_archive_work();
    solstone_core_backup::archive_admission::wait_for_archive_children(timeout)
}

#[derive(Clone)]
pub struct BackupWebDeps {
    pub journal_root: PathBuf,
    pub(crate) root_owner: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    pub cache: SharedMeasurementCache,
    pub operations: SharedOperationSlot,
    pub runner: Arc<dyn ToolRunner + Send + Sync>,
    pub http: Arc<dyn HttpTransport + Send + Sync>,
    pub clock: Arc<dyn Clock + Send + Sync>,
    pub journal_maintenance: Arc<dyn JournalMaintenance + Send + Sync>,
    pub restore_recorder: Arc<dyn RestoreRecorder + Send + Sync>,
    pub executable: PathBuf,
    pub portal_base: String,
    pub version: &'static str,
    pub handoff_poll_lease: Arc<AtomicBool>,
    /// Fixed native queue admission. An accepted reference is not a completion.
    pub verification_submitter: Option<VerificationSubmitter>,
    /// Current fixed-routine admission for this serving lifetime; no submission.
    pub offload_dispatch_probe: Option<OffloadDispatchProbe>,
    /// Serving a journal that must not be written, so a finished count isn't kept.
    pub read_only: bool,
    pub(crate) restore_prepare: SharedRestorePrepare,
    pub(crate) init_hosted_choice: init_restore::SharedHostedChoice,
    /// Whether setup's search removed another job's lock from the backup it
    /// found. The next restore takes it.
    pub(crate) init_lock_cleared: Arc<AtomicBool>,
}

/// Host-owned admission for the single `backup:verify` routine.
pub type VerificationSubmitter = Arc<dyn Fn() -> Result<String, &'static str> + Send + Sync>;
pub type OffloadDispatchProbe = Arc<dyn Fn() -> bool + Send + Sync>;

struct ProductionClock;

impl Clock for ProductionClock {
    fn now_unix(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }

    fn iso_week(&self) -> u8 {
        jiff::tz::Offset::UTC
            .to_datetime(jiff::Timestamp::now())
            .date()
            .iso_week_date()
            .week()
            .unsigned_abs()
    }
}

impl BackupWebDeps {
    #[cfg(feature = "full-tests")]
    pub fn poison_operation_mutex_for_test(&self) {
        let _held = self.operations.lock().unwrap();
        panic!("injected operation-domain mutex poison");
    }

    pub fn new(journal_root: PathBuf) -> Self {
        let cache = measurement::new(&journal_root);
        Self::production(journal_root, cache)
    }

    /// Bind native backup work to the root captured by its host.
    pub fn with_root(
        root: Arc<solstone_core_journal_io::JournalRoot>,
    ) -> Result<Self, solstone_core_journal_io::JournalRootError> {
        root.revalidate_canonical_binding()?;
        let journal = root.canonical_path().to_path_buf();
        let deps = Self::production_with_owner(
            journal.clone(),
            measurement::new(&journal),
            solstone_core_journal_io::whole_journal_restore::TargetUseOwner::from_root(Arc::clone(
                &root,
            )),
        );
        #[cfg(target_os = "ios")]
        let deps = {
            let mut deps = deps;
            deps.runner = Arc::new(
                solstone_core_backup_runtime::ios_callable::IosRootToolRunner::new(
                    root,
                    deps.runner,
                )?,
            );
            deps
        };
        Ok(deps)
    }

    pub fn retained_root(
        &self,
    ) -> Result<
        Arc<solstone_core_journal_io::JournalRoot>,
        solstone_core_journal_io::JournalRootError,
    > {
        use solstone_core_journal_io::JournalRootError;
        let root = self
            .root_owner
            .root()
            .map_err(|_| JournalRootError::Changed)?;
        // The public path may be relative or an alias at a desktop entry, but
        // it cannot redirect this dependency owner to another journal.
        let path =
            std::fs::canonicalize(&self.journal_root).map_err(|_| JournalRootError::Changed)?;
        let observed = solstone_core_journal_io::JournalRoot::open(&path)
            .map_err(|_| JournalRootError::Changed)?;
        if observed.identity() != root.identity() {
            return Err(JournalRootError::Changed);
        }
        observed.revalidate_canonical_binding()?;
        root.revalidate_canonical_binding()?;
        Ok(root)
    }

    pub fn target_use_owner(
        &self,
    ) -> solstone_core_journal_io::whole_journal_restore::TargetUseOwner {
        self.root_owner.clone()
    }

    fn production(journal_root: PathBuf, cache: SharedMeasurementCache) -> Self {
        let root_owner =
            solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(&journal_root);
        Self::production_with_owner(journal_root, cache, root_owner)
    }

    fn production_with_owner(
        journal_root: PathBuf,
        cache: SharedMeasurementCache,
        root_owner: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    ) -> Self {
        Self {
            journal_root,
            root_owner,
            cache,
            operations: operation::new_slot(),
            runner: Arc::new(SystemToolRunner),
            http: Arc::new(UreqHttpTransport),
            clock: Arc::new(ProductionClock),
            journal_maintenance: Arc::new(NativeJournalMaintenance),
            restore_recorder: Arc::new(NativeRestoreRecorder),
            executable: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("")),
            portal_base: "https://services.solstone.app".into(),
            version: env!("CARGO_PKG_VERSION"),
            handoff_poll_lease: Arc::new(AtomicBool::new(false)),
            verification_submitter: None,
            offload_dispatch_probe: None,
            read_only: false,
            restore_prepare: restore_prepare::new_shared(),
            init_hosted_choice: Default::default(),
            init_lock_cleared: Default::default(),
        }
    }

    pub fn lifetime(&self) -> BackupRouteLifetime {
        BackupRouteLifetime {
            operations: Arc::clone(&self.operations),
            restore_prepare: Arc::clone(&self.restore_prepare),
        }
    }
}

pub fn routes(journal_root: PathBuf) -> Router {
    routes_with_deps(BackupWebDeps::new(journal_root))
}

#[cfg(test)]
fn routes_with_cache(journal_root: PathBuf, cache: SharedMeasurementCache) -> Router {
    routes_with_deps(BackupWebDeps::production(journal_root, cache))
}

pub fn routes_with_deps(deps: BackupWebDeps) -> Router {
    let status = deps.clone();
    let offload = deps.clone();
    let config = deps.clone();
    let enable_offload = deps.clone();
    let disable_offload = deps.clone();
    let keys = deps.clone();
    let reveal = deps.clone();
    let confirm = deps.clone();
    let retention_deps = deps.clone();
    let backup_now_deps = deps.clone();
    let pause_deps = deps.clone();
    let resume_deps = deps.clone();
    let enable = deps.clone();
    let enable_hosted = deps.clone();
    let destination = deps.clone();
    let rotate = deps.clone();
    let teardown = deps.clone();
    let offload_restore = deps.clone();
    #[cfg(windows)]
    let cleanup_deps = deps.clone();
    #[cfg(windows)]
    let cleanup_operations = deps.operations.clone();
    let handoff = deps;
    let router = Router::new()
        .route("/app/backup/", get(assets::shell))
        .route("/app/backup/workspace", get(assets::workspace))
        .route("/app/backup/background", get(assets::background))
        .route("/app/backup/static/{name}", get(assets::static_asset))
        .route(
            "/app/backup/status",
            get(move || get_status(status.clone())),
        )
        .route(
            "/app/backup/offload/status",
            get(move || count_offload(offload.clone()))
                .layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route(
            "/app/backup/offload/config",
            post(move |body| offload_config(config.clone(), body)),
        )
        .route(
            "/app/backup/offload/enable",
            post(move || offload_enable(enable_offload.clone())),
        )
        .route(
            "/app/backup/offload/disable",
            post(move || offload_disable(disable_offload.clone())),
        )
        .route(
            "/app/backup/keys/generate",
            post(move || generate_keys(keys.clone())),
        )
        .route(
            "/app/backup/recovery-key/reveal",
            post(move || reveal_key(reveal.clone())),
        )
        .route(
            "/app/backup/confirm",
            post(move |body| confirm_key(confirm.clone(), body)),
        )
        .route(
            "/app/backup/retention",
            post(move |body| retention(retention_deps.clone(), body)),
        )
        .route(
            "/app/backup/backup-now",
            post(move || backup_now(backup_now_deps.clone())),
        )
        .route(
            "/app/backup/pause",
            post(move || pause::pause(pause_deps.clone())),
        )
        .route(
            "/app/backup/resume",
            post(move || pause::resume(resume_deps.clone())),
        )
        .route(
            "/app/backup/enable",
            post(move |body| enable_backup(enable.clone(), body)),
        )
        .route(
            "/app/backup/enable-hosted",
            post(move || enable_hosted_backup(enable_hosted.clone())),
        )
        .route(
            "/app/backup/destination",
            post(move |body| set_backup_destination(destination.clone(), body)),
        )
        .route(
            "/app/backup/recovery-key/rotate",
            post(move |body| rotate_key(rotate.clone(), body)),
        )
        .route(
            "/app/backup/teardown",
            post(move |body| teardown_route(teardown.clone(), body)),
        )
        .route(
            "/app/backup/offload/restore",
            post(move |body| offload_restore_route(offload_restore.clone(), body)),
        )
        .route(
            "/app/backup/handoff",
            post(move |body| handoff_route(handoff.clone(), body)),
        );
    #[cfg(windows)]
    let router = router.route(
        "/app/backup/api/cleanup/retry",
        post(move || cleanup::retry(cleanup_deps.clone())),
    );
    #[cfg(windows)]
    let router = router.layer(axum::middleware::from_fn(move |request, next| {
        cleanup::admit_mutation(cleanup_operations.clone(), request, next)
    }));
    router.layer(axum::middleware::from_fn(response::localize))
}

fn status_response(deps: &BackupWebDeps) -> axum::response::Response {
    restore_prepare::reconcile(&deps.restore_prepare, &deps.operations);
    if let Some(response) = archive_worker::restore::response(deps, None) {
        return response;
    }
    status::status(&deps.journal_root, &deps.operations)
        .map(response::success)
        .unwrap_or_else(internal_error)
}

fn offload_response(deps: &BackupWebDeps) -> axum::response::Response {
    offload_value(deps)
        .map(response::success)
        .unwrap_or_else(|()| internal_error(offload_enable::NO_STATE))
}

fn offload_value(deps: &BackupWebDeps) -> Result<Value, ()> {
    let root = deps.retained_root().map_err(|_| ())?;
    let _target_use =
        solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(Arc::clone(&root))
            .map_err(|_| ())?;
    let mut value = status::offload(root.canonical_path(), &deps.cache, &deps.operations)?;
    if !deps.read_only
        && let Some(counted) =
            last_counted::LastCounted::from_offload(&value, jiff::Timestamp::now().as_second())
    {
        counted.save(root.canonical_path());
    }
    let support = offload_support::check(deps, &root);
    value["enable_supported"] = Value::Bool(support.is_ok());
    value["prepare_supported"] =
        Value::Bool(support.is_ok() && deps.offload_dispatch_probe.is_some());
    if let Err(reason) = support {
        value["enable_unavailable_reason"] = json!(reason);
    }
    root.revalidate_canonical_binding().map_err(|_| ())?;
    Ok(value)
}

async fn get_status(deps: BackupWebDeps) -> axum::response::Response {
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::BackupStatus,
        move || status_response(&deps),
    )
    .await
}

async fn count_offload(deps: BackupWebDeps) -> axum::response::Response {
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::BackupOffloadStatus,
        move || offload_response(&deps),
    )
    .await
}

#[cfg(all(test, feature = "full-tests"))]
static GENERATE_KEYS_PAUSE_HOOK: std::sync::Mutex<
    Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>)>,
> = std::sync::Mutex::new(None);

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn arm_generate_keys_pause()
-> (std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    *GENERATE_KEYS_PAUSE_HOOK.lock().unwrap() = Some((entered_tx, release_rx));
    (entered_rx, release_tx)
}

#[cfg(all(test, feature = "full-tests"))]
fn pause_generate_keys() {
    let pair = {
        let mut guard = GENERATE_KEYS_PAUSE_HOOK.lock().unwrap();
        guard.take()
    };
    if let Some((entered_tx, release_rx)) = pair {
        let _ = entered_tx.send(());
        let _ = release_rx.recv();
    }
}

#[cfg(all(test, feature = "full-tests"))]
struct ConfirmKeyPause {
    journal: PathBuf,
    entered: std::sync::mpsc::Sender<()>,
    release: std::sync::mpsc::Receiver<()>,
}

#[cfg(all(test, feature = "full-tests"))]
static CONFIRM_KEY_PAUSE_HOOK: std::sync::Mutex<Option<ConfirmKeyPause>> =
    std::sync::Mutex::new(None);

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn arm_confirm_key_pause(
    journal: &std::path::Path,
) -> (std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    *CONFIRM_KEY_PAUSE_HOOK.lock().unwrap() = Some(ConfirmKeyPause {
        journal: journal.to_path_buf(),
        entered: entered_tx,
        release: release_rx,
    });
    (entered_rx, release_tx)
}

#[cfg(all(test, feature = "full-tests"))]
fn pause_confirm_key(journal: &std::path::Path) {
    let pair = {
        let mut guard = CONFIRM_KEY_PAUSE_HOOK.lock().unwrap();
        if guard.as_ref().is_some_and(|pause| pause.journal == journal) {
            guard.take()
        } else {
            None
        }
    };
    if let Some(pause) = pair {
        let _ = pause.entered.send(());
        let _ = pause.release.recv();
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

async fn generate_keys(deps: BackupWebDeps) -> axum::response::Response {
    let _guard = match admit_write(&deps.operations, AdmitWrite::DuringOperation) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    #[cfg(all(test, feature = "full-tests"))]
    pause_generate_keys();
    let generated_daily = match keys::generated_key() {
        Ok(key) => key,
        Err(_) => return internal_error("a new key wasn't made"),
    };
    let generated_recovery = match keys::generated_key() {
        Ok(key) => key,
        Err(_) => return internal_error("a new key wasn't made"),
    };
    let outcome = config::mutate(&deps.journal_root, |backup| {
        let daily = backup.get("daily_key").cloned().unwrap_or(Value::Null);
        let recovery = backup.get("recovery_key").cloned().unwrap_or(Value::Null);
        let mut changed = false;
        let daily = if daily.is_null() {
            changed = true;
            Value::String(generated_daily)
        } else {
            daily
        };
        let recovery = if recovery.is_null() {
            changed = true;
            Value::String(generated_recovery)
        } else {
            recovery
        };
        backup.insert("daily_key".to_owned(), daily);
        backup.insert("recovery_key".to_owned(), recovery.clone());
        changed |= solstone_core_backup::recovery_key_is_shown(backup, now());
        (changed, recovery.as_str().unwrap_or_default().to_owned())
    });
    match outcome.and_then(|recovery| keys::format(&recovery).map_err(|_| UNUSABLE_KEY.to_owned()))
    {
        Ok(display) => response::success(json!({"success":true,"recovery_key_display":display})),
        Err(error) => internal_error(error),
    }
}

const UNUSABLE_KEY: &str = "the saved recovery key isn't in a form the journal knows";
const WORK_ENDED: &str = "the work ended before it had an answer";

/// The journal's own part of a request that didn't work. `step` says which part,
/// for the owner and the log. Never a path, or what a file holds.
fn internal_error(step: impl Into<String>) -> axum::response::Response {
    let step = step.into();
    log::warn!("backup request failed: {step}");
    response::error_said(
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        response::Wording::Catalog(
            "journal.window.backup.response.backup.refusal.that.request.didn.t.finish",
        ),
        "internal_error",
        "",
        Some(step),
    )
}

async fn reveal_key(deps: BackupWebDeps) -> axum::response::Response {
    match config::saved(solstone_core_backup::journal_recovery_key(
        &deps.journal_root,
    )) {
        Ok(Some(recovery)) => match keys::format(&recovery) {
            Ok(display) => {
                // Someone who can't find their key gets it either way.
                if let Err(error) = config::saved(solstone_core_backup::note_recovery_key_shown(
                    &deps.journal_root,
                    now(),
                )) {
                    log::warn!("that the recovery key was shown wasn't kept: {error}");
                }
                response::success(json!({"success":true,"recovery_key_display":display}))
            }
            Err(_) => internal_error(UNUSABLE_KEY),
        },
        Ok(None) => response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet",
            ),
        ),
        Err(error) => internal_error(error),
    }
}

async fn confirm_key(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let _guard = match admit_write(&deps.operations, AdmitWrite::DuringOperation) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    let payload = match validation::object(&body, response::missing) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let entered = match validation::required_string(&payload, "recovery_key") {
        Ok(value) => value,
        Err(error) => return error,
    };
    let recovery = match config::saved(solstone_core_backup::journal_recovery_key(
        &deps.journal_root,
    )) {
        Ok(Some(key)) => key,
        Ok(None) => {
            return response::error(
                axum::http::StatusCode::BAD_REQUEST,
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
                ),
                "invalid_operation_for_state",
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet",
                ),
            );
        }
        Err(error) => return internal_error(error),
    };
    let parsed_entered = match keys::parse(&entered) {
        Ok(key) => key,
        Err(_) => {
            return response::error(
                axum::http::StatusCode::BAD_REQUEST,
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery",
                ),
                "recovery_key_mismatch",
                "",
            );
        }
    };
    if parsed_entered != recovery {
        return response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery",
            ),
            "recovery_key_mismatch",
            "",
        );
    }
    #[cfg(all(test, feature = "full-tests"))]
    pause_confirm_key(&deps.journal_root);

    let mut mismatch = false;
    if let Err(error) = config::mutate(&deps.journal_root, |backup| {
        if backup.get("recovery_key") != Some(&Value::String(parsed_entered.clone())) {
            mismatch = true;
            return (false, ());
        }
        let changed = backup.get("confirmed_recovery_key") != Some(&Value::Bool(true));
        backup.insert("confirmed_recovery_key".to_owned(), Value::Bool(true));
        let tested = solstone_core_backup::recovery_key_was_typed(backup, now());
        (changed || tested, ())
    }) {
        return internal_error(error);
    }
    if mismatch {
        return response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery",
            ),
            "recovery_key_mismatch",
            "",
        );
    }
    get_status(deps).await
}

async fn retention(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let _guard = match admit_write(&deps.operations, AdmitWrite::DuringOperation) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    let payload = match validation::object(&body, response::invalid_config) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let next = match validation::retention(&payload) {
        Ok(value) => value,
        Err(error) => return error,
    };
    if let Err(error) = config::mutate(&deps.journal_root, |backup| {
        let value = Value::Object(next);
        let changed = backup.get("retention") != Some(&value);
        backup.insert("retention".to_owned(), value);
        (changed, ())
    }) {
        return internal_error(error);
    }
    get_status(deps).await
}

async fn offload_config(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let payload = match validation::object(&body, response::invalid_config) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let (budget, floor) = match validation::offload(&payload) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let admitted = match offload_enable::admit_preferences(
        deps,
        offload_enable::PreferenceChange::Limits { budget, floor },
    ) {
        Ok(admitted) => admitted,
        Err(response) => return response,
    };
    tokio::task::spawn_blocking(admitted)
        .await
        .unwrap_or_else(|_| internal_error(WORK_ENDED))
}

async fn offload_enable(deps: BackupWebDeps) -> axum::response::Response {
    let admitted = match offload_enable::admit(deps) {
        Ok(admitted) => admitted,
        Err(response) => return response,
    };
    // The admitted owner retains its original-root use and write guard while
    // queued and through publication, even if the HTTP caller disconnects.
    tokio::task::spawn_blocking(admitted)
        .await
        .unwrap_or_else(|_| internal_error(WORK_ENDED))
}

async fn offload_disable(deps: BackupWebDeps) -> axum::response::Response {
    let admitted =
        match offload_enable::admit_preferences(deps, offload_enable::PreferenceChange::Disable) {
            Ok(admitted) => admitted,
            Err(response) => return response,
        };
    tokio::task::spawn_blocking(admitted)
        .await
        .unwrap_or_else(|_| internal_error(WORK_ENDED))
}

async fn backup_now(deps: BackupWebDeps) -> axum::response::Response {
    if config::backup(&deps.journal_root).is_ok_and(|backup| pause::paused(&backup)) {
        return pause::paused_response();
    }
    if !supervisor::request(&deps.journal_root, "backup:run") {
        return response::error_said(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.a.backup.can.t.start.because",
            ),
            "backup_unavailable",
            "",
            Some("the request to start a backup didn't reach the background service".into()),
        );
    }
    get_status(deps).await
}

fn enable_preconditions(root: &Path) -> Result<(), axum::response::Response> {
    let backup = config::backup(root).map_err(internal_error)?;
    let destination = backup.get("destination").and_then(Value::as_object);
    if destination
        .and_then(|value| value.get("repository"))
        .is_none()
    {
        return Err(response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.configure.a.destination.first",
            ),
        ));
    }
    if backup.get("confirmed_recovery_key") != Some(&Value::Bool(true)) {
        return Err(response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on",
            ),
            "backup_not_confirmed",
            "",
        ));
    }
    if !matches!(
        solstone_core_backup::journal_recovery_key(root),
        Ok(Some(_))
    ) {
        return Err(response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet",
            ),
        ));
    }
    Ok(())
}

fn hosted_preconditions(root: &Path) -> Result<(), axum::response::Response> {
    let backup = config::backup(root).map_err(internal_error)?;
    if backup.get("confirmed_recovery_key") != Some(&Value::Bool(true)) {
        return Err(response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on",
            ),
            "backup_not_confirmed",
            "",
        ));
    }
    if !matches!(
        solstone_core_backup::journal_recovery_key(root),
        Ok(Some(_))
    ) {
        return Err(response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet",
            ),
        ));
    }
    Ok(())
}

fn init_and_enable(
    left: &[String],
    runner: &dyn ToolRunner,
    destination: &Destination,
    daily_key: &str,
    recovery_key: &str,
    restic_path: solstone_core_backup_runtime::ResticInvocation<'_>,
) -> Result<(), Terminal> {
    solstone_core_backup_runtime::repo::init_for_journal(
        runner,
        destination,
        daily_key,
        recovery_key,
        restic_path,
        left,
    )
    .map_err(|error| {
        let refusal = OwnSetupRefusal::from(error);
        match refusal.reason_code() {
            // Its sentence asks for another place, and this one isn't the owner's to choose.
            "setup_cut_short" => stopped("an earlier setup of this storage was cut short"),
            reason => Terminal {
                error_text: refusal.error_text().map(str::to_owned),
                ..Terminal::error(reason)
            },
        }
    })
}

/// A step of this journal's own that failed, for the owner to open.
fn stopped(said: impl Into<String>) -> Terminal {
    Terminal {
        error_text: Some(said.into()),
        ..Terminal::error("failed")
    }
}

fn resolve_tools(deps: &BackupWebDeps) -> Result<ResolvedTools, ClosedToolError> {
    resolve_operational_tools(
        deps.runner.as_ref(),
        &deps.journal_root,
        false,
        &deps.executable,
    )
}

fn lifetime_runner<'a>(deps: &'a BackupWebDeps) -> LifetimeRunner<'a> {
    let guard = deps
        .operations
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let cancellation = guard
        .current
        .as_ref()
        .filter(|current| {
            current.worker_active && recovery_owner::owns_recovery(&current.view.kind)
        })
        .and_then(|current| current.archive_cancellation.clone())
        .unwrap_or_else(|| guard.cancellation.clone());
    LifetimeRunner::new(deps.runner.as_ref(), cancellation)
}

fn services<'a>(
    deps: &'a BackupWebDeps,
    runner: &'a dyn ToolRunner,
    tools: &'a solstone_core_backup_runtime::ResolvedTools,
) -> BackupServices<'a> {
    BackupServices {
        restic: Some(tools.restic.invocation()),
        rclone_path: tools.rclone_path.as_deref(),
        ..without_tools(deps, runner)
    }
}

fn without_tools<'a>(deps: &'a BackupWebDeps, runner: &'a dyn ToolRunner) -> BackupServices<'a> {
    BackupServices {
        runner,
        http: deps.http.as_ref(),
        clock: deps.clock.as_ref(),
        restic: None,
        rclone_path: None,
        version: deps.version,
        journal_maintenance: deps.journal_maintenance.as_ref(),
    }
}

fn spawn_backup_worker<F>(deps: BackupWebDeps, generation: u64, work: F)
where
    F: FnOnce(BackupWebDeps) -> Terminal + Send + 'static,
{
    #[cfg(windows)]
    cleanup::spawn_worker(deps, generation, work);
    #[cfg(not(windows))]
    let _ = operation::spawn_worker(deps.operations.clone(), generation, move || work(deps));
}

fn map_restore(result: RestoreOutcome) -> Terminal {
    match result.status.as_str() {
        "ok" => Terminal::restore("done", None, result.recording_failure, None),
        "degraded" => Terminal::restore(
            "degraded",
            result.reason_code,
            result.recording_failure,
            result.error_text,
        ),
        _ => Terminal::restore(
            "error",
            result.reason_code,
            result.recording_failure,
            result.error_text,
        ),
    }
}

#[test]
fn enabling_after_clear_does_not_change_keys_before_admission() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    solstone_core_backup::generate_and_store_keys(path).unwrap();
    solstone_core_backup::set_recovery_key_confirmed(path, true).unwrap();
    solstone_core_backup::clear_backup_config(path).unwrap();
    let config = path.join("config/journal.json");
    let before = std::fs::read(&config).unwrap();
    assert!(hosted_preconditions(path).is_ok());
    assert_eq!(std::fs::read(config).unwrap(), before);
}

/// The owner's yes to going on from a backup already in their storage. It names
/// the repository they were asked about: an error means that isn't this one, so
/// nothing may be done with either.
fn uses_existing_backup(said: &Map<String, Value>, repository: &str) -> Result<bool, ()> {
    match said.get("use_existing_backup").and_then(Value::as_str) {
        Some(asked) if asked.trim() == repository => Ok(true),
        Some(_) => Err(()),
        None => Ok(false),
    }
}

fn destination_changed() -> axum::response::Response {
    response::error(
        axum::http::StatusCode::CONFLICT,
        response::Wording::Catalog(
            "journal.window.backup.response.backup.refusal.your.destination.changed.since",
        ),
        "destination_changed",
        "",
    )
}

async fn enable_backup(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let said: Map<String, Value> = serde_json::from_slice(&body).unwrap_or_default();
    if let Err(error) = enable_preconditions(&deps.journal_root) {
        return error;
    }
    if let Ok(Some(destination)) = get_destination(&deps.journal_root)
        && uses_existing_backup(&said, &destination.repository).is_err()
    {
        return destination_changed();
    }
    let started = match operation::begin(&deps.operations, "enable", None, None, None) {
        Ok(started) => started,
        Err(error) => return error,
    };
    let generation = started.generation;
    spawn_backup_worker(deps.clone(), generation, move |worker| {
        let tools = match resolve_tools(&worker) {
            Ok(tools) => tools,
            Err(error) => return Terminal::tool_error(error),
        };
        let destination = match get_destination(&worker.journal_root) {
            Ok(Some(destination)) => destination,
            _ => return Terminal::error("invalid_operation_for_state"),
        };
        let Ok(use_existing) = uses_existing_backup(&said, &destination.repository) else {
            return Terminal::error("destination_changed");
        };
        let keys = match config::saved(
            solstone_core_backup::prepare_daily_key(&worker.journal_root)
                .and_then(|()| get_keys(&worker.journal_root)),
        ) {
            Ok(Some(keys)) => keys,
            Ok(None) => return Terminal::error("invalid_operation_for_state"),
            Err(said) => return stopped(said),
        };
        let runner = lifetime_runner(&worker);
        if let Err(refusal) = init_own_repository(
            &worker.journal_root,
            &runner,
            &destination,
            &keys.daily_key,
            &keys.recovery_key,
            tools.restic.invocation(),
            use_existing,
        ) {
            let reason = refusal.reason_code();
            return Terminal {
                // Which storage the question is about.
                detail: (reason == "existing_backup").then(|| destination.repository.clone()),
                error_text: refusal.error_text().map(str::to_owned),
                ..Terminal::error(reason)
            };
        }
        if let Err(said) = config::saved(set_enabled(&worker.journal_root, true)) {
            return stopped(said);
        }
        Terminal::done()
    });
    status_response(&deps)
}

fn mint_portal(deps: &BackupWebDeps) -> Result<(String, String, String), axum::response::Response> {
    let committed = solstone_core_sol_link::committed::load_committed_identity(&deps.journal_root)
        .map_err(|_| internal_error("your journal's identity wasn't read"))?;
    let nonce = solstone_core_handoff_nonce::mint_nonce()
        .map_err(|_| internal_error("a one-time code wasn't made"))?;
    let wall_unix_seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .map_err(|_| internal_error("this computer's clock isn't set"))?;
    let assertion = solstone_core_sol_link::home_reach::sign_service_enable_assertion(
        &committed,
        "spb",
        &nonce,
        wall_unix_seconds,
    )
    .map_err(|_| internal_error("the request to the services portal wasn't signed"))?;
    let instance = committed.instance_id().to_owned();
    let url = operation::portal_url(
        &deps.portal_base,
        &nonce,
        &instance,
        &assertion.compact,
        &assertion.ca_pubkey_pem,
    );
    Ok((nonce, instance, url))
}

pub(crate) fn mint_restore_portal(
    deps: &BackupWebDeps,
) -> Result<(String, String), axum::response::Response> {
    let nonce = solstone_core_handoff_nonce::mint_nonce()
        .map_err(|_| internal_error("a one-time code wasn't made"))?;
    let url = operation::restore_portal_url(&deps.portal_base, &nonce);
    Ok((nonce, url))
}

async fn enable_hosted_backup(deps: BackupWebDeps) -> axum::response::Response {
    if let Err(error) = hosted_preconditions(&deps.journal_root) {
        return error;
    }
    let (nonce, _instance, url) = match mint_portal(&deps) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let started = match operation::begin(
        &deps.operations,
        "enable_hosted",
        Some(url),
        Some(nonce.clone()),
        None,
    ) {
        Ok(started) => started,
        Err(error) => return error,
    };
    handoff_poll::spawn(deps.clone(), nonce, started.generation);
    status_response(&deps)
}

fn destination_from_payload(payload: &Map<String, Value>) -> Destination {
    let repository = payload
        .get("repository")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let backend = payload
        .get("backend")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let source = payload
        .get("credentials")
        .and_then(Value::as_object)
        .unwrap_or(payload);
    let required = if backend == "s3" {
        ["access_key_id", "secret_access_key"].as_slice()
    } else {
        ["account_id", "account_key"].as_slice()
    };
    // An optional S3 signing region is kept for clients that cannot discover it.
    let optional = if backend == "s3" {
        ["region"].as_slice()
    } else {
        [].as_slice()
    };
    let credentials = required
        .iter()
        .chain(optional)
        .filter_map(|key| {
            source
                .get(*key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| ((*key).to_owned(), Value::String(value.to_owned())))
        })
        .collect();
    Destination {
        repository,
        backend,
        credentials,
    }
}

/// Checking a destination can take restic a minute or more, so it runs off the
/// web threads. It keeps its admission until it ends, so a second save meanwhile
/// is refused as busy, and every page goes on answering.
async fn set_backup_destination(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let payload = match validation::object(&body, response::missing) {
        Ok(value) => value,
        Err(error) => return error,
    };
    tokio::task::spawn_blocking(move || save_destination(deps, payload))
        .await
        .unwrap_or_else(|_| internal_error(WORK_ENDED))
}

fn save_destination(deps: BackupWebDeps, payload: Map<String, Value>) -> axum::response::Response {
    // With own-storage backup on, this is an edit: checked before it saves.
    if let Ok(backup) = config::backup(&deps.journal_root)
        && solstone_core_backup::destination_in_use(&backup)
    {
        return edit_backup_destination(&deps, payload, &backup);
    }
    if let Err(error) = validation::destination(&payload) {
        return error;
    }
    let _guard = match admit_write(&deps.operations, AdmitWrite::IdleOnly) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    let destination = destination_from_payload(&payload);
    if !solstone_core_backup::repository_names_backend(&destination) {
        return response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t",
            ),
            "repository_unsupported",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend",
            ),
        );
    }
    // The keys of a journal that is turning backup on again: turning it off
    // keeps the recovery key and forgets the daily one.
    let backup = match config::backup(&deps.journal_root) {
        Ok(backup) => backup,
        Err(error) => return internal_error(error),
    };
    let keys = OwnKeys {
        daily: backup.get("daily_key").and_then(Value::as_str),
        recovery: backup.get("recovery_key").and_then(Value::as_str),
    };
    let save = || match config::saved(solstone_core_backup::set_first_destination(
        &deps.journal_root,
        &destination,
    )) {
        Ok(true) => Ok(()),
        // Turned on from the terminal while this was being checked.
        Ok(false) => Err(destination_changed()),
        Err(error) => Err(internal_error(error)),
    };
    // With no restic to ask, nothing was learned against it, so it is saved.
    let unchecked = |reason: &str, detail: Option<&str>, guidance: &str| {
        if let Err(error) = save() {
            return error;
        }
        destination_status_response(
            &deps,
            json!({
                "saved": true, "reachable": false, "repo_exists": false,
                "reason_code": reason, "message": guidance,
                "detail": detail, "guidance": guidance,
            }),
        )
    };
    let tools = match resolve_tools(&deps) {
        Ok(tools) => tools,
        Err(error) => {
            return unchecked(&error.to_string(), Some(error.detail()), error.guidance());
        }
    };
    let runner = lifetime_runner(&deps);
    let Ok(found) = own_repository(&runner, &destination, keys, tools.restic.invocation()) else {
        return unchecked(
            "restic_unavailable",
            None,
            "journal.window.backup.response.destination.result.message.saved.without.being.checked",
        );
    };
    let status = found.status();
    let saved = destination_usable(status.reason_code);
    if saved && let Err(error) = save() {
        return error;
    }
    destination_status_response(
        &deps,
        json!({
            "saved": saved, "reachable": status.reachable, "repo_exists": status.repo_exists,
            "reason_code": status.reason_code, "message": status.message_id,
            "error_text": status.error_text,
        }),
    )
}

/// Change an own-storage destination while backup stays on. Empty credentials
/// with the same backend keep the current ones, so fixing a repository needs no
/// secrets typed again. Nothing is saved unless the new destination is usable.
fn edit_backup_destination(
    deps: &BackupWebDeps,
    mut payload: Map<String, Value>,
    backup: &Map<String, Value>,
) -> axum::response::Response {
    if backup.get("mode").and_then(Value::as_str) != Some("byo") {
        return response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to",
            ),
        );
    }
    if let Some(current) = solstone_core_backup::destination_from_config(backup)
        && payload
            .get("backend")
            .and_then(Value::as_str)
            .map(str::trim)
            == Some(current.backend.as_str())
        && credentials_blank(&payload)
    {
        payload.remove("credentials");
        for (key, value) in current.credentials {
            payload.insert(key, value);
        }
    }
    if let Err(error) = validation::destination(&payload) {
        return error;
    }
    let _guard = match admit_write(&deps.operations, AdmitWrite::IdleOnly) {
        Ok(guard) => guard,
        Err(response) => return response,
    };
    let destination = destination_from_payload(&payload);
    if !solstone_core_backup::repository_names_backend(&destination) {
        return response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t",
            ),
            "repository_unsupported",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend",
            ),
        );
    }
    let Ok(existing_backup) = uses_existing_backup(&payload, &destination.repository) else {
        return destination_changed();
    };
    let tools = match resolve_tools(deps) {
        Ok(tools) => tools,
        Err(error) => {
            return response::error_with_guidance(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                &error.to_string(),
                "restic_unavailable",
                error.detail(),
                Some(error.guidance()),
            );
        }
    };
    let confirmed = EditConfirmations {
        new_repository: payload.get("confirm_new_repository") == Some(&Value::Bool(true)),
        existing_backup,
    };
    let runner = lifetime_runner(deps);
    match solstone_core_backup_runtime::edit_destination(
        &runner,
        &deps.journal_root,
        &destination,
        tools.restic.invocation(),
        confirmed,
    ) {
        Ok((change, status)) => destination_status_response(
            deps,
            json!({
                "saved": true, "reachable": status.reachable, "repo_exists": status.repo_exists,
                "reason_code": status.reason_code, "message": status.message_id,
                "change": change.as_str(),
            }),
        ),
        Err(DestinationEditRefusal::NeedsConfirmation) => response::error(
            axum::http::StatusCode::CONFLICT,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm",
            ),
            "confirm_new_repository",
            "",
        ),
        Err(DestinationEditRefusal::Unusable(status)) => response::error_said(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(status.message_id),
            status.reason_code,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.nothing.was.saved",
            ),
            status.error_text,
        ),
        Err(DestinationEditRefusal::SetupFailed { reason, error_text }) => response::error_said(
            axum::http::StatusCode::BAD_GATEWAY,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set",
            ),
            reason,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.nothing.was.saved",
            ),
            error_text,
        ),
        Err(DestinationEditRefusal::Unchanged) => response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.s.already.your.destination",
            ),
            "destination_unchanged",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.nothing.was.saved",
            ),
        ),
        Err(DestinationEditRefusal::NotEditable) => response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on",
            ),
        ),
        Err(DestinationEditRefusal::Config(error)) => {
            internal_error(config::saved::<()>(Err(error)).unwrap_err())
        }
    }
}

fn credentials_blank(payload: &Map<String, Value>) -> bool {
    let source = payload
        .get("credentials")
        .and_then(Value::as_object)
        .unwrap_or(payload);
    [
        "access_key_id",
        "secret_access_key",
        "account_id",
        "account_key",
    ]
    .iter()
    .all(|key| {
        source
            .get(*key)
            .and_then(Value::as_str)
            .is_none_or(|value| value.trim().is_empty())
    })
}

/// The journal's backup status with what a check found of a destination.
fn destination_status_response(deps: &BackupWebDeps, checked: Value) -> axum::response::Response {
    match status::status(&deps.journal_root, &deps.operations) {
        Ok(mut value) => {
            value["destination_status"] = checked;
            response::success(value)
        }
        Err(error) => internal_error(error),
    }
}

async fn rotate_key(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Answer {
        leave_behind: String,
    }
    let answer = if body.is_empty() {
        None
    } else {
        match serde_json::from_slice::<Value>(&body) {
            Ok(Value::Object(fields)) if fields.is_empty() => None,
            Ok(Value::Object(_)) => match serde_json::from_slice::<Answer>(&body) {
                Ok(answer) => Some(answer.leave_behind),
                Err(_) => return invalid_operation_response(),
            },
            _ => return invalid_operation_response(),
        }
    };
    let started = match operation::begin(&deps.operations, "rotate", None, None, None) {
        Ok(started) => started,
        Err(error) => return error,
    };
    spawn_backup_worker(deps.clone(), started.generation, move |worker| {
        let tools = resolve_tools(&worker);
        let runner = lifetime_runner(&worker);
        // Without a backup, there's nothing that needs them.
        let services = match &tools {
            Ok(tools) => services(&worker, &runner, tools),
            Err(_) => without_tools(&worker, &runner),
        };
        let result = solstone_core_backup_runtime::rotation::rotate_with_answer(
            &worker.journal_root,
            &services,
            answer.as_deref(),
        );
        if let Err(error) = tools
            && result.reason_code.as_deref() == Some("restic_unavailable")
        {
            return Terminal::tool_error(error);
        }
        match result.status.as_str() {
            "ok" => Terminal::done(),
            "skipped" => Terminal::error("invalid_operation_for_state"),
            _ => Terminal {
                detail: result.keys.map(|keys| keys.as_str().to_owned()),
                error_text: result.error_text,
                ..Terminal::error(result.reason_code.unwrap_or_else(|| "failed".into()))
            },
        }
    });
    status_response(&deps)
}

/// `answer` in the body is the code of the question the owner said yes to.
async fn teardown_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let answer = if body.is_empty() {
        None
    } else {
        match validation::object(&body, response::missing) {
            Ok(payload) => optional_text(&payload, "answer").map(str::to_owned),
            Err(error) => return error,
        }
    };
    match archive_worker::teardown::spawn(&deps, answer) {
        Ok(_) => {}
        Err(error) => return error,
    }
    status_response(&deps)
}

fn restore_pending_response(deps: &BackupWebDeps) -> Option<axum::response::Response> {
    if solstone_core_backup_runtime::restore_sweep::setup_finished(&deps.journal_root) {
        return Some(response::error(
            axum::http::StatusCode::CONFLICT,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.restore.couldn.t.start",
            ),
            solstone_core_backup_runtime::restore::RESTORE_REASON_JOURNAL_ALREADY_SET_UP,
            "",
        ));
    }
    solstone_core_backup_runtime::restore::restore_pending_rotation_refusal(&deps.journal_root).map(
        |reason| {
            response::error(
                axum::http::StatusCode::CONFLICT,
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.restore.couldn.t.start",
                ),
                reason,
                "",
            )
        },
    )
}

/// Why a recorded restore didn't go through: its reason code, and for the owner
/// to open, what the backup tool said and what it says to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreRefusal {
    pub reason: String,
    pub error_text: Option<String>,
    pub guidance: Option<String>,
}

impl From<String> for RestoreRefusal {
    fn from(reason: String) -> Self {
        Self {
            reason,
            error_text: None,
            guidance: None,
        }
    }
}

impl From<&str> for RestoreRefusal {
    fn from(reason: &str) -> Self {
        reason.to_owned().into()
    }
}

impl From<&RestoreRefusal> for Terminal {
    fn from(refusal: &RestoreRefusal) -> Self {
        Self {
            error_text: refusal.error_text.clone(),
            guidance: refusal.guidance.clone(),
            ..Self::error(refusal.reason.clone())
        }
    }
}

/// Keep why a restore stopped before it had an operation of its own, for a page
/// loaded since. Nothing is kept over an operation that is still going.
pub(crate) fn kept(deps: &BackupWebDeps, refusal: RestoreRefusal) -> RestoreRefusal {
    if let Ok(frame) = recovery_owner::RecoveryFrame::begin(&deps.operations) {
        frame.finish(Terminal::from(&refusal));
    }
    refusal
}

impl From<solstone_core_backup_runtime::ClosedToolError> for RestoreRefusal {
    fn from(error: solstone_core_backup_runtime::ClosedToolError) -> Self {
        Self {
            reason: error.to_string(),
            error_text: Some(error.detail().to_owned()),
            guidance: Some(error.guidance().to_owned()),
        }
    }
}

impl From<solstone_core_backup_runtime::restore::RestoreStop> for RestoreRefusal {
    fn from(stop: solstone_core_backup_runtime::restore::RestoreStop) -> Self {
        Self {
            error_text: stop.error_text,
            ..stop.reason.into()
        }
    }
}

impl From<solstone_core_backup_runtime::HostedCredsUnavailable> for RestoreRefusal {
    fn from(error: solstone_core_backup_runtime::HostedCredsUnavailable) -> Self {
        Self {
            reason: error.reason_code().to_owned(),
            error_text: error.error_text,
            guidance: None,
        }
    }
}

/// Continue the recorded restore through the retained caller lifetime.
pub fn recover_recorded_journal_with(
    deps: &BackupWebDeps,
    body: &[u8],
    drain: &mut dyn FnMut() -> Result<Box<dyn PausedRestore>, String>,
) -> Result<(), RestoreRefusal> {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, read_whole_journal_restore,
    };
    let record = match read_whole_journal_restore(&deps.journal_root) {
        WholeJournalRestoreReadiness::Pending(record) => *record,
        _ => return Err("whole-journal restore record is unavailable".into()),
    };
    let payload = serde_json::from_slice::<Map<String, Value>>(body)
        .map_err(|_| "malformed json request".to_owned())?;
    let recovery_key = required_text(&payload, "recovery_key")?;
    if let Some(snapshot_id) = optional_text(&payload, "snapshot_id")
        && snapshot_id != record.snapshot_id
    {
        return Err("restore_source_mismatch".into());
    }
    if let Some(subtree) = optional_text(&payload, "subtree")
        && subtree != record.subtree
    {
        return Err("restore_source_mismatch".into());
    }
    let root = deps
        .retained_root()
        .map_err(|_| "destination_admission_failed")?;
    let pending = if matches!(
        &record.source,
        solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Hosted { .. }
    ) {
        hosted_transfer::pending(root.clone())?
    } else {
        None
    };
    let selection = MobileSelection {
        snapshot_id: record.snapshot_id.clone(),
        subtree: record.subtree.clone(),
    };
    if let Some(held) = pending {
        use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource;
        let grant = &held.binding;
        let expected = WholeJournalRestoreSource::Hosted {
            account_id: grant.account_id.clone(),
            instance_id: grant.instance_id.clone(),
            prefix: grant.prefix.clone(),
            bucket: grant.bucket.clone(),
        };
        if expected != record.source
            || held.selection != selection
            || !grant.is_restore_grant()
            || validation::require_portal_origin(&grant.broker_endpoint, &deps.portal_base).is_err()
            || payload_supplies_destination(&payload)
        {
            return Err("restore_source_mismatch".into());
        }
        let credentials =
            fetch_hosted_credentials(deps.http.as_ref(), grant, "restore", deps.version)
                .map_err(|error| kept(deps, error.into()))?;
        return run_recorded(
            deps,
            operated_destination(grant, &credentials),
            recovery_key.to_owned(),
            MobileRestoreIdentity::Hosted {
                account_id: grant.account_id.clone(),
                instance_id: grant.instance_id.clone(),
                bucket: grant.bucket.clone(),
                prefix: grant.prefix.clone(),
            },
            selection,
            Some(grant),
            drain,
            |terminal, root| first_restore::finish_hosted_mode(deps, root, terminal),
        );
    }
    let (identity, destination) = retry_destination(deps, &record, &payload)?;
    run_recorded(
        deps,
        destination,
        recovery_key.to_owned(),
        identity,
        selection,
        None,
        drain,
        |terminal, _| terminal,
    )
}

/// One restore on the recorded path, in its own operation frame. `after` runs
/// on a restore that reached the journal and resumed it, before the frame closes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_recorded(
    deps: &BackupWebDeps,
    destination: Destination,
    recovery_key: String,
    identity: MobileRestoreIdentity,
    selection: MobileSelection,
    grant: Option<&HostedBinding>,
    drain: &mut dyn FnMut() -> Result<Box<dyn PausedRestore>, String>,
    after: impl FnOnce(Terminal, Arc<solstone_core_journal_io::JournalRoot>) -> Terminal,
) -> Result<(), RestoreRefusal> {
    let frame = recovery_owner::RecoveryFrame::begin(&deps.operations)?;
    let tools = match resolve_tools(deps) {
        Ok(tools) => tools,
        Err(error) => {
            let refusal = RestoreRefusal::from(error);
            frame.finish(Terminal::from(&refusal));
            return Err(refusal);
        }
    };
    let runner = LifetimeRunner::new(deps.runner.as_ref(), frame.cancellation());
    let mut paused = None;
    let root = deps.retained_root().map_err(|error| error.to_string())?;
    let recorded_selection = selection.clone();
    let mut pause = || {
        if paused.is_some() {
            return Err("restore attempt has already drained".into());
        }
        paused = Some(drain()?);
        Ok(())
    };
    let services = services(deps, &runner, &tools);
    let search_cleared_lock = deps.init_lock_cleared.swap(false, Ordering::AcqRel);
    let outcome = match grant {
        Some(grant) => solstone_core_backup_runtime::restore::restore_hosted_with_confirmation(
            Arc::clone(&root),
            &services,
            deps.restore_recorder.as_ref(),
            destination,
            &recovery_key,
            identity,
            Some(selection),
            &mut pause,
            &|newer| hosted_transfer::remember(&root, grant, &recorded_selection, newer),
            &|_| hosted_transfer::confirm(deps, &root, grant, &services, &recovery_key),
        ),
        None => restore_mobile_journal(
            Arc::clone(&root),
            &services,
            deps.restore_recorder.as_ref(),
            destination,
            &recovery_key,
            identity,
            selection,
            search_cleared_lock,
            &mut pause,
        ),
    };
    let mut result = match outcome.status.as_str() {
        "ok" | "degraded" => Ok(()),
        _ => Err(RestoreRefusal {
            reason: outcome
                .reason_code
                .clone()
                .unwrap_or_else(|| "restore_failed".into()),
            error_text: outcome.error_text.clone(),
            guidance: None,
        }),
    };
    let resume_unchanged = outcome.resume_unchanged;
    let mut terminal = map_restore(outcome);
    if resume_unchanged {
        let cancelled = || {
            runner
                .cancellation()
                .is_some_and(|stop| stop.is_cancelled())
        };
        if cancelled()
            || paused
                .take()
                .is_none_or(|attempt| attempt.resume(&cancelled).is_err())
        {
            result = Err("destination_admission_failed".into());
            terminal = Terminal::error("destination_admission_failed");
        }
    } else if result.is_ok() {
        result = if runner
            .cancellation()
            .is_some_and(|stop| stop.is_cancelled())
        {
            Err("restore_failed".into())
        } else {
            match paused.take() {
                Some(attempt) => attempt
                    .resume(&|| {
                        runner
                            .cancellation()
                            .is_some_and(|stop| stop.is_cancelled())
                    })
                    .map_err(RestoreRefusal::from),
                None => Err("restore couldn't confirm your journal was paused".into()),
            }
        };
        // `after` writes through ordinary admission, which the paused
        // attempt's hold refuses, so it runs once the journal has resumed.
        terminal = match result {
            Ok(()) => after(terminal, root.clone()),
            Err(_) => Terminal::error("destination_admission_failed"),
        };
    }
    if result.is_ok() && terminal.phase == "error" {
        result = Err(RestoreRefusal {
            reason: terminal
                .reason_code
                .clone()
                .unwrap_or_else(|| "restore_failed".into()),
            error_text: terminal.error_text.clone(),
            guidance: None,
        });
    }
    if grant.is_some()
        && result.is_ok()
        && let Err(reason) = hosted_transfer::forget(&root)
    {
        result = Err(reason.clone().into());
        terminal = Terminal::error(reason);
    }
    drop(paused);
    frame.finish(terminal);
    result
}

/// Cancel the active initial or retry generation and wait for its actual frame.
pub fn stop_recorded_journal(
    deps: &BackupWebDeps,
    executor: &tokio::runtime::Handle,
) -> Result<(), String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let control = operation::admit_write(&deps.operations, operation::AdmitWrite::RecoveryControl)
        .map_err(|_| "restore controls are unavailable".to_owned())?;
    recovery_owner::stop(&deps.operations)?;
    match deps.lifetime().drain_recovery(executor, deadline, &control) {
        BackupRouteDrain::Drained => Ok(()),
        BackupRouteDrain::Pending => Err("restore is still stopping".into()),
        BackupRouteDrain::Failure => Err("couldn't confirm that restore stopped".into()),
    }
}

pub fn recorded_journal_recovery_active(
    deps: &BackupWebDeps,
    executor: &tokio::runtime::Handle,
) -> Result<bool, String> {
    let control = operation::admit_write(&deps.operations, operation::AdmitWrite::RecoveryControl)
        .map_err(|_| "restore controls are unavailable".to_owned())?;
    if recovery_owner::active(&deps.operations)? {
        return Ok(true);
    }
    let recovery = deps
        .operations
        .lock()
        .map_err(|_| "restore controls are unavailable")?
        .current
        .as_ref()
        .is_some_and(|current| recovery_owner::owns_recovery(&current.view.kind));
    if !recovery {
        return Ok(false);
    }
    match deps
        .lifetime()
        .drain_recovery(executor, std::time::Instant::now(), &control)
    {
        BackupRouteDrain::Drained => Ok(false),
        BackupRouteDrain::Pending => Ok(true),
        BackupRouteDrain::Failure => Err("couldn't confirm that restore stopped".into()),
    }
}

fn optional_text<'a>(payload: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn required_text<'a>(payload: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    optional_text(payload, key).ok_or_else(|| format!("{key} required"))
}

fn payload_supplies_destination(payload: &Map<String, Value>) -> bool {
    optional_text(payload, "repository").is_some() || optional_text(payload, "backend").is_some()
}

fn retry_destination(
    deps: &BackupWebDeps,
    record: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestore,
    payload: &Map<String, Value>,
) -> Result<(MobileRestoreIdentity, Destination), RestoreRefusal> {
    use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource;
    let journal = &deps.journal_root;
    let mismatch = || Err("restore_source_mismatch".into());
    match &record.source {
        WholeJournalRestoreSource::Hosted {
            account_id,
            instance_id,
            bucket,
            prefix,
        } => {
            if let Some(kind) = optional_text(payload, "kind")
                && kind != "hosted"
            {
                return mismatch();
            }
            for (key, expected) in [
                ("account_id", account_id.as_str()),
                ("instance_id", instance_id.as_str()),
                ("bucket", bucket.as_str()),
                ("prefix", prefix.as_str()),
            ] {
                if let Some(value) = optional_text(payload, key)
                    && value != expected
                {
                    return mismatch();
                }
            }
            if payload_supplies_destination(payload) {
                return mismatch();
            }
            let identity = MobileRestoreIdentity::Hosted {
                account_id: account_id.clone(),
                instance_id: instance_id.clone(),
                bucket: bucket.clone(),
                prefix: prefix.clone(),
            };
            let binding = load_hosted_binding(journal);
            if let Some(binding) = binding.as_ref()
                && (binding.account_id != *account_id
                    || binding.instance_id != *instance_id
                    || binding.bucket != *bucket
                    || binding.prefix != *prefix)
            {
                return mismatch();
            }
            if let Some(endpoint) = optional_text(payload, "broker_endpoint") {
                let Some(binding) = binding else {
                    return mismatch();
                };
                if validation::require_portal_origin(endpoint, &deps.portal_base).is_err()
                    || validation::require_portal_origin(
                        &binding.broker_endpoint,
                        &deps.portal_base,
                    )
                    .is_err()
                {
                    return mismatch();
                }
                return hosted_destination_from_binding(deps, identity, &binding);
            }
            match get_destination(journal) {
                Ok(Some(destination)) => Ok((identity, destination)),
                Ok(None) => mismatch(),
                Err(_) => Err("config_unreadable".into()),
            }
        }
        WholeJournalRestoreSource::Byo {
            repository,
            backend,
        } => {
            if let Some(kind) = optional_text(payload, "kind")
                && kind != "byo"
            {
                return mismatch();
            }
            let identity = MobileRestoreIdentity::Byo;
            if payload_supplies_destination(payload) {
                let destination = destination_from_payload(payload);
                if destination.repository != *repository || destination.backend != *backend {
                    return mismatch();
                }
                validation::destination(payload)
                    .map_err(|_| "invalid_restore_credentials".to_owned())?;
                return Ok((identity, destination));
            }
            // What a restore during setup copied in are the keys the backup
            // held, not the ones the owner entered here.
            if solstone_core_backup_runtime::restore_sweep::is_init_restore(journal) {
                return Err("restore_storage_needed".into());
            }
            match get_destination(journal) {
                Ok(Some(destination))
                    if destination.repository == *repository && destination.backend == *backend =>
                {
                    Ok((identity, destination))
                }
                Ok(_) => Err("restore_storage_needed".into()),
                Err(_) => Err("config_unreadable".into()),
            }
        }
    }
}

fn hosted_destination_from_binding(
    deps: &BackupWebDeps,
    identity: MobileRestoreIdentity,
    binding: &HostedBinding,
) -> Result<(MobileRestoreIdentity, Destination), RestoreRefusal> {
    let credentials =
        fetch_hosted_credentials(deps.http.as_ref(), binding, "maintenance", deps.version)
            .map_err(|error| kept(deps, error.into()))?;
    Ok((identity, operated_destination(binding, &credentials)))
}

async fn restore_hosted_prepare_route(deps: BackupWebDeps) -> axum::response::Response {
    // The linked iOS reader still writes a restic lock while listing a repository.
    if cfg!(target_os = "ios") {
        return response::error(
            axum::http::StatusCode::NOT_IMPLEMENTED,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "read_only_restore_unavailable",
            "",
        );
    }
    if hosted_transfer::recorded_source(&deps.journal_root).is_none()
        && let Some(refusal) = restore_pending_response(&deps)
    {
        return refusal;
    }
    if load_hosted_binding(&deps.journal_root).is_some()
        && hosted_transfer::recorded_source(&deps.journal_root).is_none()
    {
        return response::error(
            axum::http::StatusCode::CONFLICT,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted",
            ),
            "restore_hosted_prepare_unbound_only",
            "",
        );
    }
    match restore_prepare::prepare(&deps.restore_prepare, &deps.operations) {
        Ok(prepared) => response::success(json!({
            "capability": prepared.capability,
            "expires_in_seconds": restore_prepare::RESTORE_PREPARE_CONSENT_WINDOW.as_secs(),
        })),
        Err(error) => error,
    }
}

async fn restore_hosted_key_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    if hosted_transfer::recorded_source(&deps.journal_root).is_none()
        && let Some(refusal) = restore_pending_response(&deps)
    {
        return refusal;
    }
    let payload = match validation::object(&body, response::missing) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let capability = match validation::required_string(&payload, "capability") {
        Ok(value) => value,
        Err(error) => return error,
    };
    let recovery_key = match validation::required_string(&payload, "recovery_key") {
        Ok(value) => value,
        Err(error) => return error,
    };
    match restore_prepare::key(
        &deps.restore_prepare,
        &deps.operations,
        &capability,
        recovery_key,
        || mint_restore_portal(&deps),
    ) {
        Ok(keyed) => {
            let portal_url = solstone_core_journal_config::portal_url_for_journal(
                &keyed.portal_url,
                &deps.journal_root,
            );
            response::success(json!({"portal_url": portal_url}))
        }
        Err(error) => error,
    }
}

async fn restore_hosted_arm_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    if hosted_transfer::recorded_source(&deps.journal_root).is_none()
        && let Some(refusal) = restore_pending_response(&deps)
    {
        return refusal;
    }
    let capability = match restore_prepare_capability(&body) {
        Ok(value) => value,
        Err(error) => return error,
    };
    match restore_prepare::arm(&deps.restore_prepare, &deps.operations, &capability) {
        Ok(()) => status_response(&deps),
        Err(error) => error,
    }
}

async fn restore_hosted_activate_route(
    deps: BackupWebDeps,
    body: Bytes,
) -> axum::response::Response {
    if hosted_transfer::recorded_source(&deps.journal_root).is_none()
        && let Some(refusal) = restore_pending_response(&deps)
    {
        return refusal;
    }
    let capability = match restore_prepare_capability(&body) {
        Ok(value) => value,
        Err(error) => return error,
    };
    match restore_prepare::activate(&deps.restore_prepare, &deps.operations, &capability) {
        Ok(restore_prepare::Activation::Spawn { nonce, generation }) => {
            handoff_poll::spawn(deps.clone(), nonce, generation);
            status_response(&deps)
        }
        Ok(restore_prepare::Activation::AlreadyActivated) => status_response(&deps),
        Err(error) => error,
    }
}

async fn restore_hosted_cancel_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let capability = match restore_prepare_capability(&body) {
        Ok(value) => value,
        Err(error) => return error,
    };
    match restore_prepare::cancel(&deps.restore_prepare, &deps.operations, &capability) {
        Ok(()) => status_response(&deps),
        Err(error) => error,
    }
}

fn restore_prepare_capability(body: &Bytes) -> Result<String, axum::response::Response> {
    let payload = validation::object(body, response::missing)?;
    validation::required_string(&payload, "capability")
}

async fn offload_restore_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let payload = match validation::object(&body, response::missing) {
        Ok(value) => value,
        Err(error) => return error,
    };
    if let Err(error) = validation::restore_day(&payload) {
        return error;
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "windows",
        target_os = "android",
        target_os = "ios"
    )))]
    {
        let _ = deps;
        response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "restore_held",
            "",
        )
    }
    #[cfg(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "windows",
        target_os = "android",
        target_os = "ios"
    ))]
    {
        let day = payload
            .get("day")
            .and_then(Value::as_str)
            .map(str::to_owned);
        solstone_core_convey_http::owner_read::spawn_blocking_response(
            solstone_core_convey_http::owner_read::OwnerReadRole::BackupOffloadStatus,
            move || match archive_worker::restore::start(&deps, day) {
                Ok(generation) => archive_worker::restore::response(&deps, Some(generation))
                    .unwrap_or_else(|| internal_error(WORK_ENDED)),
                Err(response) => response,
            },
        )
        .await
    }
}

async fn handoff_route(deps: BackupWebDeps, body: Bytes) -> axum::response::Response {
    let payload = match validation::object(&body, response::missing) {
        Ok(value) => value,
        Err(error) => return error,
    };
    let nonce = match validation::required_string(&payload, "nonce") {
        Ok(value) => value,
        Err(error) => return error,
    };
    if payload.get("status").and_then(Value::as_str) == Some("refused")
        || payload.contains_key("reason_code")
    {
        let matched = match operation::match_handoff(&deps.operations, &nonce, None) {
            Ok(matched) => matched,
            Err(operation::HandoffError::Expired) => {
                return response::error(
                    axum::http::StatusCode::BAD_REQUEST,
                    response::Wording::Catalog(
                        "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
                    ),
                    "expired",
                    "",
                );
            }
            Err(operation::HandoffError::Invalid) => {
                return response::error(
                    axum::http::StatusCode::BAD_REQUEST,
                    response::Wording::Catalog(
                        "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
                    ),
                    "invalid_operation_for_state",
                    "",
                );
            }
        };
        let generation = matched.generation;
        let mut refused_payload = payload.clone();
        let _ = refused_payload.remove("nonce");
        let reason = match validation::refused_reason(&refused_payload) {
            Ok(reason) => reason,
            Err(error) => {
                operation::finish_terminal(
                    &deps.operations,
                    generation,
                    handoff_poll::unusable_answer(),
                );
                return handoff_field_response(error);
            }
        };
        operation::mark_refused(&deps.operations, generation, reason);
        return status_response(&deps);
    }
    let matched = match operation::match_handoff(&deps.operations, &nonce, None) {
        Ok(matched) => matched,
        Err(operation::HandoffError::Expired) => {
            return response::error(
                axum::http::StatusCode::BAD_REQUEST,
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
                ),
                "expired",
                "",
            );
        }
        Err(operation::HandoffError::Invalid) => {
            return response::error(
                axum::http::StatusCode::BAD_REQUEST,
                response::Wording::Catalog(
                    "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
                ),
                "invalid_operation_for_state",
                "",
            );
        }
    };
    let generation = matched.generation;
    if payload.get("needs_subscription") == Some(&Value::Bool(true)) {
        if let Err(error) = validate_needs_subscription(&payload, &deps.portal_base) {
            operation::finish_terminal(
                &deps.operations,
                generation,
                handoff_poll::unusable_answer(),
            );
            return error;
        }
        operation::mark_needs_subscription(&deps.operations, generation);
        return status_response(&deps);
    }
    let binding = match hosted_binding_from_payload(&payload, &deps.portal_base) {
        Ok(binding) => binding,
        Err(error) => {
            operation::finish_terminal(
                &deps.operations,
                generation,
                handoff_poll::unusable_answer(),
            );
            return error;
        }
    };
    persist_and_consume_hosted(
        &deps,
        generation,
        matched.kind,
        binding,
        matched.restore_key,
    );
    status_response(&deps)
}

fn hosted_binding_from_payload(
    payload: &Map<String, Value>,
    portal_base: &str,
) -> Result<HostedBinding, axum::response::Response> {
    let binding = validation::hosted_binding(payload).map_err(handoff_field_response)?;
    validation::require_portal_origin(&binding.broker_endpoint, portal_base)
        .map_err(handoff_field_response)?;
    Ok(binding)
}

fn validate_needs_subscription(
    payload: &Map<String, Value>,
    portal_base: &str,
) -> Result<(), axum::response::Response> {
    let binding = validation::hosted_binding(payload).map_err(handoff_field_response)?;
    validation::require_portal_origin(&binding.broker_endpoint, portal_base)
        .map_err(handoff_field_response)?;
    let url =
        validation::nonempty_string(payload, "subscribe_url").map_err(handoff_field_response)?;
    validation::require_https_portal_url(&url, portal_base).map_err(handoff_field_response)?;
    Ok(())
}

fn handoff_field_response(error: validation::HandoffFieldError) -> axum::response::Response {
    match error {
        validation::HandoffFieldError::Missing(key) => {
            response::missing(response::Wording::MissingField(key.to_owned()))
        }
        validation::HandoffFieldError::InvalidValue => response::error(
            axum::http::StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t",
            ),
            "invalid_request_value",
            "",
        ),
    }
}

pub(crate) fn persist_and_consume_hosted(
    deps: &BackupWebDeps,
    generation: u64,
    kind: String,
    binding: HostedBinding,
    restore_key: Option<String>,
) {
    spawn_backup_worker(deps.clone(), generation, move |worker| {
        if kind == "restore_hosted"
            && let Some(reason) =
                solstone_core_backup_runtime::restore::restore_pending_rotation_refusal(
                    &worker.journal_root,
                )
        {
            return Terminal::error(reason);
        }
        if kind == "restore_hosted"
            && let Some(record) = hosted_transfer::recorded_source(&worker.journal_root)
        {
            let source = solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Hosted {
                account_id: binding.account_id.clone(),
                instance_id: binding.instance_id.clone(),
                bucket: binding.bucket.clone(),
                prefix: binding.prefix.clone(),
            };
            if !binding.is_restore_grant() || record.source != source {
                return Terminal::error("restore_source_mismatch");
            }
        }
        // A provisional restore grant belongs to the picker only.
        if !binding.is_restore_grant()
            && let Err(said) = config::saved(save_hosted_binding(&worker.journal_root, &binding))
        {
            return stopped(said);
        }
        consume_hosted(&worker, kind, binding, restore_key)
    });
}

pub(crate) fn consume_hosted(
    deps: &BackupWebDeps,
    kind: String,
    binding: HostedBinding,
    restore_key: Option<String>,
) -> Terminal {
    if kind != "enable_hosted"
        && let Some(reason) =
            solstone_core_backup_runtime::restore::restore_pending_rotation_refusal(
                &deps.journal_root,
            )
    {
        return Terminal::error(reason);
    }
    if kind != "enable_hosted" && deps.retained_root().is_err() {
        return Terminal::error("destination_admission_failed");
    }
    let tools = match resolve_tools(deps) {
        Ok(tools) => tools,
        Err(error) => return Terminal::tool_error(error),
    };
    let credentials = match fetch_hosted_credentials(
        deps.http.as_ref(),
        &binding,
        if binding.is_restore_grant() {
            "restore"
        } else if kind == "enable_hosted" {
            "operated"
        } else {
            "maintenance"
        },
        deps.version,
    ) {
        Ok(credentials) => credentials,
        Err(error) => {
            return Terminal {
                error_text: error.error_text.clone(),
                ..Terminal::error(error.reason_code())
            };
        }
    };
    let destination = operated_destination(&binding, &credentials);
    if kind == "enable_hosted" {
        let keys = match config::saved(
            solstone_core_backup::prepare_daily_key(&deps.journal_root)
                .and_then(|()| get_keys(&deps.journal_root)),
        ) {
            Ok(Some(keys)) => keys,
            Ok(None) => return Terminal::error("invalid_operation_for_state"),
            Err(said) => return stopped(said),
        };
        let runner = lifetime_runner(deps).answering_at_the_limit();
        let Some(left) = config::backup(&deps.journal_root)
            .ok()
            .and_then(|backup| solstone_core_backup::abandoned_key_ids(&backup))
        else {
            return Terminal::error("backup_setup_changed");
        };
        if credentials.reconnected_repository {
            if solstone_core_backup_runtime::repo::check_rejoin(
                &runner,
                &destination,
                &keys.daily_key,
                &keys.recovery_key,
                tools.restic.invocation(),
                &left,
            )
            .is_err()
            {
                return Terminal::error("backup_setup_changed");
            }
            // A recovered snapshot can hold an old paper key. Check the existing
            // repository without initializing it or adding that key back.
            for key in [&keys.daily_key, &keys.recovery_key] {
                match validate_destination(
                    &runner,
                    &destination,
                    key,
                    tools.restic.invocation(),
                    Some(LOOK_LIMIT),
                ) {
                    Ok(status) if status.reason_code == "repo_exists" => {}
                    Ok(status) => {
                        return Terminal {
                            error_text: status.error_text,
                            ..Terminal::error(status.reason_code)
                        };
                    }
                    Err(_) => return stopped("the backup tool couldn't be started"),
                }
            }
        } else {
            if let Err(refused) = init_and_enable(
                &left,
                &runner,
                &destination,
                &keys.daily_key,
                &keys.recovery_key,
                tools.restic.invocation(),
            ) {
                return refused;
            }
            // `restic init` labels its key file with this machine's names. The repository
            // already opens with both secrets, so a miss here waits for the daily prune.
            log_key_label_outcome(neutralize_key_labels(
                &runner,
                &destination,
                &keys.daily_key,
                &keys.recovery_key,
                tools.restic.invocation(),
                Some(Duration::from_secs(KEY_LABEL_TIMEOUT_SECONDS)),
            ));
        }
        if credentials.supports_recovery_verifier {
            let root = match deps.retained_root() {
                Ok(root) => root,
                Err(_) => return Terminal::error("destination_admission_failed"),
            };
            solstone_core_backup_runtime::recovery_verifier::register_if_available(
                &root,
                &services(deps, &runner, &tools),
                &binding,
                &destination,
                &keys.recovery_key,
                &deps.portal_base,
            );
        }
        if let Err(said) = config::saved(
            set_mode(&deps.journal_root, "operated")
                .and_then(|_| set_enabled(&deps.journal_root, true)),
        ) {
            return stopped(said);
        }
        return Terminal::done();
    }
    let Some(recovery_key) = restore_key else {
        return Terminal::error("invalid_operation_for_state");
    };
    let runner = lifetime_runner(deps);
    // During setup the owner chooses which backup, on both lanes.
    if solstone_core_backup_runtime::restore_sweep::is_init_restore(&deps.journal_root)
        || hosted_transfer::recorded_source(&deps.journal_root).is_some()
    {
        return match init_restore::search(
            deps,
            &services(deps, &runner, &tools),
            &destination,
            &recovery_key,
            binding.is_restore_grant(),
        ) {
            Ok(backups) if backups.is_empty() => Terminal::error("journal_snapshot_not_found"),
            Ok(backups) => {
                let Ok(mut choice) = deps.init_hosted_choice.lock() else {
                    return Terminal::error("failed");
                };
                *choice = Some(init_restore::HostedChoice {
                    binding,
                    recovery_key,
                    backups,
                });
                Terminal::phase("choose_backup", None)
            }
            Err(stop) => Terminal {
                error_text: stop.error_text,
                ..Terminal::error(stop.reason)
            },
        };
    }
    // Setup's marker is gone and nothing was recorded: the owner went back while
    // the credentials were on their way. Nobody chose a backup, so none is restored.
    if !binding.is_restore_grant() {
        // Left behind, it would refuse the next sign-in, which says so.
        let _ = delete_hosted_binding_if(&deps.journal_root, &binding);
    }
    Terminal::error("cancelled")
}

#[cfg(test)]
mod corpus;
// Every case admits a Unix bin/lib payload; Windows requires verified native workers.
#[cfg(all(test, unix))]
mod resolution_tests;
#[cfg(test)]
mod test_support;

#[cfg(test)]
mod offload_report_tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "pure restore DTO forwarding controls"
    )]

    use super::*;
    use solstone_core_offload::restore::{RestoreResult, RestoreSegmentResult};

    #[test]
    fn summary_keeps_partial_reports_and_exact_json_integers() {
        let bytes = (1_u64 << 53) + 17;
        let first = RestoreSegmentResult {
            skipped_elsewhere: false,
            status: "ok".into(),
            reason: None,
            day: "20260101".into(),
            stream: "_default".into(),
            segment: "010000_001".into(),
            snapshot_id: Some("snapshot".into()),
            files_expected: 1,
            files_restored: 1,
            bytes_expected: bytes,
            bytes_restored: bytes,
        };
        let mut later = first.clone();
        later.status = "error".into();
        later.reason = Some("verification_failed".into());
        later.files_restored = 0;
        later.bytes_expected = 100;
        later.bytes_restored = 0;
        for status in ["ok", "no_op", "refused", "degraded", "error", "unknown"] {
            let result = RestoreResult {
                status: status.into(),
                reason: Some("verification_failed".into()),
                scope: "all".into(),
                day: None,
                segments_selected: 2,
                segments_restored: 1,
                files_expected: 2,
                files_restored: 1,
                bytes_expected: bytes + 100,
                bytes_restored: bytes,
                reason_detail: Some("segment identity changed".into()),
                files_unreadable: 0,
                error_text: None,
                details: vec![first.clone(), later.clone()],
            };
            let encoded = serde_json::to_string(&restore_report::summary(&result)).unwrap();
            let report: Value = serde_json::from_str(&encoded).unwrap();
            assert_eq!(report["status"], status);
            assert_eq!(report["scope"], "all");
            assert!(report["day"].is_null());
            assert_eq!(report["reason"], "verification_failed");
            assert_eq!(report["reason_detail"], "segment identity changed");
            assert_eq!(report["segments_selected"], 2);
            assert_eq!(report["segments_restored"], 1);
            assert_eq!(report["files_expected"], 2);
            assert_eq!(report["files_restored"], 1);
            assert_eq!(report["bytes_expected"].as_u64(), Some(bytes + 100));
            assert_eq!(report["bytes_restored"].as_u64(), Some(bytes));
            assert_eq!(report["details"].as_array().unwrap().len(), 2);
            assert_eq!(
                report["details"][0]["segment"],
                report["details"][1]["segment"]
            );
            assert_eq!(report["details"][0]["status"], "ok");
            assert_eq!(report["details"][0]["bytes_restored"].as_u64(), Some(bytes));
            assert_eq!(report["details"][1]["status"], "error");
            assert_eq!(report["details"][1]["reason"], "verification_failed");
            assert_eq!(report["details"][1]["bytes_restored"], 0);
        }
    }
}

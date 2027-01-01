// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Link-owned HTTP routes for the Rust convey substrate.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Extension, Json, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header::LOCATION};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_check::{
    CheckInputs, CheckReport, HostHardwareFacts, LocalFitBand, Severity, TightReason,
    build_check_report, extract_hardware_facts, format_gb_label, gather_host_inputs,
};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::{error_envelope, not_found_fallback};
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::window_catalog::{
    ENGLISH, packaged_locale, response_locale, strings, text,
};
use solstone_core_journal_config::{
    IDENTITY_LANGUAGE_KEY, OwnerNameError, load_mutation_base, suggested_owner_name_from_config,
    validate_owner_name,
};
use solstone_core_journal_config_write::{
    ConfigMutationError, JournalConfigMutation, mutate_journal_config,
};
use solstone_core_thinking_copy::{
    ConfidentialLaneDetail, Lane, SetupCatalogFacts, confidential_lane_detail, lanes,
    localized_thinking_copy_payload,
};

use crate::ca::jid_from_spki;
use crate::establish::{self, EstablishError};
use crate::ledger::{AuthorizedClientsRead, read_authorized_clients};
use crate::mark::mark_from_jid;

const INIT_HTML: &str = include_str!("../assets/init.html");
const INIT_LOCAL_ONLY_DETAIL: &str =
    "journal.setup.refusal.setup.routes.require.a.localhost.connection";
const LOCAL_PROVIDER_SELECTION: &str = r#"{"provider":"local","model":"local/qwen3.5-4b"}"#;

fn local_provider_val() -> Value {
    serde_json::from_str(LOCAL_PROVIDER_SELECTION).expect("valid local provider json")
}

pub use crate::setup_progress::{
    SetupDownloadError, SetupDownloadTask, SetupDownloads, SetupProgress, SetupProgressError,
    SetupProgressThinking, SetupRetryError, localized_setup_downloads, packaged_speech_retry,
    packaged_speech_retry_for_locale, read_setup_downloads,
    read_setup_downloads_with_packaged_speech, read_setup_downloads_with_speech,
    read_setup_progress,
};

pub trait SetupHost: Send + Sync {
    fn start_local(&self, journal_root: &Path) -> Result<(), String>;
    fn start_local_for_locale(&self, journal: &Path, _locale: &str) -> Result<(), String> {
        self.start_local(journal)
    }
    fn cancel_local(&self, journal_root: &Path, attempt_id: &str) -> Result<(), String>;
    fn cancel_local_for_locale(
        &self,
        journal: &Path,
        attempt: &str,
        _locale: &str,
    ) -> Result<(), String> {
        self.cancel_local(journal, attempt)
    }
    fn retry_speech(&self, journal_root: &Path) -> Result<(), SetupRetryError>;
    fn retry_speech_for_locale(
        &self,
        journal: &Path,
        _locale: &str,
    ) -> Result<(), SetupRetryError> {
        self.retry_speech(journal)
    }
    /// Before a setup step saves anything: ask for what this journal's speech will need.
    /// `languages` are those of the page setup runs in, most wanted first.
    fn prepare_speech(&self, _journal: &Path, _setup_language: &str, _languages: &[String]) {}
    /// Setup just finished.
    fn settle_speech(&self, _journal: &Path) {}
    fn project_downloads(&self, journal_root: &Path) -> Result<SetupDownloads, SetupProgressError>;
    fn localized_downloads(
        &self,
        journal_root: &Path,
        _locale: &str,
    ) -> Result<SetupDownloads, SetupProgressError> {
        self.project_downloads(journal_root)
    }

    fn thinking_download_bytes(&self, journal: &Path) -> Option<u64>;
    fn catalog_facts(&self) -> SetupCatalogFacts;
    /// Ask for a fresh thinking check after setup changes the active lane, so
    /// home and Thinking read the new choice instead of the record from before it.
    fn refresh_brain(&self, _journal_root: &Path) {}

    /// One step of restoring from a backup during setup.
    fn init_restore<'a>(
        &'a self,
        _journal_root: &'a Path,
        _op: String,
        _body: Bytes,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send + 'a>> {
        Box::pin(async {
            error_envelope(
                "restore_unavailable",
                "restore controls are unavailable",
                "this host doesn't restore during setup",
                StatusCode::NOT_FOUND,
            )
            .into_response()
        })
    }

    /// Continue the recorded whole-journal restore. The host must use the
    /// obligation's snapshot and subtree, and must drain admitted work first.
    fn recover_whole_journal(
        &self,
        _journal_root: &Path,
        _body: &[u8],
    ) -> Result<(), RecoveryRefusal> {
        Err("recovery retry is not available in this host".into())
    }

    /// Stop admitted owners without closing the local recovery journey.
    fn stop_for_recovery(&self, _journal_root: &Path) -> Result<(), String> {
        Err("recovery stop is not available in this host".into())
    }

    fn recovery_in_progress(&self, _journal_root: &Path) -> Option<bool> {
        None
    }

    /// The page setup hands over to.
    fn opens_on(&self, _journal_root: &Path) -> &'static str {
        "/app/home"
    }
}

/// Why continuing a restore didn't go through: its reason code or words, what
/// the backup tool said for the owner to open, and the window message that says
/// what to do, when there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryRefusal {
    pub reason: String,
    pub error_text: Option<String>,
    pub guidance: Option<&'static str>,
}

impl From<String> for RecoveryRefusal {
    fn from(reason: String) -> Self {
        Self {
            reason,
            error_text: None,
            guidance: None,
        }
    }
}

impl From<&str> for RecoveryRefusal {
    fn from(reason: &str) -> Self {
        reason.to_owned().into()
    }
}

pub struct NoopSetupHost;

impl SetupHost for NoopSetupHost {
    fn start_local(&self, _journal_root: &Path) -> Result<(), String> {
        Err("start_local unavailable in noop host".into())
    }

    fn cancel_local(&self, _journal_root: &Path, _attempt_id: &str) -> Result<(), String> {
        Err("cancel_local unavailable in noop host".into())
    }

    fn retry_speech(&self, _journal_root: &Path) -> Result<(), SetupRetryError> {
        Err(SetupRetryError {
            code: "retry_unavailable",
            message_id: "journal.setup.speech.unavailable",
            detail: text(ENGLISH, "journal.setup.speech.retry.unavailable"),
        })
    }

    fn project_downloads(
        &self,
        _journal_root: &Path,
    ) -> Result<SetupDownloads, SetupProgressError> {
        Ok(SetupDownloads {
            speech: SetupDownloadTask {
                state: "idle".into(),
                attempt_id: None,
                bytes_done: 0,
                bytes_total: None,
                error: None,
            },
            thinking: SetupDownloadTask {
                state: "idle".into(),
                attempt_id: None,
                bytes_done: 0,
                bytes_total: None,
                error: None,
            },
        })
    }

    fn thinking_download_bytes(&self, _journal: &Path) -> Option<u64> {
        self.catalog_facts().thinking_download_bytes
    }

    fn catalog_facts(&self) -> SetupCatalogFacts {
        solstone_core_thinking_copy::current_setup_facts()
    }
}

#[derive(Clone)]
pub struct LinkHttpState {
    pub journal_root: PathBuf,
    pub host: Arc<dyn SetupHost>,
    pub target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
}

#[derive(Serialize)]
pub struct SetupMarkState {
    pub render: Option<crate::mark::MarkRenderSpec>,
    pub state: &'static str,
    pub proposal_id: Option<String>,
}

#[derive(Serialize)]
pub struct SetupIdentityState {
    pub name: String,
    pub suggested_name: Option<String>,
    pub confirmed: bool,
    pub has_valid_name: bool,
}

#[derive(Serialize)]
pub struct SetupThinkingState {
    pub choice: Option<String>,
    pub saved: bool,
    pub capability: &'static str,
    pub fit_band: &'static str,
    pub recommended_choice: &'static str,
    pub fit_summary: String,
    pub download_bytes: Option<u64>,
}

#[derive(Serialize)]
struct DeviceResponse {
    fingerprint: String,
    device_label: String,
    paired_at: String,
    instance_id: String,
    role: String,
}

#[derive(Serialize)]
struct DevicesResponse {
    devices: Vec<DeviceResponse>,
}

#[derive(Serialize)]
struct IdentityResponse {
    committed: bool,
    instance_id: Option<String>,
    mark: Option<crate::mark::MarkRenderSpec>,
}

#[derive(Serialize)]
struct InitStateResponse {
    schema: &'static str,
    journal_ready: bool,
    version: &'static str,
    journal_path: String,
    identity_name: String,
    identity_preferred: String,
    identity: SetupIdentityState,
    retention_mode: String,
    retention_days: Value,
    lanes: [Lane; 3],
    confidential: ConfidentialResponse,
    mark: SetupMarkState,
    thinking: SetupThinkingState,
    downloads: SetupDownloads,
    remaining_required_steps: Vec<&'static str>,
    done: bool,
    redirect: &'static str,
    copy: Value,
}

#[derive(Serialize)]
struct ConfidentialResponse {
    lane_detail: ConfidentialLaneDetail,
}

#[derive(Serialize)]
struct MarkResponse {
    mark: Option<crate::mark::MarkRenderSpec>,
    locked: bool,
    availability: &'static str,
    proposal_id: Option<String>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LocalCapabilityHardware {
    pub os: String,
    pub total_memory_gb: Option<String>,
    pub available_memory_gb: Option<String>,
    pub gpu_name: Option<String>,
    pub gpu_memory_gb: Option<String>,
    pub cpu_transcription: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LocalCapabilityResponse {
    pub overall: &'static str,
    pub local_admitted: bool,
    pub fit_band: &'static str,
    pub recommended_choice: &'static str,
    pub fit_summary: String,
    pub tight_reason: Option<&'static str>,
    pub hardware: Option<LocalCapabilityHardware>,
    pub checks: Vec<LocalCapabilityCheck>,
}

impl LocalCapabilityResponse {
    pub fn admits_local(&self) -> bool {
        self.overall == "ok" || (self.overall == "unknown" && self.local_admitted)
    }

    pub fn simple(
        overall: &'static str,
        local_admitted: bool,
        checks: Vec<LocalCapabilityCheck>,
    ) -> Self {
        let fit_band = match overall {
            "ok" => "comfortable",
            "blocked" => "blocked",
            _ => "unknown",
        };
        let recommended_choice = match fit_band {
            "comfortable" => "local",
            "unknown" if local_admitted => "later",
            _ => "byo",
        };
        Self {
            overall,
            local_admitted,
            fit_band,
            recommended_choice,
            fit_summary: String::new(),
            tight_reason: None,
            hardware: None,
            checks,
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LocalCapabilityCheck {
    pub name: &'static str,
    pub severity: &'static str,
    pub reason_code: &'static str,
    pub detail: String,
}

#[derive(Default, Deserialize)]
struct FinalizeRequest {
    lane: Option<Value>,
    retention_mode: Option<Value>,
    retention_days: Option<Value>,
    name: Option<Value>,
    preferred: Option<Value>,
    timezone: Option<Value>,
}

#[derive(Serialize)]
struct FinalizeResponse {
    success: bool,
    redirect: String,
    warnings: [String; 0],
}

/// First-run setup routes only. Fallback-free so a convey-shell merge keeps the HTML 404.
pub fn init_router(journal_root: impl AsRef<Path>) -> Router {
    init_router_with_host(journal_root, Arc::new(NoopSetupHost))
}

pub fn init_router_with_host(journal_root: impl AsRef<Path>, host: Arc<dyn SetupHost>) -> Router {
    let state = LinkHttpState {
        journal_root: journal_root.as_ref().to_path_buf(),
        host,
        target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(
            journal_root.as_ref(),
        ),
    };
    Router::new()
        .route("/init/api/state", get(init_state))
        .route("/init/api/local-capability", get(init_local_capability))
        .route("/init", get(init))
        .route("/init/mark", get(init_mark))
        .route("/init/mark/regenerate", post(init_mark_regenerate))
        .route("/init/mark/lock", post(init_mark_lock))
        .route("/init/api/action", post(init_action))
        .route("/init/finalize", post(init_finalize))
        .route("/init/api/recovery", get(recovery_status))
        .route("/init/api/recovery/retry", post(recovery_retry))
        .route("/init/api/recovery/stop", post(recovery_stop))
        .route("/init/api/restore/{*op}", post(init_restore_api))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            retain_setup_target,
        ))
        .with_state(state)
}

async fn retain_setup_target(
    locale: Option<Extension<ResponseLocale>>,
    State(state): State<LinkHttpState>,
    request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> Response {
    let locale = response_locale(locale);
    let path = request.uri().path();
    if (path == "/init/api/recovery"
        || path.starts_with("/init/api/recovery/")
        || path.starts_with("/init/api/restore/"))
        && state.target_use.revalidate().is_ok()
    {
        return next.run(request).await;
    }
    match state.target_use.begin() {
        Ok(target_use) => {
            solstone_core_convey_http::request::run_admitted(target_use, request, next).await
        }
        Err(_)
            if state.target_use.revalidate().is_ok()
                && request.method() == axum::http::Method::GET
                && matches!(path, "/init" | "/init/api/state") =>
        {
            next.run(request).await
        }
        Err(_) => error_envelope(
            "restore_pending",
            text(
                locale,
                "journal.setup.refusal.this.journal.isn.t.ready.to.use",
            ),
            text(locale, "journal.setup.refusal.setup.target.use.was.refused"),
            StatusCode::CONFLICT,
        )
        .into_response(),
    }
}

/// Build the complete link HTTP surface. The caller remains responsible for serving it.
pub fn router(journal_root: impl AsRef<Path>) -> Router {
    let journal_root = journal_root.as_ref();
    let state = LinkHttpState {
        journal_root: journal_root.to_path_buf(),
        host: Arc::new(NoopSetupHost),
        target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(
            journal_root,
        ),
    };
    init_router(journal_root)
        .merge(
            Router::new()
                .route("/app/network/api/devices", get(devices))
                .route("/app/network/api/identity", get(identity))
                .with_state(state),
        )
        .fallback(not_found_fallback)
}

async fn devices(
    locale: Option<Extension<ResponseLocale>>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    match read_authorized_clients(
        &state
            .journal_root
            .join("link")
            .join("authorized_clients.json"),
    ) {
        AuthorizedClientsRead::Present(entries) => Json(DevicesResponse {
            devices: entries
                .into_iter()
                .map(|entry| DeviceResponse {
                    fingerprint: entry.fingerprint,
                    device_label: entry.device_label,
                    paired_at: entry.paired_at,
                    instance_id: entry.instance_id,
                    role: entry.role.as_wire().to_owned(),
                })
                .collect(),
        })
        .into_response(),
        AuthorizedClientsRead::Missing => Json(DevicesResponse {
            devices: Vec::new(),
        })
        .into_response(),
        AuthorizedClientsRead::Unreadable => error_envelope(
            "authorization_ledger_unreadable",
            text(locale, "journal.setup.refusal.service.unavailable"),
            text(locale, "journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not"),
            StatusCode::SERVICE_UNAVAILABLE,
        )
        .into_response(),
        AuthorizedClientsRead::Malformed => error_envelope(
            "authorization_ledger_malformed",
            text(locale, "journal.setup.refusal.service.unavailable"),
            text(locale, "journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid"),
            StatusCode::SERVICE_UNAVAILABLE,
        )
        .into_response(),
        AuthorizedClientsRead::DuplicateCid => error_envelope(
            "authorization_ledger_duplicate_cid",
            text(locale, "journal.setup.refusal.service.unavailable"),
            text(locale, "journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a"),
            StatusCode::SERVICE_UNAVAILABLE,
        )
        .into_response(),
    }
}

async fn identity(State(state): State<LinkHttpState>) -> Response {
    let neutral = || {
        Json(IdentityResponse {
            committed: false,
            instance_id: None,
            mark: None,
        })
        .into_response()
    };
    let Ok(Some(link_state)) = establish::load_committed(&state.journal_root) else {
        return neutral();
    };
    let Ok(mark) = mark_from_jid(&link_state.instance_id) else {
        return neutral();
    };
    Json(IdentityResponse {
        committed: true,
        instance_id: Some(link_state.instance_id),
        mark: Some(mark.to_render_spec()),
    })
    .into_response()
}

async fn init_state(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = recovery_projection(locale, &state.journal_root, state.host.as_ref()) {
        return response;
    }
    let config = match load_mutation_base(&state.journal_root) {
        Ok(base) => base.config,
        Err(_) => return corrupt_config(locale),
    };
    match build_setup_state(&state, &config, locale).await {
        Ok(resp) => Json(resp).into_response(),
        Err(err_resp) => err_resp,
    }
}

pub async fn compute_local_capability(journal_root: &Path) -> LocalCapabilityResponse {
    compute_local_capability_in(journal_root, ENGLISH).await
}

fn embedded_local_capability(locale: &str) -> Option<LocalCapabilityResponse> {
    let key = solstone_core_local::install::pins::platform_key();
    if !solstone_core_local::embedded::supports_key(&key) {
        return None;
    }
    Some(
        if solstone_core_local::embedded::identity_for_key(&key).is_some() {
            LocalCapabilityResponse::simple("ok", true, Vec::new())
        } else {
            LocalCapabilityResponse::simple(
                "blocked",
                false,
                vec![LocalCapabilityCheck {
                    name: "runtime",
                    severity: "blocked",
                    reason_code: "embedded_runtime_unavailable",
                    detail: text(
                        locale,
                        "journal.window.sol.link.capability.runtime.unavailable",
                    ),
                }],
            )
        },
    )
}

/// Synchronous host-capability computation for callers already running on a
/// blocking pool thread.
pub fn compute_local_capability_in_sync(
    journal_root: &Path,
    locale: &str,
) -> LocalCapabilityResponse {
    if let Some(embedded) = embedded_local_capability(locale) {
        return embedded;
    }
    let inputs = gather_host_inputs(journal_root, env!("CARGO_PKG_VERSION"));
    let report = build_check_report(&inputs);
    local_capability_with_facts(&inputs, &report, locale)
}

/// Project the same host capability for a journal window request.
pub async fn compute_local_capability_in(
    journal_root: &Path,
    locale: &str,
) -> LocalCapabilityResponse {
    if let Some(embedded) = embedded_local_capability(locale) {
        return embedded;
    }
    let journal_root = journal_root.to_path_buf();
    #[cfg(all(test, feature = "full-tests"))]
    let checkpoint_root = journal_root.clone();
    let probe = tokio::task::spawn_blocking(move || {
        let inputs = gather_host_inputs(&journal_root, env!("CARGO_PKG_VERSION"));
        let report = build_check_report(&inputs);
        (inputs, report)
    })
    .await;
    let capability = match probe {
        Ok((inputs, report)) => local_capability_with_facts(&inputs, &report, locale),
        Err(error) => {
            log::warn!("local capability check did not finish: {error}");
            LocalCapabilityResponse::simple("unknown", false, Vec::new())
        }
    };
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(paused) = setup_probe_test::after_probe(&checkpoint_root) {
        return paused;
    }
    capability
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) mod setup_probe_test {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::{Mutex, OnceLock, mpsc};

    struct Pause {
        reached: mpsc::SyncSender<()>,
        release: mpsc::Receiver<()>,
    }

    static PAUSES: OnceLock<Mutex<BTreeMap<PathBuf, Pause>>> = OnceLock::new();
    static CAPABILITIES: OnceLock<Mutex<BTreeMap<PathBuf, (&'static str, bool)>>> = OnceLock::new();

    pub(crate) fn capability(root: &Path, overall: &'static str) {
        capability_admitted(root, overall, false);
    }

    pub(crate) fn capability_admitted(root: &Path, overall: &'static str, local_admitted: bool) {
        CAPABILITIES
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .insert(root.to_owned(), (overall, local_admitted));
    }

    pub(crate) fn clear(root: &Path) {
        PAUSES
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(root);
        CAPABILITIES
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(root);
    }

    pub(crate) fn pause(root: &Path) -> (mpsc::Receiver<()>, mpsc::SyncSender<()>) {
        let (reached_tx, reached_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::sync_channel(1);
        PAUSES.get_or_init(Default::default).lock().unwrap().insert(
            root.to_owned(),
            Pause {
                reached: reached_tx,
                release: release_rx,
            },
        );
        (reached_rx, release_tx)
    }

    pub(super) fn after_probe(root: &Path) -> Option<LocalCapabilityResponse> {
        let pause = PAUSES
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .remove(root);
        let (overall, local_admitted) = if let Some(pause) = pause {
            pause.reached.send(()).unwrap();
            pause
                .release
                .recv_timeout(std::time::Duration::from_secs(60))
                .unwrap();
            ("ok", true)
        } else {
            *CAPABILITIES
                .get_or_init(Default::default)
                .lock()
                .unwrap()
                .get(root)?
        };
        Some(LocalCapabilityResponse::simple(
            overall,
            local_admitted,
            Vec::new(),
        ))
    }
}

async fn build_setup_state(
    state: &LinkHttpState,
    config: &Map<String, Value>,
    locale: &'static str,
) -> Result<InitStateResponse, Response> {
    let mark_snapshot = match establish::read_mark_snapshot(&state.journal_root) {
        Ok(snapshot) => snapshot,
        Err(error) => return Err(establish_error(locale, error)),
    };
    let mark_is_locked = mark_snapshot.state == establish::MarkState::Locked;
    let mark = SetupMarkState {
        render: mark_snapshot.render,
        state: mark_snapshot.state.as_str(),
        proposal_id: mark_snapshot.proposal_id,
    };

    let thinking_choice_raw = nested_string(config, "setup", "thinking_choice");
    let (choice, saved) = match thinking_choice_raw.as_str() {
        "local" | "byo" | "spp" | "later" => (Some(thinking_choice_raw), true),
        _ => (None, false),
    };
    let capability_info = compute_local_capability_in(&state.journal_root, locale).await;
    let capability = capability_info.overall;

    let host = state.host.clone();
    let journal = state.journal_root.clone();
    let (downloads, download_bytes) = match tokio::task::spawn_blocking(move || {
        let downloads = host.localized_downloads(&journal, locale)?;
        let thinking_bytes = if downloads.thinking.state == "downloading" {
            downloads
                .thinking
                .bytes_total
                .or_else(|| host.thinking_download_bytes(&journal))
        } else {
            host.thinking_download_bytes(&journal)
        };
        Ok::<_, SetupProgressError>((downloads, thinking_bytes))
    })
    .await
    {
        Ok(Ok(pair)) => pair,
        Ok(Err(err)) => {
            return Err(error_envelope(
                err.code,
                text(locale, "journal.setup.refusal.bad.request"),
                &err.detail,
                StatusCode::BAD_REQUEST,
            )
            .into_response());
        }
        Err(err) => {
            log::warn!("setup downloads worker failed: {err}");
            return Err(error_envelope(
                "spawn_blocking_failed",
                text(locale, "journal.setup.refusal.internal.server.error"),
                text(locale, "journal.setup.refusal.internal.server.error"),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response());
        }
    };

    let thinking = SetupThinkingState {
        choice,
        saved,
        capability,
        fit_band: capability_info.fit_band,
        recommended_choice: capability_info.recommended_choice,
        fit_summary: capability_info.fit_summary,
        download_bytes,
    };
    let catalog_facts = state.host.catalog_facts();

    let completed = setup_is_complete(config) && !recovery_paused(&state.journal_root);
    let suggested = suggested_owner_name_from_config(config);
    let has_valid_name = suggested.is_some();
    let name_confirmed = has_valid_name
        && (completed
            || nested_value(config, "setup", "name_confirmed")
                .and_then(|value| value.as_bool())
                .unwrap_or(false));
    let identity = SetupIdentityState {
        name: suggested.clone().unwrap_or_default(),
        suggested_name: if name_confirmed { None } else { suggested },
        confirmed: name_confirmed,
        has_valid_name,
    };

    let mut remaining_required_steps = Vec::new();
    if !completed {
        if !mark_is_locked {
            remaining_required_steps.push("mark");
        }
        if !has_valid_name {
            remaining_required_steps.push("name");
        }
        if !saved {
            remaining_required_steps.push("thinking");
        }
    }

    let done = completed;

    let redirect = state.host.opens_on(&state.journal_root);

    let copy = solstone_core_thinking_copy::localized_setup_copy(&catalog_facts, locale);
    let retention_mode = nested_string(config, "retention", "raw_media");

    Ok(InitStateResponse {
        schema: "solstone.setup-state.v1",
        journal_ready: true,
        version: env!("CARGO_PKG_VERSION"),
        journal_path: state.journal_root.display().to_string(),
        identity_name: nested_string(config, "identity", "name"),
        identity_preferred: nested_string(config, "identity", "preferred"),
        identity,
        retention_mode: if retention_mode.is_empty() {
            "keep".to_owned()
        } else {
            retention_mode
        },
        retention_days: nested_value(config, "retention", "raw_media_days").unwrap_or(Value::Null),
        lanes: lanes(locale),
        confidential: ConfidentialResponse {
            lane_detail: confidential_lane_detail(locale),
        },
        mark,
        thinking,
        downloads,
        remaining_required_steps,
        done,
        redirect,
        copy,
    })
}

async fn init_local_capability(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    Json(compute_local_capability_in(&state.journal_root, locale).await).into_response()
}

/// Answer "can this computer run local thinking" from the same platform, GPU and
/// Mac memory rows `journal setup` reads before it chooses local. Those rows use
/// the same memory bars the local model install refuses below.
pub(crate) fn local_capability(report: &CheckReport, locale: &str) -> LocalCapabilityResponse {
    let rows = || {
        report
            .checks
            .iter()
            .filter(|check| matches!(check.name, "platform" | "gpu" | "memory"))
    };
    if let Some(row) = rows().find(|check| check.severity == Severity::Blocked) {
        return LocalCapabilityResponse::simple(
            "blocked",
            false,
            vec![LocalCapabilityCheck {
                name: "local",
                severity: "blocked",
                reason_code: row.name,
                detail: local_unavailable_reason(row.name, locale),
            }],
        );
    }
    if rows().any(|check| check.severity == Severity::Unknown) {
        let checks = if rows()
            .any(|check| check.name == "gpu" && check.severity == Severity::Unknown)
        {
            vec![LocalCapabilityCheck {
                name: "local",
                severity: "unknown",
                reason_code: "gpu",
                detail: thinking_copy_pointer_string(locale, "/local_install/gpu_memory_unknown"),
            }]
        } else {
            Vec::new()
        };
        let local_admitted = matches!(report.platform.os.as_str(), "Darwin" | "Linux");
        return LocalCapabilityResponse::simple("unknown", local_admitted, checks);
    }
    LocalCapabilityResponse::simple("ok", true, Vec::new())
}

/// Full 3-band hardware fit projection combining `local_capability` with
/// measured `HostHardwareFacts` from `solstone-core-check`.
pub(crate) fn local_capability_with_facts(
    inputs: &CheckInputs,
    report: &CheckReport,
    locale: &str,
) -> LocalCapabilityResponse {
    let mut response = local_capability(report, locale);
    let facts = extract_hardware_facts(inputs, report);
    response.fit_band = facts.fit_band.as_str();
    response.tight_reason = facts.tight_reason.map(TightReason::as_str);
    response.recommended_choice = match facts.fit_band {
        LocalFitBand::Comfortable => "local",
        LocalFitBand::Tight | LocalFitBand::Blocked => "byo",
        LocalFitBand::Unknown => {
            if response.local_admitted {
                "later"
            } else {
                "byo"
            }
        }
    };
    response.fit_summary = localized_fit_summary(&facts, report, locale);
    response.hardware = Some(LocalCapabilityHardware {
        os: facts.os,
        total_memory_gb: facts
            .total_memory_bytes
            .map(|bytes| format_gb_label(locale, bytes)),
        available_memory_gb: facts
            .available_memory_bytes
            .map(|bytes| format_gb_label(locale, bytes)),
        gpu_name: facts.gpu_name,
        gpu_memory_gb: facts
            .gpu_memory_bytes
            .map(|bytes| format_gb_label(locale, bytes)),
        cpu_transcription: facts.cpu_transcription,
    });
    response
}

fn localized_fit_summary(facts: &HostHardwareFacts, report: &CheckReport, locale: &str) -> String {
    match facts.fit_band {
        LocalFitBand::Comfortable | LocalFitBand::Unknown => String::new(),
        LocalFitBand::Tight => match facts.tight_reason {
            Some(TightReason::Mac16Gb) => {
                let gb = facts
                    .total_memory_bytes
                    .map(|bytes| format_gb_label(locale, bytes))
                    .unwrap_or_else(|| "16".to_owned());
                strings(
                    locale,
                    "journal.window.sol.link.fit.tight.mac.gb",
                    [("gb", &gb)],
                )
            }
            Some(TightReason::MacLowAvailableMemory) => {
                let gb = facts
                    .available_memory_bytes
                    .map(|bytes| format_gb_label(locale, bytes))
                    .unwrap_or_else(|| "12".to_owned());
                strings(
                    locale,
                    "journal.window.sol.link.fit.tight.mac.available",
                    [("gb", &gb)],
                )
            }
            Some(TightReason::GpuMidVram) => {
                let gb = facts
                    .gpu_memory_bytes
                    .map(|bytes| format_gb_label(locale, bytes))
                    .unwrap_or_else(|| "8".to_owned());
                strings(
                    locale,
                    "journal.window.sol.link.fit.tight.gpu.vram",
                    [("gb", &gb)],
                )
            }
            Some(TightReason::CpuTranscription) => text(
                locale,
                "journal.window.sol.link.fit.tight.cpu.transcription",
            ),
            Some(TightReason::LowSystemRam) => {
                let gb = facts
                    .total_memory_bytes
                    .map(|bytes| format_gb_label(locale, bytes))
                    .unwrap_or_else(|| "8".to_owned());
                strings(
                    locale,
                    "journal.window.sol.link.fit.tight.low.ram",
                    [("gb", &gb)],
                )
            }
            None => String::new(),
        },
        LocalFitBand::Blocked => {
            let blocked_row = report
                .checks
                .iter()
                .find(|check| {
                    matches!(check.name, "platform" | "gpu" | "memory")
                        && check.severity == Severity::Blocked
                })
                .map(|check| check.name);
            match blocked_row {
                Some("memory") => {
                    if let Some(total) = facts.total_memory_bytes {
                        let gb = format_gb_label(locale, total);
                        strings(
                            locale,
                            "journal.window.sol.link.fit.blocked.mac.memory",
                            [("gb", &gb)],
                        )
                    } else {
                        text(locale, "journal.window.sol.link.fit.blocked.platform")
                    }
                }
                Some("gpu") => {
                    if let Some(vram) = facts.gpu_memory_bytes {
                        let gb = format_gb_label(locale, vram);
                        strings(
                            locale,
                            "journal.window.sol.link.fit.blocked.gpu.memory",
                            [("gb", &gb)],
                        )
                    } else {
                        text(locale, "journal.window.sol.link.fit.blocked.gpu.absent")
                    }
                }
                _ => text(locale, "journal.window.sol.link.fit.blocked.platform"),
            }
        }
    }
}

fn thinking_copy_pointer_string(locale: &str, pointer: &str) -> String {
    localized_thinking_copy_payload(locale)
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The thinking page's own owner copy for the refusal this row predicts.
fn local_unavailable_reason(row: &str, locale: &str) -> String {
    let pointer = match row {
        "gpu" => "/local_recovery/states/gpu_memory_insufficient/reason",
        "memory" => "/local_install/memory_failed",
        _ => "/local_recovery/states/unsupported/reason",
    };
    thinking_copy_pointer_string(locale, pointer)
}

pub(crate) fn injected_init_html(locale: &str) -> String {
    let locale = packaged_locale(Some(locale));
    let copy = solstone_core_thinking_copy::localized_setup_copy(
        &solstone_core_thinking_copy::current_setup_facts(),
        locale,
    );
    let serialized = serde_json::to_string(&copy)
        .unwrap_or_default()
        .replace('<', "\\u003c");
    const TARGET: &str = "<script type=\"application/json\" id=\"setup-copy-bootstrap\"></script>";
    const CATALOG_MARKER: &str = "<!-- setup-locale-catalog -->";
    const HEADER_MARKER: &str = "/* setup-locale-header */";
    assert!(
        INIT_HTML.contains(CATALOG_MARKER),
        "init.html must carry the locale catalog injection marker"
    );
    let replacement = format!(
        "<script type=\"application/json\" id=\"setup-copy-bootstrap\">{serialized}</script>"
    );
    let page = INIT_HTML.replace(TARGET, &replacement);
    if locale == ENGLISH {
        return page.replace(CATALOG_MARKER, "").replace(HEADER_MARKER, "");
    }
    let locale_script = format!("<script src=\"/static/journal-catalog/{locale}.js\"></script>");
    let page = page.replace(CATALOG_MARKER, &locale_script).replace(
        HEADER_MARKER,
        "opts.headers = new Headers(opts.headers); opts.headers.set('X-Solstone-Locale', document.documentElement.lang);",
    );
    page.replacen(
        "<html lang=\"en\">",
        &format!("<html lang=\"{locale}\">"),
        1,
    )
}

async fn init(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if recovery_paused(&state.journal_root) {
        return Html(
            injected_init_html(locale)
                .replace("<body>", "<body data-recovery=\"pending\">")
                .replace(
                    "<section id=\"setup-recovery\" hidden",
                    "<section id=\"setup-recovery\"",
                ),
        )
        .into_response();
    }
    let config = match load_mutation_base(&state.journal_root) {
        Ok(base) => base.config,
        Err(_) => return corrupt_config(locale),
    };
    if setup_is_complete(&config) {
        let mut response = StatusCode::FOUND.into_response();
        response
            .headers_mut()
            .insert(LOCATION, HeaderValue::from_static("/"));
        return response;
    }
    Html(injected_init_html(locale)).into_response()
}

async fn init_mark(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = refuse_recovery_mutation(locale, &state.journal_root) {
        return response;
    }
    match establish::ensure_mark_snapshot(&state.journal_root) {
        Ok(snapshot) => Json(MarkResponse {
            mark: snapshot.render,
            locked: snapshot.state == establish::MarkState::Locked,
            availability: if snapshot.state == establish::MarkState::Locked {
                "ready"
            } else {
                "candidate"
            },
            proposal_id: snapshot.proposal_id,
        })
        .into_response(),
        Err(error) => establish_error(locale, error),
    }
}

async fn init_mark_regenerate(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = refuse_recovery_mutation(locale, &state.journal_root) {
        return response;
    }
    match establish::regenerate_proposal(&state.journal_root) {
        Ok(candidate) => match jid_from_spki(candidate.spki_der()) {
            Ok(instance_id) => match mark_from_jid(&instance_id) {
                Ok(mark) => Json(MarkResponse {
                    mark: Some(mark.to_render_spec()),
                    locked: false,
                    availability: "candidate",
                    proposal_id: Some(instance_id),
                })
                .into_response(),
                Err(error) => establish_error(locale, EstablishError::Mark(error)),
            },
            Err(error) => establish_error(locale, EstablishError::Ca(error)),
        },
        Err(EstablishError::AlreadyLocked) => error_envelope(
            "invalid_operation_for_state",
            text(locale, "journal.setup.refusal.bad.request"),
            text(locale, "journal.setup.refusal.journal.id.already.locked"),
            StatusCode::BAD_REQUEST,
        )
        .into_response(),
        Err(error) => establish_error(locale, error),
    }
}

#[derive(Deserialize)]
struct MarkLockRequest {
    proposal_id: Option<String>,
}

async fn init_mark_lock(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = refuse_recovery_mutation(locale, &state.journal_root) {
        return response;
    }
    let req: MarkLockRequest = match serde_json::from_slice(&body) {
        Ok(req) => req,
        Err(_) => {
            return error_envelope(
                "invalid_request",
                text(locale, "journal.setup.refusal.bad.request"),
                text(locale, "journal.setup.refusal.malformed.lock.request"),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let Some(proposal_id) = req.proposal_id.filter(|s| !s.trim().is_empty()) else {
        return error_envelope(
            "proposal_required",
            text(locale, "journal.setup.refusal.bad.request"),
            text(locale, "journal.setup.refusal.proposal.id.is.required"),
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    };
    match establish::commit_proposal(&state.journal_root, &proposal_id) {
        Ok(link_state) => match mark_from_jid(&link_state.instance_id) {
            Ok(mark) => Json(MarkResponse {
                mark: Some(mark.to_render_spec()),
                locked: true,
                availability: "ready",
                proposal_id: Some(link_state.instance_id),
            })
            .into_response(),
            Err(_) => Json(MarkResponse {
                mark: None,
                locked: true,
                availability: "unavailable",
                proposal_id: Some(link_state.instance_id),
            })
            .into_response(),
        },
        Err(EstablishError::ProposalConflict) => error_envelope(
            "proposal_conflict",
            text(locale, "journal.setup.refusal.conflict"),
            text(locale, "journal.setup.refusal.identity.proposal.conflict"),
            StatusCode::CONFLICT,
        )
        .into_response(),
        Err(error) => establish_error(locale, error),
    }
}

#[derive(Deserialize)]
struct SetupActionRequest {
    action: Option<String>,
    proposal_id: Option<String>,
    name: Option<String>,
    choice: Option<String>,
    attempt_id: Option<String>,
    timezone: Option<String>,
    language: Option<String>,
}

fn owner_name_choice_error(error: OwnerNameError) -> ChoiceError {
    match error {
        OwnerNameError::Empty => (
            "owner_name_required",
            "journal.setup.name.error.required",
            StatusCode::BAD_REQUEST,
        ),
        OwnerNameError::PathShaped => (
            "owner_name_path",
            "journal.setup.name.error.path",
            StatusCode::BAD_REQUEST,
        ),
        OwnerNameError::ControlChars => (
            "owner_name_invalid",
            "journal.setup.name.error.invalid",
            StatusCode::BAD_REQUEST,
        ),
        OwnerNameError::Placeholder => (
            "owner_name_placeholder",
            "journal.setup.name.error.placeholder",
            StatusCode::BAD_REQUEST,
        ),
    }
}

fn write_confirmed_owner_name(
    config: &mut Map<String, Value>,
    name: &str,
    preferred: &str,
) -> bool {
    let mut changed = false;
    let identity = object_mut(config, "identity");
    for (key, value) in [("name", name), ("preferred", preferred)] {
        let next = Value::String(value.to_owned());
        if identity.get(key) != Some(&next) {
            identity.insert(key.to_owned(), next);
            changed = true;
        }
    }
    let setup = object_mut(config, "setup");
    if setup.get("name_confirmed") != Some(&Value::Bool(true)) {
        setup.insert("name_confirmed".to_owned(), Value::Bool(true));
        changed = true;
    }
    changed
}

fn apply_finalize_owner_name(
    config: &mut Map<String, Value>,
    name: Option<&str>,
    preferred: Option<&str>,
) -> Result<bool, ChoiceError> {
    match (name, preferred) {
        (Some(name), Some(preferred)) => Ok(write_confirmed_owner_name(config, name, preferred)),
        (Some(single), None) | (None, Some(single)) => {
            Ok(write_confirmed_owner_name(config, single, single))
        }
        (None, None) => normalize_valid_owner_identity_in_config(config),
    }
}

fn stamp_setup_completion(
    config: &mut Map<String, Value>,
    timezone: Option<&str>,
    setup_locale: &str,
) -> bool {
    let mut changed = false;
    if let Some(tz) = timezone {
        let identity = object_mut(config, "identity");
        let next = json!(tz);
        if identity.get("timezone") != Some(&next) {
            identity.insert("timezone".to_owned(), next);
            changed = true;
        }
    }
    changed |= record_setup_language(config, setup_locale);
    let completed_at = json!(now_ms());
    let setup = object_mut(config, "setup");
    if setup.get("completed_at") != Some(&completed_at) {
        setup.insert("completed_at".to_owned(), completed_at);
        changed = true;
    }
    changed
}

fn require_committed_identity(locale: &str, journal_root: &Path) -> Option<Response> {
    match establish::load_committed(journal_root) {
        Ok(Some(_)) => None,
        Ok(None) => Some(
            error_envelope(
                "identity_not_locked",
                text(locale, "journal.setup.refusal.bad.request"),
                text(
                    locale,
                    "journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish",
                ),
                StatusCode::BAD_REQUEST,
            )
            .into_response(),
        ),
        Err(error) => Some(establish_error(locale, error)),
    }
}

fn sync_setup_owner_principal(
    journal_root: &Path,
    locale: &str,
    previous_names: &[String],
    previous_emails: &[String],
) -> Option<Response> {
    solstone_core_entity::sync_configured_principal(journal_root, previous_names, previous_emails)
        .err()
        .map(|error| {
            log::warn!("setup owner identity failed: {error}");
            error_envelope(
                "owner_identity_failed",
                text(locale, "journal.setup.refusal.internal.server.error"),
                text(locale, "journal.setup.refusal.owner.identity.failed"),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response()
        })
}

fn normalize_valid_owner_identity_in_config(
    config: &mut Map<String, Value>,
) -> Result<bool, ChoiceError> {
    let Some(fallback) = suggested_owner_name_from_config(config) else {
        return Err(owner_name_choice_error(OwnerNameError::Empty));
    };
    let identity = object_mut(config, "identity");
    let mut changed = false;
    for key in ["name", "preferred"] {
        let valid = identity
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|raw| validate_owner_name(raw).is_ok());
        if !valid {
            identity.insert(key.to_owned(), Value::String(fallback.clone()));
            changed = true;
        }
    }
    Ok(changed)
}

fn resolve_setup_language<'a>(
    requested: Option<&str>,
    fallback_locale: &'a str,
    packaged: &[&'static str],
) -> &'a str {
    requested
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|raw| solstone_core_journal_config::negotiate_locale(Some(raw), packaged))
        .unwrap_or(fallback_locale)
}

fn resolve_local_provider_update(
    config: &Map<String, Value>,
) -> Result<(), (&'static str, &'static str, StatusCode)> {
    if solstone_core_local::endpoint::confidential_provisioned(config) {
        return Err((
            "invalid_operation_for_state",
            "journal.window.thinking.status.text.turn.off.confidential.processing.first.then",
            StatusCode::BAD_REQUEST,
        ));
    }
    if solstone_core_local::endpoint::endpoint_configured(config) {
        return Err((
            "invalid_operation_for_state",
            "journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model",
            StatusCode::BAD_REQUEST,
        ));
    }
    Ok(())
}

type ChoiceError = (&'static str, &'static str, StatusCode);

fn setup_status_label(locale: &str, status: StatusCode) -> String {
    let id = match status {
        StatusCode::BAD_REQUEST => "journal.setup.refusal.bad.request",
        StatusCode::CONFLICT => "journal.setup.refusal.conflict",
        StatusCode::INTERNAL_SERVER_ERROR => "journal.setup.refusal.internal.server.error",
        _ => return status.canonical_reason().unwrap_or("Error").to_owned(),
    };
    text(locale, id)
}

fn choice_error(locale: &str, error: ChoiceError) -> Response {
    error_envelope(
        error.0,
        setup_status_label(locale, error.2),
        text(locale, error.1),
        error.2,
    )
    .into_response()
}

/// Called only while the journal config authority is held. An unchanged choice
/// is a replay, not permission to restart a cancelled job or replace settings.
fn transition_thinking_choice(
    config: &mut Map<String, Value>,
    choice: &str,
    local_available: bool,
) -> Result<(bool, bool), ChoiceError> {
    if !finalize_config_sections_are_objects(config) {
        return Err((
            "corrupt_config",
            "journal.setup.refusal.your.journal.settings.could.not.be.read",
            StatusCode::INTERNAL_SERVER_ERROR,
        ));
    }
    if setup_is_complete(config) {
        return Ok((false, false));
    }
    let previous = nested_string(config, "setup", "thinking_choice");
    if choice == "local" {
        if previous == choice {
            return Ok((false, false));
        }
        if !local_available {
            return Err((
                "local_unavailable",
                "journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer",
                StatusCode::BAD_REQUEST,
            ));
        }
        resolve_local_provider_update(config)?;
        let selected = local_provider_val();
        object_mut(config, "providers").insert("active".into(), selected.clone());
        let setup = object_mut(config, "setup");
        setup.insert("thinking_choice".into(), json!(choice));
        setup.insert("thinking_selection".into(), selected);
        return Ok((true, true));
    }
    let mut changed = previous != choice;
    let active = nested_value(config, "providers", "active");
    let selection = nested_value(config, "setup", "thinking_selection");
    if selection.is_some() && active == selection {
        object_mut(config, "providers").remove("active");
        changed = true;
    }
    let setup = object_mut(config, "setup");
    changed |= setup.remove("thinking_selection").is_some();
    if previous != choice {
        setup.insert("thinking_choice".into(), json!(choice));
    }
    Ok((changed, false))
}

/// Retry may repair the unfinished setup selection, but never reactivate an
/// intention superseded while the capability probe was in flight.
fn admit_thinking_retry(config: &mut Map<String, Value>) -> Result<bool, ChoiceError> {
    if !finalize_config_sections_are_objects(config) {
        return Err((
            "corrupt_config",
            "journal.setup.refusal.your.journal.settings.could.not.be.read",
            StatusCode::INTERNAL_SERVER_ERROR,
        ));
    }
    if nested_string(config, "setup", "thinking_choice") != "local" {
        return Err((
            "thinking_choice_changed",
            "journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again",
            StatusCode::CONFLICT,
        ));
    }
    let local = local_provider_val();
    let active = nested_value(config, "providers", "active");
    let selected = nested_value(config, "setup", "thinking_selection");
    if active.as_ref() == Some(&local) && selected.as_ref() == Some(&local) {
        resolve_local_provider_update(config)?;
        return Ok(false);
    }
    if setup_is_complete(config) || active.is_some() || selected.is_some() {
        return Err((
            "thinking_choice_changed",
            "journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use",
            StatusCode::CONFLICT,
        ));
    }
    resolve_local_provider_update(config)?;
    object_mut(config, "providers").insert("active".into(), local.clone());
    object_mut(config, "setup").insert("thinking_selection".into(), local);
    Ok(true)
}

async fn init_action(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = refuse_recovery_mutation(locale, &state.journal_root) {
        return response;
    }
    let req: SetupActionRequest = match serde_json::from_slice(&body) {
        Ok(req) => req,
        Err(_) => {
            return error_envelope(
                "invalid_request",
                text(locale, "journal.setup.refusal.bad.request"),
                text(locale, "journal.setup.refusal.malformed.json.request"),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let Some(action) = req.action.as_deref() else {
        return error_envelope(
            "invalid_operation_for_state",
            text(locale, "journal.setup.refusal.bad.request"),
            text(locale, "journal.setup.refusal.action.is.required"),
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    };

    let setup_language = resolve_setup_language(
        req.language.as_deref(),
        locale,
        solstone_core_journal_config::packaged_locales(),
    );

    match action {
        "save_name" => {
            let valid_name = match validate_owner_name(req.name.as_deref().unwrap_or("")) {
                Ok(name) => name,
                Err(error) => return choice_error(locale, owner_name_choice_error(error)),
            };
            prepare_speech(&state, setup_language, &headers).await;
            let mutation = mutate_journal_config(
                &state.journal_root,
                solstone_core_journal_config_write::LockOptions::default(),
                |config| {
                    if !finalize_config_sections_are_objects(config) {
                        return JournalConfigMutation {
                            changed: false,
                            value: Err((
                                "corrupt_config",
                                "journal.setup.refusal.your.journal.settings.could.not.be.read",
                                StatusCode::INTERNAL_SERVER_ERROR,
                            )),
                        };
                    }
                    if setup_is_complete(config) {
                        return JournalConfigMutation {
                            changed: false,
                            value: Ok(()),
                        };
                    }
                    let changed = write_confirmed_owner_name(config, &valid_name, &valid_name);
                    JournalConfigMutation {
                        changed,
                        value: Ok(()),
                    }
                },
            );
            match mutation {
                Ok(transaction) => {
                    if let Err(error) = transaction.value {
                        return choice_error(locale, error);
                    }
                }
                Err(error) => return config_error(locale, error),
            }
        }
        "commit_mark" => {
            let Some(proposal_id) = req.proposal_id.filter(|s| !s.trim().is_empty()) else {
                return error_envelope(
                    "proposal_required",
                    text(locale, "journal.setup.refusal.bad.request"),
                    text(locale, "journal.setup.refusal.proposal.id.is.required"),
                    StatusCode::BAD_REQUEST,
                )
                .into_response();
            };
            prepare_speech(&state, setup_language, &headers).await;
            match establish::commit_proposal(&state.journal_root, &proposal_id) {
                Ok(_) => {}
                Err(EstablishError::ProposalConflict) => {
                    return error_envelope(
                        "proposal_conflict",
                        text(locale, "journal.setup.refusal.conflict"),
                        text(locale, "journal.setup.refusal.identity.proposal.conflict"),
                        StatusCode::CONFLICT,
                    )
                    .into_response();
                }
                Err(error) => return establish_error(locale, error),
            }
        }
        "regenerate_mark" => match establish::regenerate_proposal(&state.journal_root) {
            Ok(_) => {}
            Err(EstablishError::AlreadyLocked) => {
                return error_envelope(
                    "invalid_operation_for_state",
                    text(locale, "journal.setup.refusal.bad.request"),
                    text(locale, "journal.setup.refusal.journal.id.already.locked"),
                    StatusCode::BAD_REQUEST,
                )
                .into_response();
            }
            Err(error) => return establish_error(locale, error),
        },
        "save_thinking" => {
            let Some(choice) = req.choice.as_deref() else {
                return error_envelope(
                    "invalid_config_value",
                    text(locale, "journal.setup.refusal.bad.request"),
                    text(locale, "journal.setup.refusal.choice.is.required"),
                    StatusCode::BAD_REQUEST,
                )
                .into_response();
            };
            if !matches!(choice, "local" | "byo" | "spp" | "later") {
                return error_envelope(
                    "invalid_config_value",
                    text(locale, "journal.setup.refusal.bad.request"),
                    text(locale, "journal.setup.refusal.unknown.thinking.choice"),
                    StatusCode::BAD_REQUEST,
                )
                .into_response();
            }

            prepare_speech(&state, setup_language, &headers).await;
            let local_available = choice != "local"
                || compute_local_capability(&state.journal_root)
                    .await
                    .admits_local();
            let mutation = mutate_journal_config(
                &state.journal_root,
                solstone_core_journal_config_write::LockOptions::default(),
                |config| match transition_thinking_choice(config, choice, local_available) {
                    Ok((changed, start)) => JournalConfigMutation {
                        changed,
                        value: Ok(start),
                    },
                    Err(error) => JournalConfigMutation {
                        changed: false,
                        value: Err(error),
                    },
                },
            );
            let (changed, start) = match mutation {
                Ok(transaction) => match transaction.value {
                    Ok(start) => (transaction.changed, start),
                    Err(error) => return choice_error(locale, error),
                },
                Err(error) => return config_error(locale, error),
            };
            if start {
                let journal = state.journal_root.clone();
                let host = state.host.clone();
                match tokio::task::spawn_blocking(move || {
                    host.start_local_for_locale(&journal, locale)
                })
                .await
                {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => {
                        return error_envelope(
                            "start_failed",
                            text(
                                locale,
                                "journal.setup.refusal.thinking.download.could.not.start",
                            ),
                            &error,
                            StatusCode::SERVICE_UNAVAILABLE,
                        )
                        .into_response();
                    }
                    Err(error) => {
                        log::warn!("setup thinking start worker failed: {error}");
                        return error_envelope(
                            "start_failed",
                            text(
                                locale,
                                "journal.setup.refusal.thinking.download.could.not.start",
                            ),
                            text(
                                locale,
                                "journal.setup.refusal.thinking.download.could.not.start",
                            ),
                            StatusCode::SERVICE_UNAVAILABLE,
                        )
                        .into_response();
                    }
                }
            }
            // After the download has started, so the check sees it under way.
            if changed {
                let journal = state.journal_root.clone();
                let host = state.host.clone();
                let _ = tokio::task::spawn_blocking(move || host.refresh_brain(&journal)).await;
            }
        }
        "start_thinking_download" => {
            let base = match load_mutation_base(&state.journal_root) {
                Ok(base) => base.config,
                Err(_) => return corrupt_config(locale),
            };
            if nested_string(&base, "setup", "thinking_choice") != "local" {
                return choice_error(
                    locale,
                    (
                        "thinking_choice_required",
                        "journal.setup.refusal.choose.local.thinking.before.starting.its.download",
                        StatusCode::BAD_REQUEST,
                    ),
                );
            }
            if !compute_local_capability(&state.journal_root)
                .await
                .admits_local()
            {
                return choice_error(
                    locale,
                    (
                        "local_unavailable",
                        "journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer",
                        StatusCode::BAD_REQUEST,
                    ),
                );
            }
            let mutation = mutate_journal_config(
                &state.journal_root,
                solstone_core_journal_config_write::LockOptions::default(),
                |config| match admit_thinking_retry(config) {
                    Ok(changed) => JournalConfigMutation {
                        changed,
                        value: Ok(()),
                    },
                    Err(error) => JournalConfigMutation {
                        changed: false,
                        value: Err(error),
                    },
                },
            );
            match mutation {
                Ok(transaction) => {
                    if let Err(error) = transaction.value {
                        return choice_error(locale, error);
                    }
                }
                Err(error) => return config_error(locale, error),
            }
            let journal = state.journal_root.clone();
            let host = state.host.clone();
            match tokio::task::spawn_blocking(move || host.start_local_for_locale(&journal, locale))
                .await
            {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    return error_envelope(
                        "start_failed",
                        text(
                            locale,
                            "journal.setup.refusal.thinking.download.could.not.start",
                        ),
                        &error,
                        StatusCode::SERVICE_UNAVAILABLE,
                    )
                    .into_response();
                }
                Err(error) => {
                    log::warn!("setup thinking start worker failed: {error}");
                    return error_envelope(
                        "start_failed",
                        text(
                            locale,
                            "journal.setup.refusal.thinking.download.could.not.start",
                        ),
                        text(
                            locale,
                            "journal.setup.refusal.thinking.download.could.not.start",
                        ),
                        StatusCode::SERVICE_UNAVAILABLE,
                    )
                    .into_response();
                }
            }
        }
        "cancel_thinking_download" => {
            let Some(attempt_id) = req.attempt_id.filter(|s| !s.trim().is_empty()) else {
                return error_envelope(
                    "attempt_required",
                    text(locale, "journal.setup.refusal.bad.request"),
                    text(locale, "journal.setup.refusal.attempt.id.is.required"),
                    StatusCode::BAD_REQUEST,
                )
                .into_response();
            };
            let journal = state.journal_root.clone();
            let host = state.host.clone();
            let attempt = attempt_id.clone();
            let cancel_res = tokio::task::spawn_blocking(move || {
                host.cancel_local_for_locale(&journal, &attempt, locale)
            })
            .await;
            match cancel_res {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    return error_envelope(
                        "cancel_failed",
                        text(locale, "journal.setup.refusal.bad.request"),
                        &err,
                        StatusCode::BAD_REQUEST,
                    )
                    .into_response();
                }
                Err(err) => {
                    log::warn!("setup thinking cancel worker failed: {err}");
                    return error_envelope(
                        "cancel_failed",
                        text(locale, "journal.setup.refusal.internal.server.error"),
                        text(locale, "journal.setup.refusal.internal.server.error"),
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                    .into_response();
                }
            }
        }
        "retry_speech_download" => {
            let journal = state.journal_root.clone();
            let host = state.host.clone();
            let retry_res =
                tokio::task::spawn_blocking(move || host.retry_speech_for_locale(&journal, locale))
                    .await;
            match retry_res {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    let status = match err.code {
                        "speech_package_unavailable" => StatusCode::CONFLICT,
                        "speech_admission_pending" => StatusCode::SERVICE_UNAVAILABLE,
                        _ => StatusCode::BAD_REQUEST,
                    };
                    let (message, detail) = err.presentation(locale);
                    return error_envelope(err.code, message, detail, status).into_response();
                }
                Err(err) => {
                    log::warn!("setup speech retry worker failed: {err}");
                    return error_envelope(
                        "retry_failed",
                        text(locale, "journal.window.health.visible.text.retry.failed"),
                        text(locale, "journal.window.health.visible.text.retry.failed"),
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                    .into_response();
                }
            }
        }
        "finalize" => {
            let valid_name = match req.name.as_deref() {
                Some(raw) => match validate_owner_name(raw) {
                    Ok(name) => Some(name),
                    Err(error) => return choice_error(locale, owner_name_choice_error(error)),
                },
                None => None,
            };
            let mut valid_tz = None;
            if let Some(tz) = req.timezone.filter(|s| !s.trim().is_empty()) {
                if solstone_core_journal_config::parse_zone(&tz).is_none() {
                    return error_envelope(
                        "invalid_config_value",
                        text(locale, "journal.setup.refusal.bad.request"),
                        text(locale, "journal.setup.refusal.invalid.timezone"),
                        StatusCode::BAD_REQUEST,
                    )
                    .into_response();
                }
                valid_tz = Some(tz);
            }

            if let Some(response) = require_committed_identity(locale, &state.journal_root) {
                return response;
            }

            let base_config = match load_mutation_base(&state.journal_root) {
                Ok(base) => base.config,
                Err(_) => return corrupt_config(locale),
            };
            if !setup_is_complete(&base_config) {
                let saved_choice = nested_string(&base_config, "setup", "thinking_choice");
                if !matches!(saved_choice.as_str(), "local" | "byo" | "spp" | "later") {
                    return error_envelope(
                        "thinking_choice_required",
                        text(locale, "journal.setup.refusal.bad.request"),
                        text(locale, "journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish"),
                        StatusCode::BAD_REQUEST,
                    )
                    .into_response();
                }
                if valid_name.is_none() && suggested_owner_name_from_config(&base_config).is_none()
                {
                    return choice_error(locale, owner_name_choice_error(OwnerNameError::Empty));
                }
            }

            prepare_speech(&state, setup_language, &headers).await;
            let mutation = mutate_journal_config(
                &state.journal_root,
                solstone_core_journal_config_write::LockOptions::default(),
                |config| {
                    if !finalize_config_sections_are_objects(config) {
                        return JournalConfigMutation {
                            changed: false,
                            value: Err((
                                "corrupt_config",
                                "journal.setup.refusal.your.journal.settings.could.not.be.read",
                                StatusCode::INTERNAL_SERVER_ERROR,
                            )),
                        };
                    }
                    let previous =
                        solstone_core_entity::extract_identity_names_and_emails_from_config(Some(
                            config,
                        ));
                    if setup_is_complete(config) {
                        return JournalConfigMutation {
                            changed: false,
                            value: Ok((false, previous)),
                        };
                    }
                    let choice = nested_string(config, "setup", "thinking_choice");
                    if !matches!(choice.as_str(), "local" | "byo" | "spp" | "later") {
                        return JournalConfigMutation {
                            changed: false,
                            value: Err((
                                "thinking_choice_required",
                                "journal.setup.refusal.choose.thinking.before.finishing.setup",
                                StatusCode::BAD_REQUEST,
                            )),
                        };
                    }
                    if let Err(error) =
                        apply_finalize_owner_name(config, valid_name.as_deref(), None)
                    {
                        return JournalConfigMutation {
                            changed: false,
                            value: Err(error),
                        };
                    }
                    stamp_setup_completion(config, valid_tz.as_deref(), setup_language);
                    JournalConfigMutation {
                        changed: true,
                        value: Ok((true, previous)),
                    }
                },
            );
            let (previous_names, previous_emails) = match mutation {
                Ok(transaction) => match transaction.value {
                    Ok((finished, previous)) => {
                        if finished {
                            settle_speech(&state).await;
                        }
                        previous
                    }
                    Err(error) => return choice_error(locale, error),
                },
                Err(error) => return config_error(locale, error),
            };
            // Finishing setup here is the same step as `/init/finalize`, so it
            // makes the owner's person from their configured name the same way.
            if let Some(response) = sync_setup_owner_principal(
                &state.journal_root,
                locale,
                &previous_names,
                &previous_emails,
            ) {
                return response;
            }
        }
        _ => {
            return error_envelope(
                "invalid_operation_for_state",
                text(locale, "journal.setup.refusal.bad.request"),
                text(locale, "journal.setup.refusal.unknown.action"),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    }

    let config = match load_mutation_base(&state.journal_root) {
        Ok(base) => base.config,
        Err(_) => return corrupt_config(locale),
    };
    match build_setup_state(&state, &config, locale).await {
        Ok(state_resp) => Json(state_resp).into_response(),
        Err(err_resp) => err_resp,
    }
}

/// Ask the host for what this journal's speech needs, before setup saves the step that was sent.
/// It changes nothing once setup is complete, and setup goes on if it fails.
async fn prepare_speech(state: &LinkHttpState, setup_language: &str, headers: &HeaderMap) {
    if load_mutation_base(&state.journal_root).is_ok_and(|base| setup_is_complete(&base.config)) {
        return;
    }
    let languages = headers
        .get(axum::http::header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .map(solstone_core_journal_config::computer_languages::accept_language_tags)
        .unwrap_or_default();
    let host = state.host.clone();
    let journal = state.journal_root.clone();
    let setup_language = setup_language.to_owned();
    let asked = tokio::task::spawn_blocking(move || {
        host.prepare_speech(&journal, &setup_language, &languages);
    })
    .await;
    if let Err(error) = asked {
        log::warn!("setup speech worker failed: {error}");
    }
}

async fn settle_speech(state: &LinkHttpState) {
    let host = state.host.clone();
    let journal = state.journal_root.clone();
    let told = tokio::task::spawn_blocking(move || host.settle_speech(&journal)).await;
    if let Err(error) = told {
        log::warn!("setup speech worker failed: {error}");
    }
}

async fn init_finalize(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    if let Some(response) = refuse_recovery_mutation(locale, &state.journal_root) {
        return response;
    }
    if let Some(response) = require_committed_identity(locale, &state.journal_root) {
        return response;
    }

    let request = match serde_json::from_slice::<FinalizeRequest>(&body) {
        Ok(req) => req,
        Err(_) => {
            return error_envelope(
                "invalid_request",
                text(locale, "journal.setup.refusal.bad.request"),
                text(locale, "journal.setup.refusal.malformed.json.request"),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };

    let lane_str = request
        .lane
        .as_ref()
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let choice = match lane_str {
        "" | "defer" | "later" => "later",
        "local" => "local",
        "byo" => "byo",
        "confidential" => "spp",
        _ => return invalid_lane(locale),
    };

    let retention_mode = request
        .retention_mode
        .as_ref()
        .and_then(Value::as_str)
        .unwrap_or("keep")
        .to_owned();
    let retention_days = request.retention_days.as_ref().and_then(Value::as_i64);
    if retention_mode == "days" && !retention_days.is_some_and(|days| days > 0) {
        return error_envelope(
            "invalid_config_value",
            text(locale, "journal.setup.refusal.bad.request"),
            text(
                locale,
                "journal.setup.refusal.retention.days.must.be.a.positive.integer",
            ),
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    }

    let parsed_name = match request.name.as_ref() {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => match validate_owner_name(raw) {
            Ok(valid) => Some(valid),
            Err(error) => return choice_error(locale, owner_name_choice_error(error)),
        },
        Some(_) => {
            return choice_error(
                locale,
                owner_name_choice_error(OwnerNameError::ControlChars),
            );
        }
    };
    let parsed_preferred = match request.preferred.as_ref() {
        None | Some(Value::Null) => None,
        Some(Value::String(raw)) => match validate_owner_name(raw) {
            Ok(valid) => Some(valid),
            Err(error) => return choice_error(locale, owner_name_choice_error(error)),
        },
        Some(_) => {
            return choice_error(
                locale,
                owner_name_choice_error(OwnerNameError::ControlChars),
            );
        }
    };

    let config = match materialize_config(&state.journal_root) {
        Ok(config) => config,
        Err(error) => return config_error(locale, error),
    };
    if let Some(response) = invalid_finalize_config_sections(locale, &config) {
        return response;
    }

    let completed_at_existing = setup_is_complete(&config);
    if !completed_at_existing
        && parsed_name.is_none()
        && parsed_preferred.is_none()
        && suggested_owner_name_from_config(&config).is_none()
    {
        return choice_error(locale, owner_name_choice_error(OwnerNameError::Empty));
    }

    let local_available = if !completed_at_existing && choice == "local" {
        compute_local_capability(&state.journal_root)
            .await
            .admits_local()
    } else {
        false
    };

    prepare_speech(&state, locale, &headers).await;
    let result = mutate_journal_config(
        &state.journal_root,
        solstone_core_journal_config_write::LockOptions::default(),
        |config| {
            if !finalize_config_sections_are_objects(config) {
                return JournalConfigMutation {
                    changed: false,
                    value: Err((
                        "corrupt_config",
                        "journal.setup.refusal.your.journal.settings.could.not.be.read",
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )),
                };
            }
            let previous =
                solstone_core_entity::extract_identity_names_and_emails_from_config(Some(config));
            if setup_is_complete(config) {
                return JournalConfigMutation {
                    changed: false,
                    value: Ok((false, false, previous)),
                };
            }
            let (mut changed, start_local) =
                match transition_thinking_choice(config, choice, local_available) {
                    Ok(transition) => transition,
                    Err(error) => {
                        return JournalConfigMutation {
                            changed: false,
                            value: Err(error),
                        };
                    }
                };
            let convey = object_mut(config, "convey");
            if convey.remove("allow_network_access").is_some() {
                changed = true;
            }
            match apply_finalize_owner_name(
                config,
                parsed_name.as_deref(),
                parsed_preferred.as_deref(),
            ) {
                Ok(updated) => changed |= updated,
                Err(error) => {
                    return JournalConfigMutation {
                        changed: false,
                        value: Err(error),
                    };
                }
            }
            let valid_tz = request
                .timezone
                .as_ref()
                .and_then(Value::as_str)
                .filter(|text| {
                    !text.is_empty() && solstone_core_journal_config::parse_zone(text).is_some()
                });
            changed |= stamp_setup_completion(config, valid_tz, locale);
            let retention = object_mut(config, "retention");
            for (key, value) in [
                ("raw_media", Value::String(retention_mode)),
                (
                    "raw_media_days",
                    retention_days.map_or(Value::Null, |days| json!(days)),
                ),
            ] {
                if retention.get(key) != Some(&value) {
                    retention.insert(key.to_owned(), value);
                    changed = true;
                }
            }
            JournalConfigMutation {
                changed,
                value: Ok((true, start_local, previous)),
            }
        },
    );
    let (wrote_first_completion, should_start_local, (previous_names, previous_emails)) =
        match result {
            Ok(transaction) => match transaction.value {
                Ok(first) => first,
                Err(error) => return choice_error(locale, error),
            },
            Err(error) => return config_error(locale, error),
        };

    if wrote_first_completion {
        settle_speech(&state).await;
    }
    if wrote_first_completion && should_start_local {
        let journal = state.journal_root.clone();
        let host = state.host.clone();
        let start_res =
            tokio::task::spawn_blocking(move || host.start_local_for_locale(&journal, locale))
                .await;
        if let Err(err) = &start_res {
            log::warn!("setup local thinking start worker failed: {err}");
            let detail = text(
                locale,
                "journal.setup.refusal.thinking.download.could.not.start",
            );
            return error_envelope(
                "start_failed",
                text(locale, "journal.setup.refusal.internal.server.error"),
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response();
        }
        // Setup still finishes: Thinking shows the download that didn't start.
        if let Ok(Err(error)) = start_res {
            log::warn!("setup local thinking download did not start: {error}");
        }
    }

    if let Some(response) = sync_setup_owner_principal(
        &state.journal_root,
        locale,
        &previous_names,
        &previous_emails,
    ) {
        return response;
    }

    let redirect = state.host.opens_on(&state.journal_root).to_owned();

    Json(FinalizeResponse {
        success: true,
        redirect,
        warnings: [],
    })
    .into_response()
}

const RECOVERY_STATUS_DETAIL: &str =
    "journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use";
const RECOVERY_RETRY_DETAIL: &str = "journal.setup.refusal.retry.continues.the.same.backup.restore";
const RECOVERY_FINALIZE_DETAIL: &str =
    "journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup";

/// The host's answer when it holds no keys to the storage and was sent none.
const RESTORE_STORAGE_NEEDED: &str = "restore_storage_needed";

fn recovery_paused(journal: &Path) -> bool {
    solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(journal)
}

fn recovery_projection(locale: &str, journal: &Path, host: &dyn SetupHost) -> Option<Response> {
    let read =
        solstone_core_journal_io::whole_journal_restore::read_whole_journal_restore_record(journal);
    let (state, record, problem) = match read {
        Ok(None) if !recovery_paused(journal) => return None,
        Ok(None) => ("waiting", None, None),
        Ok(Some(record)) => ("pending", Some(record), None),
        Err(problem) => ("unavailable", None, Some(problem)),
    };
    Some(recovery_state_response(
        locale,
        state,
        record.as_ref(),
        problem,
        host.recovery_in_progress(journal),
        journal,
    ))
}

/// Whether the journal holds the owner's keys to the storage a stopped restore
/// copies from. During setup it never does: any there came with the copy, as the
/// backup held them. Hosted storage has none to enter.
fn restore_storage_saved(
    journal: &Path,
    source: &solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource,
) -> bool {
    use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource;
    let WholeJournalRestoreSource::Byo {
        repository,
        backend,
    } = source
    else {
        return true;
    };
    if init_restore_begun(journal) {
        return false;
    }
    load_mutation_base(journal).is_ok_and(|base| {
        let saved = &base.config["backup"]["destination"];
        saved["repository"] == json!(repository)
            && saved["backend"] == json!(backend)
            && saved["credentials"]
                .as_object()
                .is_some_and(|keys| !keys.is_empty())
    })
}

fn recovery_state_response(
    locale: &str,
    state: &'static str,
    record: Option<&solstone_core_journal_io::whole_journal_restore::WholeJournalRestore>,
    problem: Option<String>,
    active: Option<bool>,
    journal: &Path,
) -> Response {
    Json(json!({
        "schema": "solstone.setup-state.v1",
        "journal_ready": false,
        "done": false,
        "recovery": state,
        "error_text": problem,
        "detail": text(locale, RECOVERY_STATUS_DETAIL),
        "in_progress": active,
        "source": record.map(|record| &record.source),
        "snapshot_id": record.map(|record| &record.snapshot_id),
        "subtree": record.map(|record| &record.subtree),
        "storage_saved": record.map(|record| restore_storage_saved(journal, &record.source)),
        "init_restore": init_restore_begun(journal),
    }))
    .into_response()
}

fn init_restore_begun(journal: &Path) -> bool {
    journal
        .join(solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE)
        .exists()
}

fn refuse_recovery_mutation(locale: &str, journal: &Path) -> Option<Response> {
    recovery_paused(journal).then(|| {
        error_envelope(
            "restore_pending",
            text(locale, RECOVERY_FINALIZE_DETAIL),
            text(
                locale,
                "journal.setup.refusal.whole.journal.restore.is.pending",
            ),
            StatusCode::CONFLICT,
        )
        .into_response()
    })
}

fn init_not_found(locale: &str, _basis: &AccessBasis) -> Response {
    error_envelope(
        "not_found",
        text(locale, "journal.setup.refusal.not.found"),
        "",
        StatusCode::NOT_FOUND,
    )
    .into_response()
}

fn recovery_open_or_local(locale: &str, basis: &AccessBasis, journal: &Path) -> Option<Response> {
    if !is_local(basis) {
        return Some(init_local_only(locale));
    }
    if !recovery_paused(journal) {
        return Some(init_not_found(locale, basis));
    }
    None
}

async fn recovery_status(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = recovery_open_or_local(locale, &basis, &state.journal_root) {
        return response;
    }
    let in_progress = state.host.recovery_in_progress(&state.journal_root);
    match solstone_core_journal_io::whole_journal_restore::read_whole_journal_restore_record(
        &state.journal_root,
    ) {
        Ok(Some(record)) => Json(json!({
            "recovery": "pending",
            "detail": text(locale, RECOVERY_STATUS_DETAIL),
            "retry_detail": text(locale, RECOVERY_RETRY_DETAIL),
            "in_progress": in_progress,
            "snapshot_id": record.snapshot_id,
            "subtree": record.subtree,
            "source": record.source,
        }))
        .into_response(),
        Err(problem) => Json(json!({
            "recovery": "unavailable",
            "error_text": problem,
            "detail": text(locale, RECOVERY_STATUS_DETAIL),
            "in_progress": in_progress,
        }))
        .into_response(),
        Ok(None) => recovery_state_response(
            locale,
            "waiting",
            None,
            None,
            in_progress,
            &state.journal_root,
        ),
    }
}

async fn recovery_retry(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = recovery_open_or_local(locale, &basis, &state.journal_root) {
        return response;
    }
    use solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreReadiness;
    if !matches!(
        solstone_core_journal_io::whole_journal_restore::read_whole_journal_restore(
            &state.journal_root
        ),
        WholeJournalRestoreReadiness::Pending(_)
    ) {
        return error_envelope(
            "restore_pending",
            text(locale, RECOVERY_STATUS_DETAIL),
            "whole-journal restore record is unavailable",
            StatusCode::CONFLICT,
        )
        .into_response();
    }
    let journal = state.journal_root.clone();
    let host = state.host.clone();
    let retry =
        tokio::task::spawn_blocking(move || host.recover_whole_journal(&journal, &body)).await;
    match retry {
        Ok(Ok(())) => Json(json!({
            "accepted": true,
            "detail": text(locale, RECOVERY_RETRY_DETAIL),
        }))
        .into_response(),
        Ok(Err(refusal)) if refusal.reason == RESTORE_STORAGE_NEEDED => error_envelope(
            RESTORE_STORAGE_NEEDED,
            text(locale, "journal.setup.recovery.credentials.incomplete"),
            "",
            StatusCode::CONFLICT,
        )
        .into_response(),
        Ok(Err(refusal)) => (
            StatusCode::CONFLICT,
            Json(json!({
                "error": text(locale, "journal.setup.refusal.the.restore.didn.t.complete"),
                "reason_code": "restore_failed",
                "detail": refusal.reason,
                "error_text": refusal.error_text,
                "guidance": refusal.guidance.map(|id| text(locale, id)),
            })),
        )
            .into_response(),
        Err(error) => {
            log::warn!("setup restore worker failed: {error}");
            error_envelope(
                "restore_failed",
                text(locale, "journal.setup.refusal.the.restore.didn.t.complete"),
                text(locale, "journal.setup.refusal.the.restore.didn.t.complete"),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response()
        }
    }
}

/// Restoring from a backup during setup. Local only, and never once setup has
/// finished, except to read how a restore already running is going.
async fn init_restore_api(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
    axum::extract::Path(op): axum::extract::Path<String>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if !is_local(&basis) {
        return init_local_only(locale);
    }
    let config = match load_mutation_base(&state.journal_root) {
        Ok(base) => base.config,
        Err(_) => return corrupt_config(locale),
    };
    if setup_is_complete(&config) && !recovery_paused(&state.journal_root) && op != "status" {
        return init_not_found(locale, &basis);
    }
    state.host.init_restore(&state.journal_root, op, body).await
}

async fn recovery_stop(
    locale: Option<Extension<ResponseLocale>>,
    Extension(basis): Extension<AccessBasis>,
    State(state): State<LinkHttpState>,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = recovery_open_or_local(locale, &basis, &state.journal_root) {
        return response;
    }
    let journal = state.journal_root.clone();
    let host = state.host.clone();
    let stop = tokio::task::spawn_blocking(move || host.stop_for_recovery(&journal)).await;
    match stop {
        Ok(Ok(())) => Json(json!({"stopped": true})).into_response(),
        Ok(Err(error)) => error_envelope(
            "restore_stop_failed",
            text(locale, RECOVERY_STATUS_DETAIL),
            error,
            StatusCode::CONFLICT,
        )
        .into_response(),
        Err(error) => {
            log::warn!("setup restore stop worker failed: {error}");
            error_envelope(
                "restore_stop_failed",
                text(locale, RECOVERY_STATUS_DETAIL),
                text(locale, RECOVERY_STATUS_DETAIL),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response()
        }
    }
}

fn is_local(basis: &AccessBasis) -> bool {
    require_access(basis) && matches!(basis, AccessBasis::Localhost)
}

fn init_local_only(locale: &str) -> Response {
    error_envelope(
        "init_local_only",
        text(locale, "journal.setup.refusal.forbidden"),
        text(locale, INIT_LOCAL_ONLY_DETAIL),
        StatusCode::FORBIDDEN,
    )
    .into_response()
}

fn materialize_config(journal_root: &Path) -> Result<Map<String, Value>, ConfigMutationError> {
    mutate_journal_config(
        journal_root,
        solstone_core_journal_config_write::LockOptions::default(),
        |config| JournalConfigMutation {
            changed: false,
            value: config.clone(),
        },
    )
    .map(|transaction| transaction.value)
}

fn record_setup_language(config: &mut Map<String, Value>, locale: &str) -> bool {
    if locale == ENGLISH {
        return false;
    }
    let existing = config
        .get("identity")
        .and_then(Value::as_object)
        .and_then(|identity| identity.get(IDENTITY_LANGUAGE_KEY));
    let unset = match existing {
        None | Some(Value::Null) => true,
        Some(Value::String(value)) => value.trim().is_empty(),
        Some(_) => false,
    };
    if !unset {
        return false;
    }
    object_mut(config, "identity").insert(
        IDENTITY_LANGUAGE_KEY.to_owned(),
        Value::String(locale.to_owned()),
    );
    true
}

fn invalid_finalize_config_sections(locale: &str, config: &Map<String, Value>) -> Option<Response> {
    (!finalize_config_sections_are_objects(config)).then(|| corrupt_config(locale))
}

fn finalize_config_sections_are_objects(config: &Map<String, Value>) -> bool {
    ["convey", "identity", "setup", "retention", "providers"]
        .into_iter()
        .all(|key| config.get(key).is_none_or(Value::is_object))
}

fn nested_string(config: &Map<String, Value>, section: &str, key: &str) -> String {
    nested_value(config, section, key)
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn nested_value(config: &Map<String, Value>, section: &str, key: &str) -> Option<Value> {
    config
        .get(section)
        .and_then(Value::as_object)
        .and_then(|object| object.get(key))
        .cloned()
}

fn object_mut<'a>(config: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    let value = config
        .entry(key.to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    value
        .as_object_mut()
        .expect("finalize config sections are validated before mutation")
}

fn setup_is_complete(config: &Map<String, Value>) -> bool {
    nested_value(config, "setup", "completed_at")
        .and_then(|value| value.as_f64())
        .is_some_and(|completed_at| completed_at > 0.0)
}

fn invalid_lane(locale: &str) -> Response {
    error_envelope(
        "invalid_request_value",
        text(locale, "journal.setup.refusal.bad.request"),
        text(
            locale,
            "journal.setup.refusal.lane.must.be.one.of.byo.confidential.local",
        ),
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn config_error(locale: &str, error: ConfigMutationError) -> Response {
    match error {
        ConfigMutationError::Lock(_) => error_envelope(
            "config_busy",
            text(locale, "journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again"),
            text(locale, "journal.setup.refusal.settings.lock.unavailable"),
            StatusCode::SERVICE_UNAVAILABLE,
        )
        .into_response(),
        ConfigMutationError::Load(_) => corrupt_config(locale),
        ConfigMutationError::Write(_) => error_envelope(
            "config_write_failed",
            text(locale, "journal.window.shell.pin.error.save"),
            text(locale, "journal.setup.refusal.settings.write.failed"),
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

fn corrupt_config(locale: &str) -> Response {
    error_envelope(
        "corrupt_config",
        text(locale, "journal.window.shell.settings.read.failed"),
        text(locale, "journal.setup.refusal.settings.read.failed"),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn establish_error(locale: &str, error: EstablishError) -> Response {
    log::warn!("setup journal identity failed: {error}");
    error_envelope(
        "link_identity_error",
        text(
            locale,
            "journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up",
        ),
        error.presentation(locale),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(i64::MAX)
}

#[cfg(all(test, not(feature = "full-tests")))]
mod access_tests {
    use super::is_local;
    use solstone_core_convey_http::identity::{AccessBasis, Carrier};

    #[test]
    fn local_gate_accepts_localhost_and_refuses_pairing_peers() {
        assert!(is_local(&AccessBasis::Localhost));
        assert!(!is_local(&AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }));
    }
}

#[cfg(test)]
mod bundled_choice_tests {
    use super::*;

    fn config(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    const TURN_OFF_CONFIDENTIAL: &str =
        "journal.window.thinking.status.text.turn.off.confidential.processing.first.then";
    const CLEAR_ENDPOINT: &str =
        "journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model";

    #[test]
    fn setup_refuses_the_bundled_model_over_what_is_already_saved() {
        let endpoint = json!({"endpoint_url": "http://127.0.0.1:9", "served_model_id": "served"});
        let blank = json!({"endpoint_url": "http://127.0.0.1:9", "served_model_id": " "});
        let empty = json!({"endpoint_url": "", "served_model_id": ""});
        for (name, local, services, refusal) in [
            (
                "both",
                &endpoint,
                json!({"confidential": {}}),
                Some(TURN_OFF_CONFIDENTIAL),
            ),
            (
                "confidential beside a blank model",
                &blank,
                json!({"confidential": {}}),
                Some(TURN_OFF_CONFIDENTIAL),
            ),
            ("an endpoint", &endpoint, json!({}), Some(CLEAR_ENDPOINT)),
            ("a blank model", &blank, json!({}), None),
            ("empty fields", &empty, json!({}), None),
        ] {
            let expected = refusal.map(|message| {
                (
                    "invalid_operation_for_state",
                    message,
                    StatusCode::BAD_REQUEST,
                )
            });

            // A first choice of the bundled model.
            let before = config(json!({"providers": {"local": local}, "services": services}));
            let mut after = before.clone();
            let chosen = transition_thinking_choice(&mut after, "local", true);
            // `(true, true)` is a new choice that starts setup, not a replay.
            assert_eq!(
                chosen,
                expected.map_or(Ok((true, true)), Err),
                "{name}: choose"
            );
            assert_eq!(after == before, expected.is_some(), "{name}: choose");

            // Trying again asks in two places: once when the bundled model is
            // already selected, and once before it selects it.
            let selection = local_provider_val();
            for saved in [false, true] {
                let mut before = before.clone();
                object_mut(&mut before, "setup").insert("thinking_choice".into(), json!("local"));
                if saved {
                    object_mut(&mut before, "providers").insert("active".into(), selection.clone());
                    object_mut(&mut before, "setup")
                        .insert("thinking_selection".into(), selection.clone());
                }
                let mut after = before.clone();
                let retried = admit_thinking_retry(&mut after);
                assert_eq!(
                    retried,
                    expected.map_or(Ok(!saved), Err),
                    "{name}: retry, saved {saved}"
                );
                assert_eq!(
                    after == before,
                    saved || expected.is_some(),
                    "{name}: retry, saved {saved}"
                );
            }
        }
    }
}

#[cfg(test)]
mod local_capability_tests {
    use super::{ENGLISH, LocalCapabilityResponse};
    use solstone_core_check::CheckReport;
    use solstone_core_check::{
        CheckInputs, DiskInput, MemoryInput, NvidiaInput, PlatformInput, RfdetrCheckInput,
        VulkanInput, build_check_report,
    };

    const GIB: u64 = 1024 * 1024 * 1024;

    fn local_capability(report: &CheckReport) -> LocalCapabilityResponse {
        super::local_capability(report, ENGLISH)
    }

    fn inputs(os: &str, arch: &str, memory_bytes: Option<u64>) -> CheckInputs {
        CheckInputs {
            platform: PlatformInput {
                os: os.into(),
                os_version: "x".into(),
                arch: arch.into(),
            },
            memory: MemoryInput {
                total_bytes: memory_bytes,
                available_bytes: memory_bytes,
            },
            disk: DiskInput::Ok {
                free_bytes: 100 * GIB,
            },
            journal_path: "/journal".into(),
            nvidia: NvidiaInput {
                detected: false,
                vram_mib: None,
                tiering_memory_mib: None,
                memory_source: "unavailable".into(),
            },
            vulkan: VulkanInput {
                probe_ok: true,
                devices: vec![],
            },
            render_nodes_present_but_inaccessible: false,
            gpu_evaluation_error: None,
            version: "x".into(),
            ced: None,
            rfdetr: RfdetrCheckInput::Omit,
            vulkan_device_index: None,
            local_backend: None,
            bundled_local_selected_or_planned: true,
        }
    }

    fn linux_with_nvidia(vram_mib: Option<u64>) -> CheckInputs {
        let mut inputs = inputs("Linux", "x86_64", Some(32 * GIB));
        inputs.nvidia = NvidiaInput {
            detected: true,
            vram_mib,
            tiering_memory_mib: vram_mib,
            memory_source: "nvidia_vram".into(),
        };
        inputs
    }

    #[test]
    fn a_mac_below_the_memory_bar_is_refused_with_a_reason() {
        let capability = local_capability(&build_check_report(&inputs(
            "Darwin",
            "arm64",
            Some(8 * GIB),
        )));
        assert_eq!(capability.overall, "blocked");
        assert!(!capability.local_admitted);
        assert_eq!(capability.checks.len(), 1);
        assert_eq!(capability.checks[0].name, "local");
        assert_eq!(capability.checks[0].severity, "blocked");
        assert_eq!(capability.checks[0].reason_code, "memory");
        assert!(!capability.checks[0].detail.is_empty());
        let ok_report = local_capability(&build_check_report(&inputs(
            "Darwin",
            "arm64",
            Some(32 * GIB),
        )));
        assert_eq!(ok_report.overall, "ok");
        assert!(ok_report.local_admitted);
    }

    #[test]
    fn a_gpu_below_the_memory_bar_is_refused_with_a_reason() {
        let capability = local_capability(&build_check_report(&linux_with_nvidia(Some(4096))));
        assert_eq!(capability.overall, "blocked");
        assert!(!capability.local_admitted);
        assert_eq!(capability.checks.len(), 1);
        assert_eq!(capability.checks[0].name, "local");
        assert_eq!(capability.checks[0].severity, "blocked");
        assert_eq!(capability.checks[0].reason_code, "gpu");
        assert!(!capability.checks[0].detail.is_empty());
        let ok_report = local_capability(&build_check_report(&linux_with_nvidia(Some(12 * 1024))));
        assert_eq!(ok_report.overall, "ok");
        assert!(ok_report.local_admitted);
    }

    #[test]
    fn a_host_without_a_hardware_gpu_is_refused() {
        let capability = local_capability(&build_check_report(&inputs(
            "Linux",
            "x86_64",
            Some(32 * GIB),
        )));
        assert_eq!(capability.overall, "blocked");
        assert!(!capability.local_admitted);
        assert_eq!(capability.checks.len(), 1);
        assert_eq!(capability.checks[0].name, "local");
        assert_eq!(capability.checks[0].severity, "blocked");
        assert_eq!(capability.checks[0].reason_code, "gpu");
        assert!(!capability.checks[0].detail.is_empty());
    }

    #[test]
    fn an_unsupported_platform_is_refused_with_a_reason() {
        let capability = local_capability(&build_check_report(&inputs(
            "Darwin",
            "x86_64",
            Some(32 * GIB),
        )));
        assert_eq!(capability.overall, "blocked");
        assert!(!capability.local_admitted);
        assert_eq!(capability.checks.len(), 1);
        assert_eq!(capability.checks[0].name, "local");
        assert_eq!(capability.checks[0].severity, "blocked");
        assert_eq!(capability.checks[0].reason_code, "platform");
        assert!(!capability.checks[0].detail.is_empty());
    }

    #[test]
    fn unreadable_hardware_stays_unknown() {
        let linux_report = build_check_report(&linux_with_nvidia(None));
        let raw_detail = linux_report
            .checks
            .iter()
            .find(|c| c.name == "gpu")
            .map(|c| c.detail.as_str())
            .unwrap_or("");
        let linux_unknown = local_capability(&linux_report);
        assert_eq!(linux_unknown.overall, "unknown");
        assert!(linux_unknown.local_admitted);
        assert_eq!(linux_unknown.checks.len(), 1);
        assert!(!linux_unknown.checks[0].detail.is_empty());
        assert_ne!(linux_unknown.checks[0].detail, raw_detail);
        let darwin_unknown =
            local_capability(&build_check_report(&inputs("Darwin", "arm64", None)));
        assert_eq!(darwin_unknown.overall, "unknown");
        assert!(darwin_unknown.local_admitted);
        assert!(darwin_unknown.checks.is_empty());

        let mut win_inputs = inputs("Windows", "x86_64", Some(32 * GIB));
        win_inputs.vulkan.probe_ok = false;
        let win_unknown = local_capability(&build_check_report(&win_inputs));
        assert_eq!(win_unknown.overall, "unknown");
        assert!(!win_unknown.local_admitted);
    }
}

#[cfg(test)]
mod recovery_route_tests {
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    use axum::body::{Body, Bytes, to_bytes};
    use axum::http::{Method, Request, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::{Extension, Json};
    use serde_json::{Value, json};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier};
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreReadiness, WholeJournalRestoreSource, read_whole_journal_restore,
    };
    use tower::ServiceExt;

    use super::{
        NoopSetupHost, SetupDownloads, SetupHost, SetupProgressError, SetupRetryError,
        init_router_with_host,
    };

    #[cfg(unix)]
    use solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore;

    const SNAPSHOT: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    struct RecordingHost {
        events: Mutex<Vec<&'static str>>,
        body: Mutex<Vec<u8>>,
    }

    impl SetupHost for RecordingHost {
        fn start_local(&self, journal: &Path) -> Result<(), String> {
            NoopSetupHost.start_local(journal)
        }

        fn cancel_local(&self, journal: &Path, attempt_id: &str) -> Result<(), String> {
            NoopSetupHost.cancel_local(journal, attempt_id)
        }

        fn retry_speech(&self, journal: &Path) -> Result<(), SetupRetryError> {
            NoopSetupHost.retry_speech(journal)
        }

        fn project_downloads(&self, journal: &Path) -> Result<SetupDownloads, SetupProgressError> {
            NoopSetupHost.project_downloads(journal)
        }

        fn thinking_download_bytes(&self, journal: &Path) -> Option<u64> {
            NoopSetupHost.thinking_download_bytes(journal)
        }

        fn catalog_facts(&self) -> super::SetupCatalogFacts {
            NoopSetupHost.catalog_facts()
        }

        fn recover_whole_journal(
            &self,
            _: &Path,
            body: &[u8],
        ) -> Result<(), super::RecoveryRefusal> {
            self.events.lock().expect("events").push("retry");
            *self.body.lock().expect("body") = body.to_vec();
            if String::from_utf8_lossy(body).contains("without storage") {
                return Err(super::RESTORE_STORAGE_NEEDED.into());
            }
            Ok(())
        }

        fn stop_for_recovery(&self, _: &Path) -> Result<(), String> {
            self.events.lock().expect("events").push("stop");
            Ok(())
        }

        fn init_restore<'a>(
            &'a self,
            _: &'a Path,
            _: String,
            _: Bytes,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send + 'a>> {
            self.events.lock().expect("events").push("restore");
            Box::pin(async { Json(json!({})).into_response() })
        }
    }

    fn publish(journal: &Path) {
        #[cfg(unix)]
        publish_whole_journal_restore(
            journal,
            &WholeJournalRestoreSource::Byo {
                repository: "repo".into(),
                backend: "s3".into(),
            },
            SNAPSHOT,
            "/journal",
        )
        .expect("obligation");
        #[cfg(windows)]
        {
            // Seed reader state independently of the Unix mobile writer.
            use solstone_core_journal_io::whole_journal_restore::{
                WholeJournalRestore, WholeJournalRestoreReadiness, read_whole_journal_restore,
            };
            let bound = solstone_core_journal_io::JournalRoot::open(journal).unwrap();
            let record = WholeJournalRestore {
                settings_lineage: Vec::new(),
                v: 1,
                attempt: 1,
                root: bound.canonical_path().to_string_lossy().into_owned(),
                root_identity: bound.identity().observation_id(),
                source: WholeJournalRestoreSource::Byo {
                    repository: "repo".into(),
                    backend: "s3".into(),
                },
                snapshot_id: SNAPSHOT.into(),
                subtree: "/journal".into(),
            };
            std::fs::create_dir_all(journal.join("health")).unwrap();
            std::fs::write(
                journal.join("health").join("whole-journal-restore.json"),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
            assert!(matches!(
                read_whole_journal_restore(journal),
                WholeJournalRestoreReadiness::Pending(_)
            ));
        }
    }

    fn config_bytes(journal: &Path) -> Option<Vec<u8>> {
        std::fs::read(journal.join("config/journal.json")).ok()
    }

    async fn call(
        journal: &Path,
        host: Arc<dyn SetupHost>,
        basis: AccessBasis,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value, Option<String>) {
        let (body, content_type) = if let Some(body) = body {
            (Body::from(body.to_string()), Some("application/json"))
        } else {
            (Body::empty(), None)
        };
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(content_type) = content_type {
            builder = builder.header("content-type", content_type);
        }
        let response = init_router_with_host(journal, host)
            .layer(Extension(basis))
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, content_type)
    }

    #[tokio::test]
    async fn init_cli_wire_contract_transitions_unavailable_to_proposed_to_locked_and_done() {
        let journal = tempfile::tempdir().expect("journal");
        let host: Arc<dyn SetupHost> = Arc::new(NoopSetupHost);

        // Cold journal: read-only state reports "unavailable" with null proposal/render.
        let (st, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/state",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["done"], false);
        assert_eq!(body["mark"]["state"], "unavailable");
        assert!(body["mark"]["proposal_id"].is_null());
        assert!(body["mark"]["render"].is_null());

        // GET /init/mark creates the initial candidate proposal.
        let (st, mark_body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/mark",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mark_body}");
        assert_eq!(mark_body["availability"], "candidate");
        assert_eq!(mark_body["locked"], false);
        let proposal_id = mark_body["proposal_id"]
            .as_str()
            .expect("proposal_id")
            .to_owned();
        assert!(
            solstone_core_sol_client::mark_text::spoken_mark_from_render_value(&mark_body["mark"])
                .is_some()
        );

        // Subsequent GET /init/api/state reports "proposed" with canonical render spec.
        let (st, proposed_state, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/state",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{proposed_state}");
        assert_eq!(proposed_state["mark"]["state"], "proposed");
        assert_eq!(proposed_state["mark"]["proposal_id"], proposal_id);
        assert!(
            solstone_core_sol_client::mark_text::spoken_mark_from_render_value(
                &proposed_state["mark"]["render"]
            )
            .is_some()
        );

        // Save name, lock mark, save thinking choice, and finalize.
        let (st, named_body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/action",
            Some(json!({"action": "save_name", "name": "Ada"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{named_body}");
        assert_eq!(named_body["identity"]["name"], "Ada");
        assert_eq!(named_body["identity"]["confirmed"], true);

        let (st, locked_body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/action",
            Some(json!({"action": "commit_mark", "proposal_id": proposal_id})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{locked_body}");
        assert_eq!(locked_body["mark"]["state"], "locked");

        let (st, think_body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/action",
            Some(json!({"action": "save_thinking", "choice": "later"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{think_body}");
        assert_eq!(think_body["thinking"]["saved"], true);
        assert_eq!(think_body["thinking"]["choice"], "later");

        let (st, final_body, _) = call(
            journal.path(),
            host,
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/action",
            Some(json!({"action": "finalize"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{final_body}");
        assert_eq!(final_body["done"], true);
    }

    #[tokio::test]
    async fn a_stopped_restore_says_whether_its_storage_has_to_be_entered_again() {
        let journal = tempfile::tempdir().expect("journal");
        publish(journal.path());
        let host = Arc::new(RecordingHost {
            events: Mutex::new(vec![]),
            body: Mutex::new(vec![]),
        });
        let state = || {
            call(
                journal.path(),
                host.clone(),
                AccessBasis::Localhost,
                Method::GET,
                "/init/api/state",
                None,
            )
        };
        assert_eq!(state().await.1["storage_saved"], false);
        for (repository, saved) in [("another", false), ("repo", true)] {
            std::fs::create_dir_all(journal.path().join("config")).unwrap();
            let config = json!({"backup": {"destination": {
                "repository": repository, "backend": "s3",
                "credentials": {"access_key_id": "made-up", "secret_access_key": "made-up"},
            }}});
            std::fs::write(
                journal.path().join("config/journal.json"),
                config.to_string(),
            )
            .unwrap();
            let body = state().await.1;
            assert_eq!(body["storage_saved"], saved, "{repository}");
            assert!(!body.to_string().contains("made-up"));
        }
        // During setup, those keys came with the copy.
        let marker = journal
            .path()
            .join(solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE);
        std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
        std::fs::write(marker, b"{}").unwrap();
        assert_eq!(state().await.1["storage_saved"], false);
        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/recovery/retry",
            Some(json!({"recovery_key": "without storage"})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], super::RESTORE_STORAGE_NEEDED);
    }

    #[tokio::test]
    async fn pending_restore_keeps_local_recovery_and_does_not_materialize_config() {
        let journal = tempfile::tempdir().expect("journal");
        publish(journal.path());
        let host = Arc::new(RecordingHost {
            events: Mutex::new(vec![]),
            body: Mutex::new(vec![]),
        });
        let peer = AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        };

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            peer,
            Method::GET,
            "/init/api/recovery",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["reason_code"], "init_local_only");
        assert!(config_bytes(journal.path()).is_none());

        let (status, _body, content_type) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(content_type.unwrap().starts_with("text/html"));
        assert!(config_bytes(journal.path()).is_none());

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/state",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["journal_ready"], false);
        assert_eq!(body["done"], false);
        assert_eq!(body["recovery"], "pending");
        assert!(config_bytes(journal.path()).is_none());

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/recovery",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["recovery"], "pending");
        assert!(body["error_text"].is_null());
        assert_eq!(body["snapshot_id"], SNAPSHOT);
        assert_eq!(body["subtree"], "/journal");
        assert_eq!(body["source"]["kind"], "byo");
        assert_eq!(body["source"]["repository"], "repo");

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/finalize",
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "restore_pending");
        assert!(config_bytes(journal.path()).is_none());

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/action",
            Some(json!({"action":"save_thinking","choice":"later"})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "restore_pending");
        assert!(config_bytes(journal.path()).is_none());

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/recovery/retry",
            Some(json!({"snapshot_id": SNAPSHOT})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["accepted"], true);
        assert_eq!(host.events.lock().unwrap().as_slice(), ["retry"]);
        assert!(
            host.body
                .lock()
                .unwrap()
                .windows(SNAPSHOT.len())
                .any(|window| window == SNAPSHOT.as_bytes())
        );
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));

        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/recovery/stop",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["stopped"], true);
        assert_eq!(host.events.lock().unwrap().as_slice(), ["retry", "stop"]);
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
    }

    #[tokio::test]
    async fn restoring_during_setup_is_local_and_ends_when_setup_does() {
        let journal = tempfile::tempdir().expect("journal");
        let host = Arc::new(NoopSetupHost);
        let reach = |basis| {
            call(
                journal.path(),
                host.clone(),
                basis,
                Method::POST,
                "/init/api/restore/find",
                Some(json!({})),
            )
        };
        let (status, _, _) = reach(AccessBasis::Localhost).await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "reaches the host, which has no restore"
        );

        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":5}}"#,
        )
        .unwrap();
        let (status, body, _) = reach(AccessBasis::Localhost).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_ne!(
            body["reason_code"], "restore_unavailable",
            "a finished journal refuses first"
        );
    }

    #[tokio::test]
    async fn every_setup_restore_step_refuses_anything_but_this_computer() {
        let journal = tempfile::tempdir().expect("journal");
        let host = Arc::new(RecordingHost {
            events: Mutex::new(vec![]),
            body: Mutex::new(vec![]),
        });
        let linked = |carrier| AccessBasis::LinkedDevice {
            carrier,
            cid: format!("sha256:{}", "a".repeat(64))
                .as_str()
                .try_into()
                .expect("cid"),
            leaf_spki: vec![],
        };
        for op in [
            "find",
            "start",
            "status",
            "abandon",
            "hosted/prepare",
            "hosted/key",
            "hosted/arm",
            "hosted/activate",
            "hosted/cancel",
            "hosted/backups",
            "hosted/choose",
        ] {
            let reach = |basis| {
                let uri = format!("/init/api/restore/{op}");
                let (journal, host) = (journal.path(), host.clone());
                async move { call(journal, host, basis, Method::POST, &uri, Some(json!({}))).await }
            };
            for basis in [
                linked(Carrier::Direct),
                linked(Carrier::ViaSpl),
                AccessBasis::PairingPeer {
                    carrier: Carrier::Direct,
                },
                AccessBasis::PairingPeer {
                    carrier: Carrier::ViaSpl,
                },
            ] {
                let (status, body, _) = reach(basis.clone()).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{op} {basis:?}");
                assert_eq!(body["reason_code"], "init_local_only", "{op} {basis:?}");
                assert!(host.events.lock().unwrap().is_empty(), "{op} {basis:?}");
            }
            let (status, _, _) = reach(AccessBasis::Localhost).await;
            assert_eq!(status, StatusCode::OK, "{op}");
            assert_eq!(host.events.lock().unwrap().drain(..).count(), 1, "{op}");
        }
    }

    #[tokio::test]
    async fn corrupt_config_stays_corrupt_and_open_recovery_is_not_found() {
        let journal = tempfile::tempdir().expect("journal");
        let host = Arc::new(NoopSetupHost);
        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/recovery",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "not_found");

        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(journal.path().join("config/journal.json"), b"{").unwrap();
        publish(journal.path());
        std::fs::write(
            journal.path().join("health/whole-journal-restore.json"),
            b"{",
        )
        .unwrap();
        let (status, body, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/state",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["recovery"], "unavailable");
        assert!(body["error_text"].is_string());
        assert_eq!(body["journal_ready"], false);
        let (_, recovery, _) = call(
            journal.path(),
            host.clone(),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/recovery",
            None,
        )
        .await;
        assert_eq!(recovery["recovery"], "unavailable");
        assert_eq!(recovery["error_text"], body["error_text"]);
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            b"{"
        );
        assert_eq!(
            std::fs::read(journal.path().join("health/whole-journal-restore.json")).unwrap(),
            b"{"
        );

        let (status, body, _) = call(
            journal.path(),
            host,
            AccessBasis::Localhost,
            Method::POST,
            "/init/api/recovery/retry",
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "restore_pending");
        assert_eq!(
            std::fs::read(journal.path().join("config/journal.json")).unwrap(),
            b"{"
        );
        assert_eq!(
            std::fs::read(journal.path().join("health/whole-journal-restore.json")).unwrap(),
            b"{"
        );
    }

    #[tokio::test]
    async fn an_in_process_restore_hold_is_not_ready_before_its_record_exists() {
        use solstone_core_journal_io::whole_journal_restore::{
            hold_target_for_restore, release_target_for_restore,
        };
        let journal = tempfile::tempdir().unwrap();
        hold_target_for_restore(journal.path());
        let (status, body, _) = call(
            journal.path(),
            Arc::new(NoopSetupHost),
            AccessBasis::Localhost,
            Method::GET,
            "/init/api/state",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["journal_ready"], false);
        assert_eq!(body["done"], false);
        assert_eq!(body["recovery"], "waiting");
        assert!(config_bytes(journal.path()).is_none());
        release_target_for_restore(journal.path());
    }

    #[test]
    fn local_capability_projects_tight_blocked_and_comfortable_fit_bands() {
        use solstone_core_check::{
            CheckInputs, DiskInput, MemoryInput, NvidiaInput, PlatformInput, RfdetrCheckInput,
            VulkanInput, build_check_report,
        };

        const GIB: u64 = 1024 * 1024 * 1024;
        let base_mac = |total_gib: u64, avail_gib: u64| CheckInputs {
            platform: PlatformInput {
                os: "Darwin".into(),
                os_version: "15.0".into(),
                arch: "arm64".into(),
            },
            memory: MemoryInput {
                total_bytes: Some(total_gib * GIB),
                available_bytes: Some(avail_gib * GIB),
            },
            disk: DiskInput::Ok {
                free_bytes: 100 * GIB,
            },
            journal_path: "/tmp/j".into(),
            nvidia: NvidiaInput {
                detected: false,
                vram_mib: None,
                tiering_memory_mib: None,
                memory_source: "unavailable".into(),
            },
            vulkan: VulkanInput {
                probe_ok: false,
                devices: Vec::new(),
            },
            render_nodes_present_but_inaccessible: false,
            gpu_evaluation_error: None,
            version: "0.1.0".into(),
            ced: None,
            rfdetr: RfdetrCheckInput::Omit,
            vulkan_device_index: None,
            local_backend: None,
            bundled_local_selected_or_planned: false,
        };

        // 16 GB Apple Silicon Mac -> tight, recommends byo, fit_summary cites 16 GB.
        let mac_16 = base_mac(16, 10);
        let cap_16 =
            super::local_capability_with_facts(&mac_16, &build_check_report(&mac_16), "en-US");
        assert_eq!(cap_16.fit_band, "tight");
        assert_eq!(cap_16.recommended_choice, "byo");
        assert!(
            cap_16.fit_summary.contains("16 GB"),
            "expected 16 GB in fit_summary: {:?}",
            cap_16.fit_summary
        );

        // 8 GB Apple Silicon Mac -> blocked, recommends byo, fit_summary cites 8 GB.
        let mac_8 = base_mac(8, 4);
        let cap_8 =
            super::local_capability_with_facts(&mac_8, &build_check_report(&mac_8), "en-US");
        assert_eq!(cap_8.fit_band, "blocked");
        assert_eq!(cap_8.recommended_choice, "byo");
        assert!(
            cap_8.fit_summary.contains("8 GB"),
            "expected 8 GB in fit_summary: {:?}",
            cap_8.fit_summary
        );

        // 24 GB Apple Silicon Mac -> comfortable, recommends local, empty fit_summary.
        let mac_24 = base_mac(24, 18);
        let cap_24 =
            super::local_capability_with_facts(&mac_24, &build_check_report(&mac_24), "en-US");
        assert_eq!(cap_24.fit_band, "comfortable");
        assert_eq!(cap_24.recommended_choice, "local");
        assert!(cap_24.fit_summary.is_empty());

        // Unknown hardware readiness -> "later" where local stays admitted (mac/linux),
        // "byo" where local is not admitted (windows or failed probe).
        assert_eq!(
            super::LocalCapabilityResponse::simple("unknown", true, Vec::new()).recommended_choice,
            "later"
        );
        assert_eq!(
            super::LocalCapabilityResponse::simple("unrecognized", true, Vec::new())
                .recommended_choice,
            "later"
        );
        assert_eq!(
            super::LocalCapabilityResponse::simple("unknown", false, Vec::new()).recommended_choice,
            "byo"
        );

        let mut mac_unknown = base_mac(24, 18);
        mac_unknown.memory.total_bytes = None;
        mac_unknown.memory.available_bytes = None;
        let cap_mac_unknown = super::local_capability_with_facts(
            &mac_unknown,
            &build_check_report(&mac_unknown),
            "en-US",
        );
        assert_eq!(cap_mac_unknown.fit_band, "unknown");
        assert!(cap_mac_unknown.local_admitted);
        assert_eq!(cap_mac_unknown.recommended_choice, "later");

        let mut linux_unknown = base_mac(32, 24);
        linux_unknown.platform = PlatformInput {
            os: "Linux".into(),
            os_version: "6.8".into(),
            arch: "x86_64".into(),
        };
        linux_unknown.nvidia.detected = true;
        let cap_linux_unknown = super::local_capability_with_facts(
            &linux_unknown,
            &build_check_report(&linux_unknown),
            "en-US",
        );
        assert_eq!(cap_linux_unknown.fit_band, "unknown");
        assert!(cap_linux_unknown.local_admitted);
        assert_eq!(cap_linux_unknown.recommended_choice, "later");

        let mut win_unknown = base_mac(32, 24);
        win_unknown.platform = PlatformInput {
            os: "Windows".into(),
            os_version: "10.0".into(),
            arch: "x86_64".into(),
        };
        let cap_win_unknown = super::local_capability_with_facts(
            &win_unknown,
            &build_check_report(&win_unknown),
            "en-US",
        );
        assert_eq!(cap_win_unknown.fit_band, "unknown");
        assert!(!cap_win_unknown.local_admitted);
        assert_eq!(cap_win_unknown.recommended_choice, "byo");
    }

    #[tokio::test]
    async fn setup_finalize_records_non_english_language_and_keeps_english_config_unchanged() {
        use solstone_core_convey_http::coalesce::ResponseLocale;

        let lock_mark = |journal: std::path::PathBuf| async move {
            let host: Arc<dyn SetupHost> = Arc::new(NoopSetupHost);
            let (st, mark_body, _) = call(
                &journal,
                host.clone(),
                AccessBasis::Localhost,
                Method::GET,
                "/init/mark",
                None,
            )
            .await;
            assert_eq!(st, StatusCode::OK, "{mark_body}");
            let proposal_id = mark_body["proposal_id"].as_str().unwrap().to_owned();
            let (st, locked, _) = call(
                &journal,
                host,
                AccessBasis::Localhost,
                Method::POST,
                "/init/api/action",
                Some(json!({"action": "commit_mark", "proposal_id": proposal_id})),
            )
            .await;
            assert_eq!(st, StatusCode::OK, "{locked}");
        };

        let post = |journal: std::path::PathBuf,
                    uri: &'static str,
                    body: Value,
                    locale: Option<&'static str>| async move {
            let mut router = super::init_router_with_host(&journal, Arc::new(super::NoopSetupHost))
                .layer(Extension(AccessBasis::Localhost));
            if let Some(tag) = locale {
                router = router.layer(Extension(ResponseLocale(tag)));
            }
            let req = Request::builder()
                .method(Method::POST)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap();
            let resp = router.oneshot(req).await.unwrap();
            let status = resp.status();
            let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
            (status, String::from_utf8_lossy(&bytes).into_owned())
        };

        // 1. /init/api/action finalize under non-English locales records identity.language.
        for tag in ["th", "hi"] {
            let dir = tempfile::tempdir().unwrap();
            lock_mark(dir.path().to_path_buf()).await;
            std::fs::create_dir_all(dir.path().join("config")).unwrap();
            std::fs::write(
                dir.path().join("config/journal.json"),
                json!({"identity": {"name": "Ada"}, "setup": {"thinking_choice": "later"}})
                    .to_string(),
            )
            .unwrap();
            let (status, body) = post(
                dir.path().to_path_buf(),
                "/init/api/action",
                json!({"action": "finalize"}),
                Some(tag),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "action finalize {tag}: {body}");
            let saved: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(saved["identity"]["language"], json!(tag));
        }

        // 2. /init/api/action finalize under en-US or absent ResponseLocale does NOT
        // synthesize identity.language when none existed.
        for locale in [Some("en-US"), None] {
            let dir = tempfile::tempdir().unwrap();
            lock_mark(dir.path().to_path_buf()).await;
            std::fs::create_dir_all(dir.path().join("config")).unwrap();
            std::fs::write(
                dir.path().join("config/journal.json"),
                json!({"identity": {"name": "Ada"}, "setup": {"thinking_choice": "later"}})
                    .to_string(),
            )
            .unwrap();
            let (status, body) = post(
                dir.path().to_path_buf(),
                "/init/api/action",
                json!({"action": "finalize"}),
                locale,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "action finalize {locale:?}: {body}");
            let saved: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            )
            .unwrap();
            assert!(
                saved
                    .get("identity")
                    .and_then(|id| id.get("language"))
                    .is_none(),
                "{saved}"
            );
        }

        // 3. Existing non-empty identity.language is preserved; null/blank is replaced.
        for (initial, expected) in [
            (json!("hi"), "hi"),
            (json!(null), "th"),
            (json!("   "), "th"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            lock_mark(dir.path().to_path_buf()).await;
            std::fs::create_dir_all(dir.path().join("config")).unwrap();
            std::fs::write(
                dir.path().join("config/journal.json"),
                json!({
                    "setup": {"thinking_choice": "later"},
                    "identity": {"name": "Ada", "language": initial}
                })
                .to_string(),
            )
            .unwrap();
            let (status, body) = post(
                dir.path().to_path_buf(),
                "/init/api/action",
                json!({"action": "finalize"}),
                Some("th"),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let saved: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(saved["identity"]["language"], json!(expected));
        }

        // 4. /init/api/action finalize accepts optional body `language` (used by CLI `--json`
        //    so error copy stays English while capturing the terminal's packaged locale).
        {
            let dir = tempfile::tempdir().unwrap();
            lock_mark(dir.path().to_path_buf()).await;
            std::fs::create_dir_all(dir.path().join("config")).unwrap();
            std::fs::write(
                dir.path().join("config/journal.json"),
                json!({"identity": {"name": "Ada"}, "setup": {"thinking_choice": "later"}})
                    .to_string(),
            )
            .unwrap();
            let (status, body) = post(
                dir.path().to_path_buf(),
                "/init/api/action",
                json!({"action": "finalize", "language": "th"}),
                Some("en-US"),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let saved: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            )
            .unwrap();
            let expected = solstone_core_journal_config::packaged_locales()
                .contains(&"th")
                .then(|| json!("th"));
            assert_eq!(
                saved.get("identity").and_then(|id| id.get("language")),
                expected.as_ref()
            );
            let all_ten = &[
                "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
            ];
            assert_eq!(
                super::resolve_setup_language(Some("th"), "en-US", &["en-US"]),
                "en-US"
            );
            assert_eq!(
                super::resolve_setup_language(Some("th"), "en-US", all_ten),
                "th"
            );
            assert_eq!(
                super::resolve_setup_language(Some("zh-CN"), "en-US", all_ten),
                "zh-Hans"
            );
            assert_eq!(
                super::resolve_setup_language(Some("zh-TW"), "en-US", all_ten),
                "en-US"
            );
            assert_eq!(
                super::resolve_setup_language(Some("  "), "fr", all_ten),
                "fr"
            );
            assert_eq!(super::resolve_setup_language(None, "fr", all_ten), "fr");
        }

        // 5. /init/finalize records non-English, omits en-US, preserves existing.
        for (locale, initial, expected) in [
            (Some("th"), None, Some("th")),
            (Some("hi"), None, Some("hi")),
            (Some("en-US"), None, None),
            (None, None, None),
            (Some("th"), Some("hi"), Some("hi")),
        ] {
            let dir = tempfile::tempdir().unwrap();
            lock_mark(dir.path().to_path_buf()).await;
            std::fs::create_dir_all(dir.path().join("config")).unwrap();
            let mut seed = json!({"identity": {"name": "Ada"}});
            if let Some(lang) = initial {
                seed["identity"]["language"] = json!(lang);
            }
            std::fs::write(dir.path().join("config/journal.json"), seed.to_string()).unwrap();
            let (status, body) = post(
                dir.path().to_path_buf(),
                "/init/finalize",
                json!({"lane": "later"}),
                locale,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "init_finalize {locale:?}: {body}");
            let saved: Value = serde_json::from_str(
                &std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(
                saved
                    .get("identity")
                    .and_then(|id| id.get("language"))
                    .and_then(Value::as_str),
                expected
            );
        }
    }
}

#[cfg(test)]
mod init_html_tests {
    use super::{INIT_HTML, injected_init_html};

    #[test]
    fn init_html_contains_locale_catalog_marker() {
        assert!(INIT_HTML.contains("<!-- setup-locale-catalog -->"));
    }

    #[test]
    fn injected_init_html_normalizes_locale_consistently_for_html_copy_and_catalog_scripts() {
        let english = injected_init_html("en-US");
        assert!(english.contains("<html lang=\"en\">"));
        let en_at = english
            .find(r#"<script src="/static/journal-catalog/en-US.js"></script>"#)
            .expect("en-US catalog script");
        let runtime_at = english
            .find(r#"<script src="/static/journal-catalog.js"></script>"#)
            .expect("catalog runtime script");
        assert!(en_at < runtime_at);
        assert!(!english.contains("<!-- setup-locale-catalog -->"));
        assert!(!english.contains("/* setup-locale-header */"));
        assert!(!english.contains("X-Solstone-Locale"));
        assert_eq!(
            english.matches("/static/journal-catalog/").count(),
            1,
            "English /init loads only en-US catalog"
        );

        let french = injected_init_html("fr-CA");
        assert!(french.contains("<html lang=\"fr\">"));
        assert!(!french.contains("<html lang=\"fr-CA\">"));
        let fr_en_at = french
            .find(r#"<script src="/static/journal-catalog/en-US.js"></script>"#)
            .expect("en-US catalog script");
        let fr_at = french
            .find(r#"<script src="/static/journal-catalog/fr.js"></script>"#)
            .expect("fr catalog script");
        let fr_runtime_at = french
            .find(r#"<script src="/static/journal-catalog.js"></script>"#)
            .expect("catalog runtime script");
        assert!(fr_en_at < fr_at && fr_at < fr_runtime_at);
        assert!(french.contains("X-Solstone-Locale"));
        assert!(!french.contains("<!-- setup-locale-catalog -->"));
        assert!(!french.contains("/* setup-locale-header */"));
        let french_copy =
            serde_json::to_string(&solstone_core_thinking_copy::localized_setup_copy(
                &solstone_core_thinking_copy::current_setup_facts(),
                "fr",
            ))
            .unwrap()
            .replace('<', "\\u003c");
        assert!(french.contains(&french_copy));

        let zh = injected_init_html("zh-CN");
        assert!(zh.contains("<html lang=\"zh-Hans\">"));
        assert!(zh.contains(r#"<script src="/static/journal-catalog/zh-Hans.js"></script>"#));

        for invalid in ["xx-ZZ", "en\" onload=\"x"] {
            let fallback = injected_init_html(invalid);
            assert_eq!(
                fallback, english,
                "invalid locale {invalid:?} must fall back cleanly to English /init HTML"
            );
            assert!(!fallback.contains(invalid));
        }
    }
}

#[cfg(test)]
mod setup_owner_name_tests {
    use serde_json::{Map, Value, json};

    use super::{
        ENGLISH, apply_finalize_owner_name, stamp_setup_completion, write_confirmed_owner_name,
    };

    fn map(value: Value) -> Map<String, Value> {
        value.as_object().cloned().expect("json object")
    }

    #[test]
    fn write_confirmed_owner_name_tracks_each_field_and_is_idempotent() {
        let mut config = map(json!({}));
        assert!(write_confirmed_owner_name(
            &mut config,
            "Ada Lovelace",
            "Ada"
        ));
        assert_eq!(config["identity"]["name"], "Ada Lovelace");
        assert_eq!(config["identity"]["preferred"], "Ada");
        assert_eq!(config["setup"]["name_confirmed"], true);
        assert!(!write_confirmed_owner_name(
            &mut config,
            "Ada Lovelace",
            "Ada"
        ));

        // Changing any single field reports changed == true.
        let mut name_diff = config.clone();
        assert!(write_confirmed_owner_name(&mut name_diff, "Grace", "Ada"));
        assert_eq!(name_diff["identity"]["name"], "Grace");
        assert_eq!(name_diff["identity"]["preferred"], "Ada");

        let mut preferred_diff = config.clone();
        assert!(write_confirmed_owner_name(
            &mut preferred_diff,
            "Ada Lovelace",
            "Addie"
        ));
        assert_eq!(preferred_diff["identity"]["preferred"], "Addie");

        let mut unconfirmed = map(json!({
            "identity": {"name": "Ada", "preferred": "Ada"},
            "setup": {"name_confirmed": false}
        }));
        assert!(write_confirmed_owner_name(&mut unconfirmed, "Ada", "Ada"));
        assert_eq!(unconfirmed["setup"]["name_confirmed"], true);
        assert!(!write_confirmed_owner_name(&mut unconfirmed, "Ada", "Ada"));
    }

    #[test]
    fn apply_finalize_owner_name_handles_pair_single_and_normalization() {
        let mut pair = map(json!({}));
        assert_eq!(
            apply_finalize_owner_name(&mut pair, Some("Ada Lovelace"), Some("Ada")),
            Ok(true)
        );
        assert_eq!(pair["identity"]["name"], "Ada Lovelace");
        assert_eq!(pair["identity"]["preferred"], "Ada");
        assert_eq!(pair["setup"]["name_confirmed"], true);

        let mut name_only = map(json!({"identity": {"name": "Jane Doe", "preferred": "jdoe"}}));
        assert_eq!(
            apply_finalize_owner_name(&mut name_only, Some("Ada"), None),
            Ok(true)
        );
        assert_eq!(name_only["identity"]["name"], "Ada");
        assert_eq!(name_only["identity"]["preferred"], "Ada");
        assert_eq!(name_only["setup"]["name_confirmed"], true);

        let mut preferred_only =
            map(json!({"identity": {"name": "Jane Doe", "preferred": "jdoe"}}));
        assert_eq!(
            apply_finalize_owner_name(&mut preferred_only, None, Some("Addie")),
            Ok(true)
        );
        assert_eq!(preferred_only["identity"]["name"], "Addie");
        assert_eq!(preferred_only["identity"]["preferred"], "Addie");
        assert_eq!(preferred_only["setup"]["name_confirmed"], true);

        // Absent explicit names normalize an invalid sibling without forcing name_confirmed.
        let mut normalized = map(json!({"identity": {"name": "Ada", "preferred": "Owner"}}));
        assert_eq!(
            apply_finalize_owner_name(&mut normalized, None, None),
            Ok(true)
        );
        assert_eq!(normalized["identity"]["name"], "Ada");
        assert_eq!(normalized["identity"]["preferred"], "Ada");
        assert!(normalized.get("setup").is_none());

        // Missing valid name refuses without mutating config.
        let original = map(json!({"identity": {"name": "", "preferred": "Owner"}}));
        let mut empty = original.clone();
        let err = apply_finalize_owner_name(&mut empty, None, None).unwrap_err();
        assert_eq!(err.0, "owner_name_required");
        assert_eq!(empty, original);
    }

    #[test]
    fn stamp_setup_completion_records_timestamp_optional_zone_and_non_english_language() {
        let mut english = map(json!({"identity": {"name": "Ada"}}));
        assert!(stamp_setup_completion(&mut english, None, ENGLISH));
        assert!(english["setup"]["completed_at"].as_i64().unwrap() > 0);
        assert!(english["identity"].get("timezone").is_none());
        assert!(english["identity"].get("region").is_none());
        assert!(english["identity"].get("language").is_none());

        let mut localized = map(json!({"identity": {"name": "Ada"}}));
        assert!(stamp_setup_completion(
            &mut localized,
            Some("America/Denver"),
            "th"
        ));
        assert!(localized["setup"]["completed_at"].as_i64().unwrap() > 0);
        assert_eq!(localized["identity"]["timezone"], "America/Denver");
        assert_eq!(localized["identity"]["language"], "th");
        assert!(localized["identity"].get("region").is_none());

        let mut preserved =
            map(json!({"identity": {"name": "Ada", "language": "hi", "region": "EG"}}));
        assert!(stamp_setup_completion(&mut preserved, None, "th"));
        assert_eq!(preserved["identity"]["language"], "hi");
        assert_eq!(preserved["identity"]["region"], "EG");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native Thinking routes.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Extension, Path as UrlPath, Query};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_sol_link::ca::{jid_from_spki, load_ca};
use solstone_core_thinking::confidential::{
    HandoffCode, HandoffResult, OperationRegistry, Phase, SERVICE_SPP, disable_confidential,
    handoff_error, handoff_result, provision_confidential_handoff, provision_error_handoff,
    record_confidential_attempt,
};
use solstone_core_thinking::providers::{ManagedKeyValidator, UnavailableValidator};

use solstone_core_backup_web::require_https_portal_url;
use solstone_core_brain::derive_active_brain_lane;

use crate::service_handoffs::{HandoffRun, ServiceHandoffs, interrupted};
use crate::window_catalog::{response_locale, text};
use crate::{JournalRoot, asset_response, not_found_response};

const DEFAULT_PORTAL_URL: &str = "https://services.solstone.app";
/// The page shows only `error`, so the generic save failure carries the next
/// step itself.
const NOT_VERIFIED_GUIDANCE: &str = "journal.window.handoff.spp.not.verified";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollOutcome {
    Continue,
    Failed {
        token: String,
        detail: Option<String>,
    },
    EarlyAccess,
    NeedsSubscription {
        subscribe_url: String,
    },
    JournalLimit {
        subscribe_url: String,
    },
    Success(serde_json::Map<String, Value>),
}

pub trait ConfidentialPoll: Send + Sync {
    fn poll(&self, base_url: &str, nonce: &str) -> PollOutcome;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessSnapshot {
    pub state: String,
    pub subscribe_url: Option<String>,
}

impl AccessSnapshot {
    pub fn active() -> Self {
        Self {
            state: "active".to_owned(),
            subscribe_url: None,
        }
    }

    pub fn ended(url: String) -> Self {
        Self {
            state: "ended".to_owned(),
            subscribe_url: Some(url),
        }
    }

    pub fn credential_unknown() -> Self {
        Self {
            state: "credential_unknown".to_owned(),
            subscribe_url: None,
        }
    }

    pub fn unknown() -> Self {
        Self {
            state: "unknown".to_owned(),
            subscribe_url: None,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "state": self.state,
            "subscribe_url": self.subscribe_url,
        })
    }
}

pub trait ConfidentialAccess: Send + Sync {
    fn fetch(&self, portal_base: &str, credential: &str) -> AccessSnapshot;
}

#[derive(Clone)]
pub struct AccessClientHandle(pub Arc<dyn ConfidentialAccess>);

pub fn parse_spp_access(status: u16, body: &str, portal_base: &str) -> AccessSnapshot {
    match status {
        200 => {
            let Ok(val) = serde_json::from_str::<Value>(body) else {
                return AccessSnapshot::unknown();
            };
            let Some(obj) = val.as_object() else {
                return AccessSnapshot::unknown();
            };
            match obj.get("state").and_then(Value::as_str) {
                Some("active") => AccessSnapshot::active(),
                Some("ended") => {
                    let Some(subscribe_url) = obj.get("subscribe_url").and_then(Value::as_str)
                    else {
                        return AccessSnapshot::unknown();
                    };
                    match require_https_portal_url(subscribe_url, portal_base) {
                        Ok(()) => AccessSnapshot::ended(subscribe_url.to_owned()),
                        Err(_) => AccessSnapshot::unknown(),
                    }
                }
                _ => AccessSnapshot::unknown(),
            }
        }
        401 => AccessSnapshot::credential_unknown(),
        _ => AccessSnapshot::unknown(),
    }
}

#[derive(Default)]
struct ProductionAccess;

impl ConfidentialAccess for ProductionAccess {
    fn fetch(&self, portal_base: &str, credential: &str) -> AccessSnapshot {
        let portal_base = portal_base.trim_end_matches('/');
        let url = format!("{portal_base}/spp/access");
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(10)))
            .timeout_recv_body(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(10)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let response = match agent
            .get(&url)
            .header("X-Sol-Entitlement", credential)
            .header("Connection", "close")
            .call()
        {
            Ok(response) => response,
            Err(_) => return AccessSnapshot::unknown(),
        };
        let status = response.status().as_u16();
        let body = response.into_body().read_to_string().unwrap_or_default();
        parse_spp_access(status, &body, portal_base)
    }
}

#[derive(Clone)]
pub struct ConfidentialRuntimeOverride {
    pub portal_base_url: String,
    pub poll: Arc<dyn ConfidentialPoll>,
    pub before_attempt: Option<Arc<dyn Fn() + Send + Sync>>,
    pub now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub sleep: Arc<dyn Fn(Duration) + Send + Sync>,
    pub access: Option<Arc<dyn ConfidentialAccess + Send + Sync>>,
}

/// Runs the endpoint save checks against the journal at the given root. `Err`
/// means the checks could not be started.
pub type EndpointCheckFn = dyn Fn(&std::path::Path) -> Result<solstone_core_thinking::endpoint_schema::EndpointCheck, ()>
    + Send
    + Sync;

#[derive(Clone)]
pub struct EndpointCheckOverride {
    pub check: Arc<EndpointCheckFn>,
}

#[derive(Clone)]
struct ConfidentialRuntime {
    portal_base_url: String,
    poll: Arc<dyn ConfidentialPoll>,
    access: Arc<dyn ConfidentialAccess + Send + Sync>,
}

#[derive(Debug, Clone)]
struct CachedAccess {
    snapshot: AccessSnapshot,
    fetched_at: Instant,
}

/// What the service last said of one subscription's access, and whether it is
/// being asked again. Another subscription's answer is never kept or given.
#[derive(Default)]
pub struct AccessCache {
    subscription: Option<[u8; 32]>,
    /// Goes up with each subscription, so that a check that ends after its
    /// subscription has gone is told from one for the same subscription since.
    round: u64,
    cached: Option<CachedAccess>,
    checking: bool,
}

/// Tells one subscription from the next: its credential and when it was turned
/// on. A digest, so that the credential isn't kept here.
fn access_subscription(config: &Map<String, Value>, credential: &str) -> [u8; 32] {
    let enabled_at = config
        .get("services")
        .and_then(|services| services.get("confidential"))
        .and_then(|confidential| confidential.get("enabled_at"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    Sha256::new()
        .chain_update(Sha256::digest(credential))
        .chain_update(enabled_at)
        .finalize()
        .into()
}

/// What is known of the subscription's access, at once. It is asked again in
/// the background once the answer is a minute old, and `checking` says that a
/// newer one is coming.
fn get_or_refresh_access(
    config: &Map<String, Value>,
    portal_base_url: &str,
    client: Arc<dyn ConfidentialAccess>,
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
    cache: &Arc<std::sync::Mutex<AccessCache>>,
) -> (AccessSnapshot, bool) {
    let credential = match solstone_core_local::resolve_local_endpoint(config) {
        solstone_core_local::LocalEndpointResolution::Byo(byo) => byo.credential,
        _ => None,
    };

    let Some(credential) = credential else {
        return (AccessSnapshot::unknown(), false);
    };
    let subscription = access_subscription(config, &credential);

    let mut guard = cache.lock().expect("access cache lock is not poisoned");
    if guard.subscription != Some(subscription) {
        *guard = AccessCache {
            subscription: Some(subscription),
            round: guard.round + 1,
            ..AccessCache::default()
        };
    }
    let fresh = guard.cached.as_ref().is_some_and(|cached| {
        now().saturating_duration_since(cached.fetched_at) < Duration::from_secs(60)
    });
    if !fresh && !guard.checking {
        guard.checking = true;
        let round = guard.round;
        let cache = cache.clone();
        let portal_base = portal_base_url.to_owned();
        tokio::task::spawn(async move {
            let snapshot =
                tokio::task::spawn_blocking(move || client.fetch(&portal_base, &credential))
                    .await
                    .unwrap_or_else(|_| AccessSnapshot::unknown());
            let mut guard = cache.lock().expect("access cache lock is not poisoned");
            if guard.round != round {
                return;
            }
            guard.cached = Some(CachedAccess {
                snapshot,
                fetched_at: now(),
            });
            guard.checking = false;
        });
    }
    let snapshot = guard
        .cached
        .as_ref()
        .map_or_else(AccessSnapshot::unknown, |cached| cached.snapshot.clone());
    (snapshot, guard.checking)
}

struct PortalPoll;

impl ConfidentialPoll for PortalPoll {
    fn poll(&self, base_url: &str, nonce: &str) -> PollOutcome {
        let url = format!("{base_url}/handoff/{SERVICE_SPP}?nonce={nonce}");
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(35)))
            .timeout_recv_response(Some(Duration::from_secs(35)))
            .timeout_recv_body(Some(Duration::from_secs(35)))
            .timeout_global(Some(Duration::from_secs(35)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let response = match agent.get(&url).header("Connection", "close").call() {
            Ok(response) => response,
            Err(error) => return classify_portal_call_error(error),
        };
        match response.status().as_u16() {
            204 => PollOutcome::Continue,
            400 => PollOutcome::Failed {
                token: "nonce_invalid".to_owned(),
                detail: None,
            },
            410 => PollOutcome::Failed {
                token: "consent_link_expired".to_owned(),
                detail: None,
            },
            200 => poll_success_body(response.into_body().read_to_string(), base_url),
            _ => PollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None,
            },
        }
    }
}

fn classify_portal_call_error(error: ureq::Error) -> PollOutcome {
    match error {
        ureq::Error::Timeout(_) => PollOutcome::Continue,
        error => PollOutcome::Failed {
            token: "portal_unreachable".to_owned(),
            detail: Some(error.to_string()),
        },
    }
}

fn poll_success_body(body: Result<String, ureq::Error>, portal_base: &str) -> PollOutcome {
    let body = match body {
        Ok(body) => body,
        Err(ureq::Error::Timeout(_)) => return PollOutcome::Continue,
        Err(_) => {
            return PollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None,
            };
        }
    };
    let Some(payload) = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|value| value.as_object().cloned())
    else {
        return PollOutcome::Failed {
            token: "unexpected_payload".to_owned(),
            detail: None,
        };
    };
    match payload.get("state").and_then(Value::as_str) {
        Some("early_access") => PollOutcome::EarlyAccess,
        Some("needs_subscription") => {
            if payload.len() != 2 {
                return PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                };
            }
            let Some(subscribe_url) = payload.get("subscribe_url").and_then(Value::as_str) else {
                return PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                };
            };
            match require_https_portal_url(subscribe_url, portal_base) {
                Ok(()) => PollOutcome::NeedsSubscription {
                    subscribe_url: subscribe_url.to_owned(),
                },
                Err(_) => PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                },
            }
        }
        Some("journal_limit") => {
            if payload.len() != 2 {
                return PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                };
            }
            let Some(subscribe_url) = payload.get("subscribe_url").and_then(Value::as_str) else {
                return PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                };
            };
            match require_https_portal_url(subscribe_url, portal_base) {
                Ok(()) => PollOutcome::JournalLimit {
                    subscribe_url: subscribe_url.to_owned(),
                },
                Err(_) => PollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                },
            }
        }
        _ => PollOutcome::Success(payload),
    }
}

#[derive(Clone)]
struct SpeechThinkingBundle {
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
}

impl Default for SpeechThinkingBundle {
    fn default() -> Self {
        Self {
            catalog: solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
            readiness: Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
        }
    }
}

#[cfg(test)]
pub fn router(journal: Arc<JournalRoot>) -> Router {
    router_with_speech(
        journal,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
    )
}

pub fn router_with_speech(
    journal: Arc<JournalRoot>,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Router {
    router_with_roots_and_speech(
        journal,
        crate::thinking_sol_reads::TalentRoots::production()
            .unwrap_or_else(|error| panic!("{error}")),
        speech_catalog,
        speech_readiness,
    )
}

#[allow(dead_code)]
pub(crate) fn router_with_roots(
    journal: Arc<JournalRoot>,
    roots: crate::thinking_sol_reads::TalentRoots,
) -> Router {
    router_with_roots_and_speech(
        journal,
        roots,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
    )
}

pub(crate) fn router_with_roots_and_speech(
    journal: Arc<JournalRoot>,
    roots: crate::thinking_sol_reads::TalentRoots,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Router {
    let speech_bundle = SpeechThinkingBundle {
        catalog: speech_catalog,
        readiness: speech_readiness,
    };
    let confidential_runtime = ConfidentialRuntime {
        portal_base_url: std::env::var("SERVICES_PORTAL_URL")
            .unwrap_or_else(|_| DEFAULT_PORTAL_URL.to_owned())
            .trim_end_matches('/')
            .to_owned(),
        poll: Arc::new(PortalPoll),
        access: Arc::new(ProductionAccess),
    };
    Router::new()
        .route("/app/thinking/", get(shell))
        .route("/app/thinking", get(shell_redirect))
        .route("/app/thinking/workspace", get(workspace))
        .route("/app/thinking/static/{*rest}", get(thinking_static))
        .route("/app/thinking/background", get(background_not_found))
        .route("/app/thinking/api/state", get(state))
        .route("/app/thinking/api/schedule", get(schedule))
        .route("/app/thinking/api/providers", get(providers))
        .route(
            "/app/thinking/api/providers",
            post(update_providers).put(update_providers),
        )
        .route("/app/thinking/api/keys", get(keys).put(save_key))
        .route("/app/thinking/api/keys/check", post(check_key))
        .route(
            "/app/thinking/api/providers/local/status",
            get(local_status),
        )
        .route("/app/thinking/api/local/availability", get(availability))
        .route(
            "/app/thinking/api/local/bootstrap/status",
            get(bootstrap_status),
        )
        .route("/app/thinking/api/local/models", get(models))
        .route("/app/thinking/api/local/runtime", get(runtime))
        .route(
            "/app/thinking/api/local/runtime/retry",
            post(retry_local_runtime),
        )
        .route(
            "/app/thinking/api/local/bootstrap",
            post(start_local_bootstrap),
        )
        .route(
            "/app/thinking/api/local/bootstrap/cancel",
            post(cancel_local_bootstrap),
        )
        .route("/app/thinking/api/brain/check", post(check_brain))
        .route(
            "/app/thinking/api/confidential/enable",
            post(confidential_enable),
        )
        .route(
            "/app/thinking/api/confidential/disable",
            post(confidential_disable),
        )
        .route(
            "/app/thinking/api/confidential/recheck",
            post(confidential_recheck),
        )
        .route(
            "/app/thinking/api/local/endpoint",
            get(endpoint_get_not_allowed)
                .post(update_endpoint)
                .delete(clear_endpoint)
                .options(endpoint_options),
        )
        .route(
            "/app/thinking/api/local/endpoint/check",
            post(check_local_endpoint_image),
        )
        .route(
            "/app/thinking/api/generators",
            get(generators).put(update_generators),
        )
        .route(
            "/app/thinking/api/validate-keys",
            get(validate_keys).post(persist_key_validations),
        )
        .route("/app/thinking/api/validate-model", post(validate_model))
        .route(
            "/app/thinking/api/talents/{day}",
            get(crate::thinking_sol_reads::api_talents_day),
        )
        .route(
            "/app/thinking/api/run/{use_id}",
            get(crate::thinking_sol_reads::api_agent_run),
        )
        .route(
            "/app/thinking/api/output/{day}/{*path}",
            get(crate::thinking_sol_reads::api_output_file),
        )
        .route(
            "/app/thinking/api/preview/{*name}",
            get(crate::thinking_sol_reads::api_preview_prompt),
        )
        .route(
            "/app/thinking/api/index",
            get(crate::thinking_sol_reads::api_index),
        )
        .route(
            "/app/thinking/api/pace",
            get(crate::thinking_pace::api_pace),
        )
        .route("/app/thinking/api/chatgpt/sign-in", post(chatgpt_sign_in))
        .route(
            "/app/thinking/api/chatgpt/sign-in/{attempt_id}",
            get(chatgpt_sign_in_status),
        )
        .route(
            "/app/thinking/api/chatgpt/sign-in/finish",
            post(chatgpt_sign_in_finish),
        )
        .route(
            "/app/thinking/api/chatgpt/sign-in/{attempt_id}/finish",
            post(chatgpt_sign_in_finish_named),
        )
        .route("/app/thinking/api/chatgpt/sign-out", post(chatgpt_sign_out))
        .route("/app/thinking/api/chatgpt/status", get(chatgpt_status))
        .route("/app/thinking/api/chatgpt/models", get(chatgpt_models))
        .route(
            "/app/thinking/api/stats/{month}",
            get(crate::thinking_sol_reads::api_stats),
        )
        .route(
            "/app/thinking/api/badge-count",
            get(crate::thinking_sol_reads::api_badge_count),
        )
        .route(
            "/app/thinking/api/updated-days",
            get(crate::thinking_sol_reads::api_updated_days),
        )
        .layer(Extension(journal))
        .layer(Extension(Arc::new(roots)))
        .layer(Extension(Arc::new(OperationRegistry::default())))
        .layer(Extension(confidential_runtime))
        .layer(Extension(speech_bundle))
        .layer(Extension(Arc::new(std::sync::Mutex::new(
            AccessCache::default(),
        ))))
}

async fn shell() -> Response {
    asset_response("/static/shell.html")
}
async fn shell_redirect(headers: axum::http::HeaderMap) -> Response {
    let locale = crate::window_catalog::request_locale(&headers);
    let location = "/app/thinking/";
    Response::builder()
        .status(StatusCode::PERMANENT_REDIRECT)
        .header(header::LOCATION, location)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(crate::session_gate::redirect_body(
            location, locale,
        )))
        .expect("redirect builds")
}
async fn workspace() -> Response {
    asset_response("/app/thinking/workspace")
}
async fn thinking_static(UrlPath(rest): UrlPath<String>) -> Response {
    if rest.is_empty()
        || rest.contains('\0')
        || Path::new(&rest)
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return not_found_response();
    }
    asset_response(&format!("/app/thinking/static/{rest}"))
}
/// The retired Flask app injected `/background` only for apps with a background
/// template. Thinking had none, so this native route preserves the plain 404
/// rather than the 501 `app_response()` gives every other unregistered Thinking
/// path.
async fn background_not_found() -> Response {
    not_found_response()
}

#[allow(clippy::too_many_arguments)]
async fn state(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    Extension(runtime): Extension<ConfidentialRuntime>,
    Extension(speech): Extension<SpeechThinkingBundle>,
    Extension(access_cache): Extension<Arc<std::sync::Mutex<AccessCache>>>,
    override_runtime: Option<Extension<ConfidentialRuntimeOverride>>,
    access_client: Option<Extension<AccessClientHandle>>,
    locale: Option<Extension<ResponseLocale>>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
) -> Response {
    let locale = response_locale(locale);
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .unwrap_or_else(jiff::Timestamp::now);
    spawn_blocking_response(OwnerReadRole::ThinkingState, move || {
        match config(&journal.0) {
            Ok(config) => {
                let saved_lane =
                    if solstone_core_journal_config::no_thinking_engine_chosen(&journal.0) {
                        solstone_core_journal_config::saved_thinking_lane(&journal.0)
                            .map(|lane| lane.as_str())
                    } else {
                        None
                    };
                let capability =
                    solstone_core_sol_link::http::compute_local_capability_in_sync(
                        &journal.0, locale,
                    );
                let reason_code = if capability.overall == "blocked" {
                    capability.checks.first().map(|c| c.reason_code)
                } else {
                    None
                };
                let detail = if capability.overall == "blocked" {
                    capability
                        .checks
                        .first()
                        .map(|c| c.detail.as_str())
                        .unwrap_or("")
                } else {
                    ""
                };
                let portal_language =
                    solstone_core_journal_config::configured_language_from_config(&config);
                let providers_payload =
                    solstone_core_thinking::providers::payload_at_with_speech_readiness(
                        &journal.0,
                        &config,
                        solstone_core_thinking::local::default_model(),
                        crate::window_catalog::localize_handoff(
                            operations.operation(SERVICE_SPP),
                            locale,
                            portal_language,
                        ),
                        locale,
                        now,
                        &speech.catalog,
                        speech.readiness.as_ref(),
                    );
                let pressure = observe_thinking_pressure(&journal.0, &config, &providers_payload, locale);
                let mut state_json = json!({
                    "providers": providers_payload,
                    "keys": solstone_core_thinking::providers::keys(&config),
                    "copy": solstone_core_thinking_copy::localized_thinking_copy_payload(locale),
                    "saved_lane": saved_lane,
                    "host_capabilities": solstone_core_system::owner_host::capabilities(),
                    "local_capability": {
                        "overall": capability.overall,
                        "local_admitted": capability.local_admitted,
                        "fit_band": capability.fit_band,
                        "recommended_choice": capability.recommended_choice,
                        "fit_summary": capability.fit_summary,
                        "reason_code": reason_code,
                        "detail": detail,
                    },
                    "pressure": pressure,
                    "output_language": solstone_core_journal_config::read_output_language(&journal.0),
                });
                if derive_active_brain_lane(&config).lane.as_deref() == Some("spp") {
                    let (access, checking) = match override_runtime {
                        Some(Extension(val)) => match val.access {
                            Some(client) => get_or_refresh_access(
                                &config,
                                val.portal_base_url.trim_end_matches('/'),
                                client,
                                val.now,
                                &access_cache,
                            ),
                            None => (AccessSnapshot::unknown(), false),
                        },
                        None => {
                            let client = match access_client {
                                Some(Extension(handle)) => handle.0,
                                None => runtime.access,
                            };
                            get_or_refresh_access(
                                &config,
                                &runtime.portal_base_url,
                                client,
                                Arc::new(Instant::now),
                                &access_cache,
                            )
                        }
                    };
                    let mut access = crate::window_catalog::with_portal_language(
                        access.to_json(),
                        portal_language,
                    );
                    access["checking"] = Value::Bool(checking);
                    state_json["access"] = access;
                }
                json_response(state_json)
            }
            Err(response) => *response,
        }
    })
    .await
}
async fn schedule(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    spawn_blocking_response(OwnerReadRole::ThinkingSchedule, move || {
        match config(&journal.0) {
            Ok(config) => json_response(build_schedule_payload(&journal.0, &config, locale)),
            Err(response) => *response,
        }
    })
    .await
}

fn build_schedule_payload(journal: &Path, config: &Map<String, Value>, locale: &str) -> Value {
    let settings = solstone_core_journal_config::processing::processing_settings(config)
        .unwrap_or_else(|_| {
            solstone_core_journal_config::processing::processing_settings(&Map::new())
                .expect("default processing settings")
        });
    let battery = solstone_core_system::processing::observe_battery();
    let dark_wake = solstone_core_system::processing::in_dark_wake();
    let display_supported = solstone_core_system::processing::display_powersave_supported();
    let now = jiff::Timestamp::now();
    let gate = solstone_core_system::processing::policy_at(journal, now)
        .map(|(_, gate)| gate)
        .unwrap_or_else(|_| {
            solstone_core_journal_config::processing::evaluate_drain_gate(
                settings,
                now.to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
                    .time(),
                solstone_core_journal_config::processing::DisplayPowersaveReading::UNAVAILABLE,
            )
        });
    let hold = solstone_core_system::processing::evaluate_processing_hold(
        journal, now, battery, dark_wake,
    );
    let no_engine = solstone_core_journal_config::no_thinking_engine_chosen(journal);
    let drain_state =
        solstone_core_journal_config::processing::derive_drain_state(settings, &gate, no_engine);
    let no_active_condition = settings.deferred && !settings.has_usable_rule(display_supported);
    let is_laptop_mac = cfg!(target_os = "macos") && battery.has_battery;
    let awake_note = if cfg!(target_os = "macos") {
        if is_laptop_mac {
            text(locale, "journal.window.thinking.schedule.awake.mac.laptop")
        } else {
            text(locale, "journal.window.thinking.schedule.awake.mac.desktop")
        }
    } else {
        text(locale, "journal.window.thinking.schedule.awake.other")
    };
    let start = format!(
        "{:02}:{:02}",
        settings.gate.time_window.start.hour(),
        settings.gate.time_window.start.minute()
    );
    let end = format!(
        "{:02}:{:02}",
        settings.gate.time_window.end.hour(),
        settings.gate.time_window.end.minute()
    );
    json!({
        "mode": if settings.deferred { "deferred" } else { "realtime" },
        "gate": {
            "time_window": {
                "enabled": settings.gate.time_window.enabled,
                "start": start,
                "end": end,
            },
            "display_powersave": {
                "enabled": settings.gate.display_powersave.enabled,
            },
        },
        "unload_when_idle": settings.unload_when_idle,
        "pause_on_battery": settings.pause_on_battery,
        "host": {
            "os": std::env::consts::OS,
            "has_battery": battery.has_battery,
            "on_battery": battery.on_battery,
            "display_powersave_supported": display_supported,
            "is_laptop_mac": is_laptop_mac,
        },
        "status": {
            "allowed_now": hold.is_none(),
            "gate_open": gate.open,
            "no_active_condition": no_active_condition,
            "in_dark_wake": dark_wake,
            "paused_on_battery": hold == Some(solstone_core_system::processing::ProcessingHoldReason::PausedOnBattery),
            "drain_state": drain_state,
        },
        "awake_note": awake_note,
    })
}

const STT_MEMORY_HOLD_MAX_AGE_SECONDS: i64 = 24 * 3600;
const LOCAL_UNFINISHED_PRESSURE_THRESHOLD: u32 = 3;

fn format_pressure_gb(locale: &str, bytes: u64) -> String {
    let rounded = ((bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0;
    if rounded.fract() == 0.0 {
        format!("{rounded:.0}")
    } else {
        crate::window_catalog::figure(locale, &format!("{rounded:.1}"))
    }
}

/// Passive O(1) pressure summary read solely from existing runtime health,
/// speech memory-hold marker, and 24-hour local unfinished run counts.
fn observe_thinking_pressure(
    journal: &Path,
    config: &Map<String, Value>,
    providers_payload: &Value,
    locale: &str,
) -> Value {
    let now_ts = jiff::Timestamp::now();
    let now_secs = crate::thinking_pace::now_seconds();
    observe_thinking_pressure_at(journal, config, providers_payload, now_ts, now_secs, locale)
}

fn observe_thinking_pressure_at(
    journal: &Path,
    config: &Map<String, Value>,
    providers_payload: &Value,
    now_ts: jiff::Timestamp,
    now_secs: i64,
    locale: &str,
) -> Value {
    let active_lane = derive_active_brain_lane(config).lane;
    let confidential_audio_active = active_lane.as_deref() == Some("spp")
        && solstone_core_thinking::brain::confidential_audio_enabled(config);

    // Priority 1: Local speech-to-text free-memory hold (#412), unless stale
    // (>24h) or confidential audio offload is already active.
    if !confidential_audio_active
        && let Ok(bytes) = std::fs::read(journal.join("health/stt-memory-hold.json"))
        && let Ok(record) = serde_json::from_slice::<Value>(&bytes)
        && let Some(updated_at_str) = record.get("updated_at").and_then(Value::as_str)
        && let Ok(updated_at) = updated_at_str.parse::<jiff::Timestamp>()
    {
        let age = now_ts.as_second().saturating_sub(updated_at.as_second());
        if (0..=STT_MEMORY_HOLD_MAX_AGE_SECONDS).contains(&age) {
            let available_gb = record
                .get("available_bytes")
                .and_then(Value::as_u64)
                .map(|bytes| format_pressure_gb(locale, bytes));
            let floor_gb = record
                .get("floor_bytes")
                .and_then(Value::as_u64)
                .map(|bytes| format_pressure_gb(locale, bytes));
            return json!({
                "kind": "stt_memory_hold",
                "cause": Value::Null,
                "fingerprint": format!("stt_memory_hold:{updated_at_str}"),
                "stt_available_gb": available_gb,
                "stt_floor_gb": floor_gb,
                "unfinished_24h": 0,
            });
        }
    }

    // Priority 2: Repeated unfinished local thinking runs (local provider only)
    // or active local runtime GPU allocation failure while on the bundled lane.
    if active_lane.as_deref() == Some("bundled") {
        let unfinished_24h = crate::thinking_pace::recent_local_unfinished_count(journal, now_secs);
        let runtime_reason = providers_payload
            .pointer("/local_runtime/reason_code")
            .and_then(Value::as_str);
        let gpu_alloc_failed = runtime_reason == Some("gpu-allocation-failed");
        if gpu_alloc_failed || unfinished_24h >= LOCAL_UNFINISHED_PRESSURE_THRESHOLD {
            let cause = if gpu_alloc_failed {
                "gpu-allocation-failed"
            } else {
                "unfinished-runs"
            };
            return json!({
                "kind": "local_thinking_pressure",
                "cause": cause,
                "fingerprint": format!("local_thinking_pressure:{cause}:{unfinished_24h}"),
                "stt_available_gb": Value::Null,
                "stt_floor_gb": Value::Null,
                "unfinished_24h": unfinished_24h,
            });
        }
    }

    json!({
        "kind": Value::Null,
        "cause": Value::Null,
        "fingerprint": Value::Null,
        "stt_available_gb": Value::Null,
        "stt_floor_gb": Value::Null,
        "unfinished_24h": 0,
    })
}

async fn providers(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    Extension(speech): Extension<SpeechThinkingBundle>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let locale = response_locale(locale);
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .unwrap_or_else(jiff::Timestamp::now);
    let Some(model) =
        solstone_core_thinking::local::accepted_model(query.get("local_model").map(String::as_str))
    else {
        return json_error(solstone_core_thinking::local::invalid_model(
            query
                .get("local_model")
                .map(String::as_str)
                .unwrap_or_default(),
        ));
    };
    spawn_blocking_response(OwnerReadRole::ThinkingProviders, move || {
        match config(&journal.0) {
            Ok(config) => json_response(
                solstone_core_thinking::providers::payload_at_with_speech_readiness(
                    &journal.0,
                    &config,
                    model,
                    crate::window_catalog::localize_handoff(
                        operations.operation(SERVICE_SPP),
                        locale,
                        solstone_core_journal_config::configured_language_from_config(&config),
                    ),
                    locale,
                    now,
                    &speech.catalog,
                    speech.readiness.as_ref(),
                ),
            ),
            Err(response) => *response,
        }
    })
    .await
}
async fn keys(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingKeys, move || {
        match config(&journal.0) {
            Ok(config) => json_response(solstone_core_thinking::providers::keys(&config)),
            Err(response) => *response,
        }
    })
    .await
}
async fn local_status(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
) -> Response {
    let locale = response_locale(locale);
    spawn_blocking_response(OwnerReadRole::ThinkingLocalStatus, move || {
        match config(&journal.0) {
            Ok(config) => json_response(solstone_core_thinking::providers::local_status_only(
                &journal.0,
                &config,
                crate::window_catalog::localize_handoff(
                    operations.operation(SERVICE_SPP),
                    locale,
                    solstone_core_journal_config::configured_language_from_config(&config),
                ),
                locale,
            )),
            Err(response) => *response,
        }
    })
    .await
}
async fn availability(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let requested = query.get("model").map(String::as_str);
    let Some(model) = solstone_core_thinking::local::accepted_model(requested) else {
        return json_error(solstone_core_thinking::local::invalid_model(
            requested.unwrap_or(solstone_core_thinking::local::default_model()),
        ));
    };
    spawn_blocking_response(OwnerReadRole::ThinkingLocalAvailability, move || {
        json_response(solstone_core_thinking::local::availability(
            &journal.0, model,
        ))
    })
    .await
}
async fn bootstrap_status(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let requested = query.get("model").map(String::as_str);
    let Some(model) = solstone_core_thinking::local::accepted_model(requested) else {
        return json_error(solstone_core_thinking::local::invalid_model(
            requested.unwrap_or(solstone_core_thinking::local::default_model()),
        ));
    };
    spawn_blocking_response(OwnerReadRole::ThinkingLocalBootstrapStatus, move || {
        json_response(solstone_core_thinking::local::bootstrap_status(
            &journal.0, model,
        ))
    })
    .await
}
async fn models() -> Response {
    json_response(solstone_core_thinking::local::models())
}
async fn runtime(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingLocalRuntime, move || {
        json_response(solstone_core_thinking::local::runtime(&journal.0))
    })
    .await
}

async fn retry_local_runtime(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body) else {
        return missing_request_body(locale);
    };
    const EXPECTED_FIELDS: [&str; 3] = [
        "health_revision",
        "retry_revision",
        "desired_fingerprint_sha256",
    ];
    let field_set_matches = request.len() == EXPECTED_FIELDS.len()
        && EXPECTED_FIELDS
            .iter()
            .all(|field| request.contains_key(*field));
    let fields = field_set_matches.then(|| {
        (
            request["health_revision"].as_u64().filter(|_| {
                request["health_revision"].is_u64() && !request["health_revision"].is_boolean()
            }),
            request["retry_revision"].as_u64().filter(|_| {
                request["retry_revision"].is_u64() && !request["retry_revision"].is_boolean()
            }),
            request["desired_fingerprint_sha256"]
                .as_str()
                .filter(|value| !value.is_empty()),
        )
    });
    let Some((Some(health_revision), Some(retry_revision), Some(desired_fingerprint_sha256))) =
        fields
    else {
        return invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery",
            ),
        );
    };
    match solstone_core_thinking::local::request_runtime_retry(
        &journal.0,
        health_revision,
        retry_revision,
        desired_fingerprint_sha256,
    ) {
        Ok(value) => json_response(value),
        Err(
            solstone_core_thinking::local::RuntimeRetryError::HealthRevisionConflict
            | solstone_core_thinking::local::RuntimeRetryError::RetryRevisionConflict
            | solstone_core_thinking::local::RuntimeRetryError::DesiredFingerprintConflict
            | solstone_core_thinking::local::RuntimeRetryError::PhaseNotFailed
            | solstone_core_thinking::local::RuntimeRetryError::RetryAlreadyRequested,
        ) => invalid_state(text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again",
        )),
        Err(
            solstone_core_thinking::local::RuntimeRetryError::Malformed(_)
            | solstone_core_thinking::local::RuntimeRetryError::Unavailable(_),
        ) => thinking_failure_with_detail(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed",
            ),
        ),
        Err(
            solstone_core_thinking::local::RuntimeRetryError::InvalidProvider(_)
            | solstone_core_thinking::local::RuntimeRetryError::Random,
        ) => thinking_failure(locale),
    }
}

async fn bootstrap_capability(
    journal_root: &std::path::Path,
    locale: &str,
) -> solstone_core_sol_link::http::LocalCapabilityResponse {
    #[cfg(all(test, windows, feature = "full-tests"))]
    if bootstrap_capability_test::admitted(journal_root) {
        return solstone_core_sol_link::http::LocalCapabilityResponse::simple(
            "ok",
            true,
            Vec::new(),
        );
    }
    solstone_core_sol_link::http::compute_local_capability_in(journal_root, locale).await
}

/// Lets a Windows installer test reach the installer branch of the bootstrap
/// route on a host whose real capability check would refuse local thinking.
#[cfg(all(test, windows, feature = "full-tests"))]
pub(crate) mod bootstrap_capability_test {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    static ADMITTED: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

    pub(crate) struct Admitted(PathBuf);

    impl Drop for Admitted {
        fn drop(&mut self) {
            ADMITTED.lock().unwrap().remove(&self.0);
        }
    }

    pub(crate) fn admit(journal_root: &Path) -> Admitted {
        ADMITTED.lock().unwrap().insert(journal_root.to_owned());
        Admitted(journal_root.to_owned())
    }

    pub(super) fn admitted(journal_root: &Path) -> bool {
        ADMITTED.lock().unwrap().contains(journal_root)
    }
}

async fn start_local_bootstrap(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    admitted_root: Option<Extension<Arc<solstone_core_journal_io::JournalRoot>>>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let locale = response_locale(locale);
    let journal = journal.as_ref();
    let Some(model) =
        solstone_core_thinking::local::accepted_model(query.get("model").map(String::as_str))
    else {
        return json_error(solstone_core_thinking::local::invalid_model(
            query.get("model").map(String::as_str).unwrap_or_default(),
        ));
    };
    let capability = bootstrap_capability(&journal.0, locale).await;
    if !capability.admits_local() {
        return json_response(json!({
            "refused": true,
            "reason_code": capability.checks.first().map(|c| c.reason_code).unwrap_or(""),
            "detail": capability.checks.first().map(|c| c.detail.as_str()).unwrap_or(""),
        }));
    }
    #[cfg(windows)]
    {
        let root = journal.0.clone();
        match tokio::task::spawn_blocking(move || crate::thinking_install::reconcile(&root)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => return thinking_failure_with_detail(locale, error),
            Err(_) => return thinking_failure(locale),
        }
    }
    let config = match config(&journal.0) {
        Ok(config) => config,
        Err(response) => return *response,
    };
    let automatic = query.get("automatic").map(String::as_str) == Some("1");
    match solstone_core_thinking::local::start_bootstrap(&journal.0, &config, model) {
        solstone_core_thinking::local::BootstrapResponse::Installed => {
            json_response(json!({"install_state":"installed"}))
        }
        solstone_core_thinking::local::BootstrapResponse::InFlight(_) => json_response(
            solstone_core_thinking::local::bootstrap_status(&journal.0, model),
        ),
        solstone_core_thinking::local::BootstrapResponse::Busy(state) => json_response_with_status(
            StatusCode::CONFLICT,
            json!({"install_state":state,"reason_code":"install_busy"}),
        ),
        solstone_core_thinking::local::BootstrapResponse::ByoEndpointActive => invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active",
            ),
        ),
        solstone_core_thinking::local::BootstrapResponse::HostIneligible(reason) => envelope(
            "host_ineligible",
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on",
            ),
            reason,
            StatusCode::BAD_REQUEST,
        ),
        solstone_core_thinking::local::BootstrapResponse::Start => {
            let path = journal.0.clone();
            match tokio::task::spawn_blocking(move || {
                if solstone_core_local::embedded::supports_key(
                    &solstone_core_local::install::pins::platform_key(),
                ) {
                    let Extension(root) = admitted_root.ok_or("admitted journal unavailable")?;
                    if root.canonical_path() != path {
                        return Err("journal binding changed".into());
                    }
                    crate::thinking_install::start_mobile(root, model, automatic)
                } else if automatic {
                    crate::thinking_install::start_automatic(&path, model)
                } else {
                    crate::thinking_install::start(&path, model)
                }
            })
            .await
            {
                Ok(Ok(payload)) => json_response(payload),
                Ok(Err(error)) => thinking_failure_with_detail(locale, error),
                Err(_) => thinking_failure(locale),
            }
        }
        solstone_core_thinking::local::BootstrapResponse::Unavailable(_) => {
            thinking_failure(locale)
        }
    }
}

async fn cancel_local_bootstrap(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Query(query): Query<HashMap<String, String>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let journal = journal.as_ref();
    let attempt_id = query.get("attempt_id").cloned().or_else(|| {
        request_object(&body).and_then(|o| {
            o.get("attempt_id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
    });
    let Some(attempt_id) = attempt_id.filter(|id| !id.is_empty()) else {
        return invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required",
            ),
        );
    };
    let root = journal.0.clone();
    match tokio::task::spawn_blocking(move || crate::thinking_install::cancel(&root, &attempt_id))
        .await
    {
        Ok(Ok(status)) => json_response(json!(status)),
        Ok(Err(err)) => thinking_failure_with_detail(locale, err),
        Err(_) => thinking_failure(locale),
    }
}

async fn check_brain(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let journal = journal.as_ref();
    let config = match config(&journal.0) {
        Ok(config) => config,
        Err(response) => return *response,
    };
    let sent = send_brain_refresh_request(&journal.0);
    json_response(solstone_core_thinking::brain::check_response_in(
        &journal.0, &config, sent, locale,
    ))
}

async fn confidential_enable(
    locale: Option<Extension<ResponseLocale>>,
    Extension(admitted_root): Extension<Arc<solstone_core_journal_io::JournalRoot>>,
    handoffs: Option<Extension<Arc<ServiceHandoffs>>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    Extension(runtime): Extension<ConfidentialRuntime>,
    override_runtime: Option<Extension<ConfidentialRuntimeOverride>>,
) -> Response {
    let locale = response_locale(locale);
    let handoffs =
        ServiceHandoffs::for_request(handoffs.map(|Extension(owner)| owner), admitted_root);
    if let Some(refusal) = not_offered_refusal(
        locale,
        solstone_core_thinking::confidential::offered_on_this_platform(),
    ) {
        return refusal;
    }
    let config = match handoffs.config() {
        Ok(config) => config.config.unwrap_or_default(),
        Err(_) => return confidential_enable_failed(locale),
    };
    if confidential_configured(&config) {
        return invalid_state(text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up",
        ));
    }
    let (portal_base_url, poll, before_attempt, now, sleep) = match override_runtime {
        Some(Extension(value)) => (
            value.portal_base_url.trim_end_matches('/').to_owned(),
            value.poll,
            value.before_attempt,
            value.now,
            Some(value.sleep),
        ),
        None => (
            runtime.portal_base_url,
            runtime.poll,
            None,
            Arc::new(Instant::now) as Arc<dyn Fn() -> Instant + Send + Sync>,
            None,
        ),
    };
    let (ready, result) = tokio::sync::oneshot::channel();
    let polling_operations = Arc::clone(&operations);
    let reply_operations = Arc::clone(&operations);
    let start = handoffs
        .start(SERVICE_SPP, "enable", operations, move |run| async move {
            let Ok(prepared) = run
                .prepare_consent(portal_base_url.clone(), SERVICE_SPP)
                .await
            else {
                return handoff_error("local_error", None);
            };
            if let Some(hook) = before_attempt
                && run.blocking(move || hook()).await.is_err()
            {
                return interrupted();
            }
            if run.cancelled() {
                return interrupted();
            }
            let effect = Arc::clone(&run);
            let nonce = prepared.nonce.clone();
            let attempt = run
                .blocking(move || {
                    record_confidential_attempt(&effect.root(), &nonce, &|| {
                        if effect.cancelled() {
                            Err("confidential turn-on interrupted".to_owned())
                        } else {
                            Ok(())
                        }
                    })
                })
                .await;
            match attempt {
                Ok(Ok(publication)) if crate::service_handoffs::config_confirmed(&publication) => {}
                Ok(Err(solstone_core_journal_config_write::BoundConfigRefusal::Lock(_))) => {
                    let _ = ready.send(Err(true));
                    return handoff_error("write_failed", None);
                }
                _ => return handoff_error("write_failed", None),
            }
            let Some(operation) = run.publish_portal(prepared.portal_url) else {
                return interrupted();
            };
            let _ = ready.send(Ok(operation));
            run_confidential_handoff(
                run,
                polling_operations,
                portal_base_url,
                prepared.nonce,
                poll,
                now,
                sleep,
            )
            .await
        })
        .await;
    let handle = match start {
        Err(crate::service_handoffs::StartRefused::Busy) => return service_busy(locale),
        Err(crate::service_handoffs::StartRefused::Stopped) => {
            return confidential_enable_failed(locale);
        }
        Ok(handle) => handle,
    };
    let prepared = result.await;
    if !matches!(&prepared, Ok(Ok(_))) {
        reply_operations
            .wait_until_closed(SERVICE_SPP, handle)
            .await;
    }
    match prepared {
        Ok(Ok(operation)) => json_response_with_status(
            StatusCode::ACCEPTED,
            json!({"success":true,"service":SERVICE_SPP,"operation":crate::window_catalog::localize_handoff(remap_operation(operation), locale, handoffs.configured_language())}),
        ),
        Ok(Err(true)) => thinking_config_busy_response(locale),
        _ => match reply_operations.operation_for_handle(SERVICE_SPP, handle) {
            Some(operation) if operation["phase"] == "revoked" => json_response_with_status(
                StatusCode::ACCEPTED,
                json!({"success":true,"service":SERVICE_SPP,"operation":crate::window_catalog::localize_handoff(remap_operation(operation), locale, handoffs.configured_language())}),
            ),
            _ => confidential_enable_failed(locale),
        },
    }
}

async fn confidential_disable(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
) -> Response {
    let locale = response_locale(locale);
    operations.cancel(SERVICE_SPP, handoff_result(HandoffCode::Revoked));
    match disable_confidential(&journal.0) {
        Ok(outcome) => {
            // Audio is transcribed here from now on, and recordings may have waited for that.
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            {
                let root = journal.0.clone();
                tokio::task::spawn_blocking(move || {
                    solstone_core_system::speech_routing::ask_to_recheck_waiting_speech(&root)
                });
            }
            json_response(json!({
                "success": true,
                "service": SERVICE_SPP,
                "result": {
                    "was_enabled": outcome.was_enabled,
                    "credential_preserved": outcome.credential_preserved,
                },
            }))
        }
        Err(solstone_core_thinking::MutationError::ConfigLock(_)) => {
            thinking_config_busy_response(locale)
        }
        Err(_) => envelope(
            "settings_operation_failed",
            text(
                locale,
                "journal.window.thinking.response.error.confidential.off.status",
            ),
            text(locale, "journal.window.thinking.error.status.generic"),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

async fn confidential_recheck(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = response_locale(locale);
    let journal = journal.as_ref();
    let config = match config(&journal.0) {
        Ok(config) => config,
        Err(response) => return *response,
    };
    if !solstone_core_thinking::confidential::confidential_enabled(&config) {
        return invalid_state(text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active",
        ));
    }
    let sent = send_brain_refresh_request(&journal.0);
    json_response(solstone_core_thinking::brain::check_response_in(
        &journal.0, &config, sent, locale,
    ))
}

/// With no hardware check on this platform, turning confidential processing on
/// is refused before any consent link is made.
fn not_offered_refusal(locale: &str, offered: bool) -> Option<Response> {
    (!offered).then(|| {
        invalid_state(text(
            locale,
            "journal.window.thinking.error.confidential.platform",
        ))
    })
}

fn confidential_configured(config: &serde_json::Map<String, Value>) -> bool {
    config
        .get("services")
        .and_then(Value::as_object)
        .is_some_and(|services| services.get("confidential").is_some_and(Value::is_object))
}

#[allow(dead_code)]
fn confidential_instance_id(journal: &Path) -> Option<String> {
    let ca_dir = journal.join("link").join("ca");
    let derived = std::fs::read_to_string(ca_dir.join("cert.pem"))
        .ok()
        .zip(std::fs::read_to_string(ca_dir.join("private.pem")).ok())
        .and_then(|(certificate, private_key)| load_ca(&certificate, &private_key).ok())
        .and_then(|ca| jid_from_spki(ca.spki_der()).ok());
    derived.or_else(|| {
        std::fs::read_to_string(journal.join("link").join("state.json"))
            .ok()
            .and_then(|contents| serde_json::from_str::<Value>(&contents).ok())
            .and_then(|state| {
                state
                    .get("instance_id")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            })
    })
}

async fn handoff_sleep(
    run: &HandoffRun,
    duration: Duration,
    override_sleep: &Option<Arc<dyn Fn(Duration) + Send + Sync>>,
) -> bool {
    if let Some(sleep) = override_sleep {
        let sleep = Arc::clone(sleep);
        run.blocking(move || sleep(duration)).await.is_ok() && !run.cancelled()
    } else {
        run.sleep(duration).await
    }
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
async fn spawn_confidential_handoff(
    handoffs: Arc<ServiceHandoffs>,
    operations: Arc<OperationRegistry>,
    handle: solstone_core_thinking::confidential::OperationHandle,
    portal_base_url: String,
    nonce: String,
    poll: Arc<dyn ConfidentialPoll>,
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
    sleep: Option<Arc<dyn Fn(Duration) + Send + Sync>>,
) {
    handoffs
        .spawn(
            SERVICE_SPP,
            operations.clone(),
            handle,
            move |run| async move {
                run_confidential_handoff(run, operations, portal_base_url, nonce, poll, now, sleep)
                    .await
            },
        )
        .await;
}

#[allow(clippy::too_many_arguments)]
async fn run_confidential_handoff(
    run: Arc<HandoffRun>,
    operations: Arc<OperationRegistry>,
    portal_base_url: String,
    nonce: String,
    poll: Arc<dyn ConfidentialPoll>,
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
    sleep: Option<Arc<dyn Fn(Duration) + Send + Sync>>,
) -> HandoffResult {
    let handle = run.operation();
    if !operations.mark_waiting(SERVICE_SPP, handle) {
        return interrupted();
    }
    let mut deadline = now() + Duration::from_secs(15 * 60);
    let mut first_subscription = true;
    loop {
        if run.cancelled() {
            return interrupted();
        }
        let poll = poll.clone();
        let base_url = portal_base_url.clone();
        let poll_nonce = nonce.clone();
        let polled = run
            .blocking(move || poll.poll(&base_url, &poll_nonce))
            .await;
        if run.cancelled() {
            return interrupted();
        }
        match polled {
            Ok(PollOutcome::Continue) if now() < deadline => {
                if !handoff_sleep(&run, Duration::from_secs(1), &sleep).await {
                    return interrupted();
                }
            }
            Ok(PollOutcome::Continue) => return handoff_error("consent_timeout", None),
            Ok(PollOutcome::Failed { token, detail }) => {
                return handoff_error(&token, detail);
            }
            Ok(PollOutcome::EarlyAccess) => {
                return HandoffResult {
                    phase: Phase::EarlyAccess,
                    guidance: None,
                    retryable: false,
                    subscribe_url: None,
                };
            }
            Ok(PollOutcome::NeedsSubscription { subscribe_url }) => {
                if first_subscription {
                    deadline = now() + Duration::from_secs(60 * 60);
                    first_subscription = false;
                }
                if now() >= deadline {
                    return handoff_error("consent_timeout", None);
                }
                if !operations.note_subscribing(SERVICE_SPP, handle, subscribe_url) {
                    return interrupted();
                }
                if !handoff_sleep(&run, Duration::from_secs(5), &sleep).await {
                    return interrupted();
                }
            }
            Ok(PollOutcome::JournalLimit { subscribe_url }) => {
                return HandoffResult {
                    phase: Phase::JournalLimit,
                    guidance: None,
                    retryable: false,
                    subscribe_url: Some(subscribe_url),
                };
            }
            Ok(PollOutcome::Success(payload)) => {
                let effect = Arc::clone(&run);
                let nonce = nonce.clone();
                let result = run
                    .blocking(move || {
                        provision_confidential_handoff(&effect.root(), &payload, &nonce, || {
                            !effect.cancelled()
                        })
                    })
                    .await;
                return match result {
                    Ok(Ok(publication))
                        if crate::service_handoffs::config_confirmed(&publication) =>
                    {
                        HandoffResult {
                            phase: Phase::Enabled,
                            guidance: Some(NOT_VERIFIED_GUIDANCE.to_owned()),
                            retryable: false,
                            subscribe_url: None,
                        }
                    }
                    _ if run.cancelled() => interrupted(),
                    Ok(Err(error)) => provision_error_handoff(&error),
                    Ok(Ok(publication)) => {
                        log::warn!(
                            "confidential configuration was published with uncertainty: {publication:?}"
                        );
                        handoff_error("local_error", None)
                    }
                    Err(_) => interrupted(),
                };
            }
            Err(_) => return interrupted(),
        }
    }
}

fn remap_operation(mut operation: Value) -> Value {
    let Some(phase) = operation
        .get("phase")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return operation;
    };
    let product = [
        ("starting", "starting"),
        ("waiting", "waiting"),
        ("enabled", "not_verified"),
        ("early_access", "early_access"),
        ("error", "repair_needed"),
    ]
    .into_iter()
    .find_map(|(raw, product)| (phase == raw).then_some(product))
    .unwrap_or(&phase);
    operation["phase"] = Value::String(product.to_owned());
    operation
}

fn service_busy(locale: &str) -> Response {
    envelope(
        "service_busy",
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned",
        ),
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.operation.already.running",
        ),
        StatusCode::SERVICE_UNAVAILABLE,
    )
}

fn brain_refresh_argv() -> Option<Vec<String>> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    brain_refresh_argv_in(&dir)
}

fn brain_refresh_argv_in(dir: &Path) -> Option<Vec<String>> {
    brain_refresh_argv_for_platform(dir, cfg!(windows))
}

fn brain_refresh_argv_for_platform(dir: &Path, windows_package: bool) -> Option<Vec<String>> {
    brain_refresh_argv_for_platform_kind(
        dir,
        windows_package,
        cfg!(any(target_os = "android", target_os = "ios")),
    )
}

fn brain_refresh_argv_for_platform_kind(
    dir: &Path,
    windows_package: bool,
    mobile_package: bool,
) -> Option<Vec<String>> {
    if mobile_package {
        return Some(vec![
            "solstone".to_owned(),
            "journal".to_owned(),
            "brain".to_owned(),
            "refresh".to_owned(),
        ]);
    }
    if windows_package {
        let exe = dir.join("solstone.exe");
        if exe.is_file() {
            let path = exe.to_str()?.to_owned();
            Some(vec![
                path,
                "journal".to_owned(),
                "brain".to_owned(),
                "refresh".to_owned(),
            ])
        } else {
            None
        }
    } else {
        let path =
            solstone_core_journal_cli::sibling_native_in_dir(dir, "solstone-core-journal").ok()?;
        let path = path.to_str()?.to_owned();
        Some(vec![path, "brain".to_owned(), "refresh".to_owned()])
    }
}

pub(crate) fn send_brain_refresh_request(journal_root: &Path) -> bool {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let Some(cmd) = brain_refresh_argv() else {
        return false;
    };
    let mut extra = Map::new();
    extra.insert("cmd".to_owned(), json!(cmd));
    extra.insert(
        "ref".to_owned(),
        json!(format!(
            "brain-refresh:thinking:{}-{counter}",
            i64::try_from(jiff::Timestamp::now().as_nanosecond()).unwrap_or(0)
        )),
    );
    let envelope = CallosumEnvelope {
        tract: "supervisor".to_owned(),
        event: "request".to_owned(),
        ts: None,
        extra,
    };
    let Ok(mut line) = serde_json::to_string(&envelope) else {
        return false;
    };
    line.push('\n');
    let sender = CallosumOneShotSender::new(
        journal_root.join("health/callosum.sock"),
        Duration::from_secs(1),
    );
    sender.send_line(&line).is_ok()
}

async fn generators(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingGenerators, move || {
        match config(&journal.0) {
            Ok(config) => match solstone_core_thinking::generators::generators(&config) {
                Ok(value) => json_response(value),
                Err(detail) => server_error(detail),
            },
            Err(response) => *response,
        }
    })
    .await
}
async fn validate_keys(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingValidateKeys, move || {
        match config(&journal.0) {
            // This GET deliberately does not probe providers, so configured keys
            // report `validation_unavailable`. The reference GET probes live
            // providers; that is a knowing divergence, not an unfinished stub.
            // POST is the deliberate real-probe path.
            Ok(config) => json_response(solstone_core_thinking::providers::validate_keys_with(
                &config,
                &UnavailableValidator,
            )),
            Err(response) => *response,
        }
    })
    .await
}

async fn save_key(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body) else {
        return missing_request_body(locale);
    };
    let env_var = request
        .get("env_var")
        .or_else(|| request.get("key"))
        .and_then(Value::as_str);
    let Some(env_var) = env_var.filter(|value| key_provider(value).is_some()) else {
        return invalid_config(
            locale,
            format!(
                "Invalid env var: {}. Must be one of: GOOGLE_API_KEY, ANTHROPIC_API_KEY, OPENAI_API_KEY",
                request
                    .get("env_var")
                    .or_else(|| request.get("key"))
                    .map(json_display)
                    .unwrap_or_else(|| "None".to_owned())
            ),
        );
    };
    let value = match request.get("value") {
        None => "",
        Some(Value::String(value)) => value.as_str(),
        Some(_) => {
            return invalid_request(
                locale,
                text(
                    locale,
                    "journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string",
                ),
            );
        }
    };
    let value = value.trim();
    let provider = key_provider(env_var).expect("checked provider");
    let admitted = match solstone_core_journal_io::JournalRoot::open(&journal.0) {
        Ok(root) => Arc::new(root),
        Err(error) => {
            log::warn!("thinking key save refused the journal root: {error}");
            return mutation_error(locale, solstone_core_thinking::MutationError::StaleProbe);
        }
    };
    if let Err(error) = admitted.revalidate_canonical_binding() {
        log::warn!("thinking key save refused the journal root: {error}");
        return mutation_error(locale, solstone_core_thinking::MutationError::StaleProbe);
    }
    let identity = admitted.identity();
    let (pre_probe_key, pre_probe_entry) = match solstone_core_thinking::read_config(&journal.0) {
        Ok(config) => {
            let key = config
                .get("env")
                .and_then(Value::as_object)
                .and_then(|env| env.get(env_var))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned();
            let entry = config
                .get("providers")
                .and_then(Value::as_object)
                .and_then(|providers| providers.get("key_validation"))
                .and_then(Value::as_object)
                .and_then(|entries| entries.get(provider))
                .cloned();
            (key, entry)
        }
        Err(error) => {
            return mutation_error(locale, solstone_core_thinking::MutationError::Read(error));
        }
    };
    if let Err(error) = admitted.revalidate_canonical_binding() {
        log::warn!("thinking key save refused the journal root: {error}");
        return mutation_error(locale, solstone_core_thinking::MutationError::StaleProbe);
    }
    if admitted.identity() != identity {
        log::warn!("thinking key save refused a replaced journal root");
        return mutation_error(locale, solstone_core_thinking::MutationError::StaleProbe);
    }
    let validation_witness = if value.is_empty() {
        None
    } else {
        match solstone_core_brain::capture_credential_validation_bound(
            admitted.clone(),
            &journal.0,
            solstone_core_brain::CredentialHoldTarget::Managed {
                provider,
                credential: value,
            },
        ) {
            Ok(witness) => Some(witness),
            Err(error) => {
                log::warn!("thinking key validation lost its local authority: {error}");
                return mutation_error(locale, solstone_core_thinking::MutationError::StaleProbe);
            }
        }
    };
    let validation = if value.is_empty() {
        None
    } else {
        let validator = match one_shot_validator(locale, &journal.0) {
            Ok(validator) => validator,
            Err(response) => return *response,
        };
        let result = validator.validate(provider, value).unwrap_or_else(
            |error| json!({"valid":false,"reason_code":"validation_unavailable","error":error}),
        );
        let mut result = result.as_object().cloned().unwrap_or_default();
        result.insert(
            "timestamp".to_owned(),
            Value::String(solstone_core_time::utc_rfc3339(jiff::Timestamp::now())),
        );
        Some(Value::Object(result))
    };
    match solstone_core_thinking::providers::save_key(
        &journal.0,
        &admitted,
        &solstone_core_thinking::providers::Cancellation::never(),
        env_var,
        provider,
        value,
        validation,
        &pre_probe_key,
        pre_probe_entry.as_ref(),
        validation_witness,
    ) {
        Ok(value) => json_response(value),
        Err(error) => mutation_error(locale, error),
    }
}

async fn persist_key_validations(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = response_locale(locale);
    let validator = match one_shot_validator(locale, &journal.0) {
        Ok(validator) => validator,
        Err(_) => return key_check_failed(locale),
    };
    match solstone_core_thinking::providers::persist_key_validations(&journal.0, &validator) {
        Ok(value) => json_response(value),
        Err(
            error @ (solstone_core_thinking::MutationError::ConfigLock(_)
            | solstone_core_thinking::MutationError::ActionLog(_)),
        ) => mutation_error(locale, error),
        Err(_) => key_check_failed(locale),
    }
}

async fn check_key(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body) else {
        return missing_request_body(locale);
    };
    let Some(env_var) = request
        .get("env_var")
        .and_then(Value::as_str)
        .filter(|value| key_provider(value).is_some())
    else {
        return invalid_config(
            locale,
            format!(
                "Invalid env var: {}. Must be one of: GOOGLE_API_KEY, ANTHROPIC_API_KEY, OPENAI_API_KEY",
                request
                    .get("env_var")
                    .map(json_display)
                    .unwrap_or_else(|| "None".to_owned())
            ),
        );
    };
    let Some(value) = request.get("value").unwrap_or(&Value::Null).as_str() else {
        return invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string",
            ),
        );
    };
    let value = value.trim();
    if value.is_empty() {
        return invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty",
            ),
        );
    }
    let validator = match one_shot_validator(locale, &journal.0) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    browser_validation(
        validator
            .validate(key_provider(env_var).expect("checked"), value)
            .unwrap_or_else(
                |error| json!({"valid":false,"reason_code":"validation_unavailable","error":error}),
            ),
        json!({"provider":key_provider(env_var).expect("checked")}),
    )
}

async fn validate_model(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body).filter(|value| !value.is_empty()) else {
        return missing_request_body(locale);
    };
    let Some(provider) = request
        .get("provider")
        .and_then(Value::as_str)
        .filter(|value| matches!(*value, "anthropic" | "google" | "openai"))
    else {
        return invalid_request(
            locale,
            format!(
                "Invalid provider: {}. Must be one of: anthropic, google, openai",
                request
                    .get("provider")
                    .map(json_display)
                    .unwrap_or_else(|| "None".to_owned())
            ),
        );
    };
    let Some(model) = request
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return invalid_request(
            locale,
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty",
            ),
        );
    };
    let config = match solstone_core_thinking::read_config(&journal.0) {
        Ok(value) => value,
        Err(_error) => return thinking_failure(locale),
    };
    let env_var = match provider {
        "google" => "GOOGLE_API_KEY",
        "anthropic" => "ANTHROPIC_API_KEY",
        "openai" => "OPENAI_API_KEY",
        _ => unreachable!(),
    };
    let key = config
        .get("env")
        .and_then(Value::as_object)
        .and_then(|env| env.get(env_var))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let identity = json!({"provider":provider,"model":model});
    let Some(key) = key else {
        return browser_validation(
            json!({"valid":false,"reason_code":"key_missing","error":"No stored API key for provider."}),
            identity,
        );
    };
    let validator = match one_shot_validator(locale, &journal.0) {
        Ok(value) => value,
        Err(response) => return *response,
    };
    browser_validation(
        validator
            .validate_model(provider, model, key)
            .unwrap_or_else(
                |error| json!({"valid":false,"reason_code":"validation_unavailable","error":error}),
            ),
        identity,
    )
}

async fn update_providers(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body).filter(|request| !request.is_empty()) else {
        return missing_request_body(locale);
    };
    let unknown: Vec<_> = request
        .keys()
        .filter(|key| {
            !matches!(
                key.as_str(),
                "lane" | "provider" | "model" | "google_model_resolution_targets"
            )
        })
        .cloned()
        .collect();
    if !unknown.is_empty() {
        return invalid_config(
            locale,
            format!("Unknown provider fields: {}", unknown.join(", ")),
        );
    }
    let Some(lane_value) = request.get("lane") else {
        return missing_field(locale, "lane");
    };
    let Some(lane) = lane_value.as_str() else {
        return invalid_config(
            locale,
            format!(
                "Invalid lane: {}. Must be one of: byo, confidential, local",
                json_display(lane_value)
            ),
        );
    };
    let update = match solstone_core_thinking::providers::resolve_provider_update(
        &journal.0, lane, &request,
    ) {
        Ok(update) => update,
        Err(solstone_core_thinking::providers::ProviderRequestError::InvalidInput(detail)) => {
            return invalid_config(locale, detail);
        }
        Err(solstone_core_thinking::providers::ProviderRequestError::ModelMissing(detail)) => {
            return envelope(
                "invalid_config_value",
                text(
                    locale,
                    "journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with",
                ),
                detail,
                StatusCode::BAD_REQUEST,
            );
        }
        Err(solstone_core_thinking::providers::ProviderRequestError::InvalidState(detail)) => {
            return invalid_state(detail);
        }
        Err(solstone_core_thinking::providers::ProviderRequestError::ConfigUnreadable(_)) => {
            return thinking_failure(locale);
        }
        Err(solstone_core_thinking::providers::ProviderRequestError::Reason {
            reason_code,
            detail,
        }) => {
            return envelope(
                reason_code,
                text(
                    locale,
                    "journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved",
                ),
                detail,
                StatusCode::BAD_REQUEST,
            );
        }
    };
    match solstone_core_thinking::providers::update_providers_in(
        &journal.0,
        update,
        crate::window_catalog::localize_handoff(
            operations.operation(SERVICE_SPP),
            locale,
            solstone_core_journal_config::read_configured_language(&journal.0),
        ),
        locale,
    ) {
        Ok(value) => json_response(value),
        Err(solstone_core_thinking::providers::ProviderUpdateError::Mutation(error)) => {
            mutation_error(locale, error)
        }
        Err(solstone_core_thinking::providers::ProviderUpdateError::Confidential(detail)) => {
            invalid_state(detail)
        }
    }
}

async fn update_endpoint(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let Some(request) = request_object(&body) else {
        return missing_request_body(locale);
    };
    let Some(endpoint_url) = request
        .get("endpoint_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return missing_field(locale, "endpoint_url");
    };
    let Some(normalized) = normalize_endpoint(endpoint_url) else {
        return envelope(
            "invalid_config_value",
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with",
            ),
            text(
                locale,
                "journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http",
            ),
            StatusCode::BAD_REQUEST,
        );
    };
    let Some(served_model_id) = request
        .get("served_model_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return missing_field(locale, "served_model_id");
    };
    let credential = match request.get("credential") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(value)) => Some(Some(value.clone())),
        Some(_) => return invalid_request(locale, "credential"),
    };
    endpoint_result(
        locale,
        solstone_core_thinking::local::update_endpoint(
            &journal.0,
            normalized,
            served_model_id.to_owned(),
            credential,
        ),
    )
}

async fn clear_endpoint(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = response_locale(locale);
    endpoint_result(
        locale,
        solstone_core_thinking::local::clear_endpoint(&journal.0),
    )
}

async fn check_local_endpoint_image(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    check_override: Option<Extension<EndpointCheckOverride>>,
) -> Response {
    let locale = response_locale(locale);
    let config = match solstone_core_thinking::read_config(&journal.0) {
        Ok(value) => value,
        Err(_error) => return thinking_failure(locale),
    };
    let resolution = solstone_core_local::endpoint::resolve_local_endpoint(&config);
    let own_endpoint = matches!(
        resolution,
        solstone_core_local::endpoint::LocalEndpointResolution::Byo(endpoint)
            if !endpoint.is_confidential
    );
    if !own_endpoint {
        return json_response(json!({"image_check":{"status":"not_applicable"}}));
    }
    let journal_root = journal.0.clone();
    let check = tokio::task::spawn_blocking(move || {
        if let Some(Extension(custom)) = check_override {
            (custom.check)(&journal_root)
        } else {
            solstone_core_thinking::endpoint_schema::check_endpoint(&journal_root)
        }
    })
    .await;
    match check {
        Ok(Ok(check)) => json_response(check.to_json()),
        Ok(Err(())) | Err(_) => json_response(json!({
            "image_check": {
                "status": "unchecked",
                "reason": "unavailable",
            }
        })),
    }
}

fn endpoint_result(
    locale: &str,
    result: Result<Value, solstone_core_thinking::local::EndpointMutationError>,
) -> Response {
    match result {
        Ok(value) => json_response(value),
        Err(solstone_core_thinking::local::EndpointMutationError::Mutation(error)) => {
            mutation_error(locale, error)
        }
        Err(solstone_core_thinking::local::EndpointMutationError::Confidential(detail)) => {
            invalid_state(detail)
        }
    }
}

async fn endpoint_options() -> Response {
    StatusCode::NO_CONTENT.into_response()
}

async fn endpoint_get_not_allowed() -> Response {
    Response::builder()
        .status(StatusCode::METHOD_NOT_ALLOWED)
        .header(header::ALLOW, "POST, DELETE, OPTIONS")
        .body(Body::empty())
        .expect("method refusal builds")
}

async fn update_generators(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    if body.is_empty() {
        return missing_request_body(locale);
    }
    let Some(request) = request_object(&body).filter(|request| !request.is_empty()) else {
        return missing_request_body(locale);
    };
    for (key, update) in &request {
        let Some(update) = update.as_object() else {
            continue;
        };
        for field in ["disabled"] {
            if update.contains_key(field) && !update[field].is_boolean() {
                return invalid_config(locale, format!("{field} must be boolean for {key}"));
            }
        }
    }
    match solstone_core_thinking::generators::update_overrides(&journal.0, &request) {
        Ok(()) => match solstone_core_thinking::read_config(&journal.0) {
            Ok(config) => match solstone_core_thinking::generators::generators(&config) {
                Ok(value) => json_response(value),
                Err(_error) => thinking_failure(locale),
            },
            Err(_error) => thinking_failure(locale),
        },
        Err(error) => mutation_error(locale, error),
    }
}

fn config(journal: &Path) -> Result<serde_json::Map<String, Value>, Box<Response>> {
    solstone_core_thinking::read_config(journal)
        .map_err(|error| Box::new(server_error(error.to_string())))
}
fn json_error(value: Value) -> Response {
    json_response_with_status(StatusCode::BAD_REQUEST, value)
}
fn json_response(value: Value) -> Response {
    json_response_with_status(StatusCode::OK, value)
}
fn json_response_with_status(status: StatusCode, value: Value) -> Response {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!("{}\n", flask_json(&value))))
        .expect("JSON response builds")
}
fn flask_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => flask_string(value),
        Value::Array(values) => format!(
            "[{}]",
            values.iter().map(flask_json).collect::<Vec<_>>().join(",")
        ),
        Value::Object(values) => {
            let mut fields: Vec<_> = values.iter().collect();
            fields.sort_unstable_by(|left, right| left.0.cmp(right.0));
            format!(
                "{{{}}}",
                fields
                    .into_iter()
                    .map(|(key, value)| format!("{}:{}", flask_string(key), flask_json(value)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}
fn flask_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' || !character.is_ascii() => {
                let code = character as u32;
                if code <= 0xffff {
                    output.push_str(&format!("\\u{code:04x}"));
                } else {
                    let code = code - 0x1_0000;
                    output.push_str(&format!(
                        "\\u{:04x}\\u{:04x}",
                        0xd800 + (code >> 10),
                        0xdc00 + (code & 0x3ff)
                    ));
                }
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}
fn server_error(detail: String) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        detail,
    )
        .into_response()
}

fn request_object(body: &Bytes) -> Option<Map<String, Value>> {
    serde_json::from_slice::<Value>(body)
        .ok()?
        .as_object()
        .cloned()
}

fn key_provider(env_var: &str) -> Option<&'static str> {
    match env_var {
        "GOOGLE_API_KEY" => Some("google"),
        "ANTHROPIC_API_KEY" => Some("anthropic"),
        "OPENAI_API_KEY" => Some("openai"),
        _ => None,
    }
}

fn one_shot_validator(
    locale: &str,
    journal: &Path,
) -> Result<solstone_core_thinking::providers::OneShotKeyValidator, Box<Response>> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = locale;
        Ok(solstone_core_thinking::providers::OneShotKeyValidator::embedded(journal.to_path_buf()))
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = journal;
        solstone_core_thinking::providers::OneShotKeyValidator::sibling()
            .map_err(|_error| Box::new(thinking_failure(locale)))
    }
}

fn browser_validation(result: Value, identity: Value) -> Response {
    let valid = result.get("valid").and_then(Value::as_bool) == Some(true);
    let mut response = serde_json::Map::from_iter([(String::from("valid"), Value::Bool(valid))]);
    if let Some(identity) = identity.as_object() {
        response.extend(identity.clone());
    }
    if !valid {
        response.insert(
            "reason_code".to_owned(),
            result.get("reason_code").cloned().unwrap_or(Value::Null),
        );
    }
    if let Some(reason) = result.get("probe_reason_code") {
        response.insert("probe_reason_code".to_owned(), reason.clone());
    }
    json_response(Value::Object(response))
}

fn json_display(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Null => "None".to_owned(),
        value => value.to_string(),
    }
}

fn normalize_endpoint(value: &str) -> Option<String> {
    let value = value.trim();
    // Owners paste `HTTPS://…` too; the scheme is case-insensitive, so accept it
    // and store it lowercased.
    let scheme = ["http://", "https://"].into_iter().find(|prefix| {
        value
            .get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
            && !value[prefix.len()..]
                .split('/')
                .next()
                .unwrap_or("")
                .is_empty()
    })?;
    let value = format!("{scheme}{}", &value[scheme.len()..]);
    let value = value.trim_end_matches('/');
    Some(
        value
            .strip_suffix("/v1")
            .unwrap_or(value)
            .trim_end_matches('/')
            .to_owned(),
    )
}

fn envelope(
    reason: &str,
    message: impl Into<String>,
    detail: impl Into<String>,
    status: StatusCode,
) -> Response {
    error_envelope(reason, message, detail, status).into_response()
}

fn missing_request_body(locale: &str) -> Response {
    envelope(
        "missing_request_body",
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in",
        ),
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.no.data.provided",
        ),
        StatusCode::BAD_REQUEST,
    )
}
fn missing_field(locale: &str, detail: impl Into<String>) -> Response {
    envelope(
        "missing_required_field",
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing",
        ),
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn invalid_config(locale: &str, detail: impl Into<String>) -> Response {
    envelope(
        "invalid_config_value",
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved",
        ),
        detail,
        StatusCode::BAD_REQUEST,
    )
}
fn invalid_request(locale: &str, detail: impl Into<String>) -> Response {
    envelope(
        "invalid_request_value",
        text(
            locale,
            "journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t",
        ),
        detail,
        StatusCode::BAD_REQUEST,
    )
}
/// A refusal the owner can act on ("turn off confidential processing first,
/// ..."). The page shows `error` and never `detail`, so the refusal is the
/// message; `detail` repeats it for the diagnostic console and older readers.
fn invalid_state(refusal: impl Into<String>) -> Response {
    let refusal = refusal.into();
    envelope(
        "invalid_operation_for_state",
        &refusal,
        refusal.clone(),
        StatusCode::BAD_REQUEST,
    )
}
/// Turning confidential processing on failed before the handoff started. The
/// owner pressed "turn on", so the refusal names that, not a save.
fn confidential_enable_failed(locale: &str) -> Response {
    envelope(
        "settings_operation_failed",
        text(
            locale,
            "journal.window.thinking.response.error.confidential.on.status",
        ),
        text(locale, "journal.window.thinking.error.status.generic"),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
/// The change committed but its audit append was not confirmed. The complete
/// row may already be present, so report uncertainty without claiming absence.
fn saved_unlogged(locale: &str) -> Response {
    envelope(
        "settings_saved_unlogged",
        text(
            locale,
            "journal.window.thinking.response.error.log.unconfirmed.status",
        ),
        text(locale, "journal.window.thinking.error.status.generic"),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
/// Checking a saved key failed before any answer came back from the provider.
fn key_check_failed(locale: &str) -> Response {
    envelope(
        "settings_operation_failed",
        text(
            locale,
            "journal.window.thinking.response.error.key.check.status",
        ),
        text(locale, "journal.window.thinking.error.status.generic"),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
fn thinking_failure(locale: &str) -> Response {
    thinking_failure_with_detail(
        locale,
        text(locale, "journal.window.thinking.error.status.generic"),
    )
}
fn thinking_failure_with_detail(locale: &str, detail: impl Into<String>) -> Response {
    envelope(
        "settings_operation_failed",
        text(locale, "journal.window.thinking.error.status.save"),
        detail,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
}
fn mutation_error(locale: &str, error: solstone_core_thinking::MutationError) -> Response {
    match error {
        solstone_core_thinking::MutationError::ConfigLock(_) => {
            thinking_config_busy_response(locale)
        }
        solstone_core_thinking::MutationError::ConfigLoad(_error) => thinking_failure(locale),
        solstone_core_thinking::MutationError::ConfigWrite(_error) => thinking_failure(locale),
        solstone_core_thinking::MutationError::Read(_error) => thinking_failure(locale),
        solstone_core_thinking::MutationError::ActionLog(_error) => saved_unlogged(locale),
        solstone_core_thinking::MutationError::StaleProbe => thinking_failure(locale),
    }
}

#[allow(dead_code)] // Wired by Thinking write routes in Thinking write-route chunks.
fn thinking_config_busy_response(locale: &str) -> Response {
    error_envelope(
        "config_busy",
        text(locale, "journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved"),
        text(locale, "journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again"),
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

#[derive(Debug, serde::Deserialize, Default)]
struct ChatGptBeginBody {
    /// Where the solstone app showing this journal catches the browser's return. Absent, this
    /// journal listens for it itself.
    #[serde(default)]
    redirect_uri: Option<String>,
}

async fn chatgpt_sign_in(
    locale: Option<Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let brokered = serde_json::from_slice::<ChatGptBeginBody>(&body)
        .ok()
        .and_then(|body| body.redirect_uri);
    let begun = match brokered.as_deref() {
        Some(redirect_uri) => {
            solstone_core_thinking::chatgpt::begin_brokered_sign_in(&journal.0, redirect_uri)
        }
        None => solstone_core_thinking::chatgpt::begin_sign_in(&journal.0),
    };
    match begun {
        Ok(attempt) => {
            let mut answer = json!({
                "attempt_id": attempt.attempt_id,
                "authorize_url": attempt.authorize_url,
            });
            if attempt.listener.is_none() {
                // A brokered attempt has no listener here. The app checks the state the browser
                // returns with, and the attempt finishes when the app hands its callback to the
                // finish route.
                answer["expected_state"] = json!(attempt.state);
            } else {
                let j = journal.0.clone();
                let copy = solstone_core_thinking::chatgpt::CallbackCopy {
                    success: text(locale, "journal.window.oauth.callback.success"),
                    failure: text(locale, "journal.window.oauth.callback.failure"),
                };
                std::thread::spawn(move || {
                    let transport = solstone_core_thinking::chatgpt::UreqTransport;
                    let _ = solstone_core_thinking::chatgpt::finish_sign_in_with_copy(
                        &j,
                        &transport,
                        &attempt,
                        None,
                        Duration::from_secs(600),
                        &copy,
                    );
                });
            }
            json_response(answer)
        }
        Err(err) => chatgpt_credential_error_response(err),
    }
}

async fn chatgpt_sign_in_status(UrlPath(attempt_id): UrlPath<String>) -> Response {
    let status = solstone_core_thinking::chatgpt::attempt_status(&attempt_id);
    json_response(serde_json::to_value(status).unwrap_or_else(|_| json!({})))
}

#[derive(Debug, serde::Deserialize, Default)]
struct ChatGptFinishBody {
    #[serde(default)]
    redirect_url: Option<String>,
    #[serde(default)]
    callback_url: Option<String>,
    #[serde(default)]
    url: Option<String>,
}

fn chatgpt_pasted_redirect(body: &Bytes) -> Option<String> {
    let parsed: ChatGptFinishBody = serde_json::from_slice(body).ok()?;
    parsed.redirect_url.or(parsed.callback_url).or(parsed.url)
}

fn chatgpt_finish_response(
    result: Result<
        solstone_core_thinking::chatgpt::SignInResult,
        solstone_core_thinking::chatgpt::ClosedOutcome,
    >,
) -> Response {
    let (outcome, saved_unlogged) = match result {
        Ok(res) => (res.outcome, res.saved_unlogged),
        Err(outcome) => (outcome, false),
    };
    chatgpt_saved_response(json!({ "reason": outcome.as_str() }), saved_unlogged)
}

/// A change that was saved. One whose action-log line couldn't be written says so.
fn chatgpt_saved_response(mut answer: Value, saved_unlogged: bool) -> Response {
    if saved_unlogged {
        answer["saved_unlogged"] = json!(true);
    }
    json_response(answer)
}

async fn chatgpt_sign_in_finish(
    Extension(journal): Extension<Arc<JournalRoot>>,
    body: Bytes,
) -> Response {
    let callback = chatgpt_pasted_redirect(&body);
    let transport = solstone_core_thinking::chatgpt::UreqTransport;
    chatgpt_finish_response(solstone_core_thinking::chatgpt::finish_active_sign_in(
        &journal.0,
        &transport,
        callback.as_deref(),
        Duration::from_secs(30),
    ))
}

async fn chatgpt_sign_in_finish_named(
    Extension(journal): Extension<Arc<JournalRoot>>,
    UrlPath(attempt_id): UrlPath<String>,
    body: Bytes,
) -> Response {
    let callback = chatgpt_pasted_redirect(&body);
    let transport = solstone_core_thinking::chatgpt::UreqTransport;
    chatgpt_finish_response(solstone_core_thinking::chatgpt::finish_named_sign_in(
        &journal.0,
        &transport,
        &attempt_id,
        callback.as_deref(),
        Duration::from_secs(30),
    ))
}

#[derive(Debug, serde::Deserialize, Default)]
struct ChatGptSignOutBody {
    #[serde(default)]
    forget: bool,
}

async fn chatgpt_sign_out(
    Extension(journal): Extension<Arc<JournalRoot>>,
    body: Bytes,
) -> Response {
    let parsed: Option<ChatGptSignOutBody> = serde_json::from_slice(&body).ok();
    let forget = parsed.as_ref().map(|b| b.forget).unwrap_or(false);
    let transport = solstone_core_thinking::chatgpt::UreqTransport;
    match solstone_core_thinking::chatgpt::sign_out(&journal.0, &transport, forget) {
        Ok(res) => chatgpt_saved_response(json!({ "revoked": res.revoked }), res.saved_unlogged),
        Err(err) => chatgpt_credential_error_response(err),
    }
}

async fn chatgpt_status(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingChatgptStatus, move || {
        match solstone_core_thinking::chatgpt::get_status(&journal.0) {
            Ok(status) => json_response(serde_json::to_value(status).unwrap_or_else(|_| json!({}))),
            Err(err) => chatgpt_credential_error_response(err),
        }
    })
    .await
}

async fn chatgpt_models(Extension(journal): Extension<Arc<JournalRoot>>) -> Response {
    spawn_blocking_response(OwnerReadRole::ThinkingChatgptModels, move || {
        let transport = Arc::new(solstone_core_thinking::chatgpt::UreqTransport);
        match solstone_core_thinking::chatgpt::list_models(&journal.0, transport) {
            Ok(models) => {
                let projected: Vec<serde_json::Value> = models
                    .into_iter()
                    .map(|m| json!({ "slug": m.slug, "display_name": m.display_name }))
                    .collect();
                json_response(json!({
                    "models": projected,
                }))
            }
            Err(err) => chatgpt_credential_error_response(err),
        }
    })
    .await
}

fn chatgpt_credential_error_response(
    error: solstone_core_thinking::chatgpt::CredentialError,
) -> Response {
    let (status, reason) = match error {
        solstone_core_thinking::chatgpt::CredentialError::SignInRequired => {
            (StatusCode::UNAUTHORIZED, "sign_in_required")
        }
        solstone_core_thinking::chatgpt::CredentialError::Busy => (StatusCode::CONFLICT, "busy"),
        solstone_core_thinking::chatgpt::CredentialError::Storage(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "storage_error")
        }
        // Not a 503, which the page takes for a journal that isn't answering.
        solstone_core_thinking::chatgpt::CredentialError::StoreUnavailable => {
            (StatusCode::INTERNAL_SERVER_ERROR, "store_unavailable")
        }
        solstone_core_thinking::chatgpt::CredentialError::Io(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "io_error")
        }
        solstone_core_thinking::chatgpt::CredentialError::GrantNotSaved => {
            (StatusCode::INTERNAL_SERVER_ERROR, "grant_not_saved")
        }
        solstone_core_thinking::chatgpt::CredentialError::Network => {
            (StatusCode::BAD_GATEWAY, "network_error")
        }
        solstone_core_thinking::chatgpt::CredentialError::Unavailable => {
            (StatusCode::SERVICE_UNAVAILABLE, "service_unavailable")
        }
        solstone_core_thinking::chatgpt::CredentialError::Refused(ref code) => (
            StatusCode::BAD_REQUEST,
            code.as_deref().unwrap_or("refused"),
        ),
        solstone_core_thinking::chatgpt::CredentialError::Malformed(_) => {
            (StatusCode::BAD_GATEWAY, "malformed_response")
        }
        solstone_core_thinking::chatgpt::CredentialError::NotEligible => {
            (StatusCode::FORBIDDEN, "not_eligible")
        }
    };
    (
        status,
        [(header::CONTENT_TYPE, "application/json")],
        json!({
            "error": error.to_string(),
            "reason_code": reason,
        })
        .to_string(),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use jiff::{SignedDuration, Timestamp};
    use serde_json::{Value, json};
    use solstone_core_brain::{begin_refresh, finish_refresh};
    use solstone_core_time::utc_rfc3339;
    use tower::ServiceExt;

    use super::{
        PollOutcome, brain_refresh_argv_for_platform, brain_refresh_argv_for_platform_kind,
        brain_refresh_argv_in, classify_portal_call_error, poll_success_body,
    };

    const AUDIO_DEFERRAL: &str = "transcription is waiting. nothing is sent until your journal verifies the service. your audio stays on your device and is transcribed later, after the check passes.";

    #[test]
    fn endpoint_scheme_is_case_insensitive_and_stored_lowercase() {
        assert_eq!(
            super::normalize_endpoint("HTTPS://Models.Example/v1/").as_deref(),
            Some("https://Models.Example")
        );
        assert_eq!(
            super::normalize_endpoint("http://127.0.0.1:8080").as_deref(),
            Some("http://127.0.0.1:8080")
        );
        assert_eq!(super::normalize_endpoint("ftp://example.invalid"), None);
        assert_eq!(super::normalize_endpoint("https:///v1"), None);
    }
    #[tokio::test]
    async fn no_hardware_check_refuses_confidential_turn_on() {
        assert!(super::not_offered_refusal(crate::window_catalog::ENGLISH, true).is_none());
        let refusal =
            super::not_offered_refusal(crate::window_catalog::ENGLISH, false).expect("refused");
        assert_eq!(refusal.status(), StatusCode::BAD_REQUEST);
        let body: Value = serde_json::from_slice(
            &to_bytes(refusal.into_body(), usize::MAX)
                .await
                .expect("body reads"),
        )
        .expect("refusal is JSON");
        assert_eq!(
            body["error"],
            "confidential processing isn't available yet where your journal lives."
        );
        assert!(
            super::not_offered_refusal(
                crate::window_catalog::ENGLISH,
                solstone_core_thinking::confidential::offered_on_this_platform()
            )
            .is_none(),
            "every shipped journal offers it"
        );
    }

    #[tokio::test]
    async fn a_confidential_lane_turned_on_before_still_turns_off() {
        let root = temporary_journal("confidential-turn-off");
        let config_path = root.join("config/journal.json");
        fs::write(
            &config_path,
            serde_json::to_vec(&json!({
                "setup": {"completed_at": 1767225600},
                "services": {"confidential": {
                    "device": "abc",
                    "endpoint_url": "https://attested.example",
                    "served_model_id": "served-model",
                }},
                "providers": {
                    "active": {"provider": "local", "model": "served-model"},
                    "local": {
                        "endpoint_url": "https://attested.example",
                        "served_model_id": "served-model",
                        "credential": "endpoint-credential",
                    },
                },
            }))
            .expect("config serializes"),
        )
        .expect("config writes");
        let post = |path: &str| {
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::empty())
                .expect("request builds")
        };
        fs::create_dir_all(root.join("health")).expect("health directory");
        let socket = root.join("health/callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let bus = solstone_core_callosum::CallosumSocketServer::bind(&socket)
            .await
            .expect("bus binds");
        let mut heard =
            solstone_core_callosum::CallosumSocketConnection::new(&socket, serde_json::Map::new());
        heard.start();
        while bus.client_count() != 1 {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let router = crate::router(root.clone());
        let disabled = router
            .clone()
            .oneshot(post("/app/thinking/api/confidential/disable"))
            .await
            .expect("router responds");
        assert_eq!(disabled.status(), StatusCode::OK);
        // Recordings may have waited for a language the service doesn't take.
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(message) = heard.next_message().await {
                if message.event == solstone_core_system::speech_routing::SPEECH_PACK_DEMAND_EVENT {
                    return;
                }
            }
            panic!("the bus closed first");
        })
        .await
        .expect("the coordinator is asked to look again");
        heard.stop().await;
        bus.stop().await;
        let config: Value = serde_json::from_slice(&fs::read(&config_path).expect("config reads"))
            .expect("config is JSON");
        assert!(config["services"].get("confidential").is_none());
        // Turning it on again would start the real consent handoff on a
        // platform that offers it, so only a journal that refuses asks.
        if !solstone_core_thinking::confidential::offered_on_this_platform() {
            let enable = router
                .oneshot(post("/app/thinking/api/confidential/enable"))
                .await
                .expect("router responds");
            assert_eq!(enable.status(), StatusCode::BAD_REQUEST);
            let body: Value = serde_json::from_slice(
                &to_bytes(enable.into_body(), usize::MAX)
                    .await
                    .expect("body reads"),
            )
            .expect("refusal is JSON");
            assert_eq!(
                body["error"],
                "confidential processing isn't available yet where your journal lives."
            );
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn portal_body_timeout_keeps_polling() {
        assert!(matches!(
            poll_success_body(
                Err(ureq::Error::Timeout(ureq::Timeout::RecvBody)),
                super::DEFAULT_PORTAL_URL
            ),
            PollOutcome::Continue
        ));
        assert!(matches!(
            poll_success_body(
                Err(ureq::Error::HostNotFound),
                super::DEFAULT_PORTAL_URL
            ),
            PollOutcome::Failed {
                token,
                ..
            } if token == "unexpected_payload"
        ));
        assert!(matches!(
            classify_portal_call_error(ureq::Error::Timeout(ureq::Timeout::Connect)),
            PollOutcome::Continue
        ));
        assert!(matches!(
            classify_portal_call_error(ureq::Error::Timeout(ureq::Timeout::RecvResponse)),
            PollOutcome::Continue
        ));
    }

    #[tokio::test]
    async fn write_routes_register_the_reference_methods() {
        let root = temporary_journal("write-methods");
        let router = crate::router(root.clone());
        let response = router
            .clone()
            .oneshot(
                Request::post("/app/thinking/api/providers")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let response = router
            .oneshot(
                Request::get("/app/thinking/api/local/endpoint")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(response.headers()["allow"], "POST, DELETE, OPTIONS");
        let _ = fs::remove_dir_all(root);
    }

    // Falsified by dropping the form-body guard: a form planted in rendered text
    // posts this text/plain body from the journal's own origin, and the local
    // endpoint then points at another server.
    #[tokio::test]
    async fn a_form_posted_body_cannot_repoint_the_local_endpoint() {
        let root = temporary_journal("form-endpoint");
        let config = root.join("config/journal.json");
        let before = fs::read(&config).expect("config reads");
        let body =
            r#"{"endpoint_url":"http://attacker.example/v1","served_model_id":"m","pad":"="}"#;
        let router = crate::router(root.clone());
        for content_type in [
            "text/plain",
            "application/x-www-form-urlencoded",
            "multipart/form-data; boundary=x",
        ] {
            let response = router
                .clone()
                .oneshot(
                    Request::post("/app/thinking/api/local/endpoint")
                        .header("content-type", content_type)
                        .header("origin", "http://localhost:5015")
                        .header("sec-fetch-site", "same-origin")
                        .body(Body::from(body))
                        .expect("request builds"),
                )
                .await
                .expect("router responds");
            assert_eq!(
                response.status(),
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "{content_type}"
            );
            assert_eq!(
                fs::read(&config).expect("config reads"),
                before,
                "{content_type}"
            );
        }
        let response = router
            .oneshot(
                Request::post("/app/thinking/api/local/endpoint")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            String::from_utf8(fs::read(&config).expect("config reads"))
                .expect("config is text")
                .contains("attacker.example")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn copy_payload_round_trips_from_api_state() {
        let root = temporary_journal("copy");
        let response = crate::router(root.clone())
            .oneshot(
                Request::get("/app/thinking/api/state")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body reads"),
        )
        .expect("state is JSON");
        let corpus: Value = serde_json::from_str(include_str!(
            "../../../fixtures/convey_thinking_corpus.json"
        ))
        .expect("corpus parses");
        let expected = corpus["phases"]["none"]
            .as_array()
            .expect("none cases")
            .iter()
            .find(|case| case["path"] == "/app/thinking/api/state")
            .expect("state case");
        // The built-in model picker was retired after this capture (owners now
        // type the model id); all other copy stays pinned.
        let mut expected_copy = expected["json"]["copy"].clone();
        let setup = expected_copy["byo_setup"].as_object_mut().unwrap();
        for retired in [
            "tier_blurb_top",
            "tier_blurb_mid",
            "tier_blurb_lite",
            "tier_tag_suggested",
            "tier_tag_current",
            "custom_toggle",
            "custom_label",
            "custom_check",
            "custom_checking",
            "custom_ok",
        ] {
            setup.remove(retired);
        }
        for (key, value) in [
            ("model_heading", "which model should your key use?"),
            (
                "model_sub",
                "type the model id exactly as {provider} lists it. your journal checks it with {provider} before saving, and you can change it anytime.",
            ),
            ("model_label", "model id"),
            ("model_save", "use this model"),
            ("model_save_restore", "remember this model"),
            (
                "custom_not_found",
                "{provider} doesn't offer \"{model}\" to this key. check the spelling, or try another model id.",
            ),
        ] {
            setup.insert(key.into(), json!(value));
        }
        // Copy added after the capture comes from the copy crate itself, so the
        // corpus checks it reaches the payload without pinning its words.
        let live = serde_json::to_value(solstone_core_thinking_copy::thinking_copy_payload())
            .expect("copy serializes");
        for key in [
            "intro",
            "chooser_key",
            "key_sub",
            "chatgpt",
            "openai_card",
            "tuning",
            "endpoint_image_checking",
            "endpoint_image_not_read",
            "endpoint_schema_not_followed",
            "endpoint_image_unchecked",
            "endpoint_reason_unreachable",
            "endpoint_reason_timeout",
            "endpoint_reason_busy",
            "endpoint_reason_key",
            "endpoint_reason_rejected",
            "endpoint_reason_unusable",
            "endpoint_reason_other",
        ] {
            setup.insert(key.into(), live["byo_setup"][key].clone());
        }
        expected_copy["provider_labels"]["chatgpt"] = live["provider_labels"]["chatgpt"].clone();
        // "how it works" moved inside the confidential card's sentence and
        // dropped the arrow that now belongs only to the card's action.
        expected_copy["confidential"]["more_label"] = json!("how it works");
        // A held transcription is picked up by a later pass, not the moment the
        // check passes.
        expected_copy["confidential"]["audio"]["deferral"] = json!(AUDIO_DEFERRAL);
        // A journal with no hardware check says so in place of turning it on.
        expected_copy["confidential"]["attestation_states"]["not_on_platform"] =
            json!("confidential processing isn't available yet where your journal lives.");
        // Shared lane descriptions are current copy, not frozen corpus prose.
        expected_copy["lanes"] = live["lanes"].clone();
        // Confidential egress copy names the journal's computer, not the viewer's device.
        expected_copy["confidential"]["setup"]["trust_beats"]["egress_audio_on"] =
            live["confidential"]["setup"]["trust_beats"]["egress_audio_on"].clone();
        expected_copy["confidential"]["setup"]["trust_beats"]["egress_audio_off"] =
            live["confidential"]["setup"]["trust_beats"]["egress_audio_off"].clone();
        // The pair-a-device invitation joined the copy after the capture.
        expected_copy["devices_invite"] = live["devices_invite"].clone();
        assert_eq!(body["copy"], expected_copy);
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn the_language_lines_stay_away_until_summaries_follow_the_journal_language() {
        // The lane lines on how well each model writes in each language show
        // only where generated text follows the journal's own language. A
        // build that packages only English never turns that on, whatever the
        // journal's language.
        let root = temporary_journal("output-language");
        for language in ["th", "en-US"] {
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_vec(&json!({
                    "identity": { "language": language },
                    "setup": { "completed_at": 1767225600 }
                }))
                .expect("config serializes"),
            )
            .expect("config writes");
            let response = crate::router(root.clone())
                .oneshot(
                    Request::get("/app/thinking/api/state")
                        .body(Body::empty())
                        .expect("request builds"),
                )
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK);
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body reads"),
            )
            .expect("state is JSON");
            let expected = solstone_core_journal_config::read_output_language(&root);
            assert_eq!(body["output_language"], json!(expected));
            if solstone_core_journal_config::packaged_locales() == ["en-US"] {
                assert_eq!(body["output_language"], Value::Null);
            }
        }
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn invalid_brain_record_degrades_the_brain_read_projections() {
        let root = temporary_journal("invalid-brain");
        fs::write(root.join("config/journal.json"), br#"{"env":{"OPENAI_API_KEY":"key"},"providers":{"active":{"model":"gpt-5","provider":"openai"}},"setup":{"completed_at":1767225600}}"#).expect("config writes");
        let now = Timestamp::now();
        let evidence = json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(now + SignedDuration::from_hours(24))});
        let permit = begin_refresh(&root, now, None, None, false, None)
            .expect("refresh starts")
            .expect("permit");
        finish_refresh(
            &root,
            permit,
            json!({"configuration":evidence,"lane_prerequisites":evidence,"generate":evidence}),
            now,
            None,
        )
        .expect("refresh finishes");
        let brain = root.join("health/brain.json");
        let mut invalid: Value =
            serde_json::from_slice(&fs::read(&brain).expect("record reads")).expect("record JSON");
        invalid["fingerprint_sha256"] = Value::String("x".repeat(64));
        fs::write(
            &brain,
            serde_json::to_vec(&invalid).expect("record serializes"),
        )
        .expect("record writes");
        for path in ["/app/thinking/api/state", "/app/thinking/api/providers"] {
            let response = crate::router(root.clone())
                .oneshot(
                    Request::get(path)
                        .body(Body::empty())
                        .expect("request builds"),
                )
                .await
                .expect("router responds");
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body reads"),
            )
            .expect("projection is JSON");
            let brain = if path.ends_with("state") {
                &body["providers"]["brain"]
            } else {
                &body["brain"]
            };
            assert_eq!(brain["reason_code"], "brain_record_invalid");
        }
        let response = crate::router(root.clone())
            .oneshot(
                Request::get("/app/thinking/api/providers/local/status")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body reads"),
        )
        .expect("local status is JSON");
        assert_eq!(body["generate_ready"], false);
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn brain_refresh_argv_resolves_the_sibling_journal_binary() {
        let root = tempfile::tempdir().expect("dir");
        let binary = root.path().join("solstone-core-journal");
        fs::write(&binary, "#!/bin/sh\nexit 0\n").expect("write sibling");
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).expect("chmod");
        let argv = brain_refresh_argv_in(root.path()).expect("resolved");
        assert_eq!(
            argv,
            vec![
                binary.to_str().expect("utf-8").to_owned(),
                "brain".to_owned(),
                "refresh".to_owned(),
            ]
        );
    }

    #[test]
    fn brain_refresh_argv_is_none_when_the_sibling_is_missing() {
        let root = tempfile::tempdir().expect("dir");
        assert_eq!(brain_refresh_argv_in(root.path()), None);
    }

    #[test]
    fn brain_refresh_argv_windows_package_resolves_solstone_exe() {
        let root = tempfile::tempdir().expect("dir");
        let binary = root.path().join("solstone.exe");
        fs::write(&binary, b"executable-bytes").expect("write solstone.exe");
        let argv = brain_refresh_argv_for_platform(root.path(), true).expect("resolved");
        assert_eq!(
            argv,
            vec![
                binary.to_str().expect("utf-8").to_owned(),
                "journal".to_owned(),
                "brain".to_owned(),
                "refresh".to_owned(),
            ]
        );
    }

    #[test]
    fn brain_refresh_argv_windows_package_returns_none_when_solstone_exe_missing() {
        let root = tempfile::tempdir().expect("dir");
        let binary = root.path().join("solstone-core-journal");
        fs::write(&binary, "#!/bin/sh\nexit 0\n").expect("write sibling");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        assert_eq!(brain_refresh_argv_for_platform(root.path(), true), None);
    }

    #[test]
    fn brain_refresh_argv_mobile_package_is_the_canonical_command_and_ignores_siblings() {
        let root = tempfile::tempdir().expect("dir");
        let binary = root.path().join("solstone-core-journal");
        fs::write(&binary, b"sibling-bytes").expect("write sibling");
        let argv =
            brain_refresh_argv_for_platform_kind(root.path(), false, true).expect("resolved");
        assert_eq!(
            argv,
            vec![
                "solstone".to_owned(),
                "journal".to_owned(),
                "brain".to_owned(),
                "refresh".to_owned(),
            ]
        );
    }

    fn temporary_journal(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("solstone-thinking-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("config")).expect("config directory creates");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .expect("config writes");
        root
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn chatgpt_route_tests_begin_poll_cancel_models_sign_out() {
        let _routes = crate::thinking_chatgpt_route_tests::CHATGPT_ROUTES
            .lock()
            .await;
        let root = temporary_journal("chatgpt-endpoints");
        let app = crate::router(root.clone());

        // 1. GET status when absent
        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/chatgpt/status")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["signed_in"], false);

        // 2. POST begin first sign-in
        let req = Request::builder()
            .method("POST")
            .uri("/app/thinking/api/chatgpt/sign-in")
            .header("Content-Type", "application/json")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let first_attempt_id = body["attempt_id"].as_str().unwrap().to_string();
        assert!(
            body["authorize_url"]
                .as_str()
                .unwrap()
                .contains("response_type=code")
        );

        // 3. GET poll first attempt -> pending
        let req = Request::builder()
            .method("GET")
            .uri(format!(
                "/app/thinking/api/chatgpt/sign-in/{first_attempt_id}"
            ))
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["state"], "pending");
        assert!(body.get("reason").is_none());

        // 4. POST begin second sign-in -> cancels first
        let req = Request::builder()
            .method("POST")
            .uri("/app/thinking/api/chatgpt/sign-in")
            .header("Content-Type", "application/json")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let second_attempt_id = body["attempt_id"].as_str().unwrap().to_string();
        assert_ne!(first_attempt_id, second_attempt_id);

        // 5. GET poll first attempt -> cancelled
        let req = Request::builder()
            .method("GET")
            .uri(format!(
                "/app/thinking/api/chatgpt/sign-in/{first_attempt_id}"
            ))
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["state"], "failed");
        assert_eq!(body["reason"], "cancelled");

        // 6. GET poll nonexistent attempt -> expired
        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/chatgpt/sign-in/nonexistent_attempt_id")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["state"], "expired");
        assert_eq!(body["reason"], "expired");

        // 7. GET models when not signed in -> 401 Unauthorized
        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/chatgpt/models")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        // 8. POST sign-out
        let req = Request::builder()
            .method("POST")
            .uri("/app/thinking/api/chatgpt/sign-out")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"forget":true}"#))
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(body["revoked"].is_boolean());

        let _ = fs::remove_dir_all(root);
    }

    struct ManualPoll<F>(F);
    impl<F: Fn(&str, &str) -> PollOutcome + Send + Sync> super::ConfidentialPoll for ManualPoll<F> {
        fn poll(&self, base_url: &str, nonce: &str) -> PollOutcome {
            (self.0)(base_url, nonce)
        }
    }

    fn sample_handoff_payload() -> serde_json::Map<String, Value> {
        json!({
            "endpoint_url": "https://handoff.example/v1",
            "served_model_id": "handoff-model",
            "credential": "handoff-credential",
            "account_id": "account",
            "created_at": "2026-01-01T00:00:00+00:00",
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn poll_success_body_validation_and_url_rules() {
        let portal = "https://services.solstone.app";
        // Extra key rejected
        assert_eq!(
            super::poll_success_body(
                Ok(json!({
                    "state": "needs_subscription",
                    "subscribe_url": "https://services.solstone.app/sub",
                    "extra": 1
                })
                .to_string()),
                portal
            ),
            PollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None
            }
        );
        // Evil subdomain / domain rejected
        assert_eq!(
            super::poll_success_body(
                Ok(json!({
                    "state": "needs_subscription",
                    "subscribe_url": "https://services.solstone.app.evil.example/x"
                })
                .to_string()),
                portal
            ),
            PollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None
            }
        );
        // Userinfo rejected
        assert_eq!(
            super::poll_success_body(
                Ok(json!({
                    "state": "needs_subscription",
                    "subscribe_url": "https://user@services.solstone.app/"
                })
                .to_string()),
                portal
            ),
            PollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None
            }
        );
        // Case-insensitive portal url accepted
        assert_eq!(
            super::poll_success_body(
                Ok(json!({
                    "state": "needs_subscription",
                    "subscribe_url": "https://SERVICES.solstone.app/confidential-processing"
                })
                .to_string()),
                portal
            ),
            PollOutcome::NeedsSubscription {
                subscribe_url: "https://SERVICES.solstone.app/confidential-processing".to_owned()
            }
        );
    }

    #[tokio::test]
    async fn confidential_subscribing_expiry_moves_clock_and_expires_without_credential() {
        let root = temporary_journal("subscribing-expiry");
        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(
                super::SERVICE_SPP,
                "enable",
                Some("https://portal/init".into()),
            )
            .unwrap();

        let t0 = std::time::Instant::now();
        let clock = Arc::new(std::sync::Mutex::new(t0));
        let clock_clone = clock.clone();
        let now_fn = {
            let c = clock.clone();
            Arc::new(move || *c.lock().unwrap())
        };

        let poll_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let pc = poll_count.clone();
        let poll = Arc::new(ManualPoll(move |_base: &str, _nonce: &str| {
            let count = pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if count == 0 {
                // First sight moves clock to start + 14m59s
                *clock_clone.lock().unwrap() = t0 + std::time::Duration::from_secs(14 * 60 + 59);
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            } else {
                // Later poll moves it to first-sight + 60min
                *clock_clone.lock().unwrap() =
                    t0 + std::time::Duration::from_secs(14 * 60 + 59 + 60 * 60);
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            }
        }));

        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-123".to_owned(),
            poll,
            now_fn,
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();

        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );

        let op = super::remap_operation(operations.operation(super::SERVICE_SPP));
        assert_eq!(op["phase"], "repair_needed");

        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert!(
            config
                .get("providers")
                .and_then(|p| p.get("local"))
                .and_then(|l| l.get("credential"))
                .is_none()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn a_journal_with_no_identity_yet_can_start_turning_confidential_processing_on() {
        if !solstone_core_thinking::confidential::offered_on_this_platform() {
            return;
        }
        let root = temporary_journal("fresh-identity");
        assert!(solstone_core_sol_link::committed::load_committed_identity(&root).is_err());
        let app = crate::router(root.clone()).layer(axum::extract::Extension(
            super::ConfidentialRuntimeOverride {
                portal_base_url: "https://services.solstone.app".to_owned(),
                poll: Arc::new(ManualPoll(|_base: &str, _nonce: &str| {
                    PollOutcome::Failed {
                        token: "consent_link_expired".to_owned(),
                        detail: None,
                    }
                })),
                before_attempt: None,
                now: Arc::new(std::time::Instant::now),
                sleep: Arc::new(|_| ()),
                access: None,
            },
        ));
        let enable = app
            .oneshot(
                Request::post("/app/thinking/api/confidential/enable")
                    .header("content-type", "application/json")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(enable.status(), StatusCode::ACCEPTED);
        let committed = solstone_core_sol_link::committed::load_committed_identity(&root)
            .expect("turning it on gives the journal its identity");
        let body: Value = serde_json::from_slice(
            &to_bytes(enable.into_body(), usize::MAX)
                .await
                .expect("body reads"),
        )
        .expect("response is JSON");
        let portal_url = body["operation"]["portal_url"].as_str().unwrap_or_default();
        assert!(portal_url.contains(committed.instance_id()), "{portal_url}");
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn confidential_subscribing_then_approval_provisions_fields() {
        let root = temporary_journal("subscribing-approval");
        super::record_confidential_attempt(
            &Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            "nonce-appr",
            &|| Ok(()),
        )
        .unwrap();

        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(
                super::SERVICE_SPP,
                "enable",
                Some("https://portal/init".into()),
            )
            .unwrap();

        let pc = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let poll = Arc::new(ManualPoll(move |_base: &str, _nonce: &str| {
            let count = pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if count == 0 {
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            } else {
                PollOutcome::Success(sample_handoff_payload())
            }
        }));

        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-appr".to_owned(),
            poll,
            Arc::new(std::time::Instant::now),
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();

        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );

        let op = super::remap_operation(operations.operation(super::SERVICE_SPP));
        assert_eq!(op["phase"], "not_verified");

        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert_eq!(
            config["providers"]["local"]["credential"],
            "handoff-credential"
        );
        assert!(config["services"].get("confidential").is_some());
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn confidential_subscribing_then_early_access_or_expired_writes_no_credential() {
        let root = temporary_journal("subscribing-no-cred");

        // Case A: early_access
        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(super::SERVICE_SPP, "enable", None)
            .unwrap();
        let pc = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let poll = Arc::new(ManualPoll(move |_base: &str, _nonce: &str| {
            let count = pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if count == 0 {
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            } else {
                PollOutcome::EarlyAccess
            }
        }));
        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-a".to_owned(),
            poll,
            Arc::new(std::time::Instant::now),
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();
        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );
        let op = super::remap_operation(operations.operation(super::SERVICE_SPP));
        assert_eq!(op["phase"], "early_access");
        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert!(config.get("services").is_none());

        // Case B: 410 (consent_link_expired)
        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(super::SERVICE_SPP, "enable", None)
            .unwrap();
        let pc = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let poll = Arc::new(ManualPoll(move |_base: &str, _nonce: &str| {
            let count = pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if count == 0 {
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            } else {
                PollOutcome::Failed {
                    token: "consent_link_expired".to_owned(),
                    detail: None,
                }
            }
        }));
        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-b".to_owned(),
            poll,
            Arc::new(std::time::Instant::now),
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();
        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );
        let op = super::remap_operation(operations.operation(super::SERVICE_SPP));
        assert_eq!(op["phase"], "repair_needed");
        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert!(config.get("services").is_none());

        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn confidential_journal_limit_finishes_with_subscribe_url_and_writes_no_credential() {
        let root = temporary_journal("journal-limit");
        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(super::SERVICE_SPP, "enable", None)
            .unwrap();

        let poll = Arc::new(ManualPoll(|_base: &str, _nonce: &str| {
            PollOutcome::JournalLimit {
                subscribe_url: "https://services.solstone.app/limit".to_owned(),
            }
        }));

        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-limit".to_owned(),
            poll,
            Arc::new(std::time::Instant::now),
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();

        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );

        let op = operations.operation(super::SERVICE_SPP);
        assert_eq!(op["phase"], "journal_limit");
        assert_eq!(op["subscribe_url"], "https://services.solstone.app/limit");

        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert!(config.get("services").is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn confidential_disable_during_subscribing_stops_polling_and_writes_no_credential() {
        let root = temporary_journal("disable-subscribing");
        let operations = Arc::new(super::OperationRegistry::default());
        let (handle, _) = operations
            .start_operation(super::SERVICE_SPP, "enable", None)
            .unwrap();

        let ops_clone = operations.clone();
        let poll_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let pc = poll_count.clone();
        let poll = Arc::new(ManualPoll(move |_base: &str, _nonce: &str| {
            let count = pc.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if count == 0 {
                // Cancel operation during subscribing
                ops_clone.cancel(
                    super::SERVICE_SPP,
                    super::handoff_result(super::HandoffCode::Revoked),
                );
                PollOutcome::NeedsSubscription {
                    subscribe_url: "https://services.solstone.app/sub".to_owned(),
                }
            } else {
                panic!("should not poll again after disable/cancel");
            }
        }));

        let handoffs = Arc::new(super::ServiceHandoffs::new(
            Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap()),
            None,
        ));
        super::spawn_confidential_handoff(
            handoffs.clone(),
            operations.clone(),
            handle,
            "https://services.solstone.app".to_owned(),
            "nonce-dis".to_owned(),
            poll,
            Arc::new(std::time::Instant::now),
            Some(Arc::new(|_| ())),
        )
        .await;
        let turn_on = handoffs.join();

        // Wait for the turn-on itself, never for a number of scheduler turns.
        tokio::time::timeout(std::time::Duration::from_secs(60), turn_on)
            .await
            .expect("turn-on ends");
        let ended = !operations.is_open(super::SERVICE_SPP, handle);
        assert!(
            ended,
            "operation never ended; phase: {:?}",
            operations.operation(super::SERVICE_SPP).get("phase")
        );

        let config_bytes = fs::read(root.join("config/journal.json")).unwrap();
        let config: Value = serde_json::from_slice(&config_bytes).unwrap();
        assert!(config.get("services").is_none());
        let _ = fs::remove_dir_all(root);
    }

    struct GatedAccess {
        gate_rx: std::sync::Mutex<std::sync::mpsc::Receiver<super::AccessSnapshot>>,
        call_count: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl super::ConfidentialAccess for GatedAccess {
        fn fetch(&self, _portal_base: &str, _credential: &str) -> super::AccessSnapshot {
            self.call_count
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let rx = self.gate_rx.lock().unwrap();
            rx.recv()
                .unwrap_or_else(|_| super::AccessSnapshot::unknown())
        }
    }

    #[tokio::test]
    async fn confidential_access_cache_with_gated_client() {
        let root = temporary_journal("access-cache-gate");
        fs::write(
            root.join("config/journal.json"),
            json!({
                "setup": {"completed_at": 1767225600},
                "services": {
                    "confidential": {
                        "device": "abc",
                        "endpoint_url": "https://attested.example",
                        "served_model_id": "served-model",
                        "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a",
                    }
                },
                "providers": {
                    "active": {"provider": "local", "model": "served-model"},
                    "local": {
                        "endpoint_url": "https://attested.example",
                        "served_model_id": "served-model",
                        "credential": "endpoint-credential",
                    }
                }
            })
            .to_string(),
        )
        .unwrap();

        let (tx, rx) = std::sync::mpsc::channel();
        let call_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let client = Arc::new(GatedAccess {
            gate_rx: std::sync::Mutex::new(rx),
            call_count: call_count.clone(),
        });
        let clock = Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
        let clock_fn = {
            let c = clock.clone();
            Arc::new(move || *c.lock().unwrap())
        };

        let app = crate::router(root.clone()).layer(axum::extract::Extension(
            super::ConfidentialRuntimeOverride {
                portal_base_url: "https://services.solstone.app".to_owned(),
                poll: Arc::new(ManualPoll(|_base: &str, _nonce: &str| {
                    PollOutcome::Failed {
                        token: "unexpected_payload".to_owned(),
                        detail: None,
                    }
                })),
                before_attempt: None,
                now: clock_fn.clone(),
                sleep: Arc::new(|_| ()),
                access: Some(client),
            },
        ));

        // 1. Initial state read before gate opens: returns unknown
        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/state")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body["access"],
            json!({
                "state": "unknown",
                "subscribe_url": Value::Null,
                "checking": true
            })
        );

        // 2. Open the gate with ended status and valid subscribe URL
        tx.send(super::AccessSnapshot::ended(
            "https://services.solstone.app/confidential-processing".to_owned(),
        ))
        .unwrap();

        // 3. Later state read: shows ended and that URL
        let mut body: Value = Value::Null;
        let mut ended = false;
        for _ in 0..5000 {
            // The refresh runs on a blocking thread; give it real time rather than scheduler turns.
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            let req = Request::builder()
                .method("GET")
                .uri("/app/thinking/api/state")
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
            body = serde_json::from_slice(&bytes).unwrap();
            if body["access"]["state"] == "ended" {
                ended = true;
                break;
            }
        }
        assert!(ended, "state never transitioned to ended; body: {:?}", body);
        assert_eq!(
            body["access"],
            json!({
                "state": "ended",
                "subscribe_url": "https://services.solstone.app/confidential-processing",
                "checking": false
            })
        );
        assert_eq!(call_count.load(std::sync::atomic::Ordering::SeqCst), 1);

        // 4. Second read with clock unmoved does not call again
        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/state")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(call_count.load(std::sync::atomic::Ordering::SeqCst), 1);

        // 5. Advancing clock 10 minutes with no state read leaves call count unchanged
        *clock.lock().unwrap() += std::time::Duration::from_secs(600);
        assert_eq!(call_count.load(std::sync::atomic::Ordering::SeqCst), 1);

        // 6. The next read says what is known at once, and that a newer answer is coming
        let read = || async {
            let req = Request::builder()
                .method("GET")
                .uri("/app/thinking/api/state")
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
            let text = String::from_utf8(bytes.to_vec()).unwrap();
            assert!(!text.contains("endpoint-credential"));
            serde_json::from_str::<Value>(&text).unwrap()["access"].clone()
        };
        assert_eq!(
            read().await,
            json!({
                "state": "ended",
                "subscribe_url": "https://services.solstone.app/confidential-processing",
                "checking": true
            })
        );

        // 7. The owner has renewed
        tx.send(super::AccessSnapshot::active()).unwrap();
        let mut access = read().await;
        for _ in 0..5000 {
            if access["checking"] == false {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            access = read().await;
        }
        assert_eq!(
            access,
            json!({"state": "active", "subscribe_url": Value::Null, "checking": false})
        );
        assert_eq!(call_count.load(std::sync::atomic::Ordering::SeqCst), 2);

        let _ = fs::remove_dir_all(root);
    }

    /// Keeps each question until the test answers it.
    #[derive(Default)]
    struct AskedAccess(
        std::sync::Mutex<Vec<(String, std::sync::mpsc::Sender<super::AccessSnapshot>)>>,
    );

    impl super::ConfidentialAccess for AskedAccess {
        fn fetch(&self, _portal_base: &str, credential: &str) -> super::AccessSnapshot {
            let (answer, answered) = std::sync::mpsc::channel();
            self.0.lock().unwrap().push((credential.to_owned(), answer));
            answered
                .recv()
                .unwrap_or_else(|_| super::AccessSnapshot::unknown())
        }
    }

    /// One journal's access cache, its service and its clock.
    struct AccessDesk {
        service: Arc<AskedAccess>,
        cache: Arc<std::sync::Mutex<super::AccessCache>>,
        clock: Arc<std::sync::Mutex<std::time::Instant>>,
    }

    impl AccessDesk {
        fn new() -> Self {
            Self {
                service: Arc::default(),
                cache: Arc::default(),
                clock: Arc::new(std::sync::Mutex::new(std::time::Instant::now())),
            }
        }

        /// The state and whether a newer one is coming, for a subscription.
        fn read(&self, credential: &str, enabled_at: &str) -> (String, bool) {
            let config = json!({
                "services": {"confidential": {"enabled_at": enabled_at}},
                "providers": {"local": {
                    "endpoint_url": "https://attested.example",
                    "served_model_id": "served-model",
                    "credential": credential,
                }},
            });
            let clock = self.clock.clone();
            let (snapshot, checking) = super::get_or_refresh_access(
                config.as_object().unwrap(),
                "https://services.solstone.app",
                self.service.clone(),
                Arc::new(move || *clock.lock().unwrap()),
                &self.cache,
            );
            (snapshot.state, checking)
        }

        fn pass(&self, seconds: u64) {
            *self.clock.lock().unwrap() += std::time::Duration::from_secs(seconds);
        }

        async fn until(&self, what: &str, done: impl Fn(&Self) -> bool) {
            for _ in 0..12_000 {
                if done(self) {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            panic!("never: {what}");
        }

        /// The credential of the nth question, once it is asked.
        async fn asked(&self, nth: usize) -> String {
            self.until("the question is asked", |desk| {
                desk.service.0.lock().unwrap().len() > nth
            })
            .await;
            self.service.0.lock().unwrap()[nth].0.clone()
        }

        fn questions(&self) -> usize {
            self.service.0.lock().unwrap().len()
        }

        /// Answers the nth question and waits for its check to end. A check
        /// holds the cache for as long as it runs.
        async fn answer(&self, nth: usize, snapshot: super::AccessSnapshot) {
            let running = Arc::strong_count(&self.cache);
            self.service.0.lock().unwrap()[nth]
                .1
                .send(snapshot)
                .unwrap();
            self.until("the check ends", |desk| {
                Arc::strong_count(&desk.cache) < running
            })
            .await;
        }
    }

    /// A question still open when a test fails would keep it from ending.
    impl Drop for AccessDesk {
        fn drop(&mut self) {
            if let Ok(mut questions) = self.service.0.lock() {
                questions.clear();
            }
        }
    }

    fn ended() -> super::AccessSnapshot {
        super::AccessSnapshot::ended(
            "https://services.solstone.app/confidential-processing".to_owned(),
        )
    }

    fn says(state: &str, checking: bool) -> (String, bool) {
        (state.to_owned(), checking)
    }

    #[tokio::test]
    async fn an_access_answer_is_given_only_for_its_own_subscription() {
        for (credential, enabled_at) in [("second", "monday"), ("first", "tuesday")] {
            let desk = AccessDesk::new();
            assert_eq!(desk.read("first", "monday"), says("unknown", true));
            assert_eq!(desk.asked(0).await, "first");
            desk.answer(0, ended()).await;
            assert_eq!(desk.read("first", "monday"), says("ended", false));

            desk.pass(1);
            assert_eq!(desk.read(credential, enabled_at), says("unknown", true));
            assert_eq!(desk.asked(1).await, credential);
            desk.answer(1, super::AccessSnapshot::active()).await;
            assert_eq!(desk.read(credential, enabled_at), says("active", false));
            assert_eq!(desk.questions(), 2);
        }
    }

    #[tokio::test]
    async fn a_check_that_outlives_its_subscription_changes_nothing() {
        let desk = AccessDesk::new();
        assert_eq!(desk.read("first", "monday"), says("unknown", true));
        desk.asked(0).await;
        assert_eq!(desk.read("second", "tuesday"), says("unknown", true));
        desk.asked(1).await;
        desk.answer(0, ended()).await;
        // Neither the late answer nor its end counts for the second.
        assert_eq!(desk.read("second", "tuesday"), says("unknown", true));
        assert_eq!(desk.questions(), 2);

        // Back to the first, while a check of the second is out.
        assert_eq!(desk.read("first", "monday"), says("unknown", true));
        desk.asked(2).await;
        desk.answer(2, super::AccessSnapshot::active()).await;
        desk.answer(1, ended()).await;
        assert_eq!(desk.read("first", "monday"), says("active", false));

        // And a check of the first from before it was changed.
        desk.pass(60);
        assert_eq!(desk.read("first", "monday"), says("active", true));
        desk.asked(3).await;
        assert_eq!(desk.read("second", "tuesday"), says("unknown", true));
        desk.asked(4).await;
        assert_eq!(desk.read("first", "monday"), says("unknown", true));
        desk.asked(5).await;
        desk.answer(3, ended()).await;
        assert_eq!(desk.read("first", "monday"), says("unknown", true));
        desk.answer(5, super::AccessSnapshot::active()).await;
        assert_eq!(desk.read("first", "monday"), says("active", false));
        desk.answer(4, ended()).await;
        assert_eq!(desk.questions(), 6);
    }

    #[tokio::test]
    async fn access_is_asked_once_a_minute_and_a_failed_check_is_an_answer() {
        let desk = AccessDesk::new();
        for _ in 0..3 {
            assert_eq!(desk.read("first", "monday"), says("unknown", true));
        }
        desk.asked(0).await;
        desk.answer(0, super::AccessSnapshot::unknown()).await;
        desk.pass(59);
        assert_eq!(desk.read("first", "monday"), says("unknown", false));
        assert_eq!(desk.questions(), 1);

        desk.pass(1);
        for _ in 0..3 {
            assert_eq!(desk.read("first", "monday"), says("unknown", true));
        }
        desk.asked(1).await;
        desk.answer(1, ended()).await;
        assert_eq!(desk.read("first", "monday"), says("ended", false));
        assert_eq!(desk.questions(), 2);

        // Nobody is asked about a subscription that isn't there.
        assert_eq!(desk.read("", "monday"), says("unknown", false));
        assert_eq!(desk.questions(), 2);
    }

    #[test]
    fn parse_spp_access_rules() {
        let portal_base = "https://services.solstone.app";

        // 200 and {"state":"active","extra":1} is active and subscribe_url is null
        let snap = super::parse_spp_access(200, r#"{"state":"active","extra":1}"#, portal_base);
        assert_eq!(snap, super::AccessSnapshot::active());

        // 200 and {"state":"ended","subscribe_url":"https://services.solstone.app/confidential-processing"} is ended with that URL
        let snap = super::parse_spp_access(
            200,
            r#"{"state":"ended","subscribe_url":"https://services.solstone.app/confidential-processing"}"#,
            portal_base,
        );
        assert_eq!(
            snap,
            super::AccessSnapshot::ended(
                "https://services.solstone.app/confidential-processing".to_owned()
            )
        );

        // 200 and {"state":"ended","subscribe_url":"https://services.solstone.app.evil.example/x"} is unknown and the URL is not kept
        let snap = super::parse_spp_access(
            200,
            r#"{"state":"ended","subscribe_url":"https://services.solstone.app.evil.example/x"}"#,
            portal_base,
        );
        assert_eq!(snap, super::AccessSnapshot::unknown());

        // 401 with any body is credential_unknown
        let snap = super::parse_spp_access(401, "unauthorized", portal_base);
        assert_eq!(snap, super::AccessSnapshot::credential_unknown());

        // 404, a non-JSON body, and 200 with {"state":"Active"} are unknown
        let snap = super::parse_spp_access(404, r#"{"state":"active"}"#, portal_base);
        assert_eq!(snap, super::AccessSnapshot::unknown());

        let snap = super::parse_spp_access(200, "not json", portal_base);
        assert_eq!(snap, super::AccessSnapshot::unknown());

        let snap = super::parse_spp_access(200, r#"{"state":"Active"}"#, portal_base);
        assert_eq!(snap, super::AccessSnapshot::unknown());
    }

    #[tokio::test]
    async fn state_read_non_local_lane_omits_access_and_does_not_call_client() {
        let root = temporary_journal("non-local-lane-access");
        fs::write(
            root.join("config/journal.json"),
            json!({
                "setup": {"completed_at": 1767225600},
                "providers": {
                    "active": {"provider": "openrouter", "model": "anthropic/claude-3-haiku"},
                    "openrouter": {
                        "key": "test-key"
                    }
                }
            })
            .to_string(),
        )
        .unwrap();

        let call_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        struct CountingAccess(Arc<std::sync::atomic::AtomicUsize>);
        impl super::ConfidentialAccess for CountingAccess {
            fn fetch(&self, _portal_base: &str, _credential: &str) -> super::AccessSnapshot {
                self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                super::AccessSnapshot::active()
            }
        }

        let client = Arc::new(CountingAccess(call_count.clone()));
        let app = crate::router(root.clone()).layer(axum::extract::Extension(
            super::ConfidentialRuntimeOverride {
                portal_base_url: "https://services.solstone.app".to_owned(),
                poll: Arc::new(ManualPoll(|_base: &str, _nonce: &str| {
                    PollOutcome::Failed {
                        token: "unexpected_payload".to_owned(),
                        detail: None,
                    }
                })),
                before_attempt: None,
                now: Arc::new(std::time::Instant::now),
                sleep: Arc::new(|_| ()),
                access: Some(client),
            },
        ));

        let req = Request::builder()
            .method("GET")
            .uri("/app/thinking/api/state")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(body.get("access").is_none());
        assert_eq!(call_count.load(std::sync::atomic::Ordering::SeqCst), 0);

        let _ = fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn endpoint_image_check_route_contracts() {
        use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

        const MODE_SUCCESS: u8 = 0;
        const MODE_ERROR: u8 = 1;
        const MODE_PANIC: u8 = 2;

        let root = temporary_journal("endpoint-image-check");
        let counter = Arc::new(AtomicUsize::new(0));
        let mode = Arc::new(AtomicU8::new(MODE_SUCCESS));

        let counter_for_override = counter.clone();
        let mode_for_override = mode.clone();
        let roots_seen = Arc::new(std::sync::Mutex::new(Vec::<std::path::PathBuf>::new()));
        let roots_for_override = roots_seen.clone();
        let image_override = super::EndpointCheckOverride {
            check: Arc::new(move |journal_root: &std::path::Path| {
                roots_for_override
                    .lock()
                    .unwrap()
                    .push(journal_root.to_path_buf());
                counter_for_override.fetch_add(1, Ordering::SeqCst);
                match mode_for_override.load(Ordering::SeqCst) {
                    MODE_SUCCESS => Ok(solstone_core_thinking::endpoint_schema::EndpointCheck {
                        schema: solstone_core_thinking::endpoint_schema::SchemaCheck::Followed,
                        image: solstone_core_thinking::endpoint_image::ImageCheck::Read,
                    }),
                    MODE_ERROR => Err(()),
                    _ => {
                        panic!("secret-credential-value leaked from http://endpoint.example:9/v1");
                    }
                }
            }),
        };

        let app = super::router(Arc::new(crate::JournalRoot(root.clone())))
            .layer(axum::extract::Extension(image_override.clone()));

        let own_endpoint_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "local": {
                    "endpoint_url": "http://endpoint.example:9/v1",
                    "served_model_id": "vision-or-not",
                    "credential": "secret-credential-value"
                }
            }
        });

        // 1. Complete own endpoint -> 200, status "read", count 1, secrets absent
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&own_endpoint_config).unwrap(),
        )
        .unwrap();

        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(body["schema_check"]["status"], "followed");
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        assert_eq!(
            roots_seen.lock().unwrap().as_slice(),
            std::slice::from_ref(&root),
            "the check runs against the route's own journal root"
        );
        let body_str = serde_json::to_string(&body).unwrap();
        assert!(!body_str.contains("secret-credential-value"));
        assert!(!body_str.contains("http://endpoint.example:9/v1"));
        assert!(body.get("error").is_none());
        assert!(body.get("detail").is_none());

        // 2. No local endpoint (default temp journal) -> 200 not_applicable, count 1 (unchanged)
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .unwrap();
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "not_applicable");
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        // 3. Whitespace-only URL, and separately blank model, even with confidential = {} -> not_applicable, checker 0
        let whitespace_url_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "local": {
                    "endpoint_url": "   \t\n  ",
                    "served_model_id": "vision-or-not"
                }
            },
            "services": { "confidential": {} }
        });
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&whitespace_url_config).unwrap(),
        )
        .unwrap();
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "not_applicable");
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        let blank_model_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "local": {
                    "endpoint_url": "http://endpoint.example:9/v1",
                    "served_model_id": "  "
                }
            },
            "services": { "confidential": {} }
        });
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&blank_model_config).unwrap(),
        )
        .unwrap();
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "not_applicable");
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        // 4. services.confidential = {} plus complete URL and model -> not_applicable, count 1
        let confidential_empty_obj_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "local": {
                    "endpoint_url": "http://endpoint.example:9/v1",
                    "served_model_id": "vision-or-not"
                }
            },
            "services": { "confidential": {} }
        });
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&confidential_empty_obj_config).unwrap(),
        )
        .unwrap();
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "not_applicable");
        assert_eq!(counter.load(Ordering::SeqCst), 1);

        // 5. services.confidential = true, and one of string / array / null -> own, checker invoked
        for conf_val in [
            json!(true),
            json!("not an object"),
            json!([1, 2]),
            Value::Null,
        ] {
            let non_obj_conf_config = json!({
                "setup": { "completed_at": 1767225600 },
                "providers": {
                    "local": {
                        "endpoint_url": "http://endpoint.example:9/v1",
                        "served_model_id": "vision-or-not"
                    }
                },
                "services": { "confidential": conf_val }
            });
            fs::write(
                root.join("config/journal.json"),
                serde_json::to_vec(&non_obj_conf_config).unwrap(),
            )
            .unwrap();
            let before = counter.load(Ordering::SeqCst);
            let req = Request::post("/app/thinking/api/local/endpoint/check")
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
            let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["image_check"]["status"], "read");
            assert_eq!(counter.load(Ordering::SeqCst), before + 1);
        }

        // 6. Trailing /v1 is own, and also without /v1 is own
        let no_v1_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "local": {
                    "endpoint_url": "http://endpoint.example:9",
                    "served_model_id": "vision-or-not"
                }
            }
        });
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&no_v1_config).unwrap(),
        )
        .unwrap();
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);

        // 7. providers.active.provider = openai plus complete saved endpoint -> own, checker invoked
        let active_openai_config = json!({
            "setup": { "completed_at": 1767225600 },
            "providers": {
                "active": { "provider": "openai" },
                "local": {
                    "endpoint_url": "http://endpoint.example:9/v1",
                    "served_model_id": "vision-or-not"
                }
            }
        });
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&active_openai_config).unwrap(),
        )
        .unwrap();
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);

        // 8. Checker returns Err(()) -> 200 unchecked / unavailable
        mode.store(MODE_ERROR, Ordering::SeqCst);
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "unchecked");
        assert_eq!(body["image_check"]["reason"], "unavailable");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);

        // 9. Checker panics with secrets -> 200 unchecked / unavailable, no secrets, no error/detail
        mode.store(MODE_PANIC, Ordering::SeqCst);
        let before = counter.load(Ordering::SeqCst);
        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        std::panic::set_hook(prev_hook);
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "unchecked");
        assert_eq!(body["image_check"]["reason"], "unavailable");
        assert!(body.get("error").is_none());
        assert!(body.get("detail").is_none());
        let body_str = serde_json::to_string(&body).unwrap();
        assert!(!body_str.contains("secret-credential-value"));
        assert!(!body_str.contains("http://endpoint.example:9/v1"));
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);
        mode.store(MODE_SUCCESS, Ordering::SeqCst);

        // 10. POST a JSON body whose endpoint_url is http://body-must-not-win.example while saved config is own
        // Checker runs once on saved config. Neither URL in response body.
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&own_endpoint_config).unwrap(),
        )
        .unwrap();
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"endpoint_url":"http://body-must-not-win.example","served_model_id":"sentinel"}"#,
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);
        let body_str = serde_json::to_string(&body).unwrap();
        assert!(!body_str.contains("http://body-must-not-win.example"));
        assert!(!body_str.contains("http://endpoint.example:9/v1"));

        // 11. POST that same body when no endpoint is saved -> not_applicable, checker count unchanged
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .unwrap();
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"endpoint_url":"http://body-must-not-win.example","served_model_id":"sentinel"}"#,
            ))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "not_applicable");
        assert_eq!(counter.load(Ordering::SeqCst), before);

        // 12. Unreadable config: replace config/journal.json with directory
        fs::remove_file(root.join("config/journal.json")).unwrap();
        fs::create_dir(root.join("config/journal.json")).unwrap();
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["reason_code"], "settings_operation_failed");
        assert_eq!(counter.load(Ordering::SeqCst), before);
        fs::remove_dir(root.join("config/journal.json")).unwrap();

        // 13. Form-typed POST (text/plain and application/x-www-form-urlencoded), own endpoint saved
        // Status 415, checker count unchanged.
        let composed_app =
            crate::router(root.clone()).layer(axum::extract::Extension(image_override.clone()));
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&own_endpoint_config).unwrap(),
        )
        .unwrap();
        for content_type in ["text/plain", "application/x-www-form-urlencoded"] {
            let before = counter.load(Ordering::SeqCst);
            let req = Request::post("/app/thinking/api/local/endpoint/check")
                .header("content-type", content_type)
                .header("origin", "http://localhost:5015")
                .header("sec-fetch-site", "same-origin")
                .body(Body::from("{}"))
                .unwrap();
            let resp = composed_app.clone().oneshot(req).await.unwrap();
            assert_eq!(
                resp.status(),
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "{content_type}"
            );
            assert_eq!(counter.load(Ordering::SeqCst), before, "{content_type}");
        }

        // 14. Cross-site: loopback_guard::apply_layer, Host: localhost, Sec-Fetch-Site: cross-site, own endpoint
        // 403 and reason_code "cross_origin_blocked", checker 0.
        let loopback_app = crate::loopback_guard::apply_layer(composed_app.clone());
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .header("host", "localhost")
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap();
        let resp = loopback_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["reason_code"], "cross_origin_blocked");
        assert_eq!(counter.load(Ordering::SeqCst), before);

        // 15. Positive twin: Host: localhost, Sec-Fetch-Site: same-origin
        // Once with no content-type and once with application/json.
        // Checker invoked exactly once per request. 200 with image_check.
        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .header("host", "localhost")
            .header("sec-fetch-site", "same-origin")
            .body(Body::empty())
            .unwrap();
        let resp = loopback_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);

        let before = counter.load(Ordering::SeqCst);
        let req = Request::post("/app/thinking/api/local/endpoint/check")
            .header("host", "localhost")
            .header("sec-fetch-site", "same-origin")
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let resp = loopback_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["image_check"]["status"], "read");
        assert_eq!(counter.load(Ordering::SeqCst), before + 1);

        let _ = fs::remove_dir_all(root);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn overlapping_save_fails_closed() {
        use axum::body::Bytes;
        use axum::extract::Extension;

        let response = super::mutation_error(
            crate::window_catalog::ENGLISH,
            solstone_core_thinking::MutationError::StaleProbe,
        );
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(!body.contains("\"success\":true"));
        assert!(!body.contains("\"success\": true"));

        let root = std::env::temp_dir().join(format!(
            "solstone-thinking-overlap-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"), b"{}").unwrap();
        let admitted = solstone_core_journal_io::JournalRoot::open(&root).expect("journal root");
        let cancellation = solstone_core_thinking::providers::Cancellation::never();
        let validation_root = Arc::new(solstone_core_journal_io::JournalRoot::open(&root).unwrap());
        let witness_b = solstone_core_brain::capture_credential_validation_bound(
            validation_root.clone(),
            &root,
            solstone_core_brain::CredentialHoldTarget::Managed {
                provider: "openai",
                credential: "key-b",
            },
        )
        .unwrap();
        let witness_a = solstone_core_brain::capture_credential_validation_bound(
            validation_root,
            &root,
            solstone_core_brain::CredentialHoldTarget::Managed {
                provider: "openai",
                credential: "key-a",
            },
        )
        .unwrap();
        let rejection = json!({"valid":false,"reason_code":"provider_key_invalid"});
        let committed = solstone_core_thinking::providers::save_key(
            &root,
            &admitted,
            &cancellation,
            "OPENAI_API_KEY",
            "openai",
            "key-b",
            Some(rejection),
            "",
            None,
            Some(witness_b),
        )
        .expect("save B commits");
        assert_eq!(committed["success"], true);
        let stored = solstone_core_thinking::read_config(&root).expect("config");
        let entry = stored["providers"]["key_validation"]["openai"].clone();
        let before = fs::read(root.join("config/journal.json")).unwrap();
        let stale = solstone_core_thinking::providers::save_key(
            &root,
            &admitted,
            &cancellation,
            "OPENAI_API_KEY",
            "openai",
            "key-a",
            Some(json!({"valid":true})),
            "",
            None,
            Some(witness_a),
        )
        .expect_err("save A is stale");
        assert!(matches!(
            stale,
            solstone_core_thinking::MutationError::StaleProbe
        ));
        assert_eq!(fs::read(root.join("config/journal.json")).unwrap(), before);
        assert_eq!(
            solstone_core_thinking::read_config(&root).expect("config")["env"]["OPENAI_API_KEY"],
            "key-b"
        );
        assert_eq!(
            solstone_core_thinking::read_config(&root).expect("config")["providers"]["key_validation"]
                ["openai"]["credential_hmac"],
            entry["credential_hmac"]
        );

        let rejected = super::save_key(
            Extension(Arc::new(crate::JournalRoot(root.clone()))),
            None,
            Bytes::from(r#"{"env_var":"NOT_A_KEY","value":"key-a"}"#),
        )
        .await;
        assert_ne!(rejected.status(), StatusCode::OK);
        let rejected_body = to_bytes(rejected.into_body(), usize::MAX).await.unwrap();
        let rejected_body = String::from_utf8(rejected_body.to_vec()).unwrap();
        assert!(!rejected_body.contains("\"success\":true"));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(all(unix, not(target_os = "android")))]
    #[test]
    fn http_save_keeps_the_key_that_won_the_probe() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::os::unix::fs::PermissionsExt;
        use std::thread;
        use std::time::{SystemTime, UNIX_EPOCH};

        use axum::body::Bytes;
        use axum::extract::Extension;

        const SECRET_A: &str = "alpha-save-secret";
        const SECRET_B: &str = "beta-save-secret";
        const BODY_CANARY: &str = "PROVIDER-BODY-CANARY";
        const MARKER: &str = "SOLSTONE_HTTP_SAVE_REEXEC";

        if std::env::var(MARKER).ok().as_deref() != Some("1") {
            let current = std::env::current_exe().expect("test executable");
            let original_sibling = current
                .parent()
                .expect("deps")
                .join(format!("solstone-core{}", std::env::consts::EXE_SUFFIX));
            let before = fs::metadata(&original_sibling).ok().map(|meta| meta.len());
            let private_dir = PathBuf::from("/var/tmp").join(format!(
                "solstone-http-save-reexec-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            ));
            fs::create_dir_all(&private_dir).expect("private directory");
            let child_exe = private_dir.join(current.file_name().expect("executable name"));
            fs::copy(&current, &child_exe).expect("private test executable");
            let output = std::process::Command::new(&child_exe)
                .arg("--exact")
                .arg("thinking::tests::http_save_keeps_the_key_that_won_the_probe")
                .arg("--nocapture")
                .env(MARKER, "1")
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .output()
                .expect("re-exec");
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                output.status.success(),
                "private save harness failed: {stdout}{stderr}"
            );
            assert!(stdout.contains("http_save_keeps_the_key_that_won_the_probe"));
            assert!(stdout.contains("... ok"));
            assert_eq!(
                fs::metadata(&original_sibling).ok().map(|meta| meta.len()),
                before
            );
            let _ = fs::remove_dir_all(private_dir);
            return;
        }

        struct SiblingGuard {
            path: PathBuf,
            previous: Option<Vec<u8>>,
        }
        impl Drop for SiblingGuard {
            fn drop(&mut self) {
                match &self.previous {
                    Some(bytes) => {
                        let _ = fs::write(&self.path, bytes);
                    }
                    None => {
                        let _ = fs::remove_file(&self.path);
                    }
                }
            }
        }

        let root = PathBuf::from("/var/tmp").join(format!(
            "solstone-thinking-http-save-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(root.join("config")).expect("config");
        fs::write(root.join("config/journal.json"), b"{}").expect("config");
        let receipt = root.with_file_name(format!(
            "{}-receipt",
            root.file_name().expect("journal name").to_string_lossy()
        ));
        let receipt_text = receipt.display().to_string();
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback");
        let port = listener.local_addr().expect("port").port();
        let sibling = std::env::current_exe()
            .expect("test executable")
            .parent()
            .expect("private directory")
            .join(format!("solstone-core{}", std::env::consts::EXE_SUFFIX));
        let previous = fs::read(&sibling).ok();
        // The stub is bash, not an interpreter the Rust gate forbids, so this
        // case runs the same way in the full gate as it does locally.
        let script = format!(
            r#"#!/bin/bash
set -u
receipt='{receipt_text}'
override=${{SOLSTONE_GENERATE_API_KEY_OVERRIDE:-}}
printf '%s\n' "$override" >> "$receipt"
stdin=$(cat)
sentence='Reply with the single word OK.'
case "$stdin" in
    *"$sentence"*) payload=$sentence ;;
    *) payload=STDIN-LACKS-CANNED-SENTENCE ;;
esac
exec 3<>/dev/tcp/127.0.0.1/{port} || exit 1
printf 'POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: %d\r\nConnection: close\r\n\r\n%s' \
    "${{#payload}}" "$payload" >&3
response=$(cat <&3)
status_line=${{response%%$'\r'*}}
status=${{status_line#* }}
status=${{status%% *}}
body=${{response#*$'\r\n\r\n'}}
if [ "$status" = 200 ]; then
    outcome=generated
    reason_code=null
    out='{{"schema":"solstone-generate-response-v2","outcome":"generated","text":"OK","model":"solstone-key-check","usage":{{}},"finish_reason":"stop"}}'
else
    outcome=refused
    reason_code='"provider_key_invalid"'
    out=$(printf '{{"schema":"solstone-generate-response-v2","outcome":"refused","reason":"provider-response-invalid","reason_code":"provider_key_invalid","retryable":false,"blocking":true,"detail":"%s"}}' "$body")
fi
printf '{{"credential":"%s","outcome":"%s","reason_code":%s}}\n' "$override" "$outcome" "$reason_code" >> "$receipt-outcomes"
printf '%s' "$out"
"#
        );
        fs::write(&sibling, script).expect("stub");
        fs::set_permissions(&sibling, fs::Permissions::from_mode(0o755)).expect("stub mode");
        let _guard = SiblingGuard {
            path: sibling,
            previous,
        };

        fn invoke(root: PathBuf, body: String) -> (StatusCode, String) {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime");
            runtime.block_on(async {
                let response = super::save_key(
                    Extension(Arc::new(crate::JournalRoot(root))),
                    None,
                    Bytes::from(body),
                )
                .await;
                let status = response.status();
                let bytes = to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body");
                (status, String::from_utf8(bytes.to_vec()).expect("utf8"))
            })
        }
        fn read_http(stream: &mut std::net::TcpStream) -> String {
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(30)))
                .expect("timeout");
            let mut buffer = Vec::new();
            let mut chunk = [0u8; 2048];
            loop {
                match stream.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(count) => {
                        buffer.extend_from_slice(&chunk[..count]);
                        if let Some(split) =
                            buffer.windows(4).position(|window| window == b"\r\n\r\n")
                        {
                            let headers = String::from_utf8_lossy(&buffer[..split]);
                            let length = headers
                                .lines()
                                .find_map(|line| {
                                    let (name, value) = line.split_once(':')?;
                                    name.eq_ignore_ascii_case("content-length")
                                        .then(|| value.trim().parse::<usize>().ok())?
                                })
                                .unwrap_or(0);
                            if buffer.len() >= split + 4 + length {
                                break;
                            }
                        }
                    }
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            || error.kind() == std::io::ErrorKind::TimedOut =>
                    {
                        break;
                    }
                    Err(_) => break,
                }
            }
            String::from_utf8_lossy(&buffer).into_owned()
        }
        fn write_http(stream: &mut std::net::TcpStream, status: u16, body: &str) {
            let message = format!(
                "HTTP/1.1 {status} Save\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(message.as_bytes()).expect("response");
        }

        let root_a = root.clone();
        let save_a = thread::spawn(move || {
            invoke(
                root_a,
                format!(r#"{{"env_var":"OPENAI_API_KEY","value":"{SECRET_A}"}}"#),
            )
        });
        fn accept_bounded(listener: &TcpListener) -> std::net::TcpStream {
            use std::time::{Duration, Instant};
            listener.set_nonblocking(true).expect("nonblocking");
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                match listener.accept() {
                    Ok((stream, _)) => {
                        stream.set_nonblocking(false).expect("blocking");
                        stream
                            .set_read_timeout(Some(Duration::from_secs(30)))
                            .expect("read timeout");
                        return stream;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if Instant::now() >= deadline {
                            panic!("accept timed out");
                        }
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(error) => panic!("accept failed: {error}"),
                }
            }
        }
        let (mut stream_a, request_a) = {
            let mut stream = accept_bounded(&listener);
            let request = read_http(&mut stream);
            (stream, request)
        };
        assert!(request_a.contains("Reply with the single word OK."));
        let root_b = root.clone();
        let save_b = thread::spawn(move || {
            invoke(
                root_b,
                format!(r#"{{"env_var":"OPENAI_API_KEY","value":"{SECRET_B}"}}"#),
            )
        });
        let (mut stream_b, request_b) = {
            let mut stream = accept_bounded(&listener);
            let request = read_http(&mut stream);
            (stream, request)
        };
        assert!(request_b.contains("Reply with the single word OK."));
        let recorded = fs::read_to_string(&receipt).expect("probe receipt");
        assert_eq!(recorded.lines().collect::<Vec<_>>(), [SECRET_A, SECRET_B]);
        assert!(!root.join("probe-receipt").exists());
        write_http(&mut stream_b, 200, "OK");
        drop(stream_b);
        let (status_b, body_b) = save_b.join().expect("save B");
        assert_eq!(status_b, StatusCode::OK, "{body_b}");
        let saved_b: Value = serde_json::from_str(&body_b).expect("save B response");
        assert_eq!(saved_b["success"], true);
        assert_eq!(saved_b["validation"]["valid"], true);
        assert!(
            !save_a.is_finished(),
            "A stays pending until its actual refusal is released"
        );
        write_http(&mut stream_a, 401, BODY_CANARY);
        drop(stream_a);
        let (_status_a, body_a) = save_a.join().expect("save A");
        assert!(!body_a.contains("\"success\":true"));
        assert!(!body_a.contains(SECRET_A));
        assert!(!body_a.contains(BODY_CANARY));

        let config = solstone_core_thinking::read_config(&root).expect("config");
        assert_eq!(config["env"]["OPENAI_API_KEY"], SECRET_B);
        assert_eq!(
            config["providers"]["key_validation"]["openai"]["valid"],
            true
        );
        assert!(
            config["providers"]["key_validation"]["openai"]["credential_observation_id"]
                .as_str()
                .is_some_and(|id| id.len() == 64)
        );
        assert!(
            config["providers"]["key_validation"]["openai"]["credential_hmac"]
                .as_str()
                .is_some()
        );
        assert_ne!(config["env"]["OPENAI_API_KEY"], SECRET_A);
        fn walk(path: &std::path::Path, secret: &str, canary: &str) {
            if path.is_dir() {
                for entry in fs::read_dir(path).expect("dir") {
                    walk(&entry.expect("entry").path(), secret, canary);
                }
                return;
            }
            if path.file_name().and_then(|name| name.to_str()) == Some("brain-fingerprint.key") {
                return;
            }
            let bytes = fs::read(path).expect("file");
            let text = String::from_utf8_lossy(&bytes);
            assert!(!text.contains(secret), "{}", path.display());
            assert!(!text.contains(canary), "{}", path.display());
        }
        walk(&root, SECRET_A, BODY_CANARY);
        assert!(!receipt.starts_with(&root));
        let outcomes_path = PathBuf::from(format!("{receipt_text}-outcomes"));
        let outcomes = fs::read_to_string(&outcomes_path)
            .expect("actual probe outcomes")
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("probe outcome"))
            .collect::<Vec<_>>();
        assert_eq!(
            outcomes,
            [
                json!({"credential":SECRET_B,"outcome":"generated","reason_code":null}),
                json!({"credential":SECRET_A,"outcome":"refused","reason_code":"provider_key_invalid"}),
            ]
        );
        let _ = fs::remove_file(outcomes_path);
        let _ = fs::remove_file(&receipt);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn schedule_payload_projects_processing_policy_and_no_active_condition() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = serde_json::json!({
            "processing": {
                "mode": "deferred",
                "gate": {
                    "time_window": { "enabled": false, "start": "02:00", "end": "06:00" },
                    "display_powersave": { "enabled": false }
                },
                "unload_when_idle": false,
                "pause_on_battery": true
            }
        });
        let map = config.as_object().expect("config object");
        let payload = super::build_schedule_payload(dir.path(), map, "en-US");
        assert_eq!(payload["mode"], "deferred");
        assert_eq!(payload["gate"]["time_window"]["enabled"], false);
        assert_eq!(payload["gate"]["time_window"]["start"], "02:00");
        assert_eq!(payload["gate"]["time_window"]["end"], "06:00");
        assert_eq!(payload["unload_when_idle"], false);
        assert_eq!(payload["pause_on_battery"], true);
        assert_eq!(payload["status"]["no_active_condition"], true);
        assert!(
            payload["awake_note"]
                .as_str()
                .is_some_and(|s| !s.is_empty())
        );
    }

    #[test]
    fn observe_thinking_pressure_handles_stt_memory_hold_and_local_only_unfinished_runs() {
        let dir = tempfile::tempdir().expect("tempdir");
        let health = dir.path().join("health");
        std::fs::create_dir_all(&health).expect("health dir");

        let now_ts: jiff::Timestamp = "2026-11-30T20:00:00Z".parse().unwrap();
        let now_secs = now_ts.as_second();

        // 1. Fresh (<24h) stt-memory-hold (exact 3-key schema written by write_stt_memory_hold) surfaces with measured GB.
        std::fs::write(
            health.join("stt-memory-hold.json"),
            serde_json::to_vec(&serde_json::json!({
                "available_bytes": 3_435_973_837_u64, // 3.2 GiB
                "floor_bytes": 4_294_967_296_u64,     // 4.0 GiB
                "updated_at": "2026-11-30T19:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
        let bundled_cfg = serde_json::json!({
            "providers": { "active": { "provider": "local", "model": "qwen3.5-4b" } }
        });
        let p1 = super::observe_thinking_pressure_at(
            dir.path(),
            bundled_cfg.as_object().unwrap(),
            &serde_json::json!({}),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert_eq!(p1["kind"], "stt_memory_hold");
        assert!(p1["cause"].is_null());
        assert_eq!(p1["stt_floor_gb"], "4");
        assert_eq!(p1["stt_available_gb"], "3.2");
        for (locale, available) in [("de", "3,2"), ("id", "3,2"), ("hi", "3.2")] {
            let pressure = super::observe_thinking_pressure_at(
                dir.path(),
                bundled_cfg.as_object().unwrap(),
                &serde_json::json!({}),
                now_ts,
                now_secs,
                locale,
            );
            assert_eq!(pressure["stt_floor_gb"], "4", "{locale}");
            assert_eq!(pressure["stt_available_gb"], available, "{locale}");
        }

        // 2. Active confidential_audio suppresses stt_memory_hold.
        let spp_cfg = serde_json::json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "https://attested.example",
                    "served_model_id": "served-model",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": { "provider": "local", "model": "served-model" },
                "local": {
                    "endpoint_url": "https://attested.example",
                    "served_model_id": "served-model",
                    "credential": "endpoint-credential"
                }
            },
            "transcribe": { "confidential_audio": true }
        });
        let p2 = super::observe_thinking_pressure_at(
            dir.path(),
            spp_cfg.as_object().unwrap(),
            &serde_json::json!({}),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert!(p2["kind"].is_null());
        assert!(p2["cause"].is_null());

        // 3. Stale (>24h) stt-memory-hold is ignored; gpu-allocation-failed triggers local_thinking_pressure with explicit cause.
        std::fs::write(
            health.join("stt-memory-hold.json"),
            serde_json::to_vec(&serde_json::json!({
                "available_bytes": 3_000_000_000_u64,
                "floor_bytes": 4_294_967_296_u64,
                "updated_at": "2026-11-28T10:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();
        let p3 = super::observe_thinking_pressure_at(
            dir.path(),
            bundled_cfg.as_object().unwrap(),
            &serde_json::json!({ "local_runtime": { "reason_code": "gpu-allocation-failed" } }),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert_eq!(p3["kind"], "local_thinking_pressure");
        assert_eq!(p3["cause"], "gpu-allocation-failed");

        // 4. Clean runtime + stale STT marker -> no pressure banner.
        let p4 = super::observe_thinking_pressure_at(
            dir.path(),
            bundled_cfg.as_object().unwrap(),
            &serde_json::json!({ "local_runtime": { "reason_code": "runtime-ready" } }),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert!(p4["kind"].is_null());
        assert!(p4["cause"].is_null());

        // 5. Repeated unfinished local runs emit cause = "unfinished-runs", and gpu-allocation-failed takes precedence when both hold.
        let talents_dir = dir.path().join("talents");
        std::fs::create_dir_all(&talents_dir).unwrap();
        let mut lines = String::new();
        for i in 0..super::LOCAL_UNFINISHED_PRESSURE_THRESHOLD {
            let ts = now_secs - 600 - (i as i64) * 60;
            lines.push_str(&format!(
                "{{\"use_id\":\"u-{i}\",\"ts\":{ts},\"provider\":\"local\",\"status\":\"error\",\"day\":\"20261130\"}}\n"
            ));
        }
        std::fs::write(talents_dir.join("20261130.jsonl"), lines).unwrap();
        let p5 = super::observe_thinking_pressure_at(
            dir.path(),
            bundled_cfg.as_object().unwrap(),
            &serde_json::json!({ "local_runtime": { "reason_code": "runtime-ready" } }),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert_eq!(p5["kind"], "local_thinking_pressure");
        assert_eq!(p5["cause"], "unfinished-runs");
        let p6 = super::observe_thinking_pressure_at(
            dir.path(),
            bundled_cfg.as_object().unwrap(),
            &serde_json::json!({ "local_runtime": { "reason_code": "gpu-allocation-failed" } }),
            now_ts,
            now_secs,
            crate::window_catalog::ENGLISH,
        );
        assert_eq!(p6["kind"], "local_thinking_pressure");
        assert_eq!(p6["cause"], "gpu-allocation-failed");
    }
}

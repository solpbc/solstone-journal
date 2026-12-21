// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native private-link, home-address and device-forget write routes.
//!
//! These POST routes have no local-owner check. That is intentional:
//! pairing is itself an owner act, so a paired device may rewrite the home
//! address, enable or disable the private link, and forget a device that never
//! delivered anything. `pair-start` and `nonce-status` in `network.rs` admit
//! any owner through `require_access`, and a `same_machine` mint still requires
//! hardened loopback. Do not add a local-owner gate here.

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Extension, Path};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_journal_config::read_direct_door_port;
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_sol_link::ledger::{
    AuthorizedClientsRead, ClientActivity, ClientEntry, DeviceActivityRead, SourceRecord,
    read_authorized_clients, read_device_activity,
};
use solstone_core_sol_link::pairing::addresses::{is_allowed_direct_ipv4, is_usable_ipv4};
use solstone_core_sol_link::service_identity::ServiceIdentity;
use solstone_core_spl::{
    CancelPendingError, CommitFreeEnableOutcome, EnrollError, EnrollMode,
    FREE_CREDENTIAL_INTERACTIVE_TIMEOUT, FreeCredentialError, FreeCredentialFn, PendingEnableError,
    RELAY_ADMISSION_INTERACTIVE_TIMEOUT, RelayAdmissionProbeFn, RelayAdmissionProbeResult,
    RenewalHealthStatus, RenewalStatusStore, SERVICES_CREDENTIAL_ISSUER,
    begin_pending_enable_at_root, ca_spki_fingerprint, cancel_pending_enable,
    clear_pending_enable_if_matches, commit_free_enable_at_root, disable_spl,
    enable_spl_at_root_with, enroll_home, expected_relay_audience, free_private_network_enabled,
    probe_relay_admission, relay_url, request_free_credential, services_portal_url,
    update_pending_enable_at_root, validate_free_credential,
};
use solstone_core_thinking::confidential::{HandoffResult, OperationRegistry, Phase};

use crate::JournalRoot;
use crate::assets;
use crate::link_health_cache::RelayHealthCacheStore;
use crate::network::refusal;
use crate::network_status::{
    format_unix_rfc3339, private_link_body, private_link_body_with_context,
};
use crate::pair_window_manager::{PairWindowManager, unix_seconds};
use crate::service_handoffs::{HandoffRun, ServiceHandoffs, interrupted};
use crate::window_catalog::{self, response_locale};

const SERVICE: &str = "spl";
const DEFAULT_PORTAL_URL: &str = "https://services.solstone.app";
/// How long a turn-on keeps waiting once the portal says a subscription is
/// needed. The portal keeps the consent open for the same hour.
const SUBSCRIBE_WAIT: Duration = Duration::from_secs(60 * 60);
const SUBSCRIBE_POLL: Duration = Duration::from_secs(5);

#[derive(Clone, Debug)]
pub enum SplPollOutcome {
    Continue,
    Failed {
        token: String,
        detail: Option<String>,
    },
    Success(Map<String, Value>),
}

pub trait SplPoll: Send + Sync {
    fn poll(&self, base_url: &str, nonce: &str) -> SplPollOutcome;
}
pub trait SplEnrollment: Send + Sync {
    fn enroll(
        &self,
        journal: &std::path::Path,
        identity: &ServiceIdentity,
        ca_pubkey: &str,
    ) -> Result<String, EnrollError>;
}

#[derive(Clone)]
pub struct SplRuntimeOverride {
    pub portal_base_url: String,
    pub poll: Arc<dyn SplPoll>,
    pub enrollment: Arc<dyn SplEnrollment>,
    pub subscribe_poll: Duration,
}
#[derive(Clone)]
pub struct NetworkOperationsOverride(pub Arc<OperationRegistry>);
#[derive(Clone)]
pub struct SplDisableFailureOverride;
#[derive(Clone, Copy, Debug)]
pub struct FreePrivateNetworkOverride(pub bool);
#[derive(Clone)]
pub struct RenewalWake(pub Arc<tokio::sync::Notify>);
#[derive(Clone)]
pub struct FreeSplRuntimeOverride {
    pub issuer: String,
    pub request_credential: FreeCredentialFn,
    pub probe_relay: RelayAdmissionProbeFn,
    pub now_unix: Arc<dyn Fn() -> i64 + Send + Sync>,
}

pub(crate) fn resolve_free_private_network(
    override_flag: Option<FreePrivateNetworkOverride>,
) -> bool {
    override_flag
        .map(|flag| flag.0)
        .unwrap_or_else(free_private_network_enabled)
}
#[derive(Clone)]
struct SplRuntime {
    portal_base_url: String,
    poll: Arc<dyn SplPoll>,
    enrollment: Arc<dyn SplEnrollment>,
    subscribe_poll: Duration,
}
struct PortalPoll;
struct RelayEnrollment;

impl SplPoll for PortalPoll {
    fn poll(&self, base_url: &str, nonce: &str) -> SplPollOutcome {
        let agent = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(35)))
            .timeout_recv_response(Some(Duration::from_secs(35)))
            .timeout_recv_body(Some(Duration::from_secs(35)))
            .timeout_global(Some(Duration::from_secs(35)))
            .build()
            .new_agent();
        let response = match agent
            .get(&format!("{base_url}/handoff/spl?nonce={nonce}"))
            .header("Connection", "close")
            .call()
        {
            Ok(value) => value,
            Err(ureq::Error::Timeout(_)) => return SplPollOutcome::Continue,
            Err(error) => {
                return SplPollOutcome::Failed {
                    token: "portal_unreachable".to_owned(),
                    detail: Some(error.to_string()),
                };
            }
        };
        match response.status().as_u16() {
            204 => SplPollOutcome::Continue,
            400 => SplPollOutcome::Failed {
                token: "nonce_invalid".to_owned(),
                detail: None,
            },
            410 => SplPollOutcome::Failed {
                token: "consent_link_expired".to_owned(),
                detail: None,
            },
            200 => match response
                .into_body()
                .read_to_string()
                .ok()
                .and_then(|body| serde_json::from_str::<Value>(&body).ok())
                .and_then(|value| value.as_object().cloned())
            {
                Some(value) => SplPollOutcome::Success(value),
                None => SplPollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                },
            },
            _ => SplPollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None,
            },
        }
    }
}
impl SplEnrollment for RelayEnrollment {
    fn enroll(
        &self,
        journal: &std::path::Path,
        identity: &ServiceIdentity,
        _ca_pubkey: &str,
    ) -> Result<String, EnrollError> {
        enroll_home(
            &solstone_core_spl::relay_url(journal),
            &identity.instance_id,
            &solstone_core_spl::enrollment_ca(journal)?,
            EnrollMode::Establish,
        )
    }
}

pub fn router(prefix: &str) -> axum::Router {
    let runtime = SplRuntime {
        portal_base_url: std::env::var("SERVICES_PORTAL_URL")
            .unwrap_or_else(|_| DEFAULT_PORTAL_URL.to_owned())
            .trim_end_matches('/')
            .to_owned(),
        poll: Arc::new(PortalPoll),
        enrollment: Arc::new(RelayEnrollment),
        subscribe_poll: SUBSCRIBE_POLL,
    };
    axum::Router::new()
        .route(
            &format!("{prefix}/host-address"),
            axum::routing::post(set_home_address),
        )
        .route(
            &format!("{prefix}/private-link/enable"),
            axum::routing::post(private_link_enable),
        )
        .route(
            &format!("{prefix}/private-link/cancel"),
            axum::routing::post(private_link_cancel),
        )
        .route(
            &format!("{prefix}/private-link/disable"),
            axum::routing::post(private_link_disable),
        )
        .route(
            &format!("{prefix}/api/devices/{{fingerprint}}/forget"),
            axum::routing::post(forget_device),
        )
        .layer(Extension(HostLabel(local_host_label())))
        .layer(Extension(runtime))
}

async fn set_home_address(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    let locale = response_locale(locale);
    let object = serde_json::from_slice::<Value>(&body)
        .ok()
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    let requested = object
        .get("home_address")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty());
    let expected_port = match read_direct_door_port(&journal.0) {
        Ok(port) => port,
        Err(_) => {
            return refusal(
                "service_operation_failed",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.service.operation.failed.couldn.t.save.your.journal",
                ),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let address = match requested {
        Some(value) => match validate_home_address(value, expected_port, locale) {
            Ok(value) => Some(value),
            Err(detail) => {
                return refusal("invalid_config_value", &detail, StatusCode::BAD_REQUEST);
            }
        },
        None => None,
    };
    let result = mutate_journal_config(&journal.0, Default::default(), |config| {
        let pairing = object_at(config, "pairing");
        let next = address.as_ref().map(|value| Value::String(value.clone()));
        let changed = pairing.get("home_address") != next.as_ref();
        if let Some(value) = &address {
            pairing.insert("home_address".to_owned(), Value::String(value.clone()));
        } else {
            pairing.remove("home_address");
        }
        JournalConfigMutation { changed, value: () }
    });
    if result.is_err() {
        return refusal(
            "service_operation_failed",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.service.operation.failed.couldn.t.save.your.journal",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    let value = std::fs::read(journal.0.join("config/journal.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|value| {
            value
                .get("pairing")
                .and_then(|value| value.get("home_address"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    Json(json!({"ok": true, "home_address": value})).into_response()
}

#[derive(Debug)]
enum FreeEnableReply {
    Enabled,
    Pending {
        reason_code: &'static str,
        retry_after_unix: Option<i64>,
    },
    Cancelled,
    AbusePaused,
    Suspended,
    AlreadyEnabled,
    Internal,
}

type EnableOverrideExts = (
    Option<Extension<SplRuntimeOverride>>,
    Option<Extension<NetworkOperationsOverride>>,
    Option<Extension<FreePrivateNetworkOverride>>,
    Option<Extension<FreeSplRuntimeOverride>>,
);

type FreeHealthExts = (
    Option<Extension<RelayHealthCacheStore>>,
    Option<Extension<RenewalStatusStore>>,
    Option<Extension<RenewalWake>>,
);

type DisableFreeExts = (
    Option<Extension<RelayHealthCacheStore>>,
    Option<Extension<RenewalStatusStore>>,
    Option<Extension<RenewalWake>>,
    Option<Extension<FreePrivateNetworkOverride>>,
);

#[allow(clippy::too_many_arguments)]
async fn private_link_enable(
    Extension(admitted_root): Extension<Arc<solstone_core_journal_io::JournalRoot>>,
    handoffs: Option<Extension<Arc<ServiceHandoffs>>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    Extension(runtime): Extension<SplRuntime>,
    pair_windows: Option<Extension<Arc<PairWindowManager>>>,
    (override_runtime, override_operations, free_override, free_runtime): EnableOverrideExts,
    (health_cache, renewal_status, renewal_wake): FreeHealthExts,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let handoffs =
        ServiceHandoffs::for_request(handoffs.map(|Extension(owner)| owner), admitted_root);
    let journal = JournalRoot(handoffs.root().canonical_path().to_owned());
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    if handoffs.root().revalidate_canonical_binding().is_err() {
        return refusal(
            "service_operation_failed",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    let free_mode = resolve_free_private_network(free_override.map(|Extension(value)| value));
    if free_mode {
        return private_link_enable_free(
            handoffs,
            journal,
            operations,
            pair_windows.map(|Extension(pw)| pw),
            free_runtime.map(|Extension(rt)| rt),
            health_cache.map(|Extension(c)| c),
            renewal_status.map(|Extension(s)| s),
            renewal_wake.map(|Extension(w)| w.0),
            locale,
        )
        .await;
    }
    let enabled =
        private_link_body(&journal.0, Some(operations.operation_raw(SERVICE))).state == "enabled";
    if handoffs.root().revalidate_canonical_binding().is_err() {
        return refusal(
            "service_operation_failed",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    if enabled {
        return refusal(
            "invalid_operation_for_state",
            &copy(locale, "SPL_PRIVATE_LINK_ALREADY_ENABLED_DETAIL"),
            StatusCode::BAD_REQUEST,
        );
    }
    let runtime = override_runtime
        .map(|Extension(value)| SplRuntime {
            portal_base_url: value.portal_base_url.trim_end_matches('/').to_owned(),
            poll: value.poll,
            enrollment: value.enrollment,
            subscribe_poll: value.subscribe_poll,
        })
        .unwrap_or(runtime);
    let (ready, result) = tokio::sync::oneshot::channel();
    let polling_operations = Arc::clone(&operations);
    let reply_operations = Arc::clone(&operations);
    let start = handoffs
        .start(SERVICE, "spl_enable", operations, move |run| async move {
            let Ok(prepared) = run
                .prepare_consent(runtime.portal_base_url.clone(), "spl")
                .await
            else {
                return outcome(Phase::Error, "local_error", None);
            };
            let Some(operation) = run.publish_portal(prepared.portal_url) else {
                return interrupted();
            };
            let _ = ready.send(operation);
            run_handoff(
                run,
                polling_operations,
                runtime,
                prepared.nonce,
                pair_windows.map(|Extension(pw)| pw),
                (prepared.service, prepared.ca_pem),
            )
            .await
        })
        .await;
    let handle = match start {
        Err(crate::service_handoffs::StartRefused::Busy) => return busy_refusal(locale),
        Err(crate::service_handoffs::StartRefused::Stopped) => {
            return refusal(
                "service_operation_failed",
                &copy(
                    locale,
                    "SPL_PRIVATE_LINK_CONSENT_LINK_PREPARE_FAILED_DETAIL",
                ),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
        Ok(handle) => handle,
    };
    let prepared = result.await;
    if prepared.is_err() {
        reply_operations.wait_until_closed(SERVICE, handle).await;
    }
    match prepared {
        Ok(operation) => {
            let operation =
                window_catalog::with_portal_language(operation, handoffs.configured_language());
            (
                StatusCode::ACCEPTED,
                Json(json!({"success":true,"service":SERVICE,"operation":operation})),
            )
                .into_response()
        }
        Err(_) => refusal(
            "service_operation_failed",
            &copy(
                locale,
                "SPL_PRIVATE_LINK_CONSENT_LINK_PREPARE_FAILED_DETAIL",
            ),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
async fn private_link_enable_free(
    handoffs: Arc<ServiceHandoffs>,
    journal: JournalRoot,
    operations: Arc<OperationRegistry>,
    pair_windows: Option<Arc<PairWindowManager>>,
    free_runtime: Option<FreeSplRuntimeOverride>,
    health_cache: Option<RelayHealthCacheStore>,
    renewal_status: Option<RenewalStatusStore>,
    renewal_wake: Option<Arc<tokio::sync::Notify>>,
    locale: &str,
) -> Response {
    let now_unix_fn: Arc<dyn Fn() -> i64 + Send + Sync> = free_runtime
        .as_ref()
        .map(|rt| Arc::clone(&rt.now_unix))
        .unwrap_or_else(|| Arc::new(unix_seconds));
    let now_unix = (now_unix_fn)();
    let now_ms = Timestamp::now().as_millisecond();
    let cache_snapshot = health_cache.as_ref().and_then(|cache| {
        cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    });
    let renewal_snapshot = renewal_status.as_ref().map(RenewalStatusStore::snapshot);
    let current = private_link_body_with_context(
        &journal.0,
        Some(operations.operation_raw(SERVICE)),
        true,
        cache_snapshot.as_ref(),
        renewal_snapshot.as_ref(),
        now_unix,
        now_ms,
    );
    if handoffs.root().revalidate_canonical_binding().is_err() {
        return refusal(
            "service_operation_failed",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    if current.posture == "spl" && current.reach_condition == Some("suspended") {
        return paused_refusal(
            "relay_suspended",
            "Private network is suspended for this journal. Contact support at https://support.solstone.app/.",
        );
    }
    if current.posture == "spl" && current.reach_condition == Some("paused") {
        return paused_refusal(
            "reach_paused",
            "Private network is paused for this journal. Contact support at https://support.solstone.app/.",
        );
    }
    let allow_from_lapsed_spl = current.posture == "spl"
        && (current.reach_condition == Some("lapsed") || current.state == "inconsistent");
    if current.state == "enabled" {
        return refusal(
            "invalid_operation_for_state",
            &copy(locale, "SPL_PRIVATE_LINK_ALREADY_ENABLED_DETAIL"),
            StatusCode::BAD_REQUEST,
        );
    }

    let issuer = free_runtime
        .as_ref()
        .map(|rt| rt.issuer.clone())
        .unwrap_or_else(|| SERVICES_CREDENTIAL_ISSUER.to_owned());
    let request_fn: FreeCredentialFn = free_runtime
        .as_ref()
        .map(|rt| Arc::clone(&rt.request_credential))
        .unwrap_or_else(|| {
            let expected_issuer = issuer.clone();
            Arc::new(move |committed, relay_base, prior, now| {
                request_free_credential(
                    &services_portal_url(),
                    committed,
                    relay_base,
                    &expected_issuer,
                    prior,
                    now,
                    FREE_CREDENTIAL_INTERACTIVE_TIMEOUT,
                )
            })
        });
    let probe_fn: RelayAdmissionProbeFn = free_runtime
        .as_ref()
        .map(|rt| Arc::clone(&rt.probe_relay))
        .unwrap_or_else(|| {
            Arc::new(|relay_base, credential| {
                probe_relay_admission(relay_base, credential, RELAY_ADMISSION_INTERACTIVE_TIMEOUT)
            })
        });

    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
    let reply_operations = Arc::clone(&operations);
    let task_status = renewal_status.clone();
    let task_wake = renewal_wake.clone();
    let task_now = Arc::clone(&now_unix_fn);
    let start = handoffs
        .start(SERVICE, "spl_enable", operations, move |run| async move {
            let (reply, handoff_result) = execute_free_enable(
                run,
                pair_windows,
                task_status,
                task_wake,
                issuer,
                request_fn,
                probe_fn,
                task_now,
                allow_from_lapsed_spl,
            )
            .await;
            let _ = reply_tx.send(reply);
            handoff_result
        })
        .await;
    let handle = match start {
        Err(crate::service_handoffs::StartRefused::Busy) => return busy_refusal(locale),
        Err(crate::service_handoffs::StartRefused::Stopped) => {
            return refusal(
                "service_operation_failed",
                "",
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
        Ok(handle) => handle,
    };
    let reply = reply_rx.await.unwrap_or(FreeEnableReply::Internal);
    reply_operations.wait_until_closed(SERVICE, handle).await;

    let build_status = || {
        let cache_snap = health_cache.as_ref().and_then(|cache| {
            cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone()
        });
        let renewal_snap = renewal_status.as_ref().map(RenewalStatusStore::snapshot);
        let now_s = (now_unix_fn)();
        let now_m = Timestamp::now().as_millisecond();
        let op = window_catalog::localize_handoff(
            reply_operations.operation_raw(SERVICE),
            locale,
            solstone_core_journal_config::read_configured_language(&journal.0),
        );
        let mut status = serde_json::to_value(private_link_body_with_context(
            &journal.0,
            Some(op.clone()),
            true,
            cache_snap.as_ref(),
            renewal_snap.as_ref(),
            now_s,
            now_m,
        ))
        .expect("status serializes");
        status
            .as_object_mut()
            .expect("status object")
            .remove("success");
        (status, op)
    };

    match reply {
        FreeEnableReply::Enabled => {
            let (status, operation) = build_status();
            (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "service": SERVICE,
                    "state": "enabled",
                    "status": status,
                    "operation": operation,
                })),
            )
                .into_response()
        }
        FreeEnableReply::Pending {
            reason_code,
            retry_after_unix,
        } => {
            let (status, operation) = build_status();
            (
                StatusCode::ACCEPTED,
                Json(json!({
                    "success": true,
                    "service": SERVICE,
                    "state": "pending",
                    "reason_code": reason_code,
                    "retry_after_at": retry_after_unix.and_then(format_unix_rfc3339),
                    "status": status,
                    "operation": operation,
                })),
            )
                .into_response()
        }
        FreeEnableReply::Cancelled => {
            let (status, operation) = build_status();
            (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "service": SERVICE,
                    "state": "not_enabled",
                    "cancelled": true,
                    "status": status,
                    "operation": operation,
                })),
            )
                .into_response()
        }
        FreeEnableReply::AbusePaused => paused_refusal(
            "reach_paused",
            "Private network is paused for this journal. Contact support at https://support.solstone.app/.",
        ),
        FreeEnableReply::Suspended => paused_refusal(
            "relay_suspended",
            "Private network is suspended for this journal. Contact support at https://support.solstone.app/.",
        ),
        FreeEnableReply::AlreadyEnabled => refusal(
            "invalid_operation_for_state",
            &copy(locale, "SPL_PRIVATE_LINK_ALREADY_ENABLED_DETAIL"),
            StatusCode::BAD_REQUEST,
        ),
        FreeEnableReply::Internal => refusal(
            "service_operation_failed",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
async fn execute_free_enable(
    run: Arc<HandoffRun>,
    pair_windows: Option<Arc<PairWindowManager>>,
    renewal_status: Option<RenewalStatusStore>,
    renewal_wake: Option<Arc<tokio::sync::Notify>>,
    issuer: String,
    request_fn: FreeCredentialFn,
    probe_fn: RelayAdmissionProbeFn,
    now_unix_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
    allow_from_lapsed_spl: bool,
) -> (FreeEnableReply, HandoffResult) {
    let Ok(committed) = run.prepare_committed_identity().await else {
        return (
            FreeEnableReply::Internal,
            outcome(Phase::Error, "local_error", None),
        );
    };
    if run.cancelled() {
        return (FreeEnableReply::Cancelled, interrupted());
    }

    let started_at = (now_unix_fn)();
    let effect = Arc::clone(&run);
    let generation = match run
        .blocking(move || {
            let root = effect.root();
            begin_pending_enable_at_root(
                &root,
                started_at,
                None,
                None,
                allow_from_lapsed_spl,
                || !effect.cancelled(),
            )
        })
        .await
    {
        Ok(Ok(generation)) => generation,
        Ok(Err(PendingEnableError::AlreadyEnabled)) => {
            return (
                FreeEnableReply::AlreadyEnabled,
                outcome(Phase::Error, "local_error", None),
            );
        }
        Ok(Err(PendingEnableError::Interrupted)) => {
            return (FreeEnableReply::Cancelled, interrupted());
        }
        _ => {
            return (
                FreeEnableReply::Internal,
                outcome(Phase::Error, "local_error", None),
            );
        }
    };
    let relay_base = relay_url(run.journal());
    let expected_instance_id = committed.instance_id().to_owned();
    let ca_fp = ca_spki_fingerprint(committed.ca());
    let expected_aud = expected_relay_audience(&relay_base);

    let req_relay = relay_base.clone();
    let req_now = (now_unix_fn)();
    let issued_result = run
        .blocking(move || (request_fn)(&committed, &req_relay, None, req_now))
        .await;
    if run.cancelled() {
        return (FreeEnableReply::Cancelled, interrupted());
    }

    let issued = match issued_result {
        Ok(Ok(issued)) => {
            let validation_now = (now_unix_fn)();
            match validate_free_credential(
                &issued.credential,
                &expected_instance_id,
                &ca_fp,
                &issuer,
                &expected_aud,
                Some(&issued.expires_at),
                validation_now,
            ) {
                Ok(claims) => solstone_core_spl::IssuedFreeCredential {
                    credential: issued.credential,
                    expires_at: issued.expires_at,
                    claims,
                },
                Err(_) => {
                    return persist_pending_after_transient(
                        &run,
                        generation,
                        "services_unreachable",
                        Some(validation_now.saturating_add(60)),
                        RenewalHealthStatus::Pending,
                        renewal_status.as_ref(),
                        renewal_wake.as_ref(),
                    )
                    .await;
                }
            }
        }
        Ok(Err(FreeCredentialError::AbusePaused)) => {
            let pause_until = (now_unix_fn)().saturating_add(6 * 3_600);
            let clear_run = Arc::clone(&run);
            let _ = run
                .blocking(move || clear_pending_enable_if_matches(&clear_run.root(), generation))
                .await;
            if let Some(store) = renewal_status.as_ref() {
                store.update(|s| {
                    s.status = RenewalHealthStatus::Paused;
                    s.relay_suspended = false;
                    s.last_error_code = Some("reach_paused".to_owned());
                    s.retry_after_unix = Some(pause_until);
                    s.pause_backoff_until_unix = Some(pause_until);
                });
            }
            return (
                FreeEnableReply::AbusePaused,
                outcome(Phase::Error, "reach_paused", None),
            );
        }
        Ok(Err(FreeCredentialError::Proof)) => {
            let clear_run = Arc::clone(&run);
            let _ = run
                .blocking(move || clear_pending_enable_if_matches(&clear_run.root(), generation))
                .await;
            return (
                FreeEnableReply::Internal,
                outcome(Phase::Error, "local_error", None),
            );
        }
        Ok(Err(FreeCredentialError::NewHomesPaused { retry_after_secs })) => {
            let retry_at = (now_unix_fn)().saturating_add(retry_after_secs as i64);
            return persist_pending_after_transient(
                &run,
                generation,
                "enrollments_paused",
                Some(retry_at),
                RenewalHealthStatus::EnrollmentsPaused,
                renewal_status.as_ref(),
                renewal_wake.as_ref(),
            )
            .await;
        }
        Ok(Err(FreeCredentialError::RateLimited { retry_after_secs })) => {
            let retry_at = (now_unix_fn)().saturating_add(retry_after_secs as i64);
            return persist_pending_after_transient(
                &run,
                generation,
                "rate_limited",
                Some(retry_at),
                RenewalHealthStatus::Pending,
                renewal_status.as_ref(),
                renewal_wake.as_ref(),
            )
            .await;
        }
        Ok(Err(FreeCredentialError::ServiceUnavailable { retry_after_secs })) => {
            let retry_at = (now_unix_fn)().saturating_add(retry_after_secs as i64);
            return persist_pending_after_transient(
                &run,
                generation,
                "services_unreachable",
                Some(retry_at),
                RenewalHealthStatus::Pending,
                renewal_status.as_ref(),
                renewal_wake.as_ref(),
            )
            .await;
        }
        Ok(Err(
            FreeCredentialError::Unreachable
            | FreeCredentialError::AssertionRejected
            | FreeCredentialError::MalformedRequest
            | FreeCredentialError::InvalidResponse(_),
        )) => {
            let retry_at = (now_unix_fn)().saturating_add(60);
            return persist_pending_after_transient(
                &run,
                generation,
                "services_unreachable",
                Some(retry_at),
                RenewalHealthStatus::Pending,
                renewal_status.as_ref(),
                renewal_wake.as_ref(),
            )
            .await;
        }
        Err(_) => {
            return (
                FreeEnableReply::Internal,
                outcome(Phase::Error, "local_error", None),
            );
        }
    };

    let probe_relay = relay_base.clone();
    let probe_cred = issued.credential.clone();
    let probe_outcome = run
        .blocking(move || (probe_fn)(&probe_relay, &probe_cred))
        .await;
    if run.cancelled() {
        return (FreeEnableReply::Cancelled, interrupted());
    }

    match probe_outcome {
        Ok(RelayAdmissionProbeResult::Admitted) => {
            let commit_run = Arc::clone(&run);
            let commit_cred = issued.credential.clone();
            let windows = pair_windows.clone();
            let committed_outcome = run
                .blocking(move || {
                    let result = commit_free_enable_at_root(
                        &commit_run.root(),
                        Some(generation),
                        &commit_cred,
                        || !commit_run.cancelled(),
                    );
                    if matches!(
                        result,
                        Ok(CommitFreeEnableOutcome::Committed(ref publication))
                            if publication.confirmed()
                    ) {
                        if let Some(windows) = windows {
                            windows.relay_access().bump_epoch();
                            windows.relay_admissions().bump_service_epoch();
                        } else {
                            crate::relay_admission::admission_registry_for(commit_run.journal())
                                .bump_service_epoch();
                        }
                    }
                    result
                })
                .await;
            match committed_outcome {
                Ok(Ok(CommitFreeEnableOutcome::Committed(publication)))
                    if publication.confirmed() =>
                {
                    if let Some(store) = renewal_status.as_ref() {
                        store.clear_on_enable(Some(issued.claims.exp));
                    }
                    if let Some(wake) = renewal_wake.as_ref() {
                        wake.notify_one();
                    }
                    (
                        FreeEnableReply::Enabled,
                        outcome(Phase::Enabled, "approved", None),
                    )
                }
                Ok(Ok(CommitFreeEnableOutcome::Cancelled)) => (
                    FreeEnableReply::Cancelled,
                    outcome(Phase::Revoked, "revoked", None),
                ),
                _ if run.cancelled() => (FreeEnableReply::Cancelled, interrupted()),
                _ => (
                    FreeEnableReply::Internal,
                    outcome(Phase::Error, "local_error", None),
                ),
            }
        }
        Ok(RelayAdmissionProbeResult::Suspended) => {
            let pause_until = (now_unix_fn)().saturating_add(6 * 3_600);
            let clear_run = Arc::clone(&run);
            let _ = run
                .blocking(move || clear_pending_enable_if_matches(&clear_run.root(), generation))
                .await;
            if let Some(store) = renewal_status.as_ref() {
                store.update(|s| {
                    s.status = RenewalHealthStatus::Paused;
                    s.relay_suspended = true;
                    s.last_error_code = Some("relay_suspended".to_owned());
                    s.retry_after_unix = Some(pause_until);
                    s.pause_backoff_until_unix = Some(pause_until);
                });
            }
            (
                FreeEnableReply::Suspended,
                outcome(Phase::Error, "relay_suspended", None),
            )
        }
        Ok(
            RelayAdmissionProbeResult::Transient { .. } | RelayAdmissionProbeResult::Unreachable,
        ) => {
            let retry_at = (now_unix_fn)().saturating_add(60);
            persist_pending_after_transient(
                &run,
                generation,
                "relay_unreachable",
                Some(retry_at),
                RenewalHealthStatus::Pending,
                renewal_status.as_ref(),
                renewal_wake.as_ref(),
            )
            .await
        }
        Err(_) => (
            FreeEnableReply::Internal,
            outcome(Phase::Error, "local_error", None),
        ),
    }
}

async fn persist_pending_after_transient(
    run: &Arc<HandoffRun>,
    generation: u64,
    reason_code: &'static str,
    retry_after_unix: Option<i64>,
    health_status: RenewalHealthStatus,
    renewal_status: Option<&RenewalStatusStore>,
    renewal_wake: Option<&Arc<tokio::sync::Notify>>,
) -> (FreeEnableReply, HandoffResult) {
    let update_run = Arc::clone(run);
    let updated = run
        .blocking(move || {
            update_pending_enable_at_root(
                &update_run.root(),
                generation,
                Some(reason_code),
                retry_after_unix,
            )
        })
        .await;
    match updated {
        Ok(Ok(true)) => {
            if let Some(store) = renewal_status {
                store.update(|s| {
                    s.status = health_status;
                    s.last_error_code = Some(reason_code.to_owned());
                    s.retry_after_unix = retry_after_unix;
                });
            }
            if let Some(wake) = renewal_wake {
                wake.notify_one();
            }
            (
                FreeEnableReply::Pending {
                    reason_code,
                    retry_after_unix,
                },
                HandoffResult {
                    phase: Phase::Pending,
                    guidance: None,
                    retryable: true,
                    subscribe_url: None,
                },
            )
        }
        Ok(Ok(false)) => (
            FreeEnableReply::Cancelled,
            outcome(Phase::Revoked, "revoked", None),
        ),
        _ if run.cancelled() => (FreeEnableReply::Cancelled, interrupted()),
        _ => (
            FreeEnableReply::Internal,
            outcome(Phase::Error, "local_error", None),
        ),
    }
}

fn paused_refusal(reason_code: &'static str, error: &'static str) -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({
            "reason_code": reason_code,
            "reason": reason_code,
            "retryable": false,
            "error": error,
            "detail": "",
        })),
    )
        .into_response()
}

#[allow(clippy::too_many_arguments)]
async fn private_link_cancel(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    override_operations: Option<Extension<NetworkOperationsOverride>>,
    health_cache: Option<Extension<RelayHealthCacheStore>>,
    renewal_status: Option<Extension<RenewalStatusStore>>,
    renewal_wake: Option<Extension<RenewalWake>>,
    free_override: Option<Extension<FreePrivateNetworkOverride>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    let free_mode = resolve_free_private_network(free_override.map(|Extension(value)| value));
    operations.cancel(SERVICE, outcome(Phase::Revoked, "revoked", None));
    match cancel_pending_enable(&journal.0) {
        Ok(result) => {
            if let Some(Extension(store)) = renewal_status.as_ref() {
                store.clear_on_cancel();
            }
            if let Some(Extension(wake)) = renewal_wake.as_ref() {
                wake.0.notify_one();
            }
            let cache_snap = health_cache.as_ref().and_then(|Extension(cache)| {
                cache
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clone()
            });
            let renewal_snap = renewal_status
                .as_ref()
                .map(|Extension(store)| store.snapshot());
            let now = Timestamp::now();
            let mut status = serde_json::to_value(private_link_body_with_context(
                &journal.0,
                Some(window_catalog::localize_handoff(
                    operations.operation_raw(SERVICE),
                    locale,
                    solstone_core_journal_config::read_configured_language(&journal.0),
                )),
                free_mode,
                cache_snap.as_ref(),
                renewal_snap.as_ref(),
                now.as_second(),
                now.as_millisecond(),
            ))
            .expect("status serializes");
            status
                .as_object_mut()
                .expect("status object")
                .remove("success");
            Json(json!({
                "success": true,
                "service": SERVICE,
                "cancelled": result.cancelled,
                "status": status,
            }))
            .into_response()
        }
        Err(CancelPendingError::AlreadyEnabled) => refusal(
            "invalid_operation_for_state",
            &copy(locale, "SPL_PRIVATE_LINK_ALREADY_ENABLED_DETAIL"),
            StatusCode::BAD_REQUEST,
        ),
        Err(error) => {
            log::warn!("private-link cancel failed: {error}");
            refusal(
                "service_operation_failed",
                "",
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn private_link_disable(
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    pair_windows: Option<Extension<Arc<PairWindowManager>>>,
    override_operations: Option<Extension<NetworkOperationsOverride>>,
    forced_failure: Option<Extension<SplDisableFailureOverride>>,
    (health_cache, renewal_status, renewal_wake, free_override): DisableFreeExts,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    let free_mode = resolve_free_private_network(free_override.map(|Extension(value)| value));
    if forced_failure.is_some() {
        return refusal(
            "service_operation_failed",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }
    operations.cancel(SERVICE, outcome(Phase::Revoked, "revoked", None));
    match disable_spl(&journal.0) {
        Ok(result) => {
            if let Some(Extension(store)) = renewal_status.as_ref() {
                store.clear_on_disable();
            }
            if let Some(Extension(wake)) = renewal_wake.as_ref() {
                wake.0.notify_one();
            }
            if let Some(Extension(pair_windows)) = pair_windows.as_ref() {
                pair_windows.relay_access().bump_epoch();
                pair_windows.relay_admissions().bump_service_epoch();
                if pair_windows
                    .retire_all(&journal.0, unix_seconds())
                    .await
                    .is_err()
                {
                    return refusal(
                        "service_operation_failed",
                        "",
                        StatusCode::INTERNAL_SERVER_ERROR,
                    );
                }
            } else {
                crate::relay_admission::admission_registry_for(&journal.0).bump_service_epoch();
            }
            let cache_snap = health_cache.as_ref().and_then(|Extension(cache)| {
                cache
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clone()
            });
            let renewal_snap = renewal_status
                .as_ref()
                .map(|Extension(store)| store.snapshot());
            let now = Timestamp::now();
            let mut status = serde_json::to_value(private_link_body_with_context(
                &journal.0,
                Some(window_catalog::localize_handoff(
                    operations.operation_raw(SERVICE),
                    locale,
                    solstone_core_journal_config::read_configured_language(&journal.0),
                )),
                free_mode,
                cache_snap.as_ref(),
                renewal_snap.as_ref(),
                now.as_second(),
                now.as_millisecond(),
            ))
            .expect("status serializes");
            status
                .as_object_mut()
                .expect("status object")
                .remove("success");
            Json(json!({"success":true,"service":SERVICE,"result":{"was_enabled":result.was_enabled},"status":status})).into_response()
        }
        Err(error) => {
            log::warn!("private-link disable failed: {error}");
            refusal(
                "service_operation_failed",
                "",
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        }
    }
}

fn busy_refusal(locale: &str) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({
            "reason_code": "service_busy",
            "reason": "service_busy",
            "error": window_catalog::text(locale, "journal.window.network.offered.busy"),
            "detail": window_catalog::text(locale, "journal.window.network.operation.busy"),
        })),
    )
        .into_response()
}

async fn run_handoff(
    run: Arc<HandoffRun>,
    operations: Arc<OperationRegistry>,
    runtime: SplRuntime,
    nonce: String,
    pair_windows: Option<Arc<PairWindowManager>>,
    enrollment_identity: (ServiceIdentity, String),
) -> HandoffResult {
    let handle = run.operation();
    if !operations.mark_waiting(SERVICE, handle) {
        return interrupted();
    }
    let mut deadline = Instant::now() + Duration::from_secs(900);
    let mut subscribing = false;
    loop {
        if run.cancelled() {
            return interrupted();
        }
        let poll = runtime.poll.clone();
        let base = runtime.portal_base_url.clone();
        let nonce = nonce.clone();
        let polled = run.blocking(move || poll.poll(&base, &nonce)).await;
        if run.cancelled() {
            return interrupted();
        }
        match polled {
            Ok(SplPollOutcome::Continue) if Instant::now() < deadline => {
                if !run.sleep(Duration::from_secs(1)).await {
                    return interrupted();
                }
            }
            Ok(SplPollOutcome::Continue) => return outcome(Phase::Error, "expired", None),
            Ok(SplPollOutcome::Failed { token, detail }) => {
                return outcome_for_token(&token, detail);
            }
            Ok(SplPollOutcome::Success(payload)) => match classify_payload(&payload) {
                Ok(("pending", _)) if Instant::now() < deadline => {
                    if !run.sleep(Duration::from_secs(1)).await {
                        return interrupted();
                    }
                }
                Ok(("revoked", _)) => return outcome(Phase::Revoked, "revoked", None),
                Ok(("needs_subscription", Some(url))) => {
                    if !subscribing {
                        deadline = Instant::now() + SUBSCRIBE_WAIT;
                        subscribing = true;
                    }
                    if Instant::now() >= deadline {
                        return outcome(Phase::Error, "expired", None);
                    }
                    if !operations.note_subscribing(SERVICE, handle, url) {
                        return interrupted();
                    }
                    if !run.sleep(runtime.subscribe_poll).await {
                        return interrupted();
                    }
                }
                Ok(("approved", _)) => {
                    let enroll = runtime.enrollment.clone();
                    let effect = Arc::clone(&run);
                    let windows = pair_windows.clone();
                    let result = run
                        .blocking(move || {
                            let result = enable_spl_at_root_with(
                                &effect.root(),
                                &enrollment_identity.0,
                                &enrollment_identity.1,
                                |identity, ca| enroll.enroll(effect.journal(), identity, ca),
                                || !effect.cancelled(),
                            );
                            if result
                                .as_ref()
                                .is_ok_and(|publication| publication.confirmed())
                            {
                                if let Some(windows) = windows {
                                    windows.relay_access().bump_epoch();
                                    windows.relay_admissions().bump_service_epoch();
                                } else {
                                    crate::relay_admission::admission_registry_for(
                                        effect.journal(),
                                    )
                                    .bump_service_epoch();
                                }
                            }
                            result
                        })
                        .await;
                    return match result {
                        Ok(Ok(publication)) if publication.confirmed() => {
                            outcome(Phase::Enabled, "approved", None)
                        }
                        _ if run.cancelled() => interrupted(),
                        Ok(Err(solstone_core_spl::EnableSplError::Enroll(error))) => {
                            outcome_from_enroll(error)
                        }
                        Ok(Ok(publication)) => {
                            log::warn!(
                                "private-link enable publication was not confirmed: {publication:?}"
                            );
                            outcome(Phase::Error, "local_error", None)
                        }
                        Ok(Err(error)) => {
                            log::warn!("private-link enable publication failed: {error:?}");
                            outcome(Phase::Error, "local_error", None)
                        }
                        Err(_) => outcome(Phase::Error, "local_error", None),
                    };
                }
                _ => return outcome(Phase::Error, "malformed", None),
            },
            Err(_) => return outcome(Phase::Error, "local_error", None),
        }
    }
}

fn classify_payload(payload: &Map<String, Value>) -> Result<(&str, Option<String>), ()> {
    if payload.get("service").and_then(Value::as_str) != Some(SERVICE) {
        return Err(());
    }
    let state = payload.get("state").and_then(Value::as_str).ok_or(())?;
    match state {
        "approved"
            if payload.len() == 3
                && payload
                    .get("approved_at")
                    .is_some_and(|value| value.is_string() || value.is_number()) =>
        {
            Ok((state, None))
        }
        "pending" | "revoked" if payload.len() == 2 => Ok((state, None)),
        "needs_subscription" if payload.len() == 3 => payload
            .get("subscribe_url")
            .and_then(Value::as_str)
            .filter(|url| url.starts_with("https://"))
            .map(|url| (state, Some(url.to_owned())))
            .ok_or(()),
        _ => Err(()),
    }
}
fn outcome_for_token(token: &str, _detail: Option<String>) -> HandoffResult {
    let code = match token {
        "consent_link_expired" | "consent_timeout" => "expired",
        "portal_unreachable" | "tls_verification_failed" | "relay_unreachable" => "network_error",
        _ => "malformed",
    };
    outcome(Phase::Error, code, None)
}
fn outcome_from_enroll(error: EnrollError) -> HandoffResult {
    match error {
        EnrollError::Rejected {
            status: 409,
            reason: Some(reason),
        } if reason == "ca_pubkey already registered to another instance" => {
            outcome(Phase::Error, "relay_identity_conflict", None)
        }
        EnrollError::Rejected {
            status: 409,
            reason: Some(reason),
        } if reason == "ca_pubkey mismatch — rotation not supported in v1" => {
            outcome(Phase::Error, "relay_rotation_unsupported", None)
        }
        EnrollError::Rejected { status: 503, .. } => {
            outcome(Phase::Error, "relay_unavailable", None)
        }
        EnrollError::Rejected { status, .. } => {
            outcome_with_status(Phase::Error, "relay_rejected", None, Some(status))
        }
        EnrollError::Unreachable(_) => outcome(Phase::Error, "network_error", None),
        EnrollError::Response(_) | EnrollError::Proof(_) => {
            outcome(Phase::Error, "local_error", None)
        }
    }
}
fn outcome(phase: Phase, code: &str, subscribe_url: Option<String>) -> HandoffResult {
    outcome_with_status(phase, code, subscribe_url, None)
}
fn outcome_with_status(
    phase: Phase,
    code: &str,
    subscribe_url: Option<String>,
    relay_status: Option<u16>,
) -> HandoffResult {
    HandoffResult {
        phase,
        guidance: window_catalog::handoff_guidance("SPL_OUTCOME_GUIDANCE", code, relay_status),
        retryable: matches!(
            code,
            "expired" | "network_error" | "local_error" | "relay_unavailable" | "relay_rejected"
        ),
        subscribe_url,
    }
}
fn copy(locale: &str, name: &str) -> String {
    let copy = assets::copy_tables(locale);
    let source = if name.starts_with("HOME_ADDRESS") {
        copy.home_address
    } else {
        copy.outcomes
    };
    serde_json::from_str::<Value>(source)
        .ok()
        .and_then(|value| value.get(name).and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default()
}
fn validate_home_address(value: &str, expected_port: u16, locale: &str) -> Result<String, String> {
    let invalid_copy = || {
        window_catalog::strings(
            locale,
            "journal.window.network.address.home.invalid.port",
            [("port", &expected_port.to_string())],
        )
    };
    let cleaned = value.trim();
    if cleaned.is_empty() || cleaned.contains("://") || cleaned.contains('/') {
        return Err(invalid_copy());
    }
    let Some((host, port)) = cleaned.rsplit_once(':') else {
        return Err(if looks_hostname(cleaned) {
            copy(locale, "HOME_ADDRESS_HOSTNAME_UNSUPPORTED")
        } else {
            invalid_copy()
        });
    };
    if host.is_empty() || port.is_empty() {
        return Err(if looks_hostname(cleaned) {
            copy(locale, "HOME_ADDRESS_HOSTNAME_UNSUPPORTED")
        } else {
            invalid_copy()
        });
    }
    let ipv4 = host.parse::<Ipv4Addr>().map_err(|_| {
        if looks_hostname(host) {
            copy(locale, "HOME_ADDRESS_HOSTNAME_UNSUPPORTED")
        } else {
            invalid_copy()
        }
    })?;
    let port = port.parse::<u16>().map_err(|_| invalid_copy())?;
    if port != expected_port || !is_usable_ipv4(ipv4) || !is_allowed_direct_ipv4(ipv4) {
        return Err(invalid_copy());
    }
    Ok(format!("{ipv4}:{port}"))
}
fn looks_hostname(value: &str) -> bool {
    value.contains('.')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
        && value.bytes().any(|byte| byte.is_ascii_alphabetic())
}
fn object_at<'a>(parent: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    if !parent.get(key).is_some_and(Value::is_object) {
        parent.insert(key.to_owned(), Value::Object(Map::new()));
    }
    parent
        .get_mut(key)
        .and_then(Value::as_object_mut)
        .expect("object inserted")
}

// ── forget a never-delivered device ──────────────────────────────────────────
//
// A guarded removal for the pairing debris that collects in Network's
// never-delivered group. It is deliberately narrower than the general
// `DELETE /api/clients/{cid}` unpair: it refuses any device that has ever
// delivered material, and it refuses the computer this journal runs on, so the
// quick action on a collapsed row can never be the one that costs something.
// `link/authorized_clients.json` is owned by `solstone-core-sol-link`
// (CLAUDE.md § L2); this route calls that owner's `AuthorizationLedger` and
// writes no journal state itself.

/// The host label this journal runs under, resolved once at router build.
/// Tests substitute one rather than mutating process environment.
#[derive(Clone)]
pub struct HostLabelOverride(pub String);

#[derive(Clone)]
pub(crate) struct HostLabel(pub(crate) String);

pub(crate) fn local_host_label() -> String {
    std::env::var("HOSTNAME")
        .ok()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .filter(|value| !value.trim().is_empty())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .unwrap_or_default()
}

/// The comparable form of a device or host name: the first dot-separated label,
/// trimmed and lowercased. A paired client's label is built from the pairing
/// machine's `HOSTNAME`/`COMPUTERNAME`, so this is the only signal that ties a
/// ledger row back to the computer serving the journal.
fn host_key(value: &str) -> String {
    value
        .trim()
        .split('.')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

fn is_this_host(entry: &ClientEntry, host_label: &str) -> bool {
    let host = host_key(host_label);
    if host.is_empty() {
        return false;
    }
    [entry.client_label.as_str(), entry.device_label.as_str()]
        .iter()
        .any(|label| !label.trim().is_empty() && host_key(label) == host)
}

fn has_ever_delivered(activity: Option<&ClientActivity>) -> bool {
    let Some(activity) = activity else {
        return false;
    };
    if activity.last_accepted_ingest_at.is_some() || activity.last_accepted_segment.is_some() {
        return true;
    }
    activity.sources.values().any(|record| match record {
        SourceRecord::Valid(source) => {
            source.last_accepted_ingest_at.is_some() || source.last_accepted_segment.is_some()
        }
        // A source record we could not parse may be hiding a delivery, so it
        // counts as one. Refusing to forget is the safe direction.
        SourceRecord::Malformed(_) => true,
    })
}

fn ledger_refusal(read: &AuthorizedClientsRead, locale: &str) -> Option<Response> {
    let (reason_code, detail) = match read {
        AuthorizedClientsRead::Unreadable => (
            "authorization_ledger_unreadable",
            "journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not",
        ),
        AuthorizedClientsRead::Malformed => (
            "authorization_ledger_malformed",
            "journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid",
        ),
        AuthorizedClientsRead::DuplicateCid => (
            "authorization_ledger_duplicate_cid",
            "journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a",
        ),
        _ => return None,
    };
    log::warn!("network forget could not read the authorization ledger: {reason_code}");
    Some(refusal(
        reason_code,
        &crate::window_catalog::text(locale, detail),
        StatusCode::SERVICE_UNAVAILABLE,
    ))
}

async fn forget_device(
    context: Option<Extension<crate::door::RemovalContext>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
    Extension(host_label): Extension<HostLabel>,
    host_override: Option<Extension<HostLabelOverride>>,
    Path(fingerprint): Path<String>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = crate::window_catalog::response_locale(locale);
    let fingerprint = fingerprint.trim().to_owned();
    if fingerprint.is_empty() {
        return refusal(
            "missing_required_field",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.missing.required.field.that.device.couldn.t.be",
            ),
            StatusCode::BAD_REQUEST,
        );
    }
    let host_label = host_override
        .map(|Extension(value)| value.0)
        .unwrap_or(host_label.0);

    let read = read_authorized_clients(&journal.0.join("link/authorized_clients.json"));
    if let Some(response) = ledger_refusal(&read, locale) {
        return response;
    }
    let entries = match read {
        AuthorizedClientsRead::Present(entries) => entries,
        _ => Vec::new(),
    };
    let Some(entry) = entries
        .iter()
        .find(|entry| entry.fingerprint == fingerprint)
        .cloned()
    else {
        return match crate::door::RemovalContext::remove(
            context,
            &journal.0,
            &fingerprint,
            true,
            locale,
            |_,fingerprint,locale,rows| {
                if rows.iter().any(|e| e.fingerprint == fingerprint) {
                    return Some(refusal("paired_device_not_found",&crate::window_catalog::text(locale,"journal.window.network.error.paired.device.not.found.paired.device.not.found"),StatusCode::NOT_FOUND));
                }
                None
            },
        )
        .await
        {
            Ok(_) => refusal(
                "paired_device_not_found",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.paired.device.not.found.paired.device.not.found",
                ),
                StatusCode::NOT_FOUND,
            ),
            Err(response) => response,
        };
    };

    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let guarded = context.as_ref().is_none_or(|ctx| ctx.0.guarded());
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    let guarded = false;
    if let Err(response) = can_forget(&journal.0, &entry, &host_label, locale, guarded) {
        return response;
    }
    let stored_descs =
        solstone_core_sol_link::client_description_store::read_descriptions(&journal.0)
            .unwrap_or_default();
    let display_label = solstone_core_sol_link::client_description::current_display_label(
        &entry,
        stored_descs.get(&fingerprint),
    );

    match crate::door::RemovalContext::remove(
        context,
        &journal.0,
        &fingerprint,
        true,
        locale,
        move |journal, fingerprint, locale, rows| {
            rows.iter()
                .find(|e| e.fingerprint == fingerprint)
                .and_then(|row| can_forget(journal, row, &host_label, locale, true).err())
        },
    )
    .await
    {
        Ok(true) => {
            crate::security_advisory::refresh_paired_devices_async(journal.0.clone()).await;
            Json(json!({"forgotten": {
                "fingerprint": entry.fingerprint,
                "display_label": display_label,
            }}))
            .into_response()
        }
        Ok(_) => refusal(
            "paired_device_not_found",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.paired.device.not.found.paired.device.not.found",
            ),
            StatusCode::NOT_FOUND,
        ),
        Err(response) => response,
    }
}
/// Shared forget-eligibility refusal reason so `GET /app/network/api/clients`
/// (`can_forget`) and `POST /app/network/api/devices/{fingerprint}/forget`
/// evaluate the exact same host, activity, and symlink rules once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ForgetRefusal {
    IsThisHost,
    ActivityUnavailable,
    HasDelivered,
}

pub(crate) fn load_forget_activity(root: &std::path::Path, guarded: bool) -> DeviceActivityRead {
    let path = root.join("link/devices.json");
    if guarded {
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => match read_device_activity(&path) {
                DeviceActivityRead::Missing => DeviceActivityRead::Unreadable,
                found => found,
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                DeviceActivityRead::Missing
            }
            _ => DeviceActivityRead::Unreadable,
        }
    } else {
        read_device_activity(&path)
    }
}

pub(crate) fn check_forget_with_activity(
    entry: &ClientEntry,
    host_label: &str,
    evidence: &DeviceActivityRead,
) -> Result<(), ForgetRefusal> {
    if is_this_host(entry, host_label) {
        return Err(ForgetRefusal::IsThisHost);
    }
    let activity = match evidence {
        DeviceActivityRead::Present(activity) => Some(activity),
        DeviceActivityRead::Missing => None,
        DeviceActivityRead::Unreadable | DeviceActivityRead::Malformed => {
            return Err(ForgetRefusal::ActivityUnavailable);
        }
    };
    if has_ever_delivered(activity.and_then(|map| map.get(&entry.fingerprint))) {
        return Err(ForgetRefusal::HasDelivered);
    }
    Ok(())
}

#[allow(clippy::result_large_err)]
fn can_forget(
    root: &std::path::Path,
    entry: &ClientEntry,
    host_label: &str,
    locale: &str,
    guarded: bool,
) -> Result<(), Response> {
    let evidence = load_forget_activity(root, guarded);
    match check_forget_with_activity(entry, host_label, &evidence) {
        Ok(()) => Ok(()),
        Err(ForgetRefusal::IsThisHost) => Err(refusal(
            "device_is_this_host",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.device.is.this.host.this.is.the.computer.your",
            ),
            StatusCode::CONFLICT,
        )),
        Err(ForgetRefusal::ActivityUnavailable) => {
            // An unreadable activity file cannot rule delivery out, and this route
            // exists only for devices that have delivered nothing.
            log::warn!("network forget could not read device activity metadata");
            Err(refusal(
                "device_activity_unavailable",
                &crate::window_catalog::text(
                    locale,
                    "journal.window.network.error.device.activity.unavailable.the.delivery.record.for.this",
                ),
                StatusCode::SERVICE_UNAVAILABLE,
            ))
        }
        Err(ForgetRefusal::HasDelivered) => Err(refusal(
            "device_has_delivered",
            &crate::window_catalog::text(
                locale,
                "journal.window.network.error.device.has.delivered.this.device.has.added.material",
            ),
            StatusCode::CONFLICT,
        )),
    }
}

#[cfg(test)]
mod host_key_tests {
    use super::host_key;

    #[test]
    fn host_key_compares_the_first_dot_label_case_insensitively() {
        assert_eq!(host_key(" SOL-WinBuild.local "), "sol-winbuild");
        assert_eq!(host_key("suze"), "suze");
        assert_eq!(host_key(""), "");
        assert_eq!(host_key("."), "");
    }
}

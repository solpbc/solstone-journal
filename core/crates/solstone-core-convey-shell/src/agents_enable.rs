// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native solstone.me consent handoff and enable write routes.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_journal_config::{McpEndpointCapability, mcp_endpoint_capability};
use solstone_core_journal_config_write::{
    JournalConfigMutation, mutate_journal_config_at_root_checked,
};
use solstone_core_thinking::confidential::{HandoffResult, OperationRegistry, Phase};

use crate::assets;
use crate::service_handoffs::{HandoffRun, ServiceHandoffs, interrupted};
use crate::window_catalog::{self, response_locale};

pub const SERVICE: &str = "sme";

pub(crate) fn cancel_pending(operations: &OperationRegistry) {
    operations.cancel(SERVICE, outcome(Phase::Revoked, "revoked", None));
}
pub(crate) const DEFAULT_PORTAL_URL: &str = "https://services.solstone.app";

#[derive(Clone, Debug)]
pub enum SmePollOutcome {
    Continue,
    Failed {
        token: String,
        detail: Option<String>,
    },
    Success(Map<String, Value>),
}

pub trait SmePoll: Send + Sync {
    fn poll(&self, base_url: &str, nonce: &str) -> SmePollOutcome;
}

#[derive(Clone)]
pub struct SmeRuntimeOverride {
    pub portal_base_url: String,
    pub poll: Arc<dyn SmePoll>,
}

#[derive(Clone)]
pub struct SmeOperationsOverride(pub Arc<OperationRegistry>);

#[derive(Clone)]
struct SmeRuntime {
    agents: bool,
    portal_base_url: String,
    poll: Arc<dyn SmePoll>,
}

struct PortalPoll;

fn handoff_url(base_url: &str, nonce: &str) -> String {
    format!("{base_url}/handoff/solstone-me?nonce={nonce}")
}

impl SmePoll for PortalPoll {
    fn poll(&self, base_url: &str, nonce: &str) -> SmePollOutcome {
        let agent = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(35)))
            .timeout_recv_response(Some(Duration::from_secs(35)))
            .timeout_recv_body(Some(Duration::from_secs(35)))
            .timeout_global(Some(Duration::from_secs(35)))
            .build()
            .new_agent();
        let response = match agent
            .get(&handoff_url(base_url, nonce))
            .header("Connection", "close")
            .call()
        {
            Ok(value) => value,
            Err(ureq::Error::Timeout(_)) => return SmePollOutcome::Continue,
            Err(error) => {
                return SmePollOutcome::Failed {
                    token: "portal_unreachable".to_owned(),
                    detail: Some(error.to_string()),
                };
            }
        };
        match response.status().as_u16() {
            204 => SmePollOutcome::Continue,
            400 => SmePollOutcome::Failed {
                token: "nonce_invalid".to_owned(),
                detail: None,
            },
            410 => SmePollOutcome::Failed {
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
                Some(value) => SmePollOutcome::Success(value),
                None => SmePollOutcome::Failed {
                    token: "unexpected_payload".to_owned(),
                    detail: None,
                },
            },
            _ => SmePollOutcome::Failed {
                token: "unexpected_payload".to_owned(),
                detail: None,
            },
        }
    }
}

pub fn router(prefix: &str, operations: Arc<OperationRegistry>) -> axum::Router {
    let runtime = SmeRuntime {
        agents: prefix == "/app/agents",
        portal_base_url: std::env::var("SERVICES_PORTAL_URL")
            .unwrap_or_else(|_| DEFAULT_PORTAL_URL.to_owned())
            .trim_end_matches('/')
            .to_owned(),
        poll: Arc::new(PortalPoll),
    };
    let routes = axum::Router::new()
        .route(
            &format!("{prefix}/api/enable"),
            axum::routing::post(agents_enable).get(agents_operation),
        )
        .layer(Extension(operations))
        .layer(Extension(runtime));
    #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
    let routes = routes.route_layer(axum::middleware::from_fn(crate::atmosphere::host_only));
    routes
}

async fn agents_operation(
    admitted_root: Option<Extension<Arc<solstone_core_journal_io::JournalRoot>>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    override_operations: Option<Extension<SmeOperationsOverride>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    let portal_language = admitted_root
        .and_then(|Extension(root)| ServiceHandoffs::new(root, None).configured_language());
    Json(json!({
        "service": SERVICE,
        "operation": window_catalog::localize_handoff(
            operations.operation_raw(SERVICE),
            response_locale(locale),
            portal_language,
        )
    }))
    .into_response()
}

async fn agents_enable(
    Extension(admitted_root): Extension<Arc<solstone_core_journal_io::JournalRoot>>,
    handoffs: Option<Extension<Arc<ServiceHandoffs>>>,
    Extension(operations): Extension<Arc<OperationRegistry>>,
    Extension(runtime): Extension<SmeRuntime>,
    override_operations: Option<Extension<SmeOperationsOverride>>,
    override_runtime: Option<Extension<SmeRuntimeOverride>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    let handoffs =
        ServiceHandoffs::for_request(handoffs.map(|Extension(owner)| owner), admitted_root);
    let operations = override_operations
        .map(|Extension(value)| value.0)
        .unwrap_or(operations);
    let config = match handoffs.config() {
        Ok(c) => c,
        Err(_) => {
            return refusal(
                "service_operation_failed",
                &copy(locale, "SME_CONSENT_LINK_PREPARE_FAILED_DETAIL"),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let agents = runtime.agents;
    if agents
        && matches!(
            mcp_endpoint_capability(&config),
            Ok(McpEndpointCapability::Enabled)
        )
    {
        return refusal(
            "invalid_operation_for_state",
            &copy(locale, "SME_ALREADY_ENABLED_DETAIL"),
            StatusCode::BAD_REQUEST,
        );
    }
    let runtime = override_runtime
        .map(|Extension(value)| SmeRuntime {
            agents,
            portal_base_url: value.portal_base_url.trim_end_matches('/').to_owned(),
            poll: value.poll,
        })
        .unwrap_or(runtime);
    let (ready, result) = tokio::sync::oneshot::channel();
    let polling_operations = Arc::clone(&operations);
    let reply_operations = Arc::clone(&operations);
    let start = handoffs
        .start(SERVICE, "sme_enable", operations, move |run| async move {
            #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
            if agents
                && config
                    .config
                    .as_ref()
                    .is_some_and(|c| c.get("solstone_me").is_some_and(|v| v["approved"] == true))
            {
                // An earlier Atmosphere approval is a hint. The service must
                // still recognize this journal before reusing the consent.
                let effect = Arc::clone(&run);
                if run
                    .blocking(move || {
                        solstone_core_journal_cli::Atmosphere::bound(effect.journal())
                    })
                    .await
                    == Ok(true)
                {
                    let effect = Arc::clone(&run);
                    let result = run.blocking(move || enable_sme(&effect, true)).await;
                    if matches!(result, Ok(Ok(()))) {
                        let _ = ready.send(json!({"phase":"enabled"}));
                        return outcome(Phase::Enabled, "approved", None);
                    }
                    return outcome(Phase::Error, "local_error", None);
                }
            }
            let Ok(prepared) = run
                .prepare_consent(runtime.portal_base_url.clone(), "solstone-me")
                .await
            else {
                return outcome(Phase::Error, "local_error", None);
            };
            let Some(operation) = run.publish_portal(prepared.portal_url) else {
                return interrupted();
            };
            let _ = ready.send(operation);
            run_handoff(run, polling_operations, runtime, prepared.nonce, agents).await
        })
        .await;
    let handle = match start {
        Err(crate::service_handoffs::StartRefused::Busy) => return busy_refusal(locale),
        Err(crate::service_handoffs::StartRefused::Stopped) => {
            return refusal(
                "service_operation_failed",
                &copy(locale, "SME_CONSENT_LINK_PREPARE_FAILED_DETAIL"),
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
            &copy(locale, "SME_CONSENT_LINK_PREPARE_FAILED_DETAIL"),
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    }
}

fn busy_refusal(locale: &str) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({
            "reason_code": "service_busy",
            "reason": "service_busy",
            "error": window_catalog::text(locale, "journal.window.agents.offered.busy"),
            "detail": window_catalog::text(locale, "journal.window.agents.operation.busy"),
        })),
    )
        .into_response()
}

fn refusal(code: &'static str, detail: &str, status: StatusCode) -> Response {
    (
        status,
        Json(json!({
            "reason_code": code,
            "reason": code,
            "error": detail,
            "detail": detail,
        })),
    )
        .into_response()
}

async fn run_handoff(
    run: Arc<HandoffRun>,
    operations: Arc<OperationRegistry>,
    runtime: SmeRuntime,
    nonce: String,
    agents: bool,
) -> HandoffResult {
    let handle = run.operation();
    if !operations.mark_waiting(SERVICE, handle) {
        return interrupted();
    }
    let deadline = Instant::now() + Duration::from_secs(900);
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
            Ok(SmePollOutcome::Continue) if Instant::now() < deadline => {
                if !run.sleep(Duration::from_secs(1)).await {
                    return interrupted();
                }
            }
            Ok(SmePollOutcome::Continue) => return outcome(Phase::Error, "expired", None),
            Ok(SmePollOutcome::Failed { token, detail }) => {
                return outcome_for_token(&token, detail);
            }
            Ok(SmePollOutcome::Success(payload)) => match classify_payload(&payload) {
                Ok(("pending", _)) if Instant::now() < deadline => {
                    if !run.sleep(Duration::from_secs(1)).await {
                        return interrupted();
                    }
                }
                Ok(("revoked", _)) => return outcome(Phase::Revoked, "revoked", None),
                // Existing consent may wait on a subscription. The service
                // stays on its no-write refusal until that access is active.
                Ok(("needs_subscription", url)) | Ok(("approved", url)) => {
                    let effect = Arc::clone(&run);
                    return match run.blocking(move || enable_sme(&effect, agents)).await {
                        Ok(Ok(())) => outcome(Phase::Enabled, "approved", url),
                        _ => outcome(Phase::Error, "local_error", None),
                    };
                }
                _ => return outcome(Phase::Error, "malformed", None),
            },
            Err(_) => return outcome(Phase::Error, "local_error", None),
        }
    }
}

fn enable_sme(run: &HandoffRun, agents: bool) -> Result<(), String> {
    mutate_journal_config_at_root_checked(
        &run.root(),
        Default::default(),
        &|| {
            if run.cancelled() {
                Err("service turn-on interrupted".to_owned())
            } else {
                Ok(())
            }
        },
        |config| {
            if run.cancelled() {
                return JournalConfigMutation {
                    changed: false,
                    value: Err("service turn-on interrupted".to_owned()),
                };
            }
            store_approval(config, agents)
        },
    )
    .map_err(|e| e.to_string())
    .and_then(|mutation| {
        mutation.value?;
        if crate::service_handoffs::config_confirmed(&mutation.outcome) {
            Ok(())
        } else {
            log::warn!(
                "solstone.me configuration was published with uncertainty: {:?}",
                mutation.outcome
            );
            Err("service turn-on publication could not be confirmed".to_owned())
        }
    })
}

fn store_approval(
    config: &mut Map<String, Value>,
    agents: bool,
) -> JournalConfigMutation<Result<(), String>> {
    let (section, key) = if agents {
        ("mcp_endpoint", "enabled")
    } else {
        ("solstone_me", "approved")
    };
    let endpoint = config
        .entry(section.to_owned())
        .or_insert_with(|| json!({}));
    let Some(endpoint) = endpoint.as_object_mut() else {
        return JournalConfigMutation {
            changed: false,
            value: Err("service setting is not an object".to_owned()),
        };
    };
    let changed = endpoint.get(key) != Some(&Value::Bool(true));
    endpoint.insert(key.to_owned(), Value::Bool(true));
    JournalConfigMutation {
        changed,
        value: Ok(()),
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
        "portal_unreachable" | "tls_verification_failed" => "network_error",
        _ => "malformed",
    };
    outcome(Phase::Error, code, None)
}

fn outcome(phase: Phase, code: &str, subscribe_url: Option<String>) -> HandoffResult {
    HandoffResult {
        phase,
        guidance: window_catalog::handoff_guidance("SME_OUTCOME_GUIDANCE", code, None),
        retryable: matches!(
            code,
            "expired" | "network_error" | "local_error" | "malformed"
        ),
        subscribe_url,
    }
}

fn copy(locale: &str, name: &str) -> String {
    serde_json::from_str::<Value>(assets::copy_tables(locale).outcomes)
        .ok()
        .and_then(|value| value.get(name).and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approving_atmosphere_never_enables_agents() {
        let mut cfg = Map::new();
        assert!(store_approval(&mut cfg, false).changed);
        assert!(!cfg.contains_key("mcp_endpoint"));
        assert!(!store_approval(&mut cfg, false).changed);
        assert!(store_approval(&mut cfg, true).changed);
        assert_eq!(cfg["solstone_me"]["approved"], true);
        cfg["mcp_endpoint"]["enabled"] = false.into();
        store_approval(&mut cfg, false).value.unwrap();
        assert_eq!(cfg["mcp_endpoint"]["enabled"], false);
    }

    fn payload(value: Value) -> Map<String, Value> {
        value.as_object().cloned().expect("object")
    }

    #[test]
    fn the_handoff_path_uses_the_customer_facing_name() {
        assert_eq!(
            handoff_url("https://services.solstone.app", "ABC123"),
            "https://services.solstone.app/handoff/solstone-me?nonce=ABC123"
        );
    }

    #[test]
    fn the_portal_names_the_service_sme_in_its_json_and_that_exact_value_is_required() {
        let approved =
            json!({"service": "sme", "state": "approved", "approved_at": "2026-09-20T12:00:00Z"});
        assert_eq!(classify_payload(&payload(approved)), Ok(("approved", None)));

        let renamed = json!({"service": "solstone-me", "state": "approved", "approved_at": "2026-09-20T12:00:00Z"});
        assert_eq!(classify_payload(&payload(renamed)), Err(()));
    }

    #[test]
    fn a_needs_subscription_body_needs_an_https_subscribe_url_and_nothing_extra() {
        let url = "https://services.solstone.app/services/solstone-me";
        let good = json!({"service": "sme", "state": "needs_subscription", "subscribe_url": url});
        assert_eq!(
            classify_payload(&payload(good)),
            Ok(("needs_subscription", Some(url.to_owned())))
        );

        for bad in [
            json!({"service": "sme", "state": "needs_subscription"}),
            json!({"service": "sme", "state": "needs_subscription", "subscribe_url": "http://services.solstone.app/x"}),
            json!({"service": "sme", "state": "needs_subscription", "subscribe_url": url, "extra": true}),
        ] {
            assert_eq!(classify_payload(&payload(bad.clone())), Err(()), "{bad}");
        }
    }
}

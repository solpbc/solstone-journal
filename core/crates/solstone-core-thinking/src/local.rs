// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only local-model projections.

use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};
pub use solstone_core_brain::RuntimeRetryError;
use solstone_core_brain::derive_active_brain_lane;
use solstone_core_brain::{
    inspect_runtime_health, inspect_runtime_retry_token,
    request_runtime_retry as brain_request_runtime_retry,
};
use solstone_core_facets::append_action_log;
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config, object_at};
use solstone_core_local::endpoint::{LocalEndpointResolution, resolve_local_endpoint};
#[cfg(not(target_os = "macos"))]
use solstone_core_local::install::readiness::inspect_local_installed;
#[cfg(not(target_os = "macos"))]
use solstone_core_local::install::readiness::{inspect_local, inspect_local_present};
use solstone_core_local::install::{
    lease::is_held,
    status::{is_in_flight, read_status},
};
use solstone_core_sense::memory::{MemoryProbe, SystemMemoryProbe};

use crate::MutationError;

pub const DEFAULT_MODEL: &str = "local/qwen3.5-4b";

pub fn default_model() -> &'static str {
    DEFAULT_MODEL
}

pub fn accepted_model(model: Option<&str>) -> Option<&'static str> {
    let candidate = model
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_MODEL);
    (candidate == DEFAULT_MODEL).then_some(DEFAULT_MODEL)
}

pub fn invalid_model(model: &str) -> Value {
    json!({"error":"one of those values couldn't be used.","reason_code":"invalid_request_value","detail":format!("Unknown local model: {model}. Must be one of: {}", default_model())})
}

pub fn models() -> Value {
    let (min_ram_gb, size_bytes) = if cfg!(target_os = "macos") {
        (
            16,
            solstone_core_local::install::pins::MLX_QWEN_PINS
                .iter()
                .map(|pin| pin.size)
                .sum::<u64>(),
        )
    } else {
        (8, 2_740_937_888_u64)
    };
    json!([{"name":DEFAULT_MODEL,"label":"qwen 3.5 4B VLM","min_ram_gb":min_ram_gb,"size_bytes":size_bytes}])
}

pub fn availability(journal: &Path, model: &str) -> Value {
    #[cfg(target_os = "macos")]
    let readiness = solstone_core_local::install::mlx_candidate::inspect_present_default(journal);
    #[cfg(not(target_os = "macos"))]
    let readiness = inspect_local_present(Map::from_iter([
        ("journal".into(), json!(journal)),
        ("model_id".into(), json!(model)),
    ]));
    availability_payload(model, readiness)
}

/// Read the bundled-local artifacts for the provider-status projection without
/// running host discovery. The explicit availability route remains the caller
/// that performs a current host check.
pub fn provider_status_availability(journal: &Path, model: &str) -> Value {
    #[cfg(target_os = "macos")]
    let readiness = solstone_core_local::install::mlx_candidate::inspect_present_default(journal);
    #[cfg(not(target_os = "macos"))]
    let readiness = inspect_local_installed(journal, model);
    availability_payload(model, readiness)
}

fn availability_payload(model: &str, readiness: Value) -> Value {
    let host = &readiness["host"];
    let artifacts = &readiness["artifacts"];
    let readiness_status = readiness["status"].as_str().unwrap_or("");
    let readiness_reason = readiness["reason_code"].as_str().unwrap_or("");
    let platform_supported = host["platform_supported"].as_bool().unwrap_or(true);
    let binary_present = artifacts
        .get("binary_installed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let model_present = artifacts["model_installed"].as_bool().unwrap_or(false);
    let memory = SystemMemoryProbe;
    let total_memory_gb = memory.total_bytes().map(bytes_to_gb);
    let available_memory_gb = memory.available_bytes().map(bytes_to_gb);
    let min_ram_gb = if cfg!(target_os = "macos") { 16 } else { 8 };
    let download_bytes = if solstone_core_local::embedded::supports_key(
        &solstone_core_local::install::pins::platform_key(),
    ) {
        solstone_core_local::install::mobile::download_bytes(model).unwrap_or(0)
    } else if cfg!(target_os = "macos") {
        solstone_core_local::install::pins::MLX_QWEN_PINS
            .iter()
            .map(|pin| pin.size)
            .sum::<u64>()
    } else {
        3_413_361_504_u64
    };
    let (available, reason, reason_code) = if readiness_reason == "embedded_runtime_unavailable" {
        (
            false,
            "local thinking isn't available in this app",
            "embedded_runtime_unavailable",
        )
    } else if !platform_supported {
        (
            false,
            "local thinking needs supported hardware on this computer.",
            "gpu_unavailable",
        )
    } else if readiness_status == "proof-unavailable" || readiness_reason == "local_probe_failed" {
        (false, "couldn't check local setup", "local_probe_failed")
    } else if readiness_reason == "gpu_probe_failed" {
        (false, "inability to probe GPU hardware", "gpu_probe_failed")
    } else if readiness_reason == "gpu_unavailable" || !platform_supported {
        (
            false,
            "local thinking needs supported hardware on this computer.",
            "gpu_unavailable",
        )
    } else if readiness_status == "host-ineligible" {
        (
            false,
            "local runtime cannot start on this computer",
            "host_ineligible",
        )
    } else if !binary_present {
        (false, "local runtime is not installed", "binary_missing")
    } else if !model_present {
        (
            false,
            "local model files are not installed",
            "model_missing",
        )
    } else {
        (true, "", "")
    };
    json!({
        "model": model,
        "platform_supported": platform_supported,
        "total_memory_gb": total_memory_gb,
        "available_memory_gb": available_memory_gb,
        "min_ram_gb": min_ram_gb,
        "binary_present": binary_present,
        "model_present": model_present,
        "available": available,
        "reason": reason,
        "reason_code": reason_code,
        "warning": "",
        "download_bytes": download_bytes
    })
}

pub fn bootstrap_status(journal: &Path, _model: &str) -> Value {
    match solstone_core_local::install::status::read_observed_status(journal, "local") {
        Ok(status) => {
            let held = match is_held(journal, "local") {
                Ok(held) => held,
                Err(_) => return unavailable_bootstrap_status("lease_unreadable"),
            };
            if !held
                && cfg!(target_os = "macos")
                && status.target_fingerprint_sha256.as_deref()
                    != Some(
                        solstone_core_local::install::mlx_candidate::artifact_target_json(
                            &solstone_core_local::install::pins::MLX_QWEN_PINS,
                        )
                        .1
                        .as_str(),
                    )
                && !(status.install_state == "failed" && status.target_fingerprint_json.is_none())
            {
                return idle_bootstrap_status();
            }
            json!({
                "name": status.provider,
                "revision": status.revision,
                "install_state": status.install_state,
                "attempt_id": if is_in_flight(&status.install_state) { status.attempt_id } else { None },
                "last_transition_at": status.last_transition_at,
                "last_progress_at": status.last_progress_at,
                "progress_bytes_received": if is_in_flight(&status.install_state) { status.progress_bytes_received } else { None },
                "progress_bytes_total": if is_in_flight(&status.install_state) { status.progress_bytes_total } else { None },
                "install_error": status.install_error,
                "error_code": status.error_code,
                "admission_warning": status.admission_warning
            })
        }
        Err(solstone_core_local::install::status::StatusError::Io(err))
            if err.kind() == std::io::ErrorKind::NotFound =>
        {
            idle_bootstrap_status()
        }
        Err(_) => unavailable_bootstrap_status("status_unreadable"),
    }
}

fn unavailable_bootstrap_status(reason: &str) -> Value {
    json!({"name":"local", "install_state":"unavailable", "reason_code":reason,
        "attempt_id":null, "last_transition_at":null, "last_progress_at":null,
        "progress_bytes_received":null, "progress_bytes_total":null, "install_error":reason,
        "admission_warning":null})
}

fn idle_bootstrap_status() -> Value {
    json!({"name":"local","revision":0,"install_state":"idle","attempt_id":null,"last_transition_at":null,"last_progress_at":null,"progress_bytes_received":null,"progress_bytes_total":null,"install_error":null,"error_code":null,"admission_warning":null})
}

/// How long a requested retry is followed while the runtime still reads
/// `failed`. A running supervisor takes the request on its next pass, normally
/// within a second. This allows for a stalled pass, and ends the follow when no
/// supervisor is there to take it.
const RETRY_FOLLOW: SignedDuration = SignedDuration::from_secs(120);

pub fn runtime(journal: &Path) -> Value {
    runtime_at(journal, Timestamp::now)
}

fn runtime_at(journal: &Path, now: impl FnOnce() -> Timestamp) -> Value {
    // The supervisor publishes health first and clears the token second. Read
    // in the other order, a cleared token is never paired with the failure it
    // was requested for, which would show that failure as final.
    let retry_inspection = inspect_runtime_retry_token(journal, "local");
    let inspection = inspect_runtime_health(journal);
    if inspection.status != "ok" {
        return json!({"status":inspection.status,"phase":if inspection.status == "corrupt" {"state-corrupt"} else {"state-unavailable"},"reason_code":inspection.reason_code,"health_revision":null,"desired_fingerprint_sha256":null,"retry_revision":null,"retry_pending":false,"can_retry":false,"poll":false,"updated_at":null});
    }
    let record = inspection.record.unwrap_or(Value::Null);
    let phase = record["phase"].as_str().unwrap_or("stopped");
    let reason_code = record["reason_code"].as_str();
    let is_standby = phase == "not-desired"
        && matches!(
            reason_code,
            Some("deferred-window-closed" | "paused-on-battery" | "idle-unloaded")
        );
    // Without a readable token the writer refuses a retry, so none is offered.
    let retry_record = retry_inspection.record;
    let retry_revision = retry_record
        .as_ref()
        .map(|record| record["revision"].as_u64().unwrap_or(0));
    let desired = record["desired_fingerprint_sha256"].as_str();
    // The writer's rule: a token requested for another model neither blocks a
    // new request nor is taken by the supervisor.
    let pending_retry = retry_record.as_ref().filter(|record| {
        !record["token_id"].is_null()
            && desired.is_some()
            && record["desired_fingerprint_sha256"].as_str() == desired
    });
    let can_retry =
        phase == "failed" && desired.is_some() && retry_record.is_some() && pending_retry.is_none();
    let retry_followed = phase == "failed"
        && pending_retry
            .and_then(|record| record["requested_at"].as_str()?.parse::<Timestamp>().ok())
            .is_some_and(|requested_at| {
                let waited = now().duration_since(requested_at);
                !waited.is_negative() && waited < RETRY_FOLLOW
            });
    let poll = retry_followed
        || (!is_standby
            && matches!(
                phase,
                "observing"
                    | "artifact-not-ready"
                    | "host-blocked"
                    | "starting"
                    | "warming"
                    | "backoff"
                    | "retry-requested"
                    | "stop-deferred"
                    | "stopping"
            ));
    let status = if is_standby {
        "standby"
    } else {
        runtime_status_for_phase(phase)
    };
    json!({"status":status,"phase":phase,"reason_code":record["reason_code"],"health_revision":record["revision"],"desired_fingerprint_sha256":record["desired_fingerprint_sha256"],"retry_revision":retry_revision,"retry_pending":pending_retry.is_some(),"can_retry":can_retry,"poll":poll,"updated_at":record["updated_at"]})
}

/// `status` is whether the runtime can run, not whether the health record was readable.
/// Inspection failures already return above. A readable blocked record is not `ok`.
fn runtime_status_for_phase(phase: &str) -> &'static str {
    match phase {
        "ready" | "starting" | "warming" | "observing" | "backoff" | "retry-requested"
        | "stop-deferred" | "stopping" => "ok",
        "host-blocked" | "artifact-not-ready" | "not-desired" | "stopped" => "blocked",
        "failed" | "cleanup-failed" => "failed",
        "state-corrupt" => "corrupt",
        "state-unavailable" | "ready-proof-unavailable" => "unavailable",
        _ => "unknown",
    }
}

/// Request a runtime retry token for the bundled local provider, then return
/// the refreshed runtime projection. The five-check CAS lives in
/// `solstone-core-brain` beside `inspect_runtime_health`, per the
/// domain-ownership table (CLAUDE.md §7 L2) -- this is transport only.
pub fn request_runtime_retry(
    journal: &Path,
    health_revision: u64,
    retry_revision: u64,
    desired_fingerprint_sha256: &str,
) -> Result<Value, RuntimeRetryError> {
    brain_request_runtime_retry(
        journal,
        "local",
        health_revision,
        retry_revision,
        desired_fingerprint_sha256,
        Map::new(),
    )?;
    Ok(runtime(journal))
}

/// Every reachable disposition of a `POST /api/local/bootstrap` request.
#[derive(Debug, Clone, PartialEq)]
pub enum BootstrapResponse {
    /// The model is already installed and ready.
    Installed,
    /// An install attempt (of any origin) is already in flight.
    InFlight(String),
    /// The install lease is held by someone else and nothing is in flight.
    Busy(String),
    /// A BYO local endpoint is configured; the bundled model can't bootstrap.
    ByoEndpointActive,
    /// The host can't run the bundled model at all (host ineligible),
    /// carrying the reason code as the detail.
    HostIneligible(String),
    /// An install should start.
    Start,
    /// A readiness/lease/status inspector itself failed.
    Unavailable(String),
}

pub fn start_bootstrap(
    journal: &Path,
    config: &Map<String, Value>,
    _model: &str,
) -> BootstrapResponse {
    if !matches!(
        resolve_local_endpoint(config),
        LocalEndpointResolution::Bundled
    ) {
        return BootstrapResponse::ByoEndpointActive;
    }
    #[cfg(target_os = "macos")]
    let readiness = solstone_core_local::install::mlx_candidate::inspect_verified_default(journal);
    #[cfg(not(target_os = "macos"))]
    let readiness = inspect_local(Map::from_iter([
        ("journal".into(), json!(journal)),
        ("model_id".into(), json!(_model)),
    ]));
    classify_bootstrap(journal, &readiness)
}

#[derive(Debug, PartialEq, Eq)]
pub struct BlockedCapabilityRefusal {
    pub reason_code: String,
    pub detail: String,
}

pub fn blocked_capability_refusal(
    overall: &str,
    reason_code: Option<&str>,
    detail: &str,
) -> Option<BlockedCapabilityRefusal> {
    if overall == "blocked" {
        Some(BlockedCapabilityRefusal {
            reason_code: reason_code.unwrap_or("").to_owned(),
            detail: detail.to_owned(),
        })
    } else {
        None
    }
}

fn classify_bootstrap(journal: &Path, readiness: &Value) -> BootstrapResponse {
    // Corrupt persisted state cannot be covered over by an artifact readiness proof.
    let status = match read_status(journal, "local") {
        Ok(status) => status,
        Err(error) => return BootstrapResponse::Unavailable(error.to_string()),
    };
    let readiness_status = readiness["status"].as_str().unwrap_or("");
    let readiness_reason = readiness["reason_code"].as_str().unwrap_or("");
    if readiness_status == "host-ineligible" {
        let reason_code = readiness["reason_code"]
            .as_str()
            .unwrap_or(readiness_status);
        if let Err(error) = solstone_core_local::install::status::record_terminal_refusal(
            journal,
            "local",
            reason_code,
            reason_code,
        ) {
            return BootstrapResponse::Unavailable(error.to_string());
        }
        return BootstrapResponse::HostIneligible(reason_code.to_owned());
    }
    if readiness_status == "proof-unavailable"
        || readiness_status == "gpu_probe_failed"
        || readiness_reason == "gpu_probe_failed"
    {
        let reason_code =
            if readiness_status == "gpu_probe_failed" || readiness_reason == "gpu_probe_failed" {
                "gpu_probe_failed"
            } else {
                readiness["reason_code"]
                    .as_str()
                    .unwrap_or("proof_unavailable")
            };
        if let Err(error) = solstone_core_local::install::status::record_terminal_refusal(
            journal,
            "local",
            reason_code,
            reason_code,
        ) {
            return BootstrapResponse::Unavailable(error.to_string());
        }
        return BootstrapResponse::Unavailable(reason_code.to_owned());
    }
    let held = match is_held(journal, "local") {
        Ok(held) => held,
        Err(error) => return BootstrapResponse::Unavailable(error.to_string()),
    };
    let install_state = status.install_state;
    if is_in_flight(&install_state) {
        if held {
            return BootstrapResponse::InFlight(install_state);
        } else {
            return BootstrapResponse::Start;
        }
    }
    if held {
        return BootstrapResponse::Busy(install_state);
    }
    if readiness["ready"].as_bool() == Some(true) {
        return BootstrapResponse::Installed;
    }
    BootstrapResponse::Start
}

#[derive(Debug)]
pub enum EndpointMutationError {
    Mutation(MutationError),
    Confidential(&'static str),
}

pub fn endpoint_payload(config: &Map<String, Value>) -> Value {
    let local = config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("local"))
        .and_then(Value::as_object);
    let endpoint_url = local
        .and_then(|local| local.get("endpoint_url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let served_model_id = local
        .and_then(|local| local.get("served_model_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let credential = local
        .and_then(|local| local.get("credential"))
        .and_then(Value::as_str)
        .is_some_and(|value| !value.trim().is_empty());
    json!({"enabled":!endpoint_url.is_empty() && !served_model_id.is_empty(),"endpoint_url":endpoint_url,"served_model_id":served_model_id,"credential_configured":credential})
}

pub fn update_endpoint(
    journal: &Path,
    endpoint_url: String,
    served_model_id: String,
    credential: Option<Option<String>>,
) -> Result<Value, EndpointMutationError> {
    mutate_endpoint(
        journal,
        "local_endpoint_update",
        |local| {
            let same_destination = local
                .get("endpoint_url")
                .and_then(Value::as_str)
                .is_some_and(|old| {
                    !old.trim().is_empty()
                        && solstone_core_local::endpoint::same_endpoint_destination(
                            old,
                            &endpoint_url,
                        )
                });
            // Another spelling of the same address isn't a change: what is known
            // about the endpoint and its key is stored by the first one.
            if !same_destination {
                local.insert(
                    "endpoint_url".to_owned(),
                    Value::String(endpoint_url.clone()),
                );
            }
            local.insert(
                "served_model_id".to_owned(),
                Value::String(served_model_id.clone()),
            );
            if credential.is_none() && !same_destination {
                local.remove("credential");
            } else if let Some(credential) = &credential {
                match credential
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                {
                    Some(value) => {
                        local.insert(
                            "credential".to_owned(),
                            Value::String(value.trim().to_owned()),
                        );
                    }
                    None => {
                        local.remove("credential");
                    }
                }
            }
        },
        "turn off confidential processing first, then change your own endpoint.",
    )
}

pub fn clear_endpoint(journal: &Path) -> Result<Value, EndpointMutationError> {
    mutate_endpoint(
        journal,
        "local_endpoint_clear",
        |local| {
            for key in ["endpoint_url", "served_model_id", "credential"] {
                local.remove(key);
            }
        },
        "turn off confidential processing first, then clear your own endpoint.",
    )
}

fn mutate_endpoint(
    journal: &Path,
    action: &str,
    change: impl FnOnce(&mut Map<String, Value>),
    confidential_detail: &'static str,
) -> Result<Value, EndpointMutationError> {
    let transaction = mutate_journal_config(journal, Default::default(), |config| {
        if derive_active_brain_lane(config).lane.as_deref() == Some("spp") {
            return JournalConfigMutation { changed: false, value: Err(confidential_detail) };
        }
        let providers = object_at(config, "providers");
        let local = object_at(providers, "local");
        let before = local.clone();
        change(local);
        let mut changes = Map::new();
        for key in ["endpoint_url", "served_model_id"] {
            let old = before.get(key).and_then(Value::as_str).unwrap_or("");
            let new = local.get(key).and_then(Value::as_str).unwrap_or("");
            if old != new { changes.insert(key.to_owned(), json!({"old":old,"new":new})); }
        }
        {
            let old = before.get("credential").and_then(Value::as_str).unwrap_or("");
            let new = local.get("credential").and_then(Value::as_str).unwrap_or("");
            if old != new { changes.insert("credential".to_owned(), json!({"old":if old.is_empty() { "" } else { "***" },"new":if new.is_empty() { "" } else { "***" }})); }
        }
        JournalConfigMutation { changed: !changes.is_empty(), value: Ok((changes, endpoint_payload(config))) }
    }).map_err(|error| EndpointMutationError::Mutation(MutationError::config(error)))?;
    let (changes, payload) = transaction
        .value
        .map_err(EndpointMutationError::Confidential)?;
    if !changes.is_empty() {
        append_action_log(
            journal,
            None,
            "app",
            "thinking",
            action,
            json!({"changed_fields":changes}),
        )
        .map_err(|error| {
            EndpointMutationError::Mutation(MutationError::ActionLog(error.to_string()))
        })?;
    }
    Ok(json!({"success":true,"local_endpoint":payload}))
}

fn bytes_to_gb(bytes: u64) -> f64 {
    ((bytes as f64 / 1024_f64.powi(3)) * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use jiff::{SignedDuration, Timestamp};
    use serde_json::json;
    use solstone_core_system::provider_runtime::{
        FileRuntimeStore, LocalRuntimeShared, ProviderName, RuntimeStore, SystemRuntimeClock,
    };

    use super::{
        BlockedCapabilityRefusal, BootstrapResponse, RuntimeRetryError,
        blocked_capability_refusal as check_blocked_capability_refusal, classify_bootstrap,
        default_model, request_runtime_retry, runtime, runtime_at, runtime_status_for_phase,
        start_bootstrap,
    };

    #[test]
    fn blocked_capability_refusal() {
        assert_eq!(
            check_blocked_capability_refusal("blocked", Some("gpu"), "detail-blocked"),
            Some(BlockedCapabilityRefusal {
                reason_code: "gpu".into(),
                detail: "detail-blocked".into(),
            })
        );
        assert_eq!(
            check_blocked_capability_refusal("blocked", Some("memory"), "detail-mem"),
            Some(BlockedCapabilityRefusal {
                reason_code: "memory".into(),
                detail: "detail-mem".into(),
            })
        );
        assert_eq!(
            check_blocked_capability_refusal("blocked", Some("platform"), "detail-plat"),
            Some(BlockedCapabilityRefusal {
                reason_code: "platform".into(),
                detail: "detail-plat".into(),
            })
        );
        assert_eq!(
            check_blocked_capability_refusal("blocked", None, "detail-none"),
            Some(BlockedCapabilityRefusal {
                reason_code: "".into(),
                detail: "detail-none".into(),
            })
        );
        assert_eq!(
            check_blocked_capability_refusal("unknown", Some("gpu"), "detail"),
            None
        );
        assert_eq!(
            check_blocked_capability_refusal("ok", Some("gpu"), "detail"),
            None
        );
        assert_eq!(
            check_blocked_capability_refusal("", Some("gpu"), "detail"),
            None
        );
    }

    fn temporary_journal(name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "solstone-thinking-local-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("journal directory creates");
        path
    }

    #[test]
    fn another_spelling_of_the_same_address_keeps_its_key() {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config/journal.json");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        let kept = |old: &str, new: &str| {
            fs::write(
                &config,
                json!({"providers": {"local": {
                    "endpoint_url": old,
                    "served_model_id": "original",
                    "credential": "fixture-key",
                }}})
                .to_string(),
            )
            .unwrap();
            let saved = super::update_endpoint(root.path(), new.into(), "edited".into(), None)
                .unwrap()["local_endpoint"]
                .clone();
            assert_eq!(saved["served_model_id"], "edited");
            let kept = saved["credential_configured"] == json!(true);
            // A key goes on with the address it was saved under.
            assert_eq!(saved["endpoint_url"], if kept { old } else { new });
            kept
        };
        for (old, new) in [
            ("https://Models.Example/team", "https://models.example/team"),
            ("HTTPS://models.example/team", "https://models.example/team"),
            (
                "https://models.example:443/team",
                "https://models.example/team/v1/",
            ),
            ("http://models.example:80", "http://models.example"),
            ("http://[::1]:80/v1", "http://[::1]"),
            ("not a url", "not a url/"),
        ] {
            assert!(kept(old, new), "{old} -> {new}");
            assert!(kept(new, old), "{new} -> {old}");
        }
        for (old, new) in [
            ("https://models.example", "http://models.example"),
            ("https://models.example", "https://models.example:80"),
            ("https://models.example/a", "https://models.example/b"),
            ("https://models.example/a", "https://models.example/A"),
            ("https://a@models.example", "https://b@models.example"),
            ("https://models.example", "https://models.example.invalid"),
            ("not a url", "another"),
        ] {
            assert!(!kept(old, new), "{old} -> {new}");
            assert!(!kept(new, old), "{new} -> {old}");
        }
    }

    #[test]
    fn endpoint_edits_keep_a_key_only_for_the_same_destination() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let config = journal.join("config/journal.json");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        let address = "https://models.example/team";
        let save = |url: &str, key| {
            let result = super::update_endpoint(journal, url.into(), "edited".into(), key).unwrap();
            let saved: serde_json::Map<_, _> =
                serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
            let solstone_core_local::LocalEndpointResolution::Byo(endpoint) =
                solstone_core_local::resolve_local_endpoint(&saved)
            else {
                panic!("missing endpoint")
            };
            assert_eq!(endpoint.base_url, url);
            assert_eq!(endpoint.served_model_id, "edited");
            assert_eq!(
                result["local_endpoint"]["credential_configured"],
                endpoint.credential.is_some()
            );
            assert!(!result.to_string().contains("fixture-key"));
            endpoint.credential
        };
        for next in [
            "https://other.example/team",
            "http://models.example/team",
            "https://models.example:8443/team",
            "https://models.example/Team",
        ] {
            fs::write(&config,json!({"providers":{"local":{"endpoint_url":"https://models.example/team/v1/","served_model_id":"original","credential":"fixture-key"}}}).to_string()).unwrap();
            assert_eq!(save(address, None).as_deref(), Some("fixture-key"));
            assert_eq!(save(next, None), None);
            assert_eq!(
                save(address, Some(Some("fixture-key".into()))).as_deref(),
                Some("fixture-key")
            );
            assert_eq!(
                save(next, Some(Some("fixture-key-new".into()))).as_deref(),
                Some("fixture-key-new")
            );
            assert_eq!(save(next, Some(None)), None);
        }
        fs::write(
            &config,
            json!({"providers":{"local":{"credential":"fixture-key"}}}).to_string(),
        )
        .unwrap();
        assert_eq!(save(address, None), None);
        assert_eq!(
            save(address, Some(Some("fixture-key".into()))).as_deref(),
            Some("fixture-key")
        );
        assert_eq!(save(address, Some(Some(" ".into()))), None);
        let log = || {
            fs::read_dir(journal.join("config/actions"))
                .unwrap()
                .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
                .collect::<String>()
        };
        let actions = log();
        assert!(!actions.contains("fixture-key"));
        assert!(actions.lines().any(|line| {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let fields = &record["params"]["changed_fields"];
            fields["endpoint_url"]["new"] == "https://other.example/team"
                && fields["credential"] == json!({"old":"***","new":""})
        }));
        let confidential=json!({"providers":{"active":{"provider":"local"},"local":{"endpoint_url":address,"served_model_id":"model","credential":"test"}},"services":{"confidential":{"endpoint_url":address,"served_model_id":"model","credential_fingerprint_sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}}}).to_string();
        fs::write(&config, &confidential).unwrap();
        assert!(matches!(
            super::update_endpoint(
                journal,
                "https://other.example".into(),
                "edited".into(),
                None
            ),
            Err(super::EndpointMutationError::Confidential(_))
        ));
        assert_eq!(fs::read_to_string(&config).unwrap(), confidential);
        assert_eq!(log(), actions);
    }

    #[test]
    fn bootstrap_refuses_when_a_byo_local_endpoint_is_active() {
        let journal = temporary_journal("byo-endpoint-active");
        let config = serde_json::Map::from_iter([(
            "providers".to_owned(),
            json!({"local":{"endpoint_url":"https://byo.example/v1","served_model_id":"served"}}),
        )]);
        let response = start_bootstrap(&journal, &config, default_model());
        assert_eq!(response, BootstrapResponse::ByoEndpointActive);
        let _ = fs::remove_dir_all(journal);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn bootstrap_on_a_fresh_bundled_journal_never_reports_a_false_installed_or_in_flight_state() {
        let journal = temporary_journal("fresh-bundled");
        let config = serde_json::Map::new();
        let response = start_bootstrap(&journal, &config, default_model());
        // A brand-new journal has no install artifacts and no lease/status
        // records, so the only truthful outcomes are "the host can't run
        // this yet", "an install should start", or an inspection issue -- never a claim
        // that installation already happened or is already progressing.
        assert!(
            matches!(
                response,
                BootstrapResponse::HostIneligible(_)
                    | BootstrapResponse::Start
                    | BootstrapResponse::Unavailable(_)
            ),
            "unexpected response for a fresh journal: {response:?}"
        );
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn bootstrap_reports_unavailable_on_proof_unavailable() {
        let journal = temporary_journal("proof-unavail");
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "proof-unavailable",
                "reason_code": "readiness_unavailable",
            }),
        );
        assert_eq!(
            response,
            BootstrapResponse::Unavailable("readiness_unavailable".to_owned())
        );
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn bootstrap_reports_a_failure_to_persist_the_refusal() {
        for readiness_status in ["proof-unavailable", "host-ineligible"] {
            let journal = temporary_journal("refusal-write-failed");
            fs::create_dir_all(solstone_core_local::install::lease::lease_path(
                &journal, "local",
            ))
            .unwrap();
            let response = classify_bootstrap(
                &journal,
                &json!({"status": readiness_status, "reason_code": "binary_exit"}),
            );
            assert!(
                matches!(response, BootstrapResponse::Unavailable(ref error) if error != "binary_exit")
            );
            assert_eq!(
                solstone_core_local::install::status::read_status(&journal, "local")
                    .unwrap()
                    .install_state,
                "idle"
            );
            fs::remove_dir_all(journal).unwrap();
        }
    }

    #[test]
    fn bootstrap_reports_installed_when_readiness_is_ready() {
        let journal = temporary_journal("already-installed");
        let response = classify_bootstrap(&journal, &json!({"ready": true}));
        assert_eq!(response, BootstrapResponse::Installed);
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn stale_in_flight_with_free_lease_allows_start() {
        let journal = temporary_journal("stale-inflight");
        let _ = solstone_core_local::install::status::write_status(
            &journal,
            solstone_core_local::install::status::transition(
                solstone_core_local::install::status::idle_status("local"),
                "downloading",
                None,
                None,
            )
            .unwrap(),
        );
        let response = classify_bootstrap(
            &journal,
            &json!({"ready": false, "status": "missing-artifacts"}),
        );
        assert_eq!(response, BootstrapResponse::Start);
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn bootstrap_status_projects_error_code_and_synthetic_interruption() {
        let journal = temporary_journal("bootstrap-status-error-code");
        let initial = solstone_core_local::install::status::transition(
            solstone_core_local::install::status::idle_status("local"),
            "downloading",
            None,
            None,
        )
        .expect("transition to downloading");
        solstone_core_local::install::status::write_status(&journal, initial)
            .expect("write status");

        let status = super::bootstrap_status(&journal, default_model());
        assert_eq!(status["install_state"], "failed");
        assert_eq!(status["install_error"], "install_interrupted");
        assert_eq!(status["error_code"], "install_interrupted");

        let on_disk = solstone_core_local::install::status::read_status(&journal, "local")
            .expect("read status");
        assert_eq!(on_disk.install_state, "downloading");
        assert_eq!(on_disk.install_error, None);
        assert_eq!(on_disk.error_code, None);

        let mut failed = solstone_core_local::install::status::transition(
            on_disk,
            "failed",
            Some("gpu_memory_insufficient".to_owned()),
            None,
        )
        .expect("transition to failed");
        failed.error_code = Some("gpu_memory_insufficient".to_owned());
        solstone_core_local::install::status::write_status(&journal, failed)
            .expect("write failed status");

        let status2 = super::bootstrap_status(&journal, default_model());
        assert_eq!(status2["install_state"], "failed");
        assert_eq!(status2["install_error"], "gpu_memory_insufficient");
        assert_eq!(status2["error_code"], "gpu_memory_insufficient");

        let _ = fs::remove_dir_all(journal);
    }

    #[cfg(all(target_os = "macos", feature = "full-tests"))]
    #[test]
    fn obsolete_migration_marker_cannot_block_macos_status_or_bootstrap() {
        let journal = temporary_journal("obsolete-migration-marker");
        let before = super::availability(&journal, default_model());
        let before_status = super::provider_status_availability(&journal, default_model());
        let config = serde_json::Map::new();
        let before_bootstrap = super::start_bootstrap(&journal, &config, default_model());
        let (target, hash) = solstone_core_local::install::mlx_candidate::artifact_target_json(
            &solstone_core_local::install::pins::MLX_QWEN_PINS,
        );
        let state = solstone_core_local::install::status::begin(
            &journal,
            solstone_core_local::install::fingerprint::canonical(target).unwrap(),
            hash,
            None,
            "downloading",
            None,
        )
        .unwrap();
        let installed =
            solstone_core_local::install::status::transition(state, "installed", None, None)
                .unwrap();
        solstone_core_local::install::status::write_status(&journal, installed).unwrap();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(journal.join("config/macos-mlx-migration.json"), b"not json").unwrap();
        let after = super::availability(&journal, default_model());
        let after_status = super::provider_status_availability(&journal, default_model());
        for key in [
            "available",
            "binary_present",
            "model_present",
            "reason_code",
        ] {
            assert_eq!(after[key], before[key]);
            assert_eq!(after_status[key], before_status[key]);
        }
        assert_eq!(
            super::bootstrap_status(&journal, default_model())["install_state"],
            "installed"
        );
        assert_eq!(
            super::start_bootstrap(&journal, &config, default_model()),
            before_bootstrap
        );
        fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn corrupt_status_and_unreadable_lease_are_unavailable_even_with_ready_artifacts() {
        let journal = temporary_journal("unreadable-bootstrap");
        let status_path = solstone_core_local::install::status::status_path(&journal, "local");
        fs::create_dir_all(status_path.parent().unwrap()).unwrap();
        fs::write(&status_path, "not json").unwrap();
        assert!(matches!(
            classify_bootstrap(&journal, &json!({"ready":true})),
            BootstrapResponse::Unavailable(_)
        ));
        assert_eq!(
            super::bootstrap_status(&journal, default_model())["install_state"],
            "unavailable"
        );
        fs::remove_file(status_path).unwrap();
        fs::create_dir(solstone_core_local::install::lease::lease_path(
            &journal, "local",
        ))
        .unwrap();
        assert!(matches!(
            classify_bootstrap(&journal, &json!({"ready":true})),
            BootstrapResponse::Unavailable(_)
        ));
        assert_eq!(
            super::bootstrap_status(&journal, default_model())["reason_code"],
            "lease_unreadable"
        );
        fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn held_legacy_attempt_is_never_admitted_as_a_new_install() {
        let journal = temporary_journal("held-legacy");
        let _held = solstone_core_local::install::lease::acquire(&journal, "local")
            .unwrap()
            .unwrap();
        solstone_core_local::install::status::begin(
            &journal,
            "{}".into(),
            "legacy".into(),
            None,
            "downloading",
            None,
        )
        .unwrap();
        assert_eq!(
            classify_bootstrap(
                &journal,
                &json!({"ready":false,"status":"missing-artifacts"})
            ),
            BootstrapResponse::InFlight("downloading".into())
        );
        assert_eq!(
            super::bootstrap_status(&journal, default_model())["install_state"],
            "downloading"
        );
        fs::remove_dir_all(journal).unwrap();
    }

    #[test]
    fn unavailable_proof_is_not_hardware_absence_or_an_install_offer() {
        let unavailable = super::availability_payload(
            default_model(),
            json!({
                "status":"proof-unavailable", "reason_code":"readiness_unavailable",
                "host":{"platform_supported":true}, "artifacts":{}
            }),
        );
        assert_eq!(unavailable["reason_code"], "local_probe_failed");
        assert_eq!(unavailable["platform_supported"], true);
        assert_eq!(unavailable["available"], false);
        let unsupported = super::availability_payload(
            default_model(),
            json!({
                "status":"host-ineligible", "reason_code":"gpu_unavailable",
                "host":{"platform_supported":false}, "artifacts":{}
            }),
        );
        assert_eq!(unsupported["reason_code"], "gpu_unavailable");
        let absent_app_runtime = super::availability_payload(
            default_model(),
            json!({"status":"host-ineligible", "reason_code":"embedded_runtime_unavailable",
                "host":{"platform_supported":false}, "artifacts":{}}),
        );
        assert_eq!(
            absent_app_runtime["reason_code"],
            "embedded_runtime_unavailable"
        );
        assert_eq!(absent_app_runtime["available"], false);
    }

    fn write_runtime_health(journal: &std::path::Path, phase: &str, reason_code: &str) {
        let path = journal.join("health/providers/runtime/local.json");
        fs::create_dir_all(path.parent().expect("runtime directory")).expect("runtime directory");
        fs::write(
            path,
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "provider": "local",
                "revision": 3,
                "phase": phase,
                "reason_code": reason_code,
                "detail": {},
                "desired_fingerprint_sha256": null,
                "incarnation": null,
                "generation": 0,
                "attempt": 0,
                "process": null,
                "updated_at": "2026-08-18T00:00:00Z",
                "display_deadline_at": null,
                "owner": null
            }))
            .expect("health record serializes"),
        )
        .expect("health record writes");
    }

    #[test]
    fn runtime_status_is_not_ok_next_to_a_blocking_phase() {
        assert_eq!(runtime_status_for_phase("host-blocked"), "blocked");
        assert_eq!(runtime_status_for_phase("artifact-not-ready"), "blocked");
        assert_eq!(runtime_status_for_phase("failed"), "failed");
        assert_eq!(runtime_status_for_phase("ready"), "ok");

        let journal = temporary_journal("runtime-blocked");
        write_runtime_health(&journal, "host-blocked", "gpu-unavailable");
        let payload = runtime(&journal);
        assert_eq!(payload["status"], "blocked");
        assert_eq!(payload["phase"], "host-blocked");
        assert_eq!(payload["reason_code"], "gpu-unavailable");

        write_runtime_health(&journal, "artifact-not-ready", "artifact-missing");
        let payload = runtime(&journal);
        assert_eq!(payload["status"], "blocked");
        assert_eq!(payload["phase"], "artifact-not-ready");
        assert_eq!(payload["reason_code"], "artifact-missing");

        write_runtime_health(&journal, "ready", "probe-ready");
        let payload = runtime(&journal);
        assert_eq!(payload["status"], "ok");
        assert_eq!(payload["phase"], "ready");
        let _ = fs::remove_dir_all(journal);
    }

    const REQUESTED_AT: &str = "2026-08-18T00:00:00+00:00";

    fn write_desired_health(journal: &Path, revision: u64, phase: &str, desired: &str) {
        write_runtime_health(journal, phase, "launch-budget-exhausted");
        let path = journal.join("health/providers/runtime/local.json");
        let mut record: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        record["revision"] = json!(revision);
        record["desired_fingerprint_sha256"] = json!(desired);
        fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
    }

    fn write_retry_token(journal: &Path, revision: u64, desired: &str, requested_at: &str) {
        let directory = journal.join("health/providers/runtime");
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("local.retry-token.json"),
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "provider": "local",
                "revision": revision,
                "token_id": "requested-token",
                "desired_fingerprint_sha256": desired,
                "requested_at": requested_at,
                "reason_code": "retry-token-requested",
                "owner": {},
            }))
            .unwrap(),
        )
        .unwrap();
    }

    fn after_request(seconds: i64) -> impl Fn() -> Timestamp {
        move || REQUESTED_AT.parse::<Timestamp>().unwrap() + SignedDuration::from_secs(seconds)
    }

    /// Press Retry with exactly what the projection offers, as the page does.
    fn retry_as_shown(
        journal: &Path,
        shown: &serde_json::Value,
    ) -> Result<serde_json::Value, RuntimeRetryError> {
        request_runtime_retry(
            journal,
            shown["health_revision"].as_u64().unwrap(),
            shown["retry_revision"].as_u64().unwrap_or(0),
            shown["desired_fingerprint_sha256"].as_str().unwrap(),
        )
    }

    #[test]
    fn a_requested_retry_is_followed_until_the_supervisor_takes_it() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        write_desired_health(journal, 7, "failed", "model-a");
        let failed = runtime(journal);
        assert_eq!(failed["can_retry"], true);
        assert_eq!(failed["retry_pending"], false);
        assert_eq!(failed["poll"], false);

        // The supervisor hasn't looked yet, so the health record still says failed.
        let requested = retry_as_shown(journal, &failed).unwrap();
        assert_eq!(requested["phase"], "failed");
        assert_eq!(requested["retry_pending"], true);
        assert_eq!(requested["can_retry"], false);
        assert_eq!(requested["poll"], true);
        assert!(matches!(
            retry_as_shown(journal, &requested),
            Err(RuntimeRetryError::RetryAlreadyRequested)
        ));

        // The supervisor takes it, and the model fails to start again.
        let mut store = FileRuntimeStore::new(
            journal,
            ProviderName::Local,
            Arc::new(LocalRuntimeShared::default()),
            Arc::new(SystemRuntimeClock::default()),
        );
        let token = store
            .read_retry_token(ProviderName::Local)
            .unwrap()
            .expect("the requested token");
        write_desired_health(journal, 8, "observing", "model-a");
        store
            .consume_retry_token(ProviderName::Local, &token.token_id)
            .unwrap();
        let taken = runtime(journal);
        assert_eq!(taken["retry_pending"], false);
        assert_eq!(taken["poll"], true);

        write_desired_health(journal, 9, "failed", "model-a");
        let again = runtime(journal);
        assert_eq!(again["retry_pending"], false);
        assert_eq!(again["can_retry"], true);
        assert_eq!(again["poll"], false);
        retry_as_shown(journal, &again).expect("a second retry is taken");
    }

    #[test]
    fn a_retry_nothing_takes_is_followed_for_a_bounded_time() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        write_desired_health(journal, 7, "failed", "model-a");
        write_retry_token(journal, 1, "model-a", REQUESTED_AT);
        for (seconds, followed) in [(0, true), (119, true), (120, false), (-1, false)] {
            let payload = runtime_at(journal, after_request(seconds));
            assert_eq!(payload["poll"], followed, "{seconds} seconds after");
            assert_eq!(payload["retry_pending"], true, "{seconds} seconds after");
            assert_eq!(payload["can_retry"], false, "{seconds} seconds after");
        }
        write_retry_token(journal, 1, "model-a", "some time ago");
        assert_eq!(runtime_at(journal, after_request(0))["poll"], false);
    }

    #[test]
    fn a_retry_requested_for_another_model_does_not_stand_in_the_way() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        write_desired_health(journal, 7, "failed", "model-b");
        write_retry_token(journal, 4, "model-a", REQUESTED_AT);
        let payload = runtime_at(journal, after_request(1));
        assert_eq!(payload["retry_pending"], false);
        assert_eq!(payload["can_retry"], true);
        assert_eq!(payload["poll"], false);
        assert_eq!(payload["retry_revision"], 4);
        let requested = retry_as_shown(journal, &payload).expect("the writer takes it");
        assert_eq!(requested["retry_revision"], 5);
        assert_eq!(requested["retry_pending"], true);
    }

    #[test]
    fn no_retry_is_offered_when_its_token_cannot_be_read() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        write_desired_health(journal, 7, "failed", "model-a");
        fs::write(
            journal.join("health/providers/runtime/local.retry-token.json"),
            b"{",
        )
        .unwrap();
        let payload = runtime(journal);
        assert_eq!(payload["phase"], "failed");
        assert_eq!(payload["retry_revision"], json!(null));
        assert_eq!(payload["retry_pending"], false);
        assert_eq!(payload["can_retry"], false);
        assert_eq!(payload["poll"], false);
        assert!(matches!(
            retry_as_shown(journal, &payload),
            Err(RuntimeRetryError::Malformed(_))
        ));
    }

    #[test]
    fn a_requested_retry_changes_only_how_a_failure_is_followed() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        for (phase, reason) in [
            ("not-desired", "idle-unloaded"),
            ("not-desired", "paused-on-battery"),
            ("not-desired", "deferred-window-closed"),
            ("not-desired", "launch-budget-exhausted"),
            ("ready", "probe-ready"),
            ("cleanup-failed", "launch-budget-exhausted"),
            ("stopped", "launch-budget-exhausted"),
        ] {
            write_desired_health(journal, 7, phase, "model-a");
            let path = journal.join("health/providers/runtime/local.json");
            let mut record: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            record["reason_code"] = json!(reason);
            fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
            write_retry_token(journal, 1, "model-a", REQUESTED_AT);
            let payload = runtime_at(journal, after_request(1));
            assert_eq!(payload["phase"], phase);
            assert_eq!(payload["poll"], false, "{phase} {reason}");
            assert_eq!(payload["can_retry"], false, "{phase} {reason}");
        }
        fs::write(journal.join("health/providers/runtime/local.json"), b"{").unwrap();
        let payload = runtime_at(journal, after_request(1));
        assert_eq!(payload["phase"], "state-corrupt");
        assert_eq!(payload["poll"], false);
        assert_eq!(payload["can_retry"], false);
    }

    #[test]
    fn availability_payload_with_artifacts_and_non_failure_readiness_is_available() {
        let payload = super::availability_payload(
            default_model(),
            json!({
                "ready": true,
                "status": "ready",
                "host": { "platform_supported": true },
                "artifacts": {
                    "binary_installed": true,
                    "model_installed": true,
                }
            }),
        );
        assert_eq!(payload["available"], true);
        assert_eq!(payload["reason_code"], "");
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn classify_bootstrap_contract() {
        let journal = temporary_journal("classify-start");
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "missing-artifacts",
            }),
        );
        assert_eq!(response, BootstrapResponse::Start);
        let _ = fs::remove_dir_all(&journal);

        let journal = temporary_journal("classify-proof-unavail");
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "proof-unavailable",
                "reason_code": "readiness_unavailable",
            }),
        );
        assert_eq!(
            response,
            BootstrapResponse::Unavailable("readiness_unavailable".to_owned())
        );
        let _ = fs::remove_dir_all(&journal);

        let journal = temporary_journal("classify-corrupt-status");
        let status_path = solstone_core_local::install::status::status_path(&journal, "local");
        fs::create_dir_all(status_path.parent().unwrap()).unwrap();
        fs::write(&status_path, "not json").unwrap();
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "missing-artifacts",
            }),
        );
        assert!(matches!(response, BootstrapResponse::Unavailable(_)));
        let _ = fs::remove_dir_all(&journal);

        let journal = temporary_journal("classify-gpu-probe-failed");
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "missing-artifacts",
                "reason_code": "gpu_probe_failed",
            }),
        );
        assert_eq!(
            response,
            BootstrapResponse::Unavailable("gpu_probe_failed".to_owned())
        );
        let _ = fs::remove_dir_all(&journal);

        let journal = temporary_journal("classify-host-ineligible");
        let response = classify_bootstrap(
            &journal,
            &json!({
                "ready": false,
                "status": "host-ineligible",
                "reason_code": "gpu_unavailable",
            }),
        );
        assert_eq!(
            response,
            BootstrapResponse::HostIneligible("gpu_unavailable".to_owned())
        );
        let _ = fs::remove_dir_all(&journal);
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn admission_warning_lifecycle_on_bootstrap_status() {
        let journal = temporary_journal("warning-lifecycle");
        let (target, fingerprint_hash) =
            solstone_core_local::install::mlx_candidate::artifact_target_json(
                &solstone_core_local::install::pins::MLX_QWEN_PINS,
            );
        let fingerprint = solstone_core_local::install::fingerprint::canonical(target).unwrap();
        let lease = solstone_core_local::install::lease::acquire(&journal, "local")
            .unwrap()
            .unwrap();

        solstone_core_local::install::status::begin(
            &journal,
            fingerprint.clone(),
            fingerprint_hash.clone(),
            None,
            "downloading",
            Some("warning detail".into()),
        )
        .unwrap();
        let status = super::bootstrap_status(&journal, default_model());
        assert_eq!(status["install_state"], "downloading");
        assert!(status["admission_warning"].as_str().is_some());

        let cur = solstone_core_local::install::status::read_status(&journal, "local").unwrap();
        let updated =
            solstone_core_local::install::status::transition(cur, "downloading", None, None)
                .unwrap();
        solstone_core_local::install::status::write_status(&journal, updated).unwrap();
        let status = super::bootstrap_status(&journal, default_model());
        assert!(status["admission_warning"].as_str().is_some());

        drop(lease);
        // The interrupted-state projection requires the native lease to be
        // free. Observe that boundary under parallel full-test execution.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while solstone_core_local::install::lease::is_held(&journal, "local").unwrap() {
            assert!(
                std::time::Instant::now() < deadline,
                "install lease did not release"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let status = super::bootstrap_status(&journal, default_model());
        assert_eq!(status["install_state"], "failed");
        assert_eq!(status["install_error"], "install_interrupted");
        assert!(status["admission_warning"].as_str().is_some());

        let cur = solstone_core_local::install::status::read_status(&journal, "local").unwrap();
        let terminal = solstone_core_local::install::status::transition(
            cur,
            "failed",
            Some("hardware_blocked".into()),
            Some("hardware_blocked".into()),
        )
        .unwrap();
        solstone_core_local::install::status::write_status(&journal, terminal).unwrap();
        let status = super::bootstrap_status(&journal, default_model());
        assert_eq!(status["install_state"], "failed");
        assert!(status["admission_warning"].as_str().is_some());

        solstone_core_local::install::status::begin_or_replace(
            &journal,
            "local",
            fingerprint,
            fingerprint_hash,
            None,
            "downloading",
            None,
        )
        .unwrap();
        let status = super::bootstrap_status(&journal, default_model());
        assert!(status["admission_warning"].as_str().is_none());

        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn unreadable_hardware_readiness_keeps_bootstrap_available() {
        for (detected, observation) in [
            (true, json!({"devices":[], "succeeded":true})),
            (false, json!({"devices":[], "succeeded":false})),
            (
                false,
                json!({"devices":[{"index":0,"name":"hardware","device_type":2,"vram_mib":0}], "succeeded":true}),
            ),
        ] {
            let journal = temporary_journal("unreadable-readiness");
            let mut probe = solstone_core_local::NvidiaProbe::absent();
            probe.detected = detected;
            let input = serde_json::from_value(json!({
                "journal": journal,
                "artifact_key":"x86_64-unknown-linux-gnu",
                "nvidia_probe": probe,
                "vulkan_observation": observation,
            }))
            .unwrap();
            let readiness = solstone_core_local::install::readiness::inspect_local_present(input);
            let availability = super::availability_payload(default_model(), readiness.clone());
            assert_eq!(availability["reason_code"], "binary_missing");
            assert_eq!(
                classify_bootstrap(&journal, &readiness),
                BootstrapResponse::Start
            );
            fs::remove_dir_all(journal).unwrap();
        }
    }
}

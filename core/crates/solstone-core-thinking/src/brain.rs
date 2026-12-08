// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Brain-health projections used by the Thinking read surface.

use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_brain::brain_reason_text_in;
use solstone_core_brain::{BrainInspection, inspect_brain_state, present_brain_inspection_in};
use solstone_core_local::endpoint::{LocalEndpointResolution, resolve_local_endpoint};
use solstone_core_window_catalog::{ENGLISH, text};

/// The `POST /api/brain/check` response. `sent` reports whether the refresh
/// request itself reached the supervisor over Callosum -- not whether the
/// check it triggers has completed -- retaining the retired Python
/// `request_brain_refresh` contract. The send itself is shell-layer transport
/// (it needs the Callosum client, which this crate does not depend on); this
/// only shapes the response.
pub fn check_response(journal: &Path, config: &Map<String, Value>, sent: bool) -> Value {
    check_response_in(journal, config, sent, ENGLISH)
}

pub fn check_response_in(
    journal: &Path,
    config: &Map<String, Value>,
    sent: bool,
    locale: &str,
) -> Value {
    let spp_configured = matches!(
        &resolve_local_endpoint(config),
        LocalEndpointResolution::Byo(value) if value.is_confidential
    );
    let brain_view = presentation_in(journal, config, spp_configured, locale);
    let mut response = Map::new();
    response.insert("ok".to_owned(), Value::Bool(sent));
    response.insert("brain".to_owned(), brain_view["brain"].clone());
    if !sent {
        response.insert(
            "error".to_owned(),
            Value::String("check_not_started".to_owned()),
        );
    }
    Value::Object(response)
}

pub fn presentation(journal: &Path, config: &Map<String, Value>, spp_configured: bool) -> Value {
    presentation_in(journal, config, spp_configured, ENGLISH)
}

pub fn presentation_in(
    journal: &Path,
    config: &Map<String, Value>,
    spp_configured: bool,
    locale: &str,
) -> Value {
    presentation_at(journal, config, spp_configured, locale, Timestamp::now())
}

/// The same presentation judged at `now`. A read-only journal served at a
/// fixed clock ages its brain evidence from that clock.
pub fn presentation_at(
    journal: &Path,
    config: &Map<String, Value>,
    spp_configured: bool,
    locale: &str,
    now: Timestamp,
) -> Value {
    presentation_on(
        journal,
        config,
        spp_configured,
        crate::confidential::offered_on_this_platform(),
        locale,
        now,
    )
}

fn presentation_on(
    journal: &Path,
    config: &Map<String, Value>,
    spp_configured: bool,
    verifier_on_platform: bool,
    locale: &str,
    now: Timestamp,
) -> Value {
    let inspection = inspect_brain_state(journal, config, now);
    let view = present_brain_inspection_in(&inspection, now, locale);
    let record = inspection.record.as_ref();
    let projection = &inspection.projection;
    let reason = projection.reason_code.as_deref();
    let components = json!({
        "generate": component(record, "generate", locale),
    });
    let brain = json!({
        "state": projection.aggregate_state,
        "headline": view.headline,
        "reason_code": projection.reason_code,
        "reason_text": view.reason_text,
        "failing_component": view.failing_component,
        "action": action(&projection.aggregate_state, reason, projection.active_lane.as_deref(), view.failing_component.as_deref(), view.progressing, locale),
        "identity": {"lane": projection.active_lane, "provider": projection.active_provider, "model": solstone_core_brain::owner_identity_model(config, projection.active_lane.as_deref(), projection.active_model.as_deref())},
        "evidence": {"observed_at": view.evidence.observed_at, "age_seconds": view.evidence.age_seconds, "age_text": view.evidence.age_text},
        "components": components,
        "progressing": view.progressing,
    });
    let transcription =
        applicable_transcription_verification(journal, config, projection.active_lane.as_deref());
    json!({
        "brain": brain,
        "spp_active": projection.active_lane.as_deref() == Some("spp"),
        "spp_readiness": spp_readiness(&inspection),
        "confidential_attestation": if verifier_on_platform {
            confidential_attestation(&inspection, spp_configured, transcription.as_ref())
        } else {
            not_on_platform_attestation()
        },
    })
}

/// With no hardware check on this platform, confidential processing is never
/// offered, and a lane turned on before is never verified. Both read the same,
/// configured or not; turning it off still works.
pub fn not_on_platform_attestation() -> Value {
    json!({"state":"not_on_platform","reason":"nvattest_platform_unsupported","observed_at":null,"expires_at":null})
}

fn component(record: Option<&Value>, name: &str, locale: &str) -> Value {
    let value = record
        .and_then(|record| record.get("evidence"))
        .and_then(Value::as_object)
        .and_then(|evidence| evidence.get(name));
    let reason = value
        .and_then(|item| item.get("reason_code"))
        .and_then(Value::as_str);
    json!({
        "status": value.and_then(|item| item.get("status")).cloned().unwrap_or(Value::Null),
        "reason_code": reason,
        "reason_text": reason.map(|reason| brain_reason_text_in(Some(reason), locale)).unwrap_or_else(|| if value.and_then(|item| item.get("status")).and_then(Value::as_str) == Some("ok") { text(locale, "journal.window.thinking.thinking.brain.reason.ok") } else { text(locale, "journal.window.thinking.thinking.component.status.unknown.unknown") }),
        "observed_at": value.and_then(|item| item.get("observed_at")).cloned().unwrap_or(Value::Null),
    })
}

fn action(
    state: &str,
    reason: Option<&str>,
    lane: Option<&str>,
    failing: Option<&str>,
    progressing: bool,
    locale: &str,
) -> Value {
    let bundled_runtime = lane == Some("bundled")
        && (matches!(
            reason,
            Some(
                "gpu_unavailable"
                    | "local_runtime_not_ready"
                    | "local_artifact_not_ready"
                    | "local_server_unhealthy"
                    | "local_runtime_state_invalid"
                    | "local_runtime_state_unavailable"
                    | "local_runtime_state_stale"
                    | "local_runtime_fingerprint_mismatch"
            )
        ) || (reason == Some("probe_internal_error") && failing == Some("lane_prerequisites")));
    if state == "ready" || state == "checking" || (state == "blocked" && progressing) {
        return Value::Null;
    }
    if state == "unhealthy" && reason == Some("brain_refresh_timeout") {
        return json!({"label":text(locale, "journal.window.thinking.button.label.check.again"),"refresh":true});
    }
    if matches!(state, "blocked" | "unhealthy") {
        return if bundled_runtime {
            json!({"label":text(locale, "journal.window.thinking.brain.action.local.setup"),"href":"/app/thinking/#local-setup"})
        } else {
            json!({"label":text(locale, "journal.window.thinking.brain.action.open.thinking"),"href":"/app/thinking/#main"})
        };
    }
    if state == "unknown" && reason == Some("configuration_invalid") {
        return json!({"label":text(locale, "journal.window.thinking.brain.action.open.thinking"),"href":"/app/thinking/#main"});
    }
    if state == "unknown" {
        return json!({"label":text(locale, "journal.window.thinking.button.label.check.again"),"refresh":true});
    }
    Value::Null
}

fn usable_spp_component<'a>(inspection: &'a BrainInspection, name: &str) -> Option<&'a Value> {
    let projection = &inspection.projection;
    if projection.active_lane.as_deref() != Some("spp")
        || projection_only(projection.reason_code.as_deref())
    {
        return None;
    }
    inspection.record.as_ref()?.get("evidence")?.get(name)
}

fn spp_readiness(inspection: &BrainInspection) -> Value {
    let generate = usable_spp_component(inspection, "generate");
    let generate_ok = generate
        .and_then(|value| value.get("status"))
        .and_then(Value::as_str)
        == Some("ok");
    let lane_prerequisites = usable_spp_component(inspection, "lane_prerequisites");
    let lane_prerequisites_ok = lane_prerequisites
        .and_then(|value| value.get("status"))
        .and_then(Value::as_str)
        == Some("ok");
    let generate_ready = generate_ok && lane_prerequisites_ok;
    let mut issues = Vec::new();
    if inspection.projection.aggregate_state != "ready" {
        add_issue(&mut issues, inspection.projection.reason_code.as_deref());
    }
    if let Some(value) = lane_prerequisites
        && value.get("status").and_then(Value::as_str) != Some("ok")
    {
        add_issue(
            &mut issues,
            value.get("reason_code").and_then(Value::as_str),
        );
    }
    if let Some(value) = generate
        && value.get("status").and_then(Value::as_str) != Some("ok")
    {
        add_issue(
            &mut issues,
            value.get("reason_code").and_then(Value::as_str),
        );
    }
    if !generate_ready && issues.is_empty() {
        issues.push("brain_record_invalid".to_owned());
    }
    json!({"generate_ready":generate_ready,"issues":issues})
}

fn add_issue(issues: &mut Vec<String>, issue: Option<&str>) {
    if let Some(issue) = issue
        && !issues.iter().any(|candidate| candidate == issue)
    {
        issues.push(issue.to_owned());
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicableTranscriptionVerification {
    pub state: &'static str,
    pub reason: String,
    pub observed_at: Option<String>,
}

pub fn confidential_audio_enabled(config: &Map<String, Value>) -> bool {
    let Some(transcribe) = config.get("transcribe").and_then(Value::as_object) else {
        return true;
    };
    match transcribe.get("confidential_audio") {
        None => true,
        Some(Value::Bool(value)) => *value,
        Some(_) => false,
    }
}

pub fn applicable_transcription_verification(
    journal: &Path,
    config: &Map<String, Value>,
    active_lane: Option<&str>,
) -> Option<ApplicableTranscriptionVerification> {
    if !confidential_audio_enabled(config) {
        return None;
    }
    let endpoint = resolve_local_endpoint(config);
    let base_url = match &endpoint {
        LocalEndpointResolution::Byo(value) if value.is_confidential => &value.base_url,
        _ => return None,
    };
    if active_lane == Some("spp") {
        return None;
    }
    let status = solstone_core_brain::read_transcription_verification(journal)?;
    if &status.endpoint != base_url {
        return None;
    }
    let state = attestation_state_for_reason(false, Some(&status.reason)).unwrap_or("stale");
    Some(ApplicableTranscriptionVerification {
        state,
        reason: status.reason,
        observed_at: status.observed_at,
    })
}

fn attestation_state_for_reason(status_ok: bool, reason: Option<&str>) -> Option<&'static str> {
    if status_ok {
        return Some("verified");
    }
    match reason {
        Some("attestation_rejected")
        | Some("nvattest_platform_unsupported")
        | Some("nvattest_unavailable")
        | Some("nvattest_integrity_failed") => Some("failed"),
        Some("attestation_not_verified") => Some("unreachable"),
        Some("attestation_expired") => Some("stale"),
        _ => None,
    }
}

pub fn confidential_attestation(
    inspection: &BrainInspection,
    spp_configured: bool,
    transcription: Option<&ApplicableTranscriptionVerification>,
) -> Value {
    if !spp_configured {
        return json!({"state":"off","reason":"confidential_not_configured","observed_at":null,"expires_at":null});
    }
    let projection = &inspection.projection;
    if projection.active_lane.as_deref() != Some("spp") {
        if let Some(transcription) = transcription {
            return json!({
                "state": transcription.state,
                "reason": transcription.reason,
                "observed_at": transcription.observed_at,
                "expires_at": null,
            });
        }
        return json!({"state":"inactive","reason":"confidential_not_active","observed_at":null,"expires_at":null});
    }
    if projection.aggregate_state == "checking" {
        return json!({"state":"verifying","reason":"brain_check_in_progress","observed_at":null,"expires_at":null});
    }
    if projection_only(projection.reason_code.as_deref()) {
        return json!({"state":"stale","reason":projection.reason_code,"observed_at":null,"expires_at":null});
    }
    let Some(component) = usable_spp_component(inspection, "lane_prerequisites") else {
        return json!({"state":"stale","reason":projection.reason_code.clone().unwrap_or_else(|| "brain_record_invalid".to_owned()),"observed_at":null,"expires_at":null});
    };
    let reason = component.get("reason_code").and_then(Value::as_str);
    let observed = component.get("observed_at").cloned().unwrap_or(Value::Null);
    let expires = component.get("expires_at").cloned().unwrap_or(Value::Null);
    let status_ok = component.get("status").and_then(Value::as_str) == Some("ok");
    let state = match attestation_state_for_reason(status_ok, reason) {
        Some(state) => state,
        None => {
            return json!({"state":"stale","reason":reason.or(projection.reason_code.as_deref()).unwrap_or("brain_record_invalid"),"observed_at":null,"expires_at":null});
        }
    };
    json!({"state":state,"reason":reason,"observed_at":observed,"expires_at":expires})
}

fn projection_only(reason: Option<&str>) -> bool {
    matches!(
        reason,
        Some(
            "brain_record_missing"
                | "brain_record_invalid"
                | "brain_record_unavailable"
                | "brain_config_changed"
                | "configuration_invalid"
                | "fingerprint_key_unavailable"
                | "brain_check_interrupted"
                | "stale_expected_fingerprint"
                | "lost_fence"
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_out_check_offers_the_existing_refresh_action_on_each_lane() {
        let refresh = action("unknown", None, None, None, false, ENGLISH);
        for lane in ["bundled", "byo-cloud", "byo-endpoint", "spp"] {
            assert_eq!(
                action(
                    "unhealthy",
                    Some("brain_refresh_timeout"),
                    Some(lane),
                    Some("generate"),
                    false,
                    ENGLISH,
                ),
                refresh,
                "{lane}: a timed-out check can be requested again",
            );
            for state in ["ready", "checking"] {
                assert!(
                    action(
                        state,
                        Some("brain_refresh_timeout"),
                        Some(lane),
                        Some("generate"),
                        false,
                        ENGLISH,
                    )
                    .is_null(),
                    "{lane}: {state} does not offer another check",
                );
            }
        }
    }

    #[test]
    fn retryable_timeout_does_not_replace_setup_and_credential_actions() {
        let setup = action(
            "unhealthy",
            Some("local_runtime_not_ready"),
            Some("bundled"),
            Some("lane_prerequisites"),
            false,
            ENGLISH,
        );
        assert_eq!(setup["href"], "/app/thinking/#local-setup");
        assert!(setup.get("refresh").is_none());
        let credential = action(
            "blocked",
            Some("provider_key_invalid"),
            Some("byo-cloud"),
            Some("generate"),
            false,
            ENGLISH,
        );
        assert_eq!(credential["href"], "/app/thinking/#main");
        assert!(credential.get("refresh").is_none());
    }

    // Each test names and pins one public attestation return branch.
    fn inspection(
        lane: &str,
        state: &str,
        reason: Option<&str>,
        component: Option<Value>,
    ) -> BrainInspection {
        BrainInspection {
            status: solstone_core_brain::InspectionStatus::Ok,
            projection: solstone_core_brain::BrainProjection {
                aggregate_state: state.into(),
                reason_code: reason.map(str::to_owned),
                active_lane: Some(lane.into()),
                active_provider: None,
                active_model: None,
                fingerprint_sha256: None,
                runtime_transition_in_progress: false,
            },
            error: None,
            record: component.map(|component| json!({"evidence":{"lane_prerequisites":component}})),
        }
    }
    fn assert_branch(
        value: Value,
        state: &str,
        reason: Option<&str>,
        observed: bool,
        expires: bool,
    ) {
        assert_eq!(value["state"], state);
        assert_eq!(
            value["reason"],
            reason.map(Value::from).unwrap_or(Value::Null)
        );
        assert_eq!(!value["observed_at"].is_null(), observed);
        assert_eq!(!value["expires_at"].is_null(), expires);
    }
    fn journal_with(config: &Value) -> (tempfile::TempDir, Map<String, Value>) {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("config")).unwrap();
        std::fs::write(
            temp.path().join("config/journal.json"),
            serde_json::to_vec(config).unwrap(),
        )
        .unwrap();
        (temp, config.as_object().unwrap().clone())
    }

    fn configured_confidential() -> Value {
        json!({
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
        })
    }

    #[test]
    fn this_platform_offers_confidential_processing() {
        let (journal, config) = journal_with(&json!({}));
        let view = presentation(journal.path(), &config, false);
        assert_eq!(view["confidential_attestation"]["state"], "off");
    }

    #[test]
    fn with_no_hardware_check_confidential_processing_reads_not_on_platform() {
        let (journal, config) = journal_with(&json!({}));
        let unconfigured = presentation_on(
            journal.path(),
            &config,
            false,
            false,
            ENGLISH,
            Timestamp::now(),
        );
        assert_eq!(
            unconfigured["confidential_attestation"],
            not_on_platform_attestation()
        );

        let (journal, config) = journal_with(&configured_confidential());
        solstone_core_brain::generate_fingerprint_key(journal.path()).unwrap();
        solstone_core_brain::record_confidential_attestation_refusal(
            journal.path(),
            &config,
            "nvattest_platform_unsupported",
        );
        let configured = presentation_on(
            journal.path(),
            &config,
            true,
            false,
            ENGLISH,
            Timestamp::now(),
        );
        assert_eq!(
            configured["confidential_attestation"],
            not_on_platform_attestation()
        );
        let offered = presentation_on(
            journal.path(),
            &config,
            true,
            true,
            ENGLISH,
            Timestamp::now(),
        );
        assert_ne!(
            offered["confidential_attestation"]["state"],
            "not_on_platform"
        );
    }

    #[test]
    fn evidence_age_is_judged_at_the_given_clock() {
        let (journal, config) = journal_with(&json!({}));
        let observed: Timestamp = "2025-12-31T21:55:00Z".parse().unwrap();
        solstone_core_brain::begin_refresh(journal.path(), observed, None, None, false, None)
            .expect("initial brain record");
        let fixed: Timestamp = "2025-12-31T22:00:00Z".parse().unwrap();
        let view = presentation_at(journal.path(), &config, false, ENGLISH, fixed);
        assert_eq!(
            view["brain"]["evidence"]["age_seconds"],
            json!(300),
            "{view}"
        );
    }

    #[test]
    fn attestation_off_branch() {
        assert_branch(
            confidential_attestation(&inspection("spp", "ready", None, None), false, None),
            "off",
            Some("confidential_not_configured"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_inactive_branch() {
        assert_branch(
            confidential_attestation(&inspection("byo-cloud", "ready", None, None), true, None),
            "inactive",
            Some("confidential_not_active"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_checking_branch() {
        assert_branch(
            confidential_attestation(&inspection("spp", "checking", None, None), true, None),
            "verifying",
            Some("brain_check_in_progress"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_projection_stale_branch() {
        assert_branch(
            confidential_attestation(
                &inspection("spp", "unknown", Some("brain_record_invalid"), None),
                true,
                None,
            ),
            "stale",
            Some("brain_record_invalid"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_missing_prerequisites_branch() {
        assert_branch(
            confidential_attestation(&inspection("spp", "unhealthy", Some("x"), None), true, None),
            "stale",
            Some("x"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_verified_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "ready",
                    None,
                    Some(json!({"status":"ok","observed_at":"o","expires_at":"e"})),
                ),
                true,
                None,
            ),
            "verified",
            None,
            true,
            true,
        );
    }
    #[test]
    fn attestation_rejected_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "unhealthy",
                    None,
                    Some(
                        json!({"status":"failed","reason_code":"attestation_rejected","observed_at":"o","expires_at":"e"}),
                    ),
                ),
                true,
                None,
            ),
            "failed",
            Some("attestation_rejected"),
            true,
            true,
        );
    }
    #[test]
    fn attestation_retired_codes_render_stale() {
        for retired in ["nvattest_install_in_progress", "nvattest_install_failed"] {
            assert_branch(
                confidential_attestation(
                    &inspection(
                        "spp",
                        "unhealthy",
                        None,
                        Some(
                            json!({"status":"failed","reason_code":retired,"observed_at":"o","expires_at":"e"}),
                        ),
                    ),
                    true,
                    None,
                ),
                "stale",
                Some(retired),
                false,
                false,
            );
        }
    }
    #[test]
    fn attestation_install_failure_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "unhealthy",
                    None,
                    Some(
                        json!({"status":"failed","reason_code":"nvattest_unavailable","observed_at":"o","expires_at":"e"}),
                    ),
                ),
                true,
                None,
            ),
            "failed",
            Some("nvattest_unavailable"),
            true,
            true,
        );
    }
    #[test]
    fn attestation_unreachable_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "unhealthy",
                    None,
                    Some(
                        json!({"status":"failed","reason_code":"attestation_not_verified","observed_at":"o","expires_at":"e"}),
                    ),
                ),
                true,
                None,
            ),
            "unreachable",
            Some("attestation_not_verified"),
            true,
            true,
        );
    }
    #[test]
    fn attestation_expired_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "unhealthy",
                    None,
                    Some(
                        json!({"status":"failed","reason_code":"attestation_expired","observed_at":"o","expires_at":"e"}),
                    ),
                ),
                true,
                None,
            ),
            "stale",
            Some("attestation_expired"),
            true,
            true,
        );
    }
    #[test]
    fn attestation_fallback_branch() {
        assert_branch(
            confidential_attestation(
                &inspection(
                    "spp",
                    "unhealthy",
                    None,
                    Some(json!({"status":"failed","reason_code":"other"})),
                ),
                true,
                None,
            ),
            "stale",
            Some("other"),
            false,
            false,
        );
    }
}

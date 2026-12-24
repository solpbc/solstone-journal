// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Brain-health projections used by the Thinking read surface.

use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_brain::{
    BrainInspection, brain_reason_text_in, brain_status_reply, inspect_brain_state,
    local_setup_applies, present_brain_inspection_in, saved_check_at,
};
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
    let projection = &inspection.projection;
    let brain = brain_status_reply(
        config,
        &inspection,
        &view,
        action(
            &projection.aggregate_state,
            projection.reason_code.as_deref(),
            projection.active_lane.as_deref(),
            view.failing_component.as_deref(),
            view.progressing,
            locale,
        ),
        json!({"generate": component(inspection.record_of_choice(), "generate", locale)}),
    );
    let transcription =
        applicable_transcription_verification(journal, config, projection.active_lane.as_deref());
    json!({
        "brain": brain,
        "spp_active": projection.active_lane.as_deref() == Some("spp"),
        "spp_readiness": spp_readiness(&inspection, now),
        "confidential_attestation": if verifier_on_platform {
            confidential_attestation(&inspection, spp_configured, transcription.as_ref(), now)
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
    if state == "ready" || state == "checking" || (state == "blocked" && progressing) {
        return Value::Null;
    }
    if state == "unhealthy" && reason == Some("brain_refresh_timeout") {
        return json!({"label":text(locale, "journal.window.thinking.button.label.check.again"),"refresh":true});
    }
    if matches!(state, "blocked" | "unhealthy") {
        return if local_setup_applies(lane, reason, failing) {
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

fn spp_readiness(inspection: &BrainInspection, now: Timestamp) -> Value {
    let checks = ["lane_prerequisites", "generate"]
        .map(|name| usable_spp_component(inspection, name).map(|check| saved_check_at(check, now)));
    let generate_ready = checks.iter().all(|check| matches!(check, Some(Ok(()))));
    let mut issues = Vec::new();
    if inspection.projection.aggregate_state != "ready" {
        add_issue(&mut issues, inspection.projection.reason_code.as_deref());
    }
    for check in checks.into_iter().flatten() {
        if let Err(reason) = check {
            add_issue(&mut issues, reason);
        }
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

/// Whether audio goes to the service while confidential processing is on. A
/// local engine the owner picked keeps it here, whatever the flag says.
pub fn confidential_audio_enabled(config: &Map<String, Value>) -> bool {
    if solstone_core_system::stt_backend_choice::local_stt_engine_chosen(config) {
        return false;
    }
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
        Some("attestation_expired") | Some("brain_record_stale") => Some("stale"),
        _ => None,
    }
}

pub fn confidential_attestation(
    inspection: &BrainInspection,
    spp_configured: bool,
    transcription: Option<&ApplicableTranscriptionVerification>,
    now: Timestamp,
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
    let check = saved_check_at(component, now);
    let reason = check.err().flatten();
    let observed = component.get("observed_at").cloned().unwrap_or(Value::Null);
    let expires = component.get("expires_at").cloned().unwrap_or(Value::Null);
    let state = match attestation_state_for_reason(check.is_ok(), reason) {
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
    use jiff::SignedDuration;
    use solstone_core_brain::{BeginPrerequisiteRenewal, brain_reason_text};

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

    fn clock() -> Timestamp {
        "2026-03-01T12:00:00Z".parse().unwrap()
    }

    fn passed(observed: Timestamp, expires: Timestamp) -> Value {
        json!({
            "status": "ok",
            "observed_at": solstone_core_time::utc_rfc3339(observed),
            "expires_at": solstone_core_time::utc_rfc3339(expires),
        })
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
            record_is_of_choice: true,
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
            confidential_attestation(
                &inspection("spp", "ready", None, None),
                false,
                None,
                clock(),
            ),
            "off",
            Some("confidential_not_configured"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_inactive_branch() {
        assert_branch(
            confidential_attestation(
                &inspection("byo-cloud", "ready", None, None),
                true,
                None,
                clock(),
            ),
            "inactive",
            Some("confidential_not_active"),
            false,
            false,
        );
    }
    #[test]
    fn attestation_checking_branch() {
        assert_branch(
            confidential_attestation(
                &inspection("spp", "checking", None, None),
                true,
                None,
                clock(),
            ),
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
                clock(),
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
            confidential_attestation(
                &inspection("spp", "unhealthy", Some("x"), None),
                true,
                None,
                clock(),
            ),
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
                    Some(passed(clock(), clock() + SignedDuration::from_mins(10))),
                ),
                true,
                None,
                clock(),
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
                clock(),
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
                    clock(),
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
                clock(),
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
                clock(),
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
                clock(),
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
                clock(),
            ),
            "stale",
            Some("other"),
            false,
            false,
        );
    }

    fn selected_confidential() -> (tempfile::TempDir, Map<String, Value>) {
        let mut config = configured_confidential();
        config["services"]["confidential"]["credential_fingerprint_sha256"] =
            json!("cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a");
        let (journal, config) = journal_with(&config);
        solstone_core_brain::generate_fingerprint_key(journal.path()).unwrap();
        (journal, config)
    }

    /// When the service check made at `clock()` runs out, a day before the rest.
    fn service_expiry() -> Timestamp {
        clock() + SignedDuration::from_mins(10)
    }

    fn answer_expiry() -> Timestamp {
        clock() + SignedDuration::from_hours(26)
    }

    /// A full check that passed at `clock()`, and the record it saved.
    fn fully_checked() -> (tempfile::TempDir, Map<String, Value>, Value) {
        let (journal, config) = selected_confidential();
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), clock(), None, None, false, None)
                .unwrap()
                .unwrap();
        let record = solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({
                "configuration": passed(clock(), answer_expiry()),
                "lane_prerequisites": passed(clock(), service_expiry()),
                "generate": passed(clock(), answer_expiry()),
            }),
            clock(),
            None,
        )
        .unwrap();
        (journal, config, record)
    }

    fn viewed(journal: &Path, config: &Map<String, Value>, now: Timestamp) -> Value {
        presentation_on(journal, config, true, true, ENGLISH, now)
    }

    fn assert_overall(view: &Value, state: &str, reason: Option<&str>) {
        assert_eq!(view["brain"]["state"], state, "{view}");
        assert_eq!(view["brain"]["reason_code"], json!(reason), "{view}");
    }

    #[test]
    fn a_service_check_counts_until_the_moment_it_expires() {
        let (journal, config, record) = fully_checked();
        let service = &record["evidence"]["lane_prerequisites"];

        let before = viewed(
            journal.path(),
            &config,
            service_expiry() - SignedDuration::from_secs(1),
        );
        assert_overall(&before, "ready", None);
        assert_eq!(
            before["spp_readiness"],
            json!({"generate_ready": true, "issues": []})
        );
        assert_eq!(
            before["confidential_attestation"],
            json!({
                "state": "verified",
                "reason": null,
                "observed_at": service["observed_at"],
                "expires_at": service["expires_at"],
            })
        );

        let after = viewed(journal.path(), &config, service_expiry());
        assert_overall(&after, "unknown", Some("brain_record_stale"));
        assert_eq!(
            after["spp_readiness"],
            json!({"generate_ready": false, "issues": ["brain_record_stale"]})
        );
        assert_eq!(
            after["confidential_attestation"],
            json!({
                "state": "stale",
                "reason": "brain_record_stale",
                "observed_at": service["observed_at"],
                "expires_at": service["expires_at"],
            })
        );
    }

    #[test]
    fn a_renewed_service_check_does_not_renew_an_expired_answer_check() {
        let (journal, config, _) = fully_checked();
        let renewed = answer_expiry() - SignedDuration::from_mins(5);
        let permit = match solstone_core_brain::begin_prerequisite_renewal(
            journal.path(),
            renewed,
            None,
            None,
            None,
        ) {
            BeginPrerequisiteRenewal::Started(permit) => permit,
            other => panic!("expected a renewal, got {other:?}"),
        };
        solstone_core_brain::finish_prerequisite_renewal(
            journal.path(),
            permit,
            passed(renewed, renewed + SignedDuration::from_mins(10)),
            renewed,
            None,
        )
        .unwrap();

        let view = viewed(journal.path(), &config, answer_expiry());
        assert_eq!(view["confidential_attestation"]["state"], "verified");
        assert_eq!(
            view["spp_readiness"],
            json!({"generate_ready": false, "issues": ["brain_record_stale"]})
        );
    }

    #[test]
    fn an_answer_failure_stays_the_reason_after_the_service_check_expires() {
        let (journal, config, record) = fully_checked();
        let saved = solstone_core_brain::record_runtime_failure(
            journal.path(),
            "provider_unavailable",
            "generate",
            record["fingerprint_sha256"].as_str().unwrap(),
            Map::new(),
            clock() + SignedDuration::from_mins(5),
            None,
        );
        assert!(saved.accepted, "{:?}", saved.rejected_reason);

        let view = viewed(journal.path(), &config, service_expiry());
        assert_eq!(view["brain"]["reason_code"], "provider_unavailable");
        assert_eq!(
            view["spp_readiness"],
            json!({
                "generate_ready": false,
                "issues": ["provider_unavailable", "brain_record_stale"],
            })
        );
        let attestation = &view["confidential_attestation"];
        assert_eq!(attestation["state"], "stale");
        assert_eq!(attestation["reason"], "brain_record_stale");
        for time in ["observed_at", "expires_at"] {
            assert_eq!(
                attestation[time],
                record["evidence"]["lane_prerequisites"][time]
            );
        }
    }

    #[test]
    fn a_record_that_cannot_be_used_gives_its_own_reason_after_the_expiry() {
        let (journal, config, _) = fully_checked();
        let assert_reason = |config: &Map<String, Value>, reason: &str| {
            let view = viewed(journal.path(), config, service_expiry());
            assert_eq!(
                view["confidential_attestation"],
                json!({"state": "stale", "reason": reason, "observed_at": null, "expires_at": null})
            );
            assert_eq!(
                view["spp_readiness"],
                json!({"generate_ready": false, "issues": [reason]})
            );
        };

        let mut other_model = config.clone();
        other_model["services"]["confidential"]["served_model_id"] = json!("other-model");
        other_model["providers"]["local"]["served_model_id"] = json!("other-model");
        other_model["providers"]["active"]["model"] = json!("other-model");
        assert_reason(&other_model, "brain_config_changed");

        let record = solstone_core_brain::brain_state_path(journal.path());
        std::fs::write(&record, "{").unwrap();
        assert_reason(&config, "brain_record_invalid");
        std::fs::remove_file(&record).unwrap();
        assert_reason(&config, "brain_record_missing");
    }

    #[test]
    fn a_late_proof_stays_a_refusal_whatever_the_status_says() {
        let (journal, config) = selected_confidential();
        solstone_core_brain::record_confidential_attestation_refusal(
            journal.path(),
            &config,
            "proof_http_timeout",
        );
        let view = viewed(
            journal.path(),
            &config,
            Timestamp::now() + SignedDuration::from_secs(1),
        );
        assert_eq!(view["confidential_attestation"]["state"], "failed");
        assert_eq!(
            view["confidential_attestation"]["reason"],
            "attestation_rejected"
        );
        assert_eq!(view["brain"]["reason_code"], "attestation_rejected");
        assert_eq!(
            view["brain"]["reason_text"],
            brain_reason_text(Some("attestation_not_verified"))
        );
    }

    fn checked(journal: &Path, config: &Value, status: &str, at: Timestamp) {
        let path = journal.join("config/journal.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, config.to_string()).unwrap();
        let permit = solstone_core_brain::begin_refresh(journal, at, None, None, false, None)
            .unwrap()
            .expect("a check starts");
        let ok = json!({
            "status": "ok",
            "observed_at": solstone_core_time::utc_rfc3339(at),
            "expires_at": solstone_core_time::utc_rfc3339(at + SignedDuration::from_hours(2)),
        });
        let generate = if status == "ok" {
            ok.clone()
        } else {
            json!({
                "status": status,
                "observed_at": solstone_core_time::utc_rfc3339(at),
                "reason_code": "provider_response_invalid",
            })
        };
        solstone_core_brain::finish_refresh(
            journal,
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": generate}),
            at,
            None,
        )
        .unwrap();
    }

    fn confidential_config(prior_active: Value) -> Value {
        json!({
            "env": {"ANTHROPIC_API_KEY": "synthetic"},
            "providers": {
                "active": {"provider": "local", "model": "local/qwen3.5-4b"},
                "local": {
                    "endpoint_url": "https://service.example",
                    "served_model_id": "service-model",
                    "credential": "synthetic",
                },
            },
            "services": {"confidential": {
                "endpoint_url": "https://service.example",
                "served_model_id": "service-model",
                "credential_fingerprint_sha256": format!(
                    "{:x}",
                    <sha2::Sha256 as sha2::Digest>::digest(b"synthetic")
                ),
                "prior_active": prior_active,
            }},
        })
    }

    #[test]
    fn turning_confidential_off_shows_the_choice_left_and_none_of_its_check() {
        let at: Timestamp = "2026-04-10T12:00:00Z".parse().unwrap();
        let now = at + SignedDuration::from_mins(5);
        let cloud = json!({"provider": "anthropic", "model": "claude-example"});
        for status in ["ok", "failed"] {
            for (prior, lane, state, reason) in [
                (Value::Null, "none", "blocked", "thinking_engine_not_chosen"),
                (
                    cloud.clone(),
                    "byo-cloud",
                    "unknown",
                    "brain_config_changed",
                ),
            ] {
                let journal = tempfile::tempdir().unwrap();
                checked(journal.path(), &confidential_config(prior), status, at);
                let show = || {
                    let config = crate::read_config(journal.path()).unwrap();
                    presentation_at(journal.path(), &config, false, ENGLISH, now)
                };
                let on = show();
                assert_eq!(on["spp_active"], true, "{on}");
                assert_eq!(on["brain"]["evidence"]["age_seconds"], 300, "{on}");
                assert_eq!(on["brain"]["components"]["generate"]["status"], status);

                crate::confidential::disable_confidential(journal.path()).unwrap();
                let off = show();
                let brain = &off["brain"];
                assert_eq!(brain["identity"]["lane"], lane, "{off}");
                assert_ne!(brain["identity"]["model"], "service-model", "{off}");
                assert_eq!(brain["state"], state, "{off}");
                assert_eq!(brain["reason_code"], reason, "{off}");
                assert_eq!(brain["evidence"]["observed_at"], Value::Null, "{off}");
                assert_eq!(brain["evidence"]["age_text"], Value::Null, "{off}");
                assert_ne!(brain["failing_component"], "generate", "{off}");
                assert_eq!(brain["components"]["generate"]["status"], Value::Null);
                assert_eq!(off["spp_active"], false, "{off}");
                assert_eq!(off["spp_readiness"]["generate_ready"], false, "{off}");
                assert_eq!(off["spp_readiness"]["issues"], json!([reason]), "{off}");
            }
        }
    }

    #[test]
    fn choosing_local_takes_no_readiness_from_the_confidential_check() {
        let at = Timestamp::now();
        let journal = tempfile::tempdir().unwrap();
        checked(journal.path(), &confidential_config(Value::Null), "ok", at);
        let local = |config: &Value| {
            crate::providers::local_status_only(
                journal.path(),
                config.as_object().unwrap(),
                Value::Null,
                ENGLISH,
            )
        };
        let on = local(&confidential_config(Value::Null));
        assert_eq!(on["generate_ready"], true, "{on}");
        let chosen = local(&json!({"providers": {
            "active": {"provider": "local", "model": "local/qwen3.5-4b"},
        }}));
        assert_eq!(chosen["selected"], true, "{chosen}");
        assert_eq!(chosen["configured"], false, "{chosen}");
        assert_eq!(chosen["generate_ready"], false, "{chosen}");
    }
}

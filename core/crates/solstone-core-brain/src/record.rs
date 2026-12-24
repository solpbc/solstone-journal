// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fmt;

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::fixture::local_contract;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub path: String,
    pub reason: String,
    pub(crate) reason_id: Option<&'static str>,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.path, self.reason)
    }
}

impl ValidationError {
    pub fn render(&self, locale: &str) -> String {
        let reason = self
            .reason_id
            .map(|id| solstone_core_cli_copy::render_for(locale, id, &[]));
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.brain.validation.detail",
            [
                ("field", &self.path),
                ("reason", &reason.as_ref().unwrap_or(&self.reason)),
            ],
        )
    }
}

impl std::error::Error for ValidationError {}

#[derive(Debug, Clone, PartialEq)]
pub struct BrainStateRecord {
    pub schema_version: u64,
    pub revision: u64,
    pub updated_at: Timestamp,
    pub aggregate_state: String,
    pub reason_code: Option<String>,
    pub active_lane: String,
    pub active_provider: Option<String>,
    pub active_model: Option<String>,
    pub fingerprint_sha256: Option<String>,
    pub evidence: BTreeMap<String, Option<EvidenceComponent>>,
    pub checking: Option<Checking>,
    pub runtime_failure_marker: Option<RuntimeFailureMarker>,
    pub credential_holds: BTreeMap<String, CredentialRejectionHold>,
    pub credential_observations: BTreeMap<String, CredentialObservation>,
    pub diagnostic: BTreeMap<String, String>,
}

/// Model-independent authority carried through every Brain record rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRejectionHold {
    pub credential_hmac: String,
    pub marker_id: String,
}

/// Latest successfully settled credential-valid observation for one provider.
/// This is model-independent authority, not general Brain evidence or history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialObservation {
    pub credential_hmac: String,
    pub observation_id: String,
}

pub(crate) fn parse_credential_observations(
    value: Option<&Value>,
) -> Result<BTreeMap<String, CredentialObservation>, ValidationError> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let object = value.as_object().ok_or_else(|| {
        failure(
            "credential_observations",
            "journal.cli.brain.validation.must.be.an.object",
        )
    })?;
    let providers = ["openai", "anthropic", "google", "local"].map(str::to_owned);
    closed(object, &providers, "credential_observations.")?;
    let fields = ["binding_version", "credential_hmac", "observation_id"].map(str::to_owned);
    object
        .iter()
        .map(|(provider, value)| {
            let path = format!("credential_observations.{provider}");
            let entry = value
                .as_object()
                .ok_or_else(|| failure(&path, "journal.cli.brain.validation.must.be.an.object"))?;
            closed(entry, &fields, &format!("{path}."))?;
            if entry.get("binding_version").and_then(Value::as_u64)
                != Some(crate::CREDENTIAL_BINDING_VERSION as u64)
            {
                return Err(failure(
                    &format!("{path}.binding_version"),
                    "journal.cli.brain.validation.unsupported.binding.version",
                ));
            }
            let digest = |name| {
                entry
                    .get(name)
                    .and_then(Value::as_str)
                    .filter(|value| is_sha256(value))
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        failure(
                            &format!("{path}.{name}"),
                            "journal.cli.brain.validation.must.be.a.sha256.hex.digest",
                        )
                    })
            };
            Ok((
                provider.clone(),
                CredentialObservation {
                    credential_hmac: digest("credential_hmac")?,
                    observation_id: digest("observation_id")?,
                },
            ))
        })
        .collect()
}

/// Parse authoritative holds independently of derived evidence. Repairing an
/// invalid evidence/checking record must not discard valid hold authority.
pub(crate) fn parse_credential_holds(
    value: Option<&Value>,
) -> Result<BTreeMap<String, CredentialRejectionHold>, ValidationError> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let object = value.as_object().ok_or_else(|| {
        failure(
            "credential_holds",
            "journal.cli.brain.validation.must.be.an.object",
        )
    })?;
    let providers = ["openai", "anthropic", "google", "local"].map(str::to_owned);
    closed(object, &providers, "credential_holds.")?;
    let fields = [
        "binding_version",
        "credential_hmac",
        "marker_id",
        "reason_code",
    ]
    .map(str::to_owned);
    object
        .iter()
        .map(|(provider, value)| {
            let path = format!("credential_holds.{provider}");
            let entry = value
                .as_object()
                .ok_or_else(|| failure(&path, "journal.cli.brain.validation.must.be.an.object"))?;
            closed(entry, &fields, &format!("{path}."))?;
            if entry.get("binding_version").and_then(Value::as_u64)
                != Some(crate::CREDENTIAL_BINDING_VERSION as u64)
            {
                return Err(failure(
                    &format!("{path}.binding_version"),
                    "journal.cli.brain.validation.unsupported.binding.version",
                ));
            }
            if entry.get("reason_code").and_then(Value::as_str) != Some("provider_key_invalid") {
                return Err(failure(
                    &format!("{path}.reason_code"),
                    "journal.cli.brain.validation.must.be.provider.key.invalid",
                ));
            }
            let digest = |name| {
                entry
                    .get(name)
                    .and_then(Value::as_str)
                    .filter(|value| is_sha256(value))
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        failure(
                            &format!("{path}.{name}"),
                            "journal.cli.brain.validation.must.be.a.sha256.hex.digest",
                        )
                    })
            };
            Ok((
                provider.clone(),
                CredentialRejectionHold {
                    credential_hmac: digest("credential_hmac")?,
                    marker_id: digest("marker_id")?,
                },
            ))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvidenceComponent {
    pub status: String,
    pub observed_at: Timestamp,
    pub reason: Option<String>,
    pub expires_at: Option<Timestamp>,
    pub diagnostic: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Checking {
    pub started_at: Timestamp,
    pub expires_at: Timestamp,
    pub checking_revision: i64,
    pub fingerprint_sha256: Option<String>,
    pub run_id: String,
    pub runtime_failure_marker_seen: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeFailureMarker {
    pub marker_id: String,
    pub revision: i64,
    pub recorded_at: Timestamp,
    pub reason: String,
}

pub fn validate_brain_state_record(
    value: &Value,
    now: Timestamp,
) -> Result<BrainStateRecord, ValidationError> {
    let object = match value.as_object() {
        Some(object) => object,
        None => match value.as_array() {
            Some(values) => {
                let mut unknown = values.iter().filter_map(Value::as_str).collect::<Vec<_>>();
                unknown.sort_unstable();
                return unknown
                    .first()
                    .map(|key| failure(key, "journal.cli.brain.validation.unknown.top.level.field"))
                    .map_or_else(
                        || {
                            Err(failure(
                                "record",
                                "journal.cli.brain.validation.must.be.an.object",
                            ))
                        },
                        Err,
                    );
            }
            None => {
                return Err(failure(
                    "record",
                    "journal.cli.brain.validation.must.be.an.object",
                ));
            }
        },
    };
    let vocabulary = &local_contract().brain_state;
    closed(object, &vocabulary.record_fields.top_level, "")?;

    let schema_version = required_u64(object, "schema_version")?;
    if schema_version != vocabulary.schema_version {
        return Err(failure(
            "schema_version",
            "journal.cli.brain.validation.unsupported.schema.version",
        ));
    }
    let revision = required_u64(object, "revision")?;
    let updated_at = required_time(object, "updated_at", now)?;
    let aggregate_state = required_known(object, "aggregate_state", &vocabulary.aggregate_states)?;
    let reason_code = optional_known(object, "reason_code", &vocabulary.reason_codes)?;
    let active_lane = required_known(object, "active_lane", &vocabulary.lanes)?;
    let active_provider = optional_string(object, "active_provider")?;
    let active_model = optional_string(object, "active_model")?;
    let fingerprint_sha256 = optional_string(object, "fingerprint_sha256")?;
    if let Some(fingerprint) = &fingerprint_sha256
        && !is_sha256(fingerprint)
    {
        return Err(failure(
            "fingerprint_sha256",
            "journal.cli.brain.validation.must.be.a.sha256.hex.digest",
        ));
    }
    let diagnostic = diagnostic(
        object.get("diagnostic"),
        "diagnostic",
        reason_code.as_deref(),
    )?;
    let evidence = parse_evidence(object.get("evidence"), now)?;
    let checking = match object.get("checking") {
        None | Some(Value::Null) => None,
        Some(value) => Some(parse_checking(value, now)?),
    };
    let runtime_failure_marker = match object.get("runtime_failure_marker") {
        None | Some(Value::Null) => None,
        Some(value) => Some(parse_runtime_failure_marker(value, now)?),
    };
    let credential_holds = parse_credential_holds(object.get("credential_holds"))?;
    let credential_observations =
        parse_credential_observations(object.get("credential_observations"))?;

    if aggregate_state == "ready" && reason_code.is_some() {
        return Err(failure(
            "reason_code",
            "journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready",
        ));
    }
    if aggregate_state != "ready" {
        let reason = reason_code.as_deref().ok_or_else(|| {
            failure(
                "reason_code",
                "journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready",
            )
        })?;
        if vocabulary.reason_to_aggregate.get(reason) != Some(&aggregate_state) {
            return Err(failure(
                "reason_code",
                "journal.cli.brain.validation.does.not.match.aggregate.state",
            ));
        }
    }
    if (aggregate_state == "checking") != checking.is_some() {
        return Err(failure(
            "checking",
            "journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker",
        ));
    }
    if let Some(marker) = &runtime_failure_marker
        && vocabulary
            .projection_only_reason_codes
            .iter()
            .any(|reason| reason == &marker.reason)
    {
        return Err(failure(
            "runtime_failure_marker.reason_code",
            "journal.cli.brain.validation.must.be.evidence.recordable",
        ));
    }

    let record = BrainStateRecord {
        schema_version,
        revision,
        updated_at,
        aggregate_state,
        reason_code,
        active_lane,
        active_provider,
        active_model,
        fingerprint_sha256,
        evidence,
        checking,
        runtime_failure_marker,
        credential_holds,
        credential_observations,
        diagnostic,
    };
    validate_reduction(&record)?;
    Ok(record)
}

/// Why the answer check was skipped: the reason of the first check before it
/// that didn't pass. A skipped answer check always repeats this reason.
pub(crate) fn skipped_generate_reason(evidence: &Map<String, Value>) -> Option<&str> {
    ["configuration", "lane_prerequisites"]
        .into_iter()
        .filter_map(|name| evidence.get(name))
        .filter(|check| check.get("status").and_then(Value::as_str) != Some("ok"))
        .find_map(|check| check.get("reason_code").and_then(Value::as_str))
}

pub(crate) fn parse_evidence(
    value: Option<&Value>,
    now: Timestamp,
) -> Result<BTreeMap<String, Option<EvidenceComponent>>, ValidationError> {
    let vocabulary = &local_contract().brain_state;
    let object = value
        .and_then(Value::as_object)
        .ok_or_else(|| failure("evidence", "journal.cli.brain.validation.must.be.an.object"))?;
    closed(object, &vocabulary.record_fields.evidence, "evidence.")?;
    let mut result = BTreeMap::new();
    for component in &vocabulary.record_fields.evidence {
        let parsed = match object.get(component) {
            None | Some(Value::Null) => None,
            Some(value) => Some(parse_component(component, value, now)?),
        };
        result.insert(component.clone(), parsed);
    }
    let causal_reason = skipped_generate_reason(object);
    for name in ["generate"] {
        if let Some(component) = result.get(name).and_then(Option::as_ref)
            && component.status == "not_attempted"
        {
            let reason = causal_reason.ok_or_else(|| {
                failure(
                    &format!("evidence.{name}.status"),
                    "journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite",
                )
            })?;
            if component.reason.as_deref() != Some(reason) {
                return Err(failure(
                    &format!("evidence.{name}.reason_code"),
                    "journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason",
                ));
            }
        }
    }
    for name in ["configuration", "lane_prerequisites"] {
        if result
            .get(name)
            .and_then(Option::as_ref)
            .is_some_and(|component| component.status == "not_attempted")
        {
            return Err(failure(
                &format!("evidence.{name}.status"),
                "journal.cli.brain.validation.not.attempted.is.only.valid.for.generate",
            ));
        }
    }
    Ok(result)
}

/// Validate the four-component refresh probe payload before its permit is consumed.
///
/// The session transport needs this separate from full-record validation: it must
/// reject a malformed probe while it can still abandon the live refresh permit.
pub fn validate_refresh_probe_outcome(
    value: &Value,
    now: Timestamp,
) -> Result<(), ValidationError> {
    parse_evidence(Some(value), now).map(|_| ())
}

/// Whether a reason is admitted for one evidence component by the frozen
/// brain-state contract.
pub fn is_valid_evidence_reason(component: &str, reason: &str) -> bool {
    local_contract()
        .brain_state
        .evidence_reason_codes
        .get(component)
        .is_some_and(|reasons| reasons.iter().any(|candidate| candidate == reason))
}

pub fn valid_spp_reason(raw: &str) -> &'static str {
    let reason = spp_reason(raw);
    if is_valid_evidence_reason("lane_prerequisites", reason) {
        reason
    } else {
        "attestation_rejected"
    }
}

/// Closed diagnostic details admitted by the brain-state contract.
pub fn spp_reason_diagnostic(raw: &str) -> Map<String, Value> {
    let mut diagnostic = Map::new();
    let schema = local_contract()
        .brain_state
        .diagnostic_metadata_schemas
        .get(spp_reason(raw));
    if schema
        .and_then(|schema| schema.get("verification_reason"))
        .is_some_and(|reasons| reasons.iter().any(|reason| reason == raw))
    {
        diagnostic.insert(
            "verification_reason".to_owned(),
            Value::String(raw.to_owned()),
        );
    }
    let Some(register) = raw
        .strip_prefix("pcr_")
        .and_then(|rest| rest.strip_suffix("_mismatch"))
    else {
        return diagnostic;
    };
    let named = schema
        .and_then(|schema| schema.get("register"))
        .is_some_and(|registers| registers.iter().any(|candidate| candidate == register));
    if named {
        diagnostic.insert("register".to_owned(), Value::String(register.to_owned()));
    }
    diagnostic
}

fn spp_reason(raw: &str) -> &'static str {
    match raw {
        "gateway_unreachable" | "online_check_unreachable" | "attestation_not_verified" => {
            "attestation_not_verified"
        }
        "nvattest_platform_unsupported" => "nvattest_platform_unsupported",
        "nvattest_unavailable" => "nvattest_unavailable",
        "nvattest_integrity_failed" => "nvattest_integrity_failed",
        "tls_handshake_failed"
        | "proof_http_failed"
        | "attestation_failed"
        | "certificate_invalid"
        | "certificate_extension_missing"
        | "certificate_extension_not_critical"
        | "certificate_extension_invalid"
        | "certificate_evidence_invalid"
        | "nonce_mismatch"
        | "pcr_pin_mismatch"
        | "id_key_pin_mismatch"
        | "spki_mismatch"
        | "cpu_verification_failed"
        | "gpu_nonce_mismatch"
        | "gpu_appraisal_failed"
        | "composite_appraisal_failed"
        | "exporter_proof_invalid"
        | "exporter_mismatch"
        | "exporter_quote_failed"
        | "endpoint_invalid"
        | "certificate_too_large"
        | "certificate_extension_duplicated"
        | "certificate_status_proofs_invalid"
        | "gpu_status_profile_missing"
        | "gpu_status_proofs_missing"
        | "status_deadline_insufficient"
        | "status_deadline_passed"
        | "unexpected_error" => "attestation_rejected",
        _ => "attestation_rejected",
    }
}

/// A passing check counts until the moment it expires.
fn pass_ran_out(expires_at: Timestamp, now: Timestamp) -> bool {
    expires_at <= now
}

/// What one saved check says at `now`. A pass that ran out, or whose expiry
/// can't be read, is `brain_record_stale`. Any other check gives its own reason.
pub fn saved_check_at(check: &Value, now: Timestamp) -> Result<(), Option<&str>> {
    let text = |key: &str| check.get(key).and_then(Value::as_str);
    if text("status") != Some("ok") {
        return Err(text("reason_code"));
    }
    let stands = text("expires_at")
        .and_then(|value| solstone_core_time::parse_rfc3339(value).ok())
        .is_some_and(|expires_at| !pass_ran_out(expires_at.timestamp(), now));
    if stands {
        Ok(())
    } else {
        Err(Some("brain_record_stale"))
    }
}

/// Construct a validated failed evidence component from the shared contract.
pub fn evidence_component_for_reason(
    component: &str,
    reason: &str,
    diagnostic: Map<String, Value>,
    now: Timestamp,
) -> Result<Value, ValidationError> {
    let status = component_status_for_reason(reason)?;
    let value = json!({
        "status": status,
        "observed_at": solstone_core_time::utc_rfc3339(now),
        "reason_code": reason,
        "diagnostic": diagnostic,
    });
    parse_component(component, &value, now)?;
    Ok(value)
}

pub(crate) fn parse_component(
    component: &str,
    value: &Value,
    now: Timestamp,
) -> Result<EvidenceComponent, ValidationError> {
    let vocabulary = &local_contract().brain_state;
    let path = format!("evidence.{component}");
    let object = value
        .as_object()
        .ok_or_else(|| failure(&path, "journal.cli.brain.validation.must.be.an.object"))?;
    closed(
        object,
        &vocabulary.record_fields.component,
        &format!("{path}."),
    )?;
    let status = required_known(object, "status", &vocabulary.component_statuses)
        .map_err(|error| prefix_error(error, &path))?;
    let observed_at =
        required_time(object, "observed_at", now).map_err(|error| prefix_error(error, &path))?;
    let reason = optional_known(object, "reason_code", &vocabulary.reason_codes)
        .map_err(|error| prefix_error(error, &path))?;
    let expires_at =
        optional_time(object, "expires_at", now).map_err(|error| prefix_error(error, &path))?;
    if status == "ok" && reason.is_some() {
        return Err(failure(
            &format!("{path}.reason_code"),
            "journal.cli.brain.validation.ok.evidence.requires.null.reason",
        ));
    }
    if status != "ok" && reason.is_none() {
        return Err(failure(
            &format!("{path}.reason_code"),
            "journal.cli.brain.validation.non.ok.evidence.requires.reason",
        ));
    }
    if status != "ok" && status != "not_attempted" {
        let allowed = vocabulary
            .evidence_reason_codes
            .get(component)
            .expect("fixture contains each evidence component");
        let reason = reason.as_deref().expect("checked above");
        if !allowed.iter().any(|candidate| candidate == reason) {
            return Err(failure(
                &format!("{path}.reason_code"),
                "journal.cli.brain.validation.reason.not.allowed.for.evidence.component",
            ));
        }
        let expected = component_status_for_reason(reason)?;
        if status != expected {
            return Err(failure(
                &format!("{path}.status"),
                "journal.cli.brain.validation.component.status.does.not.match.reason.aggregate",
            ));
        }
    }
    let diagnostic = diagnostic(
        object.get("diagnostic"),
        &format!("{path}.diagnostic"),
        reason.as_deref(),
    )?;
    if status == "ok" && expires_at.is_none() {
        return Err(failure(
            &format!("{path}.expires_at"),
            "journal.cli.brain.validation.is.required.when.status.is.ok",
        ));
    }
    Ok(EvidenceComponent {
        status,
        observed_at,
        reason,
        expires_at,
        diagnostic,
    })
}

pub(crate) fn parse_checking(value: &Value, now: Timestamp) -> Result<Checking, ValidationError> {
    let vocabulary = &local_contract().brain_state;
    let object = value
        .as_object()
        .ok_or_else(|| failure("checking", "journal.cli.brain.validation.must.be.an.object"))?;
    closed(object, &vocabulary.record_fields.checking, "checking.")?;
    Ok(Checking {
        started_at: required_time(object, "started_at", now)
            .map_err(|error| prefix_error(error, "checking"))?,
        expires_at: required_time(object, "expires_at", now)
            .map_err(|error| prefix_error(error, "checking"))?,
        checking_revision: required_i64(object, "checking_revision")
            .map_err(|error| prefix_error(error, "checking"))?,
        fingerprint_sha256: optional_sha256(object, "fingerprint_sha256")
            .map_err(|error| prefix_error(error, "checking"))?,
        run_id: required_nonempty_string(object, "run_id")
            .map_err(|error| prefix_error(error, "checking"))?,
        runtime_failure_marker_seen: optional_string(object, "runtime_failure_marker_seen")
            .map_err(|error| prefix_error(error, "checking"))?,
    })
}

pub(crate) fn parse_runtime_failure_marker(
    value: &Value,
    now: Timestamp,
) -> Result<RuntimeFailureMarker, ValidationError> {
    let vocabulary = &local_contract().brain_state;
    let object = value.as_object().ok_or_else(|| {
        failure(
            "runtime_failure_marker",
            "journal.cli.brain.validation.must.be.an.object",
        )
    })?;
    closed(
        object,
        &vocabulary.record_fields.runtime_failure_marker,
        "runtime_failure_marker.",
    )?;
    Ok(RuntimeFailureMarker {
        marker_id: required_nonempty_string(object, "marker_id")
            .map_err(|error| prefix_error(error, "runtime_failure_marker"))?,
        revision: required_i64(object, "revision")
            .map_err(|error| prefix_error(error, "runtime_failure_marker"))?,
        recorded_at: required_time(object, "recorded_at", now)
            .map_err(|error| prefix_error(error, "runtime_failure_marker"))?,
        reason: required_known(
            object,
            "reason_code",
            &vocabulary
                .evidence_reason_codes
                .values()
                .flatten()
                .cloned()
                .collect::<Vec<_>>(),
        )
        .map_err(|error| prefix_error(error, "runtime_failure_marker"))?,
    })
}

fn validate_reduction(record: &BrainStateRecord) -> Result<(), ValidationError> {
    let (aggregate, reason) = reduce_evidence(record, record.updated_at, true);
    if reason.as_deref() == Some("brain_record_invalid") {
        return Err(failure(
            "evidence",
            "journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause",
        ));
    }
    if record.aggregate_state != aggregate || record.reason_code.as_deref() != reason.as_deref() {
        return Err(failure(
            "aggregate_state",
            "journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence",
        ));
    }
    Ok(())
}

pub(crate) fn reduce_evidence(
    record: &BrainStateRecord,
    now: Timestamp,
    refresh_permit_active: bool,
) -> (String, Option<String>) {
    reduce_evidence_with_runtime(record, now, refresh_permit_active, None)
}

pub(crate) fn reduce_evidence_with_runtime(
    record: &BrainStateRecord,
    now: Timestamp,
    refresh_permit_active: bool,
    runtime_reason: Option<&str>,
) -> (String, Option<String>) {
    let vocabulary = &local_contract().brain_state;
    let mut candidates: Vec<(u8, usize, String)> = Vec::new();
    if runtime_failure_marker_active(record)
        && let Some(marker) = &record.runtime_failure_marker
    {
        candidates.push((0, 0, marker.reason.clone()));
    }
    if let Some(checking) = &record.checking {
        let (priority, reason) = if checking.expires_at > now && refresh_permit_active {
            (1, "brain_check_in_progress")
        } else {
            (4, "brain_check_interrupted")
        };
        candidates.push((priority, 0, reason.to_owned()));
    }
    let applicable = vocabulary
        .lane_components
        .get(&record.active_lane)
        .cloned()
        .unwrap_or_default();
    for (index, component) in vocabulary.component_order.iter().enumerate() {
        if !applicable.iter().any(|candidate| candidate == component) {
            continue;
        }
        if component == "lane_prerequisites"
            && let Some(reason) = runtime_reason
        {
            let priority = match vocabulary
                .reason_to_aggregate
                .get(reason)
                .map(String::as_str)
            {
                Some("unhealthy") => 2,
                Some("blocked") => 3,
                _ => 4,
            };
            candidates.push((priority, index, reason.to_owned()));
            continue;
        }
        let Some(component_record) = record.evidence.get(component).and_then(Option::as_ref) else {
            candidates.push((4, index, "brain_record_invalid".to_owned()));
            continue;
        };
        let reason = match component_record.status.as_str() {
            "ok" if component_record
                .expires_at
                .is_some_and(|expires| pass_ran_out(expires, now)) =>
            {
                Some((4, "brain_record_stale"))
            }
            "ok" => None,
            "not_attempted" => None,
            "failed" => component_record.reason.as_deref().map(|reason| (2, reason)),
            "blocked" => component_record.reason.as_deref().map(|reason| (3, reason)),
            _ => Some((
                4,
                component_record
                    .reason
                    .as_deref()
                    .unwrap_or("brain_record_invalid"),
            )),
        };
        if let Some((priority, reason)) = reason {
            candidates.push((priority, index, reason.to_owned()));
        }
    }
    match candidates
        .into_iter()
        .min_by_key(|candidate| (candidate.0, candidate.1))
    {
        None => ("ready".to_owned(), None),
        Some((_, _, reason)) => (
            vocabulary
                .reason_to_aggregate
                .get(&reason)
                .cloned()
                .unwrap_or_else(|| "unknown".to_owned()),
            Some(reason),
        ),
    }
}

fn runtime_failure_marker_active(record: &BrainStateRecord) -> bool {
    let Some(marker) = &record.runtime_failure_marker else {
        return false;
    };
    let Some(checking) = &record.checking else {
        return u64::try_from(marker.revision).ok() == Some(record.revision);
    };
    if checking.runtime_failure_marker_seen.as_deref() == Some(&marker.marker_id) {
        return false;
    }
    marker.revision >= checking.checking_revision || marker.recorded_at >= checking.started_at
}

fn diagnostic(
    value: Option<&Value>,
    path: &str,
    reason_code: Option<&str>,
) -> Result<BTreeMap<String, String>, ValidationError> {
    let object = match value {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(value) => value
            .as_object()
            .ok_or_else(|| failure(path, "journal.cli.brain.validation.must.be.an.object"))?,
    };
    let allowed = local_contract()
        .brain_state
        .diagnostic_metadata_schemas
        .get(reason_code.unwrap_or(""));
    for (key, value) in object {
        let allowed_values = allowed.and_then(|schema| schema.get(key)).ok_or_else(|| {
            failure(
                &format!("{path}.{key}"),
                "journal.cli.brain.validation.diagnostic.key.not.allowed",
            )
        })?;
        let value = value.as_str().ok_or_else(|| {
            failure(
                &format!("{path}.{key}"),
                "journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string",
            )
        })?;
        if !allowed_values.iter().any(|candidate| candidate == value) {
            return Err(failure(
                &format!("{path}.{key}"),
                "journal.cli.brain.validation.diagnostic.enum.value.not.allowed",
            ));
        }
    }
    Ok(object
        .iter()
        .map(|(key, value)| (key.clone(), value.as_str().expect("checked").to_owned()))
        .collect())
}

fn closed(
    object: &Map<String, Value>,
    allowed: &[String],
    prefix: &str,
) -> Result<(), ValidationError> {
    if let Some(key) = object
        .keys()
        .filter(|key| !allowed.iter().any(|candidate| candidate == *key))
        .min()
    {
        return Err(failure(
            &format!("{prefix}{key}"),
            "journal.cli.brain.validation.unknown.field",
        ));
    }
    Ok(())
}

pub(crate) fn component_status_for_reason(reason: &str) -> Result<String, ValidationError> {
    match local_contract()
        .brain_state
        .reason_to_aggregate
        .get(reason)
        .map(String::as_str)
    {
        Some("blocked") => Ok("blocked".to_owned()),
        Some("unhealthy") => Ok("failed".to_owned()),
        Some("unknown") => Ok("unknown".to_owned()),
        _ => Err(failure(
            "reason_code",
            "journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence",
        )),
    }
}

fn required_string(object: &Map<String, Value>, key: &str) -> Result<String, ValidationError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| failure(key, "journal.cli.brain.validation.must.be.a.string"))
}

fn required_nonempty_string(
    object: &Map<String, Value>,
    key: &str,
) -> Result<String, ValidationError> {
    let value = required_string(object, key)?;
    if value.is_empty() {
        return Err(failure(
            key,
            "journal.cli.brain.validation.must.be.non.empty",
        ));
    }
    Ok(value)
}

fn optional_string(
    object: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, ValidationError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(|value| Some(value.to_owned()))
            .ok_or_else(|| failure(key, "journal.cli.brain.validation.must.be.a.string.or.null")),
    }
}

fn required_u64(object: &Map<String, Value>, key: &str) -> Result<u64, ValidationError> {
    object.get(key).and_then(Value::as_u64).ok_or_else(|| {
        failure(
            key,
            "journal.cli.brain.validation.must.be.a.non.negative.integer",
        )
    })
}

fn required_i64(object: &Map<String, Value>, key: &str) -> Result<i64, ValidationError> {
    object
        .get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| failure(key, "journal.cli.brain.validation.must.be.an.integer"))
}

fn optional_sha256(
    object: &Map<String, Value>,
    key: &str,
) -> Result<Option<String>, ValidationError> {
    let value = optional_string(object, key)?;
    if value.as_deref().is_some_and(|value| !is_sha256(value)) {
        return Err(failure(
            key,
            "journal.cli.brain.validation.expected.sha256.hex.string",
        ));
    }
    Ok(value)
}

fn required_known(
    object: &Map<String, Value>,
    key: &str,
    known: &[String],
) -> Result<String, ValidationError> {
    let value = required_string(object, key)?;
    if known.iter().any(|candidate| candidate == &value) {
        Ok(value)
    } else {
        Err(failure(key, "journal.cli.brain.validation.unknown.value"))
    }
}

fn optional_known(
    object: &Map<String, Value>,
    key: &str,
    known: &[String],
) -> Result<Option<String>, ValidationError> {
    let Some(value) = optional_string(object, key)? else {
        return Ok(None);
    };
    if known.iter().any(|candidate| candidate == &value) {
        Ok(Some(value))
    } else {
        Err(failure(key, "journal.cli.brain.validation.unknown.value"))
    }
}

fn required_time(
    object: &Map<String, Value>,
    key: &str,
    now: Timestamp,
) -> Result<Timestamp, ValidationError> {
    let value = required_string(object, key)?;
    parse_time(&value, key, now)
}

fn optional_time(
    object: &Map<String, Value>,
    key: &str,
    _now: Timestamp,
) -> Result<Option<Timestamp>, ValidationError> {
    match optional_string(object, key)? {
        None => Ok(None),
        Some(value) => solstone_core_time::parse_rfc3339(&value)
            .map(|value| Some(value.timestamp()))
            .map_err(|_| {
                failure(
                    key,
                    "journal.cli.brain.validation.must.be.an.iso8601.timestamp",
                )
            }),
    }
}

fn parse_time(value: &str, path: &str, _now: Timestamp) -> Result<Timestamp, ValidationError> {
    let parsed = solstone_core_time::parse_rfc3339(value)
        .map(|value| value.timestamp())
        .map_err(|_| {
            failure(
                path,
                "journal.cli.brain.validation.must.be.an.iso8601.timestamp",
            )
        })?;
    Ok(parsed)
}

pub(crate) fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn prefix_error(error: ValidationError, prefix: &str) -> ValidationError {
    ValidationError {
        path: format!("{prefix}.{}", error.path),
        ..error
    }
}

pub(crate) fn failure(path: &str, reason_id: &'static str) -> ValidationError {
    ValidationError {
        path: path.to_owned(),
        reason: solstone_core_cli_copy::render_for(solstone_core_cli_copy::ENGLISH, reason_id, &[]),
        reason_id: Some(reason_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reducer_preserves_an_unknown_component_reason() {
        let now = Timestamp::now();
        let record = BrainStateRecord {
            schema_version: local_contract().brain_state.schema_version,
            revision: 1,
            updated_at: now,
            aggregate_state: "unknown".to_owned(),
            reason_code: Some("endpoint_configuration_incomplete".to_owned()),
            active_lane: "byo-cloud".to_owned(),
            active_provider: Some("anthropic".to_owned()),
            active_model: None,
            fingerprint_sha256: None,
            evidence: BTreeMap::from([
                (
                    "configuration".to_owned(),
                    Some(EvidenceComponent {
                        status: "unknown".to_owned(),
                        observed_at: now,
                        reason: Some("endpoint_configuration_incomplete".to_owned()),
                        expires_at: None,
                        diagnostic: BTreeMap::new(),
                    }),
                ),
                ("lane_prerequisites".to_owned(), None),
                ("generate".to_owned(), None),
            ]),
            checking: None,
            runtime_failure_marker: None,
            credential_holds: BTreeMap::new(),
            credential_observations: BTreeMap::new(),
            diagnostic: BTreeMap::new(),
        };

        let (aggregate, reason) = reduce_evidence_with_runtime(&record, now, false, None);
        assert_eq!(aggregate, "blocked");
        assert_eq!(reason.as_deref(), Some("endpoint_configuration_incomplete"));
    }

    #[test]
    fn a_register_refusal_carries_only_a_register_the_contract_names() {
        for register in [
            "4", "7", "8", "9", "11", "12", "13", "14", "15", "16", "22", "23",
        ] {
            let raw = format!("pcr_{register}_mismatch");
            assert_eq!(valid_spp_reason(&raw), "attestation_rejected");
            assert_eq!(
                spp_reason_diagnostic(&raw).get("register"),
                Some(&Value::String(register.to_owned()))
            );
        }
        for raw in [
            "pcr_0_mismatch",
            "pcr_5_mismatch",
            "pcr_pin_mismatch",
            "pcr_selection_mismatch",
            "certificate_invalid",
        ] {
            assert!(spp_reason_diagnostic(raw).is_empty(), "{raw}");
        }
    }

    #[test]
    fn owner_spp_reason_mapping_preserves_the_oracle_fallbacks() {
        assert_eq!(
            spp_reason("gateway_unreachable"),
            "attestation_not_verified"
        );
        assert_eq!(
            spp_reason("nvattest_platform_unsupported"),
            "nvattest_platform_unsupported"
        );
        assert_eq!(spp_reason("nvattest_unavailable"), "nvattest_unavailable");
        assert_eq!(
            spp_reason("nvattest_integrity_failed"),
            "nvattest_integrity_failed"
        );
        assert_eq!(
            spp_reason("online_check_unreachable"),
            "attestation_not_verified"
        );
        assert_eq!(spp_reason("certificate_invalid"), "attestation_rejected");
        assert_eq!(
            spp_reason("unrecognized-provider-reason"),
            "attestation_rejected"
        );
        assert_eq!(
            valid_spp_reason("unrecognized-provider-reason"),
            "attestation_rejected"
        );
    }
}

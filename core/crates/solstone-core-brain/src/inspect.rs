// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
#[cfg(unix)]
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
#[cfg(unix)]
use nix::errno::Errno;
#[cfg(unix)]
use nix::fcntl::{Flock, FlockArg};
use serde_json::{Map, Value};

use crate::fingerprint::{
    LaneResolution, StoredCredentialBinding, build_active_brain_fingerprint,
    classify_stored_binding, derive_active_brain_lane, endpoint_binding_parts,
    endpoint_credential_binding_hmac, managed_credential_binding_hmac,
};
use crate::fixture::local_contract;
use crate::record::{BrainStateRecord, reduce_evidence_with_runtime, validate_brain_state_record};
use crate::runtime_health::{RuntimeRecordInspection, inspect_runtime_health};

pub(crate) const FINGERPRINT_KEY_BYTES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InspectionStatus {
    Ok,
    Corrupt,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrainProjection {
    pub aggregate_state: String,
    pub reason_code: Option<String>,
    pub active_lane: Option<String>,
    pub active_provider: Option<String>,
    pub active_model: Option<String>,
    pub fingerprint_sha256: Option<String>,
    pub runtime_transition_in_progress: bool,
}

/// Read-only bundled-runtime prerequisite facts for owner orchestration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundledRuntimePrerequisiteAssessment {
    pub reason_code: Option<String>,
    pub desired_fingerprint_sha256: Option<String>,
    pub phase: Option<String>,
    pub runtime_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrainInspection {
    pub status: InspectionStatus,
    pub projection: BrainProjection,
    pub error: Option<String>,
    /// The record exactly as it was read, or `None` when there is nothing valid
    /// to carry. Deliberately the raw parsed value rather than a re-serialized
    /// view of the typed record: this is what is on disk, so it cannot drift
    /// from it, and a durable format's null-versus-absent distinctions are not
    /// re-decided by a `Serialize` impl.
    pub record: Option<Value>,
    /// Whether the check saved in `record` was made of the choice the settings
    /// name now. The reason can't tell this afterwards: two servers of the
    /// owner's own can carry the same names, and an install under way takes the
    /// place of a changed-settings reason.
    pub record_is_of_choice: bool,
}

impl BrainInspection {
    /// The saved record, for showing its result beside the current choice:
    /// nothing when it checked another one. A reader that holds the record to
    /// its own test reads `record`.
    pub fn record_of_choice(&self) -> Option<&Value> {
        self.record.as_ref().filter(|_| self.record_is_of_choice)
    }
}

pub fn brain_state_path(journal_path: &Path) -> PathBuf {
    journal_path.join(&local_contract().brain_state.paths.record)
}

pub fn brain_fingerprint_key_path(journal_path: &Path) -> PathBuf {
    journal_path.join(&local_contract().brain_state.paths.fingerprint_key)
}

pub fn brain_refresh_lease_path(journal_path: &Path) -> PathBuf {
    journal_path.join(&local_contract().brain_state.paths.refresh_lease)
}

pub fn load_existing_fingerprint_key(journal_path: &Path) -> Option<[u8; FINGERPRINT_KEY_BYTES]> {
    let bytes = fs::read(brain_fingerprint_key_path(journal_path)).ok()?;
    bytes.try_into().ok()
}

/// Whether `health/brain-fingerprint.key` can bind a credential.
///
/// `NotFound` is [`FingerprintKeyMaterial::Absent`]. Any other length or IO
/// error is [`FingerprintKeyMaterial::Unavailable`] and must not be replaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FingerprintKeyMaterial {
    Absent,
    Ready([u8; FINGERPRINT_KEY_BYTES]),
    Unavailable,
}

pub fn read_fingerprint_key_material(journal_path: &Path) -> FingerprintKeyMaterial {
    match fs::read(brain_fingerprint_key_path(journal_path)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            FingerprintKeyMaterial::Absent
        }
        Ok(bytes) => match <[u8; FINGERPRINT_KEY_BYTES]>::try_from(bytes) {
            Ok(key) => FingerprintKeyMaterial::Ready(key),
            Err(_) => FingerprintKeyMaterial::Unavailable,
        },
        Err(_) => FingerprintKeyMaterial::Unavailable,
    }
}

#[allow(dead_code)]
pub(crate) fn map_lease_probe(
    probe: solstone_core_journal_io::lease::LeaseProbe,
) -> std::io::Result<bool> {
    match probe {
        solstone_core_journal_io::lease::LeaseProbe::Active => Ok(true),
        solstone_core_journal_io::lease::LeaseProbe::Released => Ok(false),
        solstone_core_journal_io::lease::LeaseProbe::Indeterminate => {
            Err(std::io::Error::other("file lease state indeterminate"))
        }
    }
}

pub fn probe_file_lease_held(path: &Path) -> std::io::Result<bool> {
    #[cfg(not(unix))]
    {
        let file = match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        map_lease_probe(solstone_core_journal_io::lease::probe_file_lease(&file))
    }
    #[cfg(unix)]
    {
        let file = match OpenOptions::new().read(true).write(true).open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(lock) => {
                drop(lock);
                Ok(false)
            }
            Err((_file, error))
                if error == Errno::EACCES
                    || error == Errno::EAGAIN
                    || error == Errno::EWOULDBLOCK =>
            {
                Ok(true)
            }
            Err((_file, error)) => Err(std::io::Error::from_raw_os_error(error as i32)),
        }
    }
}

pub fn inspect_brain_state(
    journal_path: &Path,
    config: &Map<String, Value>,
    now: Timestamp,
) -> BrainInspection {
    inspect_brain_state_with_clock(journal_path, config, || now)
}

pub fn inspect_brain_state_with_clock(
    journal_path: &Path,
    config: &Map<String, Value>,
    clock: impl FnOnce() -> Timestamp,
) -> BrainInspection {
    let resolution = derive_active_brain_lane(config);
    let credential;
    let endpoint;
    let target = match resolution.lane.as_deref() {
        Some("byo-cloud")
            if matches!(
                resolution.provider.as_str(),
                "openai" | "anthropic" | "google"
            ) =>
        {
            credential = managed_config_credential(config, &resolution.provider);
            credential
                .as_ref()
                .map(|credential| crate::CredentialHoldTarget::Managed {
                    provider: &resolution.provider,
                    credential,
                })
        }
        Some("byo-endpoint") if resolution.provider == "local" => {
            endpoint = endpoint_binding_parts(config);
            Some(crate::CredentialHoldTarget::Endpoint {
                base_url: &endpoint.0,
                credential: &endpoint.1,
            })
        }
        _ => None,
    };
    // Retain the original root and health directory before either read. An
    // independent later open must not lend its authority to an earlier Ready
    // record from a replaced directory.
    let inputs = target.as_ref().map(|_| {
        solstone_core_journal_io::JournalRoot::open(journal_path)
            .map_err(|error| crate::WriterError::io(error.to_string()))
            .and_then(|root| {
                crate::writer::read_brain_inspection_inputs_bound(
                    std::sync::Arc::new(root),
                    journal_path,
                )
            })
    });
    let mut inspection =
        inspect_durable_brain_state_with_clock(journal_path, config, clock, inputs.as_ref());
    let Some(target) = target else {
        return inspection;
    };
    let binding = match inputs.as_ref().expect("applicable credential inputs") {
        Ok(inputs) => crate::writer::inspect_credential_binding_bound(
            inputs,
            target,
            validation_entry(config, &resolution.provider),
        ),
        Err(error) => Err(crate::WriterError::io(error.to_string())),
    };
    match binding {
        Ok(StoredCredentialBinding::Matches | StoredCredentialBinding::Corrupt) => {
            inspection.projection.aggregate_state = aggregate_for_reason("provider_key_invalid");
            inspection.projection.reason_code = Some("provider_key_invalid".to_owned());
            inspection.projection.runtime_transition_in_progress = false;
        }
        Err(_) if inspection.projection.aggregate_state == "ready" => {
            inspection.projection.aggregate_state = "unknown".to_owned();
            inspection.projection.reason_code = Some("brain_record_unavailable".to_owned());
        }
        _ => {}
    }
    inspection
}

fn inspect_durable_brain_state_with_clock(
    journal_path: &Path,
    config: &Map<String, Value>,
    clock: impl FnOnce() -> Timestamp,
    bound: Option<&Result<crate::writer::BoundBrainInspection, crate::WriterError>>,
) -> BrainInspection {
    // Sample after the read: a concurrent renewal may be newer than the time
    // at which a caller started its health-check battery.
    let state_path = brain_state_path(journal_path);
    let bytes = match bound {
        Some(Ok(inputs)) => inputs.record.clone().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "Brain record is absent")
        }),
        Some(Err(error)) => Err(std::io::Error::other(error.to_string())),
        None => fs::read(&state_path),
    };
    let now = clock();
    let (record, raw, status, record_reason, error) = match bytes {
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && (bound.is_some_and(Result::is_ok)
                    || state_path
                        .parent()
                        .is_some_and(|parent| match fs::metadata(parent) {
                            Ok(metadata) => metadata.is_dir(),
                            Err(parent_error) => {
                                parent_error.kind() == std::io::ErrorKind::NotFound
                            }
                        })) =>
        {
            (
                None,
                None,
                InspectionStatus::Unavailable,
                Some("brain_record_missing"),
                None,
            )
        }
        Err(error) => (
            None,
            None,
            InspectionStatus::Unavailable,
            Some("brain_record_unavailable"),
            Some(error.to_string()),
        ),
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes)
            .map_err(|error| error.to_string())
            .and_then(|value| {
                if !value.is_object() {
                    return Err("record: brain state must be an object".to_owned());
                }
                validate_brain_state_record(&value, now)
                    .map(|record| (record, value))
                    .map_err(|error| error.to_string())
            }) {
            Ok((record, value)) => (Some(record), Some(value), InspectionStatus::Ok, None, None),
            // A record that does not validate is not carried: half a record is
            // the state this contract exists to make unrepresentable.
            Err(error) => (
                None,
                None,
                InspectionStatus::Corrupt,
                Some("brain_record_invalid"),
                Some(error),
            ),
        },
    };
    let existing_key = || match bound {
        Some(Ok(inputs)) => match inputs.material {
            FingerprintKeyMaterial::Ready(key) => Some(key),
            _ => None,
        },
        Some(Err(_)) => None,
        None => load_existing_fingerprint_key(journal_path),
    };
    let resolution = derive_active_brain_lane(config);
    let Some(record) = record else {
        let projection = projection_without_record(
            config,
            &resolution,
            existing_key().as_ref(),
            record_reason.expect("record outcome reason"),
        );
        return inspection(status, projection, error, raw, false);
    };
    // Only a choice that can be checked has a fingerprint to compare.
    let key = resolution
        .lane
        .as_deref()
        .filter(|lane| *lane != "none")
        .and_then(|_| existing_key());
    let runtime = (resolution.lane.as_deref() == Some("bundled"))
        .then(|| inspect_runtime_health(journal_path));
    let (refresh_permit_active, lease_error) = if key.is_some() && record.checking.is_some() {
        match probe_file_lease_held(&brain_refresh_lease_path(journal_path)) {
            Ok(held) => (held, None),
            Err(error) => (false, Some(error.to_string())),
        }
    } else {
        (false, None)
    };
    let (mut projection, of_choice) = project_saved_state(
        &record,
        config,
        &resolution,
        refresh_permit_active,
        key.as_ref(),
        runtime.as_ref(),
        now,
        Some(journal_path),
    );
    if lease_error.is_some() {
        projection.aggregate_state = aggregate_for_reason("brain_check_interrupted");
        projection.reason_code = Some("brain_check_interrupted".to_owned());
        projection.runtime_transition_in_progress = false;
        return inspection(status, projection, lease_error, raw, of_choice);
    }
    // The runtime record only notices a model download on its next pass. The
    // install record knows at once, so a local model the owner just chose
    // reads as being set up from the first second, not as a fault.
    // A check recorded before the owner chose local is out of date in the
    // same second; until the queued check lands, the install is the answer.
    if projection.active_lane.as_deref() == Some("bundled")
        && matches!(
            projection.reason_code.as_deref(),
            Some("local_artifact_not_ready" | "local_runtime_not_ready" | "brain_config_changed")
        )
        && crate::runtime_health::local_install_in_flight(journal_path)
    {
        if projection.reason_code.as_deref() == Some("brain_config_changed") {
            projection.aggregate_state = aggregate_for_reason("local_artifact_not_ready");
            projection.reason_code = Some("local_artifact_not_ready".to_owned());
        }
        projection.runtime_transition_in_progress = true;
    }
    inspection(status, projection, None, raw, of_choice)
}

pub fn project_brain_state(
    record: Option<&BrainStateRecord>,
    config: &Map<String, Value>,
    refresh_permit_active: bool,
    hmac_key: Option<&[u8; 32]>,
    runtime_health: Option<&RuntimeRecordInspection>,
    now: Timestamp,
) -> BrainProjection {
    let resolution = derive_active_brain_lane(config);
    match record {
        Some(record) => {
            project_saved_state(
                record,
                config,
                &resolution,
                refresh_permit_active,
                hmac_key,
                runtime_health,
                now,
                None,
            )
            .0
        }
        None => projection_without_record(config, &resolution, hmac_key, "brain_record_missing"),
    }
}

/// Judge the current choice from the last saved check, and say whether that
/// check was made of this choice.
#[allow(clippy::too_many_arguments)]
fn project_saved_state(
    record: &BrainStateRecord,
    config: &Map<String, Value>,
    resolution: &LaneResolution,
    refresh_permit_active: bool,
    hmac_key: Option<&[u8; 32]>,
    runtime_health: Option<&RuntimeRecordInspection>,
    now: Timestamp,
    journal: Option<&Path>,
) -> (BrainProjection, bool) {
    // The choice is always the one the settings name. The record says only what
    // was checked last, and keeps its own fingerprint.
    let projected = |state: &str, reason: Option<&str>| BrainProjection {
        fingerprint_sha256: record.fingerprint_sha256.clone(),
        ..choice_projection(resolution, state, reason)
    };
    let judged = |reason: &str| projected(&aggregate_for_reason(reason), Some(reason));
    let Some(lane) = resolution.lane.as_deref() else {
        return (judged("configuration_invalid"), false);
    };
    if lane == "none" {
        if record.active_lane != "none" {
            return (judged("thinking_engine_not_chosen"), false);
        }
        let (state, reason) =
            reduce_evidence_with_runtime(record, now, refresh_permit_active, None);
        return (projected(&state, reason.as_deref()), true);
    }
    let (runtime_reason, desired) = if lane == "bundled" {
        bundled_runtime_inputs(runtime_health)
    } else {
        (None, None)
    };
    // A record of nothing chosen was made without a key, and never had a check a
    // key could vouch for.
    let key_missing = hmac_key.is_none() && record.active_lane != "none";
    // A local model that is stopped or still downloading has no fingerprint yet.
    let awaiting_target = lane == "bundled" && desired.is_none();
    let fingerprint = hmac_key.filter(|_| !awaiting_target).map(|key| {
        build_active_brain_fingerprint(config, key, desired.map(Value::String), journal)
    });
    let of_choice = match &fingerprint {
        Some(Ok(fingerprint)) => *fingerprint == record.fingerprint_sha256,
        // The computer has one local model by this name, so the names are enough.
        // A service or server of the same name can still be another one.
        None if hmac_key.is_some() => {
            record.active_lane == lane && record.active_model == resolution.model
        }
        Some(Err(_)) | None => false,
    };
    let overlay = credential_overlay(config, resolution, hmac_key);
    if overlay == CredentialOverlay::Rejected {
        return (judged("provider_key_invalid"), of_choice);
    }
    if key_missing {
        return (judged("fingerprint_key_unavailable"), of_choice);
    }
    if record_timestamp_invalid(record, now) {
        return (judged("brain_record_invalid"), of_choice);
    }
    let mut projection = match fingerprint {
        Some(Err(error)) => projected("unknown", Some(&error.0)),
        // A model newly run here is only as far along as its runtime. That says
        // more than that the check of another choice is out of date.
        _ if !of_choice => judged(
            runtime_reason
                .as_deref()
                .filter(|_| awaiting_target || record.active_lane != lane)
                .unwrap_or("brain_config_changed"),
        ),
        _ => {
            let (state, reason) = reduce_evidence_with_runtime(
                record,
                now,
                refresh_permit_active,
                runtime_reason.as_deref(),
            );
            projected(&state, reason.as_deref())
        }
    };
    if overlay == CredentialOverlay::Missing
        && (projection.aggregate_state == "ready"
            || matches!(
                projection.reason_code.as_deref(),
                None | Some("brain_config_changed")
            ))
    {
        projection = judged("provider_key_missing");
    }
    projection.runtime_transition_in_progress =
        !matches!(
            projection.reason_code.as_deref(),
            Some("brain_config_changed" | "provider_key_missing" | "provider_key_invalid")
        ) && runtime_transition_in_progress(lane, runtime_health);
    (projection, of_choice)
}

/// A state of the current choice, with nothing taken from a saved check.
fn choice_projection(
    resolution: &LaneResolution,
    aggregate_state: &str,
    reason_code: Option<&str>,
) -> BrainProjection {
    BrainProjection {
        aggregate_state: aggregate_state.to_owned(),
        reason_code: reason_code.map(str::to_owned),
        active_lane: resolution.lane.clone(),
        active_provider: Some(resolution.provider.clone()),
        active_model: resolution.model.clone(),
        fingerprint_sha256: None,
        runtime_transition_in_progress: false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CredentialOverlay {
    None,
    Rejected,
    Missing,
}

fn credential_overlay(
    config: &Map<String, Value>,
    resolution: &LaneResolution,
    hmac_key: Option<&[u8; 32]>,
) -> CredentialOverlay {
    let lane = resolution.lane.as_deref();
    let provider = resolution.provider.as_str();
    if lane == Some("spp") || provider == "chatgpt" {
        return CredentialOverlay::None;
    }
    let managed =
        lane == Some("byo-cloud") && matches!(provider, "openai" | "anthropic" | "google");
    let byo_endpoint = lane == Some("byo-endpoint") && provider == "local";
    if !managed && !byo_endpoint {
        return CredentialOverlay::None;
    }
    let (expected, credential_present) = if managed {
        match managed_config_credential(config, provider) {
            Some(secret) => (
                hmac_key.map(|key| managed_credential_binding_hmac(key, provider, &secret)),
                true,
            ),
            None => (None, false),
        }
    } else {
        let (base_url, credential) = endpoint_binding_parts(config);
        (
            hmac_key.map(|key| endpoint_credential_binding_hmac(key, &base_url, &credential)),
            !credential.is_empty(),
        )
    };
    let binding = classify_stored_binding(
        validation_entry(config, provider),
        hmac_key,
        expected.as_deref(),
    );
    if matches!(
        binding,
        StoredCredentialBinding::Matches | StoredCredentialBinding::Corrupt
    ) {
        return CredentialOverlay::Rejected;
    }
    if managed && !credential_present {
        CredentialOverlay::Missing
    } else {
        CredentialOverlay::None
    }
}

fn projection_without_record(
    config: &Map<String, Value>,
    resolution: &LaneResolution,
    hmac_key: Option<&[u8; 32]>,
    record_reason: &str,
) -> BrainProjection {
    let reason = match credential_overlay(config, resolution, hmac_key) {
        CredentialOverlay::Rejected => "provider_key_invalid",
        CredentialOverlay::Missing => "provider_key_missing",
        CredentialOverlay::None if resolution.lane.is_none() => "configuration_invalid",
        CredentialOverlay::None => record_reason,
    };
    choice_projection(resolution, &aggregate_for_reason(reason), Some(reason))
}

fn aggregate_for_reason(reason: &str) -> String {
    local_contract()
        .brain_state
        .reason_to_aggregate
        .get(reason)
        .cloned()
        .unwrap_or_else(|| "unknown".to_owned())
}

fn managed_config_credential(config: &Map<String, Value>, provider: &str) -> Option<String> {
    let env_name = local_contract()
        .brain_state
        .provider_env_by_name
        .get(provider)?;
    config
        .get("env")
        .and_then(Value::as_object)
        .and_then(|env| env.get(env_name))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn validation_entry<'a>(config: &'a Map<String, Value>, provider: &str) -> Option<&'a Value> {
    config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("key_validation"))
        .and_then(Value::as_object)
        .and_then(|entries| entries.get(provider))
}

/// Read the bundled runtime health record for a prerequisite probe.
///
/// The result deliberately preserves the runtime's desired fingerprint so an
/// owner can compare it with the fingerprint it is about to record.  This is
/// the same decision table used by the brain projection.
pub fn assess_bundled_runtime_prerequisite(
    journal_path: &Path,
    expected_desired_fingerprint: Option<&str>,
) -> BundledRuntimePrerequisiteAssessment {
    let runtime = inspect_runtime_health(journal_path);
    let (mut reason_code, desired_fingerprint_sha256) = bundled_runtime_inputs(Some(&runtime));
    let record = runtime.record.as_ref().and_then(Value::as_object);
    let vocabulary = &local_contract().brain_state;
    let phase = record
        .and_then(|record| record.get("phase"))
        .and_then(Value::as_str)
        .filter(|phase| {
            vocabulary
                .runtime_phases
                .iter()
                .any(|candidate| candidate == phase)
        })
        .map(str::to_owned);
    let runtime_reason = record
        .and_then(|record| record.get("reason_code"))
        .and_then(Value::as_str)
        .filter(|reason| {
            vocabulary
                .runtime_reason_codes
                .iter()
                .any(|candidate| candidate == reason)
        })
        .map(str::to_owned);
    if reason_code.is_none()
        && expected_desired_fingerprint.is_some()
        && desired_fingerprint_sha256.as_deref() != expected_desired_fingerprint
    {
        reason_code = Some("local_runtime_fingerprint_mismatch".to_owned());
    }
    BundledRuntimePrerequisiteAssessment {
        reason_code,
        desired_fingerprint_sha256,
        phase,
        runtime_reason,
    }
}

fn bundled_runtime_inputs(
    runtime: Option<&RuntimeRecordInspection>,
) -> (Option<String>, Option<String>) {
    let Some(runtime) = runtime else {
        return (Some("local_runtime_state_unavailable".to_owned()), None);
    };
    if runtime.status == "corrupt" {
        return (Some("local_runtime_state_invalid".to_owned()), None);
    }
    if runtime.status != "ok" {
        return (Some("local_runtime_state_unavailable".to_owned()), None);
    }
    let Some(record) = runtime.record.as_ref().and_then(Value::as_object) else {
        return (Some("local_runtime_state_unavailable".to_owned()), None);
    };
    let Some(phase) = record.get("phase").and_then(Value::as_str) else {
        return (Some("local_runtime_state_invalid".to_owned()), None);
    };
    let vocabulary = &local_contract().brain_state;
    if !vocabulary
        .runtime_phases
        .iter()
        .any(|candidate| candidate == phase)
    {
        return (Some("local_runtime_state_invalid".to_owned()), None);
    }
    let runtime_reason = record.get("reason_code").and_then(Value::as_str);
    if let Some(reason) = runtime_reason
        && vocabulary
            .incoherent_runtime_phase_reason_codes
            .iter()
            .any(|pair| {
                pair.first().is_some_and(|candidate| candidate == phase)
                    && pair.get(1).is_some_and(|candidate| candidate == reason)
            })
    {
        return (Some("local_runtime_state_invalid".to_owned()), None);
    }
    let desired = record
        .get("desired_fingerprint_sha256")
        .and_then(Value::as_str)
        .filter(|fingerprint| {
            fingerprint.len() == 64 && fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .map(str::to_owned);
    if phase == "not-desired"
        && desired.is_some()
        && matches!(
            runtime_reason,
            Some("deferred-window-closed" | "paused-on-battery" | "idle-unloaded")
        )
    {
        return (None, desired);
    }
    if let Some(reason) = runtime_reason
        && let Some(mapped) = vocabulary.runtime_reason_to_brain_reason.get(reason)
    {
        return (Some(mapped.clone()), desired);
    }
    if let Some(mapped) = vocabulary.runtime_phase_to_reason.get(phase)
        && let Some(mapped) = mapped.as_str()
    {
        return (Some(mapped.to_owned()), desired);
    }
    if phase == "ready" && desired.is_none() {
        return (Some("local_runtime_state_invalid".to_owned()), None);
    }
    (None, desired)
}

fn runtime_transition_in_progress(lane: &str, runtime: Option<&RuntimeRecordInspection>) -> bool {
    if lane != "bundled" || runtime.is_none_or(|runtime| runtime.status != "ok") {
        return false;
    }
    let Some(record) = runtime
        .and_then(|runtime| runtime.record.as_ref())
        .and_then(Value::as_object)
    else {
        return false;
    };
    let phase = record.get("phase").and_then(Value::as_str);
    let reason = record.get("reason_code").and_then(Value::as_str);
    phase.is_some_and(|phase| {
        local_contract()
            .brain_state
            .runtime_transition_phases
            .iter()
            .any(|candidate| candidate == phase)
    }) || reason == Some("install-in-progress")
}

fn record_timestamp_invalid(record: &BrainStateRecord, now: Timestamp) -> bool {
    record.updated_at > now
        || record
            .checking
            .as_ref()
            .is_some_and(|checking| checking.started_at > now)
        || record
            .runtime_failure_marker
            .as_ref()
            .is_some_and(|marker| marker.recorded_at > now)
        || record
            .evidence
            .values()
            .flatten()
            .any(|component| component.observed_at > now)
}

fn inspection(
    status: InspectionStatus,
    projection: BrainProjection,
    error: Option<String>,
    record: Option<Value>,
    record_is_of_choice: bool,
) -> BrainInspection {
    BrainInspection {
        status,
        projection,
        error,
        record,
        record_is_of_choice,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    struct TempJournal(tempfile::TempDir);

    impl TempJournal {
        fn new() -> Self {
            Self(tempfile::tempdir().expect("create temporary journal"))
        }

        fn write_runtime(&self, value: Value) {
            let path = self.0.path().join("health/providers/runtime");
            fs::create_dir_all(&path).expect("create runtime directory");
            fs::write(path.join("local.json"), value.to_string()).expect("write runtime health");
        }
    }

    #[test]
    fn bundled_runtime_prerequisite_covers_missing_invalid_phases_and_fingerprint() {
        let journal = TempJournal::new();
        let missing = assess_bundled_runtime_prerequisite(journal.0.path(), None);
        assert_eq!(
            missing.reason_code.as_deref(),
            Some("local_runtime_not_ready")
        );
        assert_eq!(missing.phase.as_deref(), Some("stopped"));

        journal.write_runtime(json!({"phase":"not-a-real-phase"}));
        let invalid = assess_bundled_runtime_prerequisite(journal.0.path(), None);
        assert_eq!(
            invalid.reason_code.as_deref(),
            Some("local_runtime_state_invalid")
        );
        assert_eq!(invalid.phase, None);

        for phase in &local_contract().brain_state.runtime_phases {
            journal.write_runtime(json!({
                "phase": phase,
                "desired_fingerprint_sha256": "a".repeat(64),
            }));
            let assessment = assess_bundled_runtime_prerequisite(journal.0.path(), None);
            let expected = local_contract()
                .brain_state
                .runtime_phase_to_reason
                .get(phase)
                .and_then(Value::as_str);
            assert_eq!(assessment.reason_code.as_deref(), expected, "{phase}");
            assert_eq!(assessment.phase.as_deref(), Some(phase.as_str()), "{phase}");
        }

        journal.write_runtime(json!({
            "phase": "ready",
            "desired_fingerprint_sha256": "a".repeat(64),
        }));
        let matched = assess_bundled_runtime_prerequisite(journal.0.path(), Some(&"a".repeat(64)));
        assert_eq!(matched.reason_code, None);
        let mismatched =
            assess_bundled_runtime_prerequisite(journal.0.path(), Some(&"b".repeat(64)));
        assert_eq!(
            mismatched.reason_code.as_deref(),
            Some("local_runtime_fingerprint_mismatch")
        );
    }

    fn unified(backend: &str, model_id: &str) -> String {
        crate::fingerprint::bundled_runtime_desired_fingerprint(
            backend,
            model_id,
            &"c".repeat(64),
            Some("/var/tmp/journal/cache/providers/local/bin/x86_64-unknown-linux-gnu/b10068/llama-server"),
            "/var/tmp/journal/cache/providers/local/models/local__qwen3.5-4b/Qwen3.5-4B-Q4_K_M.gguf",
            Some("/var/tmp/journal/cache/providers/local/models/local__qwen3.5-4b/mmproj-F16.gguf"),
        )
        .unwrap()
        .sha256
    }

    fn project(write_hash: &str, desired: &str) -> BrainProjection {
        let fixture = crate::fixture::projection_fixture();
        let now = solstone_core_time::parse_rfc3339(&fixture.now)
            .unwrap()
            .timestamp();
        let key: [u8; 32] = (0..fixture.hmac_key_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&fixture.hmac_key_hex[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let config = fixture.configs["lane_bundled"].as_object().unwrap();
        let brain = build_active_brain_fingerprint(
            config,
            &key,
            Some(Value::String(write_hash.to_owned())),
            None,
        )
        .unwrap()
        .unwrap();
        let mut raw = fixture.records["lane_bundled/ready"].clone();
        raw["fingerprint_sha256"] = json!(brain);
        let mut runtime = fixture.runtime_health["ok_ready_fingerprint_b"].clone();
        runtime["record"]["desired_fingerprint_sha256"] = json!(desired);
        project_brain_state(
            Some(&validate_brain_state_record(&raw, now).unwrap()),
            config,
            false,
            Some(&key),
            Some(&crate::runtime_health::inspection_from_fixture(&runtime)),
            now,
        )
    }

    #[test]
    fn unified_formula_matches_projection_and_historical_six_field_is_unknown() {
        let desired = unified("vulkan", "local/qwen3.5-4b");
        let matched = project(&desired, &desired);
        assert_ne!(matched.aggregate_state, "unknown");
        assert_ne!(matched.reason_code.as_deref(), Some("brain_config_changed"));
        let six = crate::fingerprint::canonical_fingerprint(
            &crate::fingerprint::CanonicalInput::Json(json!({
                "provider":"local","runtime":"llama.cpp","backend":"vulkan",
                "backend_reason":"no NVIDIA GPU detected",
                "runtime_pin":{"unit":"llama-server-vulkan","artifact_key":"x86_64-unknown-linux-gnu","release_tag":"b10068","filename":"llama-b10068-bin-ubuntu-vulkan-x64.tar.gz","sha256":"713641920dce6c8efb953ebc9ffa309977e200cec5e182e6ad0e8b086203cdc3","binary_name":"llama-server"},
                "model_pin":{"unit":"local-model","model_id":"local/qwen3.5-4b"}
            })),
        )
        .unwrap();
        let stale = project(&six, &desired);
        assert_eq!(stale.aggregate_state, "unknown");
        assert_eq!(stale.reason_code.as_deref(), Some("brain_config_changed"));
        let journal = TempJournal::new();
        journal.write_runtime(json!({"phase":"ready","desired_fingerprint_sha256":desired}));
        assert_eq!(
            assess_bundled_runtime_prerequisite(journal.0.path(), Some(&desired)).reason_code,
            None
        );
    }

    #[test]
    fn unified_formula_still_detects_real_input_drift() {
        let vulkan = unified("vulkan", "local/qwen3.5-4b");
        let cuda = unified("cuda", "local/qwen3.5-4b");
        let drifted = project(&vulkan, &cuda);
        assert_eq!(drifted.aggregate_state, "unknown");
        assert_eq!(drifted.reason_code.as_deref(), Some("brain_config_changed"));
        let journal = TempJournal::new();
        journal.write_runtime(json!({"phase":"ready","desired_fingerprint_sha256":cuda}));
        assert_eq!(
            assess_bundled_runtime_prerequisite(journal.0.path(), Some(&vulkan))
                .reason_code
                .as_deref(),
            Some("local_runtime_fingerprint_mismatch")
        );
    }

    fn fixture_now() -> Timestamp {
        solstone_core_time::parse_rfc3339(&crate::fixture::projection_fixture().now)
            .expect("fixture now")
            .timestamp()
    }

    fn fixture_key() -> [u8; 32] {
        let hex = &crate::fixture::projection_fixture().hmac_key_hex;
        (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    fn config_named(name: &str) -> Map<String, Value> {
        crate::fixture::projection_fixture().configs[name]
            .as_object()
            .expect("fixture config")
            .clone()
    }

    fn record_named(name: &str) -> BrainStateRecord {
        validate_brain_state_record(
            &crate::fixture::projection_fixture().records[name],
            fixture_now(),
        )
        .expect("fixture record")
    }

    fn project_at(
        record: &str,
        config: &Map<String, Value>,
        key: Option<&[u8; 32]>,
    ) -> BrainProjection {
        project_brain_state(
            Some(&record_named(record)),
            config,
            false,
            key,
            None,
            fixture_now(),
        )
    }

    fn plant_rejection(config: &mut Map<String, Value>, provider: &str, entry: Value) {
        let providers = config
            .entry("providers".to_owned())
            .or_insert_with(|| json!({}));
        let providers = providers.as_object_mut().expect("providers");
        let validations = providers
            .entry("key_validation".to_owned())
            .or_insert_with(|| json!({}));
        validations
            .as_object_mut()
            .expect("key_validation")
            .insert(provider.to_owned(), entry);
    }

    fn matching_entry(provider: &str, credential: &str) -> Value {
        let hmac = managed_credential_binding_hmac(&fixture_key(), provider, credential);
        let mut entry = Map::new();
        entry.insert("valid".to_owned(), Value::Bool(false));
        entry.insert(
            "reason_code".to_owned(),
            Value::String("provider_key_invalid".to_owned()),
        );
        crate::attach_credential_binding(&mut entry, &hmac);
        Value::Object(entry)
    }

    #[test]
    fn matching_rejection_overlays_model_only_fingerprint_change() {
        let key = fixture_key();
        let mut changed = config_named("lane_byo_cloud");
        changed
            .get_mut("providers")
            .and_then(Value::as_object_mut)
            .and_then(|providers| providers.get_mut("active"))
            .and_then(Value::as_object_mut)
            .expect("active")
            .insert("model".to_owned(), json!("claude-other"));
        let drifted = project_at("lane_byo_cloud/ready", &changed, Some(&key));
        assert_eq!(drifted.reason_code.as_deref(), Some("brain_config_changed"));
        plant_rejection(
            &mut changed,
            "anthropic",
            matching_entry("anthropic", "sk-test"),
        );
        let overlaid = project_at("lane_byo_cloud/ready", &changed, Some(&key));
        assert_eq!(
            overlaid.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(overlaid.aggregate_state, "unhealthy");
        assert_eq!(
            overlaid.fingerprint_sha256.as_deref(),
            record_named("lane_byo_cloud/ready")
                .fingerprint_sha256
                .as_deref()
        );

        let mut corrupt = config_named("lane_byo_cloud");
        plant_rejection(
            &mut corrupt,
            "anthropic",
            json!({"valid":false,"reason_code":"provider_key_invalid","binding_version":1}),
        );
        let missing_key = project_at("lane_byo_cloud/ready", &corrupt, None);
        assert_eq!(
            missing_key.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(missing_key.aggregate_state, "unhealthy");

        let journal = TempJournal::new();
        let path = brain_state_path(journal.0.path());
        fs::create_dir_all(path.parent().expect("health")).expect("health directory");
        fs::write(
            path,
            serde_json::to_vec(
                &crate::fixture::projection_fixture().records["lane_byo_cloud/ready"],
            )
            .expect("record bytes"),
        )
        .expect("record writes");
        let inspection = inspect_brain_state(journal.0.path(), &corrupt, fixture_now());
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(inspection.projection.aggregate_state, "unhealthy");
    }

    #[test]
    fn validation_unavailable_does_not_clear_matching_rejection() {
        let key = fixture_key();
        let mut config = config_named("lane_byo_cloud");
        plant_rejection(
            &mut config,
            "anthropic",
            matching_entry("anthropic", "sk-test"),
        );
        let rejected = project_at("lane_byo_cloud/ready", &config, Some(&key));
        assert_eq!(
            rejected.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(rejected.aggregate_state, "unhealthy");

        let hmac = managed_credential_binding_hmac(&key, "anthropic", "sk-test");
        let mut unavailable = Map::new();
        unavailable.insert("valid".to_owned(), Value::Bool(false));
        unavailable.insert(
            "reason_code".to_owned(),
            Value::String("validation_unavailable".to_owned()),
        );
        crate::attach_credential_binding(&mut unavailable, &hmac);
        plant_rejection(&mut config, "anthropic", Value::Object(unavailable));
        let left = project_at("lane_byo_cloud/ready", &config, Some(&key));
        assert_ne!(left.reason_code.as_deref(), Some("provider_key_invalid"));
        assert_eq!(left.aggregate_state, "ready");
    }

    #[test]
    fn missing_config_key_overlays_provider_key_missing() {
        let key = fixture_key();
        let mut config = config_named("lane_byo_cloud");
        config
            .get_mut("env")
            .and_then(Value::as_object_mut)
            .expect("env")
            .remove("ANTHROPIC_API_KEY");
        let missing = project_at("lane_byo_cloud/ready", &config, Some(&key));
        assert_eq!(missing.reason_code.as_deref(), Some("provider_key_missing"));
        assert_eq!(missing.aggregate_state, "blocked");

        config
            .get_mut("providers")
            .and_then(Value::as_object_mut)
            .and_then(|providers| providers.get_mut("active"))
            .and_then(Value::as_object_mut)
            .expect("active")
            .insert("model".to_owned(), json!("claude-other"));
        let drifted = project_at("lane_byo_cloud/ready", &config, Some(&key));
        assert_eq!(drifted.reason_code.as_deref(), Some("provider_key_missing"));
        assert_eq!(drifted.aggregate_state, "blocked");

        let unavailable = project_at("lane_byo_cloud/ready", &config, None);
        assert_eq!(
            unavailable.reason_code.as_deref(),
            Some("fingerprint_key_unavailable")
        );
    }

    #[test]
    fn legacy_unbound_does_not_overlay() {
        let key = fixture_key();
        let plain = config_named("lane_byo_cloud");
        let mut unbound = plain.clone();
        plant_rejection(
            &mut unbound,
            "anthropic",
            json!({"valid":false,"reason_code":"provider_key_invalid","error":"old","timestamp":"2026-08-06T12:00:00Z"}),
        );
        assert_eq!(
            project_at("lane_byo_cloud/ready", &plain, Some(&key)),
            project_at("lane_byo_cloud/ready", &unbound, Some(&key))
        );
        assert_ne!(
            project_at("lane_byo_cloud/ready", &unbound, Some(&key))
                .reason_code
                .as_deref(),
            Some("provider_key_invalid")
        );
    }

    #[test]
    fn spp_and_chatgpt_records_stay_unchanged() {
        let key = fixture_key();
        let spp = config_named("lane_spp");
        let mut spp_rejected = spp.clone();
        plant_rejection(
            &mut spp_rejected,
            "local",
            matching_entry("local", "endpoint-credential"),
        );
        let spp_plain = project_at("lane_spp/ready", &spp, Some(&key));
        let spp_planted = project_at("lane_spp/ready", &spp_rejected, Some(&key));
        assert_eq!(spp_plain, spp_planted);
        assert_ne!(
            spp_plain.reason_code.as_deref(),
            Some("provider_key_invalid")
        );

        let mut chatgpt = config_named("lane_byo_cloud");
        chatgpt
            .get_mut("providers")
            .and_then(Value::as_object_mut)
            .and_then(|providers| providers.get_mut("active"))
            .and_then(Value::as_object_mut)
            .expect("active")
            .insert("provider".to_owned(), json!("chatgpt"));
        let mut chatgpt_rejected = chatgpt.clone();
        plant_rejection(
            &mut chatgpt_rejected,
            "chatgpt",
            matching_entry("chatgpt", "sk-test"),
        );
        let chatgpt_plain = project_at("lane_byo_cloud/ready", &chatgpt, Some(&key));
        let chatgpt_planted = project_at("lane_byo_cloud/ready", &chatgpt_rejected, Some(&key));
        assert_eq!(chatgpt_plain, chatgpt_planted);
        assert_ne!(
            chatgpt_plain.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
    }

    fn assert_record_free_overlay(record_bytes: Option<&[u8]>) {
        let journal = TempJournal::new();
        if let Some(bytes) = record_bytes {
            let path = brain_state_path(journal.0.path());
            fs::create_dir_all(path.parent().expect("health")).expect("health");
            fs::write(path, bytes).expect("record");
        }
        let key = fixture_key();
        fs::create_dir_all(
            brain_fingerprint_key_path(journal.0.path())
                .parent()
                .expect("health"),
        )
        .expect("health");
        fs::write(brain_fingerprint_key_path(journal.0.path()), key).expect("key");
        let mut rejected = config_named("lane_byo_cloud");
        plant_rejection(
            &mut rejected,
            "anthropic",
            matching_entry("anthropic", "sk-test"),
        );
        let inspection = inspect_brain_state(journal.0.path(), &rejected, fixture_now());
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(inspection.projection.aggregate_state, "unhealthy");
        assert!(inspection.projection.fingerprint_sha256.is_none());
        assert_eq!(
            inspection.projection.active_provider.as_deref(),
            Some("anthropic")
        );
        assert_eq!(
            inspection.projection.active_lane.as_deref(),
            Some("byo-cloud")
        );

        let mut missing = config_named("lane_byo_cloud");
        missing
            .get_mut("env")
            .and_then(Value::as_object_mut)
            .expect("env")
            .remove("ANTHROPIC_API_KEY");
        let inspection = inspect_brain_state(journal.0.path(), &missing, fixture_now());
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("provider_key_missing")
        );
        assert_eq!(inspection.projection.aggregate_state, "blocked");

        let spp = inspect_brain_state(journal.0.path(), &config_named("lane_spp"), fixture_now());
        let expected = if record_bytes.is_some() {
            "brain_record_invalid"
        } else {
            "brain_record_missing"
        };
        assert_eq!(spp.projection.reason_code.as_deref(), Some(expected));
        assert_ne!(spp.projection.aggregate_state, "ready");

        let mut chatgpt = config_named("lane_byo_cloud");
        chatgpt
            .get_mut("providers")
            .and_then(Value::as_object_mut)
            .and_then(|providers| providers.get_mut("active"))
            .and_then(Value::as_object_mut)
            .expect("active")
            .insert("provider".to_owned(), json!("chatgpt"));
        let chatgpt = inspect_brain_state(journal.0.path(), &chatgpt, fixture_now());
        assert_eq!(chatgpt.projection.reason_code.as_deref(), Some(expected));
        assert_ne!(chatgpt.projection.aggregate_state, "ready");
    }

    #[test]
    fn missing_brain_record_overlays_bound_rejection_and_missing_key() {
        assert_record_free_overlay(None);
    }

    #[test]
    fn corrupt_brain_record_overlays_bound_rejection_and_missing_key() {
        assert_record_free_overlay(Some(b"{"));
    }

    /// A journal whose last saved check is the named fixture record.
    fn checked_journal(record: Option<&str>, key: bool) -> TempJournal {
        let journal = TempJournal::new();
        let path = brain_state_path(journal.0.path());
        fs::create_dir_all(path.parent().expect("health")).expect("health directory");
        if let Some(record) = record {
            let record = &crate::fixture::projection_fixture().records[record];
            fs::write(path, record.to_string()).expect("record");
        }
        if key {
            write_key(&journal);
        }
        journal
    }

    fn write_key(journal: &TempJournal) {
        fs::write(brain_fingerprint_key_path(journal.0.path()), fixture_key()).expect("key");
    }

    fn inspect_named(journal: &TempJournal, config: &str) -> BrainInspection {
        inspect_brain_state(journal.0.path(), &config_named(config), fixture_now())
    }

    #[track_caller]
    fn assert_shown(inspection: &BrainInspection, lane: &str, state: &str, reason: Option<&str>) {
        let shown = &inspection.projection;
        assert_eq!(shown.active_lane.as_deref(), Some(lane), "{inspection:?}");
        assert_eq!(shown.aggregate_state, state, "{inspection:?}");
        assert_eq!(shown.reason_code.as_deref(), reason, "{inspection:?}");
    }

    /// The saved check is left out of the display and kept whole for the readers
    /// that judge it themselves.
    #[track_caller]
    fn assert_check_of_another_choice(inspection: &BrainInspection, record: &str) {
        let saved = &crate::fixture::projection_fixture().records[record];
        assert_eq!(inspection.record.as_ref(), Some(saved));
        assert_eq!(inspection.record_of_choice(), None, "{inspection:?}");
        assert_eq!(
            inspection.projection.fingerprint_sha256.as_deref(),
            saved["fingerprint_sha256"].as_str()
        );
        let view = crate::present_brain_inspection(inspection, fixture_now());
        assert_eq!(view.evidence.observed_at, None);
        // It reads as if there were no saved check at all.
        let unchecked = BrainInspection {
            record: None,
            ..inspection.clone()
        };
        assert_eq!(
            view,
            crate::present_brain_inspection(&unchecked, fixture_now())
        );
    }

    const OTHER_CHOICES: [&str; 3] = ["lane_spp", "lane_byo_cloud", "lane_byo_endpoint"];
    const SAVED_CHECKS: [&str; 6] = [
        "ready",
        "generate_failed",
        "prerequisites_blocked",
        "evidence_expired",
        "checking_fresh",
        "marker_current",
    ];

    #[test]
    fn nothing_chosen_never_names_what_was_checked_last() {
        for config in ["lane_none", "config_missing_provider"] {
            for other in OTHER_CHOICES.into_iter().chain(["lane_bundled"]) {
                for (check, key) in SAVED_CHECKS
                    .into_iter()
                    .flat_map(|check| [(check, true), (check, false)])
                {
                    let record = format!("{other}/{check}");
                    let inspection = inspect_named(&checked_journal(Some(&record), key), config);
                    assert_shown(
                        &inspection,
                        "none",
                        "blocked",
                        Some("thinking_engine_not_chosen"),
                    );
                    assert_eq!(inspection.projection.active_model, None);
                    assert_check_of_another_choice(&inspection, &record);
                }
            }
        }
    }

    #[test]
    fn nothing_chosen_reads_as_the_check_that_records_it() {
        let journal = checked_journal(Some("lane_spp/ready"), true);
        let config = config_named("lane_none");
        fs::create_dir_all(journal.0.path().join("config")).expect("config directory");
        fs::write(
            journal.0.path().join("config/journal.json"),
            Value::Object(config).to_string(),
        )
        .expect("config");
        let before = inspect_named(&journal, "lane_none");
        let now = fixture_now();
        assert!(
            crate::begin_refresh(journal.0.path(), now, None, None, false, None)
                .expect("nothing to check")
                .is_none()
        );
        let after = inspect_named(&journal, "lane_none");
        assert!(after.record_of_choice().is_some());
        let shown = |inspection: &BrainInspection| BrainProjection {
            fingerprint_sha256: None,
            ..inspection.projection.clone()
        };
        assert_eq!(shown(&before), shown(&after));
        let words = |inspection: &BrainInspection| {
            let view = crate::present_brain_inspection(inspection, now);
            (view.headline, view.reason_text, view.failing_component)
        };
        assert_eq!(words(&before), words(&after));
    }

    #[test]
    fn nothing_chosen_keeps_the_reason_a_record_is_missing_or_invalid() {
        let journal = checked_journal(None, true);
        let missing = inspect_named(&journal, "lane_none");
        assert_shown(&missing, "none", "unknown", Some("brain_record_missing"));
        fs::write(brain_state_path(journal.0.path()), "{").expect("record");
        let invalid = inspect_named(&journal, "lane_none");
        assert_shown(&invalid, "none", "unknown", Some("brain_record_invalid"));
        assert_eq!(invalid.status, InspectionStatus::Corrupt);
    }

    fn runtime_at(phase: &str, reason: &str, target: Option<&str>) -> Value {
        let mut record = inspect_runtime_health(TempJournal::new().0.path())
            .record
            .expect("a stopped runtime");
        record["phase"] = json!(phase);
        record["reason_code"] = json!(reason);
        record["desired_fingerprint_sha256"] = json!(target.map(|digit| digit.repeat(64)));
        record
    }

    #[test]
    fn local_after_another_choice_is_judged_by_its_runtime_alone() {
        let runtimes = [
            (None, "local_runtime_not_ready", false),
            (
                Some(runtime_at("not-desired", "provider-not-needed", None)),
                "local_runtime_not_ready",
                false,
            ),
            (
                Some(runtime_at("stopped", "process-exited", None)),
                "local_runtime_not_ready",
                false,
            ),
            (
                Some(runtime_at("artifact-not-ready", "artifact-missing", None)),
                "local_artifact_not_ready",
                false,
            ),
            (
                Some(runtime_at("starting", "launch-requested", Some("d"))),
                "local_runtime_not_ready",
                true,
            ),
            (
                Some(json!({"phase": "not-a-real-phase"})),
                "local_runtime_state_invalid",
                false,
            ),
        ];
        for (runtime, reason, starting) in &runtimes {
            let records = OTHER_CHOICES
                .iter()
                .flat_map(|other| SAVED_CHECKS.map(|check| format!("{other}/{check}")))
                .chain(["lane_none/ready".to_owned()]);
            for record in records {
                let journal = checked_journal(Some(&record), true);
                if let Some(runtime) = runtime {
                    journal.write_runtime(runtime.clone());
                }
                let inspection = inspect_named(&journal, "lane_bundled");
                assert_shown(
                    &inspection,
                    "bundled",
                    &aggregate_for_reason(reason),
                    Some(*reason),
                );
                assert_eq!(
                    inspection.projection.active_model.as_deref(),
                    Some("local/qwen3.5-4b")
                );
                assert_eq!(
                    inspection.projection.runtime_transition_in_progress,
                    *starting
                );
                assert_check_of_another_choice(&inspection, &record);
            }
        }
    }

    #[test]
    fn a_ready_local_model_waits_for_its_own_check() {
        for record in ["lane_spp/ready", "lane_byo_cloud/generate_failed"] {
            let journal = checked_journal(Some(record), true);
            journal.write_runtime(runtime_at("ready", "probe-ready", Some("d")));
            let inspection = inspect_named(&journal, "lane_bundled");
            assert_shown(
                &inspection,
                "bundled",
                "unknown",
                Some("brain_config_changed"),
            );
            assert_check_of_another_choice(&inspection, record);
        }
        // The same model under another target is a change to the choice itself.
        let journal = checked_journal(Some("lane_bundled/ready"), true);
        journal.write_runtime(runtime_at("starting", "launch-requested", Some("d")));
        let inspection = inspect_named(&journal, "lane_bundled");
        assert_shown(
            &inspection,
            "bundled",
            "unknown",
            Some("brain_config_changed"),
        );
        assert_check_of_another_choice(&inspection, "lane_bundled/ready");
    }

    #[test]
    fn a_first_choice_needs_no_key_to_show_how_it_is_doing() {
        let journal = checked_journal(Some("lane_none/ready"), false);
        for (config, lane, state, reason) in [
            (
                "lane_bundled",
                "bundled",
                "blocked",
                "local_runtime_not_ready",
            ),
            ("lane_spp", "spp", "unknown", "brain_config_changed"),
            (
                "lane_byo_cloud",
                "byo-cloud",
                "unknown",
                "brain_config_changed",
            ),
        ] {
            let inspection = inspect_named(&journal, config);
            assert_shown(&inspection, lane, state, Some(reason));
            assert_check_of_another_choice(&inspection, "lane_none/ready");
        }
        let mut no_cloud_key = config_named("lane_byo_cloud");
        no_cloud_key.remove("env");
        let inspection = inspect_brain_state(journal.0.path(), &no_cloud_key, fixture_now());
        assert_shown(
            &inspection,
            "byo-cloud",
            "blocked",
            Some("provider_key_missing"),
        );
    }

    #[test]
    fn a_local_download_reads_as_setup_whatever_was_checked_before() {
        for (record, key) in [
            ("lane_spp/ready", true),
            ("lane_byo_cloud/generate_failed", true),
            ("lane_none/ready", true),
            ("lane_none/ready", false),
        ] {
            let journal = checked_journal(Some(record), key);
            let providers = journal.0.path().join("health/providers");
            fs::create_dir_all(&providers).expect("providers");
            fs::write(
                providers.join("local.json"),
                json!({"install_state": "downloading"}).to_string(),
            )
            .expect("install record");
            let lease = fs::File::create(providers.join("local.lease")).expect("install lease");
            lease.lock().expect("installer runs");
            let inspection = inspect_named(&journal, "lane_bundled");
            assert_shown(
                &inspection,
                "bundled",
                "blocked",
                Some("local_runtime_not_ready"),
            );
            assert_check_of_another_choice(&inspection, record);
            let view = crate::present_brain_inspection(&inspection, fixture_now());
            assert!(view.progressing, "{view:?}");

            // The installer is gone and left its record behind.
            drop(lease);
            let interrupted = inspect_named(&journal, "lane_bundled");
            assert!(!interrupted.projection.runtime_transition_in_progress);
            assert_check_of_another_choice(&interrupted, record);
        }
    }

    #[test]
    fn a_local_check_still_speaks_for_a_local_model_without_a_target() {
        for (check, reason) in [
            ("ready", "local_runtime_not_ready"),
            ("generate_failed", "generate"),
        ] {
            let record = format!("lane_bundled/{check}");
            let inspection = inspect_named(&checked_journal(Some(&record), true), "lane_bundled");
            assert_eq!(
                inspection.projection.active_lane.as_deref(),
                Some("bundled")
            );
            let saved = &crate::fixture::projection_fixture().records[&record];
            assert_eq!(inspection.record_of_choice(), Some(saved));
            let view = crate::present_brain_inspection(&inspection, fixture_now());
            assert!(view.evidence.observed_at.is_some());
            if check == "ready" {
                assert_eq!(inspection.projection.reason_code.as_deref(), Some(reason));
            } else {
                assert_eq!(view.failing_component.as_deref(), Some(reason));
                assert_eq!(
                    inspection.projection.reason_code.as_deref(),
                    saved["evidence"]["generate"]["reason_code"].as_str()
                );
            }
        }
    }

    #[test]
    fn a_switched_choice_is_named_with_or_without_the_key() {
        for (record, config) in [
            ("lane_spp/ready", "lane_byo_cloud"),
            ("lane_spp/generate_failed", "lane_byo_cloud"),
            ("lane_byo_cloud/ready", "lane_spp"),
            ("lane_byo_cloud/generate_failed", "lane_byo_endpoint"),
        ] {
            let journal = checked_journal(Some(record), false);
            let lane = config.trim_start_matches("lane_").replace('_', "-");
            let without_key = inspect_named(&journal, config);
            assert_shown(
                &without_key,
                &lane,
                "unknown",
                Some("fingerprint_key_unavailable"),
            );
            assert_check_of_another_choice(&without_key, record);
            write_key(&journal);
            let changed = inspect_named(&journal, config);
            assert_shown(&changed, &lane, "unknown", Some("brain_config_changed"));
            assert_check_of_another_choice(&changed, record);
        }
    }

    #[test]
    fn a_missing_key_file_vouches_for_no_check_until_it_is_back() {
        for lane in [
            "lane_spp",
            "lane_byo_cloud",
            "lane_byo_endpoint",
            "lane_bundled",
        ] {
            let record = format!("{lane}/ready");
            let journal = checked_journal(Some(&record), false);
            let inspection = inspect_named(&journal, lane);
            let name = lane.trim_start_matches("lane_").replace('_', "-");
            assert_shown(
                &inspection,
                &name,
                "unknown",
                Some("fingerprint_key_unavailable"),
            );
            assert_check_of_another_choice(&inspection, &record);
            write_key(&journal);
            let restored = inspect_named(&journal, lane);
            assert!(restored.record_of_choice().is_some(), "{restored:?}");
        }
    }

    #[test]
    fn two_servers_with_the_same_names_do_not_share_a_check() {
        let mut other = config_named("lane_byo_endpoint");
        other["providers"]["local"]["endpoint_url"] = json!("http://127.0.0.1:9100");
        let here = derive_active_brain_lane(&config_named("lane_byo_endpoint"));
        assert_eq!(here, derive_active_brain_lane(&other));
        for check in ["ready", "generate_failed"] {
            let record = format!("lane_byo_endpoint/{check}");
            for (key, reason) in [
                (true, "brain_config_changed"),
                (false, "fingerprint_key_unavailable"),
            ] {
                let journal = checked_journal(Some(&record), key);
                let inspection = inspect_brain_state(journal.0.path(), &other, fixture_now());
                assert_shown(&inspection, "byo-endpoint", "unknown", Some(reason));
                assert_check_of_another_choice(&inspection, &record);
            }
            let same = inspect_named(&checked_journal(Some(&record), true), "lane_byo_endpoint");
            assert!(same.record_of_choice().is_some());
        }
    }

    #[test]
    fn a_missing_or_refused_cloud_key_is_told_over_another_choices_check() {
        let mut missing = config_named("lane_byo_cloud");
        missing.remove("env");
        let mut refused = config_named("lane_byo_cloud");
        plant_rejection(
            &mut refused,
            "anthropic",
            matching_entry("anthropic", "sk-test"),
        );
        for (config, state, reason) in [
            (&missing, "blocked", "provider_key_missing"),
            (&refused, "unhealthy", "provider_key_invalid"),
        ] {
            let journal = checked_journal(Some("lane_spp/ready"), true);
            let inspection = inspect_brain_state(journal.0.path(), config, fixture_now());
            assert_shown(&inspection, "byo-cloud", state, Some(reason));
            assert_check_of_another_choice(&inspection, "lane_spp/ready");
        }
    }

    #[test]
    fn a_check_of_this_choice_stays_through_a_refused_key_or_unread_lease() {
        let mut refused = config_named("lane_byo_cloud");
        plant_rejection(
            &mut refused,
            "anthropic",
            matching_entry("anthropic", "sk-test"),
        );
        let journal = checked_journal(Some("lane_byo_cloud/generate_failed"), true);
        let inspection = inspect_brain_state(journal.0.path(), &refused, fixture_now());
        assert_shown(
            &inspection,
            "byo-cloud",
            "unhealthy",
            Some("provider_key_invalid"),
        );
        assert!(inspection.record_of_choice().is_some());
        let view = crate::present_brain_inspection(&inspection, fixture_now());
        assert_eq!(view.failing_component.as_deref(), Some("generate"));
        assert!(view.evidence.observed_at.is_some());

        for (config, of_choice) in [("lane_byo_cloud", true), ("lane_byo_endpoint", false)] {
            let journal = checked_journal(Some("lane_byo_cloud/checking_fresh"), true);
            fs::create_dir(brain_refresh_lease_path(journal.0.path())).expect("unreadable lease");
            let inspection = inspect_named(&journal, config);
            assert!(inspection.error.is_some());
            assert_eq!(
                inspection.projection.reason_code.as_deref(),
                Some("brain_check_interrupted")
            );
            assert_eq!(inspection.record_of_choice().is_some(), of_choice);
        }
    }

    #[test]
    fn settings_that_name_no_choice_show_no_check() {
        let journal = checked_journal(Some("lane_byo_cloud/generate_failed"), true);
        let inspection = inspect_named(&journal, "config_unknown_provider");
        assert_eq!(inspection.projection.active_lane, None);
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("configuration_invalid")
        );
        assert_check_of_another_choice(&inspection, "lane_byo_cloud/generate_failed");
    }

    #[test]
    fn a_switch_is_followed_through_its_new_check() {
        let journal = checked_journal(Some("lane_spp/ready"), true);
        let root = journal.0.path();
        fs::create_dir_all(root.join("config")).expect("config directory");
        let config = config_named("lane_byo_cloud");
        fs::write(
            root.join("config/journal.json"),
            Value::Object(config).to_string(),
        )
        .expect("config");
        let look = |at: Timestamp| {
            let inspection = inspect_brain_state(root, &config_named("lane_byo_cloud"), at);
            let view = crate::present_brain_inspection(&inspection, at);
            (inspection, view)
        };
        let start = fixture_now();
        let (switched, view) = look(start);
        assert_shown(
            &switched,
            "byo-cloud",
            "unknown",
            Some("brain_config_changed"),
        );
        assert_eq!(view.evidence.observed_at, None);

        let permit = crate::begin_refresh(root, start, None, None, false, None)
            .expect("check begins")
            .expect("a check runs");
        let (checking, view) = look(start);
        assert_shown(
            &checking,
            "byo-cloud",
            "checking",
            Some("brain_check_in_progress"),
        );
        assert_eq!(view.evidence.observed_at, None);

        let minute = jiff::SignedDuration::from_mins(1);
        let ok = json!({
            "status": "ok",
            "observed_at": solstone_core_time::utc_rfc3339(start),
            "expires_at": solstone_core_time::utc_rfc3339(start + minute * 60),
        });
        crate::finish_refresh(
            root,
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
            start,
            None,
        )
        .expect("check lands");
        let (ready, view) = look(start + minute);
        assert_shown(&ready, "byo-cloud", "ready", None);
        assert_eq!(view.evidence.age_seconds, Some(60));

        // The next check stops with nothing recorded.
        drop(
            crate::begin_refresh(root, start + minute, None, None, false, None)
                .expect("check begins")
                .expect("a check runs"),
        );
        let (interrupted, view) = look(start + minute * 2);
        assert_shown(
            &interrupted,
            "byo-cloud",
            "unknown",
            Some("brain_check_interrupted"),
        );
        assert_eq!(view.evidence.observed_at, None);
    }
}

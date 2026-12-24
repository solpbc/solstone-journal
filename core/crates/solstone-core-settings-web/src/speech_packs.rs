// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authenticated Convey `Settings › Transcription` speech-pack operation handlers.
//!
//! All mutating routes run off the Convey Tokio worker pool (`tokio::task::spawn_blocking`),
//! hold a validated [`TargetUse`] guard plus a bound-root OS lock (`health/speech-pack-policy.lock`),
//! revalidate the serving [`JournalRoot`] binding before every host-control call, persist portable
//! journal policy via [`mutate_journal_config_at_root_checked`], and redact all host/OS errors at
//! the HTTP boundary.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::Path as AxumPath;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, CanonicalizeOutcome, JournalSpeechPackPolicy, OfferState, ReleaseCatalog,
    SpeechSelectionInput, TRANSCRIBE_SPEECH_PACKS_KEY, apply_journal_speech_pack_policy,
    canonicalize_speech_language, catalog_with_journal_pilots,
    catalog_with_optional_journal_pilots, resolve_speech_language,
};
use solstone_core_journal_config::{read_journal_config, read_journal_config_bound};
use solstone_core_journal_config_write::{
    BoundConfigRefusal, JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::whole_journal_restore::{
    TargetUse, TargetUseOwner, whole_journal_restore_blocks,
};
use solstone_core_journal_io::{ExistingParentLockError, FileLock, JournalRoot};
use solstone_core_system::speech_routing::{
    CallosumSpeechWakeSink, DarkHostSpeechPackControl, DarkHostSpeechReadiness,
    HostPackReadinessState, HostPackSnapshot, HostSpeechPackControl, HostSpeechReadiness,
    HostedSpeechCapabilities, PackDemand, PackUpdateStatus, SpeechPackControlError,
    SpeechPolicyLockError, SpeechRouteDecision, SpeechWakeCoordinator, SpeechWakeSink,
    active_speech_lane_from_config, claimant_id_for, evaluate_speech_route,
    hold_speech_pack_policy_lock_bound, hosted_admits_catalog_tag, journal_binding_id_for,
    list_intents, pack_demand_for_language, read_journal_speech_pack_policy_strict,
    read_settings_speech_projections, segment_dir_for_unit, segment_is_tombstoned,
    source_is_analyzed, source_is_exhausted_failed,
};

use crate::http::json_response;

/// Injectable dependencies for Settings spoken-language projections and speech-pack actions.
#[derive(Clone)]
pub struct SpeechPacksService {
    pub catalog: ReleaseCatalog,
    pub readiness: Arc<dyn HostSpeechReadiness>,
    pub control: Arc<dyn HostSpeechPackControl>,
    pub hosted_caps: HostedSpeechCapabilities,
    pub wake_coordinator: Arc<SpeechWakeCoordinator>,
    pub wake_sink: Option<Arc<dyn SpeechWakeSink>>,
    pub os: &'static str,
    pub arch: &'static str,
}

impl Default for SpeechPacksService {
    fn default() -> Self {
        Self::dark()
    }
}

impl SpeechPacksService {
    /// Strictly dark default service: zero network traffic, zero host mutations, zero extra UI.
    pub fn dark() -> Self {
        Self {
            catalog: ReleaseCatalog::default(),
            readiness: Arc::new(DarkHostSpeechReadiness),
            control: Arc::new(DarkHostSpeechPackControl),
            hosted_caps: HostedSpeechCapabilities::production_default(),
            wake_coordinator: Arc::new(SpeechWakeCoordinator::new()),
            wake_sink: None,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        }
    }

    pub(crate) fn effective_wake_sink(&self, journal_root: &Path) -> Arc<dyn SpeechWakeSink> {
        self.wake_sink
            .clone()
            .unwrap_or_else(|| Arc::new(CallosumSpeechWakeSink::for_journal(journal_root)))
    }
}

#[derive(Deserialize)]
struct InstallOrRetryRequest {
    tag: String,
    expected_journal_binding_id: String,
    #[serde(default)]
    allow_metered: bool,
}

#[derive(Deserialize)]
struct CancelRequest {
    tag: String,
    expected_journal_binding_id: String,
    expected_operation_id: String,
}

#[derive(Deserialize)]
struct TagBindingRequest {
    tag: String,
    expected_journal_binding_id: String,
}

pub(crate) type SpeechResult<T> = Result<T, Box<Response>>;

pub(crate) fn speech_error(
    status: StatusCode,
    reason_code: &'static str,
    error: &'static str,
    detail: &'static str,
) -> Response {
    error_envelope(reason_code, error, detail, status).into_response()
}

fn speech_error_box(
    status: StatusCode,
    reason_code: &'static str,
    error: &'static str,
    detail: &'static str,
) -> Box<Response> {
    Box::new(speech_error(status, reason_code, error, detail))
}

fn map_control_error_box(error: SpeechPackControlError) -> Box<Response> {
    Box::new(map_control_error(error))
}

fn map_control_error(error: SpeechPackControlError) -> Response {
    match error {
        SpeechPackControlError::UnsupportedLanguage => speech_error(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language isn't available for local speech packs on this computer.",
            "requested language is not eligible for this speech-pack operation",
        ),
        SpeechPackControlError::InvalidOperationId => speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "An active operation id is required to cancel a download.",
            "expected_operation_id must be a valid non-empty operation identifier",
        ),
        SpeechPackControlError::MeteredHold => speech_error(
            StatusCode::CONFLICT,
            "metered_hold",
            "Your journal's computer is on a metered connection.",
            "metered connection detected; repeat with allow_metered=true for this operation only",
        ),
        SpeechPackControlError::LowDisk { .. } => speech_error(
            StatusCode::CONFLICT,
            "low_disk",
            "Not enough free space on your journal's computer to install this speech pack.",
            "insufficient free disk space for speech-pack installation",
        ),
        SpeechPackControlError::RollbackUnavailable => speech_error(
            StatusCode::CONFLICT,
            "rollback_unavailable",
            "No previous verified speech pack is available to restore.",
            "no compatible retained predecessor generation is available for rollback",
        ),
        SpeechPackControlError::NoticesUnavailable => speech_error(
            StatusCode::NOT_FOUND,
            "notices_unavailable",
            "Attribution notices aren't available for this speech pack.",
            "speech-pack notices are not available on this host",
        ),
        SpeechPackControlError::JournalBindingMismatch => speech_error(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view is showing a different journal.",
            "expected_journal_binding_id did not match the serving journal",
        ),
        SpeechPackControlError::StaleOperation => speech_error(
            StatusCode::CONFLICT,
            "stale_operation",
            "That download changed before it could be cancelled.",
            "expected_operation_id did not match the active operation",
        ),
        SpeechPackControlError::Busy => speech_error(
            StatusCode::CONFLICT,
            "busy",
            "Another speech-pack operation is already in progress.",
            "speech-pack state is currently busy",
        ),
        SpeechPackControlError::Unavailable(_) => speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack operations aren't available right now.",
            "host speech-pack operation failed",
        ),
    }
}

pub(crate) fn revalidate_root(root: &Arc<JournalRoot>) -> SpeechResult<()> {
    root.revalidate_canonical_binding().map_err(|_| {
        speech_error_box(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view is showing a different journal.",
            "journal root binding changed during operation",
        )
    })
}

/// Acquire a validated [`TargetUse`] guard and its retained [`JournalRoot`], disambiguating
/// [`TargetUseRefused`] in strict order: binding drift (`409 journal_binding_mismatch`) FIRST,
/// then active whole-journal restore (`409 busy`).
pub(crate) fn begin_bound_speech_use(
    target_use: &TargetUseOwner,
    journal_root: &Path,
) -> SpeechResult<(TargetUse, Arc<JournalRoot>)> {
    let guard = match target_use.begin() {
        Ok(guard) => guard,
        Err(_) => {
            if target_use.revalidate().is_err() {
                return Err(speech_error_box(
                    StatusCode::CONFLICT,
                    "journal_binding_mismatch",
                    "This settings view is showing a different journal.",
                    "journal root binding changed before operation",
                ));
            }
            if whole_journal_restore_blocks(journal_root) {
                return Err(speech_error_box(
                    StatusCode::CONFLICT,
                    "busy",
                    "This journal isn't ready for speech-pack changes right now.",
                    "whole-journal restore is in progress",
                ));
            }
            return Err(speech_error_box(
                StatusCode::CONFLICT,
                "busy",
                "This journal isn't ready for speech-pack changes right now.",
                "journal target is currently unavailable",
            ));
        }
    };
    let root = target_use.root().map_err(|_| {
        speech_error_box(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view is showing a different journal.",
            "journal root binding changed before operation",
        )
    })?;
    Ok((guard, root))
}

/// Acquire the cross-store policy lock `health/speech-pack-policy.lock` (`0o600`) strictly inside
/// the retained [`JournalRoot`] via the shared system helper so a swapped-in journal never
/// receives a lock file.
pub(crate) fn hold_speech_pack_policy_lock(
    root: &Arc<JournalRoot>,
    lock_options: LockOptions,
) -> SpeechResult<FileLock> {
    hold_speech_pack_policy_lock_bound(root, lock_options).map_err(|error| match error {
        SpeechPolicyLockError::JournalBindingMismatch => speech_error_box(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view is showing a different journal.",
            "journal root binding changed while acquiring lock",
        ),
        SpeechPolicyLockError::Busy => speech_error_box(
            StatusCode::CONFLICT,
            "busy",
            "Another speech-pack operation is already in progress.",
            "timed out waiting for journal speech-pack policy lock",
        ),
        SpeechPolicyLockError::Unavailable => speech_error_box(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack settings couldn't be synchronized right now.",
            "failed to acquire journal speech-pack policy lock",
        ),
    })
}

fn read_strict_speech_policy(config: &Map<String, Value>) -> SpeechResult<JournalSpeechPackPolicy> {
    read_journal_speech_pack_policy_strict(config).map_err(|_| {
        speech_error_box(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "This journal's settings couldn't be read right now.",
            "transcribe speech_packs configuration section is malformed",
        )
    })
}

fn read_bound_config(root: &Arc<JournalRoot>) -> SpeechResult<Map<String, Value>> {
    revalidate_root(root)?;
    match read_journal_config_bound(root.as_ref()) {
        Ok(read) => Ok(read.config.unwrap_or_default()),
        Err(_) => {
            if root.revalidate_canonical_binding().is_err() {
                Err(speech_error_box(
                    StatusCode::CONFLICT,
                    "journal_binding_mismatch",
                    "This settings view is showing a different journal.",
                    "journal root binding changed during config read",
                ))
            } else {
                Err(speech_error_box(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "speech_pack_unavailable",
                    "This journal's settings couldn't be read right now.",
                    "journal configuration is corrupt or unreadable",
                ))
            }
        }
    }
}

fn mutate_bound_speech_policy<F>(
    root: &Arc<JournalRoot>,
    lock_options: LockOptions,
    mutate: F,
) -> SpeechResult<(Map<String, Value>, JournalSpeechPackPolicy)>
where
    F: FnOnce(&mut JournalSpeechPackPolicy),
{
    revalidate_root(root)?;
    let root_for_checkpoint = Arc::clone(root);
    let checkpoint = move || {
        root_for_checkpoint
            .revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())
    };
    let mut mutate = Some(mutate);
    let tx = mutate_journal_config_at_root_checked(root, lock_options, &checkpoint, |config| {
        if config
            .get("transcribe")
            .is_some_and(|value| !value.is_object())
        {
            return JournalConfigMutation {
                changed: false,
                value: Err(()),
            };
        }
        if config
            .get("transcribe")
            .and_then(Value::as_object)
            .and_then(|t| t.get(TRANSCRIBE_SPEECH_PACKS_KEY))
            .is_some_and(|value| !value.is_object())
        {
            return JournalConfigMutation {
                changed: false,
                value: Err(()),
            };
        }
        let mut policy = match read_journal_speech_pack_policy_strict(config) {
            Ok(policy) => policy,
            Err(_) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(()),
                };
            }
        };
        let callback = mutate.take().expect("policy mutation callback runs once");
        callback(&mut policy);
        if policy.is_default() && !config.contains_key("transcribe") {
            return JournalConfigMutation {
                changed: false,
                value: Ok((config.clone(), policy)),
            };
        }
        let transcribe = config
            .entry("transcribe".to_owned())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("transcribe checked as object");
        let changed = apply_journal_speech_pack_policy(transcribe, &policy);
        JournalConfigMutation {
            changed,
            value: Ok((config.clone(), policy)),
        }
    })
    .map_err(|error| {
        if root.revalidate_canonical_binding().is_err() {
            return speech_error_box(
                StatusCode::CONFLICT,
                "journal_binding_mismatch",
                "This settings view is showing a different journal.",
                "journal root binding changed during config write",
            );
        }
        match error {
            BoundConfigRefusal::Lock(ExistingParentLockError::Timeout(_)) => speech_error_box(
                StatusCode::CONFLICT,
                "busy",
                "Another settings save is already in progress.",
                "timed out waiting for journal configuration lock",
            ),
            _ => speech_error_box(
                StatusCode::SERVICE_UNAVAILABLE,
                "speech_pack_unavailable",
                "Those speech-pack settings couldn't be saved right now.",
                "journal configuration could not be updated",
            ),
        }
    })?;
    tx.value.map_err(|()| {
        speech_error_box(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "This journal's settings couldn't be updated right now.",
            "transcribe configuration section is malformed",
        )
    })
}

fn has_existing_host_pack(snapshot: &HostPackSnapshot) -> bool {
    snapshot.usable_generation.is_some()
        || snapshot.operation_id.is_some()
        || snapshot.disk_used_bytes > 0
        || snapshot.rollback_available
        || matches!(
            snapshot.state,
            HostPackReadinessState::Downloading
                | HostPackReadinessState::Verifying
                | HostPackReadinessState::OfflineRetrying
                | HostPackReadinessState::MeteredHold
                | HostPackReadinessState::LowDisk
                | HostPackReadinessState::FailedIntegrity
                | HostPackReadinessState::FailedRuntime
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OperationEligibility {
    InstallOrRetry,
    ManageExisting,
}

struct ValidatedAction {
    _target_use: TargetUse,
    root: Arc<JournalRoot>,
    serving_binding: String,
    canonical_tag: &'static str,
    demand: PackDemand,
}

fn validate_action_common(
    journal_root: &Path,
    target_use: &TargetUseOwner,
    service: &SpeechPacksService,
    raw_tag: &str,
    expected_binding: &str,
    eligibility: OperationEligibility,
) -> SpeechResult<ValidatedAction> {
    let expected_binding = expected_binding.trim();
    if expected_binding.is_empty() {
        return Err(speech_error_box(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "A current journal binding id is required for this speech-pack action.",
            "expected_journal_binding_id must be a non-empty string",
        ));
    }

    let CanonicalizeOutcome::Known {
        canonical,
        is_baseline: false,
        ..
    } = service.catalog.canonicalize_for_release(raw_tag)
    else {
        return Err(speech_error_box(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language isn't available for local speech packs on this computer.",
            "requested tag is not a cataloged additional speech language",
        ));
    };

    let (target_guard, root) = begin_bound_speech_use(target_use, journal_root)?;
    revalidate_root(&root)?;
    let serving_binding = journal_binding_id_for(root.canonical_path());
    if expected_binding != serving_binding {
        return Err(speech_error_box(
            StatusCode::CONFLICT,
            "journal_binding_mismatch",
            "This settings view is showing a different journal.",
            "expected_journal_binding_id did not match the serving journal",
        ));
    }

    let config = read_bound_config(&root)?;
    let strict_policy = read_strict_speech_policy(&config)?;
    let effective_catalog = catalog_with_journal_pilots(&service.catalog, &config);
    let active_lane = active_speech_lane_from_config(Some(&config), service.os, service.arch);
    let hosted_admits =
        hosted_admits_catalog_tag(&effective_catalog, &service.hosted_caps, canonical);
    let Some(avail) = effective_catalog.evaluate(
        canonical,
        service.os,
        service.arch,
        active_lane,
        hosted_admits,
    ) else {
        return Err(speech_error_box(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language isn't available for local speech packs on this computer.",
            "requested language has no catalog entry",
        ));
    };
    let Some(demand) = pack_demand_for_language(&effective_catalog, canonical) else {
        return Err(speech_error_box(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language isn't available for local speech packs on this computer.",
            "requested language has no local speech-pack family",
        ));
    };

    let allowed = match eligibility {
        OperationEligibility::InstallOrRetry => {
            active_lane == ActiveSpeechLane::Local && avail.is_optional_local_eligible()
        }
        OperationEligibility::ManageExisting => {
            if avail.is_optional_local_eligible() {
                true
            } else {
                let raw_probe = service.readiness.probe(&demand);
                strict_policy.is_suppressed(canonical) || has_existing_host_pack(&raw_probe)
            }
        }
    };
    if !allowed {
        return Err(speech_error_box(
            StatusCode::BAD_REQUEST,
            "unsupported_language",
            "That language isn't available for local speech packs on this computer.",
            "requested language is not eligible on the active lane or host target",
        ));
    }

    Ok(ValidatedAction {
        _target_use: target_guard,
        root,
        serving_binding,
        canonical_tag: canonical,
        demand,
    })
}

/// Materialize any durable unacknowledged host cold-cancel receipts into portable
/// `config/journal.json` → `transcribe.speech_packs.suppressed_languages`, acknowledging each
/// receipt only after the bound config commit succeeds. Must run while holding the bound
/// `health/speech-pack-policy.lock`.
pub(crate) fn materialize_pending_cold_cancel_receipts(
    root: &Arc<JournalRoot>,
    serving_binding: &str,
    service: &SpeechPacksService,
    lock_options: LockOptions,
) -> SpeechResult<()> {
    revalidate_root(root)?;
    let pending = service
        .control
        .pending_cold_cancel_receipts(serving_binding)
        .map_err(map_control_error_box)?;
    for receipt in pending {
        let CanonicalizeOutcome::Known {
            canonical,
            is_baseline: false,
            ..
        } = canonicalize_speech_language(&receipt.language_tag)
        else {
            continue;
        };
        let _ = mutate_bound_speech_policy(root, lock_options, |policy| {
            policy.suppress(canonical);
        })?;
        revalidate_root(root)?;
        service
            .control
            .acknowledge_cancel_receipt(serving_binding, canonical, receipt.operation_epoch)
            .map_err(map_control_error_box)?;
    }
    Ok(())
}

fn refreshed_speech_packs_projection(
    root: &Arc<JournalRoot>,
    config: &Map<String, Value>,
    service: &SpeechPacksService,
) -> Option<Value> {
    read_settings_speech_projections(
        root.canonical_path(),
        Some(config),
        &service.catalog,
        service.readiness.as_ref(),
        &service.hosted_caps,
        service.os,
        service.arch,
    )
    .speech_packs
}

fn wake_runnable_if_any(
    root: &Arc<JournalRoot>,
    config: &Map<String, Value>,
    service: &SpeechPacksService,
) {
    let sink = service.effective_wake_sink(root.canonical_path());
    let _ = service.wake_coordinator.wake_runnable(
        root.canonical_path(),
        Some(config),
        &service.catalog,
        service.readiness.as_ref(),
        &service.hosted_caps,
        sink.as_ref(),
        service.os,
        service.arch,
    );
}

/// After `transcribe.speech_packs.auto_download` flips `false -> true`, inspect existing portable
/// `config/speech-intent/*.json` waiting records for this journal. Must be invoked with L1
/// `TargetUse` held and L2 `health/speech-pack-policy.lock` released so `ensure_demand` can
/// acquire L2 without self-deadlock. Re-reads bound config strictly before driving demand or
/// waking so concurrent suppression or corrupt config fails closed.
pub(crate) fn drive_waiting_intents_after_auto_download_enabled(
    root: &Arc<JournalRoot>,
    service: &SpeechPacksService,
) {
    if revalidate_root(root).is_err() {
        return;
    }
    let Ok(config) = read_bound_config(root) else {
        return;
    };
    let Ok(policy) = read_journal_speech_pack_policy_strict(&config) else {
        return;
    };
    if !policy.auto_download {
        return;
    }
    let journal_root = root.canonical_path();
    let (records, _) = list_intents(journal_root);
    if records.is_empty() {
        return;
    }
    let effective_catalog = catalog_with_journal_pilots(&service.catalog, &config);
    let active_lane = active_speech_lane_from_config(Some(&config), service.os, service.arch);
    let mut any_runnable = false;

    for record in records {
        let Ok(unit_id) = record.unit_id() else {
            continue;
        };
        let Some(segment_dir) = segment_dir_for_unit(journal_root, &record.unit) else {
            continue;
        };
        let raw_path = segment_dir.join(&record.raw_name);
        let Ok(raw_meta) = fs::symlink_metadata(&raw_path) else {
            continue;
        };
        if !raw_meta.file_type().is_file() || segment_is_tombstoned(&segment_dir) {
            continue;
        }
        let live_size = raw_meta.len();
        if live_size != record.input_size
            || source_is_analyzed(&segment_dir, &record.raw_name, live_size)
            || source_is_exhausted_failed(&segment_dir, &record.raw_name, live_size)
        {
            continue;
        }
        let resolved = resolve_speech_language(SpeechSelectionInput {
            catalog: Some(&effective_catalog),
            existing_bound_intent: Some((record.language.as_str(), record.origin)),
            ..Default::default()
        });
        match evaluate_speech_route(
            &effective_catalog,
            &resolved,
            active_lane,
            service.os,
            service.arch,
            &policy,
            service.readiness.as_ref(),
            &service.hosted_caps,
            true,
        ) {
            SpeechRouteDecision::Wait(wait) => {
                if wait.eligible_for_local_demand
                    && let Some(demand) = wait.demand.as_ref()
                {
                    let claimant_id = claimant_id_for(journal_root, &unit_id);
                    let after = service.readiness.ensure_demand(demand, &claimant_id);
                    if after.usable_now() {
                        any_runnable = true;
                    }
                }
            }
            SpeechRouteDecision::BaselineLocal
            | SpeechRouteDecision::BaselineConfidential
            | SpeechRouteDecision::AdditionalLocal { .. }
            | SpeechRouteDecision::HostedAdditional { .. } => {
                any_runnable = true;
            }
        }
    }

    if any_runnable
        && revalidate_root(root).is_ok()
        && let Ok(fresh_config) = read_bound_config(root)
        && read_journal_speech_pack_policy_strict(&fresh_config).is_ok()
    {
        wake_runnable_if_any(root, &fresh_config, service);
    }
}

pub async fn install(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    tokio::task::spawn_blocking(move || {
        install_blocking(journal_root, target_use, lock_options, service, body)
    })
    .await
    .unwrap_or_else(|_| {
        speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack installation couldn't finish right now.",
            "speech-pack install task terminated unexpectedly",
        )
    })
}

fn install_blocking(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<InstallOrRetryRequest>(&body) else {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "That install request wasn't valid.",
            "request body must be valid JSON with tag and expected_journal_binding_id",
        );
    };

    let action = match validate_action_common(
        &journal_root,
        &target_use,
        &service,
        &req.tag,
        &req.expected_journal_binding_id,
        OperationEligibility::InstallOrRetry,
    ) {
        Ok(action) => action,
        Err(resp) => return *resp,
    };

    let policy_lock = match hold_speech_pack_policy_lock(&action.root, lock_options) {
        Ok(lock) => lock,
        Err(resp) => return *resp,
    };

    // Step 1: Materialize + ack any pending unacknowledged cold-cancel receipts BEFORE admission.
    if let Err(resp) = materialize_pending_cold_cancel_receipts(
        &action.root,
        &action.serving_binding,
        &service,
        lock_options,
    ) {
        return *resp;
    }

    // Step 2: Re-read live portable policy strictly (fail closed on corrupt config) and record
    // whether a pre-existing usable generation was already active for this journal before this call.
    let live_config = match read_bound_config(&action.root) {
        Ok(config) => config,
        Err(resp) => return *resp,
    };
    let live_policy = match read_strict_speech_policy(&live_config) {
        Ok(policy) => policy,
        Err(resp) => return *resp,
    };
    let pre_existing_usable = !live_policy.is_suppressed(action.canonical_tag)
        && service
            .readiness
            .probe(&action.demand)
            .usable_generation
            .is_some();

    // Step 3: Revalidate root binding and commit host install FIRST (allowing 0-network adoption of
    // already-sealed local bytes on metered while leaving suppressed_languages untouched on refusal).
    if let Err(resp) = revalidate_root(&action.root) {
        return *resp;
    }
    let snapshot =
        match service
            .control
            .install(&action.serving_binding, &action.demand, req.allow_metered)
        {
            Ok(snapshot) => snapshot,
            Err(error) => return map_control_error(error),
        };

    // Step 4: On cold immediate terminal failure (pack not usable and not actively downloading or
    // verifying), preserve portable `suppressed_languages` as-is and report truthful `suppressed`.
    // Otherwise clear portable suppression, compensating strictly on the original bound journal
    // and admitted claim epoch if the config write fails.
    let cold_immediate_failure = !snapshot.usable_now()
        && !matches!(
            snapshot.state,
            HostPackReadinessState::Downloading | HostPackReadinessState::Verifying
        );
    let (post_config, suppressed_after) = if cold_immediate_failure {
        (live_config, live_policy.is_suppressed(action.canonical_tag))
    } else {
        match mutate_bound_speech_policy(&action.root, lock_options, |policy| {
            policy.clear_suppression(action.canonical_tag);
        }) {
            Ok((config, _)) => (config, false),
            Err(err_resp) => {
                if revalidate_root(&action.root).is_ok() {
                    service.control.rollback_uncommitted_install(
                        &action.serving_binding,
                        &action.demand,
                        &snapshot,
                        pre_existing_usable,
                    );
                }
                return *err_resp;
            }
        }
    };

    // Release L2 policy lock while keeping L1 TargetUse held across wake dispatch.
    drop(policy_lock);

    if snapshot.usable_now() {
        wake_runnable_if_any(&action.root, &post_config, &service);
    }

    let mut payload = json!({
        "status": snapshot.effective_state().as_str(),
        "tag": action.canonical_tag,
        "usable_now": snapshot.usable_now(),
        "update_status": snapshot.update_status.as_str(),
        "suppressed": suppressed_after,
        "journal_binding_id": action.serving_binding,
        "operation_id": snapshot.operation_id,
    });
    if let Some(speech_packs) =
        refreshed_speech_packs_projection(&action.root, &post_config, &service)
    {
        payload["speech_packs"] = speech_packs;
    }
    json_response(payload)
}

pub async fn cancel(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    tokio::task::spawn_blocking(move || {
        cancel_blocking(journal_root, target_use, lock_options, service, body)
    })
    .await
    .unwrap_or_else(|_| {
        speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack cancellation couldn't finish right now.",
            "speech-pack cancel task terminated unexpectedly",
        )
    })
}

fn cancel_blocking(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<CancelRequest>(&body) else {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "That cancel request wasn't valid.",
            "request body must be valid JSON with tag, expected_journal_binding_id, and expected_operation_id",
        );
    };
    let expected_operation_id = req.expected_operation_id.trim();
    if expected_operation_id.is_empty() {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "An active operation id is required to cancel a download.",
            "expected_operation_id must be a non-empty string",
        );
    }

    let action = match validate_action_common(
        &journal_root,
        &target_use,
        &service,
        &req.tag,
        &req.expected_journal_binding_id,
        OperationEligibility::ManageExisting,
    ) {
        Ok(action) => action,
        Err(resp) => return *resp,
    };

    let _policy_lock = match hold_speech_pack_policy_lock(&action.root, lock_options) {
        Ok(lock) => lock,
        Err(resp) => return *resp,
    };

    if let Err(resp) = revalidate_root(&action.root) {
        return *resp;
    }
    let result = match service.control.cancel(
        &action.serving_binding,
        &action.demand,
        expected_operation_id,
    ) {
        Ok(result) => result,
        Err(error) => return map_control_error(error),
    };

    let post_config = if !result.cancelled_update_only {
        let (config, _) = match mutate_bound_speech_policy(&action.root, lock_options, |policy| {
            policy.suppress(action.canonical_tag);
        }) {
            Ok(updated) => updated,
            Err(resp) => return *resp,
        };
        if let Some(op_epoch) = result.operation_epoch
            && revalidate_root(&action.root).is_ok()
        {
            let _ = service.control.acknowledge_cancel_receipt(
                &action.serving_binding,
                action.canonical_tag,
                op_epoch,
            );
        }
        config
    } else {
        match read_bound_config(&action.root) {
            Ok(config) => config,
            Err(resp) => return *resp,
        }
    };

    let mut payload = json!({
        "status": "cancelled",
        "tag": action.canonical_tag,
        "cancelled_update_only": result.cancelled_update_only,
        "idempotent_replay": result.idempotent_replay,
        "suppressed": !result.cancelled_update_only,
        "journal_binding_id": action.serving_binding,
        "operation_id": result.snapshot.operation_id,
    });
    if let Some(speech_packs) =
        refreshed_speech_packs_projection(&action.root, &post_config, &service)
    {
        payload["speech_packs"] = speech_packs;
    }
    json_response(payload)
}

pub async fn retry(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    tokio::task::spawn_blocking(move || {
        retry_blocking(journal_root, target_use, lock_options, service, body)
    })
    .await
    .unwrap_or_else(|_| {
        speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack retry couldn't finish right now.",
            "speech-pack retry task terminated unexpectedly",
        )
    })
}

fn retry_blocking(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<InstallOrRetryRequest>(&body) else {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "That retry request wasn't valid.",
            "request body must be valid JSON with tag and expected_journal_binding_id",
        );
    };

    let action = match validate_action_common(
        &journal_root,
        &target_use,
        &service,
        &req.tag,
        &req.expected_journal_binding_id,
        OperationEligibility::InstallOrRetry,
    ) {
        Ok(action) => action,
        Err(resp) => return *resp,
    };

    let policy_lock = match hold_speech_pack_policy_lock(&action.root, lock_options) {
        Ok(lock) => lock,
        Err(resp) => return *resp,
    };

    if let Err(resp) = materialize_pending_cold_cancel_receipts(
        &action.root,
        &action.serving_binding,
        &service,
        lock_options,
    ) {
        return *resp;
    }

    let live_config = match read_bound_config(&action.root) {
        Ok(config) => config,
        Err(resp) => return *resp,
    };
    let live_policy = match read_strict_speech_policy(&live_config) {
        Ok(policy) => policy,
        Err(resp) => return *resp,
    };
    if live_policy.is_suppressed(action.canonical_tag) {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "This speech pack is turned off for this journal; choose install to turn it back on.",
            "retry cannot lift an explicit per-language opt-out",
        );
    }

    if let Err(resp) = revalidate_root(&action.root) {
        return *resp;
    }
    let snapshot =
        match service
            .control
            .retry(&action.serving_binding, &action.demand, req.allow_metered)
        {
            Ok(snapshot) => snapshot,
            Err(error) => return map_control_error(error),
        };

    drop(policy_lock);

    if snapshot.usable_now() && snapshot.update_status == PackUpdateStatus::None {
        wake_runnable_if_any(&action.root, &live_config, &service);
    }

    let mut payload = json!({
        "status": snapshot.effective_state().as_str(),
        "tag": action.canonical_tag,
        "usable_now": snapshot.usable_now(),
        "update_status": snapshot.update_status.as_str(),
        "journal_binding_id": action.serving_binding,
        "operation_id": snapshot.operation_id,
    });
    if let Some(speech_packs) =
        refreshed_speech_packs_projection(&action.root, &live_config, &service)
    {
        payload["speech_packs"] = speech_packs;
    }
    json_response(payload)
}

pub async fn remove(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    tokio::task::spawn_blocking(move || {
        remove_blocking(journal_root, target_use, lock_options, service, body)
    })
    .await
    .unwrap_or_else(|_| {
        speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack removal couldn't finish right now.",
            "speech-pack remove task terminated unexpectedly",
        )
    })
}

fn remove_blocking(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<TagBindingRequest>(&body) else {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "That remove request wasn't valid.",
            "request body must be valid JSON with tag and expected_journal_binding_id",
        );
    };

    let action = match validate_action_common(
        &journal_root,
        &target_use,
        &service,
        &req.tag,
        &req.expected_journal_binding_id,
        OperationEligibility::ManageExisting,
    ) {
        Ok(action) => action,
        Err(resp) => return *resp,
    };

    let _policy_lock = match hold_speech_pack_policy_lock(&action.root, lock_options) {
        Ok(lock) => lock,
        Err(resp) => return *resp,
    };

    // Persist portable opt-out FIRST so the language stays suppressed even if host removal fails.
    let (post_config, _) = match mutate_bound_speech_policy(&action.root, lock_options, |policy| {
        policy.suppress(action.canonical_tag);
    }) {
        Ok(updated) => updated,
        Err(resp) => return *resp,
    };

    if let Err(resp) = revalidate_root(&action.root) {
        return *resp;
    }
    let result = match service
        .control
        .remove(&action.serving_binding, &action.demand)
    {
        Ok(result) => result,
        Err(error) => return map_control_error(error),
    };

    let mut payload = json!({
        "status": "removed",
        "tag": action.canonical_tag,
        "reclaimed_bytes": result.reclaimed_bytes,
        "deferred_reclaim": result.deferred_reclaim,
        "suppressed": true,
        "journal_binding_id": action.serving_binding,
    });
    if let Some(speech_packs) =
        refreshed_speech_packs_projection(&action.root, &post_config, &service)
    {
        payload["speech_packs"] = speech_packs;
    }
    json_response(payload)
}

pub async fn rollback(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    tokio::task::spawn_blocking(move || {
        rollback_blocking(journal_root, target_use, lock_options, service, body)
    })
    .await
    .unwrap_or_else(|_| {
        speech_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
            "Speech-pack rollback couldn't finish right now.",
            "speech-pack rollback task terminated unexpectedly",
        )
    })
}

fn rollback_blocking(
    journal_root: std::path::PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    service: SpeechPacksService,
    body: Bytes,
) -> Response {
    let Ok(req) = serde_json::from_slice::<TagBindingRequest>(&body) else {
        return speech_error(
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
            "That rollback request wasn't valid.",
            "request body must be valid JSON with tag and expected_journal_binding_id",
        );
    };

    let action = match validate_action_common(
        &journal_root,
        &target_use,
        &service,
        &req.tag,
        &req.expected_journal_binding_id,
        OperationEligibility::ManageExisting,
    ) {
        Ok(action) => action,
        Err(resp) => return *resp,
    };

    let policy_lock = match hold_speech_pack_policy_lock(&action.root, lock_options) {
        Ok(lock) => lock,
        Err(resp) => return *resp,
    };

    if let Err(resp) = materialize_pending_cold_cancel_receipts(
        &action.root,
        &action.serving_binding,
        &service,
        lock_options,
    ) {
        return *resp;
    }

    let live_config = match read_bound_config(&action.root) {
        Ok(config) => config,
        Err(resp) => return *resp,
    };
    let live_policy = match read_strict_speech_policy(&live_config) {
        Ok(policy) => policy,
        Err(resp) => return *resp,
    };
    if live_policy.is_suppressed(action.canonical_tag) {
        return speech_error(
            StatusCode::CONFLICT,
            "rollback_unavailable",
            "No previous verified speech pack is available to restore.",
            "cannot roll back an opted-out language",
        );
    }

    if let Err(resp) = revalidate_root(&action.root) {
        return *resp;
    }
    let snapshot = match service
        .control
        .rollback(&action.serving_binding, &action.demand)
    {
        Ok(snapshot) => snapshot,
        Err(error) => return map_control_error(error),
    };

    drop(policy_lock);

    if snapshot.usable_now() {
        wake_runnable_if_any(&action.root, &live_config, &service);
    }

    let mut payload = json!({
        "status": "rolled_back",
        "tag": action.canonical_tag,
        "usable_now": snapshot.usable_now(),
        "rollback_available": snapshot.rollback_available,
        "journal_binding_id": action.serving_binding,
    });
    if let Some(speech_packs) =
        refreshed_speech_packs_projection(&action.root, &live_config, &service)
    {
        payload["speech_packs"] = speech_packs;
    }
    json_response(payload)
}

/// Read-only offline attribution and licence notices (`GET /app/settings/api/speech-packs/notices/{tag}`).
///
/// Enters [`OwnerReadRole::SettingsSpeechPackNotices`] on the blocking pool BEFORE tag/catalog
/// validation so owner-read isolation tests observe the role even on dark default fixtures.
/// Performs zero network I/O and zero filesystem or `.lock` writes. Enforces dark and unenrolled
/// pilot gating (`404 notices_unavailable` unless the effective catalog offer is `Ga` /
/// `PilotEnrolled` or this journal already holds an installed generation).
pub async fn notices(
    journal_root: std::path::PathBuf,
    service: SpeechPacksService,
    AxumPath(tag): AxumPath<String>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::SettingsSpeechPackNotices, move || {
        let CanonicalizeOutcome::Known {
            canonical,
            is_baseline: false,
            ..
        } = service.catalog.canonicalize_for_release(&tag)
        else {
            return speech_error(
                StatusCode::BAD_REQUEST,
                "unsupported_language",
                "That language isn't available for local speech packs on this computer.",
                "requested tag is not a cataloged additional speech language",
            );
        };
        let config = read_journal_config(&journal_root)
            .ok()
            .and_then(|read| read.config);
        let effective_catalog =
            catalog_with_optional_journal_pilots(&service.catalog, config.as_ref());
        let active_lane = active_speech_lane_from_config(config.as_ref(), service.os, service.arch);
        let Some(demand) = pack_demand_for_language(&effective_catalog, canonical) else {
            return speech_error(
                StatusCode::NOT_FOUND,
                "notices_unavailable",
                "Attribution notices aren't available for this speech pack.",
                "requested language has no local speech-pack notices",
            );
        };
        let offer_visible = effective_catalog
            .evaluate(canonical, service.os, service.arch, active_lane, false)
            .is_some_and(|avail| {
                matches!(
                    avail.offer_state,
                    OfferState::Ga | OfferState::PilotEnrolled
                )
            });
        if !offer_visible && service.readiness.probe(&demand).usable_generation.is_none() {
            return speech_error(
                StatusCode::NOT_FOUND,
                "notices_unavailable",
                "Attribution notices aren't available for this speech pack.",
                "speech-pack notices are not available for dark or unenrolled languages",
            );
        }
        match service.control.read_notices(&demand) {
            Ok(bundle) => json_response(json!({
                "tag": canonical,
                "family_id": bundle.family_id,
                "generation_id": bundle.generation_id,
                "title": bundle.title,
                "text": bundle.text,
            })),
            Err(error) => map_control_error(error),
        }
    })
    .await
}

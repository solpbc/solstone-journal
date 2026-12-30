// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner-facing brain inspection and fenced refresh orchestration.

mod owner_copy;
pub use owner_copy::{config_failure_in, human_text_in};

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration as StdDuration, SystemTime};

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};
pub use solstone_core_brain::BundledRuntimePrerequisiteAssessment;
use solstone_core_brain::{
    BeginPrerequisiteRenewal, BeginRefreshError, WriterError, abandon_refresh_checked,
    assess_bundled_runtime_prerequisite, begin_prerequisite_renewal_checked, begin_refresh_checked,
    brain_refresh_lease_path, brain_state_path, bundled_runtime_desired_fingerprint,
    derive_active_brain_lane, evidence_component_for_reason, finish_prerequisite_renewal_checked,
    finish_refresh_checked, inspect_brain_state, is_valid_evidence_reason,
    load_existing_fingerprint_key, probe_file_lease_held, read_journal_config,
    spp_reason_diagnostic, valid_spp_reason,
};
use solstone_core_generate::{
    Cancellation, ClientError, ContentPart, GenerateRequest, GenerateResponse, GeneratedResponse,
    HEALTH_BRAIN_GENERATE_CONTEXT,
};
use solstone_core_spp_ratls::AttestationSession;
use solstone_core_time::{parse_rfc3339, utc_rfc3339};

pub use solstone_core_brain::{
    BrainObservation, BrainObservationSink, ObservationCaller, ObservationFailure,
    ObservationOutcome, ObservationPhase,
};

const COMPONENTS: [&str; 3] = ["configuration", "lane_prerequisites", "generate"];

#[derive(Clone, Debug, PartialEq)]
pub struct OwnerRefreshOptions {
    pub expected_fingerprint: Option<String>,
    pub expected_active_fingerprint: bool,
    pub expect_active_fingerprint_absent: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OwnerView {
    pub aggregate_state: String,
    pub reason_code: Option<String>,
    /// The reason the terminal words, when it isn't `reason_code`.
    pub worded_reason: Option<String>,
    pub lane: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub fingerprint_sha256: Option<String>,
    pub failing_component: Option<String>,
    pub observed_at: Option<String>,
    pub expires_at: Option<String>,
    pub path: Option<String>,
    pub checked_age: Option<String>,
    pub transient: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OwnerRefreshOutcome {
    PersistedReady {
        view: OwnerView,
    },
    PersistedNonReady {
        view: OwnerView,
        reason_code: String,
    },
    Busy {
        view: OwnerView,
    },
    StaleExpectedFingerprint {
        view: OwnerView,
    },
    LostFence {
        view: OwnerView,
    },
    OperationalFailure {
        message: String,
    },
    /// The caller stopped before the refresh or abandon writer.
    Cancelled,
}

pub trait OwnerProbe {
    fn diagnostic_locale(&self) -> &str {
        solstone_core_cli_copy::ENGLISH
    }

    fn process_overrides(&self) -> bool {
        true
    }
    fn bundled_runtime_fingerprint(
        &self,
        journal: &Path,
        config: &Map<String, Value>,
    ) -> Option<String>;
    fn assess_bundled_runtime(
        &self,
        journal: &Path,
        expected: Option<&str>,
    ) -> BundledRuntimePrerequisiteAssessment;
    fn execute_generate(
        &self,
        request: &GenerateRequest,
        journal: &Path,
        config: &Map<String, Value>,
        cancellation: &Cancellation,
    ) -> Result<GenerateResponse, ClientError>;
    fn after_permit_acquired(&self, _journal: &Path) {}
}

pub trait OwnerSppPrerequisite {
    fn assess(&self, journal: &Path, config: &Map<String, Value>, now: Timestamp) -> Value;
}

pub struct ProductionSppPrerequisite;

impl OwnerSppPrerequisite for ProductionSppPrerequisite {
    fn assess(&self, journal: &Path, config: &Map<String, Value>, now: Timestamp) -> Value {
        spp_prerequisite(journal, config, now)
    }
}

pub fn bundled_runtime_fingerprint(journal: &Path, config: &Map<String, Value>) -> Option<String> {
    current_bundled_runtime_fingerprint(journal, config, None)
}

pub fn assess_bundled_runtime(
    journal: &Path,
    expected: Option<&str>,
) -> BundledRuntimePrerequisiteAssessment {
    assess_bundled_runtime_prerequisite(journal, expected)
}

pub struct RespondWithConfigProbe {
    pub runtime: solstone_core_generate_wire::EndpointRuntime,
}

impl OwnerProbe for RespondWithConfigProbe {
    fn process_overrides(&self) -> bool {
        false
    }
    fn bundled_runtime_fingerprint(
        &self,
        journal: &Path,
        config: &Map<String, Value>,
    ) -> Option<String> {
        bundled_runtime_fingerprint(journal, config)
    }

    fn assess_bundled_runtime(
        &self,
        journal: &Path,
        expected: Option<&str>,
    ) -> BundledRuntimePrerequisiteAssessment {
        assess_bundled_runtime(journal, expected)
    }

    fn execute_generate(
        &self,
        request: &GenerateRequest,
        journal: &Path,
        config: &Map<String, Value>,
        cancellation: &Cancellation,
    ) -> Result<GenerateResponse, ClientError> {
        solstone_core_generate_wire::respond_with_config(
            request,
            &self.runtime,
            journal,
            config,
            |journal| {
                solstone_core_callosum::local_inference_refresh(journal).map(|refresh| {
                    solstone_core_local::LocalInferenceAuthority::new(
                        0,
                        0,
                        String::new(),
                        Some(refresh),
                    )
                })
            },
            cancellation,
        )
        .map_err(ClientError::Decode)
    }
}

pub fn refresh(
    journal: &Path,
    options: &OwnerRefreshOptions,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> OwnerRefreshOutcome {
    refresh_observed(journal, options, probe, spp, cancelled, None)
}

pub fn refresh_observed(
    journal: &Path,
    options: &OwnerRefreshOptions,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    observation: Option<&BrainObservation>,
) -> OwnerRefreshOutcome {
    let outcome = refresh_inner(journal, options, probe, spp, cancelled, observation);
    if let Some(observation) = observation {
        let tag = match &outcome {
            OwnerRefreshOutcome::PersistedReady { .. } => ObservationOutcome::Ready,
            OwnerRefreshOutcome::PersistedNonReady { .. } => ObservationOutcome::NonReady,
            OwnerRefreshOutcome::Busy { .. } => ObservationOutcome::Busy,
            OwnerRefreshOutcome::StaleExpectedFingerprint { .. } => {
                ObservationOutcome::StaleExpectedFingerprint
            }
            OwnerRefreshOutcome::LostFence { .. } => ObservationOutcome::LostFence,
            OwnerRefreshOutcome::OperationalFailure { .. } => {
                ObservationOutcome::OperationalFailure
            }
            OwnerRefreshOutcome::Cancelled => ObservationOutcome::Cancelled,
        };
        observation.outcome(ObservationPhase::Terminal, tag);
    }
    outcome
}

fn refresh_inner(
    journal: &Path,
    options: &OwnerRefreshOptions,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    observation: Option<&BrainObservation>,
) -> OwnerRefreshOutcome {
    if options.expected_fingerprint.is_some() && options.expect_active_fingerprint_absent {
        return OwnerRefreshOutcome::StaleExpectedFingerprint {
            view: transient_view("stale_expected_fingerprint", &empty_view()),
        };
    }
    let mut config = match read_journal_config(journal) {
        Ok(read) => read.config.unwrap_or_default(),
        Err(error) => {
            return OwnerRefreshOutcome::OperationalFailure {
                message: config_failure_in(error, probe.diagnostic_locale()),
            };
        }
    };
    // This parent owns the health probe's turn, including a Generate child.
    // Wait before capturing time, credentials or a checking lease: admission
    // is not part of the probe's deadline or the lifetime of its evidence.
    let own_endpoint = if probe.process_overrides() {
        matches!(
            solstone_core_generate_wire::resolve_lane(&config).1,
            solstone_core_generate_wire::LaneOutcome::ByoEndpoint(_)
        )
    } else {
        derive_active_brain_lane(&config).lane.as_deref() == Some("byo-endpoint")
    };
    let _model_turn = if own_endpoint {
        if probe_file_lease_held(&brain_refresh_lease_path(journal)).unwrap_or(false) {
            return OwnerRefreshOutcome::Busy {
                view: transient_view("busy", &owner_view(journal, &config, Timestamp::now())),
            };
        }
        let turn = match solstone_core_local::admission::wait_for_model_call(
            journal,
            solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancelled,
        ) {
            Ok(turn) => Some(turn),
            Err(solstone_core_local::admission::CheckedAdmissionError::Cancelled) => {
                return OwnerRefreshOutcome::Cancelled;
            }
            Err(solstone_core_local::admission::CheckedAdmissionError::Admission(error)) => {
                log::warn!(
                    "model call line is unavailable, so this check runs unordered: {error:?}"
                );
                None
            }
        };
        config = match read_journal_config(journal) {
            Ok(read) => read.config.unwrap_or_default(),
            Err(error) => {
                return OwnerRefreshOutcome::OperationalFailure {
                    message: config_failure_in(error, probe.diagnostic_locale()),
                };
            }
        };
        turn
    } else {
        None
    };
    let now = Timestamp::now();
    let before = owner_view(journal, &config, now);
    let initial_resolution = derive_active_brain_lane(&config);
    let bundled_runtime_fingerprint = probe.bundled_runtime_fingerprint(journal, &config);
    if let Some(expected) = options.expected_fingerprint.as_deref() {
        let actual = if options.expected_active_fingerprint {
            // The record may describe a previous provider. Compare the
            // planner's selection to current settings, as the writer will
            // again under its lease. Never create a key during preflight.
            load_existing_fingerprint_key(journal).and_then(|key| {
                solstone_core_brain::build_active_brain_fingerprint(
                    &config,
                    &key,
                    bundled_runtime_fingerprint.clone().map(Value::String),
                    Some(journal),
                )
                .ok()
                .flatten()
            })
        } else {
            (initial_resolution.lane.as_deref() == Some("bundled"))
                .then(|| bundled_runtime_fingerprint.clone())
                .flatten()
        };
        if actual.as_deref() != Some(expected) {
            return OwnerRefreshOutcome::StaleExpectedFingerprint {
                view: transient_view("stale_expected_fingerprint", &empty_view()),
            };
        }
    }
    if before.reason_code.as_deref() == Some("configuration_invalid") {
        return persisted(before);
    }
    if options.expected_fingerprint.is_some()
        && !options.expected_active_fingerprint
        && before.aggregate_state == "ready"
    {
        return OwnerRefreshOutcome::PersistedReady { view: before };
    }
    // When bundled local is intentionally unloaded for off-hours or battery
    // pause and the brain record is already ready for the same runtime, keep
    // that ready state instead of probing a stopped server or opening a lease.
    if initial_resolution.lane.as_deref() == Some("bundled") && before.aggregate_state == "ready" {
        let runtime = probe.assess_bundled_runtime(journal, bundled_runtime_fingerprint.as_deref());
        if runtime.reason_code.is_none()
            && runtime.phase.as_deref() == Some("not-desired")
            && matches!(
                runtime.runtime_reason.as_deref(),
                Some("deferred-window-closed" | "paused-on-battery")
            )
        {
            return OwnerRefreshOutcome::PersistedReady { view: before };
        }
    }
    // Reconcile a genuine correction from another process before the refresh
    // captures its generation. A refusal remains eligible for this owner's
    // ordinary correction probe; unreadable authority remains a real failure.
    if let Some(target) = RefreshCredential::from_config(&config) {
        let admission = solstone_core_journal_io::JournalRoot::open(journal)
            .map_err(|error| error.to_string())
            .and_then(|root| {
                solstone_core_brain::classify_credential_admission_bound(
                    std::sync::Arc::new(root),
                    journal,
                    target.target(),
                    validation_entry(&config, target.provider()),
                )
                .map_err(|error| owner_copy::writer_detail(&error, probe.diagnostic_locale()))
            });
        if let Err(error) = admission {
            return OwnerRefreshOutcome::OperationalFailure {
                message: owner_copy::check_failure(&error, probe.diagnostic_locale()),
            };
        }
    }
    let admit = writer_checkpoint(cancelled);
    let mut permit = match begin_refresh_checked(
        journal,
        now,
        None,
        if options.expected_active_fingerprint {
            options.expected_fingerprint.as_deref()
        } else {
            None
        },
        options.expect_active_fingerprint_absent,
        bundled_runtime_fingerprint.clone(),
        &admit,
    ) {
        Ok(Some(permit)) => permit,
        Ok(None) => {
            if probe_file_lease_held(&brain_refresh_lease_path(journal)).unwrap_or(false) {
                return OwnerRefreshOutcome::Busy {
                    view: transient_view("busy", &before),
                };
            }
            let current = owner_view(journal, &config, Timestamp::now());
            return persisted(current);
        }
        Err(BeginRefreshError::ExpectedFingerprintStale(_)) => {
            return OwnerRefreshOutcome::StaleExpectedFingerprint {
                view: transient_view("stale_expected_fingerprint", &empty_view()),
            };
        }
        Err(BeginRefreshError::Writer(WriterError::Cancelled(_))) => {
            return OwnerRefreshOutcome::Cancelled;
        }
        Err(BeginRefreshError::Writer(error)) => {
            let locale = probe.diagnostic_locale();
            return OwnerRefreshOutcome::OperationalFailure {
                message: owner_copy::check_failure(
                    &owner_copy::writer_detail(&error, locale),
                    locale,
                ),
            };
        }
        Err(BeginRefreshError::InvalidArgument(detail)) => {
            let locale = probe.diagnostic_locale();
            return OwnerRefreshOutcome::OperationalFailure {
                message: owner_copy::check_failure(&detail.render(locale), locale),
            };
        }
    };

    if let Some(observation) = observation {
        observation.permit(&permit);
    }
    probe.after_permit_acquired(journal);

    let checking_config = match read_journal_config(journal) {
        Ok(read) => read.config.unwrap_or_default(),
        Err(_) => {
            return abandon_probe_failure(journal, &config, permit, now, cancelled, observation);
        }
    };
    let key = load_existing_fingerprint_key(journal);
    let recomputed = key.as_ref().and_then(|key| {
        solstone_core_brain::build_active_brain_fingerprint(
            &checking_config,
            key,
            bundled_runtime_fingerprint.clone().map(Value::String),
            Some(journal),
        )
        .ok()
        .flatten()
    });
    if recomputed.as_deref() != Some(permit.fingerprint_sha256.as_str()) {
        trace_failure(
            observation,
            ObservationPhase::Permit,
            ObservationFailure::RecomputedFingerprint,
        );
        drop(permit);
        return OwnerRefreshOutcome::LostFence {
            view: transient_view("lost_fence", &empty_view()),
        };
    }

    let checking_view = owner_view(journal, &checking_config, Timestamp::now());
    let (Some(lane), Some(_provider), Some(_model)) = (
        checking_view.lane.as_deref(),
        checking_view.provider.as_deref(),
        checking_view.model.as_deref(),
    ) else {
        return abandon_probe_failure(
            journal,
            &checking_config,
            permit,
            now,
            cancelled,
            observation,
        );
    };

    let credential_target = RefreshCredential::from_config(&checking_config);
    let credential_witness = match credential_target.as_ref() {
        Some(target) => {
            if !target.matches(&checking_config, probe.process_overrides()) {
                trace_failure(
                    observation,
                    ObservationPhase::Permit,
                    ObservationFailure::CredentialBinding,
                );
                return OwnerRefreshOutcome::LostFence {
                    view: transient_view("lost_fence", &empty_view()),
                };
            }
            match solstone_core_brain::capture_credential_validation_bound(
                permit.admitted_root(),
                journal,
                target.target(),
            ) {
                Ok(witness) => Some(witness),
                Err(error) => {
                    return OwnerRefreshOutcome::OperationalFailure {
                        message: owner_copy::check_failure(
                            &owner_copy::writer_detail(&error, probe.diagnostic_locale()),
                            probe.diagnostic_locale(),
                        ),
                    };
                }
            }
        }
        None => None,
    };
    // A correction racing the preliminary read must invalidate this permit,
    // before the actual probe. Never rebind the permit to the witness's epoch.
    if permit.checkpoint(journal).is_err() {
        trace_failure(
            observation,
            ObservationPhase::Permit,
            ObservationFailure::PermitCheckpointFailed,
        );
        return OwnerRefreshOutcome::LostFence {
            view: transient_view("lost_fence", &empty_view()),
        };
    }
    let prior_validation = credential_target
        .as_ref()
        .and_then(|target| validation_entry(&checking_config, target.provider()).cloned());
    let needs_credential_retirement = match (
        credential_target.as_ref(),
        credential_witness.as_ref(),
        key.as_ref(),
    ) {
        (Some(target), Some(witness), Some(key)) => {
            witness.has_matching_rejection()
                || matches!(
                    solstone_core_brain::classify_stored_binding(
                        prior_validation.as_ref(),
                        Some(key),
                        Some(&target.hmac(key))
                    ),
                    solstone_core_brain::StoredCredentialBinding::Matches
                        | solstone_core_brain::StoredCredentialBinding::Corrupt
                )
        }
        _ => false,
    };
    let outcome = probe_outcome(
        journal,
        &checking_config,
        lane,
        bundled_runtime_fingerprint.as_deref(),
        now,
        probe,
        spp,
        cancelled,
    );
    if let Some(witness) = credential_witness.as_ref() {
        permit.share_credential_publication_budget(witness);
    }
    let finish_bundled_runtime_fingerprint = (lane == "bundled")
        .then(|| probe.bundled_runtime_fingerprint(journal, &checking_config))
        .flatten();
    if cancelled() {
        return OwnerRefreshOutcome::Cancelled;
    }
    let refresh_root = permit.admitted_root();
    let rejection_reason = outcome
        .evidence
        .get("generate")
        .and_then(|generate| generate.get("reason_code"))
        .and_then(Value::as_str);
    let rejected = rejection_reason == Some("provider_key_invalid")
        || (rejection_reason == Some("provider_key_missing")
            && matches!(credential_target.as_ref(), Some(RefreshCredential::Endpoint { credential, .. }) if credential.is_empty()));
    let rejection_receipt = if rejected
        && let (Some(target), Some(witness)) =
            (credential_target.as_ref(), credential_witness.as_ref())
    {
        let checkpoint = || {
            admit()?;
            refresh_root
                .revalidate_canonical_binding()
                .map_err(|error| error.to_string())?;
            if solstone_core_journal_io::JournalRoot::open(journal)
                .map_err(|error| error.to_string())?
                .identity()
                != refresh_root.identity()
            {
                return Err("admitted journal path changed".to_owned());
            }
            Ok(())
        };
        match solstone_core_brain::retain_current_credential_rejection_bound(
            journal,
            target.target(),
            witness,
            &checkpoint,
            &|config| target.matches(config, probe.process_overrides()),
            None,
        ) {
            Ok(Some(receipt)) => Some(receipt),
            Ok(None) | Err(solstone_core_brain::CredentialRejectionFailure::Refused(_)) => {
                return OwnerRefreshOutcome::LostFence {
                    view: transient_view("lost_fence", &empty_view()),
                };
            }
            Err(solstone_core_brain::CredentialRejectionFailure::Unpublished) => {
                let missing = matches!(target,
                    RefreshCredential::Endpoint { credential, .. } if credential.is_empty());
                return OwnerRefreshOutcome::OperationalFailure {
                    message: owner_copy::credential_failure(missing, probe.diagnostic_locale()),
                };
            }
        }
    } else {
        if let (Some(witness), Some(key)) = (credential_witness.as_ref(), key.as_ref())
            && witness.checkpoint_with_binding_key(key).is_err()
        {
            return OwnerRefreshOutcome::LostFence {
                view: transient_view("lost_fence", &empty_view()),
            };
        }
        None
    };
    let finished = if let Some(receipt) = rejection_receipt {
        solstone_core_brain::finish_refresh_rejected_checked(
            journal,
            permit,
            outcome.evidence,
            Timestamp::now(),
            finish_bundled_runtime_fingerprint,
            receipt,
            &admit,
        )
    } else {
        finish_refresh_checked(
            journal,
            permit,
            outcome.evidence,
            Timestamp::now(),
            finish_bundled_runtime_fingerprint,
            &admit,
        )
    };
    if let Ok(record) = &finished {
        observe_publication(observation, ObservationPhase::Finish, record);
    } else if let (Some(observation), Err(error)) = (observation, &finished) {
        observation.writer_failure(ObservationPhase::Finish, error);
    }
    if finished.is_err() {
        if cancelled() {
            return OwnerRefreshOutcome::Cancelled;
        }
        return OwnerRefreshOutcome::LostFence {
            view: transient_view("lost_fence", &empty_view()),
        };
    }
    if outcome.credential_valid
        && let (Some(target), Some(witness), Some(key)) =
            (credential_target.as_ref(), credential_witness, key.as_ref())
        && let Err(error) = settle_refresh_credential(
            journal,
            target,
            witness,
            key,
            prior_validation.as_ref(),
            outcome.probe_reason,
            probe.process_overrides(),
            needs_credential_retirement,
            probe.diagnostic_locale(),
            &admit,
        )
    {
        trace_failure(
            observation,
            ObservationPhase::CredentialSettlement,
            ObservationFailure::CredentialSettlementFailed,
        );
        return OwnerRefreshOutcome::OperationalFailure {
            message: owner_copy::check_failure(&error, probe.diagnostic_locale()),
        };
    }
    let committed_config =
        match solstone_core_journal_config::read_journal_config_bound(&refresh_root) {
            Ok(read) => read.config.unwrap_or_default(),
            Err(error) => {
                return OwnerRefreshOutcome::OperationalFailure {
                    message: owner_copy::config_check_failure_in(error, probe.diagnostic_locale()),
                };
            }
        };
    let committed = owner_view(journal, &committed_config, Timestamp::now());
    if refresh_root.revalidate_canonical_binding().is_err()
        || !solstone_core_journal_io::JournalRoot::open(journal)
            .is_ok_and(|root| root.identity() == refresh_root.identity())
    {
        trace_failure(
            observation,
            ObservationPhase::RootBinding,
            ObservationFailure::RootBindingFailed,
        );
        return OwnerRefreshOutcome::LostFence {
            view: transient_view("lost_fence", &empty_view()),
        };
    }
    persisted(committed)
}

fn writer_checkpoint(
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> impl Fn() -> Result<(), String> + '_ {
    move || {
        if cancelled() {
            Err("cancelled".to_owned())
        } else {
            Ok(())
        }
    }
}

fn abandon_probe_failure(
    journal: &Path,
    fallback_config: &Map<String, Value>,
    permit: solstone_core_brain::BrainRefreshPermit,
    now: Timestamp,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    observation: Option<&BrainObservation>,
) -> OwnerRefreshOutcome {
    if cancelled() {
        drop(permit);
        return OwnerRefreshOutcome::Cancelled;
    }
    match abandon_refresh_checked(
        journal,
        permit,
        "probe_internal_error",
        Map::new(),
        now,
        &writer_checkpoint(cancelled),
    ) {
        Ok(record) => observe_publication(observation, ObservationPhase::Abandon, &record),
        Err(WriterError::Cancelled(_)) => return OwnerRefreshOutcome::Cancelled,
        Err(error) => {
            if let Some(observation) = observation {
                observation.writer_failure(ObservationPhase::Abandon, &error);
            }
            return OwnerRefreshOutcome::LostFence {
                view: transient_view("lost_fence", &empty_view()),
            };
        }
    }
    let config = read_journal_config(journal)
        .ok()
        .and_then(|read| read.config)
        .unwrap_or_else(|| fallback_config.clone());
    let committed = owner_view(journal, &config, Timestamp::now());
    persisted(committed)
}

pub fn renew_prerequisites(
    journal: &Path,
    expected_fingerprint: Option<&str>,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> OwnerRefreshOutcome {
    renew_prerequisites_observed(journal, expected_fingerprint, probe, spp, cancelled, None)
}

pub fn renew_prerequisites_observed(
    journal: &Path,
    expected_fingerprint: Option<&str>,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    observation: Option<&BrainObservation>,
) -> OwnerRefreshOutcome {
    let outcome = renew_prerequisites_inner(
        journal,
        expected_fingerprint,
        probe,
        spp,
        cancelled,
        observation,
    );
    if let Some(observation) = observation {
        let tag = match &outcome {
            OwnerRefreshOutcome::PersistedReady { .. } => ObservationOutcome::Ready,
            OwnerRefreshOutcome::PersistedNonReady { .. } => ObservationOutcome::NonReady,
            OwnerRefreshOutcome::Busy { .. } => ObservationOutcome::Busy,
            OwnerRefreshOutcome::StaleExpectedFingerprint { .. } => {
                ObservationOutcome::StaleExpectedFingerprint
            }
            OwnerRefreshOutcome::LostFence { .. } => ObservationOutcome::LostFence,
            OwnerRefreshOutcome::OperationalFailure { .. } => {
                ObservationOutcome::OperationalFailure
            }
            OwnerRefreshOutcome::Cancelled => ObservationOutcome::Cancelled,
        };
        observation.outcome(ObservationPhase::Terminal, tag);
    }
    outcome
}

fn renew_prerequisites_inner(
    journal: &Path,
    expected_fingerprint: Option<&str>,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    observation: Option<&BrainObservation>,
) -> OwnerRefreshOutcome {
    let now = Timestamp::now();
    let config = match read_journal_config(journal) {
        Ok(read) => read.config.unwrap_or_default(),
        Err(error) => {
            return OwnerRefreshOutcome::OperationalFailure {
                message: config_failure_in(error, probe.diagnostic_locale()),
            };
        }
    };
    let current = owner_view(journal, &config, now);
    if expected_fingerprint.is_some()
        && current.fingerprint_sha256.as_deref() != expected_fingerprint
    {
        return OwnerRefreshOutcome::StaleExpectedFingerprint {
            view: transient_view("stale_expected_fingerprint", &empty_view()),
        };
    }
    let admit = writer_checkpoint(cancelled);
    match begin_prerequisite_renewal_checked(journal, now, None, expected_fingerprint, None, &admit)
    {
        Ok(BeginPrerequisiteRenewal::Started(permit)) => {
            if let Some(observation) = observation {
                observation.permit(&permit);
            }
            probe.after_permit_acquired(journal);

            let checking_config = match read_journal_config(journal) {
                Ok(read) => read.config.unwrap_or_default(),
                Err(_) => {
                    drop(permit);
                    return OwnerRefreshOutcome::LostFence {
                        view: transient_view("lost_fence", &empty_view()),
                    };
                }
            };

            let key = load_existing_fingerprint_key(journal);
            let recomputed = key.as_ref().and_then(|key| {
                solstone_core_brain::build_active_brain_fingerprint(
                    &checking_config,
                    key,
                    None,
                    Some(journal),
                )
                .ok()
                .flatten()
            });
            if recomputed.as_deref() != Some(&permit.fingerprint_sha256) {
                trace_failure(
                    observation,
                    ObservationPhase::Renewal,
                    ObservationFailure::RecomputedFingerprint,
                );
                drop(permit);
                return OwnerRefreshOutcome::LostFence {
                    view: transient_view("lost_fence", &empty_view()),
                };
            }

            let component = spp.assess(journal, &checking_config, now);
            if cancelled() {
                drop(permit);
                return OwnerRefreshOutcome::Cancelled;
            }
            match finish_prerequisite_renewal_checked(
                journal,
                permit,
                component,
                Timestamp::now(),
                None,
                &writer_checkpoint(cancelled),
            ) {
                Ok(record) => observe_publication(observation, ObservationPhase::Renewal, &record),
                Err(WriterError::Cancelled(_)) => return OwnerRefreshOutcome::Cancelled,
                Err(error) => {
                    if let Some(observation) = observation {
                        observation.writer_failure(ObservationPhase::Renewal, &error);
                    }
                    return OwnerRefreshOutcome::LostFence {
                        view: transient_view("lost_fence", &empty_view()),
                    };
                }
            }
            let committed = owner_view(journal, &checking_config, Timestamp::now());
            persisted(committed)
        }
        Ok(BeginPrerequisiteRenewal::Busy { .. }) => OwnerRefreshOutcome::Busy {
            view: transient_view("busy", &current),
        },
        Err(WriterError::Cancelled(_)) => OwnerRefreshOutcome::Cancelled,
        Ok(BeginPrerequisiteRenewal::Unsafe { .. }) | Err(_) => refresh_inner(
            journal,
            &OwnerRefreshOptions {
                expected_fingerprint: expected_fingerprint.map(str::to_owned),
                expected_active_fingerprint: expected_fingerprint.is_some(),
                expect_active_fingerprint_absent: false,
            },
            probe,
            spp,
            cancelled,
            observation,
        ),
    }
}

fn trace_failure(
    observation: Option<&BrainObservation>,
    phase: ObservationPhase,
    category: ObservationFailure,
) {
    if let Some(observation) = observation {
        observation.failure(phase, category);
    }
}

fn observe_publication(
    observation: Option<&BrainObservation>,
    phase: ObservationPhase,
    record: &Value,
) {
    if let Some(observation) = observation {
        observation.publication(phase, record);
    }
    #[cfg(all(test, feature = "full-tests"))]
    AFTER_PUBLICATION.with(|hook| {
        let callback = hook.borrow_mut().take();
        if let Some(callback) = callback {
            callback();
        }
    });
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static AFTER_PUBLICATION: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

fn persisted(view: OwnerView) -> OwnerRefreshOutcome {
    if view.aggregate_state == "ready" {
        OwnerRefreshOutcome::PersistedReady { view }
    } else {
        OwnerRefreshOutcome::PersistedNonReady {
            reason_code: view.reason_code.clone().unwrap_or_default(),
            view,
        }
    }
}

enum RefreshCredential {
    Managed {
        provider: &'static str,
        env_var: &'static str,
        credential: String,
    },
    Endpoint {
        base_url: String,
        credential: String,
    },
}

impl RefreshCredential {
    fn from_config(config: &Map<String, Value>) -> Option<Self> {
        let provider = derive_active_brain_lane(config).provider;
        let (provider, env_var) = match provider.as_str() {
            "openai" => ("openai", "OPENAI_API_KEY"),
            "anthropic" => ("anthropic", "ANTHROPIC_API_KEY"),
            "google" => ("google", "GOOGLE_API_KEY"),
            "local" => {
                return match solstone_core_local::resolve_local_endpoint(config) {
                    solstone_core_local::LocalEndpointResolution::Byo(endpoint)
                        if !endpoint.is_confidential && !endpoint.is_bundled =>
                    {
                        Some(Self::Endpoint {
                            base_url: endpoint.base_url,
                            credential: endpoint.credential.unwrap_or_default(),
                        })
                    }
                    _ => None,
                };
            }
            _ => return None,
        };
        let credential = config
            .get("env")
            .and_then(Value::as_object)
            .and_then(|env| env.get(env_var))
            .and_then(Value::as_str)?
            .trim();
        (!credential.is_empty()).then(|| Self::Managed {
            provider,
            env_var,
            credential: credential.to_owned(),
        })
    }

    fn provider(&self) -> &'static str {
        match self {
            Self::Managed { provider, .. } => provider,
            Self::Endpoint { .. } => "local",
        }
    }

    fn target(&self) -> solstone_core_brain::CredentialHoldTarget<'_> {
        match self {
            Self::Managed {
                provider,
                credential,
                ..
            } => solstone_core_brain::CredentialHoldTarget::Managed {
                provider,
                credential,
            },
            Self::Endpoint {
                base_url,
                credential,
            } => solstone_core_brain::CredentialHoldTarget::Endpoint {
                base_url,
                credential,
            },
        }
    }

    fn hmac(&self, key: &[u8; 32]) -> String {
        match self {
            Self::Managed {
                provider,
                credential,
                ..
            } => solstone_core_brain::managed_credential_binding_hmac(key, provider, credential),
            Self::Endpoint {
                base_url,
                credential,
            } => solstone_core_brain::endpoint_credential_binding_hmac(key, base_url, credential),
        }
    }

    fn matches(&self, config: &Map<String, Value>, process_overrides: bool) -> bool {
        if derive_active_brain_lane(config).provider != self.provider()
            || (process_overrides
                && solstone_core_generate_wire::overrides::configured_provider(config)
                    != self.provider())
        {
            return false;
        }
        match self {
            Self::Managed {
                env_var,
                credential,
                ..
            } => {
                config
                    .get("env")
                    .and_then(Value::as_object)
                    .and_then(|env| env.get(*env_var))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    == Some(credential.as_str())
                    && (!process_overrides
                        || solstone_core_generate_wire::overrides::configured_api_key(
                            config, env_var,
                        )
                        .as_deref()
                            == Some(credential.as_str()))
            }
            Self::Endpoint {
                base_url,
                credential,
            } => matches!(solstone_core_local::resolve_local_endpoint(config),
                solstone_core_local::LocalEndpointResolution::Byo(endpoint)
                    if !endpoint.is_confidential && !endpoint.is_bundled
                        && endpoint.base_url == *base_url && endpoint.credential.as_deref().unwrap_or("") == credential),
        }
    }
}

fn validation_entry<'a>(config: &'a Map<String, Value>, provider: &str) -> Option<&'a Value> {
    config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("key_validation"))
        .and_then(Value::as_object)
        .and_then(|entries| entries.get(provider))
}

#[allow(clippy::too_many_arguments)]
fn settle_refresh_credential(
    journal: &Path,
    target: &RefreshCredential,
    witness: solstone_core_brain::CredentialValidationWitness,
    key: &[u8; 32],
    prior_validation: Option<&Value>,
    probe_reason: Option<&str>,
    process_overrides: bool,
    needs_credential_retirement: bool,
    locale: &str,
    publication_checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    let root = witness.admitted_root();
    let provider = target.provider();
    let mut entry = json!({"valid":true,"timestamp":utc_rfc3339(Timestamp::now())});
    solstone_core_brain::attach_credential_binding(
        entry.as_object_mut().unwrap(),
        &target.hmac(key),
    );
    if let Some(reason) = probe_reason {
        entry["probe_reason_code"] = json!(reason);
    }
    let root_checkpoint = || {
        publication_checkpoint()?;
        root.revalidate_canonical_binding()
            .map_err(|error| error.to_string())?;
        if solstone_core_journal_io::JournalRoot::open(journal)
            .map_err(|error| error.to_string())?
            .identity()
            != root.identity()
        {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.brain.settlement.root.changed",
                &[],
            ));
        }
        Ok(())
    };
    if !needs_credential_retirement {
        let owner_checkpoint = || {
            root_checkpoint()?;
            let current = solstone_core_journal_config::read_journal_config_bound(&root)
                .map_err(|error| error.to_string())?
                .config
                .unwrap_or_default();
            if !target.matches(&current, process_overrides)
                || validation_entry(&current, provider) != prior_validation
            {
                return Err(solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.brain.settlement.validation.changed",
                    &[],
                ));
            }
            Ok(())
        };
        witness
            .retire_after_validation(key, &owner_checkpoint)
            .map_err(|error| owner_copy::writer_detail(&error, locale))?;
        return Ok(());
    }
    witness
        .prepare_successful_validation(&mut entry)
        .map_err(|error| owner_copy::writer_detail(&error, locale))?;
    let checkpoint = || {
        root_checkpoint()?;
        witness
            .checkpoint_with_binding_key(key)
            .map_err(|error| owner_copy::writer_detail(&error, locale))?;
        let current = solstone_core_journal_config::read_journal_config_bound(&root)
            .map_err(|error| error.to_string())?
            .config
            .unwrap_or_default();
        if !target.matches(&current, process_overrides) {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.brain.settlement.selection.changed",
                &[],
            ));
        }
        Ok(())
    };
    let transaction =
        solstone_core_journal_config_write::mutate_journal_config_at_root_interlocked(
            &root,
            Default::default(),
            &checkpoint,
            &|| {
                witness
                    .begin_positive_config_publication(key)
                    .map_err(|error| owner_copy::writer_detail(&error, locale))
            },
            |config| {
                if !target.matches(config, process_overrides)
                    || validation_entry(config, provider) != prior_validation
                {
                    return solstone_core_journal_config_write::JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                }
                let changed = validation_entry(config, provider) != Some(&entry);
                let providers = config
                    .entry("providers")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .unwrap();
                let validations = providers
                    .entry("key_validation")
                    .or_insert_with(|| json!({}));
                let Some(validations) = validations.as_object_mut() else {
                    return solstone_core_journal_config_write::JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                };
                validations.insert(provider.to_owned(), entry.clone());
                solstone_core_journal_config_write::JournalConfigMutation {
                    changed,
                    value: true,
                }
            },
        )
        .map_err(|error| error.to_string())?;
    if !transaction.value
        || matches!(&transaction.outcome,
        solstone_core_journal_config_write::BoundConfigOutcome::Published(facts)
            if facts.durability_uncertainty.is_some() || facts.observation_uncertainty.is_some() || facts.confirmation_refusal.is_some())
    {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.brain.settlement.unconfirmed",
            &[],
        ));
    }
    let owner_checkpoint = || {
        root_checkpoint()?;
        let current = solstone_core_journal_config::read_journal_config_bound(&root)
            .map_err(|error| error.to_string())?
            .config
            .unwrap_or_default();
        if !target.matches(&current, process_overrides)
            || validation_entry(&current, provider) != Some(&entry)
        {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.brain.settlement.publication.changed",
                &[],
            ));
        }
        if solstone_core_brain::read_fingerprint_key_material_bound(root.clone(), journal)
            .map_err(|error| error.to_string())?
            != solstone_core_brain::FingerprintKeyMaterial::Ready(*key)
        {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.brain.settlement.fingerprint.changed",
                &[],
            ));
        }
        Ok(())
    };
    witness
        .retire_after_validation(key, &owner_checkpoint)
        .map_err(|error| owner_copy::writer_detail(&error, locale))?;
    Ok(())
}

struct RefreshProbeOutcome {
    evidence: Value,
    credential_valid: bool,
    probe_reason: Option<&'static str>,
}

#[allow(clippy::too_many_arguments)] // Retains the probe inputs and actual task cancellation.
fn probe_outcome(
    journal: &Path,
    config: &Map<String, Value>,
    lane: &str,
    bundled_runtime_fingerprint: Option<&str>,
    now: Timestamp,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> RefreshProbeOutcome {
    let lane_prerequisites = lane_prerequisite(
        journal,
        config,
        lane,
        bundled_runtime_fingerprint,
        now,
        probe,
        spp,
    );
    if let Some(reason) = lane_prerequisites
        .get("reason_code")
        .and_then(Value::as_str)
    {
        return RefreshProbeOutcome {
            evidence: json!({
                "configuration": component_ok(now),
                "lane_prerequisites": lane_prerequisites,
                "generate": component_not_attempted(reason, now),
            }),
            credential_valid: false,
            probe_reason: None,
        };
    }
    let (generate, credential_valid, probe_reason) =
        generate_component(journal, config, now, probe, cancelled);
    RefreshProbeOutcome {
        evidence: json!({
            "configuration": component_ok(now),
            "lane_prerequisites": lane_prerequisites,
            "generate": generate,
        }),
        credential_valid,
        probe_reason,
    }
}

fn lane_prerequisite(
    journal: &Path,
    config: &Map<String, Value>,
    lane: &str,
    bundled_runtime_fingerprint: Option<&str>,
    now: Timestamp,
    probe: &impl OwnerProbe,
    spp: &impl OwnerSppPrerequisite,
) -> Value {
    match lane {
        "bundled" => {
            let assessment = probe.assess_bundled_runtime(journal, bundled_runtime_fingerprint);
            assessment.reason_code.map_or_else(
                || component_ok(now),
                |reason| {
                    let diagnostic = runtime_diagnostic(
                        &reason,
                        assessment.phase.as_deref(),
                        assessment.runtime_reason.as_deref(),
                    );
                    component_for_reason("lane_prerequisites", &reason, diagnostic, now)
                },
            )
        }
        "byo-cloud" => {
            let provider = derive_active_brain_lane(config).provider;
            if provider == "chatgpt" {
                let reason = match solstone_core_chatgpt_auth::get_status(journal) {
                    Ok(status) if status.signed_in => return component_ok(now),
                    Err(solstone_core_chatgpt_auth::CredentialError::StoreUnavailable) => {
                        "probe_internal_error"
                    }
                    _ => "chatgpt_sign_in_required",
                };
                component_for_reason("lane_prerequisites", reason, Map::new(), now)
            } else {
                let key_name = match provider.as_str() {
                    "google" => "GOOGLE_API_KEY",
                    "openai" => "OPENAI_API_KEY",
                    "anthropic" => "ANTHROPIC_API_KEY",
                    _ => return component_ok(now),
                };
                // The journal's own key is the only one a call is sent with.
                let present = config
                    .get("env")
                    .and_then(Value::as_object)
                    .and_then(|env| env.get(key_name))
                    .and_then(Value::as_str)
                    .is_some_and(|key| !key.trim().is_empty());
                if present {
                    component_ok(now)
                } else {
                    component_for_reason(
                        "lane_prerequisites",
                        "provider_key_missing",
                        Map::new(),
                        now,
                    )
                }
            }
        }
        "spp" => spp.assess(journal, config, now),
        _ => component_ok(now),
    }
}

fn spp_prerequisite(journal: &Path, config: &Map<String, Value>, now: Timestamp) -> Value {
    let endpoint = match solstone_core_local::resolve_local_endpoint(config) {
        solstone_core_local::LocalEndpointResolution::Byo(endpoint) if endpoint.is_confidential => {
            endpoint
        }
        _ => {
            return component_for_reason(
                "lane_prerequisites",
                "attestation_not_verified",
                Map::new(),
                now,
            );
        }
    };
    #[cfg(not(windows))]
    let (prerequisite_err, nvattest_dir) = {
        let _ = journal;
        match solstone_core_spp_ratls::resolve_nvattest_from_current_exe() {
            Ok(_) => (None, std::path::PathBuf::new()),
            Err(refusal) => (Some(refusal.failure), std::path::PathBuf::new()),
        }
    };
    #[cfg(windows)]
    let (prerequisite_err, nvattest_dir) = {
        let dir = solstone_core_spp_ratls::resolve_nvattest_dir(Some(config), journal);
        let status = solstone_core_spp_ratls::check_nvattest_readiness(&dir);
        (
            solstone_core_spp_ratls::classify_nvattest_prerequisite(status),
            dir,
        )
    };
    if let Some(failure) = prerequisite_err {
        let reason = valid_spp_reason(failure.reason_code);
        let diagnostic = spp_reason_diagnostic(failure.reason_code);
        return component_for_reason("lane_prerequisites", reason, diagnostic, now);
    }

    #[cfg(not(windows))]
    let readiness = |_: &Path| match solstone_core_spp_ratls::resolve_nvattest_from_current_exe() {
        Ok(_) => solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled,
        Err(refusal) => match refusal.failure.reason_code {
            "nvattest_integrity_failed" => {
                solstone_core_spp_ratls::NvattestEnsureStatus::IntegrityFailed
            }
            _ => solstone_core_spp_ratls::NvattestEnsureStatus::Unavailable,
        },
    };
    #[cfg(windows)]
    let readiness = |dir: &Path| solstone_core_spp_ratls::check_nvattest_readiness(dir);

    let state = solstone_core_spp_ratls::AttestationStateStore::new();
    match solstone_core_spp_ratls::perform_fresh_reattest(
        &state,
        &endpoint.base_url,
        &nvattest_dir,
        StdDuration::from_secs(120),
        readiness,
    ) {
        Ok(channel) if channel.session.status(SystemTime::now()) == "verified" => {
            spp_component_ok(now, &channel.session)
        }
        Ok(_) => component_for_reason("lane_prerequisites", "attestation_expired", Map::new(), now),
        Err(failure) => {
            let reason = valid_spp_reason(failure.reason_code);
            let diagnostic = spp_reason_diagnostic(failure.reason_code);
            component_for_reason("lane_prerequisites", reason, diagnostic, now)
        }
    }
}

fn generate_component(
    journal: &Path,
    config: &Map<String, Value>,
    now: Timestamp,
    probe: &impl OwnerProbe,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> (Value, bool, Option<&'static str>) {
    let request = GenerateRequest {
        id: None,
        context: HEALTH_BRAIN_GENERATE_CONTEXT.to_owned(),
        contents: vec![ContentPart::Text {
            text: "Reply with the single word OK.".to_owned(),
        }],
        system_instruction: None,
        temperature: 0.0,
        max_output_tokens: 512,
        timeout_s: Some(30.0),
        json_output: false,
        json_schema: None,
        attempt_index: 0,
        exclusive_admission: false,
        overflow_text: None,
        transport_retries: Some(0),
    };
    let cancellation = Cancellation::from_fn(cancelled);
    let result = probe.execute_generate(&request, journal, config, &cancellation);
    let credential_valid = match &result {
        Ok(GenerateResponse::Generated(_)) => true,
        Ok(GenerateResponse::Refused(response)) => {
            response.reason_code.as_ref().is_some_and(|code| {
                matches!(
                    code.as_wire(),
                    "model_not_found" | "provider_quota_exceeded"
                )
            })
        }
        _ => false,
    };
    let probe_reason = match &result {
        Ok(GenerateResponse::Refused(response)) => {
            match response.reason_code.as_ref().map(|code| code.as_wire()) {
                Some("model_not_found") => Some("model_not_found"),
                Some("provider_quota_exceeded") => Some("provider_quota_exceeded"),
                _ => None,
            }
        }
        _ => None,
    };
    let reason = match result {
        Ok(GenerateResponse::Generated(response)) => {
            let Some(reason) = classify_canned_generate(&response) else {
                return (component_ok(now), true, None);
            };
            reason.to_owned()
        }
        Ok(GenerateResponse::Refused(response)) => {
            let reason = response.reason_code.as_ref().map(|value| value.as_wire());
            // The endpoint transport names a real keyless auth rejection
            // provider_key_missing. Brain's Generate evidence uses the existing
            // provider_key_invalid vocabulary. Managed missing-key refusal and
            // nonempty/custom credentials keep their ordinary classification.
            let reason = if reason == Some("provider_key_missing")
                && matches!(RefreshCredential::from_config(config),
                    Some(RefreshCredential::Endpoint { credential, .. }) if credential.is_empty())
            {
                Some("provider_key_invalid")
            } else {
                reason
            };
            map_provider_reason("generate", reason)
        }
        Ok(GenerateResponse::Cancelled) => "probe_internal_error".to_owned(),
        Err(error) => generate_client_failure_reason(&error),
    };
    (
        component_for_reason("generate", &reason, Map::new(), now),
        credential_valid,
        probe_reason,
    )
}

fn generate_client_failure_reason(error: &ClientError) -> String {
    match error {
        ClientError::Protocol(failure) => {
            map_provider_reason("generate", Some(&failure.error.reason))
        }
        _ => "probe_internal_error".to_owned(),
    }
}

fn classify_canned_generate(response: &GeneratedResponse) -> Option<&'static str> {
    if response.finish_reason == "max_tokens" {
        return Some("probe_output_starved");
    }
    if !response.text.trim().is_empty() {
        return None;
    }
    if generated_response_has_reasoning(response) || response.finish_reason != "stop" {
        Some("probe_output_starved")
    } else {
        Some("provider_response_invalid")
    }
}

fn generated_response_has_reasoning(response: &GeneratedResponse) -> bool {
    response
        .thinking
        .as_ref()
        .and_then(Value::as_array)
        .is_some_and(|thinking| !thinking.is_empty())
        || response.usage.as_object().is_some_and(|usage| {
            usage.iter().any(|(name, value)| {
                name.contains("reasoning")
                    && !value.is_boolean()
                    && value.as_f64().is_some_and(|count| count > 0.0)
            })
        })
}

fn map_provider_reason(component: &str, reason: Option<&str>) -> String {
    // The local endpoint wire names its two failures with a `local_` prefix;
    // the brain contract knows them without it. A local request that used its
    // whole deadline is a check that didn't finish.
    let reason = reason.map(|reason| match reason {
        "local_endpoint_unreachable" => "endpoint_unreachable",
        "local_endpoint_contract_failed" => "endpoint_contract_failed",
        "local_request_timeout" | "admission_timeout" => "brain_refresh_timeout",
        other => other,
    });
    match reason {
        Some(reason) if is_valid_evidence_reason(component, reason) => reason.to_owned(),
        _ => "probe_internal_error".to_owned(),
    }
}

fn component_ok(now: Timestamp) -> Value {
    json!({"status":"ok", "observed_at": utc_rfc3339(now), "expires_at": utc_rfc3339(now + SignedDuration::from_hours(26))})
}

fn spp_component_ok(now: Timestamp, session: &AttestationSession) -> Value {
    let expires_at = [
        session.tpm_heartbeat_due_at(),
        session.gpu_reattest_due_at(),
        session.session_cap_at(),
    ]
    .into_iter()
    .min()
    .expect("attestation session has deadlines");
    json!({
        "status": "ok",
        "observed_at": utc_rfc3339(now),
        "expires_at": utc_rfc3339(
            Timestamp::try_from(expires_at).expect("attestation deadline is a representable instant"),
        ),
    })
}

fn component_not_attempted(reason: &str, now: Timestamp) -> Value {
    json!({"status":"not_attempted", "observed_at":utc_rfc3339(now), "reason_code":reason})
}

fn runtime_diagnostic(
    reason: &str,
    phase: Option<&str>,
    runtime_reason: Option<&str>,
) -> Map<String, Value> {
    let mut diagnostic = Map::new();
    if let Some(phase) = phase {
        diagnostic.insert("phase".to_owned(), Value::String(phase.to_owned()));
    }
    if reason != "local_runtime_fingerprint_mismatch"
        && let Some(runtime_reason) = runtime_reason
    {
        diagnostic.insert(
            "runtime_reason".to_owned(),
            Value::String(runtime_reason.to_owned()),
        );
    }
    diagnostic
}

fn component_for_reason(
    component: &str,
    reason: &str,
    diagnostic: Map<String, Value>,
    now: Timestamp,
) -> Value {
    evidence_component_for_reason(component, reason, diagnostic, now)
        .expect("owner evidence reason is admitted by the shared contract")
}

pub fn owner_view(journal: &Path, config: &Map<String, Value>, now: Timestamp) -> OwnerView {
    let inspection = inspect_brain_state(journal, config, now);
    // The reply's time and expiry come from one part of the check. The age in the
    // text is that of the latest part, as the Thinking view shows: a renewal
    // moves one part and asks the model nothing.
    let (failing_component, observed_at, expires_at) = evidence_view(inspection.record_of_choice());
    let checked_age = solstone_core_brain::present_brain_inspection(&inspection, now)
        .evidence
        .observed_at
        .as_deref()
        .and_then(|value| parse_rfc3339(value).ok())
        .map(|value| age(now, value.timestamp()));
    let reason = inspection.projection.reason_code.as_deref();
    let worded_reason = solstone_core_brain::worded_reason(reason, inspection.record.as_ref())
        .filter(|worded| Some(*worded) != reason)
        .map(str::to_owned);
    OwnerView {
        aggregate_state: inspection.projection.aggregate_state,
        reason_code: inspection.projection.reason_code,
        worded_reason,
        model: solstone_core_brain::owner_identity_model(
            config,
            inspection.projection.active_lane.as_deref(),
            inspection.projection.active_model.as_deref(),
        ),
        lane: inspection.projection.active_lane,
        provider: inspection.projection.active_provider,
        fingerprint_sha256: inspection.projection.fingerprint_sha256,
        failing_component,
        observed_at,
        expires_at,
        path: Some(brain_state_path(journal).display().to_string()),
        checked_age,
        transient: None,
    }
}

fn evidence_view(record: Option<&Value>) -> (Option<String>, Option<String>, Option<String>) {
    let Some(evidence) = record
        .and_then(|value| value.get("evidence"))
        .and_then(Value::as_object)
    else {
        return (None, None, None);
    };
    let mut ready = (None, None);
    for name in COMPONENTS {
        let Some(component) = evidence.get(name).and_then(Value::as_object) else {
            continue;
        };
        let observed = component
            .get("observed_at")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let expires = component
            .get("expires_at")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        if component.get("status").and_then(Value::as_str) != Some("ok") {
            return (Some(name.to_owned()), observed, expires);
        }
        if ready.0.is_none() {
            ready = (observed, expires);
        }
    }
    (None, ready.0, ready.1)
}

fn empty_view() -> OwnerView {
    OwnerView {
        aggregate_state: "unknown".to_owned(),
        reason_code: None,
        worded_reason: None,
        lane: None,
        provider: None,
        model: None,
        fingerprint_sha256: None,
        failing_component: None,
        observed_at: None,
        expires_at: None,
        path: None,
        checked_age: None,
        transient: None,
    }
}

fn transient_view(reason: &'static str, previous: &OwnerView) -> OwnerView {
    OwnerView {
        aggregate_state: if reason == "busy" {
            "checking"
        } else {
            "unknown"
        }
        .to_owned(),
        reason_code: Some(reason.to_owned()),
        worded_reason: None,
        lane: previous.lane.clone(),
        provider: previous.provider.clone(),
        model: previous.model.clone(),
        fingerprint_sha256: previous.fingerprint_sha256.clone(),
        failing_component: None,
        observed_at: None,
        expires_at: None,
        path: previous.path.clone(),
        checked_age: None,
        transient: Some(reason),
    }
}

pub fn json_text(view: &OwnerView) -> String {
    let object = BTreeMap::from([
        ("aggregate_state", json!(view.aggregate_state)),
        ("expires_at", json!(view.expires_at)),
        ("failing_component", json!(view.failing_component)),
        ("fingerprint_sha256", json!(view.fingerprint_sha256)),
        ("lane", json!(view.lane)),
        ("model", json!(view.model)),
        ("observed_at", json!(view.observed_at)),
        ("path", json!(view.path)),
        ("provider", json!(view.provider)),
        ("reason_code", json!(view.reason_code)),
    ]);
    serde_json::to_string(&object).expect("owner view serializes")
}

pub fn human_text(view: &OwnerView) -> String {
    human_text_in(view, solstone_core_cli_copy::ENGLISH)
}

pub fn owner_exit_code(view: &OwnerView) -> u8 {
    if matches!(
        view.transient,
        Some("busy" | "stale_expected_fingerprint" | "lost_fence")
    ) {
        return 3;
    }
    match view.aggregate_state.as_str() {
        "ready" => 0,
        "blocked" | "unhealthy" => 1,
        _ => 2,
    }
}

fn age(now: Timestamp, observed: Timestamp) -> String {
    let seconds = now.duration_since(observed).as_secs().max(0);
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m", seconds / 60)
    } else if seconds < 172800 {
        format!("{}h", seconds / 3600)
    } else {
        format!("{}d", seconds / 86400)
    }
}

fn current_bundled_runtime_fingerprint(
    journal: &Path,
    config: &Map<String, Value>,
    nvidia_probe: Option<solstone_core_local::NvidiaProbe>,
) -> Option<String> {
    let configured = config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("active"))
        .and_then(Value::as_object)
        .and_then(|active| active.get("model"))
        .and_then(Value::as_str)
        .filter(|model| !model.trim().is_empty())
        .unwrap_or("local/qwen3.5-4b");
    let model_id = solstone_core_local::install::resolve_bundled_model_id(
        configured,
        cfg!(target_os = "macos"),
    );
    let readiness = bundled_runtime_readiness(journal, &model_id, nvidia_probe)?;
    let artifacts = readiness.get("artifacts")?.as_object()?;
    let model_path = artifacts.get("model_path")?.as_str()?;
    let backend = readiness
        .get("host")
        .and_then(Value::as_object)
        .and_then(|host| host.get("backend"))
        .and_then(Value::as_str)
        .unwrap_or("metal");
    let artifact_target = readiness
        .get("target")
        .and_then(Value::as_object)
        .and_then(|target| target.get("target_fingerprint_sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    bundled_runtime_desired_fingerprint(
        backend,
        &model_id,
        artifact_target,
        artifacts.get("binary_path").and_then(Value::as_str),
        model_path,
        artifacts.get("projector_path").and_then(Value::as_str),
    )
    .ok()
    .map(|desired| desired.sha256)
}

fn bundled_runtime_readiness(
    journal: &Path,
    model_id: &str,
    nvidia_probe: Option<solstone_core_local::NvidiaProbe>,
) -> Option<Value> {
    #[cfg(target_os = "macos")]
    {
        let _ = (nvidia_probe, model_id);
        Some(solstone_core_local::install::mlx_candidate::inspect_present_default(journal))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut input = Map::from_iter([
            (
                "journal".into(),
                Value::String(journal.display().to_string()),
            ),
            ("model_id".into(), Value::String(model_id.to_owned())),
        ]);
        if let Some(probe) = nvidia_probe {
            input.insert("nvidia_probe".into(), serde_json::to_value(probe).ok()?);
        }
        Some(solstone_core_local::install::readiness::inspect_local_present(input))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(all(target_os = "macos", feature = "full-tests"))]
    #[test]
    fn macos_bundled_readiness_ignores_obsolete_migration_state() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        for marker in [None, Some("not json")] {
            if let Some(marker) = marker {
                std::fs::write(
                    journal.path().join("config/macos-mlx-migration.json"),
                    marker,
                )
                .unwrap();
            }
            let readiness =
                super::bundled_runtime_readiness(journal.path(), "local/qwen3.5-4b", None).unwrap();
            assert_eq!(readiness["host"]["backend"], "mlx");
            assert_eq!(
                readiness["target"]["target_fingerprint_sha256"],
                solstone_core_local::install::mlx_candidate::artifact_target_json(
                    &solstone_core_local::install::pins::MLX_QWEN_PINS
                )
                .1
            );
        }
    }

    use super::*;
    use std::sync::Mutex;

    fn test_owner_view(state: &str, reason: Option<&str>, component: Option<&str>) -> OwnerView {
        OwnerView {
            aggregate_state: state.to_owned(),
            reason_code: reason.map(str::to_owned),
            worded_reason: None,
            lane: None,
            provider: None,
            model: None,
            fingerprint_sha256: None,
            failing_component: component.map(str::to_owned),
            observed_at: None,
            expires_at: None,
            path: None,
            checked_age: None,
            transient: None,
        }
    }

    #[test]
    fn a_key_store_that_is_down_is_neither_signed_out_nor_a_wrong_setting() {
        let journal = tempfile::tempdir().unwrap();
        let config = json!({
            "providers": {"active": {"provider": "chatgpt", "model": "gpt-test"}},
        });
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            config.to_string(),
        )
        .unwrap();
        let config = config.as_object().unwrap();
        solstone_core_chatgpt_auth::write_test_credential(journal.path(), true).unwrap();
        let now = Timestamp::now();
        let ok = component_ok(now);
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), now, None, None, false, None)
                .unwrap()
                .expect("a check starts");
        solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
            now,
            None,
        )
        .unwrap();
        let record = std::fs::read(brain_state_path(journal.path())).unwrap();
        let seen = || {
            let view = owner_view(journal.path(), config, now);
            let prerequisite = lane_prerequisite(
                journal.path(),
                config,
                "byo-cloud",
                None,
                now,
                &RespondWithConfigProbe {
                    runtime: solstone_core_generate_wire::EndpointRuntime::default(),
                },
                &ProductionSppPrerequisite,
            );
            (
                view.aggregate_state,
                view.reason_code,
                prerequisite["reason_code"].as_str().map(str::to_owned),
            )
        };
        let reason = |code: &str| Some(code.to_owned());
        let ready = seen();
        assert_eq!((ready.0.as_str(), &ready.2), ("ready", &None));

        solstone_core_chatgpt_auth::take_test_key_store_down(journal.path());
        assert_eq!(
            seen(),
            (
                "unknown".to_owned(),
                reason("probe_internal_error"),
                reason("probe_internal_error")
            )
        );
        assert!(matches!(
            solstone_core_brain::begin_refresh(journal.path(), now, None, None, false, None),
            Ok(None)
        ));
        assert_eq!(
            std::fs::read(brain_state_path(journal.path())).unwrap(),
            record
        );

        solstone_core_chatgpt_auth::bring_test_key_store_back(journal.path());
        assert_eq!(seen(), ready);

        solstone_core_chatgpt_auth::write_unreadable_test_credential(journal.path()).unwrap();
        let damaged = seen();
        assert_eq!(damaged.1, reason("configuration_invalid"));
        assert_eq!(damaged.2, reason("chatgpt_sign_in_required"));
    }

    #[test]
    fn a_switched_choice_shows_nothing_of_the_last_check() {
        let journal = tempfile::tempdir().unwrap();
        let settings = journal.path().join("config/journal.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let cloud = json!({
            "env": {"ANTHROPIC_API_KEY": "synthetic"},
            "providers": {"active": {"provider": "anthropic", "model": "claude-example"}},
        });
        std::fs::write(&settings, cloud.to_string()).unwrap();
        let now = Timestamp::now();
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), now, None, None, false, None)
                .unwrap()
                .expect("a check starts");
        let ok = json!({
            "status": "ok",
            "observed_at": utc_rfc3339(now),
            "expires_at": utc_rfc3339(now + SignedDuration::from_hours(1)),
        });
        let failed = json!({
            "status": "failed",
            "observed_at": utc_rfc3339(now),
            "reason_code": "provider_response_invalid",
        });
        solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": failed}),
            now,
            None,
        )
        .unwrap();
        let view = |config: &Value| owner_view(journal.path(), config.as_object().unwrap(), now);
        let own = view(&cloud);
        assert_eq!(own.failing_component.as_deref(), Some("generate"));
        assert!(own.observed_at.is_some());

        for (config, lane, state) in [
            (json!({"providers": {}}), "none", "blocked"),
            (
                json!({"providers": {"active": {"provider": "local"}}}),
                "bundled",
                "blocked",
            ),
        ] {
            let switched = view(&config);
            assert_eq!(switched.lane.as_deref(), Some(lane));
            assert_eq!(switched.aggregate_state, state);
            assert_ne!(switched.model.as_deref(), Some("claude-example"));
            assert_eq!(switched.failing_component, None);
            assert_eq!(switched.observed_at, None);
            assert_eq!(switched.expires_at, None);
            assert_eq!(switched.checked_age, None);
            // Callers compare this with the record, whichever choice it was of.
            assert_eq!(switched.fingerprint_sha256, own.fingerprint_sha256);
        }
    }

    #[test]
    fn a_renewal_moves_the_age_and_not_the_replys_time_or_expiry() {
        let journal = tempfile::tempdir().unwrap();
        let settings = journal.path().join("config/journal.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        let config = json!({
            "providers": {
                "active": {"provider": "local", "model": "local/qwen3.5-4b"},
                "local": {
                    "endpoint_url": "https://example.invalid/v1",
                    "served_model_id": "model",
                    "credential": "secret",
                },
            },
            "services": {"confidential": {
                "endpoint_url": "https://example.invalid/v1",
                "served_model_id": "model",
                "credential_fingerprint_sha256":
                    "2bb80d537b1da3e38bd30361aa855686bde0eacd7162fef6a25fe97bf527a25b",
            }},
        });
        std::fs::write(&settings, config.to_string()).unwrap();
        let config = config.as_object().unwrap();
        let first = "2026-01-01T00:00:00Z".parse::<Timestamp>().unwrap();
        let renewed = first + SignedDuration::from_hours(3);
        let passed = |at: Timestamp, hours: i64| {
            json!({
                "status": "ok",
                "observed_at": utc_rfc3339(at),
                "expires_at": utc_rfc3339(at + SignedDuration::from_hours(hours)),
            })
        };
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), first, None, None, false, None)
                .unwrap()
                .expect("a check starts");
        solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({
                "configuration": passed(first, 24),
                "lane_prerequisites": passed(first, 12),
                "generate": passed(first, 12),
            }),
            first,
            None,
        )
        .unwrap();
        let before = owner_view(journal.path(), config, renewed);
        assert_eq!(before.aggregate_state, "ready");
        assert_eq!(before.checked_age.as_deref(), Some("3h"));

        let BeginPrerequisiteRenewal::Started(permit) =
            solstone_core_brain::begin_prerequisite_renewal(
                journal.path(),
                renewed,
                None,
                before.fingerprint_sha256.as_deref(),
                None,
            )
        else {
            panic!("a renewal starts");
        };
        solstone_core_brain::finish_prerequisite_renewal(
            journal.path(),
            permit,
            passed(renewed, 12),
            renewed,
            None,
        )
        .unwrap();

        let now = renewed + SignedDuration::from_secs(5);
        let after = owner_view(journal.path(), config, now);
        assert_eq!(after.aggregate_state, "ready");
        assert_eq!(after.checked_age.as_deref(), Some("5s"));
        assert!(human_text(&after).contains("5s"));
        // Both are still those of the settings part.
        assert_eq!(after.observed_at, Some(utc_rfc3339(first)));
        assert_eq!(
            after.expires_at,
            Some(utc_rfc3339(first + SignedDuration::from_hours(24)))
        );
        assert_eq!(json_text(&after), json_text(&before));
    }

    #[test]
    fn owner_exit_code_table_and_transient_precedence_are_exact() {
        let cases = [
            ("ready", None, 0),
            ("blocked", Some("provider_key_missing"), 1),
            ("unhealthy", Some("provider_response_invalid"), 1),
            ("unknown", Some("brain_record_missing"), 2),
            ("checking", Some("brain_check_in_progress"), 2),
        ];
        for (state, reason, expected) in cases {
            assert_eq!(
                owner_exit_code(&test_owner_view(state, reason, None)),
                expected,
                "{state}"
            );
        }
        for transient in ["busy", "stale_expected_fingerprint", "lost_fence"] {
            assert_eq!(
                owner_exit_code(&transient_view(
                    transient,
                    &test_owner_view("checking", None, None)
                )),
                3,
                "{transient}"
            );
        }
    }

    #[test]
    fn owner_human_text_covers_identity_age_and_generic_forms() {
        let mut ready = test_owner_view("ready", None, None);
        ready.lane = Some("byo-cloud".to_owned());
        ready.provider = Some("openai".to_owned());
        ready.model = Some("gpt".to_owned());
        ready.checked_age = Some("59s".to_owned());
        assert_eq!(
            human_text(&ready),
            "Thinking ready: your own model openai/gpt, checked 59s ago"
        );

        ready.lane = Some("bundled".to_owned());
        ready.provider = Some("local".to_owned());
        ready.model = Some("local/qwen3.5-4b".to_owned());
        assert_eq!(
            human_text(&ready),
            "Thinking ready: local thinking local/qwen3.5-4b, checked 59s ago"
        );

        ready.lane = Some("byo-cloud".to_owned());
        ready.provider = None;
        ready.model = None;
        ready.checked_age = None;
        assert_eq!(human_text(&ready), "Thinking ready: your own model");
        ready.lane = None;
        assert_eq!(human_text(&ready), "Thinking ready: unknown");

        assert_eq!(
            human_text(&test_owner_view(
                "unhealthy",
                Some("provider_response_invalid"),
                Some("generate"),
            )),
            "Thinking not working: the answer couldn't be read (generate)"
        );
        assert_eq!(
            human_text(&test_owner_view("unknown", None, None)),
            "Thinking unknown: ok"
        );
        assert_eq!(
            human_text(&test_owner_view(
                "checking",
                Some("brain_check_in_progress"),
                None
            )),
            "Thinking checking: checking now"
        );
        assert_eq!(
            human_text(&transient_view(
                "busy",
                &test_owner_view("checking", None, None)
            )),
            "Thinking busy: a check is already running"
        );
    }

    #[test]
    fn owner_checked_age_boundaries_match_the_oracle() {
        let now = "2026-01-02T00:00:00Z".parse::<Timestamp>().unwrap();
        for (seconds, expected) in [
            (0, "0s"),
            (59, "59s"),
            (60, "1m"),
            (3599, "59m"),
            (3600, "1h"),
            (172799, "47h"),
            (172800, "2d"),
        ] {
            assert_eq!(age(now, now - SignedDuration::from_secs(seconds)), expected);
        }
    }

    #[test]
    fn owner_provider_reasons_are_component_scoped_and_fail_closed() {
        assert_eq!(
            map_provider_reason("generate", Some("probe_output_starved")),
            "probe_output_starved"
        );
        assert_eq!(
            map_provider_reason("generate", Some("not-in-contract")),
            "probe_internal_error"
        );
        // The local endpoint wire's own names reach the contract's codes.
        assert_eq!(
            map_provider_reason("generate", Some("local_endpoint_unreachable")),
            "endpoint_unreachable"
        );
        assert_eq!(
            map_provider_reason("generate", Some("local_endpoint_contract_failed")),
            "endpoint_contract_failed"
        );
    }

    #[test]
    fn generate_client_failures_remain_contract_valid_owner_evidence() {
        let now = "2026-01-02T00:00:00Z".parse::<Timestamp>().unwrap();
        let resolution = ClientError::Resolve("missing sibling".to_owned());
        let reason = generate_client_failure_reason(&resolution);
        assert_eq!(reason, "probe_internal_error");
        let component = component_for_reason("generate", &reason, Map::new(), now);
        assert_eq!(component["reason_code"], "probe_internal_error");
        assert_eq!(component["diagnostic"], json!({}));

        let protocol = ClientError::Protocol(Box::new(solstone_core_generate::ProtocolFailure {
            error: solstone_core_generate::ProtocolError {
                id: None,
                reason: "provider_key_invalid".to_owned(),
                detail: "bounded provider diagnostic".to_owned(),
            },
            status: solstone_core_generate::ChildStatus {
                exit_code: Some(70),
                signal: None,
            },
            stdout: solstone_core_generate::CapturedStream::empty(),
            stderr: solstone_core_generate::CapturedStream::empty(),
            stdin_closed_early: false,
        }));
        assert_eq!(
            generate_client_failure_reason(&protocol),
            "provider_key_invalid"
        );
        let ClientError::Protocol(mut failure) = protocol else {
            unreachable!()
        };
        failure.error.reason = "admission_timeout".into();
        assert_eq!(
            generate_client_failure_reason(&ClientError::Protocol(failure)),
            "brain_refresh_timeout"
        );
    }

    #[test]
    fn typed_local_admission_timeout_is_a_brain_timeout_without_credential_or_contract_changes() {
        let now = "2026-01-02T00:00:00Z".parse::<Timestamp>().unwrap();
        for (reason, expected) in [
            ("admission_timeout", "brain_refresh_timeout"),
            ("local_request_timeout", "brain_refresh_timeout"),
            ("model_not_ready", "probe_internal_error"),
            ("future_local_probe_code", "probe_internal_error"),
        ] {
            let probe = StaticProbe {
                generate: Mutex::new(Box::new(move || {
                    Ok(GenerateResponse::Refused(
                        solstone_core_generate_wire::refusal_for(
                            &solstone_core_generate_wire::LaneOutcome::BundledFailure(Box::new(
                                solstone_core_local::GenerateFailure {
                                    schema: "test".into(),
                                    outcome: "failure".into(),
                                    reason_code: Some(reason.into()),
                                    detail: "local inference admission outcome".into(),
                                    inference: None,
                                },
                            )),
                            "local",
                            None,
                        ),
                    ))
                })),
                after_permit: None,
            };
            let (component, credential_valid, credential_reason) =
                generate_component(Path::new("/unused"), &Map::new(), now, &probe, &|| false);
            assert_eq!(component["reason_code"], expected, "{reason}");
            assert!(is_valid_evidence_reason("generate", expected));
            assert!(!credential_valid);
            assert_eq!(credential_reason, None);
        }
    }

    pub(super) fn generated_response(
        text: &str,
        finish_reason: &str,
        usage: Value,
        thinking: Option<Value>,
    ) -> GeneratedResponse {
        GeneratedResponse {
            id: None,
            text: text.to_owned(),
            model: "test-model".to_owned(),
            usage,
            finish_reason: finish_reason.to_owned(),
            thinking,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        }
    }

    #[test]
    fn owner_generate_classification_matches_the_canned_oracle() {
        let cases = [
            (
                "OK",
                "max_tokens",
                json!({}),
                None,
                Some("probe_output_starved"),
            ),
            ("OK", "stop", json!({}), None, None),
            (
                "",
                "stop",
                json!({}),
                None,
                Some("provider_response_invalid"),
            ),
            (
                "",
                "stop",
                json!({"reasoning_tokens": 1}),
                None,
                Some("probe_output_starved"),
            ),
            (
                "",
                "stop",
                json!({}),
                Some(json!([{"summary":"reasoned"}])),
                Some("probe_output_starved"),
            ),
            ("", "unknown", json!({}), None, Some("probe_output_starved")),
        ];
        for (text, finish_reason, usage, thinking, expected) in cases {
            let response = generated_response(text, finish_reason, usage, thinking);
            assert_eq!(classify_canned_generate(&response), expected);
        }
    }

    #[test]
    fn owner_probe_reason_vocabulary_is_closed() {
        for reason in [
            "brain_refresh_timeout",
            "chatgpt_not_eligible",
            "chatgpt_sign_in_required",
            "chatgpt_usage_limit",
            "endpoint_contract_failed",
            "endpoint_unreachable",
            "local_server_unhealthy",
            "model_not_found",
            "network_unreachable",
            "provider_key_invalid",
            "provider_quota_exceeded",
            "provider_request_rejected",
            "provider_response_invalid",
            "provider_unavailable",
            "confidential_access_ended",
        ] {
            assert_eq!(map_provider_reason("generate", Some(reason)), reason);
        }
        assert_eq!(
            map_provider_reason("generate", Some("probe_output_starved")),
            "probe_output_starved"
        );
        assert_eq!(
            map_provider_reason("generate", Some("local_request_timeout")),
            "brain_refresh_timeout"
        );
    }

    #[test]
    fn bundled_runtime_diagnostics_only_carry_contract_fields() {
        let diagnostic = runtime_diagnostic(
            "local_runtime_not_ready",
            Some("starting"),
            Some("runtime_starting"),
        );
        assert_eq!(diagnostic["phase"], "starting");
        assert_eq!(diagnostic["runtime_reason"], "runtime_starting");

        let mismatch = runtime_diagnostic(
            "local_runtime_fingerprint_mismatch",
            Some("ready"),
            Some("runtime_ready"),
        );
        assert_eq!(mismatch["phase"], "ready");
        assert!(!mismatch.contains_key("runtime_reason"));
    }

    pub(super) fn cloud_journal() -> tempfile::TempDir {
        let temp = tempfile::tempdir().expect("temp journal");
        std::fs::create_dir_all(temp.path().join("config")).expect("config dir");
        std::fs::write(
            temp.path().join("config/journal.json"),
            br#"{"env":{"GOOGLE_API_KEY":"test-key"},"providers":{"active":{"provider":"google","model":"gemini-test"}}}"#,
        )
        .expect("config");
        temp
    }

    type AfterPermit = Box<dyn Fn(&Path) + Send + Sync>;

    pub(super) struct StaticProbe {
        pub(super) generate:
            Mutex<Box<dyn FnMut() -> Result<GenerateResponse, ClientError> + Send>>,
        pub(super) after_permit: Option<AfterPermit>,
    }

    impl OwnerProbe for StaticProbe {
        fn bundled_runtime_fingerprint(&self, _: &Path, _: &Map<String, Value>) -> Option<String> {
            None
        }

        fn assess_bundled_runtime(
            &self,
            _: &Path,
            _: Option<&str>,
        ) -> BundledRuntimePrerequisiteAssessment {
            BundledRuntimePrerequisiteAssessment {
                reason_code: None,
                desired_fingerprint_sha256: None,
                phase: None,
                runtime_reason: None,
            }
        }

        fn execute_generate(
            &self,
            _: &GenerateRequest,
            _: &Path,
            _: &Map<String, Value>,
            _: &Cancellation,
        ) -> Result<GenerateResponse, ClientError> {
            let _ = Cancellation::never();
            (self.generate.lock().expect("probe lock"))()
        }

        fn after_permit_acquired(&self, journal: &Path) {
            if let Some(hook) = &self.after_permit {
                hook(journal);
            }
        }
    }

    pub(super) struct NoSpp;

    impl OwnerSppPrerequisite for NoSpp {
        fn assess(&self, _: &Path, _: &Map<String, Value>, _: Timestamp) -> Value {
            panic!("SPP assess must not run");
        }
    }

    pub(super) fn refresh_options() -> OwnerRefreshOptions {
        OwnerRefreshOptions {
            expected_fingerprint: None,
            expected_active_fingerprint: false,
            expect_active_fingerprint_absent: false,
        }
    }

    pub(super) fn brain_record(journal: &Path) -> Value {
        let bytes = std::fs::read(brain_state_path(journal)).expect("brain record");
        serde_json::from_slice(&bytes).expect("brain json")
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_after_probe_leaves_the_ready_projection_unwritten() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let temp = cloud_journal();
        let cancel = Arc::new(AtomicBool::new(false));
        let after_probe = Arc::clone(&cancel);
        let checking = Arc::new(Mutex::new(None));
        let observed = Arc::clone(&checking);
        let probe = StaticProbe {
            generate: Mutex::new(Box::new(move || {
                after_probe.store(true, Ordering::Release);
                Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                    id: None,
                    text: "OK".to_owned(),
                    model: "test".to_owned(),
                    usage: json!({}),
                    finish_reason: "stop".to_owned(),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: Vec::new(),
                })))
            })),
            after_permit: Some(Box::new(move |journal| {
                *observed.lock().unwrap() = Some(std::fs::read(brain_state_path(journal)).unwrap());
            })),
        };
        let outcome = refresh(temp.path(), &refresh_options(), &probe, &NoSpp, &|| {
            cancel.load(Ordering::Acquire)
        });
        assert!(matches!(outcome, OwnerRefreshOutcome::Cancelled));
        assert_eq!(
            std::fs::read(brain_state_path(temp.path())).unwrap(),
            checking.lock().unwrap().clone().unwrap()
        );
        assert_ne!(brain_record(temp.path())["aggregate_state"], "ready");
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_after_failed_reread_leaves_abandon_evidence_unwritten() {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let temp = cloud_journal();
        let cancel = Arc::new(AtomicBool::new(false));
        let after_permit = Arc::clone(&cancel);
        let checking = Arc::new(Mutex::new(None));
        let observed = Arc::clone(&checking);
        let probe = StaticProbe {
            generate: Mutex::new(Box::new(|| {
                panic!("generate must not run after failed reread")
            })),
            after_permit: Some(Box::new(move |journal| {
                *observed.lock().unwrap() = Some(std::fs::read(brain_state_path(journal)).unwrap());
                std::fs::write(journal.join("config/journal.json"), b"{").unwrap();
                after_permit.store(true, Ordering::Release);
            })),
        };
        let outcome = refresh(temp.path(), &refresh_options(), &probe, &NoSpp, &|| {
            cancel.load(Ordering::Acquire)
        });
        assert!(matches!(outcome, OwnerRefreshOutcome::Cancelled));
        assert_eq!(
            std::fs::read(brain_state_path(temp.path())).unwrap(),
            checking.lock().unwrap().clone().unwrap()
        );
    }

    #[test]
    fn stale_and_lost_fence_return_once_without_a_ready_record() {
        let temp = cloud_journal();
        let stale = refresh(
            temp.path(),
            &OwnerRefreshOptions {
                expected_fingerprint: Some("fingerprint".to_owned()),
                expected_active_fingerprint: false,
                expect_active_fingerprint_absent: true,
            },
            &StaticProbe {
                generate: Mutex::new(Box::new(|| panic!("stale refresh must not generate"))),
                after_permit: None,
            },
            &NoSpp,
            &|| false,
        );
        assert!(matches!(
            stale,
            OwnerRefreshOutcome::StaleExpectedFingerprint { .. }
        ));
        assert!(!brain_state_path(temp.path()).exists());

        let probe = StaticProbe {
            generate: Mutex::new(Box::new(|| panic!("lost fence must not generate"))),
            after_permit: Some(Box::new(|journal| {
                std::fs::write(
                    journal.join("config/journal.json"),
                    br#"{"env":{"GOOGLE_API_KEY":"other-key"},"providers":{"active":{"provider":"openai","model":"other"}}}"#,
                )
                .expect("rewrite config");
            })),
        };
        let lost = refresh(temp.path(), &refresh_options(), &probe, &NoSpp, &|| false);
        assert!(matches!(lost, OwnerRefreshOutcome::LostFence { .. }));
        let record = brain_record(temp.path());
        assert_ne!(record["aggregate_state"], "ready");
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod full {
        use super::*;
        use solstone_core_brain::{begin_refresh, finish_refresh};
        use std::path::PathBuf;
        use std::sync::{Mutex, mpsc};

        struct PanicSpp;
        impl OwnerSppPrerequisite for PanicSpp {
            fn assess(
                &self,
                _journal: &Path,
                _config: &Map<String, Value>,
                _now: Timestamp,
            ) -> Value {
                panic!("SPP assess must not be called");
            }
        }

        struct TestProbe<F> {
            fingerprint: String,
            generate_fn: Mutex<F>,
            captured_requests: Mutex<Vec<GenerateRequest>>,
        }

        impl<F> TestProbe<F>
        where
            F: FnMut(
                &GenerateRequest,
                &Path,
                &Map<String, Value>,
            ) -> Result<GenerateResponse, ClientError>,
        {
            fn new(fingerprint: String, generate_fn: F) -> Self {
                Self {
                    fingerprint,
                    generate_fn: Mutex::new(generate_fn),
                    captured_requests: Mutex::new(Vec::new()),
                }
            }
        }

        impl<F> OwnerProbe for TestProbe<F>
        where
            F: FnMut(
                &GenerateRequest,
                &Path,
                &Map<String, Value>,
            ) -> Result<GenerateResponse, ClientError>,
        {
            fn bundled_runtime_fingerprint(
                &self,
                _journal: &Path,
                _config: &Map<String, Value>,
            ) -> Option<String> {
                Some(self.fingerprint.clone())
            }

            fn assess_bundled_runtime(
                &self,
                journal: &Path,
                expected: Option<&str>,
            ) -> BundledRuntimePrerequisiteAssessment {
                assess_bundled_runtime_prerequisite(journal, expected)
            }

            fn execute_generate(
                &self,
                request: &GenerateRequest,
                journal: &Path,
                config: &Map<String, Value>,
                _: &Cancellation,
            ) -> Result<GenerateResponse, ClientError> {
                let _ = Cancellation::never();
                self.captured_requests.lock().unwrap().push(request.clone());
                (self.generate_fn.lock().unwrap())(request, journal, config)
            }
        }

        fn setup_temp_journal() -> tempfile::TempDir {
            let temp = tempfile::tempdir().expect("temp dir");
            std::fs::create_dir_all(temp.path().join("config")).expect("config dir");
            std::fs::write(
                temp.path().join("config/journal.json"),
                br#"{"providers":{"active":{"provider":"local"}}}"#,
            )
            .expect("config write");
            temp
        }

        fn write_runtime_file(journal: &Path, phase: &str, desired_fingerprint: &str) {
            let runtime_dir = journal.join("health/providers/runtime");
            std::fs::create_dir_all(&runtime_dir).expect("runtime dir");
            std::fs::write(
                runtime_dir.join("local.json"),
                serde_json::to_vec(&json!({
                    "phase": phase,
                    "desired_fingerprint_sha256": desired_fingerprint,
                }))
                .expect("serialize runtime"),
            )
            .expect("write runtime");
        }

        fn cloud_journal() -> tempfile::TempDir {
            let temporary = setup_temp_journal();
            std::fs::write(
                temporary.path().join("config/journal.json"),
                serde_json::to_vec(&json!({
                    "env":{"OPENAI_API_KEY":"owner-test-key"},
                    "providers":{"active":{"provider":"openai","model":"gpt-binding"}}
                }))
                .unwrap(),
            )
            .unwrap();
            solstone_core_brain::generate_fingerprint_key(temporary.path()).unwrap();
            temporary
        }

        fn refused_probe(reason: &str) -> GenerateResponse {
            GenerateResponse::Refused(solstone_core_generate::RefusedResponse {
                id: None,
                reason: solstone_core_generate::RefusalReason::Unknown,
                reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                    solstone_core_generate::ReasonCode::new(reason).unwrap(),
                )),
                retryable: false,
                blocking: true,
                reset_at_ms: None,
                provider: Some("openai".to_owned()),
                detail: "unit probe refusal".to_owned(),
            })
        }

        fn default_refresh_options() -> OwnerRefreshOptions {
            OwnerRefreshOptions {
                expected_fingerprint: None,
                expected_active_fingerprint: false,
                expect_active_fingerprint_absent: false,
            }
        }

        #[test]
        fn a_rejected_owner_probe_persists_terminal_evidence_and_fresh_credential_valid_results_retire_it()
         {
            for reason in [
                None,
                Some("model_not_found"),
                Some("provider_quota_exceeded"),
            ] {
                let temporary = cloud_journal();
                let root = std::sync::Arc::new(
                    solstone_core_journal_io::JournalRoot::open(temporary.path()).unwrap(),
                );
                let target = solstone_core_brain::CredentialHoldTarget::Managed {
                    provider: "openai",
                    credential: "owner-test-key",
                };
                let session =
                    solstone_core_brain::CredentialHoldSession::open_bound(root.clone(), target)
                        .unwrap();
                let rejected = TestProbe::new(String::new(), |_, _, _| {
                    Ok(refused_probe("provider_key_invalid"))
                });
                let first = refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &rejected,
                    &PanicSpp,
                    &|| false,
                );
                assert!(
                    matches!(first,OwnerRefreshOutcome::PersistedNonReady { ref reason_code, .. } if reason_code == "provider_key_invalid")
                );
                assert!(session.is_held().unwrap());
                let record: Value = serde_json::from_slice(
                    &std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(record["checking"], Value::Null);
                assert_eq!(record["reason_code"], "provider_key_invalid");
                let valid = TestProbe::new(String::new(), |_, _, _| {
                    Ok(match reason {
                        Some(reason) => refused_probe(reason),
                        None => GenerateResponse::Generated(Box::new(generated_response(
                            "OK",
                            "stop",
                            json!({}),
                            None,
                        ))),
                    })
                });
                let settled = refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &valid,
                    &PanicSpp,
                    &|| false,
                );
                if reason.is_none() {
                    assert!(matches!(
                        settled,
                        OwnerRefreshOutcome::PersistedReady { .. }
                    ));
                } else {
                    assert!(matches!(
                        settled,
                        OwnerRefreshOutcome::PersistedNonReady { .. }
                    ));
                }
                assert!(!session.is_held().unwrap());
                assert_eq!(
                    solstone_core_brain::classify_credential_admission_bound(
                        root,
                        temporary.path(),
                        target,
                        None
                    )
                    .unwrap(),
                    solstone_core_brain::StoredCredentialBinding::DoesNotReject
                );
            }
        }

        #[test]
        fn a_new_memory_only_rejection_during_the_probe_blocks_old_success_publication() {
            let temporary = cloud_journal();
            let root = std::sync::Arc::new(
                solstone_core_journal_io::JournalRoot::open(temporary.path()).unwrap(),
            );
            let target = solstone_core_brain::CredentialHoldTarget::Managed {
                provider: "openai",
                credential: "owner-test-key",
            };
            let session =
                solstone_core_brain::CredentialHoldSession::open_bound(root, target).unwrap();
            let before = Mutex::new(None);
            let probe = TestProbe::new(String::new(), |_, journal: &Path, _| {
                *before.lock().unwrap() =
                    Some(std::fs::read(journal.join("health/brain.json")).unwrap());
                session.record_rejection().unwrap();
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });
            let outcome = refresh(
                temporary.path(),
                &default_refresh_options(),
                &probe,
                &PanicSpp,
                &|| false,
            );
            assert!(matches!(outcome, OwnerRefreshOutcome::LostFence { .. }));
            assert!(session.is_held().unwrap());
            assert_eq!(
                std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
                before.lock().unwrap().clone().unwrap()
            );
        }

        #[test]
        fn successful_unheld_refresh_invalidates_an_older_rejection_witness() {
            let temporary = cloud_journal();
            let root = std::sync::Arc::new(
                solstone_core_journal_io::JournalRoot::open(temporary.path()).unwrap(),
            );
            let target = solstone_core_brain::CredentialHoldTarget::Managed {
                provider: "openai",
                credential: "owner-test-key",
            };
            let older = solstone_core_brain::capture_credential_validation_bound(
                root.clone(),
                temporary.path(),
                target,
            )
            .unwrap();
            let config_before =
                std::fs::read(temporary.path().join("config/journal.json")).unwrap();
            let probe = TestProbe::new(String::new(), |_, _, _| {
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });
            assert!(matches!(
                refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &probe,
                    &PanicSpp,
                    &|| false,
                ),
                OwnerRefreshOutcome::PersistedReady { .. }
            ));
            let brain_before = std::fs::read(temporary.path().join("health/brain.json")).unwrap();
            let rejected = solstone_core_brain::retain_current_credential_rejection_bound(
                temporary.path(),
                target,
                &older,
                &|| Ok(()),
                &|_| true,
                None,
            );
            assert!(matches!(
                rejected,
                Err(solstone_core_brain::CredentialRejectionFailure::Refused(_))
            ));
            assert!(
                !solstone_core_brain::CredentialHoldSession::open_bound(root, target)
                    .unwrap()
                    .is_held()
                    .unwrap()
            );
            assert_eq!(
                std::fs::read(temporary.path().join("config/journal.json")).unwrap(),
                config_before
            );
            assert_eq!(
                std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
                brain_before
            );
        }

        #[test]
        fn keyless_custom_auth_refusal_retains_the_actual_empty_credential() {
            let temporary = tempfile::tempdir().unwrap();
            std::fs::create_dir(temporary.path().join("config")).unwrap();
            let endpoint = "http://127.0.0.1:9";
            std::fs::write(
                temporary.path().join("config/journal.json"),
                json!({"providers": {
                    "active": {"provider": "local", "model": "served-model"},
                    "local": {"endpoint_url": endpoint, "served_model_id": "served-model"}
                }})
                .to_string(),
            )
            .unwrap();
            // Provider-boundary control: the actual endpoint transport maps a
            // keyless 401 to this refusal; a keyless 200 remains allowed.
            let probe = TestProbe::new(String::new(), |_, _, _| {
                Ok(refused_probe("provider_key_missing"))
            });
            assert!(matches!(
                refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &probe,
                    &PanicSpp,
                    &|| false,
                ),
                OwnerRefreshOutcome::PersistedNonReady { .. }
            ));
            assert_eq!(probe.captured_requests.lock().unwrap().len(), 1);
            let root = std::sync::Arc::new(
                solstone_core_journal_io::JournalRoot::open(temporary.path()).unwrap(),
            );
            assert_eq!(
                solstone_core_brain::classify_credential_admission_bound(
                    root,
                    temporary.path(),
                    solstone_core_brain::CredentialHoldTarget::Endpoint {
                        base_url: endpoint,
                        credential: ""
                    },
                    None
                )
                .unwrap(),
                solstone_core_brain::StoredCredentialBinding::Matches
            );
            let brain: Value = serde_json::from_slice(
                &std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(brain["checking"], Value::Null);
        }

        #[cfg(unix)]
        #[test]
        fn rejected_refresh_keeps_the_process_fact_when_post_probe_storage_is_unreadable() {
            for unavailable in ["config/journal.json", "health/brain-fingerprint.key"] {
                let temporary = cloud_journal();
                let root = std::sync::Arc::new(
                    solstone_core_journal_io::JournalRoot::open(temporary.path()).unwrap(),
                );
                let target = solstone_core_brain::CredentialHoldTarget::Managed {
                    provider: "openai",
                    credential: "owner-test-key",
                };
                let session =
                    solstone_core_brain::CredentialHoldSession::open_bound(root.clone(), target)
                        .unwrap();
                let config_before =
                    std::fs::read(temporary.path().join("config/journal.json")).unwrap();
                let key_before =
                    std::fs::read(temporary.path().join("health/brain-fingerprint.key")).unwrap();
                let path = temporary.path().join(unavailable);
                let retained = path.with_extension("held-original");
                let rejected = TestProbe::new(String::new(), |_, _, _| {
                    std::fs::rename(&path, &retained).unwrap();
                    std::fs::create_dir(&path).unwrap();
                    Ok(refused_probe("provider_key_invalid"))
                });
                let outcome = refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &rejected,
                    &PanicSpp,
                    &|| false,
                );
                let held_while_unreadable = session.is_held().unwrap();
                std::fs::remove_dir(&path).unwrap();
                std::fs::rename(&retained, &path).unwrap();
                assert!(
                    !matches!(
                        outcome,
                        OwnerRefreshOutcome::PersistedReady { .. }
                            | OwnerRefreshOutcome::PersistedNonReady { .. }
                    ),
                    "{outcome:?}"
                );
                assert_eq!(
                    std::fs::read(temporary.path().join("config/journal.json")).unwrap(),
                    config_before
                );
                assert_eq!(
                    std::fs::read(temporary.path().join("health/brain-fingerprint.key")).unwrap(),
                    key_before
                );
                assert_eq!(
                    (
                        held_while_unreadable,
                        session.is_held().unwrap(),
                        solstone_core_brain::classify_credential_admission_bound(
                            root.clone(),
                            temporary.path(),
                            target,
                            None,
                        )
                        .unwrap()
                    ),
                    (
                        true,
                        true,
                        solstone_core_brain::StoredCredentialBinding::Matches
                    ),
                    "unavailable={unavailable}: restoring exact old bytes is not a correction",
                );
            }
        }

        #[cfg(unix)]
        #[test]
        fn rejected_refresh_uses_brain_when_config_fails_and_normal_refresh_can_recover() {
            use std::os::unix::fs::PermissionsExt;
            let temporary = cloud_journal();
            let config_dir = temporary.path().join("config");
            let original_permissions = std::fs::metadata(&config_dir).unwrap().permissions();
            struct Restore(std::path::PathBuf, std::fs::Permissions);
            impl Drop for Restore {
                fn drop(&mut self) {
                    let _ = std::fs::set_permissions(&self.0, self.1.clone());
                }
            }
            let restore = Restore(config_dir.clone(), original_permissions);
            let before = std::fs::read(config_dir.join("journal.json")).unwrap();
            std::fs::set_permissions(&config_dir, std::fs::Permissions::from_mode(0o555)).unwrap();
            let rejected = TestProbe::new(String::new(), |_, _, _| {
                Ok(refused_probe("provider_key_invalid"))
            });
            let first = refresh(
                temporary.path(),
                &default_refresh_options(),
                &rejected,
                &PanicSpp,
                &|| false,
            );
            assert!(
                matches!(first,OwnerRefreshOutcome::PersistedNonReady { ref reason_code,.. } if reason_code == "provider_key_invalid")
            );
            assert_eq!(
                std::fs::read(config_dir.join("journal.json")).unwrap(),
                before
            );
            let record: Value = serde_json::from_slice(
                &std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(record["checking"], Value::Null);
            assert_eq!(
                record["credential_holds"]["openai"]["reason_code"],
                "provider_key_invalid"
            );
            drop(restore);
            let valid = TestProbe::new(String::new(), |_, _, _| {
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });
            assert!(matches!(
                refresh(
                    temporary.path(),
                    &default_refresh_options(),
                    &valid,
                    &PanicSpp,
                    &|| false,
                ),
                OwnerRefreshOutcome::PersistedReady { .. }
            ));
            let record: Value = serde_json::from_slice(
                &std::fs::read(temporary.path().join("health/brain.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(record["credential_holds"], json!({}));
        }

        #[test]
        fn owner_refresh_bundled_success_converges_to_ready() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);
            let probe = TestProbe::new(fingerprint.clone(), |_, _, _| {
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });
            let outcome = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &probe,
                &PanicSpp,
                &|| false,
            );
            assert!(
                matches!(outcome, OwnerRefreshOutcome::PersistedReady { ref view } if owner_exit_code(view) == 0)
            );

            let config = read_journal_config(temp.path()).unwrap().config.unwrap();
            let inspection = inspect_brain_state(temp.path(), &config, Timestamp::now());
            assert_eq!(inspection.projection.aggregate_state, "ready");
            assert_eq!(inspection.projection.reason_code, None);
            assert!(inspection.projection.fingerprint_sha256.is_some());

            let record_val = inspection.record.expect("record exists");
            assert_eq!(record_val["reason_code"], serde_json::Value::Null);
            assert_eq!(record_val["checking"], serde_json::Value::Null);
            solstone_core_brain::validate_brain_state_record(&record_val, Timestamp::now())
                .expect("record validates");

            let captured = probe.captured_requests.lock().unwrap();
            assert_eq!(captured.len(), 1);
            assert_eq!(captured[0].timeout_s, Some(30.0));
            assert_eq!(captured[0].transport_retries, Some(0));
        }

        #[test]
        fn owner_refresh_bundled_prerequisite_failures_skip_generate_and_stay_non_ready() {
            let failure_cases = [
                (None, "local_runtime_not_ready"),
                (
                    Some(("ready", "c".repeat(64))),
                    "local_runtime_fingerprint_mismatch",
                ),
                (
                    Some(("starting", "a".repeat(64))),
                    "local_runtime_not_ready",
                ),
            ];

            for (runtime, expected_reason) in failure_cases {
                let temp = setup_temp_journal();
                let fingerprint = "a".repeat(64);
                if let Some((phase, desired)) = runtime {
                    write_runtime_file(temp.path(), phase, &desired);
                }

                let imports_dir = temp.path().join("imports");
                std::fs::create_dir_all(&imports_dir).unwrap();
                std::fs::write(imports_dir.join("planted.txt"), b"arbitrary-import-data").unwrap();

                let assessment =
                    assess_bundled_runtime_prerequisite(temp.path(), Some(&fingerprint));
                assert_eq!(assessment.reason_code.as_deref(), Some(expected_reason));

                let probe = TestProbe::new(
                    fingerprint.clone(),
                    |_, _, _| -> Result<GenerateResponse, ClientError> {
                        panic!("generate must not be called on bundled prerequisite failure");
                    },
                );

                let outcome = refresh(
                    temp.path(),
                    &OwnerRefreshOptions {
                        expected_fingerprint: None,
                        expected_active_fingerprint: false,
                        expect_active_fingerprint_absent: false,
                    },
                    &probe,
                    &PanicSpp,
                    &|| false,
                );
                assert!(
                    matches!(outcome, OwnerRefreshOutcome::PersistedNonReady { ref view, .. } if owner_exit_code(view) != 0)
                );

                let config = read_journal_config(temp.path()).unwrap().config.unwrap();
                let inspection = inspect_brain_state(temp.path(), &config, Timestamp::now());
                assert_ne!(inspection.projection.aggregate_state, "ready");
                let captured = probe.captured_requests.lock().unwrap();
                assert!(captured.is_empty());
            }
        }

        #[test]
        fn owner_refresh_generate_failure_records_unhealthy_or_blocked() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);
            let probe = TestProbe::new(
                fingerprint.clone(),
                |_, _, _| -> Result<GenerateResponse, ClientError> {
                    Ok(GenerateResponse::Generated(Box::new(generated_response(
                        "",
                        "stop",
                        json!({}),
                        None,
                    ))))
                },
            );
            let outcome = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &probe,
                &PanicSpp,
                &|| false,
            );
            assert!(
                matches!(outcome, OwnerRefreshOutcome::PersistedNonReady { ref view, .. } if owner_exit_code(view) == 1)
            );

            let config = read_journal_config(temp.path()).unwrap().config.unwrap();
            let inspection = inspect_brain_state(temp.path(), &config, Timestamp::now());
            assert!(
                matches!(
                    inspection.projection.aggregate_state.as_str(),
                    "unhealthy" | "blocked"
                ),
                "state: {}",
                inspection.projection.aggregate_state
            );
            assert_ne!(inspection.projection.aggregate_state, "ready");
        }

        #[test]
        fn owner_refresh_stale_expected_fingerprint_short_circuits() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);
            let probe = TestProbe::new(fingerprint.clone(), |_, _, _| {
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });
            let outcome1 = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &probe,
                &PanicSpp,
                &|| false,
            );
            assert!(
                matches!(outcome1, OwnerRefreshOutcome::PersistedReady { ref view } if owner_exit_code(view) == 0)
            );

            let brain_record_path = temp.path().join("health/brain.json");
            let initial_bytes = std::fs::read(&brain_record_path).expect("read brain.json");

            let stale_probe = TestProbe::new(
                fingerprint.clone(),
                |_, _, _| -> Result<GenerateResponse, ClientError> {
                    panic!("generate must not be called on stale fingerprint");
                },
            );
            let outcome2 = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: Some("b".repeat(64)),
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &stale_probe,
                &PanicSpp,
                &|| false,
            );
            assert!(
                matches!(outcome2, OwnerRefreshOutcome::StaleExpectedFingerprint { ref view } if owner_exit_code(view) == 3)
            );

            let after_bytes = std::fs::read(&brain_record_path).expect("read brain.json after");
            assert_eq!(initial_bytes, after_bytes);
            assert!(stale_probe.captured_requests.lock().unwrap().is_empty());
        }

        #[test]
        fn snapshot_fence_mismatch_skips_probe_and_returns_lost_fence() {
            struct MismatchProbe {
                fingerprint: String,
                rewrite_bytes: &'static [u8],
            }
            impl OwnerProbe for MismatchProbe {
                fn bundled_runtime_fingerprint(
                    &self,
                    _: &Path,
                    _: &Map<String, Value>,
                ) -> Option<String> {
                    Some(self.fingerprint.clone())
                }
                fn assess_bundled_runtime(
                    &self,
                    journal: &Path,
                    expected: Option<&str>,
                ) -> BundledRuntimePrerequisiteAssessment {
                    assess_bundled_runtime_prerequisite(journal, expected)
                }
                fn execute_generate(
                    &self,
                    _: &GenerateRequest,
                    _: &Path,
                    _: &Map<String, Value>,
                    _: &Cancellation,
                ) -> Result<GenerateResponse, ClientError> {
                    panic!("generate must not be called on fence mismatch");
                }
                fn after_permit_acquired(&self, journal: &Path) {
                    std::fs::write(journal.join("config/journal.json"), self.rewrite_bytes)
                        .unwrap();
                }
            }

            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);

            let probe = MismatchProbe {
                fingerprint: fingerprint.clone(),
                rewrite_bytes:
                    br#"{"providers":{"active":{"provider":"google","model":"gemini-1.5-flash"}}}"#,
            };
            let outcome = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &probe,
                &PanicSpp,
                &|| false,
            );

            assert!(
                matches!(outcome, OwnerRefreshOutcome::LostFence { ref view } if owner_exit_code(view) == 3)
            );

            let config = read_journal_config(temp.path()).unwrap().config.unwrap();
            let inspection = inspect_brain_state(temp.path(), &config, Timestamp::now());
            assert_ne!(inspection.projection.aggregate_state, "ready");
            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap());

            let temp2 = setup_temp_journal();
            write_runtime_file(temp2.path(), "ready", &fingerprint);

            let probe2 = MismatchProbe {
                fingerprint,
                rewrite_bytes: br#"{"providers":{"active":{"provider":"not-a-provider"}}}"#,
            };
            let outcome2 = refresh(
                temp2.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &probe2,
                &PanicSpp,
                &|| false,
            );

            assert!(
                matches!(outcome2, OwnerRefreshOutcome::LostFence { ref view } if owner_exit_code(view) == 3)
            );

            let brain_record_bytes = std::fs::read(temp2.path().join("health/brain.json"))
                .expect("read health/brain.json");
            let brain_record: Value =
                serde_json::from_slice(&brain_record_bytes).expect("parse health/brain.json");
            assert!(brain_record.get("checking").is_some());
            assert!(!brain_record["checking"].is_null());
            assert_ne!(
                brain_record.get("reason_code").and_then(Value::as_str),
                Some("probe_internal_error")
            );
            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp2.path())).unwrap());
        }

        #[test]
        fn renewal_fallback_uses_the_caller_journal_and_executor() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);

            struct CapturingProbe {
                fingerprint: String,
                captured_path: Mutex<Option<PathBuf>>,
            }
            impl OwnerProbe for CapturingProbe {
                fn bundled_runtime_fingerprint(
                    &self,
                    _: &Path,
                    _: &Map<String, Value>,
                ) -> Option<String> {
                    Some(self.fingerprint.clone())
                }
                fn assess_bundled_runtime(
                    &self,
                    journal: &Path,
                    expected: Option<&str>,
                ) -> BundledRuntimePrerequisiteAssessment {
                    assess_bundled_runtime_prerequisite(journal, expected)
                }
                fn execute_generate(
                    &self,
                    _: &GenerateRequest,
                    journal: &Path,
                    _: &Map<String, Value>,
                    _: &Cancellation,
                ) -> Result<GenerateResponse, ClientError> {
                    let _ = Cancellation::never();
                    *self.captured_path.lock().unwrap() = Some(journal.to_path_buf());
                    Ok(GenerateResponse::Generated(Box::new(generated_response(
                        "OK",
                        "stop",
                        json!({}),
                        None,
                    ))))
                }
            }

            let probe = CapturingProbe {
                fingerprint,
                captured_path: Mutex::new(None),
            };

            let outcome = renew_prerequisites(temp.path(), None, &probe, &PanicSpp, &|| false);
            assert!(
                matches!(outcome, OwnerRefreshOutcome::PersistedReady { ref view } if owner_exit_code(view) == 0)
            );
            assert_eq!(
                probe.captured_path.lock().unwrap().as_deref(),
                Some(temp.path())
            );
        }

        #[test]
        fn spp_refusal_skips_generate_and_stays_non_ready() {
            let temp = tempfile::tempdir().expect("temp dir");
            std::fs::create_dir_all(temp.path().join("config")).expect("config dir");
            let config_json = br#"{"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"},"local":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential":"secret"}},"services":{"confidential":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential_fingerprint_sha256":"2bb80d537b1da3e38bd30361aa855686bde0eacd7162fef6a25fe97bf527a25b"}}}"#;
            std::fs::write(temp.path().join("config/journal.json"), config_json)
                .expect("config write");

            let parsed: Map<String, Value> = serde_json::from_slice(config_json).unwrap();
            assert_eq!(
                derive_active_brain_lane(&parsed).lane.as_deref(),
                Some("spp")
            );

            struct RefusingSpp;
            impl OwnerSppPrerequisite for RefusingSpp {
                fn assess(&self, _: &Path, _: &Map<String, Value>, now: Timestamp) -> Value {
                    component_for_reason(
                        "lane_prerequisites",
                        "attestation_not_verified",
                        Map::new(),
                        now,
                    )
                }
            }

            struct NoGenerateProbe;
            impl OwnerProbe for NoGenerateProbe {
                fn bundled_runtime_fingerprint(
                    &self,
                    _: &Path,
                    _: &Map<String, Value>,
                ) -> Option<String> {
                    None
                }
                fn assess_bundled_runtime(
                    &self,
                    _: &Path,
                    _: Option<&str>,
                ) -> BundledRuntimePrerequisiteAssessment {
                    unreachable!()
                }
                fn execute_generate(
                    &self,
                    _: &GenerateRequest,
                    _: &Path,
                    _: &Map<String, Value>,
                    _: &Cancellation,
                ) -> Result<GenerateResponse, ClientError> {
                    panic!("generate must not be called when SPP prerequisites refuse");
                }
            }

            let outcome = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &NoGenerateProbe,
                &RefusingSpp,
                &|| false,
            );
            assert!(
                matches!(outcome, OwnerRefreshOutcome::PersistedNonReady { ref view, .. } if view.aggregate_state != "ready")
            );
        }

        #[test]
        fn paused_executor_holds_the_lease_until_return() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);

            let (entered_tx, entered_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            let release_rx = Mutex::new(release_rx);

            let probe = TestProbe::new(fingerprint.clone(), move |_, _, _| {
                entered_tx.send(()).unwrap();
                release_rx.lock().unwrap().recv().unwrap();
                Ok(GenerateResponse::Generated(Box::new(generated_response(
                    "OK",
                    "stop",
                    json!({}),
                    None,
                ))))
            });

            let journal_path = temp.path().to_path_buf();
            let (result_tx, result_rx) = mpsc::channel();
            let handle = std::thread::spawn(move || {
                let outcome = refresh(
                    &journal_path,
                    &OwnerRefreshOptions {
                        expected_fingerprint: None,
                        expected_active_fingerprint: false,
                        expect_active_fingerprint_absent: false,
                    },
                    &probe,
                    &PanicSpp,
                    &|| false,
                );
                // This is the actual worker result observer, not an unrelated channel.
                assert!(result_tx.send(outcome.clone()).is_err());
                outcome
            });

            entered_rx.recv_timeout(StdDuration::from_secs(10)).unwrap();
            drop(result_rx);
            let held = probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap();
            let competing = TestProbe::new(fingerprint, |_, _, _| {
                panic!("a competing refresh must not execute while the worker owns the lease")
            });
            let busy = refresh(
                temp.path(),
                &OwnerRefreshOptions {
                    expected_fingerprint: None,
                    expected_active_fingerprint: false,
                    expect_active_fingerprint_absent: false,
                },
                &competing,
                &PanicSpp,
                &|| false,
            );

            release_tx.send(()).unwrap();
            let outcome = handle.join().unwrap();
            assert!(held);
            assert!(matches!(busy, OwnerRefreshOutcome::Busy { .. }));
            assert!(
                matches!(outcome, OwnerRefreshOutcome::PersistedReady { ref view } if owner_exit_code(view) == 0)
            );
            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap());
        }

        #[test]
        fn unwind_releases_the_lease_and_does_not_publish_ready() {
            let temp = setup_temp_journal();
            let fingerprint = "a".repeat(64);
            write_runtime_file(temp.path(), "ready", &fingerprint);

            struct PanickingProbe {
                fingerprint: String,
            }
            impl OwnerProbe for PanickingProbe {
                fn bundled_runtime_fingerprint(
                    &self,
                    _: &Path,
                    _: &Map<String, Value>,
                ) -> Option<String> {
                    Some(self.fingerprint.clone())
                }
                fn assess_bundled_runtime(
                    &self,
                    journal: &Path,
                    expected: Option<&str>,
                ) -> BundledRuntimePrerequisiteAssessment {
                    assess_bundled_runtime_prerequisite(journal, expected)
                }
                fn execute_generate(
                    &self,
                    _: &GenerateRequest,
                    _: &Path,
                    _: &Map<String, Value>,
                    _: &Cancellation,
                ) -> Result<GenerateResponse, ClientError> {
                    panic!("intentional panic inside generate");
                }
            }

            let probe = PanickingProbe { fingerprint };
            let journal_path = temp.path().to_path_buf();
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                refresh(
                    &journal_path,
                    &OwnerRefreshOptions {
                        expected_fingerprint: None,
                        expected_active_fingerprint: false,
                        expect_active_fingerprint_absent: false,
                    },
                    &probe,
                    &PanicSpp,
                    &|| false,
                )
            }));

            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap());

            let config = read_journal_config(temp.path()).unwrap().config.unwrap();
            let inspection = inspect_brain_state(temp.path(), &config, Timestamp::now());
            assert_ne!(inspection.projection.aggregate_state, "ready");
        }

        #[test]
        fn respond_with_config_probe_uses_the_snapshot_not_the_file() {
            let temp = tempfile::tempdir().expect("temp dir");
            std::fs::create_dir_all(temp.path().join("config")).expect("config dir");
            std::fs::write(
                temp.path().join("config/journal.json"),
                br#"{"providers":{"active":{"provider":"unknown"}}}"#,
            )
            .expect("write config");

            let probe = RespondWithConfigProbe {
                runtime: solstone_core_generate_wire::EndpointRuntime::default(),
            };

            let request = GenerateRequest {
                id: None,
                context: HEALTH_BRAIN_GENERATE_CONTEXT.to_owned(),
                contents: vec![ContentPart::Text {
                    text: "Reply with the single word OK.".to_owned(),
                }],
                system_instruction: None,
                temperature: 0.0,
                max_output_tokens: 512,
                timeout_s: Some(30.0),
                json_output: false,
                json_schema: None,
                attempt_index: 0,
                exclusive_admission: false,
                overflow_text: None,
                transport_retries: Some(0),
            };

            let snapshot = json!({
                "providers": {
                    "active": {
                        "provider": "google"
                    }
                }
            })
            .as_object()
            .unwrap()
            .clone();

            let result =
                probe.execute_generate(&request, temp.path(), &snapshot, &Cancellation::never());
            match result {
                Ok(GenerateResponse::Refused(refusal)) => {
                    assert_eq!(refusal.provider.as_deref(), Some("google"));
                    assert_eq!(
                        refusal.reason_code.as_ref().map(|r| r.as_wire()),
                        Some("provider_key_missing")
                    );
                }
                other => panic!("expected refused provider_key_missing, got {other:?}"),
            }
        }

        #[test]
        fn callable_safe_renewal_reuses_the_existing_generate_evidence() {
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(temp.path().join("config")).unwrap();
            let config = json!({"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"},"local":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential":"secret"}},"services":{"confidential":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential_fingerprint_sha256":"2bb80d537b1da3e38bd30361aa855686bde0eacd7162fef6a25fe97bf527a25b"}}});
            std::fs::write(
                temp.path().join("config/journal.json"),
                serde_json::to_vec(&config).unwrap(),
            )
            .unwrap();
            let now = Timestamp::now();
            let component = json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(now + SignedDuration::from_hours(24))});
            let permit = begin_refresh(temp.path(), now, None, None, false, None)
                .unwrap()
                .unwrap();
            finish_refresh(temp.path(),permit,json!({"configuration":component,"lane_prerequisites":component,"generate":component}),Timestamp::now(),None).unwrap();
            let before: Value =
                serde_json::from_slice(&std::fs::read(brain_state_path(temp.path())).unwrap())
                    .unwrap();
            let view = owner_view(temp.path(), config.as_object().unwrap(), Timestamp::now());
            assert_eq!(view.aggregate_state, "ready");
            struct ReadySpp;
            impl OwnerSppPrerequisite for ReadySpp {
                fn assess(&self, _: &Path, _: &Map<String, Value>, now: Timestamp) -> Value {
                    json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(now + SignedDuration::from_hours(24))})
                }
            }
            let probe = TestProbe::new("a".repeat(64), |_, _, _| {
                panic!("safe prerequisite renewal must not execute Generate")
            });
            let result = renew_prerequisites(
                temp.path(),
                view.fingerprint_sha256.as_deref(),
                &probe,
                &ReadySpp,
                &|| false,
            );
            assert!(matches!(result, OwnerRefreshOutcome::PersistedReady { .. }));
            let after: Value =
                serde_json::from_slice(&std::fs::read(brain_state_path(temp.path())).unwrap())
                    .unwrap();
            assert_eq!(
                after["evidence"]["generate"],
                before["evidence"]["generate"]
            );
            assert_eq!(
                after["evidence"]["configuration"],
                before["evidence"]["configuration"]
            );
            assert!(probe.captured_requests.lock().unwrap().is_empty());
            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap());
        }

        #[test]
        fn cancelled_started_renewal_does_not_finish() {
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(temp.path().join("config")).unwrap();
            let config = json!({"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"},"local":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential":"secret"}},"services":{"confidential":{"endpoint_url":"https://example.invalid/v1","served_model_id":"model","credential_fingerprint_sha256":"2bb80d537b1da3e38bd30361aa855686bde0eacd7162fef6a25fe97bf527a25b"}}});
            std::fs::write(
                temp.path().join("config/journal.json"),
                serde_json::to_vec(&config).unwrap(),
            )
            .unwrap();
            let now = Timestamp::now();
            let component = json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(now + SignedDuration::from_hours(24))});
            let permit = begin_refresh(temp.path(), now, None, None, false, None)
                .unwrap()
                .unwrap();
            finish_refresh(
                temp.path(),
                permit,
                json!({"configuration":component,"lane_prerequisites":component,"generate":component}),
                Timestamp::now(),
                None,
            )
            .unwrap();
            let before: Value =
                serde_json::from_slice(&std::fs::read(brain_state_path(temp.path())).unwrap())
                    .unwrap();
            let view = owner_view(temp.path(), config.as_object().unwrap(), Timestamp::now());
            assert_eq!(view.aggregate_state, "ready");
            let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let checking = std::sync::Arc::new(Mutex::new(None));
            struct ReadySpp {
                cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
                checking: std::sync::Arc<Mutex<Option<Value>>>,
            }
            impl OwnerSppPrerequisite for ReadySpp {
                fn assess(&self, journal: &Path, _: &Map<String, Value>, now: Timestamp) -> Value {
                    *self.checking.lock().unwrap() = Some(
                        serde_json::from_slice(&std::fs::read(brain_state_path(journal)).unwrap())
                            .unwrap(),
                    );
                    self.cancel
                        .store(true, std::sync::atomic::Ordering::Release);
                    json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(now + SignedDuration::from_hours(24))})
                }
            }
            let probe = TestProbe::new("a".repeat(64), |_, _, _| {
                panic!("a stopped renewal must not execute Generate")
            });
            let result = renew_prerequisites(
                temp.path(),
                view.fingerprint_sha256.as_deref(),
                &probe,
                &ReadySpp {
                    cancel: cancel.clone(),
                    checking: checking.clone(),
                },
                &|| cancel.load(std::sync::atomic::Ordering::Acquire),
            );
            assert!(matches!(result, OwnerRefreshOutcome::Cancelled));
            let after: Value =
                serde_json::from_slice(&std::fs::read(brain_state_path(temp.path())).unwrap())
                    .unwrap();
            assert_ne!(
                after, before,
                "renewal must actually start before cancellation"
            );
            assert_eq!(after, checking.lock().unwrap().clone().unwrap());
            assert!(probe.captured_requests.lock().unwrap().is_empty());
            assert!(!probe_file_lease_held(&brain_refresh_lease_path(temp.path())).unwrap());
        }

        #[test]
        fn a_key_outside_the_journal_does_not_count_as_configured() {
            let temp = tempfile::tempdir().unwrap();
            let receipt = temp.path().join("child-receipt");
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tests::full::key_outside_the_journal_child",
                    "--ignored",
                ])
                .env("BRAIN_OWNER_AMBIENT_KEY_RECEIPT", &receipt)
                .env("GOOGLE_API_KEY", "synthetic-ambient-key")
                .env("OPENAI_API_KEY", "synthetic-ambient-key")
                .env("ANTHROPIC_API_KEY", "synthetic-ambient-key")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "child stdout={} stderr={}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            // A misspelled exact test name may exit zero with no test executed.
            assert_eq!(std::fs::read(receipt).unwrap(), b"ambient-key-passed");
        }

        #[test]
        #[ignore = "run by a_key_outside_the_journal_does_not_count_as_configured in its isolated process"]
        fn key_outside_the_journal_child() {
            let receipt = std::env::var_os("BRAIN_OWNER_AMBIENT_KEY_RECEIPT").expect("receipt");
            let temp = tempfile::tempdir().unwrap();
            for (provider, key) in [
                ("google", "GOOGLE_API_KEY"),
                ("openai", "OPENAI_API_KEY"),
                ("anthropic", "ANTHROPIC_API_KEY"),
            ] {
                assert!(std::env::var(key).is_ok());
                for (env, reason) in [
                    (json!({}), Some("provider_key_missing")),
                    (json!({key: " "}), Some("provider_key_missing")),
                    (json!({key: "synthetic-journal-key"}), None),
                ] {
                    let config = json!({
                        "providers": {"active": {"provider": provider, "model": "m"}},
                        "env": env,
                    });
                    let seen = lane_prerequisite(
                        temp.path(),
                        config.as_object().unwrap(),
                        "byo-cloud",
                        None,
                        Timestamp::now(),
                        &RespondWithConfigProbe {
                            runtime: solstone_core_generate_wire::EndpointRuntime::default(),
                        },
                        &ProductionSppPrerequisite,
                    );
                    assert_eq!(seen["reason_code"].as_str(), reason, "{provider}: {seen}");
                }
            }
            std::fs::write(receipt, b"ambient-key-passed").unwrap();
        }

        #[test]
        fn callable_snapshot_aba_ignores_ambient_provider_overrides() {
            let temp = tempfile::tempdir().unwrap();
            let receipt = temp.path().join("child-receipt");
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tests::full::snapshot_aba_ambient_child",
                    "--ignored",
                ])
                .env("BRAIN_OWNER_SNAPSHOT_RECEIPT", &receipt)
                .env(
                    "SOLSTONE_GENERATE_PROVIDER_OVERRIDE",
                    "unsupported-ambient-provider",
                )
                .env("SOLSTONE_GENERATE_MODEL_OVERRIDE", "ambient-model")
                .env(
                    "SOLSTONE_GENERATE_API_KEY_OVERRIDE",
                    "synthetic-ambient-key",
                )
                .env("SOLSTONE_GENERATE_BASE_URL_OVERRIDE", "http://127.0.0.1:9")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "child stdout={} stderr={}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            // A misspelled exact test name may exit zero with no test executed.
            assert_eq!(
                std::fs::read(receipt).unwrap(),
                b"snapshot-aba-ambient-passed"
            );
        }

        #[test]
        #[ignore = "run by callable_snapshot_aba_ignores_ambient_provider_overrides in its isolated process"]
        fn snapshot_aba_ambient_child() {
            assert_eq!(
                std::env::var("SOLSTONE_GENERATE_PROVIDER_OVERRIDE").unwrap(),
                "unsupported-ambient-provider"
            );
            let receipt = std::env::var_os("BRAIN_OWNER_SNAPSHOT_RECEIPT").expect("parent receipt");
            let temp = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(temp.path().join("config")).unwrap();
            let a = json!({"providers":{"active":{"provider":"google","model":"snapshot-model"}}});
            let b = json!({"providers":{"active":{"provider":"openai","model":"file-model"}}});
            let file = temp.path().join("config/journal.json");
            std::fs::write(&file, serde_json::to_vec(&a).unwrap()).unwrap();
            let snapshot = read_journal_config(temp.path()).unwrap().config.unwrap();
            let probe = RespondWithConfigProbe {
                runtime: solstone_core_generate_wire::EndpointRuntime::default(),
            };
            let request = GenerateRequest {
                id: None,
                context: HEALTH_BRAIN_GENERATE_CONTEXT.to_owned(),
                contents: vec![ContentPart::Text {
                    text: "Reply with the single word OK.".to_owned(),
                }],
                system_instruction: None,
                temperature: 0.0,
                max_output_tokens: 512,
                timeout_s: Some(0.25),
                json_output: false,
                json_schema: None,
                attempt_index: 0,
                exclusive_admission: false,
                overflow_text: None,
                transport_retries: Some(0),
            };
            for file_config in [&a, &b, &a] {
                std::fs::write(&file, serde_json::to_vec(file_config).unwrap()).unwrap();
                match probe.execute_generate(
                    &request,
                    temp.path(),
                    &snapshot,
                    &Cancellation::never(),
                ) {
                    Ok(GenerateResponse::Refused(refusal)) => {
                        assert_eq!(refusal.provider.as_deref(), Some("google"));
                        assert_eq!(
                            refusal.reason_code.as_ref().map(|reason| reason.as_wire()),
                            Some("provider_key_missing")
                        );
                    }
                    other => panic!("checked snapshot lost: {other:?}"),
                }
            }
            std::fs::write(receipt, b"snapshot-aba-ambient-passed").unwrap();
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod observation_tests;

#[cfg(all(test, feature = "full-tests"))]
mod endpoint_checks_tests;

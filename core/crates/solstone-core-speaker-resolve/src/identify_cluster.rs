// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Prepared-plan assembly and replay-safe identify operation orchestration.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_entity::{
    EncoderIdentity, VoiceprintItem, hold_entity_trust_lock, normalize_embedding,
    read_entity_identity, saved_stream_layout,
};
use solstone_core_journal_io::{PathError, SegmentLayout};
use thiserror::Error;

use crate::candidate_tracker::{CandidateTracker, MERGE_THRESHOLD, best_matching_candidate};
use crate::direct_voiceprints::{
    DirectVoiceprintEntry, DirectVoiceprintKey, DirectVoiceprintsPlan,
    execute_direct_voiceprints_phase, plan_direct_voiceprints,
};
use crate::discovery_cache::{canonical_members, holds_lines, load_discovery_cache};
use crate::eligibility::{current_principal_id, speaker_attach_rejection_reason};
use crate::identify_forward_phases::{
    EntityPhasePlan, ForwardPhaseError, KeepSeparatePhaseEntry, LabelPlanItem,
    RetroTrackerPhasePlan, RetroVoiceprintEntry, SegmentCorrectionPlan, SegmentLabelPlan,
    SentinelPhasePlan, load_corrections, load_labels, load_resolved_clusters, phase_corrections,
    phase_entity, phase_keep_separate, phase_labels, phase_retro_tracker, phase_sentinel,
};
use crate::identify_operations::{
    EventPayload, FORWARD_PHASE_ORDER, ForwardPhase, IDENTIFY_OPERATION_SCHEMA_VERSION,
    IdentifyOperationError, IdentifyOperationEvent, MemberProvenance, OperationState,
    TerminalStatus, append_event, fold_all_operations, fold_operation, load_operations,
    operation_id_for_request, request_fingerprint,
};
use crate::identify_target::{
    IdentifyTargetOutcome, IdentifyTargetRequest, TargetResolution, resolve_identify_target,
};
use crate::keep_separate::pair_key;
use crate::owner_admission::{OWNER_IDENTITY_INVALID_REASON, OwnerAdmission, admitted_owner_id};
use crate::retroactive_confirm::plan_retroactive_confirm;

const CALLER: &str = "speaker_resolve.identify_cluster";

/// Raw inputs accepted by the native identify orchestrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifyClusterRequest {
    pub journal_root: PathBuf,
    pub cluster_id: i64,
    pub name: Option<String>,
    pub entity_id: Option<String>,
    pub resolve_only: bool,
    pub create_new: bool,
    pub entity_type: String,
    pub request_id: String,
    pub reviewed_near_match_entity_ids: Vec<String>,
    pub caller: String,
    pub actor: Option<String>,
}

/// Failure from planning or running an identify operation.
#[derive(Debug, Error)]
pub enum IdentifyClusterError {
    #[error("identify operation ledger failed: {0}")]
    Ledger(#[from] IdentifyOperationError),
    #[error("target resolution failed: {0}")]
    Target(#[from] crate::identify_target::IdentifyTargetError),
    #[error("candidate tracker failed: {0}")]
    Tracker(#[from] crate::candidate_tracker::CandidateTrackerError),
    #[error("entity store failed: {0}")]
    Entity(#[from] solstone_core_entity::EntityStoreError),
    #[error("speaker attach eligibility failed: {0}")]
    Eligibility(#[from] crate::eligibility::EligibilityError),
    #[error("entity trust lock failed: {0}")]
    Trust(#[from] solstone_core_entity::EntityTrustLockError),
    #[error("segment resolution failed: {0}")]
    Segment(#[from] crate::segment_catalog::SegmentResolutionError),
    #[error("retroactive confirm failed: {0}")]
    Retroactive(#[from] crate::retroactive_confirm::RetroactiveConfirmError),
    #[error("segment path resolution failed: {0}")]
    Path(#[from] PathError),
    #[error("voice members failed: {0}")]
    VoiceMembers(String),
}

#[derive(Debug, Clone)]
struct PlannedIdentify {
    fingerprint: String,
    prepared_plan: Value,
}

#[derive(Debug)]
enum ExecuteError {
    Repair {
        phase: ForwardPhase,
        code: &'static str,
        categories: BTreeMap<String, usize>,
        partial_report: Option<Value>,
    },
    Unexpected(String),
}

/// Build per-segment label/correction snapshots for an identify prepared plan.
pub fn segment_plans(
    journal_root: &Path,
    target_id: &str,
    cluster_members: &[MemberProvenance],
    timestamp: i64,
    operation_id: &str,
) -> Result<Vec<Value>, IdentifyClusterError> {
    let mut grouped = BTreeMap::<(String, SegmentLayout, String, String), BTreeSet<i64>>::new();
    let mut sources = BTreeMap::<(String, SegmentLayout, String, String), BTreeSet<String>>::new();
    for member in cluster_members {
        let key = (
            member.day.clone(),
            member.stream_layout,
            member.stream.clone(),
            member.segment_key.clone(),
        );
        grouped
            .entry(key.clone())
            .or_default()
            .insert(member.sentence_id);
        sources
            .entry(key)
            .or_default()
            .insert(member.source.clone());
    }

    let mut plans = Vec::new();
    for ((day, stream_layout, stream, segment_key), sentence_ids) in grouped {
        let directory = crate::segment_catalog::resolve_exact_dir(
            journal_root,
            &day,
            &stream,
            &segment_key,
            stream_layout,
        )?;
        let labels = load_labels(&directory);
        let corrections = load_corrections(&directory);
        let existing_keys = corrections
            .iter()
            .filter_map(|row| {
                row.get("sentence_id").and_then(Value::as_i64).map(|sentence_id| {
                    json!({"sentence_id":sentence_id,"corrected_speaker":row.get("corrected_speaker").cloned().unwrap_or(Value::Null)})
                })
            })
            .collect::<Vec<_>>();
        let existing = existing_keys
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("sentence_id")?.as_i64()?,
                    row.get("corrected_speaker").cloned().unwrap_or(Value::Null),
                ))
            })
            .collect::<HashSet<_>>();
        let mut label_entries = Vec::new();
        let mut rows_to_append = Vec::new();
        for sentence_id in sentence_ids {
            let prior = labels.get(&sentence_id).cloned();
            let mut intended = prior
                .clone()
                .unwrap_or_else(|| json!({"sentence_id":sentence_id}));
            let intended_row = intended
                .as_object_mut()
                .expect("indexed label is an object");
            intended_row.remove("candidate");
            intended_row.insert("speaker".into(), json!(target_id));
            intended_row.insert("confidence".into(), json!("high"));
            intended_row.insert("method".into(), json!("user_identified"));
            label_entries.push(json!({
                "sentence_id": sentence_id,
                "prior_state": if prior.is_some() { "present" } else { "absent" },
                "prior_label": prior,
                "intended_label": intended,
            }));
            if !existing.contains(&(sentence_id, Value::String(target_id.to_owned()))) {
                let original = labels.get(&sentence_id);
                rows_to_append.push(json!({
                    "sentence_id":sentence_id,
                    "original_speaker":original.and_then(|label| label.get("speaker")).cloned().unwrap_or(Value::Null),
                    "corrected_speaker":target_id,
                    "original_method":original.and_then(|label| label.get("method")).cloned().unwrap_or(Value::Null),
                    "timestamp":timestamp,
                    "operation_id":operation_id,
                    "correction_kind":"identify",
                }));
            }
        }
        let segment_sources = sources
            .remove(&(
                day.clone(),
                stream_layout,
                stream.clone(),
                segment_key.clone(),
            ))
            .unwrap_or_default();
        let sources_vec = segment_sources.into_iter().collect::<Vec<_>>();
        let source = sources_vec.first().cloned().unwrap_or_default();
        plans.push(json!({
            "day": day,
            "stream_layout": stream_layout.as_str(),
            "stream": stream,
            "segment_key": segment_key,
            "source": source,
            "sources": sources_vec,
            "labels": label_entries,
            "corrections": {"existing_keys": existing_keys, "rows_to_append": rows_to_append},
        }));
    }
    Ok(plans)
}

/// Where an identify operation's sentences come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MemberSource<'a> {
    /// A cluster in the discovery cache, addressed by `request.cluster_id` and
    /// checked against the lines the owner reviewed, where the caller knows them.
    Discovery(Option<&'a str>),
    /// Every unnamed sentence of one speaker-pool voice, checked against the
    /// sentence the owner tapped.
    Voice(i64, Option<&'a crate::voice_members::VoiceAnchor>),
}

/// Execute an identify request, resuming its append-only operation ledger when needed.
///
/// Names whichever voice has `request.cluster_id` when this runs.
pub fn identify_cluster(
    request: &IdentifyClusterRequest,
    encoder: &EncoderIdentity,
) -> Result<Value, IdentifyClusterError> {
    identify_reviewed_cluster(request, None, encoder)
}

/// The same for a voice the owner reviewed, told by its `lines_digest`.
///
/// A new naming starts only while the number still holds exactly those lines.
/// Otherwise nothing is written and the status is `voice_changed`. One that has
/// started keeps the lines of its plan, whatever the number holds by then.
pub fn identify_reviewed_cluster(
    request: &IdentifyClusterRequest,
    reviewed: Option<&str>,
    encoder: &EncoderIdentity,
) -> Result<Value, IdentifyClusterError> {
    let result = identify_from(request, MemberSource::Discovery(reviewed), encoder)?;
    reresolve_after_identify(request, &result);
    Ok(result)
}

/// Name one speaker-pool voice as an existing person, everywhere it is still unnamed.
///
/// The same resumable operation as `identify_cluster`, with its sentences taken
/// from the pool voice (`voice_members`) and `request.cluster_id` ignored. It
/// writes labels, corrections and voiceprints and confirms the pool voice.
pub fn identify_voice(
    request: &IdentifyClusterRequest,
    voice_id: i64,
    anchor: Option<&crate::voice_members::VoiceAnchor>,
    encoder: &EncoderIdentity,
) -> Result<Value, IdentifyClusterError> {
    let result = identify_from(request, MemberSource::Voice(voice_id, anchor), encoder)?;
    reresolve_after_identify(request, &result);
    Ok(result)
}

/// Once a naming has committed, the people already derived from its segments
/// follow the new labels, and their recent activities are asked to think
/// again. This runs after the operation's locks are released, and a failure
/// here never undoes the naming: it is logged, and the next naming of those
/// segments tries again.
fn reresolve_after_identify(request: &IdentifyClusterRequest, result: &Value) {
    if result["status"] != "identified" {
        return;
    }
    let Some(operation_id) = result["operation_id"].as_str() else {
        return;
    };
    let ledger_path = identify_ledger_path(&request.journal_root);
    let Ok(Some(state)) =
        load_operations(&ledger_path).and_then(|rows| fold_operation(&rows, operation_id))
    else {
        return;
    };
    let plan = &state.prepared_plan;
    let named = plan["target"]["entity_id"]
        .as_str()
        .map(str::to_owned)
        .into_iter()
        .collect::<Vec<_>>();
    let changed = changed_segments(plan);
    if let Err(error) = crate::activity_reresolution::reresolve_changed_segments(
        &request.journal_root,
        &changed,
        &named,
    ) {
        log::warn!("identify: derived people not re-resolved: {error}");
    }
    crate::activity_reresolution::ask_after_relabel(&request.journal_root, &changed, None);
}

/// The segments whose labels a naming's plan writes, each once.
pub(crate) fn changed_segments(plan: &Value) -> Vec<crate::activity_reresolution::ChangedSegment> {
    members_from_plan(plan)
        .into_iter()
        .map(|member| crate::activity_reresolution::ChangedSegment {
            day: member.day,
            stream: member.stream,
            segment_key: member.segment_key,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn identify_from(
    request: &IdentifyClusterRequest,
    source: MemberSource,
    encoder: &EncoderIdentity,
) -> Result<Value, IdentifyClusterError> {
    let operation_id = operation_id_for_request(&request.request_id)?;
    if request.resolve_only {
        return resolve_only_result(request);
    }

    let _trust = hold_entity_trust_lock(&request.journal_root)?;
    let ledger_path = identify_ledger_path(&request.journal_root);
    let rows = load_operations(&ledger_path)?;
    let state = fold_operation(&rows, &operation_id)?;
    let prepared_plan = if let Some(state) = state.as_ref() {
        match state.terminal_status {
            TerminalStatus::RepairRequired => {
                let Some(repair) = state.repair_required.as_ref() else {
                    return Ok(state_status_result(state));
                };
                let EventPayload::RepairRequired {
                    phase, repair_code, ..
                } = &repair.payload
                else {
                    return Ok(state_status_result(state));
                };
                if repair_code != OWNER_IDENTITY_INVALID_REASON
                    || !matches!(
                        admitted_owner_id(&request.journal_root),
                        OwnerAdmission::Admitted(_)
                    )
                {
                    return Ok(state_status_result(state));
                }
                if !request_matches_state(request, source, &operation_id, state)? {
                    return Ok(fingerprint_conflict_result(&operation_id, state));
                }
                let resume_event = event(
                    request,
                    &operation_id,
                    format!("{}:resumed", repair.event_id),
                    EventPayload::RepairResumed {
                        repair_event_id: repair.event_id.clone(),
                        phase: *phase,
                    },
                );
                append_event(&ledger_path, &resume_event)?;
                let Some(resumed) = fold_operation(&load_operations(&ledger_path)?, &operation_id)?
                else {
                    return recoverable_result(
                        &ledger_path,
                        &operation_id,
                        "resumed operation disappeared".to_owned(),
                    );
                };
                if resumed.terminal_status != TerminalStatus::InProgress {
                    return Ok(state_status_result(&resumed));
                }
                resumed.prepared_plan
            }
            _ => {
                if !request_matches_state(request, source, &operation_id, state)? {
                    return Ok(fingerprint_conflict_result(&operation_id, state));
                }
                if state.terminal_status == TerminalStatus::InProgress {
                    state.prepared_plan.clone()
                } else {
                    return Ok(state_status_result(state));
                }
            }
        }
    } else {
        let planned = match plan_identify_from(request, source, &operation_id)? {
            Ok(planned) => planned,
            Err(early) => return Ok(early),
        };
        for other in fold_all_operations(&rows)? {
            if other.operation_id == operation_id
                || other.terminal_status != TerminalStatus::Committed
            {
                continue;
            }
            if other.cluster_member_set
                != members_from_plan(&planned.prepared_plan)
                    .into_iter()
                    .collect()
            {
                continue;
            }
            if other.target_entity_id
                == planned.prepared_plan["target"]["entity_id"]
                    .as_str()
                    .map(str::to_owned)
            {
                return Ok(other.result.unwrap_or_else(|| {
                    json!({"status":"identified","operation_id":other.operation_id,"operation_state":"committed"})
                }));
            }
            return Ok(
                json!({"status":"conflict","operation_id":operation_id,"operation_state":"not_prepared","conflict_code":"member_set_target_conflict","conflicting_operation_id":other.operation_id}),
            );
        }
        append_prepared(&ledger_path, request, &operation_id, &planned)?;
        planned.prepared_plan
    };

    match execute_forward(&ledger_path, request, &prepared_plan, encoder) {
        Ok(result) => Ok(result),
        Err(ExecuteError::Repair {
            phase,
            code,
            categories,
            partial_report,
        }) => {
            let repair_categories = Value::Object(
                categories
                    .into_iter()
                    .map(|(key, value)| (key, json!(value)))
                    .collect(),
            );
            let completed_phases = current_phase_names(&ledger_path, &operation_id)?;
            let pending_phases = pending_phase_names(&completed_phases);
            let partial_report = match partial_report {
                None => json!({"pending_phases": pending_phases}),
                Some(value) => value,
            };
            let event = event(
                request,
                &operation_id,
                next_repair_event_id(&ledger_path, &operation_id, phase)?,
                EventPayload::RepairRequired {
                    phase,
                    repair_code: code.to_owned(),
                    repair_categories: repair_categories.clone(),
                    partial_report,
                },
            );
            append_event(&ledger_path, &event)?;
            Ok(json!({
                "status":"repair_required",
                "operation_id":operation_id,
                "operation_state":"repair_required",
                "phase":phase.as_str(),
                "repair_code":code,
                "repair_categories":repair_categories,
                "completed_phases":completed_phases,
                "pending_phases":pending_phases,
            }))
        }
        Err(ExecuteError::Unexpected(error)) => {
            recoverable_result(&ledger_path, &operation_id, error)
        }
    }
}

fn resolve_only_result(request: &IdentifyClusterRequest) -> Result<Value, IdentifyClusterError> {
    let outcome = resolve_identify_target(&target_request(request))?;
    Ok(target_outcome_value(outcome))
}

fn request_matches_state(
    request: &IdentifyClusterRequest,
    source: MemberSource,
    operation_id: &str,
    state: &OperationState,
) -> Result<bool, IdentifyClusterError> {
    if stored_request_matches_raw(&state.prepared_plan, request, source) {
        return Ok(true);
    }
    Ok(matches!(
        plan_identify_from(request, source, operation_id)?,
        Ok(planned) if planned.fingerprint == state.request_fingerprint
    ))
}

#[cfg(test)]
fn plan_identify(
    request: &IdentifyClusterRequest,
    operation_id: &str,
) -> Result<Result<PlannedIdentify, Value>, IdentifyClusterError> {
    plan_identify_from(request, MemberSource::Discovery(None), operation_id)
}

/// Members for a voice operation, or the early answer when there is nothing to plan.
fn voice_plan_members(
    request: &IdentifyClusterRequest,
    voice_id: i64,
    anchor: Option<&crate::voice_members::VoiceAnchor>,
) -> Result<Result<Vec<MemberProvenance>, Value>, IdentifyClusterError> {
    if request
        .entity_id
        .as_deref()
        .is_none_or(|id| id.trim().is_empty())
        || request.create_new
    {
        return Ok(Err(
            json!({"status":"invalid_request","error":"naming a voice needs an existing person"}),
        ));
    }
    let lookup = crate::voice_members::voice_members(&request.journal_root, voice_id, anchor)
        .map_err(|error| IdentifyClusterError::VoiceMembers(error.to_string()))?;
    let (confirmed_entity, members) = match lookup {
        crate::voice_members::VoiceLookup::Missing => {
            return Ok(Err(json!({"status":"voice_not_found","voice_id":voice_id})));
        }
        crate::voice_members::VoiceLookup::Changed => {
            return Ok(Err(json!({"status":"voice_changed","voice_id":voice_id})));
        }
        crate::voice_members::VoiceLookup::OwnerVoiceUnavailable => {
            return Ok(Err(
                json!({"status":"owner_voice_unavailable","voice_id":voice_id}),
            ));
        }
        crate::voice_members::VoiceLookup::Found {
            confirmed_entity,
            members,
        } => (confirmed_entity, members),
    };
    if let OwnerAdmission::Admitted(owner) = admitted_owner_id(&request.journal_root) {
        // The owner's own voice is set up through the owner voice flows.
        if confirmed_entity.as_deref() == Some(owner.as_str()) {
            return Ok(Err(json!({"status":"principal_voice","voice_id":voice_id})));
        }
        if request.entity_id.as_deref().map(str::trim) == Some(owner.as_str()) {
            return Ok(Err(
                json!({"status":"principal_target","voice_id":voice_id}),
            ));
        }
    }
    if members.is_empty() {
        return Ok(Err(json!({"status":"nothing_to_name","voice_id":voice_id})));
    }
    Ok(Ok(members))
}

fn plan_identify_from(
    request: &IdentifyClusterRequest,
    source: MemberSource,
    operation_id: &str,
) -> Result<Result<PlannedIdentify, Value>, IdentifyClusterError> {
    let members = match source {
        MemberSource::Voice(voice_id, anchor) => {
            match voice_plan_members(request, voice_id, anchor)? {
                Ok(members) => members,
                Err(early) => return Ok(Err(early)),
            }
        }
        MemberSource::Discovery(reviewed) => match discovery_members(request, reviewed)? {
            Ok(members) => members,
            Err(early) => return Ok(Err(early)),
        },
    };
    plan_identify_members(request, source, operation_id, members)
}

fn discovery_members(
    request: &IdentifyClusterRequest,
    reviewed: Option<&str>,
) -> Result<Result<Vec<MemberProvenance>, Value>, IdentifyClusterError> {
    let cache = load_discovery_cache(&request.journal_root);
    let held = cache
        .as_ref()
        .and_then(|cache| cache["clusters"].get(request.cluster_id.to_string()))
        .and_then(Value::as_array);
    // Checked on the very lines the plan is made of.
    if let Some(reviewed) = reviewed
        && !held.is_some_and(|held| holds_lines(held, reviewed))
    {
        return Ok(Err(json!({"status":"voice_changed"})));
    }
    if cache.is_none() {
        return Ok(Err(
            json!({"error":"Invalid discovery cache. Run scan again."}),
        ));
    }
    let Some(raw_members) = held else {
        return Ok(Err(
            json!({"error":format!("Cluster {} not found in scan results.", request.cluster_id)}),
        ));
    };
    if raw_members.is_empty() {
        return Ok(Err(
            json!({"error":format!("Cluster {} not found in scan results.", request.cluster_id)}),
        ));
    }
    match canonical_members(raw_members) {
        // A cache written before the retired-model check can still hold old
        // lines; they can't be compared with the voice, so they aren't named.
        Ok(members) => Ok(Ok(members
            .into_iter()
            .filter(|member| {
                !crate::retired_model::located_source_from_retired_model(
                    &request.journal_root,
                    &member.day,
                    &member.stream,
                    &member.segment_key,
                    member.stream_layout,
                    &member.source,
                )
            })
            .collect())),
        Err(_) => Ok(Err(
            json!({"error":"Invalid discovery cache. Run scan again."}),
        )),
    }
}

fn plan_identify_members(
    request: &IdentifyClusterRequest,
    source: MemberSource,
    operation_id: &str,
    members: Vec<MemberProvenance>,
) -> Result<Result<PlannedIdentify, Value>, IdentifyClusterError> {
    let target = match resolve_identify_target(&target_request(request))? {
        IdentifyTargetOutcome::Ready(target) => target,
        outcome => return Ok(Err(target_outcome_value(outcome))),
    };
    if !target.will_create && !request.reviewed_near_match_entity_ids.is_empty() {
        return Ok(Err(
            json!({"status":"invalid_request","error":"reviewed_near_match_entity_ids is only valid for create"}),
        ));
    }
    let planned_at = solstone_core_time::utc_rfc3339(Timestamp::now());
    let added_at = Timestamp::now().as_millisecond();
    // Naming a voice from a sentence the owner tapped keeps that recording's
    // voiceprints even when it overlaps; a discovered voice has no such pick.
    let owner_picked = match source {
        MemberSource::Voice(_, anchor) => anchor,
        MemberSource::Discovery(_) => None,
    };
    let direct = match plan_direct_voiceprints(
        &request.journal_root,
        &target.entity_id,
        &members,
        owner_picked,
        added_at,
    ) {
        Ok(plan) => plan,
        Err(error) => {
            return Ok(Err(
                json!({"status":"recoverable","error":error.to_string()}),
            ));
        }
    };
    let planning_owner_entity_id = match admitted_owner_id(&request.journal_root) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => {
            return Ok(Err(
                json!({"status":"recoverable","error":OWNER_IDENTITY_INVALID_REASON}),
            ));
        }
    };
    let assertions = match validate_near_matches(request, &target, operation_id)? {
        Ok(assertions) => assertions,
        Err(early) => return Ok(Err(early)),
    };
    let retro = match source {
        MemberSource::Discovery(_) => build_retro_plan(
            &request.journal_root,
            &target.entity_id,
            &direct.items,
            added_at,
            &planning_owner_entity_id,
        )?,
        MemberSource::Voice(voice_id, _) => build_voice_retro_plan(
            &request.journal_root,
            voice_id,
            &target.entity_id,
            &planning_owner_entity_id,
        )?,
    };
    let resolved = load_resolved_clusters(&request.journal_root);
    let prior_identity = read_entity_identity(&request.journal_root, &target.entity_id)?
        .map(|identity| identity.value().clone());
    let intended_identity = if target.will_create {
        json!({"id":target.entity_id,"name":target.entity_name,"type":target.entity_type})
    } else {
        prior_identity.clone().unwrap_or_else(
            || json!({"id":target.entity_id,"name":target.entity_name,"type":target.entity_type}),
        )
    };
    let (cluster_json, sentinel) = match source {
        MemberSource::Discovery(_) => {
            let cluster_key = request.cluster_id.to_string();
            (
                json!({"cluster_id": request.cluster_id, "member_count": members.len(), "members": members.iter().map(member_json).collect::<Vec<_>>()}),
                json!({"cluster_key": cluster_key, "prior_entry": resolved.get(&cluster_key).cloned(), "intended_entry": {"entity_id": target.entity_id, "label": target.entity_name, "ts": planned_at}}),
            )
        }
        // A voice has no discovery cluster to mark resolved.
        MemberSource::Voice(voice_id, _) => (
            json!({"cluster_id": null, "voice_id": voice_id, "member_count": members.len(), "members": members.iter().map(member_json).collect::<Vec<_>>()}),
            json!({"cluster_key": format!("voice:{voice_id}"), "prior_entry": null, "intended_entry": null}),
        ),
    };
    let fingerprint = request_fingerprint(
        &members,
        &target.entity_id,
        target.will_create,
        &target.entity_type,
        &request.reviewed_near_match_entity_ids,
    );
    let plan = json!({
        "plan_schema_version": 2,
        "operation_id": operation_id,
        "request_id": request.request_id,
        "planned_at": planned_at,
        "request": raw_request(request, source),
        "cluster": cluster_json,
        "target": {"entity_id": target.entity_id, "entity_name": target.entity_name, "entity_type": target.entity_type, "will_create": target.will_create},
        "entity_identity": {"prior_identity": prior_identity, "intended_identity": intended_identity, "expected_history_operation": {"operation_kind": "speaker_identify", "operation_id": operation_id}},
        "direct_voiceprints": direct_plan_json(&direct.plan),
        "segments": segment_plans(&request.journal_root, &target.entity_id, &members, added_at, operation_id)?,
        "retro_confirm": retro,
        "sentinel": sentinel,
        "keep_separate_assertions": assertions,
    });
    Ok(Ok(PlannedIdentify {
        fingerprint,
        prepared_plan: plan,
    }))
}

fn execute_forward(
    ledger_path: &Path,
    request: &IdentifyClusterRequest,
    prepared_plan: &Value,
    encoder: &EncoderIdentity,
) -> Result<Value, ExecuteError> {
    let operation_id = required_string(prepared_plan, "operation_id")?;
    let request_id = required_string(prepared_plan, "request_id")?;
    for phase in FORWARD_PHASE_ORDER {
        let rows = load_operations(ledger_path)
            .map_err(|error| ExecuteError::Unexpected(error.to_string()))?;
        if fold_operation(&rows, &operation_id)
            .map_err(|error| ExecuteError::Unexpected(error.to_string()))?
            .is_some_and(|state| state.phase_checkpoints.contains_key(&phase))
        {
            continue;
        }
        let mut checkpoint = run_phase(phase, &request.journal_root, prepared_plan, encoder)?;
        let checkpoint_object = checkpoint.as_object_mut().ok_or_else(|| {
            ExecuteError::Unexpected("phase checkpoint is not an object".to_owned())
        })?;
        checkpoint_object.insert(
            "phase_status".to_owned(),
            Value::String("complete".to_owned()),
        );
        checkpoint_object.insert(
            "completed_at".to_owned(),
            Value::String(solstone_core_time::utc_rfc3339(Timestamp::now())),
        );
        let event = event(
            request,
            &operation_id,
            format!("{operation_id}:checkpoint:{}", phase.as_str()),
            EventPayload::Checkpoint { phase, checkpoint },
        );
        append_event(ledger_path, &event)
            .map_err(|error| ExecuteError::Unexpected(error.to_string()))?;
    }
    let rows = load_operations(ledger_path)
        .map_err(|error| ExecuteError::Unexpected(error.to_string()))?;
    let state = fold_operation(&rows, &operation_id)
        .map_err(|error| ExecuteError::Unexpected(error.to_string()))?
        .ok_or_else(|| ExecuteError::Unexpected("prepared operation disappeared".to_owned()))?;
    let result = forward_success_result(prepared_plan, &state.phase_checkpoints);
    let event = event(
        request,
        &operation_id,
        format!("{operation_id}:committed"),
        EventPayload::Committed {
            result: result.clone(),
        },
    );
    append_event(ledger_path, &event)
        .map_err(|error| ExecuteError::Unexpected(error.to_string()))?;
    let _ = request_id;
    Ok(result)
}

fn run_phase(
    phase: ForwardPhase,
    root: &Path,
    plan: &Value,
    encoder: &EncoderIdentity,
) -> Result<Value, ExecuteError> {
    // A resumed operation replays its stored plan, so every phase that names
    // the target or gives it voiceprints first checks it is still a person.
    if matches!(
        phase,
        ForwardPhase::DirectVoiceprints
            | ForwardPhase::Corrections
            | ForwardPhase::Labels
            | ForwardPhase::RetroTracker
    ) {
        let target = entity_phase_plan(plan)?.target_entity_id;
        let admissible = read_entity_identity(root, &target)
            .map_err(|error| ExecuteError::Unexpected(error.to_string()))?
            .is_some_and(|snapshot| {
                solstone_core_entity::is_admissible_person(&solstone_core_entity::JournalEntity {
                    id: snapshot.entity_id().to_owned(),
                    value: snapshot.value().clone(),
                })
            });
        if !admissible {
            return Err(ExecuteError::Repair {
                phase,
                code: "target_not_person",
                categories: BTreeMap::from([("target".to_owned(), 1)]),
                partial_report: None,
            });
        }
    }
    if phase == ForwardPhase::DirectVoiceprints {
        return execute_direct_voiceprints_phase(root, &direct_phase_plan(plan)?, encoder)
            .map(|value| value.checkpoint_fields())
            .map_err(|error| match error {
                crate::direct_voiceprints::DirectVoiceprintsError::RepairRequired {
                    phase,
                    code,
                    categories,
                    partial_report,
                } => ExecuteError::Repair {
                    phase,
                    code,
                    categories,
                    partial_report,
                },
                other => ExecuteError::Unexpected(other.to_string()),
            });
    }
    let result = match phase {
        ForwardPhase::Entity => {
            phase_entity(root, &entity_phase_plan(plan)?).map(|value| value.fields)
        }
        ForwardPhase::KeepSeparate => phase_keep_separate(
            root,
            &required_string(plan, "operation_id")?,
            &keep_separate_entries(plan)?,
        )
        .map(|value| value.fields),
        ForwardPhase::DirectVoiceprints => unreachable!("handled before shared phase mapping"),
        ForwardPhase::Corrections => phase_corrections(
            root,
            &required_string(plan, "operation_id")?,
            &correction_plans(plan)?,
        )
        .map(|value| value.fields),
        ForwardPhase::Labels => phase_labels(root, &label_plans(plan)?).map(|value| value.fields),
        ForwardPhase::RetroTracker => {
            let mut tracker = CandidateTracker::new(root);
            phase_retro_tracker(root, &mut tracker, &retro_phase_plan(plan)?, encoder)
                .map(|value| value.fields)
        }
        ForwardPhase::Sentinel => {
            phase_sentinel(root, &sentinel_phase_plan(plan)?).map(|value| value.fields)
        }
    };
    result.map_err(map_forward_error)
}

fn append_prepared(
    path: &Path,
    request: &IdentifyClusterRequest,
    operation_id: &str,
    planned: &PlannedIdentify,
) -> Result<(), IdentifyClusterError> {
    let mut event = event(
        request,
        operation_id,
        format!("{operation_id}:prepared"),
        EventPayload::Prepared {
            request_fingerprint: planned.fingerprint.clone(),
            prepared_plan: planned.prepared_plan.clone(),
        },
    );
    event.ts = planned.prepared_plan["planned_at"]
        .as_str()
        .unwrap_or(&event.ts)
        .to_owned();
    append_event(path, &event)?;
    Ok(())
}

fn event(
    request: &IdentifyClusterRequest,
    operation_id: &str,
    event_id: String,
    payload: EventPayload,
) -> IdentifyOperationEvent {
    IdentifyOperationEvent {
        schema_version: IDENTIFY_OPERATION_SCHEMA_VERSION,
        event_id,
        operation_id: operation_id.to_owned(),
        request_id: request.request_id.clone(),
        ts: solstone_core_time::utc_rfc3339(Timestamp::now()),
        caller: if request.caller.is_empty() {
            CALLER.to_owned()
        } else {
            request.caller.clone()
        },
        actor: request.actor.clone(),
        payload,
    }
}

fn next_repair_event_id(
    ledger_path: &Path,
    operation_id: &str,
    phase: ForwardPhase,
) -> Result<String, IdentifyClusterError> {
    let attempts = load_operations(ledger_path)?
        .iter()
        .filter(|row| {
            row.event.operation_id == operation_id
                && matches!(
                    &row.event.payload,
                    EventPayload::RepairRequired { phase: repair_phase, .. } if *repair_phase == phase
                )
        })
        .count();
    let base = format!("{operation_id}:repair_required:{}", phase.as_str());
    Ok(if attempts == 0 {
        base
    } else {
        format!("{base}:retry:{attempts}")
    })
}

fn target_request(request: &IdentifyClusterRequest) -> IdentifyTargetRequest {
    IdentifyTargetRequest {
        journal_root: request.journal_root.clone(),
        cluster_id: request.cluster_id,
        name: request.name.clone(),
        entity_id: request.entity_id.clone(),
        resolve_only: request.resolve_only,
        create_new: request.create_new,
        entity_type: request.entity_type.clone(),
        reviewed_near_match_entity_ids: request.reviewed_near_match_entity_ids.clone(),
    }
}

fn target_outcome_value(outcome: IdentifyTargetOutcome) -> Value {
    match outcome {
        IdentifyTargetOutcome::Ready(target) => {
            json!({"status":"ready","entity_id":target.entity_id,"entity_name":target.entity_name})
        }
        IdentifyTargetOutcome::Resolved {
            entity_id,
            entity_name,
            has_voice,
        } => {
            json!({"status":"resolved","entity_id":entity_id,"entity_name":entity_name,"has_voice":has_voice})
        }
        IdentifyTargetOutcome::Ambiguous {
            ambiguity_id,
            candidates,
        } => {
            json!({"status":"ambiguous","ambiguity_id":ambiguity_id,"candidates":candidates.iter().map(candidate_json).collect::<Vec<_>>() })
        }
        IdentifyTargetOutcome::NoMatch { candidates } => {
            json!({"status":"no_match","candidates":candidates.iter().map(candidate_json).collect::<Vec<_>>() })
        }
        IdentifyTargetOutcome::PrincipalMatch => {
            json!({"status":"principal_match","this_is_me":true})
        }
        IdentifyTargetOutcome::NameUnavailable => {
            json!({"status":"invalid_request","error":"name is unavailable"})
        }
        IdentifyTargetOutcome::NameRequired => json!({"error":"name is required"}),
        IdentifyTargetOutcome::DestinationOccupied { entity_id } => {
            json!({"status":"destination_occupied","entity_id":entity_id,"error":format!("Entity id '{entity_id}' already exists.")})
        }
        IdentifyTargetOutcome::EntityMerged {
            entity_id,
            successor,
        } => {
            json!({"status":"entity_merged","entity_id":entity_id,"successor":successor,"error":format!("'{entity_id}' was merged into '{successor}'. Merges can't be undone, so name this speaker '{successor}' instead.")})
        }
        IdentifyTargetOutcome::EntityNotFound { entity_id } => {
            json!({"error":format!("Entity '{entity_id}' not found."),"not_found":true})
        }
        IdentifyTargetOutcome::NonPersonEntity {
            entity_id,
            entity_type,
        } => {
            json!({"status":"invalid_request","error":"target entity is not an admissible Person","entity_id":entity_id,"entity_type":entity_type})
        }
        IdentifyTargetOutcome::InvalidEntityType { entity_type } => {
            json!({"error":format!("Invalid entity type: {entity_type}"),"invalid_entity_type":true})
        }
        IdentifyTargetOutcome::NonPersonCreateType { entity_type } => {
            json!({"status":"invalid_request","error":"target entity type is not an admissible Person","entity_type":entity_type})
        }
    }
}

fn candidate_json(candidate: &crate::identify_target::IdentifyCandidateRow) -> Value {
    json!({"id":candidate.id,"name":candidate.name,"tier":candidate.tier,"score":candidate.score,"has_voice":candidate.has_voice})
}
fn member_json(member: &MemberProvenance) -> Value {
    json!({
        "day": member.day,
        "stream_layout": member.stream_layout.as_str(),
        "stream": member.stream,
        "segment_key": member.segment_key,
        "source": member.source,
        "sentence_id": member.sentence_id,
    })
}
fn raw_request(request: &IdentifyClusterRequest, source: MemberSource) -> Value {
    let mut reviewed_ids = request.reviewed_near_match_entity_ids.clone();
    reviewed_ids.sort();
    let mut raw = json!({"cluster_id":request.cluster_id,"name":request.name.as_deref().map(str::trim).filter(|v| !v.is_empty()),"entity_id":request.entity_id.as_deref().map(str::trim).filter(|v| !v.is_empty()),"resolve_only":false,"create_new":request.create_new,"entity_type":request.entity_type,"reviewed_near_match_entity_ids":reviewed_ids});
    // Discovery rows keep their exact historical shape; only a voice adds its id.
    if let MemberSource::Voice(voice_id, anchor) = source {
        raw["cluster_id"] = Value::Null;
        raw["voice_id"] = json!(voice_id);
        raw["anchor"] = anchor.map_or(Value::Null, |anchor| {
            json!({"day":anchor.day,"stream":anchor.stream,"segment_key":anchor.segment_key,"source":anchor.source,"sentence_id":anchor.sentence_id})
        });
    }
    raw
}
fn identify_ledger_path(root: &Path) -> PathBuf {
    root.join("speakers/identify-operations.jsonl")
}

fn validate_near_matches(
    request: &IdentifyClusterRequest,
    target: &TargetResolution,
    operation_id: &str,
) -> Result<Result<Vec<Value>, Value>, IdentifyClusterError> {
    if request.reviewed_near_match_entity_ids.is_empty() {
        if target.visible_candidate_ids.is_empty() {
            return Ok(Ok(Vec::new()));
        }
        return Ok(Err(json!({
            "status":"invalid_request",
            "error":"reviewed_near_match_entity_ids must match shown near matches",
            "invalid_request_code":"reviewed_near_match_set_mismatch",
            "expected_reviewed_near_match_entity_ids":target.visible_candidate_ids,
            "actual_reviewed_near_match_entity_ids":[],
        })));
    }
    let entities = solstone_core_entity::load_all_journal_entities(&request.journal_root)?;
    let principal_id = current_principal_id(&request.journal_root)?;
    let shown = target
        .visible_candidate_ids
        .iter()
        .cloned()
        .collect::<HashSet<_>>();
    let invalid = request
        .reviewed_near_match_entity_ids
        .iter()
        .filter_map(|id| {
            speaker_attach_rejection_reason(
                id,
                &entities,
                &target.entity_id,
                Some(&shown),
                &principal_id,
            )
            .map(|reason| json!({"entity_id":id,"reason":reason.as_str()}))
        })
        .collect::<Vec<_>>();
    if !invalid.is_empty() {
        return Ok(Err(json!({
            "status":"invalid_request",
            "error":"invalid reviewed_near_match_entity_ids",
            "invalid_reviewed_near_match_entity_ids":invalid,
        })));
    }
    let reviewed_set = request
        .reviewed_near_match_entity_ids
        .iter()
        .cloned()
        .collect::<HashSet<_>>();
    if reviewed_set != shown {
        return Ok(Err(json!({
            "status":"invalid_request",
            "error":"reviewed_near_match_entity_ids must match shown near matches",
            "invalid_request_code":"reviewed_near_match_set_mismatch",
            "expected_reviewed_near_match_entity_ids":target.visible_candidate_ids,
            "actual_reviewed_near_match_entity_ids":request.reviewed_near_match_entity_ids,
        })));
    }
    Ok(Ok(request.reviewed_near_match_entity_ids.iter().map(|reviewed| {
        let key = pair_key(&target.entity_id, reviewed);
        let (left, right) = key.split_once('|').expect("pair key contains separator");
        json!({"pair_key":key,"entity_id_a":left,"entity_id_b":right,"planned_target_entity_id":target.entity_id,"reviewed_id":reviewed,"prior_record":null,"intended_record":{"pair_key":key,"entity_id_a":left,"entity_id_b":right,"source_kind":"explicit_create_near_match","operation_id":operation_id,"detection_count":1},"detection_count_used":1,"source_kind":"explicit_create_near_match"})
    }).collect()))
}

fn build_retro_plan(
    root: &Path,
    target: &str,
    direct: &[VoiceprintItem],
    added_at: i64,
    planning_owner_entity_id: &str,
) -> Result<Value, IdentifyClusterError> {
    let Some(centroid) = mean_centroid(direct) else {
        return Ok(empty_retro_plan(planning_owner_entity_id));
    };
    let candidates = CandidateTracker::load_snapshot_locked(root)?;
    let Some((candidate, score)) = best_matching_candidate(&candidates, &centroid)
        .filter(|(_, score)| *score >= MERGE_THRESHOLD)
    else {
        return Ok(empty_retro_plan(planning_owner_entity_id));
    };
    let candidate = candidate.clone();
    let planned = plan_retroactive_confirm(root, &candidate, &centroid, target, added_at)?;
    let mut after = candidate.clone();
    after.status = "confirmed".to_owned();
    after.confirmed_entity = Some(target.to_owned());
    Ok(
        json!({"matched":planned.matched,"match_score":score,"candidate_id":planned.candidate_id,"candidate_before":candidate.to_json(),"candidate_after":after.to_json(),"preexisting_voiceprint_keys":[],"voiceprints_to_add":planned.items.iter().map(|item| json!({"key":{"day":item.metadata["day"],"segment_key":item.metadata["segment_key"],"source":item.metadata["source"],"sentence_id":item.metadata["sentence_id"]},"metadata":item.metadata,"embedding":item.embedding})).collect::<Vec<_>>(),"planning_owner_entity_id":planning_owner_entity_id }),
    )
}
/// Confirm the named voice itself. Its members' voiceprints are the direct ones,
/// so the retro phase adds none; `voice_mode` makes its concurrency check
/// field-level, because the live feed may add audio to the voice meanwhile.
fn build_voice_retro_plan(
    root: &Path,
    voice_id: i64,
    target: &str,
    planning_owner_entity_id: &str,
) -> Result<Value, IdentifyClusterError> {
    let Some(candidate) = CandidateTracker::load_snapshot_locked(root)?
        .into_iter()
        .find(|candidate| candidate.cand_id == voice_id)
    else {
        return Ok(empty_retro_plan(planning_owner_entity_id));
    };
    let mut after = candidate.clone();
    after.status = "confirmed".to_owned();
    after.confirmed_entity = Some(target.to_owned());
    Ok(
        json!({"matched":true,"match_score":null,"candidate_id":voice_id,"candidate_before":candidate.to_json(),"candidate_after":after.to_json(),"preexisting_voiceprint_keys":[],"voiceprints_to_add":[],"planning_owner_entity_id":planning_owner_entity_id,"voice_mode":true}),
    )
}
fn empty_retro_plan(planning_owner_entity_id: &str) -> Value {
    json!({"matched":false,"match_score":null,"candidate_id":null,"candidate_before":null,"candidate_after":null,"preexisting_voiceprint_keys":[],"voiceprints_to_add":[],"planning_owner_entity_id":planning_owner_entity_id})
}
fn mean_centroid(items: &[VoiceprintItem]) -> Option<Vec<f32>> {
    let first = items.first()?;
    let mut sum = vec![0.0; first.embedding.len()];
    for item in items {
        for (sum, value) in sum.iter_mut().zip(&item.embedding) {
            *sum += value;
        }
    }
    normalize_embedding(&sum)
}
fn direct_plan_json(plan: &DirectVoiceprintsPlan) -> Value {
    json!({"preexisting_keys":plan.preexisting_keys.iter().map(DirectVoiceprintKey::to_json).collect::<Vec<_>>(),"entries_to_add":plan.entries_to_add.iter().map(|entry| json!({"key":entry.key.to_json(),"metadata":entry.metadata,"source_member":member_json(&entry.source_member)})).collect::<Vec<_>>()})
}
fn required_string(value: &Value, field: &str) -> Result<String, ExecuteError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ExecuteError::Unexpected(format!("prepared plan missing {field}")))
}
fn entries<'a>(value: &'a Value, field: &str) -> Result<&'a Vec<Value>, ExecuteError> {
    value
        .get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| ExecuteError::Unexpected(format!("prepared plan missing {field}")))
}
fn direct_phase_plan(plan: &Value) -> Result<DirectVoiceprintsPlan, ExecuteError> {
    let target = plan["target"]["entity_id"]
        .as_str()
        .ok_or_else(|| ExecuteError::Unexpected("prepared plan missing target.entity_id".into()))?
        .to_owned();
    let direct = &plan["direct_voiceprints"];
    let pre = entries(direct, "preexisting_keys")?
        .iter()
        .filter_map(DirectVoiceprintKey::from_metadata)
        .collect();
    let mut add = Vec::new();
    for entry in entries(direct, "entries_to_add")? {
        let key = DirectVoiceprintKey::from_metadata(&entry["metadata"])
            .ok_or_else(|| ExecuteError::Unexpected("invalid direct key".into()))?;
        let source = member_from_json(&entry["source_member"])
            .ok_or_else(|| ExecuteError::Unexpected("invalid direct source member".into()))?;
        add.push(DirectVoiceprintEntry {
            key,
            metadata: entry["metadata"].clone(),
            source_member: source,
        });
    }
    Ok(DirectVoiceprintsPlan {
        target_entity_id: target,
        preexisting_keys: pre,
        entries_to_add: add,
    })
}
fn member_from_json(value: &Value) -> Option<MemberProvenance> {
    let day = value.get("day")?.as_str()?.to_owned();
    let stream = value.get("stream")?.as_str()?.to_owned();
    let segment_key = value.get("segment_key")?.as_str()?.to_owned();
    let source = value.get("source")?.as_str()?.to_owned();
    let sentence_id = value.get("sentence_id")?.as_i64()?;
    let stream_layout = saved_stream_layout(value.get("stream_layout"), &stream)?;
    Some(MemberProvenance {
        day,
        stream_layout,
        stream,
        segment_key,
        source,
        sentence_id,
    })
}
fn entity_phase_plan(plan: &Value) -> Result<EntityPhasePlan, ExecuteError> {
    Ok(EntityPhasePlan {
        target_entity_id: plan["target"]["entity_id"]
            .as_str()
            .ok_or_else(|| ExecuteError::Unexpected("missing target".into()))?
            .to_owned(),
        will_create: plan["target"]["will_create"].as_bool().unwrap_or(false),
        intended_identity: plan["entity_identity"]["intended_identity"].clone(),
        operation_id: required_string(plan, "operation_id")?,
    })
}
fn correction_plans(plan: &Value) -> Result<Vec<SegmentCorrectionPlan>, ExecuteError> {
    entries(plan, "segments")?
        .iter()
        .map(|s| {
            let stream = s["stream"]
                .as_str()
                .ok_or_else(|| ExecuteError::Unexpected("segment stream".into()))?
                .to_owned();
            let stream_layout = saved_stream_layout(s.get("stream_layout"), &stream)
                .ok_or_else(|| ExecuteError::Unexpected("invalid segment stream_layout".into()))?;
            Ok(SegmentCorrectionPlan {
                day: s["day"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("segment day".into()))?
                    .into(),
                stream_layout,
                stream,
                segment_key: s["segment_key"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("segment key".into()))?
                    .into(),
                rows_to_append: entries(&s["corrections"], "rows_to_append")?.clone(),
            })
        })
        .collect()
}
fn label_plans(plan: &Value) -> Result<Vec<SegmentLabelPlan>, ExecuteError> {
    entries(plan, "segments")?
        .iter()
        .map(|s| {
            let stream = s["stream"]
                .as_str()
                .ok_or_else(|| ExecuteError::Unexpected("segment stream".into()))?
                .to_owned();
            let stream_layout = saved_stream_layout(s.get("stream_layout"), &stream)
                .ok_or_else(|| ExecuteError::Unexpected("invalid segment stream_layout".into()))?;
            let labels = entries(s, "labels")?
                .iter()
                .map(|label| {
                    Ok(LabelPlanItem {
                        sentence_id: label["sentence_id"]
                            .as_i64()
                            .ok_or_else(|| ExecuteError::Unexpected("label sentence".into()))?,
                        intended_label: label["intended_label"].clone(),
                        prior_state: label["prior_state"].as_str().unwrap_or_default().into(),
                        prior_label: (!label["prior_label"].is_null())
                            .then(|| label["prior_label"].clone()),
                    })
                })
                .collect::<Result<Vec<_>, ExecuteError>>()?;
            Ok(SegmentLabelPlan {
                day: s["day"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("segment day".into()))?
                    .into(),
                stream_layout,
                stream,
                segment_key: s["segment_key"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("segment key".into()))?
                    .into(),
                labels,
            })
        })
        .collect()
}
fn keep_separate_entries(plan: &Value) -> Result<Vec<KeepSeparatePhaseEntry>, ExecuteError> {
    entries(plan, "keep_separate_assertions")?
        .iter()
        .map(|e| {
            Ok(KeepSeparatePhaseEntry {
                pair_key: e["pair_key"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("pair key".into()))?
                    .into(),
                entity_id_a: e["entity_id_a"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("entity a".into()))?
                    .into(),
                entity_id_b: e["entity_id_b"]
                    .as_str()
                    .ok_or_else(|| ExecuteError::Unexpected("entity b".into()))?
                    .into(),
                source_kind: e["source_kind"].as_str().unwrap_or_default().into(),
                // Older plans saved 0, which the store refuses, so those namings
                // stopped here. The person is new: this is the pair's first detection.
                detection_count_used: e["detection_count_used"]
                    .as_i64()
                    .unwrap_or_default()
                    .max(1),
            })
        })
        .collect()
}
fn retro_phase_plan(plan: &Value) -> Result<RetroTrackerPhasePlan, ExecuteError> {
    let retro = &plan["retro_confirm"];
    let target = plan["target"]["entity_id"]
        .as_str()
        .ok_or_else(|| ExecuteError::Unexpected("target".into()))?
        .to_owned();
    let items = entries(retro, "voiceprints_to_add")?
        .iter()
        .map(|v| {
            let metadata = v["metadata"].clone();
            let key = DirectVoiceprintKey::from_metadata(&metadata)
                .ok_or_else(|| ExecuteError::Unexpected("retro metadata".into()))?;
            let embedding = v["embedding"]
                .as_array()
                .ok_or_else(|| ExecuteError::Unexpected("retro embedding".into()))?
                .iter()
                .map(|x| x.as_f64().map(|x| x as f32))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| ExecuteError::Unexpected("retro embedding".into()))?;
            Ok(RetroVoiceprintEntry {
                key,
                metadata: metadata.clone(),
                item: VoiceprintItem {
                    embedding,
                    metadata,
                },
            })
        })
        .collect::<Result<Vec<_>, ExecuteError>>()?;
    Ok(RetroTrackerPhasePlan {
        matched: retro["matched"].as_bool().unwrap_or(false),
        candidate_id: retro["candidate_id"].as_i64(),
        target_entity_id: target,
        planning_owner_entity_id: retro
            .get("planning_owner_entity_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        candidate_before: (!retro["candidate_before"].is_null())
            .then(|| retro["candidate_before"].clone()),
        candidate_after: (!retro["candidate_after"].is_null())
            .then(|| retro["candidate_after"].clone()),
        voiceprints_to_add: items,
        voice_mode: retro["voice_mode"].as_bool().unwrap_or(false),
    })
}
fn sentinel_phase_plan(plan: &Value) -> Result<SentinelPhasePlan, ExecuteError> {
    let s = &plan["sentinel"];
    Ok(SentinelPhasePlan {
        cluster_key: s["cluster_key"]
            .as_str()
            .ok_or_else(|| ExecuteError::Unexpected("sentinel".into()))?
            .into(),
        prior_entry: (!s["prior_entry"].is_null()).then(|| s["prior_entry"].clone()),
        intended_entry: s["intended_entry"].clone(),
    })
}

fn map_forward_error(error: ForwardPhaseError) -> ExecuteError {
    match error {
        ForwardPhaseError::RepairRequired {
            phase,
            code,
            categories,
            partial_report,
        } => ExecuteError::Repair {
            phase,
            code,
            categories,
            partial_report,
        },
        other => ExecuteError::Unexpected(other.to_string()),
    }
}
fn forward_success_result(plan: &Value, checks: &BTreeMap<ForwardPhase, Value>) -> Value {
    let get = |phase, field| {
        checks
            .get(&phase)
            .and_then(|c| c.get(field))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    };
    json!({"status":"identified","operation_id":plan["operation_id"],"operation_state":"committed","entity_id":plan["target"]["entity_id"],"entity_name":plan["target"]["entity_name"],"entity_created":checks.get(&ForwardPhase::Entity).and_then(|c|c.get("entity_created")).and_then(Value::as_bool).unwrap_or(false),"voiceprints_saved":get(ForwardPhase::DirectVoiceprints,"saved_count"),"retro_voiceprints_saved":get(ForwardPhase::RetroTracker,"voiceprints_saved_count"),"segments_updated":get(ForwardPhase::Labels,"segment_count"),"sentences_attributed":get(ForwardPhase::Labels,"patched_count")+get(ForwardPhase::Labels,"inserted_count"),"corrections_appended":get(ForwardPhase::Corrections,"appended_count"),"keep_separate_assertions_recorded":get(ForwardPhase::KeepSeparate,"recorded_count")})
}
fn members_from_plan(plan: &Value) -> Vec<MemberProvenance> {
    plan["cluster"]["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(member_from_json)
        .collect()
}
fn stored_request_matches_raw(
    plan: &Value,
    request: &IdentifyClusterRequest,
    source: MemberSource,
) -> bool {
    plan.get("request") == Some(&raw_request(request, source))
}
fn fingerprint_conflict_result(operation_id: &str, state: &OperationState) -> Value {
    json!({"status":"conflict","operation_id":operation_id,"operation_state":terminal_name(state.terminal_status),"conflict_code":"request_fingerprint_mismatch"})
}
pub(crate) fn state_status_result(state: &OperationState) -> Value {
    if state.terminal_status == TerminalStatus::Committed {
        return state.result.clone().unwrap_or_else(|| {
            json!({"status":"identified","operation_id":state.operation_id,"operation_state":"committed"})
        });
    }
    let completed_phases = state
        .completed_phases
        .iter()
        .map(|phase| phase.as_str())
        .collect::<Vec<_>>();
    let pending_phases = state.pending_phases.clone();
    match state.terminal_status {
        TerminalStatus::RepairRequired => {
            let (phase, code, categories) = state
                .repair_required
                .as_ref()
                .and_then(|event| {
                    if let EventPayload::RepairRequired {
                        phase,
                        repair_code,
                        repair_categories,
                        ..
                    } = &event.payload
                    {
                        Some((
                            phase.as_str(),
                            repair_code.clone(),
                            repair_categories.clone(),
                        ))
                    } else {
                        None
                    }
                })
                .unwrap_or(("", String::new(), json!({})));
            json!({"status":"repair_required","operation_id":state.operation_id,"operation_state":"repair_required","phase":phase,"repair_code":code,"repair_categories":categories,"completed_phases":completed_phases,"pending_phases":pending_phases})
        }
        TerminalStatus::Undone => {
            json!({"status":"operation_already_undone","operation_id":state.operation_id,"operation_state":"undone"})
        }
        TerminalStatus::UndoRepairRequired => {
            json!({"status":"undo_repair_required","operation_id":state.operation_id,"operation_state":"undo_repair_required","undo_report":state.undo_report})
        }
        TerminalStatus::Undoing => {
            json!({"status":"undoing","operation_id":state.operation_id,"operation_state":"undoing","completed_phases":completed_phases,"pending_phases":pending_phases,"undo_report":state.undo_report})
        }
        TerminalStatus::InProgress => {
            json!({"status":"in_progress","operation_id":state.operation_id,"operation_state":"in_progress","completed_phases":completed_phases,"pending_phases":pending_phases})
        }
        TerminalStatus::Committed => unreachable!("handled above"),
    }
}

fn current_phase_names(
    ledger_path: &Path,
    operation_id: &str,
) -> Result<Vec<String>, IdentifyClusterError> {
    Ok(
        fold_operation(&load_operations(ledger_path)?, operation_id)?
            .map(|state| {
                state
                    .completed_phases
                    .iter()
                    .map(|phase| phase.as_str().to_owned())
                    .collect()
            })
            .unwrap_or_default(),
    )
}

fn pending_phase_names(completed: &[String]) -> Vec<String> {
    FORWARD_PHASE_ORDER
        .iter()
        .map(|phase| phase.as_str().to_owned())
        .filter(|phase| !completed.contains(phase))
        .collect()
}

fn recoverable_result(
    ledger_path: &Path,
    operation_id: &str,
    detail: String,
) -> Result<Value, IdentifyClusterError> {
    let state = fold_operation(&load_operations(ledger_path)?, operation_id)?;
    Ok(json!({
        "status":"recoverable",
        "operation_id":operation_id,
        "operation_state":state.as_ref().map_or("not_prepared", |state| terminal_name(state.terminal_status)),
        "request_id":state.as_ref().map(|state| state.request_id.clone()),
        "completed_phases":state.as_ref().map(|state| state.completed_phases.iter().map(|phase| phase.as_str()).collect::<Vec<_>>()).unwrap_or_default(),
        "pending_phases":state.as_ref().map(|state| state.pending_phases.clone()).unwrap_or_default(),
        "detail":detail,
    }))
}
fn terminal_name(status: TerminalStatus) -> &'static str {
    match status {
        TerminalStatus::InProgress => "in_progress",
        TerminalStatus::Committed => "committed",
        TerminalStatus::RepairRequired => "repair_required",
        TerminalStatus::Undoing => "undoing",
        TerminalStatus::Undone => "undone",
        TerminalStatus::UndoRepairRequired => "undo_repair_required",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::{Cursor, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use solstone_core_entity::read_visible_history;
    use solstone_core_npy::write_npy;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;
    use crate::candidate_tracker::ClusterInput;
    use crate::owner_centroid::{OwnerCentroidWriteInput, write_owner_centroid};
    use crate::segment_path;
    use solstone_core_journal_io::{LockOptions, SegmentLayout};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-identify-cluster-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            let owner = path.join("entities/owner");
            fs::create_dir_all(&owner).unwrap();
            fs::write(
                owner.join("entity.json"),
                json!({"id":"owner","type":"Person","is_principal":true}).to_string(),
            )
            .unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn snapshot_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn collect(root: &Path, directory: &Path, snapshot: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(directory).expect("journal directory") {
                let path = entry.expect("journal entry").path();
                if path.is_dir() {
                    collect(root, &path, snapshot);
                } else if path.is_file() {
                    snapshot.insert(
                        path.strip_prefix(root)
                            .expect("journal-relative file")
                            .to_path_buf(),
                        fs::read(path).expect("journal file"),
                    );
                }
            }
        }

        let mut snapshot = BTreeMap::new();
        collect(root, root, &mut snapshot);
        snapshot
    }

    fn snapshot_without_identify_ledger(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut snapshot = snapshot_files(root);
        snapshot.remove(Path::new("speakers/identify-operations.jsonl"));
        snapshot
    }

    fn materialize_entity_trust_lock(root: &Path) {
        let trust = hold_entity_trust_lock(root).expect("initialize entity trust lock");
        drop(trust);
    }

    fn encoder() -> EncoderIdentity {
        EncoderIdentity {
            id: "test".into(),
            sha256: "a".repeat(64),
            width: 256,
        }
    }
    fn vector() -> Vec<f32> {
        let mut value = vec![0.0; 256];
        value[0] = 1.0;
        value
    }
    fn floats(values: &[f32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }
    fn ints(values: &[i32]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }
    fn member() -> MemberProvenance {
        MemberProvenance {
            day: "20260808".into(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".into(),
            segment_key: "120000_300".into(),
            source: "audio".into(),
            sentence_id: 7,
        }
    }
    fn write_embeddings(root: &Path) {
        let member = member();
        let segment =
            segment_path(root, &member.day, &member.segment_key, &member.stream, true).unwrap();
        fs::create_dir_all(segment.join("talents")).unwrap();
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        archive.start_file("embeddings.npy", options).unwrap();
        archive
            .write_all(&write_npy("<f4", "(1, 256)", &floats(&vector())))
            .unwrap();
        archive.start_file("statement_ids.npy", options).unwrap();
        archive
            .write_all(&write_npy("<i4", "(1,)", &ints(&[7])))
            .unwrap();
        archive.start_file("encoder.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<U22",
                "()",
                &"wespeaker-resnet34-256"
                    .chars()
                    .flat_map(|c| u32::from(c).to_le_bytes())
                    .collect::<Vec<_>>(),
            ))
            .unwrap();
        fs::write(
            segment.join("audio.npz"),
            archive.finish().unwrap().into_inner(),
        )
        .unwrap();
    }
    fn write_cache(root: &Path) {
        fs::create_dir_all(root.join("awareness")).unwrap();
        fs::write(
            root.join("awareness/discovery_clusters.json"),
            json!({"clusters":{"1":[member_json(&member())]}}).to_string(),
        )
        .unwrap();
    }
    fn entity(root: &Path, id: &str, name: &str) {
        let path = root.join("entities").join(id);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("entity.json"),
            json!({"id":id,"name":name,"type":"Person"}).to_string(),
        )
        .unwrap();
    }
    fn write_owner_centroid_for_test(root: &Path, entity_id: &str, centroid: Vec<f32>) {
        write_owner_centroid(
            root,
            entity_id,
            &OwnerCentroidWriteInput {
                centroid,
                cluster_size: 1,
                timestamp: "2026-08-08T00:00:00Z".into(),
                evidence_tier: "test".into(),
            },
        )
        .unwrap();
    }
    fn invalidate_owner(root: &Path) {
        fs::write(
            root.join("entities/owner/entity.json"),
            json!({"id":"owner","type":"Project","is_principal":true}).to_string(),
        )
        .unwrap();
    }
    fn set_principal(root: &Path, entity_id: &str, is_principal: bool) {
        fs::write(
            root.join("entities").join(entity_id).join("entity.json"),
            json!({"id":entity_id,"type":"Person","is_principal":is_principal}).to_string(),
        )
        .unwrap();
    }
    fn append_phase_checkpoint(
        path: &Path,
        request: &IdentifyClusterRequest,
        operation_id: &str,
        plan: &Value,
        phase: ForwardPhase,
    ) {
        let mut checkpoint = run_phase(phase, &request.journal_root, plan, &encoder()).unwrap();
        let checkpoint = checkpoint.as_object_mut().expect("phase checkpoint object");
        checkpoint.insert("phase_status".into(), Value::String("complete".into()));
        checkpoint.insert(
            "completed_at".into(),
            Value::String(solstone_core_time::utc_rfc3339(Timestamp::now())),
        );
        append_event(
            path,
            &event(
                request,
                operation_id,
                format!("{operation_id}:checkpoint:{}", phase.as_str()),
                EventPayload::Checkpoint {
                    phase,
                    checkpoint: Value::Object(checkpoint.clone()),
                },
            ),
        )
        .unwrap();
    }
    fn request(root: &Path, request_id: &str, entity_id: &str) -> IdentifyClusterRequest {
        IdentifyClusterRequest {
            journal_root: root.to_path_buf(),
            cluster_id: 1,
            name: None,
            entity_id: Some(entity_id.into()),
            resolve_only: false,
            create_new: false,
            entity_type: "Person".into(),
            request_id: request_id.into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        }
    }

    fn unit(axis: usize) -> Vec<f32> {
        let mut value = vec![0.0; 256];
        value[axis] = 1.0;
        value
    }
    fn write_npz(segment: &Path, source: &str, rows: &[(i32, Vec<f32>)]) {
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let flat = rows
            .iter()
            .flat_map(|(_, row)| row.clone())
            .collect::<Vec<_>>();
        archive.start_file("embeddings.npy", options).unwrap();
        archive
            .write_all(&write_npy(
                "<f4",
                &format!("({}, 256)", rows.len()),
                &floats(&flat),
            ))
            .unwrap();
        archive.start_file("statement_ids.npy", options).unwrap();
        archive
            .write_all(&write_npy(
                "<i4",
                &format!("({},)", rows.len()),
                &ints(&rows.iter().map(|(id, _)| *id).collect::<Vec<_>>()),
            ))
            .unwrap();
        archive.start_file("encoder.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<U22",
                "()",
                &"wespeaker-resnet34-256"
                    .chars()
                    .flat_map(|c| u32::from(c).to_le_bytes())
                    .collect::<Vec<_>>(),
            ))
            .unwrap();
        fs::write(
            segment.join(format!("{source}.npz")),
            archive.finish().unwrap().into_inner(),
        )
        .unwrap();
    }
    fn voice_source(segment_key: &str, source: &str, ids: &[i64]) -> Value {
        json!({"day":"20260808","stream_layout":"named","stream":"mic","segment_key":segment_key,"source":source,"cluster_label":1,"sentence_ids":ids})
    }
    fn labels_of(segment: &Path) -> BTreeMap<i64, Value> {
        crate::identify_forward_phases::load_labels(segment)
            .into_iter()
            .collect()
    }

    /// Voice 5 spans two segments. In segment A it also claims a sentence
    /// already named bob, one naming a deleted entity, one a lower voice
    /// claims first, one close to the owner, and one on a second audio source.
    fn voice_journal() -> (Temp, PathBuf, PathBuf) {
        let temporary = Temp::new();
        let root = temporary.path();
        entity(root, "ryan", "Ryan");
        entity(root, "bob", "Bob");
        write_owner_centroid_for_test(root, "owner", unit(0));
        let a = segment_path(root, "20260808", "100000_300", "mic", true).unwrap();
        let b = segment_path(root, "20260808", "100500_300", "mic", true).unwrap();
        for segment in [&a, &b] {
            fs::create_dir_all(segment.join("talents")).unwrap();
        }
        write_npz(
            &a,
            "audio",
            &[
                (1, unit(1)),
                (2, unit(1)),
                (3, unit(1)),
                (4, unit(1)),
                (5, unit(0)),
            ],
        );
        write_npz(&a, "sys_audio", &[(1, unit(1))]);
        write_npz(&b, "audio", &[(1, unit(1)), (2, unit(1))]);
        fs::write(
            a.join("talents/speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":2,"speaker":"bob","confidence":"high","method":"acoustic"},
                {"sentence_id":3,"speaker":"gone","confidence":"high","method":"acoustic"}
            ]})
            .to_string(),
        )
        .unwrap();
        fs::create_dir_all(root.join("awareness")).unwrap();
        fs::write(
            root.join("awareness/speaker_candidates.json"),
            json!({"next_id":9,"candidates":[
                {"cand_id":2,"centroid":unit(2),"n_segments":1,"n_intervals":1,"total_duration_s":1.0,
                 "source_segments":[voice_source("100000_300","audio",&[4])],"confirmed_entity":null,"status":"pending","merge_events":[]},
                {"cand_id":5,"centroid":unit(1),"n_segments":2,"n_intervals":8,"total_duration_s":8.0,
                 "source_segments":[voice_source("100000_300","audio",&[1,2,3,4,5]),voice_source("100000_300","sys_audio",&[1]),voice_source("100500_300","audio",&[1,2])],
                 "confirmed_entity":null,"status":"pending","merge_events":[]}
            ],"consolidation_summary":{"merge_count_total":0,"last_merge":null}})
            .to_string(),
        )
        .unwrap();
        (temporary, a, b)
    }

    /// Adds a third recording to voice 5 whose voice matches the voice's
    /// centroid at .6, under the naming floor.
    fn add_far_recording(root: &Path) -> PathBuf {
        let c = segment_path(root, "20260808", "101000_300", "mic", true).unwrap();
        fs::create_dir_all(c.join("talents")).unwrap();
        let mut far = vec![0.0; 256];
        far[1] = 0.6;
        far[3] = 0.8;
        write_npz(&c, "audio", &[(1, far.clone()), (2, far)]);
        let path = root.join("awareness/speaker_candidates.json");
        let mut pool: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let voice = pool["candidates"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["cand_id"] == json!(5))
            .unwrap();
        voice["source_segments"]
            .as_array_mut()
            .unwrap()
            .push(voice_source("101000_300", "audio", &[1, 2]));
        fs::write(&path, pool.to_string()).unwrap();
        c
    }

    /// Adds a recording to voice 5 whose voice data came from the retired
    /// speaker model: its file has no encoder member. Its vectors sit on the
    /// voice's centre, so only the model check can keep it out.
    fn add_retired_recording(root: &Path) -> PathBuf {
        let c = segment_path(root, "20260808", "102000_300", "mic", true).unwrap();
        fs::create_dir_all(c.join("talents")).unwrap();
        write_npz(&c, "audio", &[(1, unit(1)), (2, unit(1))]);
        let path = c.join("audio.npz");
        let current = fs::read(&path).unwrap();
        let mut reader = zip::ZipArchive::new(Cursor::new(current)).unwrap();
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for index in 0..reader.len() {
            let mut member = reader.by_index(index).unwrap();
            let name = member.name().unwrap().into_owned();
            if name == "encoder.npy" {
                continue;
            }
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut member, &mut bytes).unwrap();
            writer.start_file(name, options).unwrap();
            writer.write_all(&bytes).unwrap();
        }
        fs::write(&path, writer.finish().unwrap().into_inner()).unwrap();
        let pool_path = root.join("awareness/speaker_candidates.json");
        let mut pool: Value = serde_json::from_slice(&fs::read(&pool_path).unwrap()).unwrap();
        let voice = pool["candidates"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["cand_id"] == json!(5))
            .unwrap();
        voice["source_segments"]
            .as_array_mut()
            .unwrap()
            .push(voice_source("102000_300", "audio", &[1, 2]));
        fs::write(&pool_path, pool.to_string()).unwrap();
        c
    }

    #[test]
    fn naming_a_voice_leaves_other_retired_model_recordings_unnamed() {
        let (temporary, a, b) = voice_journal();
        let root = temporary.path();
        let c = add_retired_recording(root);
        let result =
            identify_voice(&request(root, "retired-1", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert!(
            labels_of(&c).is_empty(),
            "an old-model recording the owner did not tap keeps no name"
        );
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
        assert_eq!(labels_of(&b)[&1]["speaker"], "ryan");
        let saved = crate::direct_voiceprints::entity_voiceprint_metadata(root, "ryan");
        assert!(
            saved.keys().all(|key| key.segment_key != "102000_300"),
            "no voiceprint from an old-model recording the owner did not tap"
        );
    }

    #[test]
    fn naming_a_voice_from_a_retired_model_line_still_names_that_recording() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        let c = add_retired_recording(root);
        let tapped = crate::voice_members::VoiceAnchor {
            day: "20260808".into(),
            stream: "mic".into(),
            segment_key: "102000_300".into(),
            source: "audio".into(),
            sentence_id: 1,
        };
        let result = identify_voice(
            &request(root, "retired-2", "ryan"),
            5,
            Some(&tapped),
            &encoder(),
        )
        .unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(labels_of(&c)[&1]["speaker"], "ryan");
    }

    #[test]
    fn naming_a_voice_skips_a_recording_below_the_similarity_floor() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        let c = add_far_recording(root);
        let result =
            identify_voice(&request(root, "floor-1", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert!(
            labels_of(&c).is_empty(),
            "a recording that does not sound like the voice keeps no name"
        );
        let members = result_members(root, &result);
        assert!(
            members
                .iter()
                .all(|(segment, _, _)| segment != "101000_300"),
            "{members:?}"
        );
        let saved = crate::direct_voiceprints::entity_voiceprint_metadata(root, "ryan");
        assert!(
            saved.keys().all(|key| key.segment_key != "101000_300"),
            "no voiceprint from a recording under the floor"
        );
    }

    #[test]
    fn naming_a_voice_from_a_recording_below_the_floor_still_names_that_recording() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        let c = add_far_recording(root);
        let tapped = crate::voice_members::VoiceAnchor {
            day: "20260808".into(),
            stream: "mic".into(),
            segment_key: "101000_300".into(),
            source: "audio".into(),
            sentence_id: 1,
        };
        let result = identify_voice(
            &request(root, "floor-2", "ryan"),
            5,
            Some(&tapped),
            &encoder(),
        )
        .unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        let c_labels = labels_of(&c);
        assert_eq!(c_labels[&1]["speaker"], "ryan");
        assert_eq!(c_labels[&2]["speaker"], "ryan");
    }

    /// Marks one recording's speech as more than the voiceprint writers allow
    /// to overlap.
    fn overlapping(segment: &Path, source: &str) {
        fs::write(
            segment.join(format!("{source}.jsonl")),
            format!("{}\n", json!({"overlap_fraction": 0.4})),
        )
        .unwrap();
    }

    fn voiceprint_segments(root: &Path, entity_id: &str) -> BTreeSet<String> {
        crate::direct_voiceprints::entity_voiceprint_metadata(root, entity_id)
            .keys()
            .map(|key| key.segment_key.clone())
            .collect()
    }

    #[test]
    fn naming_a_discovered_voice_takes_no_voiceprint_from_an_overlapping_recording() {
        let temporary = Temp::new();
        let root = temporary.path();
        entity(root, "ryan", "Ryan");
        write_embeddings(root);
        let crowded = segment_path(root, "20260808", "120500_300", "mic", true).unwrap();
        fs::create_dir_all(crowded.join("talents")).unwrap();
        write_npz(&crowded, "audio", &[(3, vector())]);
        overlapping(&crowded, "audio");
        let crowded_member = MemberProvenance {
            segment_key: "120500_300".into(),
            sentence_id: 3,
            ..member()
        };
        fs::create_dir_all(root.join("awareness")).unwrap();
        fs::write(
            root.join("awareness/discovery_clusters.json"),
            json!({"clusters":{"1":[member_json(&member()), member_json(&crowded_member)]}})
                .to_string(),
        )
        .unwrap();

        let result =
            identify_cluster(&request(root, "overlap-discovery", "ryan"), &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["voiceprints_saved"], 1, "{result}");
        assert_eq!(
            voiceprint_segments(root, "ryan"),
            BTreeSet::from(["120000_300".to_owned()]),
            "no voiceprint from the overlapping recording"
        );
        // The name is written on both recordings either way.
        assert_eq!(labels_of(&crowded)[&3]["speaker"], "ryan");
        let clear = segment_path(root, "20260808", "120000_300", "mic", true).unwrap();
        assert_eq!(labels_of(&clear)[&7]["speaker"], "ryan");
    }

    #[test]
    fn a_reviewed_voice_is_named_only_while_its_number_holds_its_lines() {
        let (temporary, a, _b) = voice_journal();
        let root = temporary.path();
        let c = add_retired_recording(root);
        let line = |segment_key: &str| {
            member_json(&MemberProvenance {
                segment_key: segment_key.into(),
                sentence_id: 1,
                ..member()
            })
        };
        let found = |lines: &[Value]| {
            fs::write(
                root.join("awareness/discovery_clusters.json"),
                json!({"clusters":{"1":lines}}).to_string(),
            )
            .unwrap();
        };
        let key = |segment: &Path| segment.file_name().unwrap().to_str().unwrap().to_owned();
        // One of its lines is of the retired model, and is told apart but not named.
        let shown = [line(&key(&a)), line(&key(&c))];
        let reviewed = crate::discovery_cache::lines_digest(&shown).unwrap();

        materialize_entity_trust_lock(root);
        found(&shown[1..]);
        let before = snapshot_files(root);
        let request = request(root, "reviewed", "ryan");
        let result = identify_reviewed_cluster(&request, Some(&reviewed), &encoder()).unwrap();
        assert_eq!(result["status"], "voice_changed", "{result}");
        assert_eq!(snapshot_files(root), before);

        found(&shown);
        let result = identify_reviewed_cluster(&request, Some(&reviewed), &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
        assert!(labels_of(&c).is_empty());
    }

    #[test]
    fn naming_a_voice_everywhere_takes_no_voiceprint_from_an_overlapping_recording() {
        let (temporary, a, b) = voice_journal();
        let root = temporary.path();
        overlapping(&b, "audio");
        let result =
            identify_voice(&request(root, "overlap-voice", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(
            voiceprint_segments(root, "ryan"),
            BTreeSet::from(["100000_300".to_owned()]),
            "no voiceprint from the overlapping recording"
        );
        let b_labels = labels_of(&b);
        assert_eq!(b_labels[&1]["speaker"], "ryan");
        assert_eq!(b_labels[&2]["speaker"], "ryan");
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
    }

    #[test]
    fn naming_a_voice_from_an_overlapping_recording_keeps_that_recordings_voiceprints() {
        let (temporary, _a, b) = voice_journal();
        let root = temporary.path();
        overlapping(&b, "audio");
        let tapped = crate::voice_members::VoiceAnchor {
            day: "20260808".into(),
            stream: "mic".into(),
            segment_key: "100500_300".into(),
            source: "audio".into(),
            sentence_id: 1,
        };
        let result = identify_voice(
            &request(root, "overlap-tapped", "ryan"),
            5,
            Some(&tapped),
            &encoder(),
        )
        .unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(
            voiceprint_segments(root, "ryan"),
            BTreeSet::from(["100000_300".to_owned(), "100500_300".to_owned()]),
            "the recording the owner picked is still written"
        );
    }

    #[test]
    fn naming_a_voice_names_its_speaker_in_the_activities_already_derived() {
        let (temporary, a, _b) = voice_journal();
        let root = temporary.path();
        // Sentences 1 and 3 of segment A are diarization speaker 7, whom the
        // participation talent saw only as "Speaker 7".
        let mut transcript = json!({"raw":"fixture"}).to_string() + "\n";
        for (sentence_id, speaker) in [(1, 7), (2, 8), (3, 7), (4, 9), (5, 9)] {
            transcript += &(json!({"start":"00:00:01","speaker":speaker,"sentence_id":sentence_id,"text":"words"}).to_string() + "\n");
        }
        fs::write(a.join("audio.jsonl"), transcript).unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root.join("facets/work/activities")).unwrap();
        fs::write(
            root.join("facets/work/activities/20260808.jsonl"),
            json!({"id":"a1","activity":"meeting","stream":"mic","segments":["100000_300"],
                "participation":[{"name":"Speaker 7","role":"attendee","source":"voice","entity_id":null}]})
            .to_string()
                + "\n",
        )
        .unwrap();

        let result = identify_voice(
            &request(root, "voice-activity", "ryan"),
            5,
            None,
            &encoder(),
        )
        .unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        let record = solstone_core_facets::get_activity_record(root, "work", "20260808", "a1")
            .unwrap()
            .unwrap();
        assert_eq!(record["participation"][0]["name"], "Ryan");
        assert_eq!(record["participation"][0]["entity_id"], "ryan");
    }

    #[test]
    fn naming_a_voice_writes_the_person_on_exactly_its_unnamed_sentences() {
        let (temporary, a, b) = voice_journal();
        let root = temporary.path();
        let result =
            identify_voice(&request(root, "voice-1", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");

        let a_labels = labels_of(&a);
        assert_eq!(a_labels[&1]["speaker"], "ryan");
        assert_eq!(a_labels[&1]["method"], "user_identified");
        assert_eq!(a_labels[&1]["confidence"], "high");
        assert_eq!(
            a_labels[&2]["speaker"], "bob",
            "an existing name is never replaced"
        );
        assert_eq!(a_labels[&2]["method"], "acoustic");
        assert_eq!(
            a_labels[&3]["speaker"], "ryan",
            "a label naming a deleted entity is replaced"
        );
        assert!(
            !a_labels.contains_key(&4),
            "a sentence a lower voice claims is not this voice's"
        );
        assert!(
            !a_labels.contains_key(&5),
            "an owner-close sentence is not named"
        );
        let b_labels = labels_of(&b);
        assert_eq!(b_labels[&1]["speaker"], "ryan");
        assert_eq!(b_labels[&2]["speaker"], "ryan");
        let members = result_members(root, &result);
        assert_eq!(
            members,
            vec![
                ("100000_300".to_owned(), "audio".to_owned(), 1),
                ("100000_300".to_owned(), "audio".to_owned(), 3),
                ("100500_300".to_owned(), "audio".to_owned(), 1),
                ("100500_300".to_owned(), "audio".to_owned(), 2),
            ],
            "the second audio source is not named"
        );

        let saved = crate::direct_voiceprints::entity_voiceprint_metadata(root, "ryan");
        let saved_keys = saved
            .keys()
            .map(|key| (key.segment_key.clone(), key.source.clone(), key.sentence_id))
            .collect::<Vec<_>>();
        assert_eq!(
            saved_keys, members,
            "voiceprints only for the named sentences"
        );

        let pool: Value = serde_json::from_slice(
            &fs::read(root.join("awareness/speaker_candidates.json")).unwrap(),
        )
        .unwrap();
        let voice = pool["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["cand_id"] == json!(5))
            .unwrap();
        assert_eq!(voice["status"], "confirmed");
        assert_eq!(voice["confirmed_entity"], "ryan");
        assert!(
            !root
                .join("awareness/discovery_clusters.resolved.json")
                .exists(),
            "a voice marks no discovery cluster resolved"
        );

        // A retry returns the committed result; a fresh request finds nothing left to name.
        let retry = identify_voice(&request(root, "voice-1", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(retry["operation_id"], result["operation_id"]);
        let before = data_files(root);
        let again = identify_voice(&request(root, "voice-2", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(again["status"], "nothing_to_name", "{again}");
        assert_eq!(data_files(root), before, "nothing to name writes nothing");
    }

    fn result_members(root: &Path, result: &Value) -> Vec<(String, String, i64)> {
        let operation_id = result["operation_id"].as_str().unwrap();
        let rows = load_operations(&identify_ledger_path(root)).unwrap();
        let state = fold_operation(&rows, operation_id).unwrap().unwrap();
        members_from_plan(&state.prepared_plan)
            .into_iter()
            .map(|member| (member.segment_key, member.source, member.sentence_id))
            .collect()
    }

    fn data_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        snapshot_files(root)
            .into_iter()
            .filter(|(path, _)| path.extension().is_none_or(|extension| extension != "lock"))
            .collect()
    }

    #[test]
    fn naming_a_voice_refuses_without_writing() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        materialize_entity_trust_lock(root);
        let before = data_files(root);
        let principal = identify_voice(&request(root, "r1", "owner"), 5, None, &encoder()).unwrap();
        assert_eq!(principal["status"], "principal_target", "{principal}");
        let missing = identify_voice(&request(root, "r2", "ryan"), 99, None, &encoder()).unwrap();
        assert_eq!(missing["status"], "voice_not_found");
        let mut create = request(root, "r3", "ryan");
        create.create_new = true;
        assert_eq!(
            identify_voice(&create, 5, None, &encoder()).unwrap()["status"],
            "invalid_request"
        );
        assert_eq!(data_files(root), before);

        // A voice the pool confirmed as the owner is the owner's own voice.
        let path = root.join("awareness/speaker_candidates.json");
        let mut pool: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        pool["candidates"][1]["status"] = json!("confirmed");
        pool["candidates"][1]["confirmed_entity"] = json!("owner");
        fs::write(&path, pool.to_string()).unwrap();
        let before = data_files(root);
        let owner_voice =
            identify_voice(&request(root, "r4", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(owner_voice["status"], "principal_voice");
        assert_eq!(data_files(root), before);
    }

    #[test]
    fn a_voice_the_live_feed_grows_mid_operation_still_commits() {
        let (temporary, _a, b) = voice_journal();
        let root = temporary.path();
        let request = request(root, "grow", "ryan");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify_from(&request, MemberSource::Voice(5, None), &operation_id)
            .unwrap()
            .unwrap();
        append_prepared(
            &identify_ledger_path(root),
            &request,
            &operation_id,
            &planned,
        )
        .unwrap();
        let mut tracker = CandidateTracker::new(root);
        tracker
            .add_transcribed_clusters_with_lock_options(
                &[ClusterInput {
                    source_segment: voice_source("101000_300", "audio", &[1]),
                    embeddings: vec![unit(1)],
                    durations_s: vec![1.0],
                }],
                LockOptions::default(),
                LockOptions::default(),
                &|| Ok(()),
            )
            .unwrap();
        let result = identify_voice(&request, 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(labels_of(&b)[&1]["speaker"], "ryan");
        let voice = pool_voice(root, 5);
        assert_eq!(voice["confirmed_entity"], "ryan");
        assert!(
            voice["source_segments"]
                .as_array()
                .unwrap()
                .iter()
                .any(|source| source["segment_key"] == "101000_300"),
            "audio fed mid-operation stays with the voice"
        );
    }

    fn pool_voice(root: &Path, id: i64) -> Value {
        let pool: Value = serde_json::from_slice(
            &fs::read(root.join("awareness/speaker_candidates.json")).unwrap(),
        )
        .unwrap();
        pool["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["cand_id"] == json!(id))
            .cloned()
            .unwrap()
    }
    fn set_voice(root: &Path, id: i64, status: &str, confirmed: Option<&str>) {
        let path = root.join("awareness/speaker_candidates.json");
        let mut pool: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for row in pool["candidates"].as_array_mut().unwrap() {
            if row["cand_id"] == json!(id) {
                row["status"] = json!(status);
                row["confirmed_entity"] = json!(confirmed);
            }
        }
        fs::write(&path, pool.to_string()).unwrap();
    }

    #[test]
    fn a_stale_page_or_a_missing_owner_voice_names_nothing() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        let lower_voice_sentence = crate::voice_members::VoiceAnchor {
            day: "20260808".into(),
            stream: "mic".into(),
            segment_key: "100000_300".into(),
            source: "audio".into(),
            sentence_id: 4,
        };
        let before = data_files(root);
        let stale = identify_voice(
            &request(root, "stale", "ryan"),
            5,
            Some(&lower_voice_sentence),
            &encoder(),
        )
        .unwrap();
        assert_eq!(stale["status"], "voice_changed", "{stale}");
        assert_eq!(data_files(root), before);

        fs::remove_file(root.join("entities/owner/owner_centroid.npz")).unwrap();
        let before = data_files(root);
        let no_owner =
            identify_voice(&request(root, "no-owner", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(no_owner["status"], "owner_voice_unavailable", "{no_owner}");
        assert_eq!(data_files(root), before);
    }

    #[test]
    fn choosing_another_person_for_a_confirmed_voice_repoints_it() {
        let (temporary, a, _b) = voice_journal();
        let root = temporary.path();
        set_voice(root, 5, "confirmed", Some("bob"));
        let result =
            identify_voice(&request(root, "repoint", "ryan"), 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
        assert_eq!(pool_voice(root, 5)["confirmed_entity"], "ryan");
    }

    #[test]
    fn a_voice_rejected_mid_operation_keeps_the_names_and_stays_rejected() {
        let (temporary, a, _b) = voice_journal();
        let root = temporary.path();
        let request = request(root, "rejected", "ryan");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify_from(&request, MemberSource::Voice(5, None), &operation_id)
            .unwrap()
            .unwrap();
        append_prepared(
            &identify_ledger_path(root),
            &request,
            &operation_id,
            &planned,
        )
        .unwrap();
        set_voice(root, 5, "rejected", None);
        let result = identify_voice(&request, 5, None, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
        assert_eq!(
            pool_voice(root, 5)["status"],
            "rejected",
            "a rejected voice is never confirmed"
        );

        let undo =
            crate::identify_undo::undo_identify_operation(root, &operation_id, &encoder()).unwrap();
        assert_eq!(undo["status"], "one_way", "naming a voice is one-way");
        assert_eq!(labels_of(&a)[&1]["speaker"], "ryan");
    }

    #[test]
    fn a_corrupt_pool_is_an_error_not_an_empty_voice() {
        let (temporary, _a, _b) = voice_journal();
        let root = temporary.path();
        fs::write(root.join("awareness/speaker_candidates.json"), b"{not json").unwrap();
        assert!(identify_voice(&request(root, "corrupt", "ryan"), 5, None, &encoder()).is_err());
    }

    #[test]
    fn a_discovery_request_keeps_its_stored_shape() {
        let temporary = Temp::new();
        let request = request(temporary.path(), "shape", "ryan");
        let raw = raw_request(&request, MemberSource::Discovery(None));
        assert_eq!(raw["cluster_id"], 1);
        assert!(raw.get("voice_id").is_none());
        let reviewed = raw_request(&request, MemberSource::Discovery(Some("lines")));
        assert_eq!(reviewed, raw);
        let voice = raw_request(&request, MemberSource::Voice(5, None));
        assert_eq!(voice["cluster_id"], Value::Null);
        assert_eq!(voice["voice_id"], 5);
    }

    #[test]
    fn identify_retro_plan_ignores_rejected_candidates() {
        let temporary = Temp::new();
        fs::create_dir_all(temporary.path().join("awareness")).unwrap();
        let rejected = crate::candidate_tracker::CandidateProfile {
            cand_id: 1,
            centroid: vector(),
            n_segments: 1,
            n_intervals: 1,
            total_duration_s: 1.0,
            source_segments: vec![],
            confirmed_entity: None,
            status: "rejected".to_owned(),
            merge_events: vec![],
        };
        fs::write(
            temporary.path().join("awareness/speaker_candidates.json"),
            json!({"next_id":2,"candidates":[rejected.to_json()]}).to_string(),
        )
        .unwrap();
        let direct = vec![VoiceprintItem {
            embedding: vector(),
            metadata: json!({}),
        }];
        assert_eq!(
            build_retro_plan(temporary.path(), "target", &direct, 1, "owner").unwrap()["matched"],
            false
        );

        let mut pending = rejected;
        pending.status = "pending".to_owned();
        fs::write(
            temporary.path().join("awareness/speaker_candidates.json"),
            json!({"next_id":2,"candidates":[pending.to_json()]}).to_string(),
        )
        .unwrap();
        let plan = build_retro_plan(temporary.path(), "target", &direct, 1, "owner").unwrap();
        assert_eq!(plan["matched"], true);
        assert_eq!(plan["candidate_id"], 1);
    }

    #[test]
    fn invalid_owner_identity_refuses_planning_without_an_operation_or_mutation() {
        let temporary = Temp::new();
        invalidate_owner(temporary.path());
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_files(temporary.path());
        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Target".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-invalid-planning-owner".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "recoverable");
        assert_eq!(result["error"], OWNER_IDENTITY_INVALID_REASON);
        assert!(!identify_ledger_path(temporary.path()).exists());
        assert!(!temporary.path().join("entities/target").exists());
        assert_eq!(snapshot_files(temporary.path()), before);
    }

    #[test]
    fn direct_identity_repair_has_an_object_report_and_no_direct_checkpoint() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(temporary.path(), "request-direct-owner-repair", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        invalidate_owner(temporary.path());
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_without_identify_ledger(temporary.path());
        let ledger_before = fs::read(&path).unwrap();

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "repair_required");
        assert_eq!(result["phase"], ForwardPhase::DirectVoiceprints.as_str());
        assert_eq!(result["repair_code"], OWNER_IDENTITY_INVALID_REASON);

        let state = fold_operation(&load_operations(&path).unwrap(), &operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(state.terminal_status, TerminalStatus::RepairRequired);
        assert_eq!(state.completed_phases, FORWARD_PHASE_ORDER[..2]);
        assert!(
            !state
                .phase_checkpoints
                .contains_key(&ForwardPhase::DirectVoiceprints)
        );
        let EventPayload::RepairRequired { partial_report, .. } = &state
            .repair_required
            .as_ref()
            .expect("outstanding repair")
            .payload
        else {
            panic!("repair projection contains repair payload");
        };
        assert_eq!(
            partial_report,
            &json!({"pending_phases": [
                "direct_voiceprints", "corrections", "labels", "retro_tracker", "sentinel"
            ]})
        );
        assert!(
            !temporary
                .path()
                .join("entities/target/voiceprints.npz")
                .exists()
        );
        assert!(
            !temporary
                .path()
                .join("awareness/discovery_clusters.resolved.json")
                .exists()
        );
        assert_eq!(snapshot_without_identify_ledger(temporary.path()), before);
        let repair_ledger = fs::read(&path).unwrap();
        assert!(repair_ledger.starts_with(&ledger_before));
        let retry = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(retry["status"], "repair_required");
        assert_eq!(fs::read(&path).unwrap(), repair_ledger);
    }

    #[test]
    fn a_resumed_identify_names_nothing_once_its_target_is_no_longer_a_person() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(temporary.path(), "request-retyped-target", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        for phase in FORWARD_PHASE_ORDER[..2].iter().copied() {
            append_phase_checkpoint(
                &path,
                &request,
                &operation_id,
                &planned.prepared_plan,
                phase,
            );
        }
        fs::write(
            temporary.path().join("entities/target/entity.json"),
            json!({"id":"target","name":"Target","type":"Tool"}).to_string(),
        )
        .unwrap();
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_without_identify_ledger(temporary.path());

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "repair_required", "{result}");
        assert_eq!(result["repair_code"], "target_not_person");
        assert_eq!(snapshot_without_identify_ledger(temporary.path()), before);
        assert!(
            !temporary
                .path()
                .join("entities/target/voiceprints.npz")
                .exists()
        );
    }

    #[test]
    fn identifying_as_an_entity_that_is_not_a_person_writes_nothing() {
        let temporary = Temp::new();
        let path = temporary.path().join("entities/terminal");
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("entity.json"),
            json!({"id":"terminal","name":"Terminal","type":"Tool"}).to_string(),
        )
        .unwrap();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_files(temporary.path());

        let result = identify_cluster(
            &request(temporary.path(), "request-tool", "terminal"),
            &encoder(),
        )
        .unwrap();
        assert_ne!(result["status"], "identified", "{result}");
        assert_eq!(snapshot_files(temporary.path()), before);
    }

    #[test]
    fn retro_identity_repair_keeps_prior_checkpoints_and_does_not_write_tracker_or_sentinel() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let mut owner = vec![0.0; 256];
        owner[1] = 1.0;
        write_owner_centroid_for_test(temporary.path(), "owner", owner);
        let mut tracker = CandidateTracker::new(temporary.path());
        tracker
            .add_transcribed_clusters_with_lock_options(&[ClusterInput {
                source_segment: json!({"day":"20260808","stream":"mic","segment_key":"120000_300","source":"audio","cluster_label":1}),
                embeddings: vec![vector()],
                durations_s: vec![1.0],
            }], LockOptions::default(), LockOptions::default(), &|| Ok(()))
            .unwrap();

        let request = request(temporary.path(), "request-retro-owner-repair", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        assert_eq!(planned.prepared_plan["retro_confirm"]["matched"], true);
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        for phase in FORWARD_PHASE_ORDER[..5].iter().copied() {
            append_phase_checkpoint(
                &path,
                &request,
                &operation_id,
                &planned.prepared_plan,
                phase,
            );
        }
        let candidates_before =
            fs::read(temporary.path().join("awareness/speaker_candidates.json")).unwrap();
        invalidate_owner(temporary.path());
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_without_identify_ledger(temporary.path());
        let ledger_before = fs::read(&path).unwrap();

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "repair_required");
        assert_eq!(result["phase"], ForwardPhase::RetroTracker.as_str());
        assert_eq!(result["repair_code"], OWNER_IDENTITY_INVALID_REASON);
        let state = fold_operation(&load_operations(&path).unwrap(), &operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(state.completed_phases, FORWARD_PHASE_ORDER[..5]);
        assert!(
            !state
                .phase_checkpoints
                .contains_key(&ForwardPhase::RetroTracker)
        );
        assert_eq!(
            fs::read(temporary.path().join("awareness/speaker_candidates.json")).unwrap(),
            candidates_before
        );
        assert!(
            !temporary
                .path()
                .join("awareness/discovery_clusters.resolved.json")
                .exists()
        );
        assert_eq!(snapshot_without_identify_ledger(temporary.path()), before);
        assert!(fs::read(&path).unwrap().starts_with(&ledger_before));
    }

    #[test]
    fn undoing_a_name_removes_the_samples_it_took_from_other_recordings() {
        let temporary = Temp::new();
        let root = temporary.path();
        entity(root, "target", "Target");
        write_cache(root);
        write_embeddings(root);
        let mut owner = vec![0.0; 256];
        owner[1] = 1.0;
        write_owner_centroid_for_test(root, "owner", owner);
        let named = member();
        let recording = |key: &str, create: bool| {
            segment_path(root, &named.day, key, &named.stream, create).unwrap()
        };
        let other = recording("130000_300", true);
        fs::create_dir_all(&other).unwrap();
        fs::copy(
            recording(&named.segment_key, false).join("audio.npz"),
            other.join("audio.npz"),
        )
        .unwrap();
        CandidateTracker::new(root)
            .add_transcribed_clusters_with_lock_options(&[ClusterInput {
                source_segment: json!({"day":named.day,"stream":named.stream,"segment_key":"130000_300","source":"audio","cluster_label":1,"sentence_ids":[7]}),
                embeddings: vec![vector()],
                durations_s: vec![1.0],
            }], LockOptions::default(), LockOptions::default(), &|| Ok(()))
            .unwrap();

        let result = identify_cluster(&request(root, "undo-pool", "target"), &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["retro_voiceprints_saved"], 1, "{result}");
        let saved = solstone_core_entity::load_entity_voiceprints_file(root, "target").unwrap();
        assert_eq!(saved.rows, 2);

        let operation_id = result["operation_id"].as_str().unwrap();
        let undo =
            crate::identify_undo::undo_identify_operation(root, operation_id, &encoder()).unwrap();
        assert_eq!(undo["status"], "undone", "{undo}");
        assert_eq!(
            undo["undo_report"]["voiceprints"]["removed_count"], 2,
            "{undo}"
        );
        assert!(solstone_core_entity::load_entity_voiceprints_file(root, "target").is_none());
    }

    #[test]
    fn resumed_identity_repair_refuses_a_validly_reconfigured_plan_owner_without_mutation() {
        let temporary = Temp::new();
        entity(temporary.path(), "owner_b", "Owner B");
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let mut owner_a = vec![0.0; 256];
        owner_a[1] = 1.0;
        write_owner_centroid_for_test(temporary.path(), "owner", owner_a);
        set_principal(temporary.path(), "owner", false);
        set_principal(temporary.path(), "owner_b", true);
        write_owner_centroid_for_test(temporary.path(), "owner_b", vector());
        set_principal(temporary.path(), "owner_b", false);
        set_principal(temporary.path(), "owner", true);
        let mut tracker = CandidateTracker::new(temporary.path());
        tracker
            .add_transcribed_clusters_with_lock_options(&[ClusterInput {
                source_segment: json!({"day":"20260808","stream":"mic","segment_key":"120000_300","source":"audio","cluster_label":1}),
                embeddings: vec![vector()],
                durations_s: vec![1.0],
            }], LockOptions::default(), LockOptions::default(), &|| Ok(()))
            .unwrap();

        let request = request(temporary.path(), "request-retro-owner-changed", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        assert_eq!(planned.prepared_plan["retro_confirm"]["matched"], true);
        assert_eq!(
            planned.prepared_plan["retro_confirm"]["planning_owner_entity_id"],
            "owner"
        );
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        for phase in FORWARD_PHASE_ORDER[..5].iter().copied() {
            append_phase_checkpoint(
                &path,
                &request,
                &operation_id,
                &planned.prepared_plan,
                phase,
            );
        }

        invalidate_owner(temporary.path());
        let first_refusal = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(first_refusal["repair_code"], OWNER_IDENTITY_INVALID_REASON);

        set_principal(temporary.path(), "owner", false);
        set_principal(temporary.path(), "owner_b", true);
        materialize_entity_trust_lock(temporary.path());
        let candidates_before =
            fs::read(temporary.path().join("awareness/speaker_candidates.json")).unwrap();
        let voiceprints_before =
            fs::read(temporary.path().join("entities/target/voiceprints.npz")).unwrap();
        let before = snapshot_without_identify_ledger(temporary.path());
        let ledger_before = fs::read(&path).unwrap();

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "repair_required");
        assert_eq!(result["phase"], ForwardPhase::RetroTracker.as_str());
        assert_eq!(result["repair_code"], "speaker_identify_plan_owner_changed");
        let state = fold_operation(&load_operations(&path).unwrap(), &operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(state.completed_phases, FORWARD_PHASE_ORDER[..5]);
        assert!(
            !state
                .phase_checkpoints
                .contains_key(&ForwardPhase::RetroTracker)
        );
        let EventPayload::RepairRequired { repair_code, .. } = &state
            .repair_required
            .as_ref()
            .expect("outstanding plan-owner repair")
            .payload
        else {
            panic!("repair projection contains repair payload");
        };
        assert_eq!(repair_code, "speaker_identify_plan_owner_changed");
        assert_eq!(
            fs::read(temporary.path().join("awareness/speaker_candidates.json")).unwrap(),
            candidates_before
        );
        assert_eq!(
            fs::read(temporary.path().join("entities/target/voiceprints.npz")).unwrap(),
            voiceprints_before
        );
        assert!(
            !temporary
                .path()
                .join("awareness/discovery_clusters.resolved.json")
                .exists()
        );
        assert_eq!(snapshot_without_identify_ledger(temporary.path()), before);
        let ledger_after = fs::read(&path).unwrap();
        assert!(ledger_after.starts_with(&ledger_before));
        let rows = load_operations(&path).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|row| matches!(row.event.payload, EventPayload::RepairResumed { .. }))
                .count(),
            1
        );
        assert!(rows.iter().any(|row| {
            row.event.event_id == format!("{operation_id}:repair_required:retro_tracker:retry:1")
        }));
    }

    #[test]
    fn unbound_legacy_retro_plan_stops_loudly_without_a_resume_event() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(temporary.path(), "request-unbound-retro-plan", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let mut planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        planned.prepared_plan["retro_confirm"]
            .as_object_mut()
            .unwrap()
            .remove("planning_owner_entity_id");
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        for phase in FORWARD_PHASE_ORDER[..5].iter().copied() {
            append_phase_checkpoint(
                &path,
                &request,
                &operation_id,
                &planned.prepared_plan,
                phase,
            );
        }
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_without_identify_ledger(temporary.path());
        let ledger_before = fs::read(&path).unwrap();

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "repair_required");
        assert_eq!(result["phase"], ForwardPhase::RetroTracker.as_str());
        assert_eq!(result["repair_code"], "speaker_identify_plan_owner_unbound");
        assert_eq!(snapshot_without_identify_ledger(temporary.path()), before);
        let before_retry = fs::read(&path).unwrap();
        assert!(before_retry.starts_with(&ledger_before));
        let retry = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(retry["status"], "repair_required");
        assert_eq!(fs::read(&path).unwrap(), before_retry);
        assert!(
            load_operations(&path)
                .unwrap()
                .iter()
                .all(|row| !matches!(row.event.payload, EventPayload::RepairResumed { .. }))
        );
    }

    #[test]
    fn resumed_in_progress_operation_never_appends_a_second_resume_event() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(
            temporary.path(),
            "request-resumed-before-checkpoint",
            "target",
        );
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        let repair_event_id = format!("{operation_id}:repair_required:direct_voiceprints");
        append_event(
            &path,
            &event(
                &request,
                &operation_id,
                repair_event_id.clone(),
                EventPayload::RepairRequired {
                    phase: ForwardPhase::DirectVoiceprints,
                    repair_code: OWNER_IDENTITY_INVALID_REASON.into(),
                    repair_categories: json!({"owner_identity":1}),
                    partial_report: json!({"pending_phases":["direct_voiceprints"]}),
                },
            ),
        )
        .unwrap();
        append_event(
            &path,
            &event(
                &request,
                &operation_id,
                format!("{repair_event_id}:resumed"),
                EventPayload::RepairResumed {
                    repair_event_id: repair_event_id.clone(),
                    phase: ForwardPhase::DirectVoiceprints,
                },
            ),
        )
        .unwrap();

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified");
        let rows = load_operations(&path).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|row| row.event.event_id == format!("{repair_event_id}:resumed"))
                .count(),
            1
        );
        assert_eq!(
            rows.iter()
                .filter(|row| {
                    matches!(
                        &row.event.payload,
                        EventPayload::Checkpoint {
                            phase: ForwardPhase::DirectVoiceprints,
                            ..
                        }
                    )
                })
                .count(),
            1
        );
    }

    #[test]
    fn identify_holds_owner_identity_stable_for_its_full_operation_and_next_plan_observes_b() {
        let temporary = Temp::new();
        entity(temporary.path(), "owner_b", "Owner B");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        entity(temporary.path(), "target", "Target");

        set_principal(temporary.path(), "owner", false);
        set_principal(temporary.path(), "owner_b", true);
        write_owner_centroid_for_test(temporary.path(), "owner_b", vector());
        set_principal(temporary.path(), "owner_b", false);
        set_principal(temporary.path(), "owner", true);
        let mut owner_a_centroid = vec![0.0; 256];
        owner_a_centroid[1] = 1.0;
        write_owner_centroid_for_test(temporary.path(), "owner", owner_a_centroid);

        let active_request = request(temporary.path(), "request-owner-a", "target");
        let operation_id = operation_id_for_request(&active_request.request_id).unwrap();
        let root = temporary.path().to_path_buf();
        let outer = hold_entity_trust_lock(temporary.path()).unwrap();
        let planned = plan_identify(&active_request, &operation_id)
            .unwrap()
            .unwrap();
        append_prepared(
            &identify_ledger_path(temporary.path()),
            &active_request,
            &operation_id,
            &planned,
        )
        .unwrap();
        let (started, receiver) = mpsc::channel();
        let worker = thread::spawn(move || {
            let _trust = hold_entity_trust_lock(&root).unwrap();
            started.send(()).unwrap();
            set_principal(&root, "owner", false);
            set_principal(&root, "owner_b", true);
        });
        assert!(matches!(
            receiver.recv_timeout(Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));

        let result = identify_cluster(&active_request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified");
        assert!(matches!(
            receiver.recv_timeout(Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        let state = fold_operation(
            &load_operations(&identify_ledger_path(temporary.path())).unwrap(),
            &operation_id,
        )
        .unwrap()
        .unwrap();
        assert_eq!(state.terminal_status, TerminalStatus::Committed);
        assert_eq!(
            state.prepared_plan["retro_confirm"]["planning_owner_entity_id"],
            "owner"
        );
        assert_eq!(
            state
                .phase_checkpoints
                .get(&ForwardPhase::DirectVoiceprints)
                .unwrap()["saved_count"],
            1
        );

        drop(outer);
        receiver.recv_timeout(Duration::from_secs(1)).unwrap();
        worker.join().unwrap();

        let next = request(temporary.path(), "request-owner-b", "target");
        let next_operation_id = operation_id_for_request(&next.request_id).unwrap();
        let next_plan = plan_identify(&next, &next_operation_id).unwrap().unwrap();
        assert_eq!(
            next_plan.prepared_plan["retro_confirm"]["planning_owner_entity_id"],
            "owner_b"
        );
    }

    #[test]
    fn repair_event_ids_gain_retry_suffixes_without_changing_existing_rows() {
        let temporary = Temp::new();
        let path = identify_ledger_path(temporary.path());
        assert_eq!(
            next_repair_event_id(&path, "idop_test", ForwardPhase::DirectVoiceprints).unwrap(),
            "idop_test:repair_required:direct_voiceprints"
        );
        let request = request(temporary.path(), "request-repair-id", "target");
        append_event(
            &path,
            &event(
                &request,
                "idop_test",
                "idop_test:repair_required:direct_voiceprints".into(),
                EventPayload::RepairRequired {
                    phase: ForwardPhase::DirectVoiceprints,
                    repair_code: OWNER_IDENTITY_INVALID_REASON.into(),
                    repair_categories: json!({"owner_identity":1}),
                    partial_report: json!({"pending_phases":["direct_voiceprints"]}),
                },
            ),
        )
        .unwrap();
        assert_eq!(
            next_repair_event_id(&path, "idop_test", ForwardPhase::DirectVoiceprints).unwrap(),
            "idop_test:repair_required:direct_voiceprints:retry:1"
        );
    }

    #[test]
    fn identify_cluster_fresh_operation_commits_all_forward_phases() {
        let temporary = Temp::new();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Target".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-fresh".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["entity_id"], "target");
        assert_eq!(result["entity_created"], true);
        assert_eq!(result["voiceprints_saved"], 1);
        assert_eq!(result["sentences_attributed"], 1);
        assert_eq!(result["corrections_appended"], 1);
        assert!(
            temporary
                .path()
                .join("entities/target/voiceprints.npz")
                .exists()
        );
        assert_eq!(
            load_labels(
                &segment_path(temporary.path(), "20260808", "120000_300", "mic", false).unwrap()
            )[&7]["method"],
            "user_identified"
        );
        assert_eq!(
            load_resolved_clusters(temporary.path())["1"]["entity_id"],
            "target"
        );
        let rows = load_operations(&identify_ledger_path(temporary.path())).unwrap();
        let state = fold_operation(&rows, &operation_id_for_request("request-fresh").unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(state.terminal_status, TerminalStatus::Committed);
        assert_eq!(state.completed_phases, FORWARD_PHASE_ORDER);
    }

    #[test]
    fn identify_cluster_resumes_only_uncheckpointed_forward_phases() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(temporary.path(), "request-resume", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        let mut entity_checkpoint = phase_entity(
            temporary.path(),
            &entity_phase_plan(&planned.prepared_plan).unwrap(),
        )
        .unwrap();
        entity_checkpoint
            .fields
            .as_object_mut()
            .unwrap()
            .insert("phase_status".into(), Value::String("complete".into()));
        entity_checkpoint.fields.as_object_mut().unwrap().insert(
            "completed_at".into(),
            Value::String(solstone_core_time::utc_rfc3339(Timestamp::now())),
        );
        append_event(
            &path,
            &event(
                &request,
                &operation_id,
                format!("{operation_id}:checkpoint:entity"),
                EventPayload::Checkpoint {
                    phase: ForwardPhase::Entity,
                    checkpoint: entity_checkpoint.fields,
                },
            ),
        )
        .unwrap();
        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified");
        let rows = load_operations(&path).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|row| row.event.event_id == format!("{operation_id}:checkpoint:entity"))
                .count(),
            1
        );
        let state = fold_operation(&rows, &operation_id).unwrap().unwrap();
        assert_eq!(state.completed_phases, FORWARD_PHASE_ORDER);
    }

    #[test]
    fn a_naming_whose_plan_never_named_the_device_finishes_and_undoes_after_a_stop() {
        for (stream, layout) in [("mic", "named"), ("_default", "direct")] {
            let temporary = Temp::new();
            let root = temporary.path();
            entity(root, "target", "Target");
            let heard = json!({"day":"20260808","stream_layout":layout,"stream":stream,"segment_key":"120000_300","source":"audio","sentence_id":7});
            let segment = segment_path(root, "20260808", "120000_300", stream, true).unwrap();
            fs::create_dir_all(segment.join("talents")).unwrap();
            write_npz(&segment, "audio", &[(7, vector())]);
            fs::create_dir_all(root.join("awareness")).unwrap();
            fs::write(
                root.join("awareness/discovery_clusters.json"),
                json!({"clusters":{"1":[heard]}}).to_string(),
            )
            .unwrap();
            let request = request(root, "request-short", "target");
            let operation_id = operation_id_for_request(&request.request_id).unwrap();
            let mut planned = plan_identify(&request, &operation_id).unwrap().unwrap();
            let entry = &mut planned.prepared_plan["direct_voiceprints"]["entries_to_add"][0];
            for field in ["stream", "stream_layout"] {
                entry["key"].as_object_mut().unwrap().remove(field);
            }
            for part in ["metadata", "source_member"] {
                entry[part].as_object_mut().unwrap().remove("stream_layout");
            }
            let path = identify_ledger_path(root);
            append_prepared(&path, &request, &operation_id, &planned).unwrap();
            // It saved the sample, then stopped before it could say so.
            let plan = &planned.prepared_plan;
            run_phase(ForwardPhase::DirectVoiceprints, root, plan, &encoder()).unwrap();

            let result = identify_cluster(&request, &encoder()).unwrap();
            assert_eq!(result["status"], "identified", "{result}");
            assert_eq!(result["voiceprints_saved"], 1, "{result}");
            let saved = solstone_core_entity::load_entity_voiceprints_file(root, "target");
            assert_eq!(saved.unwrap().rows, 1, "{stream}");

            let undo =
                crate::identify_undo::undo_identify_operation(root, &operation_id, &encoder())
                    .unwrap();
            assert_eq!(undo["status"], "undone", "{undo}");
            let left = solstone_core_entity::load_entity_voiceprints_file(root, "target");
            assert!(left.is_none(), "{stream}");
        }
    }

    #[test]
    fn identify_cluster_rejects_same_request_id_with_different_fingerprint() {
        let temporary = Temp::new();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let first = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Alice".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-conflict".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let operation_id = operation_id_for_request(&first.request_id).unwrap();
        let planned = plan_identify(&first, &operation_id).unwrap().unwrap();
        append_prepared(
            &identify_ledger_path(temporary.path()),
            &first,
            &operation_id,
            &planned,
        )
        .unwrap();
        let second = IdentifyClusterRequest {
            name: Some("Bob".into()),
            ..first
        };
        let result = identify_cluster(&second, &encoder()).unwrap();
        assert_eq!(result["status"], "conflict");
        assert_eq!(result["conflict_code"], "request_fingerprint_mismatch");
    }

    #[test]
    fn identify_cluster_rejects_different_target_for_committed_member_set() {
        let temporary = Temp::new();
        entity(temporary.path(), "one", "One");
        entity(temporary.path(), "two", "Two");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        assert_eq!(
            identify_cluster(&request(temporary.path(), "request-one", "one"), &encoder()).unwrap()
                ["status"],
            "identified"
        );
        let result =
            identify_cluster(&request(temporary.path(), "request-two", "two"), &encoder()).unwrap();
        assert_eq!(result["status"], "conflict");
        assert_eq!(result["conflict_code"], "member_set_target_conflict");
    }

    #[test]
    fn identify_cluster_unexpected_failure_remains_resumable_without_terminal_row() {
        let temporary = Temp::new();
        entity(temporary.path(), "target", "Target");
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = request(temporary.path(), "request-recoverable", "target");
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        let label_path = segment_path(temporary.path(), "20260808", "120000_300", "mic", false)
            .unwrap()
            .join("talents/speaker_labels.json");
        fs::create_dir(&label_path).unwrap();
        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "recoverable");
        let state = fold_operation(&load_operations(&path).unwrap(), &operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(state.terminal_status, TerminalStatus::InProgress);
        assert!(state.result.is_none());
        assert!(state.repair_required.is_none());
    }

    #[test]
    fn identify_cluster_create_new_resumes_after_recoverable_labels_failure() {
        let temporary = Temp::new();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Target".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-create-crash".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let label_path = segment_path(temporary.path(), "20260808", "120000_300", "mic", false)
            .unwrap()
            .join("talents/speaker_labels.json");
        fs::create_dir(&label_path).unwrap();

        let first = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(first["status"], "recoverable", "{first}");
        assert!(
            temporary
                .path()
                .join("entities/target/entity.json")
                .is_file()
        );
        let voiceprints_path = temporary.path().join("entities/target/voiceprints.npz");
        let voiceprints_before_resume = fs::read(&voiceprints_path).unwrap();
        let path = identify_ledger_path(temporary.path());
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let state = fold_operation(&load_operations(&path).unwrap(), &operation_id)
            .unwrap()
            .unwrap();
        assert_eq!(state.terminal_status, TerminalStatus::InProgress);
        assert!(state.completed_phases.contains(&ForwardPhase::Entity));
        assert!(!state.completed_phases.contains(&ForwardPhase::Labels));

        fs::remove_dir(&label_path).unwrap();
        let second = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(second["status"], "identified", "{second}");
        assert_eq!(second["entity_id"], "target");

        let rows = load_operations(&path).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|row| row.event.event_id == format!("{operation_id}:checkpoint:entity"))
                .count(),
            1,
            "entity phase must not re-checkpoint on resume"
        );
        assert_eq!(
            read_visible_history(temporary.path(), "target")
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            fs::read(voiceprints_path).unwrap(),
            voiceprints_before_resume
        );
    }

    #[test]
    fn identify_cluster_replays_create_after_entity_write_before_checkpoint() {
        let temporary = Temp::new();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Target".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-create-before-entity-checkpoint".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let operation_id = operation_id_for_request(&request.request_id).unwrap();
        let planned = plan_identify(&request, &operation_id).unwrap().unwrap();
        let path = identify_ledger_path(temporary.path());
        append_prepared(&path, &request, &operation_id, &planned).unwrap();
        phase_entity(
            temporary.path(),
            &entity_phase_plan(&planned.prepared_plan).unwrap(),
        )
        .unwrap();

        let before_resume = load_operations(&path).unwrap();
        assert!(
            before_resume
                .iter()
                .all(|row| row.event.event_id != format!("{operation_id}:checkpoint:entity"))
        );
        assert_eq!(
            read_visible_history(temporary.path(), "target")
                .unwrap()
                .len(),
            1
        );

        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["entity_id"], "target");
        let voiceprints_path = temporary.path().join("entities/target/voiceprints.npz");
        let voiceprints_after_resume = fs::read(&voiceprints_path).unwrap();
        let rows = load_operations(&path).unwrap();
        assert_eq!(
            rows.iter()
                .filter(|row| row.event.event_id == format!("{operation_id}:checkpoint:entity"))
                .count(),
            1
        );
        assert_eq!(
            read_visible_history(temporary.path(), "target")
                .unwrap()
                .len(),
            1
        );

        let replay = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(replay["status"], "identified", "{replay}");
        assert_eq!(
            fs::read(voiceprints_path).unwrap(),
            voiceprints_after_resume
        );
    }

    #[test]
    fn distinct_fresh_operations_each_refuse_an_occupied_create_destination() {
        let temporary = Temp::new();
        entity(temporary.path(), "new_person", "Someone Else");
        let identity_path = temporary.path().join("entities/new_person/entity.json");
        let identity_before = fs::read(&identity_path).unwrap();
        let voiceprints_path = temporary.path().join("entities/new_person/voiceprints.npz");
        fs::write(&voiceprints_path, b"incumbent-voiceprint-sentinel").unwrap();
        let voiceprints_before = fs::read(&voiceprints_path).unwrap();
        write_cache(temporary.path());
        write_embeddings(temporary.path());
        let first = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("New Person".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "request-occupied-one".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let second = IdentifyClusterRequest {
            request_id: "request-occupied-two".into(),
            ..first.clone()
        };

        for request in [&first, &second] {
            let result = identify_cluster(request, &encoder()).unwrap();
            assert_eq!(result["status"], "destination_occupied", "{result}");
            assert_eq!(result["entity_id"], "new_person");
            assert!(!identify_ledger_path(temporary.path()).exists());
            assert_eq!(fs::read(&identity_path).unwrap(), identity_before);
            assert_eq!(fs::read(&voiceprints_path).unwrap(), voiceprints_before);
        }
    }

    #[test]
    fn fresh_create_refuses_empty_and_null_destinations_before_an_operation_row() {
        for contents in [b"".as_slice(), b"null".as_slice()] {
            let temporary = Temp::new();
            let destination = temporary.path().join("entities/new_person/entity.json");
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::write(&destination, contents).unwrap();
            write_cache(temporary.path());
            write_embeddings(temporary.path());
            let request = IdentifyClusterRequest {
                journal_root: temporary.path().to_path_buf(),
                cluster_id: 1,
                name: Some("New Person".into()),
                entity_id: None,
                resolve_only: false,
                create_new: true,
                entity_type: "Person".into(),
                request_id: format!("request-occupied-{}", contents.len()),
                reviewed_near_match_entity_ids: vec![],
                caller: String::new(),
                actor: None,
            };

            let result = identify_cluster(&request, &encoder()).unwrap();
            assert_eq!(result["status"], "destination_occupied", "{result}");
            assert!(!identify_ledger_path(temporary.path()).exists());
            assert_eq!(fs::read(&destination).unwrap(), contents);
        }
    }

    #[test]
    fn cluster_plan_with_missing_member_dir_aborts_prepare_without_journal_mutation() {
        let temporary = Temp::new();
        write_cache(temporary.path());
        materialize_entity_trust_lock(temporary.path());
        let before = snapshot_files(temporary.path());
        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("New Person".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "req-missing-dir".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let error = identify_cluster(&request, &encoder()).unwrap_err();
        assert!(matches!(error, IdentifyClusterError::Segment(_)));
        assert_eq!(snapshot_files(temporary.path()), before);
    }

    #[test]
    fn identify_and_undo_against_one_twin_leaves_other_twin_byte_identical() {
        let temporary = Temp::new();
        let direct_dir = temporary.path().join("chronicle/20260808/120000_300");
        fs::create_dir_all(direct_dir.join("talents")).unwrap();
        fs::write(
            direct_dir.join("talents/speaker_labels.jsonl"),
            b"direct_labels\n",
        )
        .unwrap();
        fs::write(
            direct_dir.join("talents/speaker_corrections.jsonl"),
            b"direct_corrections\n",
        )
        .unwrap();

        write_embeddings(temporary.path());
        write_cache(temporary.path());
        let direct_files_before = snapshot_files(&direct_dir);

        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("New Person".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "req-twin-test".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["operation_state"], "committed");
        assert_eq!(snapshot_files(&direct_dir), direct_files_before);
    }

    #[test]
    fn same_layout_suffix_siblings_hit_exact_directories() {
        let temporary = Temp::new();
        let sib_b = temporary.path().join("chronicle/20260808/mic/093000_300_b");
        fs::create_dir_all(sib_b.join("talents")).unwrap();
        fs::write(
            sib_b.join("talents/speaker_labels.jsonl"),
            b"sibling_b_labels\n",
        )
        .unwrap();
        let sib_b_before = snapshot_files(&sib_b);

        let member_a = MemberProvenance {
            day: "20260808".into(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".into(),
            segment_key: "093000_300_a".into(),
            source: "audio".into(),
            sentence_id: 7,
        };
        let sib_a = temporary.path().join("chronicle/20260808/mic/093000_300_a");
        fs::create_dir_all(sib_a.join("talents")).unwrap();
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        archive.start_file("embeddings.npy", options).unwrap();
        archive
            .write_all(&write_npy("<f4", "(1, 256)", &floats(&vector())))
            .unwrap();
        archive.start_file("statement_ids.npy", options).unwrap();
        archive
            .write_all(&write_npy("<i4", "(1,)", &ints(&[7])))
            .unwrap();
        archive.start_file("encoder.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<U22",
                "()",
                &"wespeaker-resnet34-256"
                    .chars()
                    .flat_map(|c| u32::from(c).to_le_bytes())
                    .collect::<Vec<_>>(),
            ))
            .unwrap();
        fs::write(
            sib_a.join("audio.npz"),
            archive.finish().unwrap().into_inner(),
        )
        .unwrap();

        fs::create_dir_all(temporary.path().join("awareness")).unwrap();
        fs::write(
            temporary.path().join("awareness/discovery_clusters.json"),
            json!({"clusters":{"1":[member_json(&member_a)]}}).to_string(),
        )
        .unwrap();

        let request = IdentifyClusterRequest {
            journal_root: temporary.path().to_path_buf(),
            cluster_id: 1,
            name: Some("New Person".into()),
            entity_id: None,
            resolve_only: false,
            create_new: true,
            entity_type: "Person".into(),
            request_id: "req-suffix-test".into(),
            reviewed_near_match_entity_ids: vec![],
            caller: String::new(),
            actor: None,
        };
        let result = identify_cluster(&request, &encoder()).unwrap();
        assert_eq!(result["status"], "identified", "{result}");
        assert_eq!(result["operation_state"], "committed");
        assert_eq!(snapshot_files(&sib_b), sib_b_before);
    }

    #[test]
    fn a_naming_asks_again_as_the_owner_for_activities_on_every_day() {
        use crate::activity_reresolution::relabel_fixture::{
            OLD, RECENT, activities, asked, both_days, now,
        };
        let temp = Temp::new();
        activities(temp.path(), "120000_300", &[RECENT, OLD]);
        let request = IdentifyClusterRequest {
            journal_root: temp.path().to_path_buf(),
            cluster_id: 1,
            name: Some("Target".into()),
            entity_id: Some("target".into()),
            resolve_only: false,
            create_new: false,
            entity_type: "Person".into(),
            request_id: "request".into(),
            reviewed_near_match_entity_ids: Vec::new(),
            caller: String::new(),
            actor: None,
        };
        let members = [RECENT, OLD]
            .map(|day| {
                member_json(&MemberProvenance {
                    day: day.into(),
                    ..member()
                })
            })
            .to_vec();
        let plan = json!({
            "plan_schema_version":1,
            "operation_id":"idop_recent",
            "request_id":"request",
            "planned_at":"2026-10-31T00:00:00Z",
            "request":{"cluster_id":1,"name":"Target","entity_id":"target","resolve_only":false,"create_new":false,"entity_type":"Person","reviewed_near_match_entity_ids":[]},
            "cluster":{"member_count":members.len(),"members":members},
            "target":{"entity_id":"target","entity_name":"Target","will_create":false},
            "entity_identity":{},
            "direct_voiceprints":{},
            "segments":[],
            "retro_confirm":{},
            "sentinel":{},
            "keep_separate_assertions":[],
        });
        for (suffix, payload) in [
            (
                "prepared",
                EventPayload::Prepared {
                    request_fingerprint: "a".repeat(64),
                    prepared_plan: plan,
                },
            ),
            (
                "committed",
                EventPayload::Committed {
                    result: json!({"status":"identified"}),
                },
            ),
        ] {
            append_event(
                &identify_ledger_path(temp.path()),
                &event(
                    &request,
                    "idop_recent",
                    format!("idop_recent:{suffix}"),
                    payload,
                ),
            )
            .unwrap();
        }
        solstone_core_system::owner_ask::with_fixed_clock(now(), || {
            reresolve_after_identify(
                &request,
                &json!({"status":"identified","operation_id":"idop_recent"}),
            );
        });
        assert_eq!(asked(temp.path()), both_days(None));
    }
}

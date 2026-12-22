// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Replay-safe undo phases for a committed identify operation.

use serde_json::{Map, Value, json};
use solstone_core_entity::{
    EncoderIdentity, VoiceprintRemoval, remove_voiceprints_by_key, saved_stream_layout,
};
use solstone_core_facets::{EntityHistoryReference, delete_created_entity_if_unreferenced};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::corrections::{append_correction, read_corrections};
use solstone_core_speaker_id::labels::{LabelRestoration, restore_label_rows};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use thiserror::Error;

use crate::candidate_tracker::{CandidateTracker, CandidateTrackerError};
use crate::direct_voiceprints::DirectVoiceprintKey;
use crate::identify_forward_phases::{
    ForwardPhaseError, load_resolved_clusters, replace_resolved_clusters,
};
use crate::identify_operations::{ForwardPhase, OperationState};
use crate::keep_separate::{KeepSeparateError, remove_operation_sources};

type PlanKey = (String, SegmentLayout, String, String, i64);

/// Failures from an undo phase. The undo executor is responsible for mapping these.
#[derive(Debug, Error)]
pub enum UndoPhaseError {
    #[error("speaker label restore failed: {0}")]
    Labels(#[from] solstone_core_speaker_id::labels::LabelsError),
    #[error("speaker correction restore failed: {0}")]
    Corrections(#[from] solstone_core_speaker_id::corrections::CorrectionsError),
    #[error("voiceprint removal failed: {0}")]
    Voiceprints(#[from] solstone_core_entity::VoiceprintOperationError),
    #[error("candidate restore failed: {0}")]
    Tracker(#[from] CandidateTrackerError),
    #[error("keep-separate restore failed: {0}")]
    KeepSeparate(#[from] KeepSeparateError),
    #[error("resolved-cluster restore failed: {0}")]
    Sentinel(#[from] ForwardPhaseError),
    #[error("created entity restore failed: {0}")]
    Entity(#[from] solstone_core_facets::FacetEntityLifecycleError),
    #[error("segment lookup failed: {0}")]
    ExactLookup(#[from] crate::segment_catalog::ExactLookupError),
    #[error("segment path failed: {0}")]
    Path(#[from] solstone_core_journal_io::PathError),
}

/// The durable zero-value undo report shape shared by every undo phase.
#[must_use]
pub fn empty_undo_report(operation_id: &str, status: &str) -> Value {
    json!({
        "status":status,
        "operation_id":operation_id,
        "undo_report":{
            "labels":category(json!({"removed_inserted_count":0,"patched_existing_count":0})),
            "corrections":category(json!({"appended_count":0,"already_present_count":0})),
            "voiceprints":category(json!({"removed_count":0,"missing_count":0,"metadata_mismatch_count":0})),
            "tracker":category(json!({"restored_candidate_count":0})),
            "sentinel":category(json!({"removed_count":0,"restored_prior_count":0})),
            "entity":category(json!({"deleted":false,"blocked_categories":[],"keep_separate_sources_removed_count":0})),
        }
    })
}

/// Undo the label rows that identify inserted or patched.
pub fn undo_labels(journal_root: &Path, state: &OperationState) -> Result<Value, UndoPhaseError> {
    let mut report = category(json!({"removed_inserted_count":0,"patched_existing_count":0}));
    let Some(checkpoint) = state.phase_checkpoints.get(&ForwardPhase::Labels) else {
        return Ok(json!({"labels":report}));
    };
    let map = label_plan_map(&state.prepared_plan);
    let mut grouped =
        BTreeMap::<(String, SegmentLayout, String, String), Vec<LabelRestoration>>::new();
    for key in checkpoint_keys(
        checkpoint,
        &["patched_sentence_keys", "inserted_sentence_keys"],
    ) {
        let Some((segment, label)) = map.get(&key) else {
            skip(&mut report, "missing_plan", 1);
            continue;
        };
        grouped
            .entry((key.0.clone(), key.1, key.2.clone(), key.3.clone()))
            .or_default()
            .push(LabelRestoration {
                sentence_id: key.4,
                expected_current_label: label["intended_label"].clone(),
                prior_state: label["prior_state"].as_str().unwrap_or_default().to_owned(),
                prior_label: (!label["prior_label"].is_null())
                    .then(|| label["prior_label"].clone()),
            });
        let _ = segment;
    }
    for ((day, layout, stream, segment_key), restorations) in grouped {
        let Some(directory) = crate::segment_catalog::resolve_exact(
            journal_root,
            &day,
            &stream,
            &segment_key,
            layout,
        )?
        else {
            skip(&mut report, "missing", restorations.len());
            continue;
        };
        if !directory.is_dir() {
            skip(&mut report, "missing", restorations.len());
            continue;
        }
        let delta = restore_label_rows(&directory, &restorations)?;
        increment(&mut report, "restored_count", delta.restored_count);
        increment(
            &mut report,
            "removed_inserted_count",
            delta.removed_inserted_count,
        );
        increment(
            &mut report,
            "patched_existing_count",
            delta.patched_existing_count,
        );
        skip(&mut report, "missing", delta.missing_count);
        skip(&mut report, "changed", delta.changed_count);
    }
    Ok(json!({"labels":report}))
}

/// Append identify-undo correction artifacts for corrections identify added.
pub fn undo_corrections(
    journal_root: &Path,
    state: &OperationState,
    undo_started_at: &str,
) -> Result<Value, UndoPhaseError> {
    let mut report = category(json!({"appended_count":0,"already_present_count":0}));
    let Some(checkpoint) = state.phase_checkpoints.get(&ForwardPhase::Corrections) else {
        return Ok(json!({"corrections":report}));
    };
    let corrections = planned_correction_rows(&state.prepared_plan);
    let labels = label_plan_map(&state.prepared_plan);
    for key in checkpoint_keys(checkpoint, &["appended_keys"]) {
        let (Some((segment, _)), Some((_, label))) = (corrections.get(&key), labels.get(&key))
        else {
            skip(&mut report, "missing_plan", 1);
            continue;
        };
        let Some(directory) =
            crate::segment_catalog::resolve_exact(journal_root, &key.0, &key.2, &key.3, key.1)?
        else {
            skip(&mut report, "missing", 1);
            continue;
        };
        if !directory.is_dir() {
            skip(&mut report, "missing", 1);
            continue;
        }
        let existing = read_corrections(&directory)?;
        if existing.iter().any(|row| {
            row["operation_id"].as_str() == Some(&state.operation_id)
                && row["correction_kind"].as_str() == Some("identify_undo")
                && row["sentence_id"].as_i64() == Some(key.4)
        }) {
            increment(&mut report, "already_present_count", 1);
            skip(&mut report, "already_present", 1);
            continue;
        }
        let prior_speaker = label["prior_label"]["speaker"].clone();
        let mut row = Map::new();
        row.insert("sentence_id".to_owned(), json!(key.4));
        row.insert("original_speaker".to_owned(), json!(state.target_entity_id));
        row.insert("corrected_speaker".to_owned(), prior_speaker);
        row.insert("original_method".to_owned(), json!("user_identified"));
        row.insert("timestamp".to_owned(), json!(undo_started_at));
        row.insert("operation_id".to_owned(), json!(state.operation_id));
        row.insert("undo_of_operation_id".to_owned(), json!(state.operation_id));
        row.insert("correction_kind".to_owned(), json!("identify_undo"));
        append_correction(&directory, row)?;
        increment(&mut report, "appended_count", 1);
        increment(&mut report, "restored_count", 1);
        let _ = segment;
    }
    Ok(json!({"corrections":report}))
}

/// Remove exactly the voiceprint rows this operation checkpointed as saved.
pub fn undo_voiceprints(
    journal_root: &Path,
    state: &OperationState,
    encoder: &EncoderIdentity,
) -> Result<Value, UndoPhaseError> {
    let mut report =
        category(json!({"removed_count":0,"missing_count":0,"metadata_mismatch_count":0}));
    let (removals, unplanned) = voiceprint_removals_for_checkpoint(state);
    skip(&mut report, "missing_plan", unplanned);
    if removals.is_empty() {
        return Ok(json!({"voiceprints":report}));
    }
    let delta = remove_voiceprints_by_key(
        journal_root,
        state.target_entity_id.as_deref().unwrap_or_default(),
        &removals,
        encoder,
    )?;
    increment(&mut report, "removed_count", delta.removed_count);
    increment(&mut report, "restored_count", delta.removed_count);
    increment(&mut report, "missing_count", delta.skipped_reasons.missing);
    increment(
        &mut report,
        "metadata_mismatch_count",
        delta.skipped_reasons.metadata_mismatch,
    );
    skip(&mut report, "missing", delta.skipped_reasons.missing);
    skip(
        &mut report,
        "metadata_mismatch",
        delta.skipped_reasons.metadata_mismatch,
    );
    Ok(json!({"voiceprints":report}))
}

/// Compare-restore the candidate tracker state when retroactive confirmation matched.
pub fn undo_tracker(journal_root: &Path, state: &OperationState) -> Result<Value, UndoPhaseError> {
    let mut report = category(json!({"restored_candidate_count":0}));
    let Some(checkpoint) = state.phase_checkpoints.get(&ForwardPhase::RetroTracker) else {
        return Ok(json!({"tracker":report}));
    };
    let Some(candidate_id) = checkpoint["matched"]
        .as_bool()
        .filter(|matched| *matched)
        .and_then(|_| checkpoint["candidate_id"].as_i64())
    else {
        return Ok(json!({"tracker":report}));
    };
    let retro = &state.prepared_plan["retro_confirm"];
    let mut tracker = CandidateTracker::new(journal_root);
    let delta = tracker.restore_confirmed_candidate(
        candidate_id,
        &retro["candidate_after"],
        &retro["candidate_before"],
    )?;
    increment(
        &mut report,
        "restored_candidate_count",
        delta.restored_count,
    );
    increment(&mut report, "restored_count", delta.restored_count);
    skip(&mut report, "missing", delta.missing_count);
    skip(
        &mut report,
        "already_restored",
        delta.already_restored_count,
    );
    skip(
        &mut report,
        "concurrent_change",
        delta.concurrent_change_count,
    );
    Ok(json!({"tracker":report}))
}

/// Restore or remove the resolved-cluster sentinel only when it still equals this operation's value.
pub fn undo_sentinel(journal_root: &Path, state: &OperationState) -> Result<Value, UndoPhaseError> {
    let mut report = category(json!({"removed_count":0,"restored_prior_count":0}));
    let Some(checkpoint) = state.phase_checkpoints.get(&ForwardPhase::Sentinel) else {
        return Ok(json!({"sentinel":report}));
    };
    if checkpoint["written"].as_bool() != Some(true) {
        return Ok(json!({"sentinel":report}));
    }
    let sentinel = &state.prepared_plan["sentinel"];
    let Some(cluster_key) = sentinel["cluster_key"].as_str() else {
        skip(&mut report, "missing_plan", 1);
        return Ok(json!({"sentinel":report}));
    };
    let intended = &sentinel["intended_entry"];
    let prior = (!sentinel["prior_entry"].is_null()).then(|| sentinel["prior_entry"].clone());
    let mut values = load_resolved_clusters(journal_root);
    let current = values.get(cluster_key);
    if current == Some(intended) {
        if let Some(prior) = prior {
            values.insert(cluster_key.to_owned(), prior);
            increment(&mut report, "restored_prior_count", 1);
        } else {
            values.remove(cluster_key);
            increment(&mut report, "removed_count", 1);
        }
        increment(&mut report, "restored_count", 1);
        replace_resolved_clusters(journal_root, &values)?;
    } else if current == prior.as_ref() || (current.is_none() && prior.is_none()) {
        skip(&mut report, "already_restored", 1);
    } else {
        skip(&mut report, "concurrent_change", 1);
    }
    Ok(json!({"sentinel":report}))
}

/// Remove operation-owned keep-separate sources and a created entity when still unreferenced.
pub fn undo_entity(journal_root: &Path, state: &OperationState) -> Result<Value, UndoPhaseError> {
    let mut report = category(
        json!({"deleted":false,"blocked_categories":[],"keep_separate_sources_removed_count":0}),
    );
    if !state.will_create {
        return Ok(json!({"entity":report}));
    }
    let pair_keys = state
        .phase_checkpoints
        .get(&ForwardPhase::KeepSeparate)
        .and_then(|checkpoint| checkpoint["pair_keys"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let removed = remove_operation_sources(journal_root, &state.operation_id, &pair_keys)?;
    increment(&mut report, "keep_separate_sources_removed_count", removed);
    let Some(entity_checkpoint) = state.phase_checkpoints.get(&ForwardPhase::Entity) else {
        return Ok(json!({"entity":report}));
    };
    if entity_checkpoint["entity_created"].as_bool() != Some(true) {
        return Ok(json!({"entity":report}));
    }
    let references = entity_checkpoint["history_event_refs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| {
            Some(EntityHistoryReference {
                version_id: value["version_id"].as_str()?.to_owned(),
                sequence: value["seq"].as_i64()? as i128,
            })
        })
        .collect::<Vec<_>>();
    let expected_identity = if entity_checkpoint["identity_after"].is_object() {
        &entity_checkpoint["identity_after"]
    } else {
        &state.prepared_plan["entity_identity"]["intended_identity"]
    };
    let result = delete_created_entity_if_unreferenced(
        journal_root,
        state.target_entity_id.as_deref().unwrap_or_default(),
        &state.operation_id,
        expected_identity,
        &references,
    )?;
    if result.deleted {
        report["deleted"] = Value::Bool(true);
        increment(&mut report, "restored_count", 1);
    }
    let blocked = blocked_categories(&result);
    if !result.deleted && !blocked.is_empty() {
        report["blocked_categories"] =
            Value::Array(blocked.iter().cloned().map(Value::String).collect());
        skip(&mut report, "blocked", 1);
    }
    Ok(json!({"entity":report}))
}

/// Build exact expected-metadata removals from direct and retro checkpoints, and count
/// the saved keys no plan describes.
#[must_use]
pub fn voiceprint_removals_for_checkpoint(
    state: &OperationState,
) -> (Vec<VoiceprintRemoval>, usize) {
    let plan = &state.prepared_plan;
    let mut seen = BTreeSet::new();
    let mut removals = Vec::new();
    let mut unplanned = 0;
    for (phase, entries) in [
        (
            ForwardPhase::DirectVoiceprints,
            &plan["direct_voiceprints"]["entries_to_add"],
        ),
        (
            ForwardPhase::RetroTracker,
            &plan["retro_confirm"]["voiceprints_to_add"],
        ),
    ] {
        let Some(checkpoint) = state.phase_checkpoints.get(&phase) else {
            continue;
        };
        let planned = entries
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let metadata = &entry["metadata"];
                Some((DirectVoiceprintKey::from_metadata(metadata)?, metadata))
            })
            .collect::<BTreeMap<_, _>>();
        for saved in checkpoint["saved_keys"].as_array().into_iter().flatten() {
            let Some(key) = DirectVoiceprintKey::from_metadata(saved) else {
                continue;
            };
            // A key saved before devices were part of it can only be matched on the rest.
            let matches = if saved["stream"].as_str().is_none_or(str::is_empty) {
                planned
                    .iter()
                    .filter(|(planned, _)| planned.same_line(&key))
                    .collect::<Vec<_>>()
            } else {
                planned.get_key_value(&key).into_iter().collect()
            };
            if matches.is_empty() {
                unplanned += 1;
            }
            for (planned, metadata) in matches {
                if seen.insert(planned.clone()) {
                    removals.push(VoiceprintRemoval {
                        key: (*metadata).clone(),
                        expected_metadata: Some((*metadata).clone()),
                    });
                }
            }
        }
    }
    (removals, unplanned)
}

fn label_plan_map(plan: &Value) -> BTreeMap<PlanKey, (Value, Value)> {
    plan["segments"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|segment| {
            segment["labels"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(move |label| {
                    plan_key(segment, label["sentence_id"].as_i64()?)
                        .map(|key| (key, (segment.clone(), label.clone())))
                })
        })
        .collect()
}
fn planned_correction_rows(plan: &Value) -> BTreeMap<PlanKey, (Value, Value)> {
    plan["segments"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|segment| {
            segment["corrections"]["rows_to_append"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(move |row| {
                    plan_key(segment, row["sentence_id"].as_i64()?)
                        .map(|key| (key, (segment.clone(), row.clone())))
                })
        })
        .collect()
}
fn plan_key(segment: &Value, sentence_id: i64) -> Option<PlanKey> {
    let day = segment["day"].as_str()?.to_owned();
    let stream = segment["stream"].as_str()?.to_owned();
    let segment_key = segment["segment_key"].as_str()?.to_owned();
    let stream_layout = saved_stream_layout(segment.get("stream_layout"), &stream)?;
    Some((day, stream_layout, stream, segment_key, sentence_id))
}
fn checkpoint_keys(checkpoint: &Value, fields: &[&str]) -> Vec<PlanKey> {
    fields
        .iter()
        .flat_map(|field| checkpoint[*field].as_array().into_iter().flatten())
        .filter_map(|key| plan_key(key, key["sentence_id"].as_i64()?))
        .collect()
}
fn category(extra: Value) -> Value {
    let mut value = json!({"restored_count":0,"skipped_count":0,"skipped_reasons":{}});
    value
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    value
}
fn increment(report: &mut Value, field: &str, count: usize) {
    let current = report[field].as_u64().unwrap_or(0);
    report[field] = json!(current + count as u64);
}
fn skip(report: &mut Value, reason: &str, count: usize) {
    if count == 0 {
        return;
    }
    increment(report, "skipped_count", count);
    let reasons = report["skipped_reasons"]
        .as_object_mut()
        .expect("undo category has reasons");
    let current = reasons.get(reason).and_then(Value::as_u64).unwrap_or(0);
    reasons.insert(reason.to_owned(), json!(current + count as u64));
}
fn blocked_categories(outcome: &solstone_core_facets::EntityDeleteGuardOutcome) -> Vec<String> {
    let refs = &outcome.references;
    let mut values = Vec::new();
    if outcome.identity_changed {
        values.push("identity_changed".into())
    }
    if outcome.history_changed {
        values.push("history_changed".into())
    }
    for (name, count) in [
        ("unrecognized_file", refs.unrecognized_file),
        ("facet_relationship", refs.facet_relationship),
        ("observation", refs.observation),
        ("activity", refs.activity),
        ("segment_label", refs.segment_label),
        ("segment_correction", refs.segment_correction),
        ("owner_line_label", refs.owner_line_label),
        ("aka_crossref", refs.aka_crossref),
        ("speaker_candidate", refs.speaker_candidate),
        ("keep_separate", refs.keep_separate),
        ("identify_operation", refs.identify_operation),
        ("ambiguity", refs.ambiguity),
        ("entity_review_candidate", refs.entity_review_candidate),
        ("speaker_review_candidate", refs.speaker_review_candidate),
        ("candidate_pair", refs.candidate_pair),
        ("dismissal", refs.dismissal),
        ("unreadable", refs.unreadable),
    ] {
        if count > 0 {
            values.push(name.into())
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::segment_path;
    use solstone_core_entity::{
        VoiceprintItem, load_entity_voiceprints_file, save_voiceprints_batch,
    };
    use solstone_core_journal_io::LockOptions;

    use super::*;

    static NEXT: AtomicUsize = AtomicUsize::new(0);
    const DAY: &str = "20260808";
    const STREAM: &str = "mic";
    const SEGMENT: &str = "120000_300";

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-identify-undo-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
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
    fn encoder() -> EncoderIdentity {
        EncoderIdentity {
            id: "test".into(),
            sha256: "a".repeat(64),
            width: 256,
        }
    }
    fn embedding() -> Vec<f32> {
        let mut row = vec![0.0; 256];
        row[0] = 1.0;
        row
    }
    fn metadata(added_at: i64) -> Value {
        json!({"day":DAY,"stream_layout":"named","segment_key":SEGMENT,"source":"audio","stream":STREAM,"sentence_id":7,"added_at":added_at,"last_seen_ts":added_at})
    }
    fn key() -> Value {
        json!({"day":DAY,"stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,"source":"audio","sentence_id":7})
    }
    fn segment(root: &Path) -> PathBuf {
        let path = segment_path(root, DAY, SEGMENT, STREAM, true).unwrap();
        fs::create_dir_all(path.join("talents")).unwrap();
        path
    }
    fn entity(root: &Path, id: &str) {
        let path = root.join("entities").join(id);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("entity.json"),
            json!({"id":id,"name":id,"type":"Person"}).to_string(),
        )
        .unwrap();
    }
    fn state(root: &Path) -> OperationState {
        let _ = root;
        OperationState {
            operation_id: "idop_test".into(),
            request_id: "request".into(),
            request_fingerprint: "a".repeat(64),
            cluster_member_set: BTreeSet::new(),
            target_entity_id: Some("target".into()),
            target_entity_name: Some("Target".into()),
            will_create: false,
            entity_type: Some("Person".into()),
            reviewed_near_match_entity_ids: vec![],
            completed_phases: vec![],
            pending_phases: vec![],
            terminal_status: crate::identify_operations::TerminalStatus::InProgress,
            result: None,
            undo_report: None,
            undo_started_at: None,
            phase_checkpoints: BTreeMap::new(),
            prepared_plan: json!({"segments":[{"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"labels":[{"sentence_id":7,"prior_state":"absent","prior_label":null,"intended_label":{"sentence_id":7,"speaker":"target","confidence":"high","method":"user_identified"}}],"corrections":{"rows_to_append":[{"sentence_id":7}]}}],"direct_voiceprints":{"entries_to_add":[{"key":key(),"metadata":metadata(1)}]},"retro_confirm":{"voiceprints_to_add":[]},"sentinel":{"cluster_key":"1","prior_entry":null,"intended_entry":{"entity_id":"target"}},"entity_identity":{"intended_identity":{"id":"target","name":"Target","type":"Person"}}}),
            repair_required: None,
            undo_repair_required: None,
            undo_phase_checkpoints: BTreeMap::new(),
        }
    }
    fn sentence_key() -> Value {
        json!({"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"sentence_id":7})
    }

    #[test]
    fn undo_labels_restores_insert_and_skips_already_removed_row() {
        let temporary = Temp::new();
        let directory = segment(temporary.path());
        fs::write(directory.join("talents/speaker_labels.json"),json!({"labels":[{"sentence_id":7,"speaker":"target","confidence":"high","method":"user_identified"}]}).to_string()).unwrap();
        let mut state = state(temporary.path());
        state.phase_checkpoints.insert(
            ForwardPhase::Labels,
            json!({"inserted_sentence_keys":[sentence_key()],"patched_sentence_keys":[]}),
        );
        assert_eq!(
            undo_labels(temporary.path(), &state).unwrap()["labels"]["removed_inserted_count"],
            1
        );
        assert_eq!(
            undo_labels(temporary.path(), &state).unwrap()["labels"]["skipped_reasons"]["missing"],
            1
        );
    }

    #[test]
    fn undo_corrections_appends_once_then_detects_existing_undo_artifact() {
        let temporary = Temp::new();
        segment(temporary.path());
        let mut state = state(temporary.path());
        state.phase_checkpoints.insert(
            ForwardPhase::Corrections,
            json!({"appended_keys":[sentence_key()]}),
        );
        assert_eq!(
            undo_corrections(temporary.path(), &state, "now").unwrap()["corrections"]["appended_count"],
            1
        );
        assert_eq!(
            undo_corrections(temporary.path(), &state, "now").unwrap()["corrections"]["already_present_count"],
            1
        );
    }

    #[test]
    fn ac8_undo_voiceprints_removes_only_checkpointed_exact_metadata() {
        let temporary = Temp::new();
        entity(temporary.path(), "target");
        let mut state = state(temporary.path());
        save_voiceprints_batch(
            temporary.path(),
            "target",
            &[
                VoiceprintItem {
                    embedding: embedding(),
                    metadata: metadata(1),
                },
                VoiceprintItem {
                    embedding: embedding(),
                    metadata: metadata(2),
                },
            ],
            &encoder(),
        )
        .unwrap();
        state.phase_checkpoints.insert(
            ForwardPhase::DirectVoiceprints,
            json!({"saved_keys":[key()]}),
        );
        let report = undo_voiceprints(temporary.path(), &state, &encoder()).unwrap();
        assert_eq!(report["voiceprints"]["removed_count"], 1);
        let archive = load_entity_voiceprints_file(temporary.path(), "target").unwrap();
        assert_eq!(archive.rows, 1);
        assert_eq!(archive.metadata, vec![metadata(2).to_string()]);
        assert_eq!(
            undo_voiceprints(temporary.path(), &state, &encoder()).unwrap()["voiceprints"]["metadata_mismatch_count"],
            1
        );
    }

    #[test]
    fn twins_both_store_and_exact_undo_leaves_other_row() {
        let temporary = Temp::new();
        entity(temporary.path(), "target");
        let direct_meta = json!({"day":DAY,"stream_layout":"direct","stream":"_default","segment_key":SEGMENT,"source":"audio","sentence_id":7,"added_at":1,"last_seen_ts":1});
        let named_meta = json!({"day":DAY,"stream_layout":"named","stream":"_default","segment_key":SEGMENT,"source":"audio","sentence_id":7,"added_at":2,"last_seen_ts":2});
        let direct_key = json!({"day":DAY,"stream_layout":"direct","stream":"_default","segment_key":SEGMENT,"source":"audio","sentence_id":7});
        let _named_key = json!({"day":DAY,"stream_layout":"named","stream":"_default","segment_key":SEGMENT,"source":"audio","sentence_id":7});

        save_voiceprints_batch(
            temporary.path(),
            "target",
            &[
                VoiceprintItem {
                    embedding: embedding(),
                    metadata: direct_meta.clone(),
                },
                VoiceprintItem {
                    embedding: embedding(),
                    metadata: named_meta.clone(),
                },
            ],
            &encoder(),
        )
        .unwrap();

        let mut state = state(temporary.path());
        state.prepared_plan = json!({
            "direct_voiceprints": {
                "entries_to_add": [
                    {"key": direct_key.clone(), "metadata": direct_meta.clone()}
                ]
            },
            "retro_confirm": {"voiceprints_to_add": []}
        });
        state.phase_checkpoints.insert(
            ForwardPhase::DirectVoiceprints,
            json!({"saved_keys":[direct_key]}),
        );
        let report = undo_voiceprints(temporary.path(), &state, &encoder()).unwrap();
        assert_eq!(report["voiceprints"]["removed_count"], 1);
        let archive = load_entity_voiceprints_file(temporary.path(), "target").unwrap();
        assert_eq!(archive.rows, 1);
        assert_eq!(archive.metadata, vec![named_meta.to_string()]);
    }

    #[test]
    fn undo_removes_retro_rows_checkpointed_with_and_without_their_stream() {
        let short = json!({"day":DAY,"segment_key":SEGMENT,"source":"audio","sentence_id":8});
        let full = json!({"day":DAY,"stream_layout":"named","stream":STREAM,"segment_key":SEGMENT,"source":"audio","sentence_id":8});
        let old_row = json!({"day":DAY,"segment_key":SEGMENT,"source":"audio","stream":STREAM,"sentence_id":8,"added_at":1,"last_seen_ts":1});
        let mut row = old_row.clone();
        row["stream_layout"] = json!("named");
        let unplanned = json!({"day":DAY,"segment_key":SEGMENT,"source":"audio","sentence_id":9});
        for (saved, row) in [(short.clone(), old_row), (full, row)] {
            let temporary = Temp::new();
            entity(temporary.path(), "target");
            save_voiceprints_batch(
                temporary.path(),
                "target",
                &[VoiceprintItem {
                    embedding: embedding(),
                    metadata: row.clone(),
                }],
                &encoder(),
            )
            .unwrap();
            let mut state = state(temporary.path());
            state.prepared_plan["retro_confirm"] =
                json!({"voiceprints_to_add":[{"key":short.clone(),"metadata":row}]});
            state.phase_checkpoints.insert(
                ForwardPhase::RetroTracker,
                json!({"saved_keys":[saved.clone(),unplanned.clone()]}),
            );
            let report = undo_voiceprints(temporary.path(), &state, &encoder()).unwrap();
            assert_eq!(report["voiceprints"]["removed_count"], 1, "{saved}");
            assert_eq!(report["voiceprints"]["skipped_reasons"]["missing_plan"], 1);
            assert!(load_entity_voiceprints_file(temporary.path(), "target").is_none());
        }
    }

    /// One line's address as plans once wrote it, plus whatever else a key or a row says.
    fn line(extra: Value) -> Value {
        let mut line = json!({"day":DAY,"segment_key":SEGMENT,"source":"audio","sentence_id":8});
        let extra = extra.as_object().unwrap().clone();
        line.as_object_mut().unwrap().extend(extra);
        line
    }

    /// Undoes a naming that planned one direct and one pooled sample and recorded these
    /// saved keys for each. Returns the undo's report and which of `rows` are left.
    fn undo_direct_and_pooled(
        [direct, pooled]: [&Value; 2],
        [direct_saved, pooled_saved]: [&[&Value]; 2],
        rows: &[&Value],
    ) -> (Value, Vec<String>) {
        let temporary = Temp::new();
        entity(temporary.path(), "target");
        let items = rows
            .iter()
            .map(|row| VoiceprintItem {
                embedding: embedding(),
                metadata: (*row).clone(),
            })
            .collect::<Vec<_>>();
        save_voiceprints_batch(temporary.path(), "target", &items, &encoder()).unwrap();
        let mut state = state(temporary.path());
        state.prepared_plan["direct_voiceprints"] =
            json!({"entries_to_add":[{"key":direct_saved[0],"metadata":direct}]});
        state.prepared_plan["retro_confirm"] =
            json!({"voiceprints_to_add":[{"key":line(json!({})),"metadata":pooled}]});
        for (phase, saved) in [
            (ForwardPhase::DirectVoiceprints, direct_saved),
            (ForwardPhase::RetroTracker, pooled_saved),
        ] {
            state
                .phase_checkpoints
                .insert(phase, json!({"saved_keys":saved}));
        }
        let mut report = undo_voiceprints(temporary.path(), &state, &encoder()).unwrap();
        let left = load_entity_voiceprints_file(temporary.path(), "target");
        (
            report["voiceprints"].take(),
            left.map(|archive| archive.metadata).unwrap_or_default(),
        )
    }

    #[test]
    fn undo_removes_a_direct_and_a_pooled_sample_of_the_same_line() {
        let default = json!({"stream":"_default","stream_layout":"direct"});
        let desk = json!({"stream":"desk","stream_layout":"named"});
        let named_key = line(json!({"stream":STREAM,"stream_layout":"named"}));
        // Saved keys before devices were part of them, and from an older plan finished since.
        let short = line(json!({}));
        let empty = line(json!({"stream":"","stream_layout":"direct"}));
        for (device, direct_saved, pooled_saved) in [
            (&default, line(default.clone()), named_key.clone()),
            (&default, short.clone(), short.clone()),
            (&desk, short.clone(), short),
            (&default, empty.clone(), named_key.clone()),
            (&desk, empty, named_key.clone()),
        ] {
            let stamped = |mut row: Value| {
                row["added_at"] = json!(1);
                row
            };
            let direct = stamped(line(device.clone()));
            let pooled = stamped(named_key.clone());
            let kept = stamped(line(json!({"stream":"other","stream_layout":"named"})));
            let (report, left) = undo_direct_and_pooled(
                [&direct, &pooled],
                [&[&direct_saved], &[&pooled_saved]],
                &[&direct, &pooled, &kept],
            );
            assert_eq!(report["removed_count"], 2, "{device} {direct_saved}");
            assert_eq!(report["skipped_count"], 0, "{device} {direct_saved}");
            assert_eq!(left, [kept.to_string()], "{device} {direct_saved}");
        }
    }

    #[test]
    fn undo_leaves_a_pooled_sample_the_naming_did_not_save() {
        let direct = line(json!({"stream":"desk","added_at":1}));
        let pooled = line(json!({"stream":STREAM,"added_at":1}));
        let (report, left) = undo_direct_and_pooled(
            [&direct, &pooled],
            [&[&line(json!({}))], &[]],
            &[&direct, &pooled],
        );
        assert_eq!(report["removed_count"], 1);
        assert_eq!(left, [pooled.to_string()]);
    }

    #[test]
    fn undo_counts_a_sample_both_phases_saved_once() {
        let key = line(json!({"stream":STREAM,"stream_layout":"named"}));
        let row = line(json!({"stream":STREAM,"stream_layout":"named","added_at":1}));
        let other = line(json!({"stream":"other","stream_layout":"named","added_at":1}));
        for (rows, count) in [
            (vec![&other], "missing_count"),
            (vec![&row, &other], "removed_count"),
        ] {
            let (report, left) = undo_direct_and_pooled([&row, &row], [&[&key], &[&key]], &rows);
            assert_eq!(report[count], 1, "{report}");
            assert_eq!(left, [other.to_string()]);
        }
    }

    #[test]
    fn undo_tracker_restores_confirmed_snapshot_then_skips_already_restored() {
        let temporary = Temp::new();
        let mut tracker = CandidateTracker::new(temporary.path());
        tracker.add_transcribed_clusters_with_lock_options(&[crate::candidate_tracker::ClusterInput{source_segment:json!({"day":DAY,"stream":STREAM,"segment_key":SEGMENT,"source":"audio","cluster_label":1}),embeddings:vec![embedding()],durations_s:vec![1.0]}], LockOptions::default(), LockOptions::default(), &|| Ok(())).unwrap();
        let before = tracker.snapshot_candidates_locked().unwrap().remove(0);
        tracker.mark_confirmed(before.cand_id, "target").unwrap();
        let after = tracker.snapshot_candidates_locked().unwrap().remove(0);
        let mut state = state(temporary.path());
        state.phase_checkpoints.insert(
            ForwardPhase::RetroTracker,
            json!({"matched":true,"candidate_id":before.cand_id}),
        );
        state.prepared_plan["retro_confirm"] =
            json!({"candidate_before":before.to_json(),"candidate_after":after.to_json()});
        assert_eq!(
            undo_tracker(temporary.path(), &state).unwrap()["tracker"]["restored_candidate_count"],
            1
        );
        assert_eq!(
            undo_tracker(temporary.path(), &state).unwrap()["tracker"]["skipped_reasons"]["already_restored"],
            1
        );
    }

    #[test]
    fn undo_sentinel_restores_prior_or_skips_concurrent_drift() {
        let temporary = Temp::new();
        let mut state = state(temporary.path());
        state
            .phase_checkpoints
            .insert(ForwardPhase::Sentinel, json!({"written":true}));
        let mut values = BTreeMap::new();
        values.insert("1".into(), json!({"entity_id":"target"}));
        replace_resolved_clusters(temporary.path(), &values).unwrap();
        assert_eq!(
            undo_sentinel(temporary.path(), &state).unwrap()["sentinel"]["removed_count"],
            1
        );
        values.insert("1".into(), json!({"entity_id":"other"}));
        replace_resolved_clusters(temporary.path(), &values).unwrap();
        assert_eq!(
            undo_sentinel(temporary.path(), &state).unwrap()["sentinel"]["skipped_reasons"]["concurrent_change"],
            1
        );
    }

    #[test]
    fn undo_entity_is_a_noop_for_non_created_targets() {
        let temporary = Temp::new();
        let state = state(temporary.path());
        assert_eq!(
            undo_entity(temporary.path(), &state).unwrap()["entity"]["deleted"],
            false
        );
    }

    #[test]
    fn undo_entity_tombstones_only_its_keep_separate_sources() {
        let temporary = Temp::new();
        let mut state = state(temporary.path());
        state.will_create = true;
        crate::keep_separate::record_keep_separate_assertion(
            temporary.path(),
            "target",
            "near",
            "explicit_create_near_match",
            Some(&state.operation_id),
            1,
        )
        .unwrap();
        state.phase_checkpoints.insert(
            ForwardPhase::KeepSeparate,
            json!({"pair_keys":["near|target"]}),
        );
        let report = undo_entity(temporary.path(), &state).unwrap();
        assert_eq!(report["entity"]["keep_separate_sources_removed_count"], 1);
        assert!(
            crate::keep_separate::find_assertion(temporary.path(), "target", "near")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn undo_entity_names_an_owner_line_answer_that_blocks_deleting_the_created_person() {
        let temporary = Temp::new();
        let mut state = state(temporary.path());
        state.will_create = true;
        let entity_plan = crate::identify_forward_phases::EntityPhasePlan {
            target_entity_id: "target".into(),
            will_create: true,
            intended_identity: json!({"id":"target","name":"Target","type":"Person"}),
            operation_id: state.operation_id.clone(),
        };
        let checkpoint =
            crate::identify_forward_phases::phase_entity(temporary.path(), &entity_plan)
                .unwrap()
                .fields;
        state
            .phase_checkpoints
            .insert(ForwardPhase::Entity, checkpoint);
        let directory = segment(temporary.path());
        fs::write(
            directory.join("talents/owner_line_labels.json"),
            json!({"version":1,"entries":[{"source":"audio","sentence_id":1,"start":null,
                "text_sha256":"a".repeat(64),"speaker":"target","set_at":"2026-08-08T12:00:00Z"}]})
            .to_string(),
        )
        .unwrap();
        let report = undo_entity(temporary.path(), &state).unwrap();
        assert_eq!(report["entity"]["deleted"], false);
        let blocked = report["entity"]["blocked_categories"].as_array().unwrap();
        assert!(blocked.contains(&json!("owner_line_label")), "{blocked:?}");
        assert!(temporary.path().join("entities/target").exists());
    }

    #[test]
    fn undo_entity_reports_unreadable_reference_safety_block() {
        let temporary = Temp::new();
        let mut state = state(temporary.path());
        state.will_create = true;
        let entity_plan = crate::identify_forward_phases::EntityPhasePlan {
            target_entity_id: "target".into(),
            will_create: true,
            intended_identity: json!({"id":"target","name":"Target","type":"Person"}),
            operation_id: state.operation_id.clone(),
        };
        let checkpoint =
            crate::identify_forward_phases::phase_entity(temporary.path(), &entity_plan)
                .unwrap()
                .fields;
        state
            .phase_checkpoints
            .insert(ForwardPhase::Entity, checkpoint);
        let report = undo_entity(temporary.path(), &state).unwrap();
        assert_eq!(report["entity"]["deleted"], false);
        assert_eq!(
            report["entity"]["blocked_categories"],
            json!(["unreadable"])
        );
    }
}

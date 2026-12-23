// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Coordinator for executing and resuming non-Person speaker repair operations.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_entity::{
    EntityResolutionError, EntityTrustLock, VoiceprintRemoval, hold_entity_trust_lock,
    recover_interrupted_entity_merge, remove_voiceprints_by_key_in_dir,
    try_load_entity_voiceprints_in_dir, unresolved_encoder,
};
use solstone_core_journal_io::{JournalRoot, LockOptions, ObjectIdentity, hold_lock};
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};
use solstone_core_speaker_id::corrections::read_corrections;
use solstone_core_speaker_id::embeddings::load_embeddings_file;
use solstone_core_speaker_id::json::write_python_compatible_json;
use solstone_core_speaker_id::labels::{
    LabelsError, build_repaired_label_payload, compute_bytes_sha256, compute_file_sha256,
    corrections_path, is_user_label, labels_path, replace_labels_if_current_hash_matches_locked,
};

use crate::backfill::{labels_json, metadata_json, owner_voice_absent};
use crate::direct_voiceprints::samples_unusable;
use crate::long_job::{RunningJobs, let_others_in};
use crate::owner_admission::{OWNER_IDENTITY_INVALID_REASON, OwnerAdmission, admitted_owner_id};
use crate::owner_centroid::load_centroid_of_admitted_owner;
use crate::repair_inventory::{
    EntityClassification, EntityInventoryItem, EntityVoiceprintRemovalPlan, RepairInventory,
    SegmentRepairPlan, classify_entity_now, contaminated_speakers, scan_entity_dir,
    survey_repair_inventory,
};
use crate::repair_operations::{
    PreparedSegmentSnapshot, REPAIR_OPERATION_SCHEMA_VERSION, RepairEvent, SegmentTupleKey,
    acquire_repair_lock, append_repair_event, fold_repair_operation,
};
use crate::resolve::{ResolveError, ResolveOutcome, resolve};
use crate::segment_catalog::resolve_exact;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartRepairRequest {
    pub operation_id: Option<String>,
    pub commit: bool,
    pub now_ms: i64,
}

/// What a request learned before a repair attempt began writing.
#[derive(Debug)]
pub enum RepairLaunch {
    /// An attempt was accepted and is running on its own thread; `query_repair_status` follows it.
    Running(Value),
    /// The request finished without leaving an attempt running: a dry run, nothing to repair,
    /// or an operation that had already completed.
    Finished(Value),
}

static RUNNING: RunningJobs = RunningJobs::new();

/// The owner has a saved voice, and it can't be read.
pub const OWNER_VOICE_UNREADABLE_REASON: &str = "speaker_owner_voice_unreadable";

// Why something was left as it was. Another repair would leave it too.
const OLDER_TRANSCRIPT: &str = "older_transcript";
const RECORDING_UNUSABLE: &str = "recording_unusable";
const SAMPLES_UNUSABLE: &str = "samples_unusable";

/// How a turn ended: `Some` names why it left something as it was, and an error stops
/// the attempt.
type Turn = Result<Option<&'static str>, String>;

fn journal_identity(journal_root: &Path) -> Result<ObjectIdentity, String> {
    JournalRoot::open(journal_root)
        .map(|root| root.identity())
        .map_err(|e| e.to_string())
}

fn mint_repair_operation_id() -> String {
    format!("repair_{}", Timestamp::now().as_millisecond())
}

/// Execute repair or survey based on request.
pub fn start_repair(journal_root: &Path, request: StartRepairRequest) -> Result<Value, String> {
    if !request.commit {
        let inv = survey_repair_inventory(journal_root)?;
        return Ok(serde_json::json!({
            "mode": "dry_run",
            "complete": inv.complete,
            "clean": inv.clean,
            "entities": inv.entities,
            "planned_removals": inv.planned_removals,
            "planned_segments": inv.planned_segments,
            "gaps": inv.gaps,
            "collision_groups": inv.collision_groups,
            "summary": inv.summary,
        }));
    }

    let operation_id = request
        .operation_id
        .unwrap_or_else(mint_repair_operation_id);

    execute_repair_commit(
        journal_root,
        &operation_id,
        false,
        request.now_ms,
        &mut |_| {},
    )
}

/// Start a repair and return as soon as its attempt is accepted or refused.
///
/// A committed attempt keeps writing on its own thread after this returns, so a caller
/// never waits on the whole journal; it follows the operation through `query_repair_status`.
pub fn launch_repair(
    journal_root: &Path,
    request: StartRepairRequest,
) -> Result<RepairLaunch, String> {
    if !request.commit {
        return start_repair(journal_root, request).map(RepairLaunch::Finished);
    }
    let operation_id = request
        .operation_id
        .unwrap_or_else(mint_repair_operation_id);
    launch_attempt(journal_root, operation_id, false, request.now_ms)
}

/// Resume a repair and return as soon as its new attempt is accepted or refused.
pub fn launch_repair_resume(
    journal_root: &Path,
    operation_id: &str,
    now_ms: i64,
) -> Result<RepairLaunch, String> {
    launch_attempt(journal_root, operation_id.to_owned(), true, now_ms)
}

fn launch_attempt(
    journal_root: &Path,
    operation_id: String,
    is_resume: bool,
    now_ms: i64,
) -> Result<RepairLaunch, String> {
    let (sender, receiver) = mpsc::channel();
    let accepted = sender.clone();
    let root = journal_root.to_path_buf();
    std::thread::Builder::new()
        .name("speaker-repair".to_owned())
        .spawn(move || {
            let mut was_accepted = false;
            let mut on_accepted = |value: Value| {
                was_accepted = true;
                let _ = accepted.send(Ok(RepairLaunch::Running(value)));
            };
            let result =
                execute_repair_commit(&root, &operation_id, is_resume, now_ms, &mut on_accepted);
            // After acceptance the caller has its answer, so an error here has no reader but the log.
            if let Err(error) = &result
                && was_accepted
            {
                log::error!("speaker repair {operation_id} stopped: {error}");
            }
            let _ = sender.send(result.map(RepairLaunch::Finished));
        })
        .map_err(|e| format!("failed to start the speaker repair thread: {e}"))?;
    receiver
        .recv()
        .map_err(|_| "the speaker repair thread stopped before reporting".to_owned())?
}

/// Query repair status for an operation ID.
pub fn query_repair_status(journal_root: &Path, operation_id: &str) -> Result<Value, String> {
    let journal = journal_identity(journal_root)?;
    let (is_active, state) = RUNNING.read(journal, operation_id, |is_active| {
        (is_active, fold_repair_operation(journal_root, operation_id))
    });
    let state = state
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("operation '{operation_id}' not found in ledger"))?;

    let status = if state.is_completed {
        "completed"
    } else if is_active {
        "running"
    } else if state.latest_failure.is_some() {
        "failed"
    } else {
        "interrupted"
    };

    Ok(serde_json::json!({
        "operation_id": operation_id,
        "status": status,
        "is_active": is_active,
        "is_accepted": state.is_accepted,
        "is_completed": state.is_completed,
        "latest_attempt_id": state.latest_attempt_id,
        "planned_segments_count": state.prepared.as_ref().map(Vec::len),
        "checkpointed_count": state.checkpointed_segments.len(),
        "latest_failure": state.latest_failure,
        "summary": state.summary,
    }))
}

fn now() -> String {
    solstone_core_time::utc_rfc3339(Timestamp::now())
}

/// Hold the entity trust lock with no merge left half done: one that stopped part way
/// captured the files a repair rewrites, and could no longer be settled after.
fn hold_people(journal_root: &Path) -> Result<EntityTrustLock, String> {
    let trust = hold_entity_trust_lock(journal_root)
        .map_err(|e| format!("failed to acquire entity trust lock: {e}"))?;
    recover_interrupted_entity_merge(journal_root)?;
    Ok(trust)
}

/// Names can be told: the journal knows its owner and, if they ever saved a voice, it can
/// be read. A repair without them would clear every name it came to.
fn check_owner(journal_root: &Path) -> Result<(), String> {
    let OwnerAdmission::Admitted(owner) = admitted_owner_id(journal_root) else {
        return Err(OWNER_IDENTITY_INVALID_REASON.to_owned());
    };
    match load_centroid_of_admitted_owner(journal_root, &owner) {
        Ok(Some(_)) => Ok(()),
        _ if owner_voice_absent(journal_root) => Ok(()),
        _ => Err(OWNER_VOICE_UNREADABLE_REASON.to_owned()),
    }
}

/// Survey while nobody can add, rename, merge or delete a person, or delete a
/// recording: a gap found here is in the journal, not a sign of it changing.
fn survey_held(journal_root: &Path) -> Result<RepairInventory, String> {
    let _trust = hold_people(journal_root)?;
    let inventory = survey_repair_inventory(journal_root);
    #[cfg(test)]
    crate::long_job::test_control::look();
    inventory
}

/// Run one repair attempt. `on_accepted` is told once an attempt has started, before the
/// first write; a request that ends earlier (refused, nothing to do) never calls it.
///
/// The execution lock is held throughout. The entity trust lock is held only for each
/// survey and for one person's or one recording's turn, so anyone can write in between
/// and every turn looks again at what it is about to change. A person or recording that
/// can't be repaired is left as it is and counted with the reason. A lock, log or write that
/// fails stops the attempt, as does an owner who can't be told; it can be resumed.
fn execute_repair_commit(
    journal_root: &Path,
    operation_id: &str,
    is_resume: bool,
    now_ms: i64,
    on_accepted: &mut dyn FnMut(Value),
) -> Result<Value, String> {
    // Outlives the execution lock, so once an operation reads as stopped it can be resumed.
    let _running = RUNNING
        .claim(journal_identity(journal_root)?, operation_id)
        .ok_or_else(|| format!("speaker repair {operation_id} is already running"))?;
    let _exec_lock = acquire_repair_lock(journal_root)
        .map_err(|e| format!("failed to acquire speaker repair execution lock: {e}"))?;

    let prior = fold_repair_operation(journal_root, operation_id).map_err(|e| e.to_string())?;
    if let Some(state) = &prior
        && state.is_completed
    {
        return Ok(json!({
            "operation_id": operation_id,
            "status": "completed",
            "summary": state.summary,
        }));
    }
    let is_new = prior.is_none();
    let prior = prior.unwrap_or_default();

    let inventory = survey_held(journal_root)?;
    let attempt_id = format!("attempt_{}", Timestamp::now().as_millisecond());
    let failed = |stage: &str, detail: &str| {
        let row = RepairEvent::AttemptFailed {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: operation_id.to_owned(),
            attempt_id: attempt_id.clone(),
            stage: stage.to_owned(),
            detail: detail.to_owned(),
            retryable: true,
            timestamp: now(),
        };
        if let Err(error) = append_repair_event(journal_root, &row) {
            log::error!("speaker repair {operation_id} could not record its failure: {error}");
        }
    };

    if !inventory.complete {
        if is_resume || prior.is_accepted {
            failed("re_inventory", "re-inventory incomplete with gaps");
        }
        return Err(format!(
            "refusing repair: journal inventory is incomplete ({} gaps found)",
            inventory.gaps.len()
        ));
    }

    // Nothing to repair on a new commit: a no-op that leaves no trace.
    let nothing_planned =
        inventory.planned_removals.is_empty() && inventory.planned_segments.is_empty();
    if !is_resume && is_new && nothing_planned {
        return Ok(json!({
            "operation_id": operation_id,
            "status": "completed",
            "summary": {
                "complete": true,
                "clean": inventory.clean,
                "message": "no repairable contamination found",
            }
        }));
    }

    // Before anything is removed: a repair that can't finish doesn't start.
    if !nothing_planned && let Err(reason) = check_owner(journal_root) {
        if is_resume || prior.is_accepted {
            failed("owner", &reason);
        }
        return Err(format!("refusing repair: {reason}"));
    }

    if !prior.is_accepted {
        append_repair_event(
            journal_root,
            &RepairEvent::Accepted {
                schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
                operation_id: operation_id.to_owned(),
                timestamp: now(),
            },
        )
        .map_err(|e| e.to_string())?;
    }
    append_repair_event(
        journal_root,
        &RepairEvent::AttemptStarted {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: operation_id.to_owned(),
            attempt_id: attempt_id.clone(),
            timestamp: now(),
        },
    )
    .map_err(|e| e.to_string())?;

    on_accepted(json!({
        "operation_id": operation_id,
        "attempt_id": attempt_id,
        "status": "running",
        "planned_removals_count": inventory.planned_removals.len(),
        "planned_segments_count": inventory.planned_segments.len(),
    }));

    let attempt = Attempt {
        journal_root,
        operation_id,
        attempt_id: &attempt_id,
        surveyed: inventory
            .entities
            .iter()
            .map(|entity| (entity.entity_id.as_str(), entity))
            .collect(),
        earlier_intents: &prior.latest_intents,
        now_ms,
    };
    // The one place a stopped attempt is written down, so the ledger never shows it as
    // one that is still going.
    attempt
        .run(&inventory)
        .inspect_err(|detail| failed("execution", detail))
}

/// One attempt's fixed facts, for its turns.
struct Attempt<'a> {
    journal_root: &'a Path,
    operation_id: &'a str,
    attempt_id: &'a str,
    /// The entities the survey found, by id.
    surveyed: HashMap<&'a str, &'a EntityInventoryItem>,
    /// What earlier attempts of this operation last meant to write, by recording.
    earlier_intents: &'a BTreeMap<SegmentTupleKey, String>,
    now_ms: i64,
}

impl Attempt<'_> {
    fn run(&self, inventory: &RepairInventory) -> Result<Value, String> {
        let mut left_alone = BTreeMap::<&str, usize>::new();
        for removal in &inventory.planned_removals {
            if let Some(reason) = self.remove_samples(removal)? {
                *left_alone.entry(reason).or_default() += 1;
            }
            let_others_in();
        }

        self.append(RepairEvent::Prepared {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: self.operation_id.to_owned(),
            attempt_id: self.attempt_id.to_owned(),
            planned_segments: inventory
                .planned_segments
                .iter()
                .map(|seg| PreparedSegmentSnapshot {
                    day: seg.day.clone(),
                    stream_layout: seg.stream_layout,
                    stream: seg.stream.clone(),
                    segment_name: seg.segment_name.clone(),
                    label_sha256: seg.current_label_sha256.clone(),
                    corrections_sha256: seg.current_corrections_sha256.clone(),
                })
                .collect(),
            timestamp: now(),
        })?;

        for plan in &inventory.planned_segments {
            if let Some(reason) = self.repair_recording(plan)? {
                *left_alone.entry(reason).or_default() += 1;
            }
            let_others_in();
        }

        // What is left, or turned up while this ran, is counted here; another repair takes it.
        let left = survey_held(self.journal_root)?;
        let summary = json!({
            "complete": left.complete,
            "clean": left.clean,
            "planned_removals_count": left.planned_removals.len(),
            "planned_segments_count": left.planned_segments.len(),
            "left_alone": left_alone,
        });
        self.append(RepairEvent::Completed {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: self.operation_id.to_owned(),
            attempt_id: self.attempt_id.to_owned(),
            summary: summary.clone(),
            timestamp: now(),
        })?;
        Ok(json!({
            "operation_id": self.operation_id,
            "status": "completed",
            "summary": summary,
        }))
    }

    fn append(&self, event: RepairEvent) -> Result<(), String> {
        append_repair_event(self.journal_root, &event).map_err(|e| e.to_string())
    }

    /// One person's turn: take every sample out of a folder that still isn't a person's.
    fn remove_samples(&self, removal: &EntityVoiceprintRemovalPlan) -> Turn {
        let _trust = hold_people(self.journal_root)?;
        check_owner(self.journal_root)?;
        #[cfg(test)]
        let _slow = crate::long_job::test_control::hold_slow_turn(self.journal_root);
        let Some(entity) = scan_entity_dir(self.journal_root, &removal.entity_dir, &mut Vec::new())
        else {
            return Ok(None);
        };
        if entity.effective_id != removal.entity_id
            || entity.classification != EntityClassification::RepairableNonPerson
        {
            return Ok(None);
        }
        // The rows just read, by key alone: two of them can be the same.
        let samples = entity
            .voiceprint_keys
            .into_iter()
            .map(|key| VoiceprintRemoval {
                key,
                expected_metadata: None,
            })
            .collect::<Vec<_>>();
        let dir = &removal.entity_dir;
        let removed =
            try_load_entity_voiceprints_in_dir(self.journal_root, dir).and_then(|archive| {
                let encoder = archive
                    .and_then(|archive| archive.envelope.encoder)
                    .unwrap_or_else(unresolved_encoder);
                remove_voiceprints_by_key_in_dir(self.journal_root, dir, &samples, &encoder)
            });
        match removed {
            Ok(_) => Ok(None),
            Err(error) if samples_unusable(&error) => {
                self.leave(&removal.entity_id, SAMPLES_UNUSABLE, &error)
            }
            Err(error) => Err(error.to_string()),
        }
    }

    /// Leave something as it is, and note which and why.
    fn leave(&self, what: &str, reason: &'static str, why: &dyn std::fmt::Display) -> Turn {
        let operation_id = self.operation_id;
        log::warn!("speaker repair {operation_id} left {what} alone ({reason}): {why}");
        Ok(Some(reason))
    }

    /// One recording's turn: relabel it as it is now, or leave it when it is gone or no
    /// longer needs it.
    fn repair_recording(&self, plan: &SegmentRepairPlan) -> Turn {
        // Trust, then corrections, then labels.
        let _trust = hold_people(self.journal_root)?;
        #[cfg(test)]
        let _slow = crate::long_job::test_control::hold_slow_turn(self.journal_root);

        // The owner can delete a recording between turns, and taking a lock inside it would
        // put its folder back. Trust is held, so one that is live here stays live.
        let Some(segment_dir) = resolve_exact(
            self.journal_root,
            &plan.day,
            &plan.stream,
            &plan.segment_name,
            plan.stream_layout,
        )
        .map_err(|e| e.to_string())?
        else {
            return Ok(None);
        };
        let label_p = labels_path(&segment_dir);
        let corr_p = corrections_path(&segment_dir);
        if !matches!(
            owner_deletion_state(&segment_dir),
            Ok(OwnerDeletionState::Live)
        ) || !label_p.is_file()
        {
            return Ok(None);
        }

        let _corr_lock = hold_lock(&corr_p, LockOptions::default()).map_err(|e| e.to_string())?;
        let label_lock = hold_lock(&label_p, LockOptions::default()).map_err(|e| e.to_string())?;

        let label_bytes = fs::read(&label_p).map_err(|e| e.to_string())?;
        let label_sha256 = compute_bytes_sha256(&label_bytes);
        let corrections_sha256 = compute_file_sha256(&corr_p).map_err(|e| e.to_string())?;
        // A file damaged since the survey holds no rows to repair, and is a gap to the last one.
        let labels = serde_json::from_slice::<Value>(&label_bytes).unwrap_or_default();
        let Some(rows) = labels.get("labels").and_then(Value::as_array) else {
            return Ok(None);
        };
        let class_now = |id: &str| {
            let seen = self.surveyed.get(id)?;
            classify_entity_now(self.journal_root, &seen.directory, id, seen.classification)
        };
        if contaminated_speakers(rows, class_now).is_empty() {
            return Ok(None);
        }

        let recording = format!("{}/{}/{}", plan.day, plan.stream, plan.segment_name);
        let unusable =
            |why: &dyn std::fmt::Display| self.leave(&recording, RECORDING_UNUSABLE, why);
        let corrections = match read_corrections(&segment_dir) {
            Ok(corrections) => corrections,
            Err(error) => return unusable(&error),
        };
        // With no voice to go by the names go, and the owner's answers stay with the
        // transcript they were given to, as the catch-up leaves them.
        let answered =
            !corrections.is_empty() || rows.iter().filter_map(Value::as_object).any(is_user_label);
        let nobody = || {
            let kept = ["source", "source_sha256"]
                .into_iter()
                .filter(|_| answered)
                .filter_map(|field| Some((field.to_owned(), labels.get(field)?.clone())));
            (Vec::new(), kept.collect::<Map<_, _>>())
        };
        let (fresh_labels, metadata) = match resolve(
            self.journal_root,
            &plan.day,
            &plan.stream,
            &plan.segment_name,
            plan.stream_layout,
            true,
            self.now_ms,
        ) {
            Ok(ResolveOutcome::Resolved(output)) => (labels_json(&output), metadata_json(&output)),
            Ok(ResolveOutcome::SegmentMissing) => return Ok(None),
            Ok(ResolveOutcome::IdentityInvalid) => {
                return Err(OWNER_IDENTITY_INVALID_REASON.to_owned());
            }
            Ok(ResolveOutcome::NoOwnerCentroid) if !owner_voice_absent(self.journal_root) => {
                return Err(OWNER_VOICE_UNREADABLE_REASON.to_owned());
            }
            // Empty when the voice data holds no lines, and when it can't be read.
            Ok(ResolveOutcome::Empty {
                source: Some(source),
            }) => match load_embeddings_file(&segment_dir.join(format!("{source}.npz"))) {
                Ok(Some(_)) => nobody(),
                Ok(None) => return unusable(&"its voice data lacks the voices or their lines"),
                Err(error) => return unusable(&error),
            },
            Ok(_) => nobody(),
            // About this recording. Anything else would be the same for every other one.
            Err(
                error @ (ResolveError::Transcript(_)
                | ResolveError::Io { .. }
                | ResolveError::Resolution(
                    EntityResolutionError::ResolvedChoiceEntityAbsent { .. },
                )),
            ) => return unusable(&error),
            Err(error) => return Err(error.to_string()),
        };
        let payload = match build_repaired_label_payload(
            labels.as_object(),
            corrections,
            fresh_labels,
            &metadata,
        ) {
            Ok(payload) => payload,
            Err(error @ LabelsError::PublicationRefused(_)) => {
                return self.leave(&recording, OLDER_TRANSCRIPT, &error);
            }
            Err(error) => return unusable(&error),
        };
        let mut payload_bytes = write_python_compatible_json(&payload, 2)
            .map_err(|e| e.to_string())?
            .into_bytes();
        payload_bytes.push(b'\n');
        let payload_sha256 = compute_bytes_sha256(&payload_bytes);

        let intent_id = format!("{}_seg_{}_{}", self.attempt_id, plan.day, plan.segment_name);
        let key = SegmentTupleKey::new(
            &plan.day,
            plan.stream_layout,
            &plan.stream,
            &plan.segment_name,
        );
        self.append(RepairEvent::WriteIntent {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: self.operation_id.to_owned(),
            attempt_id: self.attempt_id.to_owned(),
            intent_id: intent_id.clone(),
            supersedes_intent_id: self.earlier_intents.get(&key).cloned(),
            day: plan.day.clone(),
            stream_layout: plan.stream_layout,
            stream: plan.stream.clone(),
            segment_name: plan.segment_name.clone(),
            expected_current_label_sha256: label_sha256.clone(),
            expected_corrections_sha256: corrections_sha256.clone(),
            intended_payload_sha256: payload_sha256.clone(),
            intended_payload: payload.clone(),
            timestamp: now(),
        })?;
        replace_labels_if_current_hash_matches_locked(
            &segment_dir,
            &label_sha256,
            &corrections_sha256,
            &payload,
            &payload_sha256,
            &label_lock,
        )
        .map_err(|e| e.to_string())?;
        self.append(RepairEvent::Checkpoint {
            schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
            operation_id: self.operation_id.to_owned(),
            attempt_id: self.attempt_id.to_owned(),
            intent_id,
            day: plan.day.clone(),
            stream_layout: plan.stream_layout,
            stream: plan.stream.clone(),
            segment_name: plan.segment_name.clone(),
            timestamp: now(),
        })?;
        Ok(None)
    }
}

#[cfg(test)]
#[path = "repair_turns_tests.rs"]
mod turns_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repair_operations::ledger_path;
    use solstone_core_journal_io::SegmentLayout;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::tempdir;

    fn make_owner(root: &Path, id: &str) {
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        let entity_json = serde_json::json!({
            "id": id,
            "type": "Person",
            "blocked": false,
            "is_principal": true,
            "names": [id],
            "display_name": id
        });
        fs::write(
            dir.join("entity.json"),
            serde_json::to_vec_pretty(&entity_json).unwrap(),
        )
        .unwrap();

        // Write owner centroid
        let mut voice = vec![0u8; 256 * 4];
        voice[..4].copy_from_slice(&1f32.to_le_bytes());
        let centroid_npy = solstone_core_npy::write_npy("<f4", "(256,)", &voice);
        let thresh_npy = solstone_core_npy::write_npy("<f4", "()", &0.43f32.to_le_bytes());
        let cluster_npy = solstone_core_npy::write_npy("<i4", "()", &1i32.to_le_bytes());
        let mut zip_bytes = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_bytes));
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("centroid.npy", options).unwrap();
            std::io::Write::write_all(&mut zip, &centroid_npy).unwrap();
            zip.start_file("threshold.npy", options).unwrap();
            std::io::Write::write_all(&mut zip, &thresh_npy).unwrap();
            zip.start_file("cluster_size.npy", options).unwrap();
            std::io::Write::write_all(&mut zip, &cluster_npy).unwrap();
            zip.finish().unwrap();
        }
        fs::write(dir.join("owner_centroid.npz"), &zip_bytes).unwrap();
    }

    fn make_non_person_with_vp(root: &Path, id: &str, entity_type: &str, key: &str) {
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        let entity_json = serde_json::json!({
            "id": id,
            "type": entity_type,
            "blocked": false,
            "is_principal": false,
            "names": [id],
            "display_name": id
        });
        fs::write(
            dir.join("entity.json"),
            serde_json::to_vec_pretty(&entity_json).unwrap(),
        )
        .unwrap();

        let items = vec![solstone_core_entity::VoiceprintItem {
            embedding: vec![1.0; 256],
            metadata: serde_json::json!({
                "day": "20260101",
                "segment_key": key,
                "source": "audio",
                "sentence_id": 1,
            }),
        }];
        let encoder = solstone_core_entity::EncoderIdentity {
            id: "test".to_string(),
            sha256: "0".repeat(64),
            width: 256,
        };
        solstone_core_entity::save_voiceprints_batch(root, id, &items, &encoder).unwrap();
    }

    fn make_segment_with_labels(
        root: &Path,
        day: &str,
        segment_name: &str,
        labels_val: Value,
    ) -> PathBuf {
        let seg_dir = root.join("chronicle").join(day).join(segment_name);
        let talents_dir = seg_dir.join("talents");
        fs::create_dir_all(&talents_dir).unwrap();

        let mut bytes = write_python_compatible_json(&labels_val, 2)
            .unwrap()
            .into_bytes();
        bytes.push(b'\n');
        fs::write(talents_dir.join("speaker_labels.json"), bytes).unwrap();
        seg_dir
    }

    #[test]
    fn test_repair_dry_run_and_commit_happy_path() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");

        let initial_labels = serde_json::json!({
            "labels": [
                {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]
        });
        make_segment_with_labels(root, "20260101", "120000_300", initial_labels);

        // 1. Dry run
        let req_dry = StartRepairRequest {
            operation_id: None,
            commit: false,
            now_ms: 1000,
        };
        let dry_res = start_repair(root, req_dry).unwrap();
        assert_eq!(dry_res["mode"], "dry_run");
        assert_eq!(dry_res["complete"], true);
        assert_eq!(dry_res["clean"], false);
        assert_eq!(dry_res["planned_removals"].as_array().unwrap().len(), 1);
        assert_eq!(dry_res["planned_segments"].as_array().unwrap().len(), 1);

        // Ensure ledger is untouched in dry run
        assert!(!ledger_path(root).exists());

        // Check owner centroid hash before commit
        let owner_centroid_before =
            fs::read(root.join("entities/owner_user/owner_centroid.npz")).unwrap();
        let owner_centroid_sha_before = compute_bytes_sha256(&owner_centroid_before);

        // 2. Commit
        let req_commit = StartRepairRequest {
            operation_id: Some("op_test_1".to_owned()),
            commit: true,
            now_ms: 1000,
        };
        let commit_res = start_repair(root, req_commit).unwrap();
        assert_eq!(commit_res["status"], "completed");
        assert_eq!(commit_res["summary"]["complete"], true);

        // Verify owner centroid was NOT touched
        let owner_centroid_after =
            fs::read(root.join("entities/owner_user/owner_centroid.npz")).unwrap();
        let owner_centroid_sha_after = compute_bytes_sha256(&owner_centroid_after);
        assert_eq!(owner_centroid_sha_before, owner_centroid_sha_after);

        // Verify non-Person voiceprint was removed
        let vp = try_load_entity_voiceprints_in_dir(root, "coffee_shop").unwrap();
        if let Some(archive) = vp {
            assert_eq!(archive.metadata.len(), 0);
        }

        // Verify ledger was written with proper events
        let ledger = crate::repair_operations::load_repair_ledger(root).unwrap();
        assert!(
            ledger
                .iter()
                .any(|e| matches!(e, RepairEvent::Accepted { .. }))
        );
        assert!(
            ledger
                .iter()
                .any(|e| matches!(e, RepairEvent::Completed { .. }))
        );

        // 3. Re-run repair -> should be no-op complete
        let req_rerun = StartRepairRequest {
            operation_id: Some("op_test_2".to_owned()),
            commit: true,
            now_ms: 2000,
        };
        let rerun_res = start_repair(root, req_rerun).unwrap();
        assert_eq!(rerun_res["status"], "completed");
    }

    #[test]
    fn test_repair_refusal_on_gap() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");

        // Labels that can't be read might name anyone.
        let segment = make_segment_with_labels(
            root,
            "20260101",
            "120000_300",
            serde_json::json!({"labels": []}),
        );
        fs::write(segment.join("talents/speaker_labels.json"), "{").unwrap();

        let req_commit = StartRepairRequest {
            operation_id: Some("op_gap_1".to_owned()),
            commit: true,
            now_ms: 1000,
        };
        let err = start_repair(root, req_commit).unwrap_err();
        assert!(err.contains("refusing repair: journal inventory is incomplete"));

        // Ledger must NOT contain accepted event
        assert!(!ledger_path(root).exists());
    }

    /// Deleting someone leaves their name on old labels. A repair runs past
    /// them: it touches no recording but the ones it repairs, and there it
    /// keeps the names the owner gave.
    #[test]
    fn a_repair_runs_past_labels_naming_someone_deleted() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");
        let entity = serde_json::json!({"id": "ada", "name": "Ada Lane", "type": "Person"});
        fs::create_dir_all(root.join("entities/ada")).unwrap();
        fs::write(root.join("entities/ada/entity.json"), entity.to_string()).unwrap();
        let repaired = make_segment_with_labels(
            root,
            "20260101",
            "120000_300",
            serde_json::json!({"labels": [
                {"sentence_id": 1, "speaker": "ada", "method": "user_assigned", "confidence": "high"},
                {"sentence_id": 2, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]}),
        );
        let other = make_segment_with_labels(
            root,
            "20260101",
            "130000_300",
            serde_json::json!({"labels": [
                {"sentence_id": 1, "speaker": "ada", "method": "acoustic", "confidence": "high"}
            ]}),
        );
        let labels =
            |segment: &Path| fs::read(segment.join("talents/speaker_labels.json")).unwrap();
        let before = labels(&other);
        solstone_core_facets::delete_journal_entity(root, "ada").unwrap();
        assert!(!root.join("entities/ada").exists());
        assert_eq!(labels(&other), before, "a delete leaves the name");

        let request = StartRepairRequest {
            operation_id: Some("op_deleted_1".to_owned()),
            commit: true,
            now_ms: 1000,
        };
        let done = start_repair(root, request).unwrap();
        assert_eq!(done["status"], "completed", "{done}");
        assert!(!root.join("entities/coffee_shop/voiceprints.npz").exists());
        assert_eq!(labels(&other), before);
        let payload: Value = serde_json::from_slice(&labels(&repaired)).unwrap();
        let rows = payload["labels"].as_array().unwrap();
        let named = rows
            .iter()
            .map(|row| row["speaker"].as_str())
            .collect::<Vec<_>>();
        assert!(named.contains(&Some("ada")), "{payload}");
        assert!(!named.contains(&Some("coffee_shop")), "{payload}");
    }

    fn collect_all_files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files = Vec::new();
        fn visit(dir: &Path, root: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        visit(&path, root, files);
                    } else if path.is_file() {
                        let rel = path.strip_prefix(root).unwrap().to_path_buf();
                        if !rel.starts_with("health/locks")
                            && !rel.to_string_lossy().ends_with(".lock")
                            && let Ok(b) = fs::read(&path)
                        {
                            files.push((rel, b));
                        }
                    }
                }
            }
        }
        visit(root, root, &mut files);
        files.sort_by(|a, b| a.0.cmp(&b.0));
        files
    }

    #[test]
    fn test_twins_direct_and_named_isolation() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "093000_300");

        let labels = serde_json::json!({
            "labels": [
                {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]
        });

        // 1. Direct segment: chronicle/20260101/093000_300
        make_segment_with_labels(root, "20260101", "093000_300", labels.clone());

        // 2. Named stream segment twin A: chronicle/20260101/mic/093000_300_a
        let twin_a = root.join("chronicle/20260101/mic/093000_300_a/talents");
        fs::create_dir_all(&twin_a).unwrap();
        let mut ba = write_python_compatible_json(&labels, 2)
            .unwrap()
            .into_bytes();
        ba.push(b'\n');
        fs::write(twin_a.join("speaker_labels.json"), &ba).unwrap();

        // 3. Named stream segment twin B: chronicle/20260101/mic/093000_300_b
        let twin_b = root.join("chronicle/20260101/mic/093000_300_b/talents");
        fs::create_dir_all(&twin_b).unwrap();
        let mut bb = write_python_compatible_json(&labels, 2)
            .unwrap()
            .into_bytes();
        bb.push(b'\n');
        fs::write(twin_b.join("speaker_labels.json"), &bb).unwrap();

        // An earlier attempt got as far as twin A, and it needs repair again
        let op_id = "op_twins_resume";
        append_repair_event(
            root,
            &RepairEvent::Accepted {
                schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
                operation_id: op_id.to_owned(),
                timestamp: solstone_core_time::utc_rfc3339(Timestamp::now()),
            },
        )
        .unwrap();

        append_repair_event(
            root,
            &RepairEvent::AttemptStarted {
                schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
                operation_id: op_id.to_owned(),
                attempt_id: "att_prev".to_owned(),
                timestamp: solstone_core_time::utc_rfc3339(Timestamp::now()),
            },
        )
        .unwrap();

        append_repair_event(
            root,
            &RepairEvent::Checkpoint {
                schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
                operation_id: op_id.to_owned(),
                attempt_id: "att_prev".to_owned(),
                intent_id: "intent_a".to_owned(),
                day: "20260101".to_owned(),
                stream_layout: SegmentLayout::Named,
                stream: "mic".to_owned(),
                segment_name: "093000_300_a".to_owned(),
                timestamp: solstone_core_time::utc_rfc3339(Timestamp::now()),
            },
        )
        .unwrap();

        let res = execute_repair_commit(root, op_id, true, 1000, &mut |_| {}).unwrap();
        assert_eq!(res["status"], "completed");
        assert_eq!(res["summary"]["clean"], true);

        // Each twin is its own recording
        let ledger = crate::repair_operations::load_repair_ledger(root).unwrap();
        let checkpoints: Vec<_> = ledger
            .iter()
            .filter_map(|e| match e {
                RepairEvent::Checkpoint {
                    segment_name,
                    stream_layout,
                    ..
                } => Some((segment_name.clone(), *stream_layout)),
                _ => None,
            })
            .collect();

        assert!(checkpoints.contains(&("093000_300_a".to_owned(), SegmentLayout::Named)));
        assert!(checkpoints.contains(&("093000_300_b".to_owned(), SegmentLayout::Named)));
        assert!(checkpoints.contains(&("093000_300".to_owned(), SegmentLayout::Direct)));
    }

    #[test]
    fn test_tree_comparison_and_no_sidecar_pollution() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");

        let initial_labels = serde_json::json!({
            "labels": [
                {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]
        });
        make_segment_with_labels(root, "20260101", "120000_300", initial_labels);

        let files_before = collect_all_files(root);

        let req_commit = StartRepairRequest {
            operation_id: Some("op_tree_check".to_owned()),
            commit: true,
            now_ms: 1000,
        };
        let res = start_repair(root, req_commit).unwrap();
        assert_eq!(res["status"], "completed");

        let files_after = collect_all_files(root);

        for (rel, bytes_after) in &files_after {
            let rel_str = rel.to_string_lossy();
            let before_match = files_before.iter().find(|(b_rel, _)| b_rel == rel);

            if let Some((_, bytes_before)) = before_match {
                if bytes_before != bytes_after {
                    // Allowed modified files: planned NP voiceprints, speaker_labels.json, repair-operations.jsonl
                    let allowed = rel.as_path()
                        == Path::new("entities/coffee_shop/voiceprints.npz")
                        || rel_str.ends_with("speaker_labels.json")
                        || rel.as_path() == Path::new("speakers/repair-operations.jsonl");
                    assert!(allowed, "Unexpected modification to file: {}", rel_str);
                }
            } else {
                // Allowed new files: repair-operations.jsonl
                let allowed = rel.as_path() == Path::new("speakers/repair-operations.jsonl");
                assert!(allowed, "Unexpected new file created: {}", rel_str);
            }
        }

        // Verify ambiguities.jsonl does not exist or was untouched
        assert!(!root.join("entities/ambiguities.jsonl").exists());
    }

    #[test]
    fn test_second_commit_is_noop() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");

        let initial_labels = serde_json::json!({
            "labels": [
                {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]
        });
        make_segment_with_labels(root, "20260101", "120000_300", initial_labels);

        // First commit
        let res1 = start_repair(
            root,
            StartRepairRequest {
                operation_id: Some("op_first".to_owned()),
                commit: true,
                now_ms: 1000,
            },
        )
        .unwrap();
        assert_eq!(res1["status"], "completed");

        let ledger_bytes_1 = fs::read(ledger_path(root)).unwrap();

        // Second commit with new operation ID
        let res2 = start_repair(
            root,
            StartRepairRequest {
                operation_id: Some("op_second".to_owned()),
                commit: true,
                now_ms: 2000,
            },
        )
        .unwrap();
        assert_eq!(res2["status"], "completed");

        // Ledger must be byte-identical: no new accepted/events appended
        let ledger_bytes_2 = fs::read(ledger_path(root)).unwrap();
        assert_eq!(ledger_bytes_1, ledger_bytes_2);
    }

    #[test]
    fn test_prepare_after_cleanup_failure_stage() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");

        let initial_labels = serde_json::json!({
            "labels": [
                {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
            ]
        });
        make_segment_with_labels(root, "20260101", "120000_300", initial_labels);

        // Pre-create an accepted event and corrupted entity directory before resume to trigger failure before Prepared
        let op_id = "op_pre_prepare_fail";
        append_repair_event(
            root,
            &RepairEvent::Accepted {
                schema_version: REPAIR_OPERATION_SCHEMA_VERSION,
                operation_id: op_id.to_owned(),
                timestamp: solstone_core_time::utc_rfc3339(Timestamp::now()),
            },
        )
        .unwrap();

        // Corrupt coffee_shop directory so inventory survey under trust detects gap
        fs::write(root.join("entities/coffee_shop/entity.json"), b"corrupt {").unwrap();

        let resume_res = execute_repair_commit(root, op_id, true, 1000, &mut |_| {});
        assert!(resume_res.is_err());

        let ledger = crate::repair_operations::load_repair_ledger(root).unwrap();
        assert!(ledger.iter().any(|e| match e {
            RepairEvent::AttemptFailed { stage, .. } => stage == "re_inventory",
            _ => false,
        }));
        // Verify NO Prepared event was appended
        assert!(
            !ledger
                .iter()
                .any(|e| matches!(e, RepairEvent::Prepared { .. }))
        );
    }

    #[test]
    fn launch_on_a_clean_journal_finishes_without_an_attempt() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        make_owner(root, "owner_user");

        let launch = launch_repair(
            root,
            StartRepairRequest {
                operation_id: Some("op_clean".to_owned()),
                commit: true,
                now_ms: 1000,
            },
        )
        .unwrap();
        let RepairLaunch::Finished(value) = launch else {
            panic!("a clean journal starts no attempt");
        };
        assert_eq!(value["status"], "completed");
        assert!(!ledger_path(root).exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn launch_returns_while_the_attempt_runs_and_status_follows_it_to_completion() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        make_owner(root, "owner_user");
        make_non_person_with_vp(root, "coffee_shop", "Place", "120000_300");
        make_segment_with_labels(
            root,
            "20260101",
            "120000_300",
            serde_json::json!({
                "labels": [
                    {"sentence_id": 1, "speaker": "coffee_shop", "method": "acoustic", "confidence": "high"}
                ]
            }),
        );

        let launch = launch_repair(
            root,
            StartRepairRequest {
                operation_id: Some("op_launch".to_owned()),
                commit: true,
                now_ms: 1000,
            },
        )
        .unwrap();
        let RepairLaunch::Running(value) = launch else {
            panic!("a contaminated journal starts an attempt");
        };
        assert_eq!(value["operation_id"], "op_launch");
        assert_eq!(value["planned_segments_count"], 1);

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let status = loop {
            let status = query_repair_status(root, "op_launch").unwrap();
            if status["status"] != "running" || std::time::Instant::now() > deadline {
                break status;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(status["status"], "completed");
        assert_eq!(status["checkpointed_count"], 1);
        assert_eq!(status["summary"]["clean"], true);
    }
}

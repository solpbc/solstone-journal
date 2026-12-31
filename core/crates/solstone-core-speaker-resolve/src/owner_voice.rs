// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner-voice setup lifecycle.
//!
//! The setup state lives in the `voiceprint` member of
//! `awareness/current.json`. A saved voice is `owner_centroid.npz`; a voice
//! waiting for review is `awareness/owner_candidate.npz`. This module saves,
//! rejects and undoes a voice, runs the scheduled look for one, and follows
//! the update of past speaker labels that saving or undoing a voice starts.
//!
//! The past-label update is the ordinary speaker backfill with reattribution
//! and without voiceprint accumulation: it rewrites speaker labels only, and
//! labels the owner set by hand stay.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};
use solstone_core_time::utc_rfc3339;

use crate::backfill_coordinator::{
    StartBackfillRequest, backfill_status, run_backfill_blocking_checked, start_backfill,
};
use crate::backfill_operations::BackfillStatusKind;
use crate::owner_admission::{OwnerAdmission, admitted_owner_id};
use crate::owner_candidate::{
    clear_owner_candidate_in_lock, hold_owner_candidate_lock, load_owner_candidate,
};
use crate::owner_centroid::{load_owner_centroid, owner_centroid_file, remove_owner_centroid};
#[cfg(test)]
use crate::owner_detection::detect_owner_candidate;
use crate::owner_detection::detect_owner_candidate_checked;

/// Days a rejected voice waits before the journal looks for another.
pub const COOLDOWN_DAYS: i64 = 14;
/// How many rejected voices are remembered so they are not offered again.
const REJECTED_VOICES_KEPT: usize = 8;
const STATE_NOT_AN_OBJECT: &str = "awareness voiceprint state is not an object";

/// The owner-voice setup state recorded in `awareness/current.json`, for a page
/// to show. One that can't be read shows as none.
pub fn voiceprint_state(root: &Path) -> BTreeMap<String, Value> {
    read_voiceprint_state(root).unwrap_or_default()
}

/// The same state for a step that writes it back or removes a voice: one that
/// can't be read is an error, because it holds the voices the owner rejected.
pub(crate) fn read_voiceprint_state(root: &Path) -> Result<BTreeMap<String, Value>, String> {
    let current = solstone_core_facets::load_current(root).map_err(|error| error.to_string())?;
    match current.get("voiceprint") {
        None => Ok(BTreeMap::new()),
        Some(Value::Object(state)) => Ok(state.clone().into_iter().collect()),
        Some(_) => Err(STATE_NOT_AN_OBJECT.to_owned()),
    }
}

/// Merge `update` into the recorded setup state. A null value removes its key.
pub fn update_voiceprint_state(root: &Path, update: Value) -> Result<(), String> {
    update_voiceprint_state_checked(root, update, &|| Ok(()))
}

pub fn update_voiceprint_state_checked(
    root: &Path,
    update: Value,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    use solstone_core_facets::AwarenessStoreError::Refused;
    solstone_core_facets::update_current(root, |state| {
        let object = state
            .entry("voiceprint".to_owned())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or_else(|| Refused(STATE_NOT_AN_OBJECT.to_owned()))?;
        for (key, value) in update.as_object().cloned().unwrap_or_default() {
            if value.is_null() {
                object.remove(&key);
            } else {
                object.insert(key, value);
            }
        }
        checkpoint().map_err(Refused)
    })
    .map_err(|error| error.to_string())
}

/// Days left before a rejected voice's cooldown ends, if one is running.
pub fn cooldown_days_remaining(state: &BTreeMap<String, Value>) -> Option<i64> {
    let rejected_at = rejected_at(state)?;
    let elapsed = Timestamp::now().duration_since(rejected_at).as_hours() / 24;
    (elapsed < COOLDOWN_DAYS).then_some(COOLDOWN_DAYS - elapsed)
}

/// When the journal looks for the owner's voice again after a rejection.
pub fn next_look_after(state: &BTreeMap<String, Value>) -> Option<Timestamp> {
    cooldown_days_remaining(state)?;
    rejected_at(state)?
        .checked_add(SignedDuration::from_hours(24 * COOLDOWN_DAYS))
        .ok()
}

fn rejected_at(state: &BTreeMap<String, Value>) -> Option<Timestamp> {
    let value = state.get("rejected_at")?.as_str()?;
    solstone_core_time::parse_rfc3339(value)
        .map(|time| time.timestamp())
        .ok()
}

/// Why a voice-setup action could not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerVoiceError {
    IdentityInvalid,
    NoCandidate,
    StaleCandidate,
    NoSavedVoice,
    Failed(String),
}

impl std::fmt::Display for OwnerVoiceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IdentityInvalid => {
                formatter.write_str("configured owner identity is not admitted")
            }
            Self::NoCandidate => formatter.write_str("No candidate available"),
            Self::StaleCandidate => {
                formatter.write_str("Candidate version mismatch or stale generation")
            }
            Self::NoSavedVoice => formatter.write_str("No owner voice is saved"),
            Self::Failed(detail) => formatter.write_str(detail),
        }
    }
}

impl std::error::Error for OwnerVoiceError {}

impl OwnerVoiceError {
    #[must_use]
    pub fn render_cli(&self, locale: &str) -> String {
        match self {
            Self::IdentityInvalid => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.speakers.owner.voice.error.identity.invalid",
                &[],
            ),
            Self::NoCandidate => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.speakers.owner.voice.error.no.candidate",
                &[],
            ),
            Self::StaleCandidate => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.speakers.owner.voice.error.stale.candidate",
                &[],
            ),
            Self::NoSavedVoice => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.speakers.owner.voice.error.no.saved.voice",
                &[],
            ),
            Self::Failed(detail) => detail.clone(),
        }
    }
}

fn failed(error: impl std::fmt::Display) -> OwnerVoiceError {
    OwnerVoiceError::Failed(error.to_string())
}

fn admitted_principal(root: &Path) -> Result<String, OwnerVoiceError> {
    match admitted_owner_id(root) {
        OwnerAdmission::Admitted(id) => Ok(id),
        OwnerAdmission::Invalid => Err(OwnerVoiceError::IdentityInvalid),
    }
}

/// Record a newly saved owner voice and start updating past speaker labels.
///
/// `kind` says how the voice was saved: `confirm` (a reviewed candidate),
/// `teach` (statements the owner marked as theirs) or `redo` (a rebuilt voice).
pub fn record_owner_voice_saved(
    root: &Path,
    kind: &str,
    cluster_size: usize,
    evidence_tier: &str,
) -> Result<Value, String> {
    update_voiceprint_state(
        root,
        json!({"status":"confirmed","cluster_size":cluster_size,"confirmed_at":utc_rfc3339(Timestamp::now()),"evidence_tier":evidence_tier,"source":kind}),
    )?;
    // Backfill sees the names we already wrote when teaching these lines.
    // They become usable on the first save, without changing label bytes.
    if matches!(kind, "teach" | "confirm") {
        match admitted_principal(root)
            .map_err(|e| e.to_string())
            .and_then(|id| {
                crate::owner_provisional::collect_manual_owner_marks(root, &id)
                    .map_err(|e| e.to_string())
            }) {
            Ok(marks) => {
                for (day, stream, key) in marks.recordings {
                    let _ =
                        solstone_core_system::owner_ask::ask_after_line(root, &day, &stream, &key);
                }
            }
            Err(error) => log::warn!("saved voice: could not read taught recordings: {error}"),
        }
    }
    Ok(start_relabel(root, kind))
}

/// Reject the candidate the owner reviewed.
///
/// The voice is remembered so it is not offered again, and the journal waits
/// out the cooldown before it looks for another.
pub fn reject_owner_candidate(root: &Path, version: &str) -> Result<Value, OwnerVoiceError> {
    admitted_principal(root)?;
    let _lock = hold_owner_candidate_lock(root).map_err(failed)?;
    let candidate = load_owner_candidate(root)
        .map_err(failed)?
        .ok_or(OwnerVoiceError::NoCandidate)?;
    let state = read_voiceprint_state(root).map_err(OwnerVoiceError::Failed)?;
    if version != candidate.version
        || state.get("detected_at").and_then(Value::as_str) != Some(candidate.version.as_str())
    {
        return Err(OwnerVoiceError::StaleCandidate);
    }
    let now = Timestamp::now();
    let rejected = remember_rejected_voice(
        &state,
        state.get("candidate_cluster_id").and_then(Value::as_i64),
        &candidate.centroid,
        now,
    );
    clear_owner_candidate_in_lock(root).map_err(failed)?;
    update_voiceprint_state(
        root,
        json!({"status":"rejected","rejected_at":utc_rfc3339(now),"detected_at":null,"samples":null,"candidate_cluster_id":null,"rejected_candidates":rejected}),
    )
    .map_err(OwnerVoiceError::Failed)?;
    Ok(
        json!({"status":"rejected","cooldown_days":COOLDOWN_DAYS,"next_look_after":utc_rfc3339(now + SignedDuration::from_hours(24 * COOLDOWN_DAYS))}),
    )
}

/// Remove the owner's saved voice and return past speaker labels to unnamed.
///
/// Labels the owner set by hand stay, and so do the people they named and
/// those people's voices. The removed voice is remembered so it is not offered
/// again. A saved voice that can't be read is removed as well.
pub fn undo_owner_voice(root: &Path) -> Result<Value, OwnerVoiceError> {
    let principal = admitted_principal(root)?;
    let _lock = hold_owner_candidate_lock(root).map_err(failed)?;
    if !owner_centroid_file(root, &principal)
        .map_err(failed)?
        .exists()
    {
        return Err(OwnerVoiceError::NoSavedVoice);
    }
    // A saved voice that can't be read is removed too: undo is how the owner
    // recovers from it. Only a readable one can be remembered.
    let centroid = load_owner_centroid(root, &principal).ok().flatten();
    // Read before the voice goes, so undo can be tried again when it can't be.
    let state = read_voiceprint_state(root).map_err(OwnerVoiceError::Failed)?;
    remove_owner_centroid(root, &principal).map_err(failed)?;
    let rejected = match &centroid {
        Some(centroid) => {
            remember_rejected_voice(&state, None, &centroid.centroid, Timestamp::now())
        }
        None => state
            .get("rejected_candidates")
            .cloned()
            .unwrap_or_else(|| json!([])),
    };
    update_voiceprint_state(
        root,
        json!({"status":"none","undone_at":utc_rfc3339(Timestamp::now()),"confirmed_at":null,"cluster_size":null,"evidence_tier":null,"streams_represented":null,"recommendation":null,"detected_at":null,"samples":null,"source":null,"candidate_cluster_id":null,"rejected_candidates":rejected}),
    )
    .map_err(OwnerVoiceError::Failed)?;
    Ok(json!({"status":"none","relabel":start_relabel(root, "undo")}))
}

fn remember_rejected_voice(
    state: &BTreeMap<String, Value>,
    cluster_id: Option<i64>,
    centroid: &[f32],
    at: Timestamp,
) -> Value {
    let mut voices = state
        .get("rejected_candidates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    voices.push(json!({"cluster_id":cluster_id,"centroid":centroid,"rejected_at":utc_rfc3339(at)}));
    let excess = voices.len().saturating_sub(REJECTED_VOICES_KEPT);
    Value::Array(voices.split_off(excess))
}

fn relabel_request(operation_id: Option<String>) -> StartBackfillRequest {
    StartBackfillRequest {
        operation_id,
        commit: true,
        reattribute: true,
        accumulation: false,
        now_ms: Timestamp::now().as_millisecond(),
    }
}

/// Start the past-label update in the background.
///
/// The request is recorded first, so an update that cannot start now is
/// started by the next scheduled look.
fn start_relabel(root: &Path, kind: &str) -> Value {
    let requested = json!({"kind":kind,"requested_at":utc_rfc3339(Timestamp::now())});
    if let Err(error) = update_voiceprint_state(root, json!({"relabel":requested})) {
        log::error!("owner voice: could not record the past-label update: {error}");
        return json!({"kind":kind,"state":"waiting"});
    }
    match start_backfill(root, &relabel_request(None)) {
        Ok(status) => {
            let mut recorded = requested.clone();
            recorded["operation_id"] = json!(status.operation_id);
            if let Err(error) = update_voiceprint_state(root, json!({"relabel":recorded})) {
                log::error!("owner voice: could not record the past-label update: {error}");
            }
            relabel_progress(root).unwrap_or_else(|| json!({"kind":kind,"state":"waiting"}))
        }
        Err(error) => {
            log::error!("owner voice: the past-label update did not start: {error}");
            json!({"kind":kind,"state":"waiting"})
        }
    }
}

/// How far the past-label update has got, if one was requested.
pub fn relabel_progress(root: &Path) -> Option<Value> {
    let relabel = voiceprint_state(root).get("relabel")?.as_object()?.clone();
    let kind = relabel.get("kind").cloned().unwrap_or(Value::Null);
    let Some(operation_id) = relabel.get("operation_id").and_then(Value::as_str) else {
        return Some(json!({"kind":kind,"state":"waiting","completed":0,"total":0}));
    };
    let status = match backfill_status(root, operation_id) {
        Ok(Some(status)) => status,
        Ok(None) => return Some(json!({"kind":kind,"state":"waiting","completed":0,"total":0})),
        Err(error) => {
            log::error!("owner voice: could not read the past-label update: {error}");
            return None;
        }
    };
    let state = match status.status {
        BackfillStatusKind::ActivePreparing | BackfillStatusKind::ActiveRunning => "running",
        BackfillStatusKind::Done => "done",
        BackfillStatusKind::ResumableMemberErrors | BackfillStatusKind::AttemptFailed => {
            "incomplete"
        }
        BackfillStatusKind::NotFound
        | BackfillStatusKind::InactiveAccepted
        | BackfillStatusKind::InactiveInterrupted => "waiting",
    };
    Some(json!({
        "kind": kind,
        "state": state,
        "completed": status.completed_count,
        "total": status.total_count,
        "not_updated": status.error_count,
    }))
}

/// Finish a past-label update that stopped or never started, on this thread.
fn finish_pending_relabel_checked(
    root: &Path,
    checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
) -> Result<Value, String> {
    let state = voiceprint_state(root);
    let Some(relabel) = state.get("relabel").and_then(Value::as_object) else {
        return Ok(Value::Null);
    };
    let operation_id = relabel
        .get("operation_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Some(operation_id) = &operation_id
        && let Ok(Some(status)) = backfill_status(root, operation_id)
        && matches!(
            status.status,
            BackfillStatusKind::Done
                | BackfillStatusKind::ActivePreparing
                | BackfillStatusKind::ActiveRunning
        )
    {
        return Ok(Value::Null);
    }
    let status =
        run_backfill_blocking_checked(root, &relabel_request(operation_id.clone()), checkpoint)
            .map_err(|error| error.to_string())?;
    if operation_id.is_none() {
        let mut recorded = relabel.clone();
        recorded.insert("operation_id".to_owned(), json!(status.operation_id));
        update_voiceprint_state_checked(root, json!({"relabel": recorded}), checkpoint.as_ref())?;
    }
    Ok(json!({"operation_id":status.operation_id,"done":status.done}))
}

/// The scheduled look for the owner's voice, run by the daily pool catch-up.
///
/// With a saved voice this changes nothing, unless a past-label update that
/// saving or undoing a voice started has not finished, in which case it
/// finishes it. Without one it finishes any such update and then looks for a
/// candidate the same way the Speakers page does, including after an earlier
/// look found none.
pub fn refresh_owner_voice(root: &Path) -> Result<Value, String> {
    let admit: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
    refresh_owner_voice_checked(root, &admit)
}

pub fn refresh_owner_voice_checked(
    root: &Path,
    checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
) -> Result<Value, String> {
    let principal = match admitted_owner_id(root) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => {
            return Ok(json!({"status":"skipped","reason":"identity_invalid"}));
        }
    };
    let relabel = finish_pending_relabel_checked(root, checkpoint)?;
    let voice_saved = owner_centroid_file(root, &principal)
        .map_err(|error| error.to_string())?
        .exists();
    if voice_saved {
        return Ok(json!({"status":"skipped","reason":"voice_saved","relabel":relabel}));
    }
    let detected = detect_owner_candidate_checked(root, false, checkpoint.as_ref())?;
    Ok(json!({
        "status": "looked",
        "owner_voice": detected.get("status").cloned().unwrap_or(Value::Null),
        "reason": detected.get("reason").or_else(|| detected.get("low_quality_reason")).cloned().unwrap_or(Value::Null),
        "relabel": relabel,
    }))
}

/// Where owner-voice setup stands, for surfaces that prompt the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerVoiceSetup {
    /// No admitted owner identity, so there is no one to set up.
    IdentityInvalid,
    /// A voice is saved.
    Saved,
    /// A voice that may be the owner's is waiting for review.
    CandidateReady,
    /// No voice yet.
    NotYet(NotYetReason),
}

/// Why there is no owner voice yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotYetReason {
    /// Not enough of the owner's voice has been heard yet.
    NeedsMoreAudio,
    /// What has been heard is too short, or too mixed with other voices.
    TooShortOrMixed,
    /// The owner said no to a voice; the journal looks again after this time.
    Declined { next_look_after: Timestamp },
}

/// Read where owner-voice setup stands. Never writes.
pub fn owner_voice_setup(root: &Path) -> OwnerVoiceSetup {
    let principal = match admitted_owner_id(root) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => return OwnerVoiceSetup::IdentityInvalid,
    };
    if owner_centroid_file(root, &principal).is_ok_and(|path| path.exists()) {
        return OwnerVoiceSetup::Saved;
    }
    let state = voiceprint_state(root);
    let status = state.get("status").and_then(Value::as_str);
    if status == Some("candidate")
        && let Ok(Some(candidate)) = load_owner_candidate(root)
        && state.get("detected_at").and_then(Value::as_str) == Some(candidate.version.as_str())
    {
        return OwnerVoiceSetup::CandidateReady;
    }
    if let Some(next_look_after) = next_look_after(&state) {
        return OwnerVoiceSetup::NotYet(NotYetReason::Declined { next_look_after });
    }
    let reason = state.get("low_quality_reason").and_then(Value::as_str);
    if status == Some("low_quality")
        && matches!(
            reason,
            Some("median_duration_too_short" | "cluster_too_diffuse")
        )
    {
        return OwnerVoiceSetup::NotYet(NotYetReason::TooShortOrMixed);
    }
    OwnerVoiceSetup::NotYet(NotYetReason::NeedsMoreAudio)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use solstone_core_journal_io::LockOptions;

    use super::*;
    use crate::candidate_tracker::CandidateTracker;
    use crate::owner_centroid::{OwnerCentroidWriteInput, write_owner_centroid};
    use crate::transcribed_clusters::{TranscribedClusterLoad, load_transcribed_cluster_inputs};

    fn journal() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("entities/owner")).unwrap();
        fs::write(
            root.path().join("entities/owner/entity.json"),
            r#"{"id":"owner","name":"Owner","type":"Person","is_principal":true}"#,
        )
        .unwrap();
        root
    }

    fn voice(axis: usize) -> Vec<f32> {
        let mut values = vec![0.0_f32; 256];
        values[axis] = 1.0;
        values
    }

    /// A transcribed segment whose `statements` all carry `embedding`, two
    /// seconds apart.
    fn segment(root: &Path, day: &str, key: &str, embedding: &[f32], statements: usize) -> PathBuf {
        let dir = root.join("chronicle").join(day).join(key);
        fs::create_dir_all(&dir).unwrap();
        let payload_path = dir.join("payload.f32");
        let mut raw = Vec::new();
        for _ in 0..statements {
            for value in embedding {
                raw.extend_from_slice(&value.to_le_bytes());
            }
        }
        fs::write(&payload_path, raw).unwrap();
        let ids = (1..=statements as i64).collect::<Vec<_>>();
        let rows = (1..=statements as i64 + 1)
            .map(|id| json!({"id":id,"start_offset_us":(id - 1) * 2_000_000,"text":format!("statement {id}")}))
            .collect::<Vec<_>>();
        let request = json!({
            "schema": "solstone-speaker-transcript-write-request-v1",
            "output": {
                "jsonl_path": dir.join("audio.jsonl").display().to_string(),
                "npz_path": dir.join("audio.npz").display().to_string(),
                "redo": true,
            },
            "base_time_us_of_day": 100_000_u64,
            "source": "audio",
            "statements": rows,
            "header": {
                "raw": "audio.wav",
                "model": "model",
                "device": "cpu",
                "compute_type": "int8",
                "speaker_evidence": "single",
                "speaker_evidence_version": "windowed-slots-v1",
                "speaker_evidence_multi_fraction": 0.0,
            },
            "embeddings": {
                "payload_path": payload_path,
                "payload_format": "raw-f32le-row-major-v1",
                "dtype": "float32-le",
                "shape": [statements, 256],
                "byte_count": statements * 256 * 4,
                "statement_ids": ids,
                "durations_s": vec![2.0; statements],
                "encoder": "test",
            }
        });
        solstone_core_speaker_id::writer::write_request(
            serde_json::to_vec(&request).unwrap().as_slice(),
        )
        .unwrap();
        dir
    }

    fn feed_pool(root: &Path, segment: &Path) {
        let TranscribedClusterLoad::Clusters(inputs) = load_transcribed_cluster_inputs(
            root,
            &segment.join("audio.jsonl"),
            &segment.join("audio.npz"),
        )
        .unwrap() else {
            panic!("segment yields clusters");
        };
        CandidateTracker::new(root)
            .add_transcribed_clusters_with_lock_options(
                &inputs,
                LockOptions::default(),
                LockOptions::default(),
                &|| Ok(()),
            )
            .unwrap();
    }

    /// Three segments of one voice: enough for a standard candidate.
    fn heard_voice(root: &Path, axis: usize) -> Vec<PathBuf> {
        ["093000_300", "103000_300", "113000_300"]
            .into_iter()
            .map(|key| {
                let segment = segment(root, "20260101", key, &voice(axis), 12);
                feed_pool(root, &segment);
                segment
            })
            .collect()
    }

    fn labels(segment: &Path) -> Value {
        serde_json::from_slice(&fs::read(segment.join("talents/speaker_labels.json")).unwrap())
            .unwrap()
    }

    fn save_voice(root: &Path, axis: usize) {
        write_owner_centroid(
            root,
            "owner",
            &OwnerCentroidWriteInput {
                centroid: voice(axis),
                cluster_size: 36,
                timestamp: utc_rfc3339(Timestamp::now()),
                evidence_tier: "standard".to_owned(),
            },
        )
        .unwrap();
    }

    #[test]
    fn the_scheduled_look_tries_again_after_finding_no_voice() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        let first = refresh_owner_voice(root.path()).unwrap();
        assert_eq!(first["owner_voice"], "no_cluster", "{first}");
        assert_eq!(
            owner_voice_setup(root.path()),
            OwnerVoiceSetup::NotYet(NotYetReason::NeedsMoreAudio)
        );

        heard_voice(root.path(), 0);
        let second = refresh_owner_voice(root.path()).unwrap();
        assert_eq!(second["owner_voice"], "candidate", "{second}");
        assert_eq!(
            owner_voice_setup(root.path()),
            OwnerVoiceSetup::CandidateReady
        );
    }

    #[test]
    fn a_rejected_voice_waits_out_the_cooldown_and_is_not_offered_again() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        heard_voice(root.path(), 0);
        refresh_owner_voice(root.path()).unwrap();
        let version = voiceprint_state(root.path())["detected_at"]
            .as_str()
            .unwrap()
            .to_owned();

        assert_eq!(
            reject_owner_candidate(root.path(), "an older look"),
            Err(OwnerVoiceError::StaleCandidate)
        );
        let rejected = reject_owner_candidate(root.path(), &version).unwrap();
        assert_eq!(rejected["status"], "rejected");
        assert_eq!(rejected["cooldown_days"], COOLDOWN_DAYS);
        assert!(rejected["next_look_after"].is_string());

        let state = voiceprint_state(root.path());
        assert_eq!(state["status"], "rejected");
        assert!(!state.contains_key("detected_at"));
        assert_eq!(state["rejected_candidates"].as_array().unwrap().len(), 1);
        assert!(!root.path().join("awareness/owner_candidate.npz").exists());
        assert!(matches!(
            owner_voice_setup(root.path()),
            OwnerVoiceSetup::NotYet(NotYetReason::Declined { .. })
        ));

        // During the cooldown the scheduled look waits.
        let waiting = refresh_owner_voice(root.path()).unwrap();
        assert_eq!(waiting["reason"], "cooldown", "{waiting}");
        // Even when asked to look now, the same voice is not offered again.
        let forced = detect_owner_candidate(root.path(), true).unwrap();
        assert_eq!(forced["status"], "no_cluster", "{forced}");
        assert_eq!(forced["reason"], "no_eligible_candidate", "{forced}");
    }

    #[test]
    fn saving_a_voice_updates_past_speaker_labels() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        let segments = heard_voice(root.path(), 0);
        let past = &segments[0];
        solstone_core_speaker_id::labels::write_stub_labels_checked(
            past,
            "no_owner_centroid",
            &|| Ok(()),
        )
        .unwrap();
        assert!(labels(past)["labels"].as_array().unwrap().is_empty());

        save_voice(root.path(), 0);
        // The update that saving starts, finished by the scheduled look the way
        // it is after a restart.
        update_voiceprint_state(
            root.path(),
            json!({"status":"confirmed","relabel":{"kind":"confirm"}}),
        )
        .unwrap();
        let report = refresh_owner_voice(root.path()).unwrap();
        assert_eq!(report["status"], "skipped", "{report}");
        assert_eq!(report["relabel"]["done"], true, "{report}");

        let after = labels(past);
        assert!(
            after["labels"]
                .as_array()
                .unwrap()
                .iter()
                .any(|label| label["speaker"] == "owner"),
            "{after}"
        );
        assert_eq!(relabel_progress(root.path()).unwrap()["state"], "done");
    }

    #[test]
    fn with_no_saved_voice_the_past_label_update_keeps_only_labels_set_by_hand() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        let past = segment(root.path(), "20260101", "093000_300", &voice(0), 12);
        fs::create_dir_all(past.join("talents")).unwrap();
        fs::write(
            past.join("talents/speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":1,"speaker":"owner","confidence":"high","method":"owner_centroid"},
                {"sentence_id":2,"speaker":"owner","confidence":"high","method":"user_assigned"}
            ]})
            .to_string(),
        )
        .unwrap();

        update_voiceprint_state(
            root.path(),
            json!({"status":"none","relabel":{"kind":"undo"}}),
        )
        .unwrap();
        refresh_owner_voice(root.path()).unwrap();

        let after = labels(&past);
        assert_eq!(after["skipped"], true, "{after}");
        assert_eq!(
            after["labels"],
            json!([{"sentence_id":2,"speaker":"owner","confidence":"high","method":"user_assigned"}])
        );
    }

    #[test]
    fn undoing_a_voice_returns_to_no_voice_and_does_not_offer_it_again() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        heard_voice(root.path(), 0);
        save_voice(root.path(), 0);
        fs::create_dir_all(root.path().join("entities/ada")).unwrap();
        fs::write(
            root.path().join("entities/ada/entity.json"),
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
        )
        .unwrap();

        assert_eq!(
            undo_owner_voice(&root.path().join("missing")),
            Err(OwnerVoiceError::IdentityInvalid)
        );
        let undone = undo_owner_voice(root.path()).unwrap();
        assert_eq!(undone["status"], "none");
        assert!(!owner_centroid_file(root.path(), "owner").unwrap().exists());
        let state = voiceprint_state(root.path());
        assert_eq!(state["status"], "none");
        assert_eq!(state["relabel"]["kind"], "undo");
        assert_eq!(state["rejected_candidates"].as_array().unwrap().len(), 1);
        assert!(root.path().join("entities/ada/entity.json").exists());
        assert!(matches!(
            owner_voice_setup(root.path()),
            OwnerVoiceSetup::NotYet(_)
        ));
        assert_eq!(
            undo_owner_voice(root.path()),
            Err(OwnerVoiceError::NoSavedVoice)
        );

        // The removed voice is not offered back as if it were new.
        let looked = detect_owner_candidate(root.path(), false).unwrap();
        assert_eq!(looked["reason"], "no_eligible_candidate", "{looked}");
    }

    #[test]
    fn a_saved_voice_that_cannot_be_read_can_still_be_removed() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        save_voice(root.path(), 0);
        let path = owner_centroid_file(root.path(), "owner").unwrap();
        fs::write(&path, b"not a voice").unwrap();
        let undone = undo_owner_voice(root.path()).unwrap();
        assert_eq!(undone["status"], "none");
        assert!(!path.exists());
    }

    /// Put something that can't be read where the setup state is kept.
    fn make_state_unreadable(root: &Path) -> PathBuf {
        let state = root.join("awareness").join("current.json");
        if state.exists() {
            fs::remove_file(&state).unwrap();
        }
        fs::create_dir_all(&state).unwrap();
        fs::write(state.join("inside"), "kept").unwrap();
        state.join("inside")
    }

    #[test]
    fn undo_waits_when_the_rejected_voices_cant_be_read() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        save_voice(root.path(), 0);
        let voice = owner_centroid_file(root.path(), "owner").unwrap();
        let saved = fs::read(&voice).unwrap();
        let state = make_state_unreadable(root.path());
        let undone = undo_owner_voice(root.path());
        assert!(
            matches!(undone, Err(OwnerVoiceError::Failed(_))),
            "{undone:?}"
        );
        assert_eq!(fs::read(&voice).ok(), Some(saved));
        assert_eq!(fs::read(&state).unwrap(), b"kept");
    }

    /// A voice waiting for review, and the bytes it is saved as.
    fn waiting_voice(root: &Path) -> (PathBuf, Vec<u8>) {
        heard_voice(root, 0);
        refresh_owner_voice(root).unwrap();
        let candidate = root.join("awareness").join("owner_candidate.npz");
        let waiting = fs::read(&candidate).unwrap();
        (candidate, waiting)
    }

    #[test]
    fn rejecting_a_voice_waits_when_the_rejected_ones_cant_be_read() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let root = journal();
        let (candidate, waiting) = waiting_voice(root.path());
        let version = load_owner_candidate(root.path()).unwrap().unwrap().version;
        let state = make_state_unreadable(root.path());
        let rejected = reject_owner_candidate(root.path(), &version);
        assert!(
            matches!(rejected, Err(OwnerVoiceError::Failed(_))),
            "{rejected:?}"
        );
        assert_eq!(fs::read(&candidate).ok(), Some(waiting));
        assert_eq!(fs::read(&state).unwrap(), b"kept");
    }

    #[test]
    fn a_look_keeps_the_waiting_voice_when_the_rejected_ones_cant_be_read() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        for force in [false, true] {
            let root = journal();
            let (candidate, waiting) = waiting_voice(root.path());
            let state = make_state_unreadable(root.path());
            let looked = detect_owner_candidate(root.path(), force);
            assert!(looked.is_err(), "force {force}: {looked:?}");
            assert!(
                fs::read(&candidate).ok() == Some(waiting),
                "force {force}: the waiting voice changed"
            );
            assert_eq!(fs::read(&state).unwrap(), b"kept");
        }
    }

    #[test]
    fn a_damaged_state_is_kept_beside_the_fresh_one_an_undo_starts() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        for damaged in [&b"{ damaged"[..], &[0xff, 0xfe, 0x00, 0xff], b"[]"] {
            let root = journal();
            save_voice(root.path(), 0);
            let folder = root.path().join("awareness");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("current.json"), damaged).unwrap();
            undo_owner_voice(root.path()).unwrap();
            let state = voiceprint_state(root.path());
            assert_eq!(state["rejected_candidates"].as_array().unwrap().len(), 1);
            let aside: Vec<_> = fs::read_dir(&folder)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| {
                    let name = path.file_name().unwrap().to_string_lossy();
                    name.starts_with("current.wedged-")
                })
                .map(|path| fs::read(path).unwrap())
                .collect();
            assert_eq!(aside, [damaged]);
        }
    }

    #[test]
    fn the_setup_state_keeps_what_else_the_file_holds() {
        let root = journal();
        let file = root.path().join("awareness").join("current.json");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, r#"{"imports":{"import_count":3}}"#).unwrap();
        update_voiceprint_state(root.path(), json!({"status": "none"})).unwrap();
        let state: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(state["imports"]["import_count"], 3);
        assert_eq!(state["voiceprint"]["status"], "none");
    }
}

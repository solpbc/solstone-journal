// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Backfill selection, four-way classification, and single-member attribution primitives.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use solstone_core_entity::{
    hold_entity_trust_lock, is_admissible_person, load_all_journal_entities,
};
use solstone_core_speaker_id::labels::{
    write_full_labels_checked, write_stub_labels_checked, write_stub_labels_strict_checked,
};
use thiserror::Error;

use crate::backfill_operations::{BackfillCheckpointOutcome, BackfillSegmentKey};
use crate::bootstrap::scan_segments;
use crate::owner_admission::{
    OWNER_IDENTITY_INVALID_REASON, OwnerAdmission, admitted_owner_among, admitted_owner_id,
};
use crate::resolve::{RETIRED_VOICE_MODEL_REASON, ResolveError, ResolveOutcome, resolve};
use crate::voiceprint_accumulation::{
    AccumulationEmbedding, AccumulationLabel, AccumulationOutcome, AccumulationRequest,
    accumulate_voiceprints_checked,
};

fn backfill_checkpoint() -> Result<(), String> {
    crate::backfill_operations::admit_backfill_task().map_err(|error| error.to_string())
}

/// Four-way classification for segment speaker labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakerLabelsClass {
    Absent,
    Stub,
    Protected,
    Gap,
}

/// Results of backfill's enumerate-and-filter phases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackfillPlan {
    pub total_scanned: usize,
    pub selected: usize,
    pub protected_skipped: usize,
    pub skipped_no_embeddings: usize,
    /// Segments whose labels file cannot be read or parsed. They are left
    /// untouched and the rest of the journal goes ahead.
    pub gap_skipped: usize,
    /// Placeholder labels left as they are because the owner still has no
    /// saved voice, so walking them again could only write the same placeholder.
    pub stub_skipped: usize,
    /// Recordings from the retired speaker model with no automatic names left
    /// to clear. They have nothing to attribute.
    pub retired_skipped: usize,
    pub to_process: Vec<BackfillSegmentKey>,
}

#[derive(Debug, Error)]
pub enum BackfillError {
    #[error("backfill scan failed: {0}")]
    Scan(#[from] crate::bootstrap::BootstrapError),
    #[error("native attribution failed: {0}")]
    Resolve(#[from] ResolveError),
    #[error("backfill operation ledger failed: {0}")]
    Ledger(#[from] crate::backfill_operations::BackfillOperationError),
    #[error("speaker label write failed: {0}")]
    Labels(#[from] solstone_core_speaker_id::labels::LabelsError),
    #[error("segment lookup failed: {0}")]
    ExactLookup(#[from] crate::segment_catalog::ExactLookupError),
    #[error("segment path failed: {0}")]
    Path(#[from] solstone_core_journal_io::PathError),
    #[error("backfill operation lock failed: {0}")]
    Trust(#[from] solstone_core_entity::EntityTrustLockError),
}

/// Classify a parsed JSON label payload according to the 4-way classifier rules.
#[must_use]
pub fn classify_speaker_labels_payload(payload: &Value) -> SpeakerLabelsClass {
    let Some(object) = payload.as_object() else {
        return SpeakerLabelsClass::Gap;
    };
    let Some(labels_val) = object.get("labels") else {
        return SpeakerLabelsClass::Gap;
    };
    let Some(labels_array) = labels_val.as_array() else {
        return SpeakerLabelsClass::Gap;
    };
    let is_stub = labels_array.is_empty() && object.get("skipped") == Some(&Value::Bool(true));
    if is_stub {
        SpeakerLabelsClass::Stub
    } else {
        SpeakerLabelsClass::Protected
    }
}

/// Enumerate audio-bearing segments and apply the 4-way classifier.
///
/// One unreadable labels file never stops the rest: that segment is skipped
/// and counted. A placeholder is walked again only once the owner has a saved
/// voice, since without one the walk can only write the same placeholder.
///
/// An ordinary non-training maintenance pass gives its `maintenance_day` and
/// also requalifies up to eight segments with existing labels. The start
/// rotates by day so repeatedly unreadable embeddings cannot starve the rest
/// of the journal.
pub(crate) fn plan_backfill_with_legacy_limit(
    journal_root: &Path,
    reattribute: bool,
    maintenance_day: Option<u64>,
) -> Result<BackfillPlan, BackfillError> {
    const LEGACY_PER_PASS: usize = 8;
    let mut legacy = Vec::new();
    let mut total_scanned = 0;
    let mut skipped_no_embeddings = 0;
    let mut protected_skipped = 0;
    let mut gap_skipped = 0;
    let mut stub_skipped = 0;
    let mut retired_skipped = 0;
    let mut to_process = Vec::new();
    let mut first_gap: Option<PathBuf> = None;
    let owner_absent = owner_voice_absent(journal_root);
    let can_refresh = maintenance_day.is_some()
        && !owner_absent
        && matches!(admitted_owner_id(journal_root), OwnerAdmission::Admitted(_));

    for segment in scan_segments(journal_root)? {
        total_scanned += 1;
        if !has_audio_embeddings(&segment.sources) {
            skipped_no_embeddings += 1;
            continue;
        }
        let labels_path = segment.path.join("talents/speaker_labels.json");
        let (class, has_automatic, needs_refresh) = match std::fs::read(&labels_path) {
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(payload) => {
                    let automatic =
                        payload
                            .get("labels")
                            .and_then(Value::as_array)
                            .is_some_and(|rows| {
                                rows.iter().filter_map(Value::as_object).any(|row| {
                                    !solstone_core_speaker_id::labels::is_user_label(row)
                                })
                            });
                    (
                        classify_speaker_labels_payload(&payload),
                        automatic,
                        if automatic && can_refresh {
                            match payload.get("attribution_policy") {
                                None => Some(Refresh::Ready),
                                Some(version) if version.as_u64() == Some(2) => {
                                    transcript_refresh(&segment.path, &labels_path, &payload)
                                }
                                _ => None,
                            }
                        } else {
                            None
                        },
                    )
                }
                Err(_) => (SpeakerLabelsClass::Gap, false, None),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !labels_path.is_symlink() => {
                (SpeakerLabelsClass::Absent, false, None)
            }
            Err(_) => (SpeakerLabelsClass::Gap, false, None),
        };
        if crate::retired_model::recording_from_retired_model(&segment.path) {
            match class {
                SpeakerLabelsClass::Gap => {
                    gap_skipped += 1;
                    first_gap.get_or_insert(labels_path);
                }
                _ if has_automatic => {
                    to_process.push(BackfillSegmentKey {
                        day: segment.day,
                        stream_layout: segment.layout,
                        stream: segment.stream,
                        segment_key: segment.name,
                    });
                }
                _ => retired_skipped += 1,
            }
            continue;
        }
        match class {
            SpeakerLabelsClass::Gap => {
                gap_skipped += 1;
                first_gap.get_or_insert(labels_path);
            }
            SpeakerLabelsClass::Stub if owner_absent && !reattribute => {
                stub_skipped += 1;
            }
            SpeakerLabelsClass::Absent | SpeakerLabelsClass::Stub => {
                to_process.push(BackfillSegmentKey {
                    day: segment.day,
                    stream_layout: segment.layout,
                    stream: segment.stream,
                    segment_key: segment.name,
                });
            }
            SpeakerLabelsClass::Protected => {
                if reattribute {
                    to_process.push(BackfillSegmentKey {
                        day: segment.day,
                        stream_layout: segment.layout,
                        stream: segment.stream,
                        segment_key: segment.name,
                    });
                } else if let Some(refresh) = needs_refresh {
                    legacy.push((
                        BackfillSegmentKey {
                            day: segment.day,
                            stream_layout: segment.layout,
                            stream: segment.stream,
                            segment_key: segment.name,
                        },
                        refresh,
                    ));
                } else {
                    protected_skipped += 1;
                }
            }
        }
    }

    if let Some(day) = maintenance_day
        && !legacy.is_empty()
    {
        let offset = (day.wrapping_mul(LEGACY_PER_PASS as u64) % legacy.len() as u64) as usize;
        legacy.rotate_left(offset);
        protected_skipped += legacy.len().saturating_sub(LEGACY_PER_PASS);
        for (segment, refresh) in legacy.into_iter().take(LEGACY_PER_PASS) {
            if refresh.required() {
                to_process.push(segment);
            } else {
                protected_skipped += 1;
            }
        }
    }
    if let Some(path) = first_gap {
        log::warn!(
            "speaker label backfill skipped {gap_skipped} segment(s) whose speaker_labels.json cannot be read or parsed, first {}",
            path.display()
        );
    }
    Ok(BackfillPlan {
        total_scanned,
        selected: to_process.len(),
        protected_skipped,
        skipped_no_embeddings,
        gap_skipped,
        stub_skipped,
        retired_skipped,
        to_process,
    })
}

enum Refresh {
    Ready,
    VerifyTranscript {
        segment: PathBuf,
        source: String,
        sha256: String,
    },
}
impl Refresh {
    fn required(self) -> bool {
        match self {
            Self::Ready => true,
            Self::VerifyTranscript {
                segment,
                source,
                sha256,
            } => !solstone_core_transcripts::label_source_matches(
                &serde_json::json!({"source":source,"source_sha256":sha256}),
                Some(&source),
                &segment,
            ),
        }
    }
}

// Only a scheduling hint. Readers verify their own content binding. Defer exact
// comparisons until the rotating eight-segment budget has been applied.
fn transcript_refresh(segment: &Path, labels: &Path, payload: &Value) -> Option<Refresh> {
    let source = payload.get("source")?.as_str()?;
    if Path::new(source).file_name().and_then(|s| s.to_str()) != Some(source) {
        return None;
    }
    let raw = segment.join(format!("{source}.jsonl"));
    let digest = payload.get("source_sha256").and_then(Value::as_str);
    match std::fs::symlink_metadata(&raw) {
        Ok(meta) if meta.is_file() => {
            if digest.is_none() {
                return Some(Refresh::Ready);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                let version = solstone_core_journal_io::media::cacheable_file_version(&raw);
                let saved = std::fs::metadata(labels).ok().map(|m| m.last_write_time());
                if version
                    .zip(saved)
                    .is_some_and(|(v, t)| v.last_change_ticks() < t)
                {
                    return None;
                }
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let latest =
                    (meta.ctime(), meta.ctime_nsec()).max((meta.mtime(), meta.mtime_nsec()));
                if std::fs::metadata(labels)
                    .ok()
                    .is_some_and(|saved| latest < (saved.mtime(), saved.mtime_nsec()))
                {
                    return None;
                }
            }
            Some(Refresh::VerifyTranscript {
                segment: segment.to_owned(),
                source: source.to_owned(),
                sha256: digest?.to_owned(),
            })
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && digest.is_some() => {
            Some(Refresh::Ready)
        }
        _ => None,
    }
}

/// Inspect embeddings in the segment directory without throwing non-resumable errors.
fn inspect_embeddings(segment_path: &Path) -> Result<Option<PathBuf>, String> {
    let entries = match std::fs::read_dir(segment_path) {
        Ok(entries) => entries,
        Err(err) => {
            return Err(format!(
                "cannot read directory {}: {err}",
                segment_path.display()
            ));
        }
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("npz"))
        .filter(|path| {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default();
            stem.ends_with("_audio") || stem == "audio"
        })
        .collect::<Vec<_>>();
    paths.sort();
    let Some(first_path) = paths.into_iter().next() else {
        return Ok(None);
    };
    let source_stem = first_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("unknown");
    match solstone_core_speaker_id::embeddings::load_embeddings_file(&first_path) {
        Ok(Some(emb)) if emb.statements.is_empty() => Ok(None),
        Ok(Some(_)) => Ok(Some(first_path)),
        Ok(None) => Err(format!(
            "missing or unreadable declared embeddings at {}: source={source_stem}",
            first_path.display()
        )),
        Err(err) => Err(format!(
            "unreadable declared embeddings at {}: source={source_stem}: {err}",
            first_path.display()
        )),
    }
}

/// Execute attribution and optional writes for a single segment member.
pub fn execute_backfill_member(
    journal_root: &Path,
    segment_key: &BackfillSegmentKey,
    segment_path: &Path,
    commit: bool,
    accumulation: bool,
    now_ms: i64,
) -> (BackfillCheckpointOutcome, Option<String>) {
    let _trust = match hold_entity_trust_lock(journal_root) {
        Ok(lock) => lock,
        Err(err) => {
            return (
                BackfillCheckpointOutcome::Error,
                Some(format!("entity_trust_contention: {err}")),
            );
        }
    };

    match inspect_embeddings(segment_path) {
        Ok(None) => return (BackfillCheckpointOutcome::Skipped, None),
        Err(detail) => {
            return (BackfillCheckpointOutcome::Error, Some(detail));
        }
        Ok(Some(_)) => {}
    }

    let resolve_result = resolve(
        journal_root,
        &segment_key.day,
        &segment_key.stream,
        &segment_key.segment_key,
        segment_key.stream_layout,
        !commit,
        now_ms,
    );

    let resolved = match resolve_result {
        Ok(res) => res,
        Err(err) => return (BackfillCheckpointOutcome::Error, Some(err.to_string())),
    };

    match resolved {
        ResolveOutcome::Resolved(output) => {
            if commit {
                if let Err(error) = crate::backfill_operations::admit_backfill_task() {
                    return (BackfillCheckpointOutcome::Error, Some(error.to_string()));
                }
                if let Err(err) = write_resolved_backfill_labels(segment_path, &output) {
                    return (BackfillCheckpointOutcome::Error, Some(err.to_string()));
                }
                if accumulation
                    && let Err(error) = crate::backfill_operations::admit_backfill_task()
                {
                    return (BackfillCheckpointOutcome::Error, Some(error.to_string()));
                }
                if accumulation
                    && let Err(err) = accumulate_voiceprints_for_segment(
                        journal_root,
                        segment_key,
                        segment_path,
                        &output,
                        now_ms,
                    )
                {
                    return (BackfillCheckpointOutcome::Error, Some(err.to_string()));
                }
            }
            (BackfillCheckpointOutcome::Processed, None)
        }
        ResolveOutcome::IdentityInvalid => (
            BackfillCheckpointOutcome::Error,
            Some(OWNER_IDENTITY_INVALID_REASON.to_owned()),
        ),
        // With no saved owner voice the speaker step names nobody, so a
        // committed backfill writes what that step writes: the skipped labels,
        // keeping labels the owner set by hand. A centroid that is present but
        // unreadable is not "no voice", and those labels are left alone.
        ResolveOutcome::NoOwnerCentroid if commit && owner_voice_absent(journal_root) => {
            if let Err(error) = crate::backfill_operations::admit_backfill_task() {
                return (BackfillCheckpointOutcome::Error, Some(error.to_string()));
            }
            match write_stub_labels_checked(segment_path, "no_owner_centroid", &backfill_checkpoint)
            {
                Ok(()) => (BackfillCheckpointOutcome::Processed, None),
                Err(err) => (BackfillCheckpointOutcome::Error, Some(err.to_string())),
            }
        }
        // The recording's voice data can't be compared with current voices:
        // clear the names the speaker step wrote and keep the owner's own.
        ResolveOutcome::RetiredVoiceModel { .. } if commit => {
            if let Err(error) = crate::backfill_operations::admit_backfill_task() {
                return (BackfillCheckpointOutcome::Error, Some(error.to_string()));
            }
            match write_stub_labels_strict_checked(
                segment_path,
                RETIRED_VOICE_MODEL_REASON,
                &backfill_checkpoint,
            ) {
                Ok(()) => (BackfillCheckpointOutcome::Processed, None),
                Err(err) => (BackfillCheckpointOutcome::Error, Some(err.to_string())),
            }
        }
        ResolveOutcome::NoOwnerCentroid
        | ResolveOutcome::SegmentMissing
        | ResolveOutcome::RetiredVoiceModel { .. } => (BackfillCheckpointOutcome::Skipped, None),
        ResolveOutcome::Empty { source: Some(src) } => (
            BackfillCheckpointOutcome::Error,
            Some(format!("empty statements with declared source: {src}")),
        ),
        ResolveOutcome::Empty { source: None } => (
            BackfillCheckpointOutcome::Error,
            Some("empty statements without source after embeddings inspection".to_owned()),
        ),
    }
}

/// The owner has no saved voice, rather than one that can't be read.
pub(crate) fn owner_voice_absent(journal_root: &Path) -> bool {
    // One read gives the owner and the folder their voice would be in.
    let Ok(live) = solstone_core_entity::live_journal_entities(journal_root) else {
        return false;
    };
    let OwnerAdmission::Admitted(id) = admitted_owner_among(live.iter().map(|(_, entity)| entity))
    else {
        return false;
    };
    live.iter()
        .find(|(_, entity)| entity.id == id)
        .and_then(|(dir, _)| crate::owner_centroid::owner_centroid_file_in(journal_root, dir).ok())
        .is_some_and(|centroid| !centroid.exists())
}

pub fn write_resolved_backfill_labels(
    segment: &Path,
    output: &crate::resolve::ResolveOutput,
) -> Result<(), solstone_core_speaker_id::labels::LabelsError> {
    let labels = labels_json(output);
    write_full_labels_checked(
        segment,
        labels,
        &metadata_json(output),
        &backfill_checkpoint,
    )
}

fn accumulate_voiceprints_for_segment(
    journal_root: &Path,
    key: &BackfillSegmentKey,
    segment_dir: &Path,
    output: &crate::resolve::ResolveOutput,
    now_ms: i64,
) -> Result<(), String> {
    let Some(source) = &output.source else {
        return Ok(());
    };
    let npz_path = segment_dir.join(format!("{source}.npz"));
    if !npz_path.exists() {
        return Ok(());
    }
    let Some(embeddings) = solstone_core_speaker_id::embeddings::load_embeddings_file(&npz_path)
        .map_err(|e| e.to_string())?
    else {
        return Ok(());
    };

    let admitted_entity_ids = load_all_journal_entities(journal_root)
        .unwrap_or_default()
        .into_iter()
        .filter(is_admissible_person)
        .map(|entity| entity.id)
        .collect::<BTreeSet<_>>();

    let entity_ids = output
        .labels
        .iter()
        .filter_map(|label| label.speaker.clone())
        .filter(|speaker| admitted_entity_ids.contains(speaker))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    if entity_ids.is_empty() {
        return Ok(());
    }

    let request = AccumulationRequest {
        journal_root: journal_root.to_path_buf(),
        day: key.day.clone(),
        stream_layout: key.stream_layout,
        stream: key.stream.clone(),
        segment_key: key.segment_key.clone(),
        source: source.clone(),
        now_ms,
        encoder: solstone_core_entity::unresolved_encoder(),
        labels: output
            .labels
            .iter()
            .map(|label| AccumulationLabel {
                sentence_id: label.sentence_id,
                speaker: label.speaker.clone(),
                confidence: label.confidence.clone(),
                method: label.method.clone(),
            })
            .collect(),
        embeddings: embeddings
            .statements
            .into_iter()
            .map(|(sentence_id, values)| AccumulationEmbedding {
                sentence_id,
                values,
            })
            .collect(),
        entity_ids,
    };

    match accumulate_voiceprints_checked(&request, &backfill_checkpoint) {
        Ok(
            AccumulationOutcome::Completed { .. }
            | AccumulationOutcome::NothingEligible { .. }
            | AccumulationOutcome::NoOwnerCentroid { .. },
        ) => Ok(()),
        Ok(AccumulationOutcome::IdentityInvalid { .. }) => {
            Err(OWNER_IDENTITY_INVALID_REASON.to_owned())
        }
        Err(err) => Err(err.to_string()),
    }
}

pub fn labels_json(output: &crate::resolve::ResolveOutput) -> Vec<Value> {
    let bound = output.metadata.source_sha256.is_some();
    output
        .labels
        .iter()
        .map(|label| label_json(label, bound))
        .collect()
}

fn label_json(label: &crate::layer1::Label, bound: bool) -> Value {
    // The acoustic pass may run before words arrive. Keep those diagnostics
    // in memory; a later transcript cannot inherit their positional identities.
    if !bound {
        return serde_json::json!({"sentence_id":label.sentence_id, "attribution_policy":2,"speaker":null});
    }
    let mut value = serde_json::json!({"sentence_id":label.sentence_id, "attribution_policy":2});
    let object = value.as_object_mut().expect("label is an object");
    object.insert("speaker".to_owned(), serde_json::json!(label.speaker));
    if let Some(candidate) = &label.candidate {
        object.insert("candidate".to_owned(), Value::String(candidate.clone()));
    }
    if let Some(confidence) = &label.confidence {
        object.insert("confidence".to_owned(), Value::String(confidence.clone()));
    }
    if let Some(method) = &label.method {
        object.insert("method".to_owned(), Value::String(method.clone()));
    }
    if let Some(owner_margin_declined) = label.owner_margin_declined {
        object.insert(
            "owner_margin_declined".to_owned(),
            Value::Bool(owner_margin_declined),
        );
    }
    if let Some(acoustic_margin_declined) = label.acoustic_margin_declined {
        object.insert(
            "acoustic_margin_declined".to_owned(),
            Value::Bool(acoustic_margin_declined),
        );
    }
    value
}

pub fn metadata_json(output: &crate::resolve::ResolveOutput) -> Map<String, Value> {
    let metadata = &output.metadata;
    let mut value = Map::new();
    value.insert("attribution_policy".into(), Value::from(2));
    value.insert("source".into(), serde_json::json!(output.source));
    value.insert(
        "source_sha256".into(),
        serde_json::json!(metadata.source_sha256),
    );
    value.insert(
        "owner_centroid_last_refreshed_at".to_owned(),
        metadata
            .owner_centroid_last_refreshed_at
            .clone()
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    value.insert(
        "voiceprint_versions".to_owned(),
        Value::Object(
            metadata
                .voiceprint_versions
                .iter()
                .map(|(entity_id, version)| (entity_id.clone(), Value::from(*version)))
                .collect(),
        ),
    );
    value.insert(
        "candidate_evidence".to_owned(),
        Value::Array(
            metadata
                .candidate_evidence
                .iter()
                .map(|evidence| {
                    serde_json::json!({"entity_id":evidence.entity_id,"sources":evidence.sources})
                })
                .collect(),
        ),
    );
    if metadata.source_sha256.is_some() && !metadata.tested_voiceprints.is_empty() {
        value.insert(
            "tested_voiceprints".to_owned(),
            Value::Array(
                metadata
                    .tested_voiceprints
                    .iter()
                    .map(|entity_id| Value::String(entity_id.clone()))
                    .collect(),
            ),
        );
    }
    if let Some(gaps) = &metadata.candidate_evidence_gaps {
        value.insert(
            "candidate_evidence_gaps".to_owned(),
            Value::Array(
                gaps.iter()
                    .map(|gap| serde_json::json!({"source":gap.source,"reason":gap.reason}))
                    .collect(),
            ),
        );
    }
    value
}

fn has_audio_embeddings(sources: &[String]) -> bool {
    sources
        .iter()
        .any(|source| source == "audio" || source.ends_with("_audio"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;
    use crate::backfill_operations::BackfillStatusKind;
    use crate::evidence::{CandidateEvidence, EvidenceGap};
    use crate::layer1::Label;
    use crate::owner_centroid::owner_centroid_file;
    use crate::resolve::{ResolveMetadata, ResolveOutput};
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_journal_io::LockOptions;
    use solstone_core_journal_io::SegmentLayout;

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "solstone-backfill-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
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

    fn classify(payload: &str) -> SpeakerLabelsClass {
        classify_speaker_labels_payload(&serde_json::from_str(payload).unwrap())
    }

    #[test]
    fn four_way_classifier_exact_matches() {
        // Stub
        let stub = r#"{"labels": [], "skipped": true, "reason": "no_owner_centroid"}"#;
        assert_eq!(classify(stub), SpeakerLabelsClass::Stub);
        let minimal_stub = r#"{"labels": [], "skipped": true}"#;
        assert_eq!(classify(minimal_stub), SpeakerLabelsClass::Stub);

        // Protected
        let protected_nonempty = r#"{"labels": [{"sentence_id": 1, "speaker": "person"}]}"#;
        assert_eq!(classify(protected_nonempty), SpeakerLabelsClass::Protected);
        let protected_skipped_false = r#"{"labels": [], "skipped": false}"#;
        assert_eq!(
            classify(protected_skipped_false),
            SpeakerLabelsClass::Protected
        );
        let protected_no_skipped = r#"{"labels": []}"#;
        assert_eq!(
            classify(protected_no_skipped),
            SpeakerLabelsClass::Protected
        );
        let protected_extra_fields =
            r#"{"labels": [{"sentence_id": 1}], "skipped": true, "custom": 123}"#;
        assert_eq!(
            classify(protected_extra_fields),
            SpeakerLabelsClass::Protected
        );

        // Gap
        assert_eq!(classify("{}"), SpeakerLabelsClass::Gap);
        assert_eq!(classify("[]"), SpeakerLabelsClass::Gap);
        assert_eq!(classify(r#"{"labels": null}"#), SpeakerLabelsClass::Gap);
        assert_eq!(
            classify(r#"{"labels": "not an array"}"#),
            SpeakerLabelsClass::Gap
        );
    }

    #[test]
    fn plan_backfill_segments_handles_stubs_and_gaps() {
        let temp = Temp::new();
        let segment_dir = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(segment_dir.join("talents")).unwrap();
        fs::write(segment_dir.join("audio.npz"), b"fake npz").unwrap();

        // No labels file yet
        let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!((plan.selected, plan.gap_skipped), (1, 0));

        fs::write(
            segment_dir.join("talents/speaker_labels.json"),
            r#"{"labels": [], "skipped": true}"#,
        )
        .unwrap();

        let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!(plan.total_scanned, 1);
        assert_eq!(plan.selected, 1);
        assert_eq!(plan.protected_skipped, 0);
        assert_eq!(plan.to_process.len(), 1);

        // Turn labels into a Gap -> that segment is skipped and counted
        for unreadable in ["{}", "", "{invalid json}"] {
            fs::write(segment_dir.join("talents/speaker_labels.json"), unreadable).unwrap();
            let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
            assert_eq!((plan.selected, plan.gap_skipped), (0, 1), "{unreadable:?}");
        }
    }

    #[test]
    fn ac2_backfill_write_preserves_user_prefix_and_persists_full_resolve_output() {
        let temp = Temp::new();
        let segment = temp.path().join("segment");
        fs::create_dir_all(segment.join("talents")).unwrap();
        let preserved = serde_json::json!({
            "sentence_id": 1,
            "speaker": "person-user",
            "method": "user_zzz_test",
            "opaque": {"preserve": [1, 2, 3]},
        });
        fs::write(
            segment.join("talents/speaker_labels.json"),
            serde_json::json!({"labels":[
                preserved.clone(),
                {"sentence_id":2,"speaker":"stale","method":"cluster"}
            ]})
            .to_string(),
        )
        .unwrap();
        let output = ResolveOutput {
            labels: vec![
                Label {
                    sentence_id: 1,
                    candidate: None,
                    speaker: Some("replacement".to_owned()),
                    confidence: Some("high".to_owned()),
                    method: Some("acoustic".to_owned()),
                    owner_margin_declined: None,
                    acoustic_margin_declined: None,
                },
                Label {
                    sentence_id: 2,
                    candidate: Some("fresh".to_owned()),
                    speaker: None,
                    confidence: Some("medium".to_owned()),
                    method: Some("acoustic_cluster".to_owned()),
                    owner_margin_declined: Some(true),
                    acoustic_margin_declined: Some(true),
                },
            ],
            unmatched: vec![],
            unmatched_texts: HashMap::new(),
            source: Some("audio".to_owned()),
            candidates: vec![],
            metadata: ResolveMetadata {
                source_sha256: Some("a".repeat(64)),
                owner_centroid_last_refreshed_at: Some("2026-08-08T00:00:00Z".to_owned()),
                voiceprint_versions: HashMap::from([("fresh".to_owned(), 3)]),
                tested_voiceprints: vec!["fresh".to_owned()],
                candidate_evidence: vec![CandidateEvidence {
                    entity_id: "fresh".to_owned(),
                    sources: vec!["screen".to_owned()],
                }],
                candidate_evidence_gaps: Some(vec![EvidenceGap {
                    source: "meeting".to_owned(),
                    reason: "missing".to_owned(),
                }]),
                voiceprint_gaps: None,
            },
        };

        let mut before_transcription = output.clone();
        before_transcription.metadata.source_sha256 = None;
        let unbound = labels_json(&before_transcription);
        // Readers take a row without the policy for one saved by an earlier
        // release, so every row written now must carry it.
        for row in labels_json(&output).iter().chain(&unbound) {
            assert_eq!(row["attribution_policy"], 2, "{row}");
        }
        assert!(
            unbound
                .iter()
                .all(|row| row["speaker"].is_null() && row.get("candidate").is_none())
        );
        assert_eq!(
            metadata_json(&before_transcription)["source_sha256"],
            Value::Null
        );
        assert!(
            metadata_json(&before_transcription)
                .get("tested_voiceprints")
                .is_none(),
            "unbound pre-transcript runs must omit tested_voiceprints"
        );
        write_resolved_backfill_labels(&segment, &output).unwrap();
        let saved: Value =
            serde_json::from_slice(&fs::read(segment.join("talents/speaker_labels.json")).unwrap())
                .unwrap();
        assert_eq!(saved["labels"][0], preserved);
        assert_eq!(saved["labels"][1]["speaker"], Value::Null);
        assert_eq!(saved["labels"][1]["candidate"], "fresh");
        assert_eq!(saved["labels"][1]["attribution_policy"], 2);
        assert_eq!(saved["attribution_policy"], 2);
        assert_eq!(saved["source"], "audio");
        assert_eq!(saved["labels"][1]["owner_margin_declined"], true);
        assert_eq!(saved["labels"][1]["acoustic_margin_declined"], true);
        assert_eq!(
            saved["owner_centroid_last_refreshed_at"],
            "2026-08-08T00:00:00Z"
        );
        assert_eq!(saved["voiceprint_versions"], serde_json::json!({"fresh":3}));
        assert_eq!(saved["tested_voiceprints"], serde_json::json!(["fresh"]));
        assert_eq!(
            saved["candidate_evidence"],
            serde_json::json!([{"entity_id":"fresh","sources":["screen"]}])
        );
        assert_eq!(
            saved["candidate_evidence_gaps"],
            serde_json::json!([{"source":"meeting","reason":"missing"}])
        );
    }

    #[test]
    fn full_4_way_classifier_truth_table() {
        // 1. Stub: empty labels array AND skipped == true (bool)
        assert_eq!(
            classify(r#"{"labels": [], "skipped": true}"#),
            SpeakerLabelsClass::Stub
        );

        // 2. Protected: any other object with labels array
        assert_eq!(
            classify(r#"{"labels": [{"speaker": "p1"}], "skipped": true}"#),
            SpeakerLabelsClass::Protected
        );
        assert_eq!(
            classify(r#"{"labels": [], "skipped": false}"#),
            SpeakerLabelsClass::Protected
        );
        assert_eq!(classify(r#"{"labels": []}"#), SpeakerLabelsClass::Protected);
        assert_eq!(
            classify(r#"{"labels": [], "skipped": "true"}"#),
            SpeakerLabelsClass::Protected
        );
        assert_eq!(
            classify(r#"{"labels": [], "skipped": null}"#),
            SpeakerLabelsClass::Protected
        );
        assert_eq!(
            classify(r#"{"labels": [{"speaker": "p1"}], "extra_custom_field": 123}"#),
            SpeakerLabelsClass::Protected
        );

        // 3. Gap: {}, [], missing/non-array labels
        assert_eq!(classify("{}"), SpeakerLabelsClass::Gap);
        assert_eq!(classify("[]"), SpeakerLabelsClass::Gap);
        assert_eq!(
            classify(r#"{"labels": "not an array"}"#),
            SpeakerLabelsClass::Gap
        );
        assert_eq!(classify(r#"{"labels": 123}"#), SpeakerLabelsClass::Gap);
        assert_eq!(classify(r#"{"labels": null}"#), SpeakerLabelsClass::Gap);
    }

    #[test]
    fn same_tick_bound_transcript_is_refreshed_only_when_its_content_changed() {
        let root = Temp::new();
        let segment = root.path();
        let labels = segment.join("sidecar.json");
        let source = segment.join("audio.jsonl");
        let original = b"first line";
        let corrected = b"other line";
        let payload = serde_json::json!({"source":"audio","source_sha256":
            solstone_core_speaker_id::labels::compute_bytes_sha256(original)});
        fs::write(&labels, payload.to_string()).unwrap();
        fs::write(&source, original).unwrap();
        let tick = filetime::FileTime::from_last_modification_time(&fs::metadata(&labels).unwrap());
        filetime::set_file_mtime(&source, tick).unwrap();
        assert!(!transcript_refresh(segment, &labels, &payload).is_some_and(Refresh::required));
        fs::write(&source, corrected).unwrap();
        filetime::set_file_mtime(&source, tick).unwrap();
        assert_eq!(
            fs::metadata(&source).unwrap().modified().unwrap(),
            fs::metadata(&labels).unwrap().modified().unwrap()
        );
        assert!(transcript_refresh(segment, &labels, &payload).is_some_and(Refresh::required));
    }

    #[test]
    fn bounded_maintenance_rotates_only_unversioned_machine_segments() {
        let temp = Temp::new();
        let owner = temp.path().join("entities/owner");
        fs::create_dir_all(&owner).unwrap();
        fs::write(
            owner.join("entity.json"),
            serde_json::json!({"id":"owner","name":"Owner","type":"Person","is_principal":true})
                .to_string(),
        )
        .unwrap();
        let centroid = owner_centroid_file(temp.path(), "owner").unwrap();
        fs::create_dir_all(centroid.parent().unwrap()).unwrap();
        fs::write(centroid, b"saved").unwrap();
        for index in 0..13 {
            let seg = temp
                .path()
                .join(format!("chronicle/20260808/mic/12{index:02}00_300"));
            fs::create_dir_all(seg.join("talents")).unwrap();
            fs::write(seg.join("audio.npz"), b"fixture").unwrap();
            let row = match index {
                11 => serde_json::json!({"labels":[{"method":"user_corrected","speaker":"p"}]}),
                12 => {
                    serde_json::json!({"attribution_policy":2,"labels":[{"method":"acoustic","speaker":"p"}]})
                }
                _ => serde_json::json!({"labels":[
                    {"sentence_id":1,"method":"acoustic","speaker":"p","confidence":"high"},
                    {"sentence_id":2,"method":"owner_centroid","speaker":"owner","confidence":"low"}
                ]}),
            };
            if index < 11 {
                // Saved before the policy: still named while it waits its turn.
                for row in row["labels"].as_array().unwrap() {
                    assert!(solstone_core_speaker_id::attribution::matched_speaker(row).is_some());
                }
            }
            fs::write(seg.join("talents/speaker_labels.json"), row.to_string()).unwrap();
        }
        let first = plan_backfill_with_legacy_limit(temp.path(), false, Some(0)).unwrap();
        let second = plan_backfill_with_legacy_limit(temp.path(), false, Some(1)).unwrap();
        assert_eq!(first.selected, 8);
        assert_eq!(first.protected_skipped, 5);
        let all: std::collections::HashSet<_> = first
            .to_process
            .iter()
            .chain(&second.to_process)
            .map(|row| row.segment_key.as_str())
            .collect();
        assert_eq!(all.len(), 11);
        assert!(!all.contains("121100_300") && !all.contains("121200_300"));
        assert_eq!(
            plan_backfill_with_legacy_limit(temp.path(), false, None)
                .unwrap()
                .selected,
            0
        );
    }

    #[test]
    fn reattribute_false_skips_protected_byte_identical_and_reattribute_true_selects() {
        let temp = Temp::new();
        let segment_dir = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(segment_dir.join("talents")).unwrap();
        let protected_bytes = b"{\"labels\":[{\"speaker\":\"p1\",\"method\":\"cluster\"}]}\n";
        let label_path = segment_dir.join("talents/speaker_labels.json");
        fs::write(&label_path, protected_bytes).unwrap();
        fs::write(segment_dir.join("audio.npz"), b"fake npz").unwrap();

        // reattribute: false -> skips protected, leaving bytes identical
        let plan_false = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!(plan_false.total_scanned, 1);
        assert_eq!(plan_false.selected, 0);
        assert_eq!(plan_false.protected_skipped, 1);
        assert_eq!(fs::read(&label_path).unwrap(), protected_bytes);

        // reattribute: true -> selects protected
        let plan_true = plan_backfill_with_legacy_limit(temp.path(), true, None).unwrap();
        assert_eq!(plan_true.total_scanned, 1);
        assert_eq!(plan_true.selected, 1);
        assert_eq!(plan_true.protected_skipped, 0);
    }

    #[test]
    fn one_broken_labels_file_leaves_the_rest_and_placeholders_wait_for_a_saved_voice() {
        let temp = Temp::new();
        let segment = |name: &str, labels: &[u8]| {
            let dir = temp.path().join("chronicle/20260808/mic").join(name);
            fs::create_dir_all(dir.join("talents")).unwrap();
            fs::write(dir.join("audio.npz"), b"fake npz").unwrap();
            if !labels.is_empty() {
                fs::write(dir.join("talents/speaker_labels.json"), labels).unwrap();
            }
        };
        segment("120000_300", b"{broken json");
        segment("120500_300", b"");
        segment(
            "121000_300",
            br#"{"labels": [], "skipped": true, "reason": "no_owner_centroid"}"#,
        );
        let owner = temp.path().join("entities/owner");
        fs::create_dir_all(&owner).unwrap();
        fs::write(
            owner.join("entity.json"),
            serde_json::json!({"id":"owner","name":"owner","type":"Person","is_principal":true})
                .to_string(),
        )
        .unwrap();

        // No saved voice: the broken file is skipped, the unlabelled segment is
        // still planned, and the placeholder is not walked again.
        let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        let planned: Vec<_> = plan
            .to_process
            .iter()
            .map(|k| k.segment_key.as_str())
            .collect();
        assert_eq!(planned, ["120500_300"]);
        assert_eq!((plan.gap_skipped, plan.stub_skipped), (1, 1));

        // Re-attribution walks the placeholder regardless.
        assert_eq!(
            plan_backfill_with_legacy_limit(temp.path(), true, None)
                .unwrap()
                .stub_skipped,
            0
        );

        // Once the owner saves a voice, the placeholder is planned again.
        let centroid = owner_centroid_file(temp.path(), "owner").unwrap();
        fs::create_dir_all(centroid.parent().unwrap()).unwrap();
        fs::write(&centroid, b"saved").unwrap();
        let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        let planned: Vec<_> = plan
            .to_process
            .iter()
            .map(|k| k.segment_key.as_str())
            .collect();
        assert_eq!(planned, ["120500_300", "121000_300"]);
        assert_eq!((plan.gap_skipped, plan.stub_skipped), (1, 0));
    }

    #[test]
    fn a_retired_model_recording_with_unreadable_labels_is_counted_as_unreadable() {
        use std::io::{Cursor, Write};

        let temp = Temp::new();
        let segment = temp.path().join("chronicle/20260410/mic/120000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        // No encoder member: the retired model wrote this file.
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        archive.start_file("embeddings.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<f4",
                "(1, 256)",
                &[0_u8; 1024],
            ))
            .unwrap();
        archive.start_file("statement_ids.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<i4",
                "(1,)",
                &1_i32.to_le_bytes(),
            ))
            .unwrap();
        fs::write(
            segment.join("audio.npz"),
            archive.finish().unwrap().into_inner(),
        )
        .unwrap();
        assert!(crate::retired_model::recording_from_retired_model(&segment));

        let labels = segment.join("talents/speaker_labels.json");
        for (stored, unreadable, nothing_to_clear) in [
            (r#"{"labels":[{"sentence_id":1,"#, 1, 0),
            (
                r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_assigned"}]}"#,
                0,
                1,
            ),
        ] {
            fs::write(&labels, stored).unwrap();
            let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
            assert_eq!(plan.selected, 0, "{plan:?}");
            assert_eq!(
                (plan.gap_skipped, plan.retired_skipped),
                (unreadable, nothing_to_clear),
                "{plan:?}"
            );
        }
    }

    #[test]
    fn gap_then_repair_to_stub_or_protected() {
        let temp = Temp::new();
        let segment_dir = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(segment_dir.join("talents")).unwrap();
        let label_path = segment_dir.join("talents/speaker_labels.json");
        fs::write(&label_path, b"{broken json").unwrap();
        fs::write(segment_dir.join("audio.npz"), b"fake npz").unwrap();

        // Gap is skipped, never selected
        let plan_gap = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!((plan_gap.selected, plan_gap.gap_skipped), (0, 1));

        // Repair to stub -> selects
        fs::write(&label_path, r#"{"labels": [], "skipped": true}"#).unwrap();
        let plan_stub = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!(plan_stub.selected, 1);

        // Repair to protected + reattribute:false -> skips
        fs::write(
            &label_path,
            r#"{"labels": [{"speaker": "p1"}], "skipped": false}"#,
        )
        .unwrap();
        let plan_prot = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!(plan_prot.selected, 0);
        assert_eq!(plan_prot.protected_skipped, 1);
    }

    #[test]
    fn no_embedding_skip_and_unreadable_npz_produces_member_error() {
        let temp = Temp::new();
        let seg_no_audio = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(seg_no_audio.join("talents")).unwrap();
        fs::write(
            seg_no_audio.join("talents/speaker_labels.json"),
            r#"{"labels": [], "skipped": true}"#,
        )
        .unwrap();

        let plan = plan_backfill_with_legacy_limit(temp.path(), false, None).unwrap();
        assert_eq!(plan.total_scanned, 1);
        assert_eq!(plan.skipped_no_embeddings, 1);
        assert_eq!(plan.selected, 0);

        // Unreadable declared npz fails loud rather than skip
        fs::write(
            seg_no_audio.join("audio.npz"),
            b"corrupt npz bytes not a zip",
        )
        .unwrap();
        let seg_key = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".to_owned(),
            segment_key: "120000_300".to_owned(),
        };
        let (outcome, error) =
            execute_backfill_member(temp.path(), &seg_key, &seg_no_audio, true, false, 1);
        assert_eq!(outcome, BackfillCheckpointOutcome::Error);
        assert!(error.is_some());
    }

    fn report_only_resolving_fixture(root: &Path) -> (PathBuf, BackfillSegmentKey) {
        use std::io::{Cursor, Write};
        principal(root);
        let mut owner_vec = vec![0.0_f32; 256];
        owner_vec[0] = 1.0;
        crate::owner_centroid::write_owner_centroid(
            root,
            "owner",
            &crate::owner_centroid::OwnerCentroidWriteInput {
                centroid: owner_vec,
                cluster_size: 1,
                timestamp: "2026-08-08T00:00:00Z".into(),
                evidence_tier: "test".into(),
            },
        )
        .unwrap();

        let alice_dir = root.join("entities/alice_smith");
        fs::create_dir_all(&alice_dir).unwrap();
        fs::write(
            alice_dir.join("entity.json"),
            serde_json::json!({"id":"alice_smith","name":"Alice Smith","type":"Person"})
                .to_string(),
        )
        .unwrap();
        let mut alice_vec = vec![0.0_f32; 256];
        alice_vec[1] = 1.0;
        solstone_core_entity::save_voiceprints_batch(
            root,
            "alice_smith",
            &[solstone_core_entity::VoiceprintItem {
                embedding: alice_vec,
                metadata: serde_json::json!({
                    "day": "20260807",
                    "segment_key": "100000_300",
                    "source": "audio",
                    "stream": "mic",
                    "sentence_id": 1,
                }),
            }],
            &solstone_core_entity::EncoderIdentity {
                id: "wespeaker-resnet34-256".to_owned(),
                sha256: "0000000000000000000000000000000000000000000000000000000000000000"
                    .to_owned(),
                width: 256,
            },
        )
        .unwrap();

        let evidence_path = root.join("awareness/voiceprint_evidence.json");
        fs::create_dir_all(evidence_path.parent().unwrap()).unwrap();
        fs::write(&evidence_path, br#"{"stale":true}"#).unwrap();

        let segment = root
            .join("chronicle")
            .join("20260808")
            .join("mic")
            .join("120000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        let mut seg_vec = vec![0.0_f32; 256];
        seg_vec[2] = 1.0;
        let floats = seg_vec
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect::<Vec<_>>();
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        archive.start_file("embeddings.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy("<f4", "(1, 256)", &floats))
            .unwrap();
        archive.start_file("statement_ids.npy", options).unwrap();
        archive
            .write_all(&solstone_core_npy::write_npy(
                "<i4",
                "(1,)",
                &1_i32.to_le_bytes(),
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
            segment.join("audio.npz"),
            archive.finish().unwrap().into_inner(),
        )
        .unwrap();
        fs::write(segment.join("talents/speakers.json"), r#"["Alice"]"#).unwrap();

        let key = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream: "mic".to_owned(),
            segment_key: "120000_300".to_owned(),
            stream_layout: SegmentLayout::Named,
        };
        (segment, key)
    }

    fn filtered_journal_snapshot(
        root: &Path,
        ignore_backfill_ledger: bool,
    ) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let locks_dir = root.join("health").join("locks");
        let ledger = root.join("speakers").join("backfill-operations.jsonl");
        let ledger_lock = root.join("speakers").join("backfill-operations.jsonl.lock");
        collect_all_files(root)
            .into_iter()
            .filter(|(path, _)| {
                if path.starts_with(&locks_dir) {
                    return false;
                }
                if ignore_backfill_ledger && (path == &ledger || path == &ledger_lock) {
                    return false;
                }
                true
            })
            .collect()
    }

    #[test]
    fn execute_backfill_member_report_only_leaves_journal_unchanged_and_commit_writes() {
        let temp = Temp::new();
        let (segment, key) = report_only_resolving_fixture(temp.path());
        let evidence_path = temp.path().join("awareness/voiceprint_evidence.json");
        let stale_evidence = fs::read(&evidence_path).unwrap();
        let before = filtered_journal_snapshot(temp.path(), false);

        let (outcome, err) = execute_backfill_member(temp.path(), &key, &segment, false, false, 1);
        assert_eq!(outcome, BackfillCheckpointOutcome::Processed, "err={err:?}");
        assert!(err.is_none());

        let after = filtered_journal_snapshot(temp.path(), false);
        assert_eq!(
            after, before,
            "report-only backfill must not mutate any journal file"
        );
        assert!(!temp.path().join("entities/ambiguities.jsonl").exists());
        assert!(!temp.path().join("entities/ambiguities.jsonl.lock").exists());
        assert!(!segment.join("talents/speaker_labels.json").exists());
        assert_eq!(fs::read(&evidence_path).unwrap(), stale_evidence);

        // Positive control: commit=true on the same fixture writes labels,
        // ambiguity observation, and refreshed voiceprint evidence.
        let (commit_outcome, commit_err) =
            execute_backfill_member(temp.path(), &key, &segment, true, false, 1);
        assert_eq!(
            commit_outcome,
            BackfillCheckpointOutcome::Processed,
            "err={commit_err:?}"
        );
        assert!(commit_err.is_none());
        assert!(segment.join("talents/speaker_labels.json").exists());
        assert!(temp.path().join("entities/ambiguities.jsonl").exists());
        assert_ne!(fs::read(&evidence_path).unwrap(), stale_evidence);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn report_only_mode_only_changes_backfill_operations_ledger() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let (segment, key) = report_only_resolving_fixture(temp.path());
        let evidence_path = temp.path().join("awareness/voiceprint_evidence.json");
        let stale_evidence = fs::read(&evidence_path).unwrap();
        let before = filtered_journal_snapshot(temp.path(), true);

        let req = crate::backfill_coordinator::StartBackfillRequest {
            operation_id: Some("bfop-report-only".to_owned()),
            commit: false,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        let status = crate::backfill_coordinator::run_backfill_blocking(temp.path(), &req).unwrap();
        assert_eq!(status.status, BackfillStatusKind::Done);
        assert_eq!(status.error_count, 0);

        let ledger_path = crate::backfill_operations::backfill_operations_path(temp.path());
        let rows = crate::backfill_operations::load_backfill_operations(&ledger_path).unwrap();
        let folded = crate::backfill_operations::fold_backfill_operation(&rows, "bfop-report-only")
            .unwrap()
            .expect("folded operation");
        assert_eq!(
            folded.checkpointed_segments.get(&key),
            Some(&BackfillCheckpointOutcome::Processed),
            "segment must be Processed (not Skipped) so resolve() actually ran"
        );

        let after = filtered_journal_snapshot(temp.path(), true);
        assert_eq!(
            after, before,
            "report-only coordinator must not create, modify, or delete files outside backfill-operations.jsonl*"
        );
        assert!(!temp.path().join("entities/ambiguities.jsonl").exists());
        assert!(!temp.path().join("entities/ambiguities.jsonl.lock").exists());
        assert!(!segment.join("talents/speaker_labels.json").exists());
        assert_eq!(fs::read(&evidence_path).unwrap(), stale_evidence);
    }

    #[test]
    fn accumulation_false_leaves_voiceprint_bytes_and_counts_unchanged() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = Temp::new();
        let vp_dir = temp.path().join("speakers/voiceprints");
        fs::create_dir_all(&vp_dir).unwrap();
        fs::write(vp_dir.join("owner.npz"), b"mock voiceprint data").unwrap();

        let vp_files_before = collect_all_files(&vp_dir);

        let seg = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(
            seg.join("talents/speaker_labels.json"),
            r#"{"labels": [], "skipped": true}"#,
        )
        .unwrap();

        let req = crate::backfill_coordinator::StartBackfillRequest {
            operation_id: Some("bfop-no-accum".to_owned()),
            commit: true,
            reattribute: false,
            accumulation: false,
            now_ms: 1,
        };
        let _ = crate::backfill_coordinator::start_backfill(temp.path(), &req).unwrap();

        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(20));
            if let Some(s) =
                crate::backfill_coordinator::backfill_status(temp.path(), "bfop-no-accum").unwrap()
                && s.status == BackfillStatusKind::Done
            {
                break;
            }
        }

        let vp_files_after = collect_all_files(&vp_dir);
        assert_eq!(vp_files_before, vp_files_after);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn entity_trust_contention_produces_member_error_and_retry_succeeds() {
        let temp = Temp::new();
        let seg = temp.path().join("chronicle/20260808/mic/120000_300");
        fs::create_dir_all(seg.join("talents")).unwrap();

        // Hold entity-trust lock externally
        let lock_file = temp.path().join("health/locks/entity-trust");
        fs::create_dir_all(lock_file.parent().unwrap()).unwrap();
        let lock_guard = solstone_core_journal_io::hold_lock(
            &lock_file,
            LockOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            },
        )
        .unwrap();

        let seg_key = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".to_owned(),
            segment_key: "120000_300".to_owned(),
        };

        // When locked, execute returns Error
        let (outcome, err) = execute_backfill_member(temp.path(), &seg_key, &seg, true, false, 1);
        assert_eq!(outcome, BackfillCheckpointOutcome::Error);
        assert!(err.is_some());

        // Release lock
        drop(lock_guard);
    }

    fn collect_all_files(root: &Path) -> HashMap<PathBuf, Vec<u8>> {
        let mut map = HashMap::new();
        if !root.exists() {
            return map;
        }
        let mut dirs = vec![root.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        dirs.push(path);
                    } else if path.is_file()
                        && let Ok(bytes) = fs::read(&path)
                    {
                        map.insert(path, bytes);
                    }
                }
            }
        }
        map
    }

    /// A segment with one embedded statement and no labels yet.
    fn embedded_segment(root: &Path, day: &str) -> PathBuf {
        let segment = root
            .join("chronicle")
            .join(day)
            .join("mic")
            .join("120000_300");
        crate::long_job::test_control::one_line(&segment, 0);
        segment
    }

    fn principal(root: &Path) {
        let owner = root.join("entities/owner");
        fs::create_dir_all(&owner).unwrap();
        fs::write(
            owner.join("entity.json"),
            serde_json::json!({"id":"owner","name":"owner","type":"Person","is_principal":true})
                .to_string(),
        )
        .unwrap();
    }

    fn run_backfill(root: &Path, operation_id: &str, commit: bool, reattribute: bool) {
        let request = crate::backfill_coordinator::StartBackfillRequest {
            operation_id: Some(operation_id.to_owned()),
            commit,
            reattribute,
            accumulation: false,
            now_ms: 1,
        };
        let status = solstone_core_system::owner_ask::with_fixed_clock(
            crate::activity_reresolution::relabel_fixture::now(),
            || crate::backfill_coordinator::run_backfill_blocking(root, &request).unwrap(),
        );
        assert_eq!(status.status, BackfillStatusKind::Done, "{operation_id}");
    }

    #[test]
    fn a_backfilled_recording_reads_the_people_once() {
        let temp = Temp::new();
        principal(temp.path());
        let mut centroid = vec![0.0_f32; 256];
        centroid[0] = 1.0;
        crate::owner_centroid::write_owner_centroid(
            temp.path(),
            "owner",
            &crate::owner_centroid::OwnerCentroidWriteInput {
                centroid,
                cluster_size: 1,
                timestamp: "2026-08-08T00:00:00Z".into(),
                evidence_tier: "test".into(),
            },
        )
        .unwrap();
        let segment = embedded_segment(temp.path(), "20260808");
        let key = BackfillSegmentKey {
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "mic".to_owned(),
            segment_key: "120000_300".to_owned(),
        };

        solstone_core_entity::reset_test_counters();
        let (outcome, error) = execute_backfill_member(temp.path(), &key, &segment, true, false, 1);

        assert_eq!(error, None, "{outcome:?}");
        assert!(segment.join("talents/speaker_labels.json").is_file());
        assert_eq!(solstone_core_entity::entities_dir_listing_count(), 1);
    }

    /// Stopped at any log row or turn and run again, the catch-up leaves the
    /// labels of a run nobody stopped. When it also collects voice samples, the
    /// labels say how many there were, which a repeated batch raises, so there
    /// it's the samples that must match.
    #[test]
    fn a_catch_up_stopped_anywhere_and_resumed_ends_like_one_nobody_stopped() {
        use crate::long_job::test_control;
        use solstone_core_entity::{VoiceprintItem, load_entity_voiceprints_file};
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Mira's voice is known from a line the owner says is hers, and is in
        // three other recordings.
        let journal = || {
            let temp = Temp::new();
            let root = temp.path();
            principal(root);
            crate::owner_centroid::write_owner_centroid(
                root,
                "owner",
                &crate::owner_centroid::OwnerCentroidWriteInput {
                    centroid: test_control::voice(0),
                    cluster_size: 1,
                    timestamp: "2026-08-08T00:00:00Z".into(),
                    evidence_tier: "test".into(),
                },
            )
            .unwrap();
            let mira = root.join("entities/mira");
            fs::create_dir_all(&mira).unwrap();
            let identity = serde_json::json!({"id": "mira", "name": "Mira", "type": "Person"});
            fs::write(mira.join("entity.json"), identity.to_string()).unwrap();
            for day in ["20260805", "20260806", "20260807", "20260808"] {
                let segment = embedded_segment(root, day);
                test_control::one_line(&segment, 1);
                if day == "20260805" {
                    let label = serde_json::json!({"labels": [{"sentence_id": 1, "speaker": "mira", "method": "user_assigned", "confidence": "high"}]});
                    fs::create_dir_all(segment.join("talents")).unwrap();
                    fs::write(
                        segment.join("talents/speaker_labels.json"),
                        label.to_string(),
                    )
                    .unwrap();
                }
            }
            let known = VoiceprintItem {
                embedding: test_control::voice(1),
                metadata: serde_json::json!({
                    "day": "20260805", "stream": "mic", "stream_layout": "named",
                    "segment_key": "120000_300", "source": "audio", "sentence_id": 1,
                    "added_at": 1_785_000_000_000_i64,
                }),
            };
            let encoder = solstone_core_entity::unresolved_encoder();
            solstone_core_entity::save_voiceprints_batch(root, "mira", &[known], &encoder).unwrap();
            temp
        };
        let samples = |root: &Path| {
            let mut rows = load_entity_voiceprints_file(root, "mira").unwrap().metadata;
            rows.sort();
            rows
        };
        let labels = |root: &Path| {
            collect_all_files(&root.join("chronicle"))
                .into_iter()
                .map(|(path, bytes)| (path.strip_prefix(root).unwrap().to_path_buf(), bytes))
                .collect::<HashMap<_, _>>()
        };
        for accumulation in [false, true] {
            let request = crate::backfill_coordinator::StartBackfillRequest {
                operation_id: Some("bfop-stop".to_owned()),
                commit: true,
                reattribute: false,
                accumulation,
                now_ms: 1_788_000_000_000,
            };
            let run = |root: &Path| {
                let status =
                    crate::backfill_coordinator::run_backfill_blocking(root, &request).unwrap();
                assert_eq!(status.status, BackfillStatusKind::Done);
            };
            let whole = journal();
            test_control::stop_after(None);
            run(whole.path());
            let points = test_control::passed();
            let expected = (labels(whole.path()), samples(whole.path()));
            let named = expected
                .0
                .iter()
                .filter(|(path, _)| path.ends_with("talents/speaker_labels.json"))
                .filter(|(_, bytes)| String::from_utf8_lossy(bytes).contains("mira"));
            assert_eq!(named.count(), 4);
            assert_eq!(expected.1.len(), if accumulation { 4 } else { 1 });

            std::thread::scope(|scope| {
                for point in 0..points {
                    let (journal, run, labels, samples) = (&journal, &run, &labels, &samples);
                    let (request, expected) = (&request, &expected);
                    scope.spawn(move || {
                        let temp = journal();
                        test_control::stop_after(Some(point));
                        let _ = std::panic::catch_unwind(|| {
                            crate::backfill_coordinator::run_backfill_blocking(temp.path(), request)
                        });
                        assert_eq!(test_control::left(), None, "point {point} never came");
                        run(temp.path());
                        assert_eq!(samples(temp.path()), expected.1, "point {point}");
                        if !accumulation {
                            assert_eq!(labels(temp.path()), expected.0, "point {point}");
                        }
                    });
                }
            });
            // Two points a row (accepted, started, prepared, one batch, completed)
            // and one a recording that was selected.
            assert!(points > 2 * 5 + 2, "{points}");
        }
    }

    #[test]
    fn a_backfill_that_names_no_one_before_or_after_asks_nothing() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use crate::activity_reresolution::relabel_fixture::{OLD, RECENT, activities};
        for (commit, ask_store_damaged) in [(false, false), (true, false), (true, true)] {
            let temp = Temp::new();
            principal(temp.path());
            activities(temp.path(), "120000_300", &[RECENT, OLD]);
            let segments = [RECENT, OLD].map(|day| embedded_segment(temp.path(), day));
            let ask_store = temp.path().join("health/owner-asks.json");
            if ask_store_damaged {
                fs::create_dir_all(ask_store.parent().unwrap()).unwrap();
                fs::write(&ask_store, "{").unwrap();
            }
            run_backfill(
                temp.path(),
                &format!("bfop-ask-{commit}-{ask_store_damaged}"),
                commit,
                false,
            );
            for segment in &segments {
                assert_eq!(
                    segment.join("talents/speaker_labels.json").exists(),
                    commit,
                    "{commit}"
                );
            }
            // Labels written where there were none still name no one.
            if ask_store_damaged {
                assert_eq!(fs::read_to_string(&ask_store).unwrap(), "{");
            } else {
                assert!(!ask_store.exists(), "{commit}");
            }
        }
    }

    #[test]
    fn a_backfill_that_withdraws_a_name_asks_one_correction_per_day_however_old() {
        let _backfill = crate::backfill_coordinator::COORDINATOR_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use crate::activity_reresolution::relabel_fixture::{
            OLD, RECENT, activities, asked, both_days,
        };
        use solstone_core_system::owner_ask::RELABEL_CAUSE;
        let temp = Temp::new();
        principal(temp.path());
        activities(temp.path(), "120000_300", &[RECENT, OLD]);
        let segments = [RECENT, OLD].map(|day| embedded_segment(temp.path(), day));
        // Each recording names a guest no saved voice can match any more.
        let name_the_guest = || {
            for segment in &segments {
                fs::create_dir_all(segment.join("talents")).unwrap();
                fs::write(
                    segment.join("talents/speaker_labels.json"),
                    serde_json::json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"acoustic","confidence":"high","attribution_policy":2}]})
                        .to_string(),
                )
                .unwrap();
            }
        };
        name_the_guest();
        run_backfill(temp.path(), "bfop-withdraw-1", true, true);
        assert_eq!(asked(temp.path()), both_days(Some(RELABEL_CAUSE)));
        // A later checkpoint on the same days merges into their asks.
        name_the_guest();
        run_backfill(temp.path(), "bfop-withdraw-2", true, true);
        assert_eq!(asked(temp.path()), both_days(Some(RELABEL_CAUSE)));
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod publication_fence {
    use std::collections::HashMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};
    use solstone_core_entity::{EncoderIdentity, load_entity_voiceprints_file};
    use solstone_core_journal_io::{JournalRoot, LockOptions, SegmentLayout, hold_lock};
    use solstone_core_speaker_id::labels::LabelsError;
    use solstone_core_system::queue::CallableTaskContext;

    use super::write_resolved_backfill_labels;
    use crate::backfill_operations::with_backfill_task_checkpoint;
    use crate::layer1::Label;
    use crate::owner_centroid::{OwnerCentroidWriteInput, write_owner_centroid};
    use crate::resolve::{ResolveMetadata, ResolveOutput};
    use crate::voiceprint_accumulation::{
        AccumulationEmbedding, AccumulationLabel, AccumulationOutcome, AccumulationRequest,
        EntityWriteStatus, accumulate_voiceprints_checked,
    };

    use std::sync::{Condvar, Mutex};

    const WAIT_TIMEOUT: Duration = Duration::from_secs(10);

    struct Signal {
        state: Mutex<usize>,
        cv: Condvar,
    }

    impl Signal {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                state: Mutex::new(0),
                cv: Condvar::new(),
            })
        }

        fn bump(&self) -> usize {
            let mut guard = self.state.lock().unwrap();
            *guard += 1;
            let value = *guard;
            self.cv.notify_all();
            value
        }

        fn wait_at_least(&self, target: usize, context: &str) {
            let guard = self.state.lock().unwrap();
            let (guard, result) = self
                .cv
                .wait_timeout_while(guard, WAIT_TIMEOUT, |count| *count < target)
                .unwrap();
            assert!(
                *guard >= target && !result.timed_out(),
                "{context} (observed count={}, expected>={target})",
                *guard
            );
        }
    }

    struct Gate {
        open: Mutex<bool>,
        cv: Condvar,
    }

    impl Gate {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                open: Mutex::new(false),
                cv: Condvar::new(),
            })
        }

        fn open(&self) {
            *self.open.lock().unwrap() = true;
            self.cv.notify_all();
        }

        fn wait(&self, context: &str) {
            let guard = self.open.lock().unwrap();
            let (guard, result) = self
                .cv
                .wait_timeout_while(guard, WAIT_TIMEOUT, |open| !*open)
                .unwrap();
            assert!(*guard && !result.timed_out(), "{context}");
        }
    }

    struct ReleaseGateGuard(Arc<Gate>);

    impl Drop for ReleaseGateGuard {
        fn drop(&mut self) {
            self.0.open();
        }
    }

    fn output() -> ResolveOutput {
        ResolveOutput {
            labels: vec![Label {
                sentence_id: 1,
                candidate: None,
                speaker: Some("alice".to_owned()),
                confidence: Some("high".to_owned()),
                method: Some("acoustic".to_owned()),
                owner_margin_declined: None,
                acoustic_margin_declined: None,
            }],
            unmatched: Vec::new(),
            unmatched_texts: HashMap::new(),
            source: Some("transcript".to_owned()),
            candidates: Vec::new(),
            metadata: ResolveMetadata {
                source_sha256: Some("a".repeat(64)),
                owner_centroid_last_refreshed_at: None,
                voiceprint_versions: HashMap::new(),
                tested_voiceprints: Vec::new(),
                candidate_evidence: Vec::new(),
                candidate_evidence_gaps: None,
                voiceprint_gaps: None,
            },
        }
    }

    fn segment() -> (tempfile::TempDir, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let segment = ["chronicle", "20260808", "main", "120000_300"]
            .iter()
            .fold(root.path().to_path_buf(), |path, part| path.join(part));
        fs::create_dir_all(&segment).unwrap();
        (root, segment)
    }

    fn labels_file(segment: &Path) -> PathBuf {
        segment.join("talents/speaker_labels.json")
    }

    #[test]
    fn backfill_owner_publishes_resolved_labels() {
        let (_root, segment) = segment();
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
        with_backfill_task_checkpoint(task, || {
            write_resolved_backfill_labels(&segment, &output()).unwrap();
        });
        let saved: Value =
            serde_json::from_slice(&fs::read(labels_file(&segment)).unwrap()).unwrap();
        assert_eq!(saved["labels"][0]["sentence_id"].as_i64(), Some(1));
        assert_eq!(saved["labels"][0]["speaker"].as_str(), Some("alice"));
    }

    #[test]
    fn label_refusal_while_the_labels_lock_is_held_writes_nothing() {
        let (_root, segment) = segment();
        let path = labels_file(&segment);
        let entered = Signal::new();
        let fail = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let fail_flag = Arc::clone(&fail);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            entered_flag.bump();
            if fail_flag.load(Ordering::Acquire) {
                Err("cancelled".to_owned())
            } else {
                Ok(())
            }
        });
        let worker = {
            let _held = hold_lock(&path, LockOptions::default()).unwrap();
            let segment_for_worker = segment.clone();
            let worker = std::thread::spawn(move || {
                with_backfill_task_checkpoint(task, || {
                    write_resolved_backfill_labels(&segment_for_worker, &output())
                })
            });
            entered.wait_at_least(1, "the task must enter before the sidecar is released");
            std::thread::sleep(Duration::from_millis(25));
            let finished_while_locked = worker.is_finished();
            fail.store(true, Ordering::Release);
            drop(_held);
            assert!(
                !finished_while_locked,
                "the operation must await the actual labels lock"
            );
            worker
        };
        let error = worker.join().unwrap().unwrap_err();
        assert!(matches!(error, LabelsError::PublicationRefused(_)));
        assert!(!path.exists());
    }

    #[test]
    fn label_refusal_after_root_replacement_writes_neither_root() {
        let parent = tempfile::tempdir().unwrap();
        let journal = parent.path().join("journal");
        let segment = journal.join("chronicle/20260808/main/120000_300");
        fs::create_dir_all(&segment).unwrap();
        let bound = JournalRoot::open(&journal).unwrap();
        let release = Gate::new();
        let entered = Signal::new();
        let release_flag = Arc::clone(&release);
        let entered_flag = Arc::clone(&entered);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            entered_flag.bump();
            release_flag.wait("worker waiting for root replacement release");
            bound
                .revalidate_canonical_binding()
                .map_err(|error| error.to_string())
        });
        let _release_guard = ReleaseGateGuard(Arc::clone(&release));
        let segment_for_worker = segment.clone();
        let worker = std::thread::spawn(move || {
            with_backfill_task_checkpoint(task, || {
                write_resolved_backfill_labels(&segment_for_worker, &output())
            })
        });
        entered.wait_at_least(1, "worker must enter checkpoint before root replacement");
        let parked = parent.path().join("parked");
        fs::rename(&journal, &parked).unwrap();
        fs::create_dir(&journal).unwrap();
        release.open();
        let error = worker.join().unwrap().unwrap_err();
        assert!(matches!(error, LabelsError::PublicationRefused(_)));
        assert!(
            !parked
                .join("chronicle/20260808/main/120000_300/talents/speaker_labels.json")
                .exists()
        );
        assert!(
            !journal
                .join("chronicle/20260808/main/120000_300/talents/speaker_labels.json")
                .exists()
        );
    }

    #[test]
    fn label_deadline_while_the_labels_lock_is_held_writes_nothing() {
        let (_root, segment) = segment();
        let path = labels_file(&segment);
        let entered = Signal::new();
        let entered_flag = Arc::clone(&entered);
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_flag = Arc::clone(&calls);
        let deadline_slot: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let deadline_for_task = Arc::clone(&deadline_slot);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            let count = calls_flag.fetch_add(1, Ordering::AcqRel) + 1;
            if count == 1 {
                *deadline_for_task.lock().unwrap() =
                    Some(Instant::now() + Duration::from_millis(80));
                entered_flag.bump();
                return Ok(());
            }
            entered_flag.bump();
            let deadline = deadline_for_task
                .lock()
                .unwrap()
                .expect("deadline armed at pre-lock checkpoint");
            let control = CallableTaskContext {
                reference: "labels-deadline-test".into(),
                cancelled: Arc::new(AtomicBool::new(false)),
                priority: Default::default(),
                deadline,
            };
            if control.is_cancelled() {
                Err("deadline".to_owned())
            } else {
                Ok(())
            }
        });
        let worker = {
            let _held = hold_lock(&path, LockOptions::default()).unwrap();
            let segment_for_worker = segment.clone();
            let worker = std::thread::spawn(move || {
                with_backfill_task_checkpoint(task, || {
                    write_resolved_backfill_labels(&segment_for_worker, &output())
                })
            });
            entered.wait_at_least(1, "worker must enter pre-lock checkpoint before deadline");
            let deadline = deadline_slot
                .lock()
                .unwrap()
                .expect("deadline armed by pre-lock checkpoint");
            if let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                std::thread::sleep(remaining + Duration::from_millis(10));
            }
            let finished_while_locked = worker.is_finished();
            drop(_held);
            assert!(
                !finished_while_locked,
                "the operation must await the actual labels lock"
            );
            worker
        };
        let error = worker.join().unwrap().unwrap_err();
        assert!(matches!(error, LabelsError::PublicationRefused(_)));
        assert!(!path.exists());
    }

    fn vector(x: f32, y: f32) -> Vec<f32> {
        let mut values = vec![0.0; 256];
        values[0] = x;
        values[1] = y;
        values
    }

    fn person(root: &Path, id: &str, principal: bool) {
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("entity.json"),
            json!({"id": id, "name": id, "type": "Person", "is_principal": principal}).to_string(),
        )
        .unwrap();
    }

    fn accumulation(root: &Path) -> AccumulationRequest {
        let dir = root.join("chronicle/20260808/main/120000_300");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(dir.join("talents")).unwrap();
        fs::write(dir.join("talents/speaker_labels.json"),json!({"source":"transcript","attribution_policy":2,
            "labels":[{"sentence_id":4,"speaker":"alice","confidence":"high","method":"acoustic","attribution_policy":2}]
        }).to_string()).unwrap();
        person(root, "owner", true);
        person(root, "alice", false);
        write_owner_centroid(
            root,
            "owner",
            &OwnerCentroidWriteInput {
                centroid: vector(1.0, 0.0),
                cluster_size: 10,
                timestamp: "2026-08-08T12:00:00Z".to_owned(),
                evidence_tier: "high".to_owned(),
            },
        )
        .unwrap();
        AccumulationRequest {
            journal_root: root.to_path_buf(),
            day: "20260808".to_owned(),
            stream_layout: SegmentLayout::Named,
            stream: "main".to_owned(),
            segment_key: "120000_300".to_owned(),
            source: "transcript".to_owned(),
            now_ms: 1234,
            encoder: EncoderIdentity {
                id: "test-encoder".to_owned(),
                sha256: "a".repeat(64),
                width: 256,
            },
            labels: vec![AccumulationLabel {
                sentence_id: 4,
                speaker: Some("alice".to_owned()),
                confidence: Some("high".to_owned()),
                method: Some("acoustic".to_owned()),
            }],
            embeddings: vec![AccumulationEmbedding {
                sentence_id: 4,
                values: vector(0.0, 1.0),
            }],
            entity_ids: vec!["alice".to_owned()],
        }
    }

    fn admit_task(
        task: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
        request: AccumulationRequest,
    ) -> Result<AccumulationOutcome, crate::voiceprint_accumulation::AccumulationError> {
        with_backfill_task_checkpoint(task, || {
            accumulate_voiceprints_checked(&request, &|| {
                crate::backfill_operations::admit_backfill_task().map_err(|error| error.to_string())
            })
        })
    }

    #[test]
    fn admitted_checkpoint_publishes_a_voiceprint() {
        let root = tempfile::tempdir().unwrap();
        let request = accumulation(root.path());
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
        let outcome = admit_task(task, request).unwrap();
        assert!(matches!(
            outcome,
            AccumulationOutcome::Completed {
                written_rows: 1,
                ..
            }
        ));
        let archive = load_entity_voiceprints_file(root.path(), "alice").unwrap();
        assert_eq!(archive.rows, 1);
    }

    #[test]
    fn voiceprint_refusal_while_its_lock_is_held_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let request = accumulation(root.path());
        let path = root.path().join("entities/alice/voiceprints.npz");
        let entered = Signal::new();
        let fail = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let fail_flag = Arc::clone(&fail);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            entered_flag.bump();
            if fail_flag.load(Ordering::Acquire) {
                Err("cancelled".to_owned())
            } else {
                Ok(())
            }
        });
        let worker = {
            let _held = hold_lock(&path, LockOptions::default()).unwrap();
            let worker = std::thread::spawn(move || admit_task(task, request));
            entered.wait_at_least(2, "the task must enter before the sidecar is released");
            std::thread::sleep(Duration::from_millis(25));
            let finished_while_locked = worker.is_finished();
            fail.store(true, Ordering::Release);
            drop(_held);
            assert!(
                !finished_while_locked,
                "the operation must await the actual voiceprint lock"
            );
            worker
        };
        let outcome = worker.join().unwrap().unwrap();
        match outcome {
            AccumulationOutcome::NothingEligible { entity_reports, .. } => {
                assert!(matches!(
                    entity_reports.get("alice").unwrap().write_status,
                    EntityWriteStatus::Failed { .. }
                ));
            }
            other => panic!("voiceprint publication was not refused: {other:?}"),
        }
        assert!(!path.exists());
    }

    #[test]
    fn voiceprint_refusal_after_root_replacement_writes_neither_root() {
        let parent = tempfile::tempdir().unwrap();
        let journal = parent.path().join("journal");
        fs::create_dir(&journal).unwrap();
        let request = accumulation(&journal);
        let bound = JournalRoot::open(&journal).unwrap();
        let entered = Signal::new();
        let release = Gate::new();
        let entered_flag = Arc::clone(&entered);
        let release_flag = Arc::clone(&release);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            let seen = entered_flag.bump();
            if seen >= 3 {
                release_flag.wait("voiceprint worker waiting for root replacement release");
            }
            bound
                .revalidate_canonical_binding()
                .map_err(|error| error.to_string())
        });
        let _release_guard = ReleaseGateGuard(Arc::clone(&release));
        let worker = std::thread::spawn(move || admit_task(task, request));
        entered.wait_at_least(3, "voiceprint worker must reach publication checkpoint");
        let parked = parent.path().join("parked");
        fs::rename(&journal, &parked).unwrap();
        fs::create_dir(&journal).unwrap();
        release.open();
        let outcome = worker.join().unwrap().unwrap();
        match outcome {
            AccumulationOutcome::NothingEligible { entity_reports, .. } => {
                assert!(matches!(
                    entity_reports.get("alice").unwrap().write_status,
                    EntityWriteStatus::Failed { .. }
                ));
            }
            other => panic!("voiceprint publication was not refused: {other:?}"),
        }
        assert!(!parked.join("entities/alice/voiceprints.npz").exists());
        assert!(!journal.join("entities/alice/voiceprints.npz").exists());
    }

    #[test]
    fn voiceprint_deadline_while_its_lock_is_held_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        let request = accumulation(root.path());
        let path = root.path().join("entities/alice/voiceprints.npz");
        let entered = Signal::new();
        let entered_flag = Arc::clone(&entered);
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_flag = Arc::clone(&calls);
        let deadline_slot: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        let deadline_for_task = Arc::clone(&deadline_slot);
        let task: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(move || {
            let seen = calls_flag.fetch_add(1, Ordering::AcqRel) + 1;
            if seen < 2 {
                entered_flag.bump();
                return Ok(());
            }
            if seen == 2 {
                *deadline_for_task.lock().unwrap() =
                    Some(Instant::now() + Duration::from_millis(80));
                entered_flag.bump();
                return Ok(());
            }
            entered_flag.bump();
            let deadline = deadline_for_task
                .lock()
                .unwrap()
                .expect("deadline armed at pre-lock checkpoint");
            let control = CallableTaskContext {
                reference: "voiceprint-deadline-test".into(),
                cancelled: Arc::new(AtomicBool::new(false)),
                priority: Default::default(),
                deadline,
            };
            if control.is_cancelled() {
                Err("deadline".to_owned())
            } else {
                Ok(())
            }
        });
        let worker = {
            let _held = hold_lock(&path, LockOptions::default()).unwrap();
            let worker = std::thread::spawn(move || admit_task(task, request));
            entered.wait_at_least(2, "the task must enter before its original deadline");
            let deadline = deadline_slot
                .lock()
                .unwrap()
                .expect("deadline armed by pre-lock checkpoint");
            if let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
                std::thread::sleep(remaining + Duration::from_millis(10));
            }
            let finished_while_locked = worker.is_finished();
            drop(_held);
            assert!(
                !finished_while_locked,
                "the operation must await the actual voiceprint lock"
            );
            worker
        };
        let outcome = worker.join().unwrap().unwrap();
        match outcome {
            AccumulationOutcome::NothingEligible { entity_reports, .. } => {
                assert!(matches!(
                    entity_reports.get("alice").unwrap().write_status,
                    EntityWriteStatus::Failed { .. }
                ));
            }
            other => panic!("voiceprint publication was not refused: {other:?}"),
        }
        assert!(!path.exists());
    }
}

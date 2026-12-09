// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native high-confidence voiceprint accumulation.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_entity::{
    EncoderIdentity, VoiceprintItem, VoiceprintKey, is_admissible_person,
    load_entity_voiceprints_file, normalize_embedding, save_voiceprints_batch_checked,
    try_load_entity_voiceprints_in_dir,
};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::calibration::{
    NOISY_FLYWHEEL_OVERLAP_MAX, VP_OUTLIER_MIN_SAMPLES, VP_OUTLIER_MIN_SIMILARITY,
};

use crate::owner_admission::{OwnerAdmission, admitted_owner_among};
use crate::owner_centroid::{OwnerCentroidError, load_centroid_of_admitted_owner_in};
use crate::voiceprint_metadata::{
    VoiceprintMetadata, owner_timezone, provenance_key, strict_metadata_key,
};

const METHODS: [&str; 2] = ["acoustic", "acoustic_cluster"];

#[derive(Debug, Clone, PartialEq)]
pub struct AccumulationRequest {
    pub journal_root: std::path::PathBuf,
    pub day: String,
    pub stream_layout: SegmentLayout,
    pub stream: String,
    pub segment_key: String,
    pub source: String,
    pub now_ms: i64,
    pub encoder: EncoderIdentity,
    pub labels: Vec<AccumulationLabel>,
    pub embeddings: Vec<AccumulationEmbedding>,
    pub entity_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AccumulationLabel {
    pub sentence_id: i64,
    pub speaker: Option<String>,
    pub confidence: Option<String>,
    pub method: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AccumulationEmbedding {
    pub sentence_id: i64,
    pub values: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum AccumulationSkipReason {
    NoisyOverlap,
    Playback,
    LowConfidence,
    UnsupportedMethod,
    OwnerEntity,
    UnknownEntity,
    MissingEmbedding,
    ZeroNormEmbedding,
    OwnerContamination,
    ExistingVoiceprint,
    DuplicateInBatch,
    Outlier,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum EntityWriteStatus {
    NotAttempted,
    Written,
    Failed { detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntityAccumulationReport {
    pub candidate_rows: usize,
    pub written_rows: usize,
    pub skipped_rows: BTreeMap<AccumulationSkipReason, usize>,
    pub write_status: EntityWriteStatus,
}

impl Default for EntityAccumulationReport {
    fn default() -> Self {
        Self {
            candidate_rows: 0,
            written_rows: 0,
            skipped_rows: BTreeMap::new(),
            write_status: EntityWriteStatus::NotAttempted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum AccumulationOutcome {
    IdentityInvalid {
        entity_reports: BTreeMap<String, EntityAccumulationReport>,
    },
    NoOwnerCentroid {
        entity_reports: BTreeMap<String, EntityAccumulationReport>,
    },
    NothingEligible {
        skipped_rows: BTreeMap<AccumulationSkipReason, usize>,
        entity_reports: BTreeMap<String, EntityAccumulationReport>,
    },
    Completed {
        written_rows: usize,
        written_entities: usize,
        skipped_rows: BTreeMap<AccumulationSkipReason, usize>,
        entity_reports: BTreeMap<String, EntityAccumulationReport>,
    },
}

#[derive(Debug)]
pub enum AccumulationError {
    Invalid(String),
    Owner(crate::owner_centroid::OwnerCentroidError),
    Entity(solstone_core_entity::EntityStoreError),
    Path(solstone_core_journal_io::PathError),
    Config(solstone_core_journal_config::ConfigLoadError),
}

impl fmt::Display for AccumulationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(detail) => formatter.write_str(detail),
            Self::Owner(error) => error.fmt(formatter),
            Self::Entity(error) => error.fmt(formatter),
            Self::Path(error) => error.fmt(formatter),
            Self::Config(error) => error.fmt(formatter),
        }
    }
}
impl Error for AccumulationError {}

/// Validate and append eligible high-confidence voiceprints for one segment.
pub fn accumulate_voiceprints(
    request: &AccumulationRequest,
) -> Result<AccumulationOutcome, AccumulationError> {
    accumulate_voiceprints_checked(request, &|| Ok(()))
}

pub fn accumulate_voiceprints_checked(
    request: &AccumulationRequest,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<AccumulationOutcome, AccumulationError> {
    checkpoint().map_err(AccumulationError::Invalid)?;
    validate_request(request)?;
    // One read of the journal's entities serves the whole call: who the owner
    // is, where their voice is kept, who may be given a voice, and the folder
    // each speaker's saved voice is read from. Each write finds its folder
    // again, so a person removed meanwhile is not written to.
    let identity_invalid = || {
        Ok(AccumulationOutcome::IdentityInvalid {
            entity_reports: BTreeMap::new(),
        })
    };
    let Ok(live) = solstone_core_entity::live_journal_entities(&request.journal_root) else {
        return identity_invalid();
    };
    let OwnerAdmission::Admitted(owner_id) =
        admitted_owner_among(live.iter().map(|(_, entity)| entity))
    else {
        return identity_invalid();
    };
    let Some(owner_dir) = live
        .iter()
        .find(|(_, entity)| entity.id == owner_id)
        .map(|(dir, _)| dir.as_str())
    else {
        return identity_invalid();
    };
    let owner = match load_centroid_of_admitted_owner_in(&request.journal_root, owner_dir) {
        Ok(Some(owner)) => owner,
        Ok(None) => {
            return Ok(AccumulationOutcome::NoOwnerCentroid {
                entity_reports: BTreeMap::new(),
            });
        }
        Err(OwnerCentroidError::IdentityInvalid | OwnerCentroidError::TargetMismatch { .. }) => {
            return Ok(AccumulationOutcome::IdentityInvalid {
                entity_reports: BTreeMap::new(),
            });
        }
        Err(error) => return Err(AccumulationError::Owner(error)),
    };
    let mut skipped = BTreeMap::new();
    let mut reports = BTreeMap::new();
    let segment_dir = crate::segment_catalog::resolve_exact(
        &request.journal_root,
        &request.day,
        &request.stream,
        &request.segment_key,
        request.stream_layout,
    )
    .map_err(|error| AccumulationError::Invalid(error.to_string()))?
    .ok_or_else(|| AccumulationError::Invalid("segment not found".to_string()))?;
    if !crate::voiceprint_playback::allows_transcript(
        &segment_dir.join(format!("{}.jsonl", request.source)),
    ) {
        increment(&mut skipped, AccumulationSkipReason::Playback);
        return Ok(AccumulationOutcome::NothingEligible {
            skipped_rows: skipped,
            entity_reports: reports,
        });
    }
    let overlap = read_overlap_fraction(&segment_dir.join(format!("{}.jsonl", request.source)));
    if overlap > NOISY_FLYWHEEL_OVERLAP_MAX {
        increment(&mut skipped, AccumulationSkipReason::NoisyOverlap);
        return Ok(AccumulationOutcome::NothingEligible {
            skipped_rows: skipped,
            entity_reports: reports,
        });
    }
    let last_seen_ts =
        segment_start_ts_ms(&request.journal_root, &request.day, &request.segment_key)?;
    let embeddings = request
        .embeddings
        .iter()
        .map(|row| (row.sentence_id, &row.values))
        .collect::<HashMap<_, _>>();
    let allowed = request.entity_ids.iter().cloned().collect::<HashSet<_>>();
    let entity_types = live
        .iter()
        .map(|(_, entity)| (entity.id.as_str(), entity))
        .collect::<HashMap<_, _>>();
    let directories = live
        .iter()
        .map(|(dir, entity)| (entity.id.as_str(), dir.as_str()))
        .collect::<HashMap<_, _>>();
    let mut existing = HashMap::<String, ExistingVoiceprints>::new();
    let mut pending = BTreeMap::<String, Vec<VoiceprintItem>>::new();
    let mut pending_keys = HashSet::<(String, VoiceprintKey)>::new();

    let training = crate::training_labels::TrainingLabels::read(&segment_dir);
    for label in &request.labels {
        if label.confidence.as_deref() != Some("high") {
            increment(&mut skipped, AccumulationSkipReason::LowConfidence);
            continue;
        }
        if !label
            .method
            .as_deref()
            .is_some_and(|method| METHODS.contains(&method))
        {
            increment(&mut skipped, AccumulationSkipReason::UnsupportedMethod);
            continue;
        }
        let Some(speaker) = label
            .speaker
            .as_deref()
            .filter(|speaker| !speaker.is_empty())
        else {
            increment(&mut skipped, AccumulationSkipReason::UnknownEntity);
            continue;
        };
        if !training.matches_saved_line(&request.source, label.sentence_id, speaker) {
            increment(&mut skipped, AccumulationSkipReason::LowConfidence);
            continue;
        }
        if speaker == owner_id {
            increment(&mut skipped, AccumulationSkipReason::OwnerEntity);
            continue;
        }
        if !allowed.contains(speaker) {
            increment(&mut skipped, AccumulationSkipReason::UnknownEntity);
            continue;
        }
        let report = reports.entry(speaker.to_owned()).or_default();
        report.candidate_rows += 1;
        let Some(values) = embeddings.get(&label.sentence_id) else {
            skip_entity(
                report,
                &mut skipped,
                AccumulationSkipReason::MissingEmbedding,
            );
            continue;
        };
        let Some(normalized) = normalize_embedding(values) else {
            skip_entity(
                report,
                &mut skipped,
                AccumulationSkipReason::ZeroNormEmbedding,
            );
            continue;
        };
        if dot(&normalized, &owner.centroid) >= owner.threshold {
            skip_entity(
                report,
                &mut skipped,
                AccumulationSkipReason::OwnerContamination,
            );
            continue;
        }
        let state = existing.entry(speaker.to_owned()).or_insert_with(|| {
            ExistingVoiceprints::load(
                &request.journal_root,
                speaker,
                directories.get(speaker).copied(),
            )
        });
        let key = provenance_key(
            &request.day,
            request.stream_layout,
            &request.stream,
            &request.segment_key,
            &request.source,
            label.sentence_id,
        );
        if state.keys.contains(&key) {
            skip_entity(
                report,
                &mut skipped,
                AccumulationSkipReason::ExistingVoiceprint,
            );
            continue;
        }
        if pending_keys.contains(&(speaker.to_owned(), key.clone())) {
            skip_entity(
                report,
                &mut skipped,
                AccumulationSkipReason::DuplicateInBatch,
            );
            continue;
        }
        if state.count >= VP_OUTLIER_MIN_SAMPLES
            && state
                .centroid
                .as_ref()
                .is_some_and(|centroid| dot(&normalized, centroid) < VP_OUTLIER_MIN_SIMILARITY)
        {
            skip_entity(report, &mut skipped, AccumulationSkipReason::Outlier);
            continue;
        }
        pending_keys.insert((speaker.to_owned(), key));
        pending
            .entry(speaker.to_owned())
            .or_default()
            .push(VoiceprintItem {
                embedding: normalized,
                metadata: VoiceprintMetadata::new(
                    &request.day,
                    request.stream_layout,
                    &request.segment_key,
                    &request.source,
                    &request.stream,
                    label.sentence_id,
                    request.now_ms,
                    last_seen_ts,
                )
                .to_json(),
            });
    }
    let mut written_rows = 0;
    let mut written_entities = 0;
    for (entity_id, items) in pending {
        let report = reports.entry(entity_id.clone()).or_default();
        let Some(entity) = entity_types.get(entity_id.as_str()) else {
            skip_entity(report, &mut skipped, AccumulationSkipReason::UnknownEntity);
            continue;
        };
        if !is_admissible_person(entity) {
            skip_entity(report, &mut skipped, AccumulationSkipReason::UnknownEntity);
            continue;
        }
        checkpoint().map_err(AccumulationError::Invalid)?;
        match save_voiceprints_batch_checked(
            &request.journal_root,
            &entity_id,
            &items,
            &request.encoder,
            &|| {
                checkpoint()?;
                if crate::training_labels::TrainingLabels::read(&segment_dir) != training {
                    return Err("speaker labels changed during voiceprint accumulation".into());
                }
                Ok(())
            },
        ) {
            Ok(count) => {
                report.written_rows = count;
                report.write_status = EntityWriteStatus::Written;
                written_rows += count;
                written_entities += 1;
            }
            Err(error) => {
                report.write_status = EntityWriteStatus::Failed {
                    detail: error.to_string(),
                }
            }
        }
    }
    if written_rows == 0 {
        Ok(AccumulationOutcome::NothingEligible {
            skipped_rows: skipped,
            entity_reports: reports,
        })
    } else {
        Ok(AccumulationOutcome::Completed {
            written_rows,
            written_entities,
            skipped_rows: skipped,
            entity_reports: reports,
        })
    }
}

struct ExistingVoiceprints {
    count: usize,
    keys: HashSet<VoiceprintKey>,
    centroid: Option<Vec<f32>>,
}

impl ExistingVoiceprints {
    /// The saved voice of `entity_id`, from `entity_dir` when the caller's
    /// read of the journal's entities gave its folder: finding the folder of
    /// one id reads every identity.
    fn load(journal_root: &Path, entity_id: &str, entity_dir: Option<&str>) -> Self {
        let archive = match entity_dir {
            Some(entity_dir) => try_load_entity_voiceprints_in_dir(journal_root, entity_dir)
                .unwrap_or_else(|error| {
                    log::warn!("failed to load voiceprints for entity {entity_id}: {error}");
                    None
                }),
            None => load_entity_voiceprints_file(journal_root, entity_id),
        };
        let Some(archive) = archive else {
            return Self {
                count: 0,
                keys: HashSet::new(),
                centroid: None,
            };
        };
        let keys = archive
            .metadata
            .iter()
            .filter_map(|metadata| serde_json::from_str::<Value>(metadata).ok())
            .filter_map(|value| strict_metadata_key(&value))
            .collect();
        // Every row keeps its key, so a line is never stored twice; only rows
        // from current recordings count toward the outlier gate.
        let normalized = archive
            .embeddings
            .chunks_exact(256)
            .zip(archive.metadata.iter())
            .filter(|(_, metadata)| {
                serde_json::from_str::<Value>(metadata).map_or(true, |metadata| {
                    !crate::retired_model::row_from_retired_model(journal_root, &metadata)
                })
            })
            .filter_map(|(embedding, _)| normalize_embedding(embedding))
            .collect::<Vec<_>>();
        Self {
            count: normalized.len(),
            keys,
            centroid: plain_mean_normalized(&normalized),
        }
    }
}

fn plain_mean_normalized(rows: &[Vec<f32>]) -> Option<Vec<f32>> {
    let first = rows.first()?;
    let mut mean = vec![0.0; first.len()];
    for row in rows {
        for (sum, value) in mean.iter_mut().zip(row) {
            *sum += value;
        }
    }
    for value in &mut mean {
        *value /= rows.len() as f32;
    }
    normalize_embedding(&mean)
}

pub(crate) fn read_overlap_fraction(path: &Path) -> f32 {
    let Ok(contents) = fs::read_to_string(path) else {
        return 0.0;
    };
    let Some(line) = contents.lines().next() else {
        return 0.0;
    };
    serde_json::from_str::<Value>(line)
        .ok()
        .and_then(|header| header.get("overlap_fraction").cloned())
        .and_then(|value| match value {
            Value::Number(number) => number.as_f64(),
            Value::String(value) => value.parse::<f64>().ok(),
            _ => None,
        })
        .map(|value| value as f32)
        .unwrap_or(0.0)
}

fn segment_start_ts_ms(
    journal_root: &Path,
    day: &str,
    segment_key: &str,
) -> Result<i64, AccumulationError> {
    let timezone = owner_timezone(journal_root).map_err(AccumulationError::Config)?;
    crate::voiceprint_metadata::segment_start_ts_ms(&timezone, day, segment_key)
        .ok_or_else(|| AccumulationError::Invalid("invalid segment day or key".to_owned()))
}

fn validate_request(request: &AccumulationRequest) -> Result<(), AccumulationError> {
    if request.encoder.id.is_empty()
        || request.encoder.sha256.len() != 64
        || !request
            .encoder
            .sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        || request.encoder.width == 0
    {
        return Err(AccumulationError::Invalid(
            "invalid encoder identity".to_owned(),
        ));
    }
    let mut ids = HashSet::new();
    if request
        .entity_ids
        .iter()
        .any(|id| id.is_empty() || !ids.insert(id))
    {
        return Err(AccumulationError::Invalid(
            "duplicate or empty entity id".to_owned(),
        ));
    }
    let mut labels = HashSet::new();
    if request
        .labels
        .iter()
        .any(|label| !labels.insert(label.sentence_id))
    {
        return Err(AccumulationError::Invalid(
            "duplicate label sentence id".to_owned(),
        ));
    }
    let mut embeddings = HashSet::new();
    for embedding in &request.embeddings {
        if !embeddings.insert(embedding.sentence_id)
            || embedding.values.len() != request.encoder.width
            || embedding.values.iter().any(|value| !value.is_finite())
        {
            return Err(AccumulationError::Invalid(
                "invalid embedding rows".to_owned(),
            ));
        }
    }
    Ok(())
}

fn increment(counts: &mut BTreeMap<AccumulationSkipReason, usize>, reason: AccumulationSkipReason) {
    *counts.entry(reason).or_default() += 1;
}
fn skip_entity(
    report: &mut EntityAccumulationReport,
    total: &mut BTreeMap<AccumulationSkipReason, usize>,
    reason: AccumulationSkipReason,
) {
    increment(&mut report.skipped_rows, reason.clone());
    increment(total, reason);
}
fn dot(left: &[f32], right: &[f32]) -> f32 {
    left.iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum()
}

use std::collections::HashSet;
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{
    CanonicalKeyField, EncoderIdentity, VoiceprintItem, VoiceprintKey, is_admissible_person,
    load_all_journal_entities, load_entity_voiceprints_file, save_voiceprints_batch,
};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::calibration::{
    NOISY_FLYWHEEL_OVERLAP_MAX, VP_OUTLIER_MIN_SAMPLES, VP_OUTLIER_MIN_SIMILARITY,
};
use solstone_core_speaker_id::embeddings::load_embeddings_file;

use crate::candidate_tracker::{
    CandidateProfile, CandidateTracker, MERGE_THRESHOLD, retroactive_voiceprint_metadata,
};
use crate::owner_admission::{OwnerAdmission, admitted_owner_id};
use crate::owner_centroid::load_owner_centroid;
use crate::voiceprint_accumulation::read_overlap_fraction;
use crate::voiceprint_metadata::{
    metadata_key, owner_timezone, provenance_key, segment_start_ts_ms,
};

#[derive(Debug, Clone, PartialEq)]
pub struct RetroactiveConfirmPlan {
    pub matched: bool,
    pub candidate_id: Option<i64>,
    pub entity_id: String,
    pub items: Vec<VoiceprintItem>,
}
#[derive(Debug, thiserror::Error)]
pub enum RetroactiveConfirmError {
    #[error("entity lookup failed: {0}")]
    Entity(#[from] solstone_core_entity::EntityStoreError),
    #[error("voiceprint write failed: {0}")]
    Voiceprint(#[from] solstone_core_entity::VoiceprintOperationError),
    #[error("target entity is not an admissible Person")]
    NonPerson,
    #[error("candidate pool update failed: {0}")]
    Tracker(#[from] crate::candidate_tracker::CandidateTrackerError),
    #[error("invalid stream_layout: {layout}")]
    InvalidStreamLayout { layout: String },
    #[error("segment lookup failed: {0}")]
    ExactLookup(#[from] crate::segment_catalog::ExactLookupError),
    #[error("journal config read failed: {0}")]
    Config(#[from] solstone_core_journal_config::ConfigLoadError),
}

pub fn plan_retroactive_confirm(
    journal: &Path,
    candidate: &CandidateProfile,
    centroid: &[f32],
    entity_id: &str,
    added_at: i64,
) -> Result<RetroactiveConfirmPlan, RetroactiveConfirmError> {
    let score = dot(centroid, &candidate.centroid);
    if score < MERGE_THRESHOLD {
        return Ok(empty(entity_id));
    }
    let owner_id = match admitted_owner_id(journal) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => return Ok(matched_empty(candidate, entity_id)),
    };
    if owner_id == entity_id {
        return Ok(matched_empty(candidate, entity_id));
    }
    let Ok(Some(owner)) = load_owner_centroid(journal, &owner_id) else {
        return Ok(matched_empty(candidate, entity_id));
    };
    let timezone = owner_timezone(journal)?;
    let (existing_keys, existing_count, existing_centroid) =
        voiceprint_snapshot(journal, entity_id);
    let mut keys = existing_keys;
    let mut items = Vec::new();
    for source in &candidate.source_segments {
        let Some(o) = source.as_object() else {
            continue;
        };
        let (Some(day), Some(segment_key), Some(stream), Some(kind)) = (
            o.get("day").and_then(Value::as_str),
            o.get("segment_key").and_then(Value::as_str),
            o.get("stream").and_then(Value::as_str),
            o.get("source").and_then(Value::as_str),
        ) else {
            continue;
        };
        let (dir, stream_layout) = if let Some(layout_val) = o.get("stream_layout") {
            let Some(layout_str) = layout_val.as_str() else {
                return Err(RetroactiveConfirmError::InvalidStreamLayout {
                    layout: layout_val.to_string(),
                });
            };
            let layout = match layout_str {
                "direct" => SegmentLayout::Direct,
                "named" => SegmentLayout::Named,
                _ => {
                    return Err(RetroactiveConfirmError::InvalidStreamLayout {
                        layout: layout_str.to_owned(),
                    });
                }
            };
            let dir = match crate::segment_catalog::resolve_exact(
                journal,
                day,
                stream,
                segment_key,
                layout,
            )? {
                Some(dir) => dir,
                None => continue,
            };
            (dir, layout)
        } else {
            let Ok(dir) = crate::segment_path(journal, day, segment_key, stream, false) else {
                continue;
            };
            let layout = if stream == "_default" {
                SegmentLayout::Direct
            } else {
                SegmentLayout::Named
            };
            (dir, layout)
        };
        if !crate::voiceprint_playback::allows_transcript(&dir.join(format!("{kind}.jsonl")))
            || !dir.exists()
            || read_overlap_fraction(&dir.join(format!("{kind}.jsonl")))
                > NOISY_FLYWHEEL_OVERLAP_MAX
        {
            continue;
        };
        let Ok(Some(file)) = load_embeddings_file(&dir.join(format!("{kind}.npz"))) else {
            continue;
        };
        let Some(last_seen_ts) = segment_start_ts_ms(&timezone, day, segment_key) else {
            continue;
        };
        let ids = o
            .get("sentence_ids")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let training = crate::training_labels::TrainingLabels::read(&dir);
        for id in ids.iter().filter_map(Value::as_i64) {
            if !training.allows(Some(kind), id, entity_id) {
                continue;
            }
            let Some((_, embedding)) = file.statements.iter().find(|(sid, _)| *sid == id) else {
                continue;
            };
            let Some(normal) = solstone_core_entity::normalize_embedding(embedding) else {
                continue;
            };
            if dot(&normal, &owner.centroid) >= owner.threshold {
                continue;
            };
            let key = provenance_key(day, stream_layout, stream, segment_key, kind, id);
            if keys.contains(&key)
                || (existing_count >= VP_OUTLIER_MIN_SAMPLES
                    && existing_centroid
                        .as_ref()
                        .is_some_and(|c| dot(&normal, c) < VP_OUTLIER_MIN_SIMILARITY))
            {
                continue;
            };
            keys.insert(key);
            items.push(VoiceprintItem {
                embedding: normal,
                metadata: retroactive_voiceprint_metadata(
                    day,
                    stream_layout,
                    stream,
                    segment_key,
                    kind,
                    id,
                    added_at,
                    last_seen_ts,
                ),
            });
        }
    }
    Ok(RetroactiveConfirmPlan {
        matched: true,
        candidate_id: Some(candidate.cand_id),
        entity_id: entity_id.into(),
        items,
    })
}
pub fn apply_retroactive_confirm_plan(
    tracker: &mut CandidateTracker,
    journal: &Path,
    plan: &RetroactiveConfirmPlan,
    encoder: &EncoderIdentity,
) -> Result<usize, RetroactiveConfirmError> {
    if !plan.matched {
        return Ok(0);
    }
    let entities = load_all_journal_entities(journal)?;
    let entity = entities.iter().find(|entity| entity.id == plan.entity_id);
    if !entity.is_some_and(is_admissible_person) {
        return Err(RetroactiveConfirmError::NonPerson);
    }
    let existing = voiceprint_snapshot(journal, &plan.entity_id).0;
    let items = plan
        .items
        .iter()
        .filter(|item| crate::voiceprint_playback::allows_metadata(journal, &item.metadata))
        .filter(|item| key_for_metadata(&item.metadata).is_some_and(|k| !existing.contains(&k)))
        .cloned()
        .collect::<Vec<_>>();
    let saved = save_voiceprints_batch(journal, &plan.entity_id, &items, encoder)?;
    if let Some(id) = plan.candidate_id {
        tracker.mark_confirmed(id, &plan.entity_id)?;
    }
    Ok(saved)
}
fn empty(entity: &str) -> RetroactiveConfirmPlan {
    RetroactiveConfirmPlan {
        matched: false,
        candidate_id: None,
        entity_id: entity.into(),
        items: vec![],
    }
}
fn matched_empty(c: &CandidateProfile, entity: &str) -> RetroactiveConfirmPlan {
    RetroactiveConfirmPlan {
        matched: true,
        candidate_id: Some(c.cand_id),
        entity_id: entity.into(),
        items: vec![],
    }
}
fn voiceprint_snapshot(
    journal: &Path,
    entity: &str,
) -> (HashSet<VoiceprintKey>, usize, Option<Vec<f32>>) {
    let Some(archive) = load_entity_voiceprints_file(journal, entity) else {
        return (HashSet::new(), 0, None);
    };
    let keys = archive
        .metadata
        .iter()
        .filter_map(|raw| serde_json::from_str::<Value>(raw).ok())
        .filter_map(|value| key_for_metadata(&value))
        .collect::<HashSet<_>>();
    let width = archive.envelope.encoder.as_ref().map_or(256, |e| e.width);
    // Keys cover every row; the count and centre use current recordings only.
    let rows = archive
        .embeddings
        .chunks(width)
        .zip(archive.metadata.iter())
        .filter(|(_, raw)| {
            serde_json::from_str::<Value>(raw).map_or(true, |metadata| {
                !crate::retired_model::row_from_retired_model(journal, &metadata)
            })
        })
        .filter_map(|(embedding, _)| solstone_core_entity::normalize_embedding(embedding))
        .collect::<Vec<_>>();
    let center = centroid(&rows);
    (keys, rows.len(), center)
}
fn key_for_metadata(value: &Value) -> Option<VoiceprintKey> {
    if let Some(key) = metadata_key(value) {
        return Some(key);
    }
    // This reader historically retains unsupported layout strings and treats
    // other layout values as an empty string. Preserve those inert keys rather
    // than widening the stricter bootstrap/accumulation admission policy.
    let layout = value.get("stream_layout")?;
    let mut without_layout = value.clone();
    without_layout.as_object_mut()?.remove("stream_layout");
    let mut key = metadata_key(&without_layout)?;
    key.0[5] = CanonicalKeyField::Str(layout.as_str().unwrap_or("").to_owned());
    Some(key)
}
fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
fn centroid(rows: &[Vec<f32>]) -> Option<Vec<f32>> {
    let first = rows.first()?;
    let mut sum = vec![0.; first.len()];
    for row in rows {
        for (a, b) in sum.iter_mut().zip(row) {
            *a += b
        }
    }
    solstone_core_entity::normalize_embedding(&sum)
}

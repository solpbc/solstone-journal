// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deterministic inventory survey for repairing non-Person speaker contamination.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_entity::{
    IdentityObservation, IdentitySnapshot, JournalEntity, entity_identity_path,
    entity_voiceprints_path, is_admissible_person, observe_entity_identity,
    try_load_entity_voiceprints_in_dir,
};
use solstone_core_journal_io::{DirEntryKind, SegmentLayout, contained_path, list_dir_entries};
use solstone_core_speaker_id::labels::{compute_file_sha256, corrections_path, labels_path};

use crate::segment_catalog::catalog_journal;

/// Entity classification vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityClassification {
    AdmissibleActivePerson,
    ProtectedBlockedPerson,
    ProtectedInvalidPrincipal,
    RepairableNonPerson,
    Gap,
}

/// Classification of a speaker reference in a label or correction row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeakerRefClassification {
    AdmissibleActivePerson,
    ProtectedBlockedPerson,
    ProtectedInvalidPrincipal,
    RepairableNonPerson,
    MissingEntity,
    Unattributed,
    MalformedRow,
}

/// A specific gap encountered during inventory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairGap {
    pub path: PathBuf,
    pub reason: String,
}

/// Collision group where multiple directories share one effective ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollisionGroup {
    pub effective_id: String,
    pub directories: Vec<String>,
    pub is_relevant: bool,
}

/// Inventory status of a single entity directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityInventoryItem {
    pub entity_id: String,
    pub directory: String,
    pub classification: EntityClassification,
    pub entity_type: Option<String>,
    pub is_principal: bool,
    pub is_blocked: bool,
    pub voiceprint_count: usize,
    pub voiceprint_keys: Vec<Value>,
}

/// Voiceprint removal plan for an entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityVoiceprintRemovalPlan {
    pub entity_id: String,
    pub entity_dir: String,
    pub voiceprint_keys: Vec<Value>,
    pub voiceprint_count: usize,
}

/// Segment label repair plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentRepairPlan {
    pub day: String,
    pub stream_layout: SegmentLayout,
    pub stream: String,
    pub segment_name: String,
    pub segment_dir: PathBuf,
    pub current_label_sha256: String,
    pub current_corrections_sha256: String,
    pub contaminated_speakers: Vec<String>,
}

/// Counts and summaries for the inventory report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepairInventorySummary {
    pub total_entities: usize,
    pub admissible_active_persons: usize,
    pub protected_blocked_persons: usize,
    pub protected_invalid_principals: usize,
    pub repairable_non_persons: usize,
    pub gap_entities: usize,
    pub planned_voiceprint_removals_count: usize,
    pub planned_segments_count: usize,
    pub user_authored_non_person_refs_count: usize,
    /// Labels naming someone who is no longer in the journal, as a delete
    /// leaves them, so they name that person again after a recover. They are
    /// no reason to repair anything, or to refuse to.
    #[serde(default)]
    pub labels_naming_no_one_here_count: usize,
    pub protected_entity_voiceprints_count: usize,
    pub labels_by_method: BTreeMap<String, usize>,
    pub labels_by_confidence: BTreeMap<String, usize>,
}

/// Full inventory report for non-Person contamination repair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairInventory {
    pub complete: bool,
    pub clean: bool,
    pub entities: Vec<EntityInventoryItem>,
    pub planned_removals: Vec<EntityVoiceprintRemovalPlan>,
    pub planned_segments: Vec<SegmentRepairPlan>,
    pub gaps: Vec<RepairGap>,
    pub collision_groups: Vec<CollisionGroup>,
    pub summary: RepairInventorySummary,
}

/// One entity folder as it is on disk.
pub(crate) struct ScannedEntityDir {
    dir_name: String,
    pub(crate) effective_id: String,
    value: Option<Value>,
    pub(crate) classification: EntityClassification,
    voiceprint_count: usize,
    pub(crate) voiceprint_keys: Vec<Value>,
    has_voiceprints: bool,
}

/// What an identity makes its folder to a repair.
fn classify(snapshot: &IdentitySnapshot) -> EntityClassification {
    let entity = JournalEntity {
        id: snapshot.entity_id().to_owned(),
        value: snapshot.value().clone(),
    };
    if is_admissible_person(&entity) {
        EntityClassification::AdmissibleActivePerson
    } else if entity.is_blocked() && entity.entity_type() == Some("Person") {
        EntityClassification::ProtectedBlockedPerson
    } else if snapshot.had_stray_principal_flag() {
        // A principal flag at rest on an entity that is not a person names no
        // one, but repair still leaves it be.
        EntityClassification::ProtectedInvalidPrincipal
    } else {
        EntityClassification::RepairableNonPerson
    }
}

/// How an entity the survey found in `dir_name` classifies now. One that has
/// left the journal since is still what it was: its name on a label is as wrong
/// as before. `None` when its identity can't be read, so nobody can say.
pub(crate) fn classify_entity_now(
    journal_root: &Path,
    dir_name: &str,
    entity_id: &str,
    surveyed: EntityClassification,
) -> Option<EntityClassification> {
    match observe_entity_identity(journal_root, dir_name).ok()? {
        IdentityObservation::Present(snapshot) if snapshot.entity_id() == entity_id => {
            Some(classify(&snapshot))
        }
        IdentityObservation::Present(_) | IdentityObservation::Absent => Some(surveyed),
        IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_) => None,
    }
}

/// Read one entity folder, without setting anything aside. `None` for a folder
/// that holds neither an identity nor voiceprints.
pub(crate) fn scan_entity_dir(
    journal_root: &Path,
    dir_name: &str,
    gaps: &mut Vec<RepairGap>,
) -> Option<ScannedEntityDir> {
    let entity_dir = journal_root.join("entities").join(dir_name);
    // A folder whose identity can't even be located (a dangling or escaping
    // link) is a gap like an unreadable one.
    let (identity_path, observation) =
        match entity_identity_path(journal_root, dir_name).and_then(|path| {
            observe_entity_identity(journal_root, dir_name).map(|observed| (path, observed))
        }) {
            Ok(found) => found,
            Err(error) => (
                entity_dir.clone(),
                IdentityObservation::Unreadable(error.to_string()),
            ),
        };

    let voiceprints_path =
        || entity_voiceprints_path(journal_root, dir_name).unwrap_or_else(|_| entity_dir.clone());
    let mut voiceprint_count = 0;
    let mut voiceprint_keys = Vec::new();
    let has_voiceprints = match try_load_entity_voiceprints_in_dir(journal_root, dir_name) {
        Ok(None) => false,
        Ok(Some(archive)) => {
            let rows = archive
                .metadata
                .iter()
                .map(|row| serde_json::from_str::<Value>(row));
            let (parsed, malformed): (Vec<_>, Vec<_>) = rows.partition(Result::is_ok);
            if malformed.is_empty() {
                voiceprint_count = archive.rows;
                voiceprint_keys = parsed.into_iter().flatten().collect();
            }
            gaps.extend(
                malformed
                    .into_iter()
                    .filter_map(Result::err)
                    .map(|error| RepairGap {
                        path: voiceprints_path(),
                        reason: format!("malformed metadata row: {error}"),
                    }),
            );
            true
        }
        Err(error) => {
            gaps.push(RepairGap {
                path: voiceprints_path(),
                reason: format!("unreadable voiceprint archive: {error}"),
            });
            true
        }
    };

    let (effective_id, value, classification) = match observation {
        IdentityObservation::Present(snapshot) => (
            snapshot.entity_id().to_owned(),
            Some(snapshot.value().clone()),
            classify(&snapshot),
        ),
        IdentityObservation::Absent if !has_voiceprints => return None,
        unusable => {
            gaps.push(RepairGap {
                path: identity_path,
                reason: match unusable {
                    IdentityObservation::Malformed(detail) => {
                        format!("malformed entity.json: {detail}")
                    }
                    IdentityObservation::Unreadable(detail) => {
                        format!("unreadable entity.json: {detail}")
                    }
                    _ => "orphan voiceprint archive with absent entity.json".to_owned(),
                },
            });
            (dir_name.to_owned(), None, EntityClassification::Gap)
        }
    };
    Some(ScannedEntityDir {
        dir_name: dir_name.to_owned(),
        effective_id,
        value,
        classification,
        voiceprint_count,
        voiceprint_keys,
        has_voiceprints,
    })
}

/// Who a label row names.
fn named_speaker(row: &Value) -> Option<&str> {
    row.get("speaker")
        .and_then(Value::as_str)
        .or_else(|| row.get("candidate").and_then(Value::as_str))
}

fn label_method(row: &Value) -> &str {
    row.get("method")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
}

/// The repairable non-persons a recording's machine labels name. The owner's
/// own answers never count.
pub(crate) fn contaminated_speakers(
    rows: &[Value],
    class_of: impl Fn(&str) -> Option<EntityClassification>,
) -> Vec<String> {
    let mut speakers: Vec<String> = Vec::new();
    for row in rows {
        if let Some(speaker) = named_speaker(row)
            && !label_method(row).starts_with("user_")
            && class_of(speaker) == Some(EntityClassification::RepairableNonPerson)
            && !speakers.iter().any(|known| known == speaker)
        {
            speakers.push(speaker.to_owned());
        }
    }
    speakers
}

/// Survey the entire journal to produce a deterministic repair inventory.
pub fn survey_repair_inventory(journal_root: &Path) -> Result<RepairInventory, String> {
    let entities_dir = contained_path(journal_root, "entities").map_err(|e| e.to_string())?;
    let mut scanned_dirs: Vec<ScannedEntityDir> = Vec::new();
    let mut gaps: Vec<RepairGap> = Vec::new();

    if entities_dir.is_dir() {
        for entry in list_dir_entries(&entities_dir).map_err(|e| e.to_string())? {
            if entry.kind == DirEntryKind::Directory {
                let dir_name = entry.name.to_string_lossy();
                scanned_dirs.extend(scan_entity_dir(journal_root, &dir_name, &mut gaps));
            }
        }
    }

    // Build map of effective_id -> scanned dirs
    let mut effective_id_map: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, dir) in scanned_dirs.iter().enumerate() {
        if dir.classification != EntityClassification::Gap {
            effective_id_map
                .entry(dir.effective_id.clone())
                .or_default()
                .push(idx);
        }
    }

    let class_of = |speaker: &str| {
        effective_id_map
            .get(speaker)
            .map(|indices| scanned_dirs[indices[0]].classification)
    };

    // Catalog journal segments
    let cataloged_segments = match catalog_journal(journal_root) {
        Ok(segs) => segs,
        Err(err) => {
            gaps.push(RepairGap {
                path: journal_root.to_path_buf(),
                reason: format!("catalog journal failed: {err}"),
            });
            Vec::new()
        }
    };

    let mut planned_segments: Vec<SegmentRepairPlan> = Vec::new();
    let mut referenced_effective_ids: HashSet<String> = HashSet::new();
    let mut user_authored_non_person_refs_count = 0;
    let mut labels_naming_no_one_here_count = 0;
    let mut labels_by_method: BTreeMap<String, usize> = BTreeMap::new();
    let mut labels_by_confidence: BTreeMap<String, usize> = BTreeMap::new();

    for segment in &cataloged_segments {
        let label_p = labels_path(&segment.path);
        let corr_p = corrections_path(&segment.path);

        let label_sha256 = compute_file_sha256(&label_p).map_err(|e| e.to_string())?;
        let corr_sha256 = compute_file_sha256(&corr_p).map_err(|e| e.to_string())?;

        let mut segment_contaminated_speakers: Vec<String> = Vec::new();

        // 1. Scan labels
        if label_p.is_file() {
            match fs::read(&label_p) {
                Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                    Ok(Value::Object(map)) => match map.get("labels") {
                        Some(Value::Array(rows)) => {
                            for row in rows {
                                let method = label_method(row);
                                *labels_by_method.entry(method.to_owned()).or_default() += 1;

                                if let Some(conf) = row.get("confidence").and_then(Value::as_str) {
                                    *labels_by_confidence.entry(conf.to_owned()).or_default() += 1;
                                }

                                if let Some(speaker) = named_speaker(row) {
                                    referenced_effective_ids.insert(speaker.to_owned());
                                    match class_of(speaker) {
                                        Some(EntityClassification::RepairableNonPerson)
                                            if method.starts_with("user_") =>
                                        {
                                            user_authored_non_person_refs_count += 1;
                                        }
                                        Some(_) => {}
                                        None => labels_naming_no_one_here_count += 1,
                                    }
                                }
                            }
                            segment_contaminated_speakers = contaminated_speakers(rows, class_of);
                        }
                        _ => {
                            gaps.push(RepairGap {
                                path: label_p.clone(),
                                reason: "labels field is not an array".to_owned(),
                            });
                        }
                    },
                    Ok(_) => {
                        gaps.push(RepairGap {
                            path: label_p.clone(),
                            reason: "speaker_labels.json is not an object".to_owned(),
                        });
                    }
                    Err(err) => {
                        gaps.push(RepairGap {
                            path: label_p.clone(),
                            reason: format!("malformed speaker_labels.json: {err}"),
                        });
                    }
                },
                Err(err) => {
                    gaps.push(RepairGap {
                        path: label_p.clone(),
                        reason: format!("unreadable speaker_labels.json: {err}"),
                    });
                }
            }
        }

        // 2. Scan corrections (operative fields: corrected_speaker, original_speaker)
        if corr_p.is_file() {
            match fs::read(&corr_p) {
                Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                    Ok(Value::Object(map)) => {
                        if let Some(Value::Array(rows)) = map.get("corrections") {
                            for row in rows {
                                for field in &["corrected_speaker", "original_speaker"] {
                                    if let Some(speaker) = row.get(*field).and_then(Value::as_str) {
                                        referenced_effective_ids.insert(speaker.to_owned());
                                    }
                                }
                            }
                        }
                    }
                    Ok(_) => {
                        gaps.push(RepairGap {
                            path: corr_p.clone(),
                            reason: "speaker_corrections.json is not an object".to_owned(),
                        });
                    }
                    Err(err) => {
                        gaps.push(RepairGap {
                            path: corr_p.clone(),
                            reason: format!("malformed speaker_corrections.json: {err}"),
                        });
                    }
                },
                Err(err) => {
                    gaps.push(RepairGap {
                        path: corr_p.clone(),
                        reason: format!("unreadable speaker_corrections.json: {err}"),
                    });
                }
            }
        }

        if !segment_contaminated_speakers.is_empty() {
            planned_segments.push(SegmentRepairPlan {
                day: segment.day.clone(),
                stream_layout: segment.layout,
                stream: segment.stream.clone(),
                segment_name: segment.name.clone(),
                segment_dir: segment.path.clone(),
                current_label_sha256: label_sha256,
                current_corrections_sha256: corr_sha256,
                contaminated_speakers: segment_contaminated_speakers,
            });
        }
    }

    // One person can be deleted; everyone at once is a journal in trouble.
    if !referenced_effective_ids.is_empty() && !entities_dir.is_dir() {
        gaps.push(RepairGap {
            path: entities_dir.clone(),
            reason: "speaker labels name people, but the entities folder is missing".to_owned(),
        });
    }

    // 4. Analyze collisions
    let mut collision_groups: Vec<CollisionGroup> = Vec::new();
    let mut colliding_effective_ids: HashSet<String> = HashSet::new();

    for (effective_id, indices) in &effective_id_map {
        if indices.len() >= 2 {
            let dirs = indices
                .iter()
                .map(|i| scanned_dirs[*i].dir_name.clone())
                .collect::<Vec<_>>();

            let has_any_vp = indices.iter().any(|i| scanned_dirs[*i].has_voiceprints);
            let is_referenced = referenced_effective_ids.contains(effective_id);
            let is_relevant = has_any_vp || is_referenced;

            if is_relevant {
                colliding_effective_ids.insert(effective_id.clone());
                gaps.push(RepairGap {
                    path: entities_dir.join(&dirs[0]),
                    reason: format!(
                        "relevant collision on effective_id '{effective_id}' across directories: {:?}",
                        dirs
                    ),
                });
            }

            collision_groups.push(CollisionGroup {
                effective_id: effective_id.clone(),
                directories: dirs,
                is_relevant,
            });
        }
    }

    // 5. Build planned voiceprint removals and entity inventory items
    let mut planned_removals: Vec<EntityVoiceprintRemovalPlan> = Vec::new();
    let mut entity_items: Vec<EntityInventoryItem> = Vec::new();
    let mut summary = RepairInventorySummary {
        labels_by_method,
        labels_by_confidence,
        user_authored_non_person_refs_count,
        labels_naming_no_one_here_count,
        ..Default::default()
    };

    for dir in &scanned_dirs {
        summary.total_entities += 1;
        match dir.classification {
            EntityClassification::AdmissibleActivePerson => {
                summary.admissible_active_persons += 1;
            }
            EntityClassification::ProtectedBlockedPerson => {
                summary.protected_blocked_persons += 1;
                if dir.voiceprint_count > 0 {
                    summary.protected_entity_voiceprints_count += dir.voiceprint_count;
                }
            }
            EntityClassification::ProtectedInvalidPrincipal => {
                summary.protected_invalid_principals += 1;
                if dir.voiceprint_count > 0 {
                    summary.protected_entity_voiceprints_count += dir.voiceprint_count;
                }
            }
            EntityClassification::RepairableNonPerson => {
                summary.repairable_non_persons += 1;
                if dir.voiceprint_count > 0 && !colliding_effective_ids.contains(&dir.effective_id)
                {
                    planned_removals.push(EntityVoiceprintRemovalPlan {
                        entity_id: dir.effective_id.clone(),
                        entity_dir: dir.dir_name.clone(),
                        voiceprint_keys: dir.voiceprint_keys.clone(),
                        voiceprint_count: dir.voiceprint_count,
                    });
                }
            }
            EntityClassification::Gap => {
                summary.gap_entities += 1;
            }
        }

        let entity_type = dir
            .value
            .as_ref()
            .and_then(|v| v.get("type").and_then(Value::as_str))
            .map(str::to_owned);
        let is_principal = dir.classification == EntityClassification::ProtectedInvalidPrincipal
            || dir
                .value
                .as_ref()
                .and_then(|v| v.get("is_principal").and_then(Value::as_bool))
                .unwrap_or(false);
        let is_blocked = dir
            .value
            .as_ref()
            .and_then(|v| v.get("blocked").and_then(Value::as_bool))
            .unwrap_or(false);

        entity_items.push(EntityInventoryItem {
            entity_id: dir.effective_id.clone(),
            directory: dir.dir_name.clone(),
            classification: dir.classification,
            entity_type,
            is_principal,
            is_blocked,
            voiceprint_count: dir.voiceprint_count,
            voiceprint_keys: dir.voiceprint_keys.clone(),
        });
    }

    summary.planned_voiceprint_removals_count = planned_removals.len();
    summary.planned_segments_count = planned_segments.len();

    let complete = gaps.is_empty();
    let clean = complete
        && planned_removals.is_empty()
        && planned_segments.is_empty()
        && summary.user_authored_non_person_refs_count == 0
        && summary.protected_entity_voiceprints_count == 0;

    Ok(RepairInventory {
        complete,
        clean,
        entities: entity_items,
        planned_removals,
        planned_segments,
        gaps,
        collision_groups,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_entity(
        root: &Path,
        dir_name: &str,
        id_field: &str,
        entity_type: &str,
        is_blocked: bool,
        is_principal: bool,
        has_vp: bool,
    ) {
        let dir = root.join("entities").join(dir_name);
        fs::create_dir_all(&dir).unwrap();
        let entity_json = serde_json::json!({
            "id": id_field,
            "type": entity_type,
            "blocked": is_blocked,
            "is_principal": is_principal,
            "names": [id_field],
            "display_name": id_field
        });
        fs::write(
            dir.join("entity.json"),
            serde_json::to_vec_pretty(&entity_json).unwrap(),
        )
        .unwrap();

        if has_vp {
            let items = vec![solstone_core_entity::VoiceprintItem {
                embedding: vec![0.0; 256],
                metadata: serde_json::json!({
                    "day": "20260101",
                    "segment_key": "20260101_001",
                    "source": "audio",
                    "sentence_id": 1,
                }),
            }];
            let encoder = solstone_core_entity::EncoderIdentity {
                id: "test".to_string(),
                sha256: "0".repeat(64),
                width: 256,
            };
            solstone_core_entity::save_voiceprints_batch(root, dir_name, &items, &encoder).unwrap();
        }
    }

    #[test]
    fn test_inventory_classifications_and_residuals() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        // 1. Active unblocked Person
        make_entity(root, "alice", "alice", "Person", false, false, true);
        // 2. Blocked Person
        make_entity(root, "bob", "bob", "Person", true, false, true);
        // 3. Principal entity failing unblocked Person (e.g. Place)
        make_entity(root, "hq", "hq", "Place", false, true, true);
        // 4. Valid repairable non-Person with voiceprints
        make_entity(
            root,
            "acme_corp",
            "acme_corp",
            "Organization",
            false,
            false,
            true,
        );
        // 5. Valid repairable non-Person clean
        make_entity(
            root,
            "widget_proj",
            "widget_proj",
            "Project",
            false,
            false,
            false,
        );

        let inv = survey_repair_inventory(root).unwrap();

        assert!(inv.complete);
        assert!(!inv.clean); // Has residuals and planned removals

        let alice = inv
            .entities
            .iter()
            .find(|e| e.entity_id == "alice")
            .unwrap();
        assert_eq!(
            alice.classification,
            EntityClassification::AdmissibleActivePerson
        );

        let bob = inv.entities.iter().find(|e| e.entity_id == "bob").unwrap();
        assert_eq!(
            bob.classification,
            EntityClassification::ProtectedBlockedPerson
        );

        let hq = inv.entities.iter().find(|e| e.entity_id == "hq").unwrap();
        assert_eq!(
            hq.classification,
            EntityClassification::ProtectedInvalidPrincipal
        );

        let acme = inv
            .entities
            .iter()
            .find(|e| e.entity_id == "acme_corp")
            .unwrap();
        assert_eq!(
            acme.classification,
            EntityClassification::RepairableNonPerson
        );

        let widget = inv
            .entities
            .iter()
            .find(|e| e.entity_id == "widget_proj")
            .unwrap();
        assert_eq!(
            widget.classification,
            EntityClassification::RepairableNonPerson
        );

        // Only acme_corp is planned for removal
        assert_eq!(inv.planned_removals.len(), 1);
        assert_eq!(inv.planned_removals[0].entity_id, "acme_corp");
    }

    #[test]
    fn test_orphan_archive_and_collisions() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        // Orphan archive: create valid entity, save voiceprints, then delete entity.json
        make_entity(
            root,
            "orphan_entity",
            "orphan_entity",
            "Person",
            false,
            false,
            true,
        );
        fs::remove_file(root.join("entities/orphan_entity/entity.json")).unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(
            inv.gaps
                .iter()
                .any(|g| g.reason.contains("orphan voiceprint archive"))
        );
    }

    #[test]
    fn test_malformed_entity_with_voiceprints_is_named_gap_and_incomplete() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_entity(root, "bad_ent", "bad_ent", "Person", false, false, true);
        fs::write(root.join("entities/bad_ent/entity.json"), b"invalid json {").unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(
            inv.gaps
                .iter()
                .any(|g| g.path.to_string_lossy().contains("bad_ent"))
        );
    }

    #[test]
    fn test_non_object_identity_is_a_gap_and_its_voiceprints_are_never_planned_for_removal() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_entity(root, "odd", "odd", "Organization", false, false, true);
        fs::write(root.join("entities/odd/entity.json"), b"[]").unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(
            inv.gaps
                .iter()
                .any(|g| g.reason.starts_with("malformed entity.json"))
        );
        assert!(inv.planned_removals.is_empty());
    }

    #[test]
    fn test_null_identity_with_voiceprints_is_a_gap_and_never_planned_for_removal() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_entity(root, "gone", "gone", "Organization", false, false, true);
        fs::write(root.join("entities/gone/entity.json"), b"null").unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(inv.planned_removals.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn test_a_dangling_identity_link_is_a_gap_not_a_failed_survey() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        fs::create_dir_all(root.join("entities/dangling")).unwrap();
        std::os::unix::fs::symlink(
            root.join("nowhere/entity.json"),
            root.join("entities/dangling/entity.json"),
        )
        .unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(
            inv.gaps
                .iter()
                .any(|g| g.reason.starts_with("unreadable entity.json"))
        );
    }

    #[test]
    fn test_null_identity_without_voiceprints_leaves_the_inventory_complete() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_entity(root, "alice", "alice", "Person", false, false, true);
        fs::create_dir_all(root.join("entities/empty")).unwrap();
        fs::write(root.join("entities/empty/entity.json"), b"null").unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(inv.complete, "{:?}", inv.gaps);
    }

    #[test]
    fn test_relevant_collision_is_gap_without_planned_removals() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        // Two directories claiming the same id, one has voiceprints
        make_entity(root, "dir_a", "dir_a", "Organization", false, false, true);
        let entity_json = serde_json::json!({
            "id": "shared_id",
            "type": "Organization",
            "blocked": false,
            "is_principal": false,
            "names": ["dir_a"],
            "display_name": "dir_a"
        });
        fs::write(
            root.join("entities/dir_a/entity.json"),
            serde_json::to_vec_pretty(&entity_json).unwrap(),
        )
        .unwrap();
        make_entity(
            root,
            "dir_b",
            "shared_id",
            "Organization",
            false,
            false,
            false,
        );

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(inv.gaps.iter().any(|g| g.reason.contains("collision")));
        assert!(inv.planned_removals.is_empty());
    }

    #[test]
    fn test_irrelevant_collision_is_reported_group_without_incomplete() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        // Two directories claiming same id, neither has voiceprints, no labels reference them
        make_entity(root, "dir_a", "shared_id", "Person", false, false, false);
        make_entity(root, "dir_b", "shared_id", "Person", false, false, false);

        let inv = survey_repair_inventory(root).unwrap();
        assert!(inv.complete);
        assert_eq!(inv.collision_groups.len(), 1);
        assert_eq!(inv.collision_groups[0].effective_id, "shared_id");
    }

    /// A journal with one segment whose labels and corrections name `ghost`.
    fn naming_a_ghost(root: &Path, labels: bool, corrections: bool) {
        let talents = root.join("chronicle/20260808/120000_300/talents");
        fs::create_dir_all(&talents).unwrap();
        if labels {
            let rows = serde_json::json!({"labels": [
                {"sentence_id": 1, "speaker": "ghost", "method": "acoustic"},
                {"sentence_id": 2, "speaker": "ghost", "method": "user_assigned"},
                {"sentence_id": 3, "speaker": null, "method": null},
            ]});
            fs::write(talents.join("speaker_labels.json"), rows.to_string()).unwrap();
        }
        if corrections {
            let rows = serde_json::json!({"corrections": [
                {"sentence_id": 1, "original_speaker": null, "corrected_speaker": "ghost"},
            ]});
            fs::write(talents.join("speaker_corrections.json"), rows.to_string()).unwrap();
        }
    }

    #[test]
    fn names_of_someone_not_here_are_counted_and_are_no_gap() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        make_entity(root, "ada", "ada", "Person", false, false, false);
        naming_a_ghost(root, true, true);
        let inv = survey_repair_inventory(root).unwrap();
        assert!(inv.complete, "{:?}", inv.gaps);
        assert!(inv.clean);
        assert_eq!(inv.summary.labels_naming_no_one_here_count, 2);
    }

    #[test]
    fn a_missing_entities_folder_is_a_gap_once_anyone_is_named() {
        for (labels, corrections, complete) in [
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let temp = tempdir().unwrap();
            naming_a_ghost(temp.path(), labels, corrections);
            let inv = survey_repair_inventory(temp.path()).unwrap();
            let case = format!("labels {labels}, corrections {corrections}");
            assert_eq!(inv.complete, complete, "{case}");
            assert_eq!(inv.gaps.len(), usize::from(!complete), "{case}");
            // The survey names the folder by its resolved path.
            let entities = temp.path().canonicalize().unwrap().join("entities");
            for gap in &inv.gaps {
                assert_eq!(gap.path, entities, "{case}");
            }
        }
    }

    #[test]
    fn test_unattributed_label_does_not_block_complete() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        let seg_dir = root.join("chronicle/20260808/120000_300/talents");
        fs::create_dir_all(&seg_dir).unwrap();
        let labels_json = serde_json::json!({
            "schema_version": 1,
            "labels": [{
                "speaker": null,
                "speaker_name": "Speaker 1",
                "method": "unattributed",
                "segment_id": 1,
            }]
        });
        fs::write(
            seg_dir.join("speaker_labels.json"),
            serde_json::to_vec_pretty(&labels_json).unwrap(),
        )
        .unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(inv.complete);
    }

    #[test]
    fn test_user_authored_non_person_reference_is_not_planned() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        make_entity(
            root,
            "org_entity",
            "org_entity",
            "Organization",
            false,
            false,
            false,
        );

        let seg_dir = root.join("chronicle/20260808/120000_300/talents");
        fs::create_dir_all(&seg_dir).unwrap();
        let labels_json = serde_json::json!({
            "schema_version": 1,
            "labels": [{
                "speaker": "org_entity",
                "method": "user_assigned",
                "segment_id": 1,
            }]
        });
        fs::write(
            seg_dir.join("speaker_labels.json"),
            serde_json::to_vec_pretty(&labels_json).unwrap(),
        )
        .unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(inv.complete);
        assert!(!inv.clean); // Has non-Person residual
        assert!(inv.planned_segments.is_empty()); // But segment is NOT planned because user-authored!
    }

    #[test]
    fn test_labels_key_not_array_is_gap() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        let seg_dir = root.join("chronicle/20260808/120000_300/talents");
        fs::create_dir_all(&seg_dir).unwrap();
        let labels_json = serde_json::json!({
            "schema_version": 1,
            "labels": "not-an-array"
        });
        fs::write(
            seg_dir.join("speaker_labels.json"),
            serde_json::to_vec_pretty(&labels_json).unwrap(),
        )
        .unwrap();

        let inv = survey_repair_inventory(root).unwrap();
        assert!(!inv.complete);
        assert!(
            inv.gaps
                .iter()
                .any(|g| g.reason.contains("labels field is not an array"))
        );
    }
}

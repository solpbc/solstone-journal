// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whole-journal voiceprint similarity scanning for speaker name variants.

use std::path::Path;

use serde::Serialize;
use solstone_core_entity::{
    ConfirmedMerges, EncoderIdentity, EntityMergeOptions, EntityStoreError, commit_entity_merge,
    hold_entity_trust_lock, is_admissible_person, journal_identity_names,
    load_all_journal_entities, normalize_embedding, polite_guards_from_entities, read_identity_map,
    try_load_entity_voiceprints_in_dir,
};
use solstone_core_entity_matching::{
    honorific_specificity, honorific_titles_conflict, is_name_variant_match,
    normalize_resolution_query, polite_base_normalized, polite_names_match,
};

use crate::bootstrap::{NAME_MERGE_THRESHOLD, dot};
use crate::pair_answers::{PairState, pair_state_with_merges, suggestion_dismissed_with_merges};

const EMBEDDING_WIDTH: usize = 256;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantCandidate {
    pub source_id: String,
    pub source_label: String,
    pub target_id: String,
    pub target_label: String,
    pub similarity: f64,
    pub readiness: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantMatch {
    pub name_a: String,
    pub name_b: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantAmbiguityCandidate {
    pub name: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantAmbiguity {
    pub name: String,
    pub candidates: Vec<NameVariantAmbiguityCandidate>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NameVariantScan {
    pub candidates: Vec<NameVariantCandidate>,
    pub entities_with_voiceprints: usize,
    pub pairs_compared: usize,
    pub matches_found: Vec<NameVariantMatch>,
    pub ambiguous: Vec<NameVariantAmbiguity>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantAutoMerged {
    pub canonical: String,
    pub alias: String,
    pub similarity: f64,
    pub preview: solstone_core_entity::EntityMergePreview,
}

/// A ready pair left alone because the owner already said they are different people.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NameVariantKeptSeparate {
    pub canonical: String,
    pub alias: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ResolveNameVariantsStats {
    pub entities_with_voiceprints: usize,
    pub pairs_compared: usize,
    pub matches_found: Vec<NameVariantMatch>,
    pub auto_merged: Vec<NameVariantAutoMerged>,
    pub kept_separate: Vec<NameVariantKeptSeparate>,
    pub ambiguous: Vec<NameVariantAmbiguity>,
    pub errors: Vec<String>,
}

#[derive(Debug)]
struct Centroid {
    id: String,
    name: String,
    forms: Vec<String>,
    values: Vec<f32>,
}

/// Find unambiguous speaker name-variant merge candidates without mutating the journal.
pub fn detect_name_variant_candidates(
    journal_root: &Path,
) -> Result<NameVariantScan, EntityStoreError> {
    let mut centroids = Vec::new();
    let entities = load_all_journal_entities(journal_root)?;
    let owner_names = journal_identity_names(journal_root);
    let polite_guards =
        polite_guards_from_entities(&entities, owner_names.iter().map(String::as_str));
    // Reuse the owning store's identity resolution for the whole scan. Resolving
    // each person's voiceprints separately rereads every identity each time.
    let directories = read_identity_map(journal_root)?.resolved;
    for entity in entities {
        if !is_admissible_person(&entity) || entity.is_principal() {
            continue;
        }
        let name = entity
            .value
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let mut forms = vec![name.to_owned()];
        if let Some(aka) = entity
            .value
            .get("aka")
            .and_then(serde_json::Value::as_array)
        {
            for alias in aka.iter().filter_map(serde_json::Value::as_str) {
                let alias = alias.trim();
                if !alias.is_empty() {
                    forms.push(alias.to_owned());
                }
            }
        }
        let Some(directory) = directories.get(&entity.id) else {
            continue;
        };
        let archive = match try_load_entity_voiceprints_in_dir(journal_root, directory) {
            Ok(Some(archive)) => archive,
            Ok(None) => continue,
            Err(error) => {
                log::warn!(
                    "failed to load voiceprints for entity {}: {}",
                    entity.id,
                    error
                );
                continue;
            }
        };
        if archive.rows == 0 {
            continue;
        }
        // Only rows from current recordings describe the voice comparably.
        let current = archive
            .embeddings
            .chunks_exact(EMBEDDING_WIDTH)
            .zip(archive.metadata.iter())
            .filter(|(_, raw)| {
                serde_json::from_str::<serde_json::Value>(raw).map_or(true, |metadata| {
                    !crate::retired_model::row_from_retired_model(journal_root, &metadata)
                })
            })
            .flat_map(|(row, _)| row.iter().copied())
            .collect::<Vec<_>>();
        let Some(values) = plain_mean_centroid(&current) else {
            continue;
        };
        centroids.push(Centroid {
            id: entity.id,
            name: name.to_owned(),
            forms,
            values,
        });
    }

    let mut scan = NameVariantScan {
        entities_with_voiceprints: centroids.len(),
        ..NameVariantScan::default()
    };
    let mut neighbors = vec![Vec::<(usize, f64)>::new(); centroids.len()];
    for i in 0..centroids.len() {
        for j in (i + 1)..centroids.len() {
            scan.pairs_compared += 1;
            let similarity = f64::from(dot(&centroids[i].values, &centroids[j].values));
            if meets_name_merge_threshold(similarity) {
                let rounded = round_similarity(similarity);
                scan.matches_found.push(NameVariantMatch {
                    name_a: centroids[i].name.clone(),
                    name_b: centroids[j].name.clone(),
                    similarity: rounded,
                });
                neighbors[i].push((j, similarity));
                neighbors[j].push((i, similarity));
            }
        }
    }

    for (i, matches) in neighbors.iter().enumerate() {
        if matches.len() > 1 {
            scan.ambiguous.push(ambiguity_for(&centroids, matches, i));
        }
    }

    for i in 0..centroids.len() {
        if neighbors[i].len() != 1 {
            continue;
        }
        let (j, similarity) = neighbors[i][0];
        if i >= j || neighbors[j].len() != 1 {
            continue;
        }
        let (target, source) = if polite_names_match(&centroids[i].name, &centroids[j].name)
            && honorific_specificity(&centroids[i].name)
                != honorific_specificity(&centroids[j].name)
        {
            if honorific_specificity(&centroids[i].name) < honorific_specificity(&centroids[j].name)
            {
                (i, j)
            } else {
                (j, i)
            }
        } else if centroids[i].name.chars().count() >= centroids[j].name.chars().count() {
            (i, j)
        } else {
            (j, i)
        };
        let rounded = round_similarity(similarity);
        let has_title_conflict = centroids[source].forms.iter().any(|left| {
            centroids[target]
                .forms
                .iter()
                .any(|right| honorific_titles_conflict(left, right))
        });
        let polite_blocked = polite_names_match(&centroids[source].name, &centroids[target].name)
            && {
                let source_norm = normalize_resolution_query(&centroids[source].name);
                let base = polite_base_normalized(&source_norm);
                !polite_guards.allows_polite_base(true, false, base)
            };
        if !has_title_conflict
            && !polite_blocked
            && is_name_variant_match(&centroids[source].name, &centroids[target].name)
        {
            scan.candidates.push(NameVariantCandidate {
                source_id: centroids[source].id.clone(),
                source_label: centroids[source].name.clone(),
                target_id: centroids[target].id.clone(),
                target_label: centroids[target].name.clone(),
                similarity: rounded,
                readiness: "ready".to_owned(),
            });
        } else {
            scan.ambiguous.push(NameVariantAmbiguity {
                name: centroids[i].name.clone(),
                candidates: vec![NameVariantAmbiguityCandidate {
                    name: centroids[j].name.clone(),
                    similarity: rounded,
                }],
            });
        }
    }

    Ok(scan)
}

/// Apply a completed scan's ready candidates when requested, retaining per-merge failures.
///
/// A merge can't be undone, so a pair the owner kept separate is never merged,
/// nor is one whose answers can't be read.
pub fn resolve_name_variant_candidates(
    scan: NameVariantScan,
    journal_root: &Path,
    commit: bool,
    encoder: &EncoderIdentity,
) -> ResolveNameVariantsStats {
    let mut stats = ResolveNameVariantsStats {
        entities_with_voiceprints: scan.entities_with_voiceprints,
        pairs_compared: scan.pairs_compared,
        matches_found: scan.matches_found,
        ambiguous: scan.ambiguous,
        ..ResolveNameVariantsStats::default()
    };
    let dry_run_merges =
        (!commit && !scan.candidates.is_empty()).then(|| ConfirmedMerges::load(journal_root));
    for candidate in scan.candidates {
        // Held from the check to the merge, so an answer can't land in between.
        // A dismissed suggestion is written under its own lock and still can.
        let _trust = if commit {
            match hold_entity_trust_lock(journal_root) {
                Ok(lock) => Some(lock),
                Err(error) => {
                    stats.errors.push(merge_failure(&candidate, &error));
                    continue;
                }
            }
        } else {
            None
        };
        let kept_separate = if commit {
            ConfirmedMerges::load(journal_root).and_then(|merges| {
                owner_kept_separate_with_merges(journal_root, &candidate, &merges)
            })
        } else {
            match dry_run_merges.as_ref().expect("dry-run merges loaded") {
                Ok(merges) => owner_kept_separate_with_merges(journal_root, &candidate, merges),
                Err(error) => Err(error.clone()),
            }
        };
        match kept_separate {
            Ok(false) => {}
            Ok(true) => {
                stats.kept_separate.push(NameVariantKeptSeparate {
                    canonical: candidate.target_label,
                    alias: candidate.source_label,
                    similarity: candidate.similarity,
                });
                continue;
            }
            Err(error) => {
                stats.errors.push(format!(
                    "Skipped {} -> {}: the owner's earlier answers couldn't be read: {error}",
                    candidate.source_label, candidate.target_label
                ));
                continue;
            }
        }
        let preview = match solstone_core_entity::preview_entity_merge(
            journal_root,
            &candidate.source_id,
            &candidate.target_id,
            EntityMergeOptions {
                keep_source_as_aka: true,
            },
        ) {
            Ok(preview) => preview,
            Err(error) => {
                stats.errors.push(error.to_string());
                continue;
            }
        };
        if commit
            && let Err(error) = commit_entity_merge(
                journal_root,
                &candidate.source_id,
                &candidate.target_id,
                EntityMergeOptions {
                    keep_source_as_aka: true,
                },
                encoder,
            )
        {
            stats.errors.push(merge_failure(&candidate, &error));
            continue;
        }
        stats.auto_merged.push(NameVariantAutoMerged {
            canonical: candidate.target_label,
            alias: candidate.source_label,
            similarity: candidate.similarity,
            preview,
        });
    }
    stats
}

fn owner_kept_separate_with_merges(
    journal_root: &Path,
    candidate: &NameVariantCandidate,
    merges: &ConfirmedMerges,
) -> Result<bool, String> {
    let (source, target) = (&candidate.source_id, &candidate.target_id);
    Ok(
        pair_state_with_merges(journal_root, source, target, merges)? == PairState::OwnerAnswered
            || suggestion_dismissed_with_merges(journal_root, source, target, merges)?,
    )
}

fn merge_failure(candidate: &NameVariantCandidate, error: &dyn std::fmt::Display) -> String {
    format!(
        "Failed to merge {} -> {}: {error}",
        candidate.source_label, candidate.target_label
    )
}

fn plain_mean_centroid(embeddings: &[f32]) -> Option<Vec<f32>> {
    let mut sum = vec![0.0_f32; EMBEDDING_WIDTH];
    let mut count = 0_usize;
    for row in embeddings.chunks_exact(EMBEDDING_WIDTH) {
        let Some(normalized) = normalize_embedding(row) else {
            continue;
        };
        for (sum, value) in sum.iter_mut().zip(normalized) {
            *sum += value;
        }
        count += 1;
    }
    if count == 0 {
        return None;
    }
    for value in &mut sum {
        *value /= count as f32;
    }
    normalize_embedding(&sum)
}

fn ambiguity_for(
    centroids: &[Centroid],
    neighbors: &[(usize, f64)],
    index: usize,
) -> NameVariantAmbiguity {
    NameVariantAmbiguity {
        name: centroids[index].name.clone(),
        candidates: neighbors
            .iter()
            .map(|(neighbor, similarity)| NameVariantAmbiguityCandidate {
                name: centroids[*neighbor].name.clone(),
                similarity: round_similarity(*similarity),
            })
            .collect(),
    }
}

fn round_similarity(similarity: f64) -> f64 {
    (similarity * 10_000.0).round() / 10_000.0
}

fn meets_name_merge_threshold(similarity: f64) -> bool {
    similarity >= NAME_MERGE_THRESHOLD
}

#[cfg(test)]
mod tests {
    use super::meets_name_merge_threshold;
    use crate::bootstrap::NAME_MERGE_THRESHOLD;

    #[test]
    fn ac4_threshold_is_inclusive() {
        assert!(meets_name_merge_threshold(NAME_MERGE_THRESHOLD));
        assert!(!meets_name_merge_threshold(f64::from(0.899_999_f32)));
    }

    #[test]
    fn polite_voiceprint_variants_prefer_bare_target_and_never_auto_merge_role_titles() {
        use serde_json::json;
        use solstone_core_entity::{EncoderIdentity, VoiceprintItem, save_voiceprints_batch};
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let encoder = EncoderIdentity {
            id: "test".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        };

        let save_speaker = |id: &str, name: &str, axis: usize| {
            let entity_dir = root.join("entities").join(id);
            fs::create_dir_all(&entity_dir).unwrap();
            fs::write(
                entity_dir.join("entity.json"),
                json!({"id": id, "name": name, "type": "Person"}).to_string(),
            )
            .unwrap();
            let mut embedding = vec![0.0_f32; 256];
            embedding[axis] = 1.0;
            let item = VoiceprintItem {
                embedding,
                metadata: json!({"stream": "mic", "added_at": 1}),
            };
            save_voiceprints_batch(root, id, &[item], &encoder).unwrap();
        };

        // Polite pairs with identical voiceprints must pick the bare name as target_label
        // even though the suffixed name has more characters.
        save_speaker("tanaka", "田中", 0);
        save_speaker("tanaka_san", "田中さん", 0);
        save_speaker("kim_sy", "김서연", 1);
        save_speaker("kim_sy_nim", "김서연님", 1);

        // Role-title pairs with identical voiceprints must NEVER become ready auto-merge candidates.
        save_speaker("park_sy", "박서연", 2);
        save_speaker("park_sy_gwajang", "박서연 과장님", 2);
        save_speaker("sato", "佐藤", 3);
        save_speaker("sato_bucho", "佐藤部長", 3);
        save_speaker("suzuki_bucho", "鈴木部長", 4);
        save_speaker("suzuki_kacho", "鈴木課長", 4);

        let scan = super::detect_name_variant_candidates(root).unwrap();
        let mut pairs: Vec<(&str, &str)> = scan
            .candidates
            .iter()
            .map(|c| (c.source_label.as_str(), c.target_label.as_str()))
            .collect();
        pairs.sort();
        assert_eq!(pairs, vec![("田中さん", "田中"), ("김서연님", "김서연")]);
    }

    #[test]
    fn voiceprint_auto_merge_respects_aka_and_whole_journal_polite_guards() {
        use serde_json::json;
        use solstone_core_entity::{EncoderIdentity, VoiceprintItem, save_voiceprints_batch};
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let encoder = EncoderIdentity {
            id: "test".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        };

        let write_entity = |id: &str, value: serde_json::Value, axis: Option<usize>| {
            let entity_dir = root.join("entities").join(id);
            fs::create_dir_all(&entity_dir).unwrap();
            fs::write(entity_dir.join("entity.json"), value.to_string()).unwrap();
            if let Some(axis) = axis {
                let mut embedding = vec![0.0_f32; 256];
                embedding[axis] = 1.0;
                let item = VoiceprintItem {
                    embedding,
                    metadata: json!({"stream": "mic", "added_at": 1}),
                };
                save_voiceprints_batch(root, id, &[item], &encoder).unwrap();
            }
        };

        // 1. Conflicting role titles in `aka` on a polite voiceprint pair.
        write_entity(
            "tanaka",
            json!({"id": "tanaka", "name": "田中", "aka": ["田中部長"], "type": "Person"}),
            Some(0),
        );
        write_entity(
            "tanaka_san",
            json!({"id": "tanaka_san", "name": "田中さん", "aka": ["田中課長"], "type": "Person"}),
            Some(0),
        );

        // 2. Conflicting role titles in `aka` on a non-polite name-variant pair.
        write_entity(
            "sato_short",
            json!({"id": "sato_short", "name": "Sato", "aka": ["佐藤部長"], "type": "Person"}),
            Some(1),
        );
        write_entity(
            "sato_full",
            json!({"id": "sato_full", "name": "Sato Kenji", "aka": ["佐藤課長"], "type": "Person"}),
            Some(1),
        );

        // 3. Whole-journal conflicting role titles (one live, one blocked) guarding a bare+polite pair.
        write_entity(
            "takahashi",
            json!({"id": "takahashi", "name": "高橋", "type": "Person"}),
            Some(2),
        );
        write_entity(
            "takahashi_san",
            json!({"id": "takahashi_san", "name": "高橋さん", "type": "Person"}),
            Some(2),
        );
        write_entity(
            "takahashi_bucho",
            json!({"id": "takahashi_bucho", "name": "高橋部長", "type": "Person"}),
            None,
        );
        write_entity(
            "takahashi_kacho",
            json!({"id": "takahashi_kacho", "name": "高橋課長", "type": "Person", "blocked": true}),
            None,
        );

        // 4. Colliding principal entity guarding non-principal polite voiceprint pair.
        write_entity(
            "kim_owner",
            json!({"id": "kim_owner", "name": "김민수", "type": "Person", "is_principal": true}),
            None,
        );
        write_entity(
            "kim_nim",
            json!({"id": "kim_nim", "name": "김민수님", "type": "Person"}),
            Some(3),
        );
        write_entity(
            "kim_ssi",
            json!({"id": "kim_ssi", "name": "김민수 씨", "type": "Person"}),
            Some(3),
        );

        // 5. Configured unpromoted owner in config/journal.json guarding polite voiceprint pair.
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({"identity": {"name": "박영희"}}).to_string(),
        )
        .unwrap();
        write_entity(
            "park_nim",
            json!({"id": "park_nim", "name": "박영희님", "type": "Person"}),
            Some(4),
        );
        write_entity(
            "park_ssi",
            json!({"id": "park_ssi", "name": "박영희 씨", "type": "Person"}),
            Some(4),
        );

        let scan = super::detect_name_variant_candidates(root).unwrap();
        assert!(
            scan.candidates.is_empty(),
            "guarded voiceprint pairs must never become ready auto-merge candidates: {:?}",
            scan.candidates
        );
        assert_eq!(
            scan.ambiguous.len(),
            5,
            "every guarded voiceprint pair must be routed to scan.ambiguous: {:?}",
            scan.ambiguous
        );
    }
}

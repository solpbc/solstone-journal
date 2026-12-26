// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bootstrap Person voiceprints from single-speaker segment evidence.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_entity::{
    EncoderIdentity, EntityResolutionEntity, EntityResolutionError, EntityResolutionOutcome,
    JournalEntity, PoliteCandidateMeta, VoiceprintItem, VoiceprintKey, load_all_journal_entities,
    load_entity_voiceprints_file, record_entity_resolution_from_name_evidence_with_polite_meta,
    save_voiceprints_batch,
};
use solstone_core_journal_io::{
    PathOrDay, SegmentIdentityError, SegmentLayout, day_dirs, iter_segments,
};
use solstone_core_speaker_id::calibration::NOISY_FLYWHEEL_OVERLAP_MAX;
use solstone_core_speaker_id::embeddings::load_embeddings_file;
use thiserror::Error;

use crate::admission::{
    admissible_person_pool, admissible_polite_meta, admissible_resolution_entities,
    saved_choice_excluded_by_admission,
};
use crate::evidence::load_segment_speakers_with_gaps;
use crate::owner_admission::{OwnerAdmission, admitted_owner_id};
use crate::owner_centroid::{OwnerCentroid, OwnerCentroidError, load_owner_centroid};
use crate::voiceprint_accumulation::read_overlap_fraction;
use crate::voiceprint_metadata::{
    VoiceprintMetadata, owner_timezone, provenance_key, segment_start_ts_ms, strict_metadata_key,
};

/// Preserved from the retired Python speaker bootstrap; consumed by the
/// name-variant scan when identifying merge candidates.
pub const NAME_MERGE_THRESHOLD: f64 = 0.90;
const RESOLUTION_FUZZY_THRESHOLD: f64 = 90.0;
const AI_CHAT_STREAMS: [&str; 3] = ["import.chatgpt", "import.claude", "import.gemini"];

#[derive(Debug, Clone, PartialEq)]
pub struct BootstrapRequest {
    pub journal_root: PathBuf,
    pub encoder: EncoderIdentity,
    pub added_at: i64,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BootstrapStats {
    pub segments_scanned: usize,
    pub single_speaker_segments: usize,
    pub speakers_found: BTreeMap<String, usize>,
    pub entities_created: usize,
    pub embeddings_saved: usize,
    pub embeddings_skipped_owner: usize,
    pub embeddings_skipped_duplicate: usize,
    pub speakers_unmatched: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapOutcome {
    IdentityInvalid,
    NoOwnerCentroid,
    Completed(BootstrapStats),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeedFromImportsStats {
    pub segments_scanned: usize,
    pub segments_with_speakers: usize,
    pub speakers_found: BTreeMap<String, usize>,
    pub embeddings_saved: usize,
    pub embeddings_skipped_owner: usize,
    pub embeddings_skipped_duplicate: usize,
    pub speakers_unmatched: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedFromImportsOutcome {
    IdentityInvalid,
    NoOwnerCentroid,
    Completed(SeedFromImportsStats),
}

#[derive(Debug, Error)]
pub enum BootstrapError {
    #[error("entity lookup failed: {0}")]
    Entity(#[from] solstone_core_entity::EntityStoreError),
    #[error("entity resolution failed: {0}")]
    Resolution(#[from] EntityResolutionError),
    #[error("entity lifecycle failed: {0}")]
    Lifecycle(#[from] solstone_core_entity::EntityLifecycleError),
    #[error("owner lookup failed: {0}")]
    Owner(#[from] crate::owner_centroid::OwnerCentroidError),
    #[error("journal path failed: {0}")]
    Path(#[from] solstone_core_journal_io::PathError),
    #[error("journal scan failed at {path}: {source}")]
    Scan {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("segment path is not UTF-8 representable: {}", path.display())]
    NotUtf8 { path: PathBuf },
    #[error(
        "named stream directory \"_default\" cannot be spelled as a record identity: {}",
        path.display()
    )]
    AmbiguousNamedDefault { path: PathBuf },
    #[error("duplicate segment locator: day={day} layout={layout:?} stream={stream} name={name}")]
    DuplicateLocator {
        day: String,
        layout: SegmentLayout,
        stream: String,
        name: String,
    },
    #[error(transparent)]
    Identity(SegmentIdentityError),
    #[error("journal config read failed: {0}")]
    Config(#[from] solstone_core_journal_config::ConfigLoadError),
}

/// Outcome of the validation portion of a requested name merge.
#[derive(Debug, Clone, PartialEq)]
pub enum MergeNamesOutcome {
    Ambiguous {
        field: &'static str,
        ambiguity_id: Option<String>,
        candidates: Vec<solstone_core_entity::ResolutionCandidate>,
    },
    AliasNotFound,
    CanonicalNotFound,
    SameEntity {
        entity_id: String,
    },
    PrincipalEntity {
        entity_id: String,
    },
    Ready {
        alias_entity_id: String,
        canonical_entity_id: String,
    },
}

/// Read the journal's one-speaker evidence and append safe Person voiceprints.
pub fn bootstrap_voiceprints(
    request: &BootstrapRequest,
) -> Result<BootstrapOutcome, BootstrapError> {
    let owner = match bootstrap_owner(&request.journal_root)? {
        BootstrapOwner::IdentityInvalid => return Ok(BootstrapOutcome::IdentityInvalid),
        BootstrapOwner::NoOwnerCentroid => return Ok(BootstrapOutcome::NoOwnerCentroid),
        BootstrapOwner::Resolved(owner) => owner,
    };

    let entities = load_all_journal_entities(&request.journal_root)?;
    let all_entities = entities.iter().collect::<Vec<_>>();
    let unblocked = entities
        .iter()
        .filter(|entity| !entity.is_blocked())
        .collect::<Vec<_>>();
    let pool = admissible_person_pool(&unblocked);
    let resolution_entities = admissible_resolution_entities(&pool);
    let polite_meta = admissible_polite_meta(&pool);
    let owner_names = solstone_core_entity::journal_identity_names(&request.journal_root);
    let polite_guards = solstone_core_entity::polite_guards_from_entities(
        &entities,
        owner_names.iter().map(String::as_str),
    );
    let scope = json!({"kind": "journal"});
    let mut existing_keys = HashMap::<String, HashSet<VoiceprintKey>>::new();
    let mut batches = BTreeMap::<String, Vec<VoiceprintItem>>::new();
    let mut entity_names = HashMap::<String, String>::new();
    let mut stats = BootstrapStats::default();
    let timezone = owner_timezone(&request.journal_root)?;

    for segment in scan_segments(&request.journal_root)? {
        stats.segments_scanned += 1;
        if segment.speakers.len() != 1 {
            continue;
        }
        stats.single_speaker_segments += 1;
        let speaker = &segment.speakers[0];
        if saved_choice_excluded_by_admission(
            &request.journal_root,
            &scope,
            speaker,
            &all_entities,
        )? {
            if !stats.speakers_unmatched.contains(speaker) {
                stats.speakers_unmatched.push(speaker.clone());
            }
            continue;
        }
        let resolution = record_entity_resolution_from_name_evidence_with_polite_meta(
            &request.journal_root,
            speaker,
            &resolution_entities,
            &polite_meta,
            Some(&polite_guards),
            true,
            scope.clone(),
            json!({"lane": "speaker_resolve.bootstrap", "day": segment.day, "segment_id": segment.key}),
            RESOLUTION_FUZZY_THRESHOLD,
            false,
        )?;
        let (entity_id, entity_name) = match resolution.outcome {
            EntityResolutionOutcome::Resolved => resolution
                .entity_index
                .and_then(|index| pool.get(index).copied())
                .map(|entity| {
                    (
                        entity.id.clone(),
                        entity
                            .value
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or(speaker)
                            .to_owned(),
                    )
                })
                .expect("resolved entity index belongs to admitted Person pool"),
            EntityResolutionOutcome::Ambiguous => {
                if !stats.speakers_unmatched.contains(speaker) {
                    stats.speakers_unmatched.push(speaker.clone());
                }
                continue;
            }
            EntityResolutionOutcome::NoMatch => {
                if !stats.speakers_unmatched.contains(speaker) {
                    stats.speakers_unmatched.push(speaker.clone());
                }
                continue;
            }
        };
        entity_names.insert(entity_id.clone(), entity_name.clone());
        stats.speakers_found.entry(entity_name.clone()).or_default();
        let keys = existing_keys.entry(entity_id.clone()).or_insert_with(|| {
            metadata_keys(load_entity_voiceprints_file(
                &request.journal_root,
                &entity_id,
            ))
        });
        let Some(last_seen_ts) = segment_start_ts_ms(&timezone, &segment.day, &segment.key) else {
            continue;
        };
        let training = crate::training_labels::TrainingLabels::read(&segment.path);
        for source in &segment.sources {
            if overlaps(&segment.path, source)
                || !crate::voiceprint_playback::allows_transcript(
                    &segment.path.join(format!("{source}.jsonl")),
                )
            {
                continue;
            }
            let Ok(Some(embeddings)) =
                load_embeddings_file(&segment.path.join(format!("{source}.npz")))
            else {
                continue;
            };
            for (sentence_id, values) in embeddings.statements {
                if !training.allows(Some(source), sentence_id, &entity_id) {
                    continue;
                }
                let key = provenance_key(
                    &segment.day,
                    segment.layout,
                    &segment.stream,
                    &segment.name,
                    source,
                    sentence_id,
                );
                if keys.contains(&key) {
                    stats.embeddings_skipped_duplicate += 1;
                    continue;
                }
                let Some(embedding) = solstone_core_entity::normalize_embedding(&values) else {
                    continue;
                };
                if dot(&embedding, &owner.centroid) >= owner.threshold {
                    stats.embeddings_skipped_owner += 1;
                    continue;
                }
                keys.insert(key);
                *stats.speakers_found.entry(entity_name.clone()).or_default() += 1;
                batches
                    .entry(entity_id.clone())
                    .or_default()
                    .push(VoiceprintItem {
                        embedding,
                        metadata: VoiceprintMetadata::new(
                            &segment.day,
                            segment.layout,
                            &segment.name,
                            source,
                            &segment.stream,
                            sentence_id,
                            request.added_at,
                            last_seen_ts,
                        )
                        .to_json(),
                    });
            }
        }
    }

    for (entity_id, items) in batches {
        if request.dry_run {
            stats.embeddings_saved += items.len();
            continue;
        }
        match save_voiceprints_batch(&request.journal_root, &entity_id, &items, &request.encoder) {
            Ok(saved) => stats.embeddings_saved += saved,
            Err(error) => stats.errors.push(format!(
                "Failed to save for {}: {error}",
                entity_names.get(&entity_id).unwrap_or(&entity_id),
            )),
        }
    }
    Ok(BootstrapOutcome::Completed(stats))
}

/// Seed existing entities from speaker-attributed non-AI import transcripts.
pub fn seed_from_imports(
    request: &BootstrapRequest,
) -> Result<SeedFromImportsOutcome, BootstrapError> {
    let owner = match bootstrap_owner(&request.journal_root)? {
        BootstrapOwner::IdentityInvalid => return Ok(SeedFromImportsOutcome::IdentityInvalid),
        BootstrapOwner::NoOwnerCentroid => return Ok(SeedFromImportsOutcome::NoOwnerCentroid),
        BootstrapOwner::Resolved(owner) => owner,
    };

    let entities = load_all_journal_entities(&request.journal_root)?;
    let all_entities = entities.iter().collect::<Vec<_>>();
    let unblocked = entities
        .iter()
        .filter(|entity| !entity.is_blocked())
        .collect::<Vec<_>>();
    let pool = admissible_person_pool(&unblocked);
    let resolution_entities = admissible_resolution_entities(&pool);
    let polite_meta = admissible_polite_meta(&pool);
    let owner_names = solstone_core_entity::journal_identity_names(&request.journal_root);
    let polite_guards = solstone_core_entity::polite_guards_from_entities(
        &entities,
        owner_names.iter().map(String::as_str),
    );
    let scope = json!({"kind": "journal"});
    let mut speaker_entity_cache = HashMap::<String, Option<(String, String)>>::new();
    let mut existing_keys = HashMap::<String, HashSet<VoiceprintKey>>::new();
    let mut batches = BTreeMap::<String, Vec<VoiceprintItem>>::new();
    let mut stats = SeedFromImportsStats::default();
    let timezone = owner_timezone(&request.journal_root)?;

    for segment in scan_segments(&request.journal_root)? {
        if !segment.stream.starts_with("import.")
            || AI_CHAT_STREAMS.contains(&segment.stream.as_str())
        {
            continue;
        }
        stats.segments_scanned += 1;
        let speaker_entries = parse_conversation_speakers(&segment.path);
        if speaker_entries.is_empty() {
            continue;
        }
        stats.segments_with_speakers += 1;
        let Some(last_seen_ts) = segment_start_ts_ms(&timezone, &segment.day, &segment.key) else {
            continue;
        };

        let training = crate::training_labels::TrainingLabels::read(&segment.path);
        for source in &segment.sources {
            if overlaps(&segment.path, source)
                || !crate::voiceprint_playback::allows_transcript(
                    &segment.path.join(format!("{source}.jsonl")),
                )
            {
                continue;
            }
            let source_path = segment.path.join(format!("{source}.jsonl"));
            let statement_times = if !source_path.exists() {
                HashMap::new()
            } else {
                match read_statement_times(&source_path) {
                    Ok(times) => times,
                    Err(error) => {
                        stats.errors.push(format!(
                            "Failed to read source transcript {}/{}/{}: {error}",
                            segment.day, segment.key, source
                        ));
                        continue;
                    }
                }
            };
            let Ok(Some(embeddings)) =
                load_embeddings_file(&segment.path.join(format!("{source}.npz")))
            else {
                continue;
            };
            for (sentence_id, values) in embeddings.statements {
                let Some(target_time) = statement_times.get(&sentence_id).copied() else {
                    continue;
                };
                let Some(speaker_name) = find_speaker_at_time(&speaker_entries, target_time) else {
                    continue;
                };
                if !speaker_entity_cache.contains_key(speaker_name) {
                    let entity = if saved_choice_excluded_by_admission(
                        &request.journal_root,
                        &scope,
                        speaker_name,
                        &all_entities,
                    )? {
                        None
                    } else {
                        let resolution =
                            record_entity_resolution_from_name_evidence_with_polite_meta(
                                &request.journal_root,
                                speaker_name,
                                &resolution_entities,
                                &polite_meta,
                                Some(&polite_guards),
                                true,
                                scope.clone(),
                                json!({"lane": "apps.speakers.seed_from_imports", "day": segment.day, "segment_id": segment.key, "field": "speaker"}),
                                RESOLUTION_FUZZY_THRESHOLD,
                                false,
                            )?;
                        (resolution.outcome == EntityResolutionOutcome::Resolved)
                            .then(|| {
                                resolution
                                    .entity_index
                                    .and_then(|index| pool.get(index).copied())
                                    .map(|entity| {
                                        (
                                            entity.id.clone(),
                                            entity
                                                .value
                                                .get("name")
                                                .and_then(Value::as_str)
                                                .unwrap_or(speaker_name)
                                                .to_owned(),
                                        )
                                    })
                            })
                            .flatten()
                    };
                    speaker_entity_cache.insert(speaker_name.to_owned(), entity);
                }
                let entity = speaker_entity_cache
                    .get(speaker_name)
                    .expect("speaker cache entry was just inserted")
                    .clone();
                let Some((entity_id, entity_name)) = entity else {
                    if !stats
                        .speakers_unmatched
                        .iter()
                        .any(|name| name == speaker_name)
                    {
                        stats.speakers_unmatched.push(speaker_name.to_owned());
                    }
                    continue;
                };
                if !training.allows(Some(source), sentence_id, &entity_id) {
                    continue;
                }
                stats.speakers_found.entry(entity_name.clone()).or_default();
                let keys = existing_keys.entry(entity_id.clone()).or_insert_with(|| {
                    metadata_keys(load_entity_voiceprints_file(
                        &request.journal_root,
                        &entity_id,
                    ))
                });
                let key = provenance_key(
                    &segment.day,
                    segment.layout,
                    &segment.stream,
                    &segment.name,
                    source,
                    sentence_id,
                );
                if keys.contains(&key) {
                    stats.embeddings_skipped_duplicate += 1;
                    continue;
                }
                let Some(embedding) = solstone_core_entity::normalize_embedding(&values) else {
                    continue;
                };
                if dot(&embedding, &owner.centroid) >= owner.threshold {
                    stats.embeddings_skipped_owner += 1;
                    continue;
                }
                keys.insert(key);
                *stats.speakers_found.entry(entity_name).or_default() += 1;
                batches.entry(entity_id).or_default().push(VoiceprintItem {
                    embedding,
                    metadata: VoiceprintMetadata::new(
                        &segment.day,
                        segment.layout,
                        &segment.name,
                        source,
                        &segment.stream,
                        sentence_id,
                        request.added_at,
                        last_seen_ts,
                    )
                    .to_json(),
                });
            }
        }
    }

    for (entity_id, items) in batches {
        if request.dry_run {
            stats.embeddings_saved += items.len();
            continue;
        }
        match save_voiceprints_batch(&request.journal_root, &entity_id, &items, &request.encoder) {
            Ok(saved) => stats.embeddings_saved += saved,
            Err(error) => stats
                .errors
                .push(format!("Failed to save for {entity_id}: {error}")),
        }
    }
    Ok(SeedFromImportsOutcome::Completed(stats))
}

enum BootstrapOwner {
    IdentityInvalid,
    NoOwnerCentroid,
    Resolved(OwnerCentroid),
}

/// Whether a recording has more overlapping speech than any voiceprint writer
/// takes a voiceprint from.
fn overlaps(segment: &Path, source: &str) -> bool {
    read_overlap_fraction(&segment.join(format!("{source}.jsonl"))) > NOISY_FLYWHEEL_OVERLAP_MAX
}

fn bootstrap_owner(journal_root: &Path) -> Result<BootstrapOwner, BootstrapError> {
    let owner_id = match admitted_owner_id(journal_root) {
        OwnerAdmission::Admitted(id) => id,
        OwnerAdmission::Invalid => return Ok(BootstrapOwner::IdentityInvalid),
    };
    match load_owner_centroid(journal_root, &owner_id) {
        Ok(Some(owner)) => Ok(BootstrapOwner::Resolved(owner)),
        Ok(None) => Ok(BootstrapOwner::NoOwnerCentroid),
        Err(OwnerCentroidError::IdentityInvalid | OwnerCentroidError::TargetMismatch { .. }) => {
            Ok(BootstrapOwner::IdentityInvalid)
        }
        Err(error) => Err(BootstrapError::Owner(error)),
    }
}

/// Resolve both names and perform every merge guard before the write.
pub fn merge_names(
    journal_root: &Path,
    alias_name: &str,
    canonical_name: &str,
) -> Result<MergeNamesOutcome, BootstrapError> {
    let entities = load_all_journal_entities(journal_root)?;
    let resolution_entities = entities
        .iter()
        .map(JournalEntity::resolution_entity)
        .collect::<Vec<_>>();
    let polite_meta = entities
        .iter()
        .map(|entity| PoliteCandidateMeta {
            is_person: entity
                .entity_type()
                .is_none_or(|t| t.trim().is_empty() || t.trim().eq_ignore_ascii_case("Person")),
            is_principal: entity.is_principal(),
        })
        .collect::<Vec<_>>();
    let owner_names = solstone_core_entity::journal_identity_names(journal_root);
    let polite_guards = solstone_core_entity::polite_guards_from_entities(
        &entities,
        owner_names.iter().map(String::as_str),
    );
    let alias = resolve_merge_name(
        journal_root,
        alias_name,
        &resolution_entities,
        &polite_meta,
        &polite_guards,
        "alias",
    )?;
    let alias_id = match alias.outcome {
        EntityResolutionOutcome::Ambiguous => return Ok(ambiguous("alias", alias)),
        EntityResolutionOutcome::NoMatch => return Ok(MergeNamesOutcome::AliasNotFound),
        EntityResolutionOutcome::Resolved => entity_id(&entities, alias.entity_index),
    };
    let canonical = resolve_merge_name(
        journal_root,
        canonical_name,
        &resolution_entities,
        &polite_meta,
        &polite_guards,
        "canonical",
    )?;
    let canonical_id = match canonical.outcome {
        EntityResolutionOutcome::Ambiguous => return Ok(ambiguous("canonical", canonical)),
        EntityResolutionOutcome::NoMatch => return Ok(MergeNamesOutcome::CanonicalNotFound),
        EntityResolutionOutcome::Resolved => entity_id(&entities, canonical.entity_index),
    };
    if alias_id == canonical_id {
        return Ok(MergeNamesOutcome::SameEntity {
            entity_id: alias_id,
        });
    }
    if entities
        .iter()
        .any(|entity| entity.is_principal() && (entity.id == alias_id || entity.id == canonical_id))
    {
        return Ok(MergeNamesOutcome::PrincipalEntity {
            entity_id: entities
                .iter()
                .find(|entity| {
                    entity.is_principal() && (entity.id == alias_id || entity.id == canonical_id)
                })
                .map(|entity| entity.id.clone())
                .expect("principal entity was found"),
        });
    }
    Ok(MergeNamesOutcome::Ready {
        alias_entity_id: alias_id,
        canonical_entity_id: canonical_id,
    })
}

fn resolve_merge_name(
    journal_root: &Path,
    name: &str,
    entities: &[EntityResolutionEntity],
    polite_meta: &[PoliteCandidateMeta],
    polite_guards: &solstone_core_entity::PoliteGuards,
    field: &str,
) -> Result<solstone_core_entity::EntityResolution, BootstrapError> {
    Ok(
        record_entity_resolution_from_name_evidence_with_polite_meta(
            journal_root,
            name,
            entities,
            polite_meta,
            Some(polite_guards),
            true,
            json!({"kind": "journal"}),
            json!({"lane": "speaker_resolve.bootstrap.merge_names", "field": field}),
            RESOLUTION_FUZZY_THRESHOLD,
            false,
        )?,
    )
}

fn ambiguous(
    field: &'static str,
    resolution: solstone_core_entity::EntityResolution,
) -> MergeNamesOutcome {
    MergeNamesOutcome::Ambiguous {
        field,
        ambiguity_id: resolution.ambiguity_id,
        candidates: resolution.candidates,
    }
}

fn entity_id(entities: &[JournalEntity], index: Option<usize>) -> String {
    entities
        .get(index.expect("resolved outcome has an entity index"))
        .map(|entity| entity.id.clone())
        .expect("resolved entity index belongs to supplied entity list")
}

#[derive(Debug)]
pub(crate) struct ScannedSegment {
    pub(crate) day: String,
    pub(crate) layout: SegmentLayout,
    pub(crate) stream: String,
    pub(crate) name: String,
    pub(crate) key: String,
    pub(crate) path: PathBuf,
    pub(crate) speakers: Vec<String>,
    pub(crate) sources: Vec<String>,
}

pub(crate) fn scan_segments(journal_root: &Path) -> Result<Vec<ScannedSegment>, BootstrapError> {
    let mut days = day_dirs(journal_root)?.into_iter().collect::<Vec<_>>();
    days.sort_by(|left, right| left.0.cmp(&right.0));
    let mut scanned = Vec::new();
    let mut seen = HashSet::<(String, SegmentLayout, String, String)>::new();
    for (day, path) in days {
        for segment in iter_segments(journal_root, PathOrDay::Directory(&path))? {
            let identity = match segment.locator_identity() {
                Ok(identity) => identity,
                Err(SegmentIdentityError::NotUtf8 { path }) => {
                    return Err(BootstrapError::NotUtf8 { path });
                }
                Err(SegmentIdentityError::AmbiguousNamedDefault { path }) => {
                    return Err(BootstrapError::AmbiguousNamedDefault { path });
                }
                Err(error) => return Err(BootstrapError::Identity(error)),
            };
            if !seen.insert((
                day.clone(),
                identity.layout,
                identity.stream.to_owned(),
                identity.name.to_owned(),
            )) {
                return Err(BootstrapError::DuplicateLocator {
                    day: day.clone(),
                    layout: identity.layout,
                    stream: identity.stream.to_owned(),
                    name: identity.name.to_owned(),
                });
            }
            let (speakers, _) = load_segment_speakers_with_gaps(segment.path());
            let mut sources = fs::read_dir(segment.path())
                .map_err(|source| BootstrapError::Scan {
                    path: segment.path().to_path_buf(),
                    source,
                })?
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let path = entry.path();
                    (path.is_file() && path.extension().is_some_and(|extension| extension == "npz"))
                        .then(|| path.file_stem()?.to_str().map(str::to_owned))
                        .flatten()
                })
                .collect::<Vec<_>>();
            sources.sort();
            scanned.push(ScannedSegment {
                day: day.clone(),
                layout: identity.layout,
                stream: identity.stream.to_owned(),
                name: identity.name.to_owned(),
                key: identity.key.to_owned(),
                path: segment.path().to_path_buf(),
                speakers,
                sources,
            });
        }
    }
    scanned.sort_by(|left, right| {
        left.day
            .cmp(&right.day)
            .then_with(|| left.layout.cmp(&right.layout))
            .then_with(|| left.stream.cmp(&right.stream))
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(scanned)
}

fn parse_conversation_speakers(segment_dir: &Path) -> Vec<(i64, String)> {
    let Ok(Some(contents)) = solstone_core_transcripts::read_spoken_conversation(
        &segment_dir.join("conversation_transcript.jsonl"),
        |file| std::io::read_to_string(file),
    ) else {
        return Vec::new();
    };
    let mut entries = contents
        .lines()
        .skip(1)
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|entry| {
            let speaker = entry.get("speaker")?.as_str()?.trim();
            let start = entry.get("start")?.as_str()?;
            (!speaker.is_empty())
                .then(|| time_str_to_seconds(start).map(|seconds| (seconds, speaker.to_owned())))
                .flatten()
        })
        .collect::<Vec<_>>();
    entries.sort_by_key(|(seconds, _)| *seconds);
    entries
}

fn read_statement_times(path: &Path) -> Result<HashMap<i64, i64>, std::io::Error> {
    let contents = fs::read_to_string(path)?;
    Ok(contents
        .lines()
        .skip(1)
        .enumerate()
        .filter_map(|(index, line)| {
            serde_json::from_str::<Value>(line)
                .ok()
                .and_then(|entry| entry.get("start")?.as_str().and_then(time_str_to_seconds))
                .map(|seconds| {
                    (
                        i64::try_from(index + 1).expect("line index fits i64"),
                        seconds,
                    )
                })
        })
        .collect())
}

fn time_str_to_seconds(value: &str) -> Option<i64> {
    let mut parts = value.split(':');
    let hour = parts.next()?.parse::<i64>().ok()?;
    let minute = parts.next()?.parse::<i64>().ok()?;
    let second = parts.next()?.parse::<i64>().ok()?;
    (!value.is_empty()).then_some(hour * 3600 + minute * 60 + second)
}

fn find_speaker_at_time(entries: &[(i64, String)], target_seconds: i64) -> Option<&str> {
    let index = entries.partition_point(|(seconds, _)| *seconds <= target_seconds);
    index.checked_sub(1).map(|index| entries[index].1.as_str())
}

fn metadata_keys(
    archive: Option<solstone_core_entity::VoiceprintArchive>,
) -> HashSet<VoiceprintKey> {
    archive
        .into_iter()
        .flat_map(|archive| archive.metadata)
        .filter_map(|raw| serde_json::from_str::<Value>(&raw).ok())
        .filter_map(|value| strict_metadata_key(&value))
        .collect()
}

pub(crate) fn dot(left: &[f32], right: &[f32]) -> f32 {
    left.iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_segments_accepts_distinct_streams_same_day_key() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/alpha/080000_300")).unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/beta/080000_300")).unwrap();
        let segments = scan_segments(root.path()).unwrap();
        assert_eq!(segments.len(), 2);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn scan_segments_refuses_non_utf8_names() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(
            root.path()
                .join("chronicle/20260101")
                .join(OsStr::from_bytes(b"s\xff"))
                .join("080000_300"),
        )
        .unwrap();
        let error = scan_segments(root.path()).unwrap_err();
        assert!(matches!(error, BootstrapError::NotUtf8 { .. }), "{error:?}");
    }

    #[test]
    fn scan_segments_scans_direct_and_named_default_twins() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/080000_300")).unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/_default/080000_300")).unwrap();
        let segments = scan_segments(root.path()).unwrap();
        assert_eq!(segments.len(), 2);
        let locators = segments
            .iter()
            .map(|s| (s.day.as_str(), s.layout, s.stream.as_str(), s.name.as_str()))
            .collect::<HashSet<_>>();
        assert!(locators.contains(&("20260101", SegmentLayout::Direct, "_default", "080000_300")));
        assert!(locators.contains(&("20260101", SegmentLayout::Named, "_default", "080000_300")));
    }

    #[test]
    fn scan_segments_scans_suffix_siblings() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/mic/093000_300_a")).unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101/mic/093000_300_b")).unwrap();
        let segments = scan_segments(root.path()).unwrap();
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].name, "093000_300_a");
        assert_eq!(segments[0].key, "093000_300");
        assert_eq!(segments[1].name, "093000_300_b");
        assert_eq!(segments[1].key, "093000_300");
    }

    #[test]
    fn scan_segments_returns_canonical_locator_order() {
        let root = tempfile::tempdir().unwrap();
        for relative in [
            "chronicle/20260102/zeta/090000_300_b",
            "chronicle/20260101/beta/100000_300",
            "chronicle/20260101/080000_300",
            "chronicle/20260101/_default/070000_300",
            "chronicle/20260101/alpha/090000_300_b",
            "chronicle/20260101/alpha/090000_300_a",
        ] {
            fs::create_dir_all(root.path().join(relative)).unwrap();
        }

        let segments = scan_segments(root.path()).unwrap();
        let locators = segments
            .iter()
            .map(|segment| {
                (
                    segment.day.as_str(),
                    segment.layout,
                    segment.stream.as_str(),
                    segment.name.as_str(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            locators,
            vec![
                ("20260101", SegmentLayout::Direct, "_default", "080000_300",),
                ("20260101", SegmentLayout::Named, "_default", "070000_300",),
                ("20260101", SegmentLayout::Named, "alpha", "090000_300_a",),
                ("20260101", SegmentLayout::Named, "alpha", "090000_300_b",),
                ("20260101", SegmentLayout::Named, "beta", "100000_300",),
                ("20260102", SegmentLayout::Named, "zeta", "090000_300_b",),
            ]
        );
    }

    #[test]
    fn merge_names_enforces_polite_person_guards_and_blocks_cross_type_fuzzy() {
        let root = tempfile::tempdir().unwrap();
        for (id, value) in [
            (
                "alice_smith_co",
                json!({"id":"alice_smith_co","name":"Alice Smith","type":"Company"}),
            ),
            (
                "tanaka",
                json!({"id":"tanaka","name":"田中","type":"Person"}),
            ),
            (
                "suzuki",
                json!({"id":"suzuki","name":"鈴木","type":"Person"}),
            ),
        ] {
            solstone_core_entity::save_entity_identity(root.path(), id, &value, None).unwrap();
        }

        // Cross-type 4+ char polite fuzzy ("Alice Smith님" vs Company("Alice Smith")) must not match or create ambiguity.
        assert_eq!(
            merge_names(root.path(), "Alice Smith님", "鈴木").unwrap(),
            MergeNamesOutcome::AliasNotFound
        );
        // Valid Person polite alias resolves to Person("田中").
        assert_eq!(
            merge_names(root.path(), "田中さん", "鈴木").unwrap(),
            MergeNamesOutcome::Ready {
                alias_entity_id: "tanaka".to_owned(),
                canonical_entity_id: "suzuki".to_owned(),
            }
        );
    }
}

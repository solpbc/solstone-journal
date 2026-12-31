// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use solstone_core_journal_io::AtomicWriteOptions;
use solstone_core_journal_io::DirEntryKind;
use solstone_core_journal_io::JournalSnapshot;
use solstone_core_journal_io::JsonWriteOptions;
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::MalformedPolicy;
use solstone_core_journal_io::PathOrDay;
use solstone_core_journal_io::SnapshotError;
use solstone_core_journal_io::append_jsonl;
use solstone_core_journal_io::atomic_replace;
use solstone_core_journal_io::contained_path;
use solstone_core_journal_io::day_dirs;
use solstone_core_journal_io::hold_lock;
use solstone_core_journal_io::hold_or_reuse_lock;
use solstone_core_journal_io::iter_segments;
use solstone_core_journal_io::list_dir_entries;
use solstone_core_journal_io::path_lexists;
use solstone_core_journal_io::read_bytes;
use solstone_core_journal_io::read_json;
use solstone_core_journal_io::read_jsonl;
use solstone_core_journal_io::read_text;
use solstone_core_journal_io::restore_snapshot;
use solstone_core_journal_io::write_json;
use solstone_core_journal_io::write_jsonl;
use solstone_core_window_catalog::{ENGLISH, strings, text};

use crate::{
    EntityLifecycleError, EntityOperationContext, EntityOperationKind, EntityStoreError,
    EntityWriteError, hold_entity_trust_lock, read_entity_identity, save_entity_identity,
};

use super::facet_links::{FolderState, LinkDirs, LinkFieldPolicy, LinkFolderError};
use super::identity::{IdentityObservation, observe_entity_identity};
use super::lifecycle::ChosenEntity;
use super::map::read_identity_map;
use super::merge_names::{ActivityNames, Known, Others};
use super::observations::{
    ObservationChange, ObservationParseSource, apply_observation_change, parse_observation_file,
};

use super::merge_rollback::MergeRollback;
use super::voiceprints::{
    EMBEDDING_WIDTH, EncoderIdentity, VoiceprintArchive, VoiceprintEnvelope, VoiceprintKey,
    read_voiceprints_npz, resolve_voiceprint_path, voiceprint_key_from_metadata,
    write_voiceprints_npz,
};

const PHASES: [&str; 9] = [
    "voiceprints",
    "faceprints",
    "facets",
    "segments",
    "activities",
    "cleanup",
    "observation relation remap",
    "history",
    "audit",
];
type FailureInjector = dyn Fn(&str, usize) -> bool;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EntityMergeOptions {
    pub keep_source_as_aka: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EntityMergePreview {
    pub source_id: String,
    pub target_id: String,
    pub target_identity: Value,
    pub aliases_added: usize,
    pub emails_added: usize,
    pub voiceprints_added: usize,
    pub voiceprints_target_total: usize,
    pub notes_on_source: usize,
    pub speaker_labels: usize,
    pub activity_records: usize,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntityMergeReport {
    pub merge_id: String,
    pub source_id: String,
    pub target_id: String,
    pub completed_phases: Vec<String>,
    pub aliases_added: usize,
    pub emails_added: usize,
    /// Final durable-operation counters, including phases that run after the
    /// audit record is first assembled.
    pub counts: Value,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct VoiceprintMergeStats {
    pub added: usize,
    pub skipped_duplicate: usize,
    pub target_total: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct FacetMergeStats {
    pub moved_count: usize,
    pub merged_count: usize,
    pub observations_appended: usize,
    pub touched_facets: Vec<String>,
    pub source_facet_ids: Vec<String>,
    pub removed_source_dirs: Vec<String>,
    pub unreadable_links: usize,
}
#[derive(Debug, Default)]
struct MergeStats {
    voiceprints_added: usize,
    voiceprints_skipped_duplicate: usize,
    voiceprints_target_total: usize,
    facets_moved: usize,
    facets_merged: usize,
    facets_observations_appended: usize,
    segments_labels_rewritten: usize,
    segments_corrections_rewritten: usize,
    segments_files_scanned: usize,
    activities_records_rewritten: usize,
    activities_fields_rewritten: usize,
    activities_files_scanned: usize,
    activities_files_rewritten: usize,
    observation_relations_rewritten: usize,
}
fn audit_counts(
    stats: &MergeStats,
    akas_added: usize,
    emails_added: usize,
    principal_transferred: bool,
) -> Value {
    json!({"identity":{"akas_added":akas_added,"emails_added":emails_added,"principal_transferred":principal_transferred},"voiceprints":{"added":stats.voiceprints_added,"skipped_duplicate":stats.voiceprints_skipped_duplicate,"target_total":stats.voiceprints_target_total},"facets":{"moved":stats.facets_moved,"merged":stats.facets_merged,"observations_appended":stats.facets_observations_appended,"observation_relations_rewritten":stats.observation_relations_rewritten},"segments":{"labels_rewritten":stats.segments_labels_rewritten,"corrections_rewritten":stats.segments_corrections_rewritten,"files_scanned":stats.segments_files_scanned,"errors":0},"activities":{"records_rewritten":stats.activities_records_rewritten,"fields_rewritten":stats.activities_fields_rewritten,"files_scanned":stats.activities_files_scanned,"files_rewritten":stats.activities_files_rewritten,"errors":0},"edges":{"rows_folded":null,"self_edges_dropped":null,"error":null}})
}

#[derive(Clone, Debug)]
pub enum EntityMergeRefusal {
    SameEntity,
    SourceMissing(String),
    TargetMissing(String),
    SourceHidden,
    TargetHidden,
    BothPrincipal,
    PrincipalIntoNonPerson,
    PersonIntoNonPerson,
    PlaceIntoPerson,
    /// The two could merge or not, by a type that isn't there: it stands for a
    /// person until the owner sets it.
    NoType,
    /// One of the two isn't the entity the owner was shown.
    Changed,
}

impl EntityMergeRefusal {
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::SameEntity => text(
                locale,
                "journal.window.entities.response.merge.refusal.same.entity",
            ),
            Self::SourceMissing(id) => strings(
                locale,
                "journal.window.entities.response.merge.refusal.source.missing",
                [("id", id)],
            ),
            Self::TargetMissing(id) => strings(
                locale,
                "journal.window.entities.response.merge.refusal.target.missing",
                [("id", id)],
            ),
            Self::SourceHidden => text(
                locale,
                "journal.window.entities.response.merge.refusal.source.hidden",
            ),
            Self::TargetHidden => text(
                locale,
                "journal.window.entities.response.merge.refusal.target.hidden",
            ),
            Self::BothPrincipal => text(
                locale,
                "journal.window.entities.response.merge.refusal.both.principal",
            ),
            Self::PrincipalIntoNonPerson => text(
                locale,
                "journal.window.entities.response.merge.refusal.principal.type",
            ),
            Self::PersonIntoNonPerson => text(
                locale,
                "journal.window.entities.response.merge.refusal.person.type",
            ),
            Self::PlaceIntoPerson => text(
                locale,
                "journal.window.entities.response.merge.refusal.person.place",
            ),
            Self::NoType => text(
                locale,
                "journal.window.entities.response.merge.refusal.no.type",
            ),
            Self::Changed => text(
                locale,
                "journal.window.entities.response.photo.face.action.changed",
            ),
        }
    }
}

#[derive(Debug)]
pub enum EntityMergeError {
    Refused(String),
    Rejected(EntityMergeRefusal),
    VoiceprintEncoderMismatch {
        source_entity_id: String,
        target_entity_id: String,
        source_encoder_id: String,
        target_encoder_id: String,
    },
    Read(EntityStoreError),
    Write(EntityWriteError),
    Lifecycle(EntityLifecycleError),
    Snapshot(SnapshotError),
    Audit(solstone_core_journal_io::AppendError),
    Failed {
        failed_phase: String,
        report: Box<EntityMergeReport>,
        rollback_error: Option<String>,
    },
}
impl fmt::Display for EntityMergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(message) => f.write_str(message),
            Self::Rejected(refusal) => f.write_str(&refusal.render(ENGLISH)),
            Self::VoiceprintEncoderMismatch {
                source_entity_id,
                target_entity_id,
                source_encoder_id,
                target_encoder_id,
            } => write!(
                f,
                "voiceprint encoders differ for {source_entity_id} ({source_encoder_id}) and {target_entity_id} ({target_encoder_id})"
            ),
            Self::Read(error) => error.fmt(f),
            Self::Write(error) => error.fmt(f),
            Self::Lifecycle(error) => error.fmt(f),
            Self::Snapshot(error) => error.fmt(f),
            Self::Audit(error) => error.fmt(f),
            Self::Failed {
                failed_phase,
                rollback_error: Some(error),
                ..
            } => {
                write!(f, "entity merge failed during {failed_phase}: {error}")
            }
            Self::Failed { failed_phase, .. } => {
                write!(f, "entity merge failed during {failed_phase}")
            }
        }
    }
}
impl Error for EntityMergeError {}
impl From<EntityStoreError> for EntityMergeError {
    fn from(error: EntityStoreError) -> Self {
        Self::Read(error)
    }
}
impl From<EntityWriteError> for EntityMergeError {
    fn from(error: EntityWriteError) -> Self {
        Self::Write(error)
    }
}
impl From<EntityLifecycleError> for EntityMergeError {
    fn from(error: EntityLifecycleError) -> Self {
        Self::Lifecycle(error)
    }
}
impl From<SnapshotError> for EntityMergeError {
    fn from(error: SnapshotError) -> Self {
        Self::Snapshot(error)
    }
}

pub fn preview_entity_merge<'a>(
    journal: &Path,
    source: impl Into<ChosenEntity<'a>>,
    target: impl Into<ChosenEntity<'a>>,
    options: EntityMergeOptions,
) -> Result<EntityMergePreview, EntityMergeError> {
    let (source, target) = (source.into(), target.into());
    let plan = plan_merge(journal, source, target, options)?;
    let (source_id, target_id) = (source.id, target.id);
    check_facet_links(journal, source_id, target_id)?;
    let (source, target) = ensure_voiceprint_merge_compatible(journal, source_id, target_id)?;
    let voiceprints = select_voiceprint_samples(source.as_ref(), target.as_ref(), |_, _, _| {})?;
    let (notes_on_source, speaker_labels, activity_records) =
        preview_related_counts(journal, source_id, target_id, &plan)?;
    Ok(EntityMergePreview {
        source_id: source_id.to_owned(),
        target_id: target_id.to_owned(),
        target_identity: plan.target_after,
        aliases_added: plan.aliases_added,
        emails_added: plan.emails_added,
        voiceprints_added: voiceprints.added,
        voiceprints_target_total: voiceprints.target_total,
        notes_on_source,
        speaker_labels,
        activity_records,
    })
}

/// Counts the existing records a merge will touch without publishing anything.
fn preview_related_counts(
    journal: &Path,
    source: &str,
    target: &str,
    plan: &MergePlan,
) -> Result<(usize, usize, usize), EntityMergeError> {
    let mut notes = 0;
    let mut labels = 0;
    let mut activities = 0;
    let names = ActivityNames {
        source_id: source,
        source_names: &plan.source_names,
        target_id: target,
        target_name: &plan.target_display_name,
        others: &plan.others,
    };
    for facet in
        list_dir_entries(&contained_path(journal, "facets").map_err(refused)?).map_err(refused)?
    {
        if facet.kind != DirEntryKind::Directory {
            continue;
        }
        let name = facet.name.to_string_lossy();
        let dirs = LinkDirs::for_facet(journal, &name);
        for folder in source_link_folders(journal, &name, source, target)? {
            let path = dirs.observations_path(&folder).map_err(refused)?;
            let text = read_text(&path, String::new()).map_err(refused)?;
            notes += parse_observation_file(&text, ObservationParseSource::Path(&path))
                .map_err(refused)?
                .live_count();
        }
        walk_facet_record_files(&facet.path, |kind, path| {
            let rows: Vec<Value> =
                read_jsonl(path, Vec::new(), MalformedPolicy::Raise).map_err(refused)?;
            for mut row in rows {
                activities += usize::from(kind.rewrite(&mut row, &names, target).0);
            }
            Ok(())
        })?;
    }
    for day in day_dirs(journal).map_err(refused)?.into_values() {
        for segment in iter_segments(journal, PathOrDay::Directory(&day)).map_err(refused)? {
            for (file, list, fields) in [
                (
                    "speaker_labels.json",
                    "labels",
                    &["speaker", "candidate"][..],
                ),
                (
                    "speaker_corrections.json",
                    "corrections",
                    &["original_speaker", "corrected_speaker"][..],
                ),
                ("owner_line_labels.json", "entries", &["speaker"][..]),
            ] {
                let value: Value = read_json(
                    segment.path().join("talents").join(file),
                    Value::Null,
                    MalformedPolicy::Raise,
                )
                .map_err(refused)?;
                labels += value[list]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|row| {
                        fields
                            .iter()
                            .any(|field| row[*field].as_str() == Some(source))
                    })
                    .count();
            }
        }
    }
    Ok((notes, labels, activities))
}

pub fn commit_entity_merge<'a>(
    journal: &Path,
    source: impl Into<ChosenEntity<'a>>,
    target: impl Into<ChosenEntity<'a>>,
    options: EntityMergeOptions,
    fallback_encoder: &EncoderIdentity,
) -> Result<EntityMergeReport, EntityMergeError> {
    commit_entity_merge_with_injector(
        journal,
        source.into(),
        target.into(),
        options,
        fallback_encoder,
        None,
    )
}

pub(crate) fn commit_entity_merge_with_injector<'a>(
    journal: &Path,
    source: impl Into<ChosenEntity<'a>>,
    target: impl Into<ChosenEntity<'a>>,
    options: EntityMergeOptions,
    fallback_encoder: &EncoderIdentity,
    injector: Option<&FailureInjector>,
) -> Result<EntityMergeReport, EntityMergeError> {
    commit_entity_merge_inner(
        journal,
        source.into(),
        target.into(),
        options,
        fallback_encoder,
        None,
        injector,
    )
}

/// Commit through the same recoverable merge, recording who suggested the owner's action.
pub fn commit_entity_merge_attributed<'a>(
    journal: &Path,
    source: impl Into<ChosenEntity<'a>>,
    target: impl Into<ChosenEntity<'a>>,
    options: EntityMergeOptions,
    fallback_encoder: &EncoderIdentity,
    context: &EntityOperationContext,
) -> Result<EntityMergeReport, EntityMergeError> {
    commit_entity_merge_inner(
        journal,
        source.into(),
        target.into(),
        options,
        fallback_encoder,
        Some(context),
        None,
    )
}

fn commit_entity_merge_inner(
    journal: &Path,
    source: ChosenEntity<'_>,
    target: ChosenEntity<'_>,
    options: EntityMergeOptions,
    fallback_encoder: &EncoderIdentity,
    context: Option<&EntityOperationContext>,
    injector: Option<&FailureInjector>,
) -> Result<EntityMergeReport, EntityMergeError> {
    let (source_id, target_id) = (source.id, target.id);
    let canonical_journal =
        solstone_core_journal_io::realpath_non_strict(journal).map_err(SnapshotError::Path)?;
    let journal = canonical_journal.as_path();
    let _trust = hold_entity_trust_lock(journal).map_err(EntityWriteError::TrustLock)?;
    if let Some(recovered) = super::merge_rollback::recover(journal)?
        && recovered["operation"] == "merge"
        && recovered["report"]["source_id"] == source_id
        && recovered["report"]["target_id"] == target_id
    {
        return serde_json::from_value(recovered["report"].clone())
            .map_err(|error| EntityMergeError::Refused(error.to_string()));
    }
    let plan = plan_merge(journal, source, target, options)?;
    // A link that can't join the target's is refused here, before anything
    // changes, rather than rolled back from the facets phase.
    check_facet_links(journal, source_id, target_id)?;
    ensure_voiceprint_merge_compatible(journal, source_id, target_id)?;
    super::faceprints::preflight_merge(journal, source_id, target_id)
        .map_err(EntityMergeError::Refused)?;
    let (source_dir, target_dir) = (&plan.source_dir, &plan.target_dir);
    let merge_id = format!(
        "em_{:x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| EntityMergeError::Refused(error.to_string()))?
            .as_nanos()
    );
    let mut rollback = MergeRollback::begin(journal)?;
    for path in [
        format!("entities/{source_dir}"),
        format!("entities/{target_dir}"),
    ] {
        rollback.capture(journal, &path)?;
    }
    let mut report = EntityMergeReport {
        merge_id: merge_id.clone(),
        source_id: source_id.to_owned(),
        target_id: target_id.to_owned(),
        completed_phases: Vec::new(),
        aliases_added: plan.aliases_added,
        emails_added: plan.emails_added,
        counts: Value::Null,
    };
    let mut touched_facets = Vec::new();
    let mut source_facet_ids = Vec::new();
    let mut removed_source_dirs = Vec::new();
    let mut stats = MergeStats::default();
    for phase in PHASES {
        let result = match phase {
            "faceprints" => super::faceprints::merge(journal, source_id, target_id)
                .map_err(EntityMergeError::Refused),
            "voiceprints" => merge_voiceprints(
                journal,
                source_id,
                target_id,
                fallback_encoder,
                LockOptions::default(),
            )
            .map(|result| {
                stats.voiceprints_added = result.added;
                stats.voiceprints_skipped_duplicate = result.skipped_duplicate;
                stats.voiceprints_target_total = result.target_total;
            })
            .and_then(|()| {
                if plan.principal_transferred {
                    move_owner_voice(journal, source_dir, target_dir)
                } else {
                    Ok(())
                }
            }),
            "facets" => merge_facets(journal, source_id, target_id, Some(&mut rollback), injector)
                .map(|result| {
                    stats.facets_moved = result.moved_count;
                    stats.facets_merged = result.merged_count;
                    stats.facets_observations_appended = result.observations_appended;
                    touched_facets = result.touched_facets;
                    source_facet_ids = result.source_facet_ids;
                    removed_source_dirs = result.removed_source_dirs;
                }),
            "history" => (|| {
                let mut metadata = context
                    .and_then(|context| context.metadata.as_object())
                    .cloned()
                    .unwrap_or_default();
                metadata.insert("merge_id".to_owned(), json!(merge_id));
                metadata.insert("source_id".to_owned(), json!(source_id));
                metadata.insert("target_id".to_owned(), json!(target_id));
                let saved = save_entity_identity(
                    journal,
                    target_id,
                    &plan.target_after,
                    Some(&EntityOperationContext {
                        kind: EntityOperationKind::Merge,
                        caller: context.map_or(Value::Null, |context| context.caller.clone()),
                        actor: context.map_or(Value::Null, |context| context.actor.clone()),
                        metadata: Value::Object(metadata),
                    }),
                )
                .map_err(EntityMergeError::Write)?;
                // The restore guard refuses any restore across this event.
                if saved.event.is_none() {
                    return Err(EntityMergeError::Refused(
                        "merge history event was not written".to_owned(),
                    ));
                }
                Ok(())
            })(),
            "cleanup" => cleanup_merge(
                journal,
                source_dir,
                &removed_source_dirs,
                Some(&mut rollback),
            ),
            "audit" => (|| {
                // The merge is permanent: record the source id as merged, so it
                // is never created again and derived readers can follow it.
                rollback.capture(journal, super::retired::RETIRED_ENTITIES_FILE)?;
                super::retired::record_merged_entity(
                    journal,
                    source_id,
                    &super::retired::MergedEntity {
                        dir: source_dir.clone(),
                        successor: target_id.to_owned(),
                        name: Some(plan.source_display_name.clone()),
                        merge_id: Some(merge_id.clone()),
                        at: Some(solstone_core_time::utc_rfc3339(jiff::Timestamp::now())),
                    },
                )
                .map_err(EntityMergeError::Refused)?;
                merge_saved_answers(
                    journal,
                    source_id,
                    target_id,
                    &plan.target_display_name,
                    &mut rollback,
                )?;
                let path = contained_path(journal, "logs/entity-merges.jsonl")
                    .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
                rollback.capture(journal, "logs/entity-merges.jsonl")?;
                let ts = u64::try_from(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map_err(|error| EntityMergeError::Refused(error.to_string()))?
                        .as_millis(),
                )
                .map_err(|_| {
                    EntityMergeError::Refused("merge audit timestamp exceeds u64".to_owned())
                })?;
                let mut audit = json!({"ts":ts,"merge_id":merge_id,"source_id":source_id,"source_display_name":plan.source_display_name,"target_id":target_id,"target_display_name":plan.target_display_name,"principal_transferred":plan.principal_transferred,"counts":audit_counts(&stats, plan.aliases_added, plan.emails_added, plan.principal_transferred),"caller":Value::Null});
                if plan.source_is_person && !source_facet_ids.is_empty() {
                    audit["source_facet_ids"] = json!(source_facet_ids);
                }
                if let Some(id) = context.and_then(|context| context.metadata.get("suggestion_id"))
                {
                    audit["suggestion_id"] = id.clone();
                }
                append_jsonl(path, &audit).map_err(EntityMergeError::Audit)
            })(),
            "segments" => {
                merge_segment_labels(journal, source_id, target_id, Some(&mut rollback), injector)
                    .map(|result| {
                        stats.segments_labels_rewritten = result.labels_rewritten;
                        stats.segments_corrections_rewritten = result.corrections_rewritten;
                        stats.segments_files_scanned = result.files_scanned;
                    })
            }
            "activities" => merge_activities(
                journal,
                &ActivityNames {
                    source_id,
                    source_names: &plan.source_names,
                    target_id,
                    target_name: &plan.target_display_name,
                    others: &plan.others,
                },
                target_id,
                Some(&mut rollback),
                injector,
            )
            .map(|result| {
                stats.activities_records_rewritten = result.records_rewritten;
                stats.activities_fields_rewritten = result.fields_rewritten;
                stats.activities_files_scanned = result.files_scanned;
                stats.activities_files_rewritten = result.files_rewritten;
            }),
            "observation relation remap" => merge_observation_relations(
                journal,
                source_id,
                target_id,
                Some(&mut rollback),
                injector,
            )
            .map(|result| {
                stats.observation_relations_rewritten = result.rows_rewritten;
            }),
            _ => unreachable!("merge phase list is fixed"),
        };
        let result = result.and_then(|()| {
            rollback
                .checkpoint(journal)
                .map_err(EntityMergeError::Snapshot)
        });
        if let Err(error) = result {
            let rollback_error = rollback
                .restore(journal)
                .err()
                .map(|rollback| rollback.to_string());
            return Err(EntityMergeError::Failed {
                failed_phase: phase.to_owned(),
                report: Box::new(report),
                rollback_error: rollback_error.or_else(|| Some(error.to_string())),
            });
        }
        if !matches!(
            phase,
            "facets" | "segments" | "activities" | "observation relation remap"
        ) && injector.is_some_and(|injector| injector(phase, 0))
        {
            let rollback_error = rollback
                .restore(journal)
                .err()
                .map(|error| error.to_string());
            return Err(EntityMergeError::Failed {
                failed_phase: phase.to_owned(),
                report: Box::new(report),
                rollback_error: rollback_error
                    .or_else(|| Some(format!("injected failure after {phase} artifact 0"))),
            });
        }
        report.completed_phases.push(phase.to_owned());
    }
    report.counts = audit_counts(
        &stats,
        plan.aliases_added,
        plan.emails_added,
        plan.principal_transferred,
    );
    // Index changes are derived work. Once this marker is durable, neither
    // an index lock refusal nor a restart may roll source state back.
    let committed = json!({"operation":"merge", "report":report});
    rollback.commit_source(journal, "merge", &committed["report"])?;
    rollback.queue_for_search(journal);
    // Connections read merged ids through `entities/retired.json` and the
    // merge log, so nothing in the edge index is rewritten here. Discovery
    // clusters were built from the old ids; the cache is removed before the
    // recovery record finishes, so a restart in between removes it too.
    if injector.is_some_and(|injector| injector("discovery cache", 0)) {
        return Err(EntityMergeError::Refused(
            "entity merge committed; cleanup pending: injected failure".to_owned(),
        ));
    }
    remove_discovery_cache(journal);
    rollback.finish(journal).map_err(|error| {
        EntityMergeError::Refused(format!(
            "entity merge committed; recovery cleanup pending: {error}"
        ))
    })?;
    drop(_trust);
    Ok(report)
}

/// Remove discovery clusters derived before an entity merge. Best effort: the
/// cache is rebuilt on its own schedule and a missing file is normal.
#[expect(
    clippy::disallowed_methods,
    reason = "system internal: a derived discovery cache, rebuilt on its own schedule"
)]
pub(super) fn remove_discovery_cache(journal: &Path) {
    let _ = solstone_core_journal_io::remove_file(journal, "awareness/discovery_clusters.json");
}

fn inject_failure(
    injector: Option<&FailureInjector>,
    phase: &str,
    artifact_index: usize,
) -> Result<(), EntityMergeError> {
    if injector.is_some_and(|injector| injector(phase, artifact_index)) {
        return Err(EntityMergeError::Refused(format!(
            "injected failure after {phase} artifact {artifact_index}"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ObservationRelationMergeStats {
    pub rows_rewritten: usize,
}
pub(crate) fn merge_observation_relations(
    journal: &Path,
    source_id: &str,
    target_id: &str,
    mut rollback: Option<&mut MergeRollback>,
    injector: Option<&FailureInjector>,
) -> Result<ObservationRelationMergeStats, EntityMergeError> {
    let facets = contained_path(journal, "facets")
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
    let mut stats = ObservationRelationMergeStats::default();
    let mut artifact_index = 0;
    for facet in
        list_dir_entries(&facets).map_err(|error| EntityMergeError::Refused(error.to_string()))?
    {
        if facet.kind != DirEntryKind::Directory {
            continue;
        }
        let facet_name = facet.name.to_string_lossy();
        let dirs = LinkDirs::for_facet(journal, &facet_name);
        for entity_dir in dirs.all_folders().map_err(refused)? {
            let path = dirs.observations_path(&entity_dir).map_err(refused)?;
            if !path_lexists(&path).map_err(|error| EntityMergeError::Refused(error.to_string()))? {
                continue;
            }
            let text = read_text(&path, String::new())
                .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
            let parsed = parse_observation_file(&text, ObservationParseSource::Path(&path))
                .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
            for (row_index, row) in parsed.full_rows.iter().enumerate() {
                if let Some(relation) = row.relation.as_ref().and_then(Value::as_object)
                    && relation.get("target_entity_id").and_then(Value::as_str) == Some(source_id)
                {
                    capture_rollback_file(&mut rollback, journal, &path)?;
                    apply_observation_change(
                        journal,
                        &facet_name,
                        &entity_dir,
                        ObservationChange::EditInPlace {
                            full_set_index: row_index,
                            rewrite: json!({
                                "target_entity_id": target_id,
                            }),
                        },
                    )
                    .map_err(|error| EntityMergeError::Refused(error.to_string()))?;

                    stats.rows_rewritten += 1;
                    inject_failure(injector, "observation relation remap", artifact_index)?;
                    artifact_index += 1;
                }
            }
        }
    }
    Ok(stats)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct ActivityMergeStats {
    pub files_scanned: usize,
    pub files_rewritten: usize,
    pub records_rewritten: usize,
    pub fields_rewritten: usize,
}

fn participation_role_rank(role: Option<&str>) -> u8 {
    match role {
        Some("organizer" | "attendee") => 5,
        Some("heard") => 4,
        Some("corresponded") => 3,
        Some("visible") => 2,
        Some("mentioned") => 1,
        _ => 0,
    }
}

fn merge_participation_objects(
    surviving: &mut serde_json::Map<String, Value>,
    incoming: &serde_json::Map<String, Value>,
    target_name: &str,
) {
    let surviving_rank = participation_role_rank(surviving.get("role").and_then(Value::as_str));
    let incoming_rank = participation_role_rank(incoming.get("role").and_then(Value::as_str));
    // A camera-only claim must still hold for both names, in either
    // order. A spoken alias, a rename or an unverified row invalidates it.
    // Photo origin applies to the entire activity when the visible role wins.
    if surviving.get("_visual_origin").and_then(Value::as_str) == Some("camera")
        && (incoming.get("_visual_origin") != surviving.get("_visual_origin")
            || incoming.get("name") != surviving.get("name")
            || (!target_name.is_empty()
                && surviving.get("name").and_then(Value::as_str) != Some(target_name)))
    {
        surviving.remove("_visual_origin");
    }
    if incoming_rank > surviving_rank {
        surviving.remove("_visual_origin");
        if incoming.get("_visual_origin").and_then(Value::as_str) == Some("photo") {
            surviving.insert("_visual_origin".into(), json!("photo"));
        }
        if let Some(role) = incoming.get("role").cloned() {
            surviving.insert("role".to_owned(), role);
        }
        if let Some(source) = incoming
            .get("source")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            surviving.insert("source".to_owned(), Value::String(source.to_owned()));
        }
    }
    if !target_name.is_empty() && surviving.get("name").is_some_and(Value::is_string) {
        surviving.insert("name".to_owned(), Value::String(target_name.to_owned()));
    }
    let surviving_context_empty = surviving
        .get("context")
        .and_then(Value::as_str)
        .is_none_or(|s| s.trim().is_empty());
    if surviving_context_empty
        && let Some(context) = incoming
            .get("context")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
    {
        surviving.insert("context".to_owned(), Value::String(context.to_owned()));
    }
    if let Some(in_conf) = incoming
        .get("confidence")
        .and_then(Value::as_f64)
        .filter(|c| c.is_finite())
    {
        let keep_in = surviving
            .get("confidence")
            .and_then(Value::as_f64)
            .filter(|c| c.is_finite())
            .is_none_or(|cur| in_conf > cur);
        if keep_in && let Some(num) = incoming.get("confidence").cloned() {
            surviving.insert("confidence".to_owned(), num);
        }
    }
}

#[test]
fn visual_origins_merging_a_spoken_alias_drops_camera_proof_in_both_orders() {
    let others = Others::default();
    let names = ActivityNames {
        source_id: "alias",
        source_names: &[],
        target_id: "author",
        target_name: "Mira Ellis",
        others: &others,
    };
    let camera =
        json!({"name":"Mira","role":"visible","entity_id":"alias","_visual_origin":"camera"});
    let mention = json!({"name":"Mira Ellis","role":"mentioned","entity_id":"author"});
    for rows in [
        json!([camera, mention]),
        json!([mention, camera]),
        json!([camera]),
    ] {
        let mut activity = json!({"participation":rows});
        assert!(rewrite_activity(&mut activity, &names, "author").0);
        let participants = activity["participation"].as_array().unwrap();
        assert_eq!(participants.len(), 1);
        assert_eq!(participants[0]["role"], "visible");
        assert_eq!(participants[0]["name"], "Mira Ellis");
        assert!(participants[0].get("_visual_origin").is_none());
    }
    let mut both = json!({"participation":[
        {"name":"Mira Ellis","role":"visible","entity_id":"alias","_visual_origin":"camera"},
        {"name":"Mira Ellis","role":"visible","entity_id":"author","_visual_origin":"camera"}
    ]});
    assert!(rewrite_activity(&mut both, &names, "author").0);
    assert_eq!(both["participation"][0]["_visual_origin"], "camera");
}

fn rewrite_activity(row: &mut Value, names: &ActivityNames, target_id: &str) -> (bool, usize) {
    let source_id = names.source_id;
    let mut fields = 0;
    let mut changed = false;
    if let Some(object) = row.as_object_mut() {
        let renamed = names.rename_active(object);
        fields += renamed;
        changed |= renamed > 0;
        if let Some(items) = object
            .get_mut("participation")
            .and_then(Value::as_array_mut)
        {
            let mut part_changed = false;
            for item in items.iter_mut() {
                if let Some(item) = item.as_object_mut()
                    && item.get("entity_id").and_then(Value::as_str) == Some(source_id)
                {
                    item.insert("entity_id".to_owned(), Value::String(target_id.to_owned()));
                    fields += 1;
                    part_changed = true;
                    if !names.target_name.is_empty()
                        && item
                            .get("name")
                            .and_then(Value::as_str)
                            .is_some_and(|current| current != names.target_name)
                    {
                        if item.get("_visual_origin").and_then(Value::as_str) == Some("camera") {
                            item.remove("_visual_origin");
                        }
                        item.insert(
                            "name".to_owned(),
                            Value::String(names.target_name.to_owned()),
                        );
                        fields += 1;
                    }
                }
            }
            if part_changed {
                changed = true;
                let mut deduped: Vec<Value> = Vec::with_capacity(items.len());
                let mut target_slot: Option<usize> = None;
                for item in std::mem::take(items) {
                    let is_target = item
                        .as_object()
                        .and_then(|obj| obj.get("entity_id"))
                        .and_then(Value::as_str)
                        == Some(target_id);
                    if is_target {
                        if let Some(slot) = target_slot {
                            if let (Some(surviving), Some(incoming)) =
                                (deduped[slot].as_object_mut(), item.as_object())
                            {
                                merge_participation_objects(surviving, incoming, names.target_name);
                            }
                            continue;
                        }
                        target_slot = Some(deduped.len());
                    }
                    deduped.push(item);
                }
                *items = deduped;
            }
        }
        if let Some(items) = object.get_mut("relations").and_then(Value::as_array_mut) {
            let mut rel_changed = false;
            for item in items.iter_mut() {
                if let Some(item) = item.as_object_mut() {
                    for (id_key, name_key) in [("from_entity_id", "from"), ("to_entity_id", "to")] {
                        if item.get(id_key).and_then(Value::as_str) == Some(source_id) {
                            item.insert(id_key.to_owned(), Value::String(target_id.to_owned()));
                            fields += 1;
                            rel_changed = true;
                            if !names.target_name.is_empty()
                                && item
                                    .get(name_key)
                                    .and_then(Value::as_str)
                                    .is_some_and(|current| current != names.target_name)
                            {
                                item.insert(
                                    name_key.to_owned(),
                                    Value::String(names.target_name.to_owned()),
                                );
                                fields += 1;
                            }
                        }
                    }
                }
            }
            if rel_changed {
                changed = true;
                items.retain(|item| {
                    let Some(obj) = item.as_object() else {
                        return true;
                    };
                    let from_id = obj.get("from_entity_id").and_then(Value::as_str);
                    let to_id = obj.get("to_entity_id").and_then(Value::as_str);
                    !(from_id == Some(target_id) && to_id == Some(target_id))
                });
            }
        }
    }
    (changed, fields)
}

/// An experience names people in its own list, and in the one each share still
/// shows until the owner has reviewed what the journal wrote since.
fn rewrite_experience(row: &mut Value, source_id: &str, target_id: &str) -> (bool, usize) {
    let mut fields = rewrite_entity_refs(row, source_id, target_id);
    let additions = row
        .get_mut("journal_additions")
        .and_then(Value::as_array_mut);
    for prior in additions
        .into_iter()
        .flatten()
        .filter_map(|addition| addition.get_mut("prior"))
    {
        fields += rewrite_entity_refs(prior, source_id, target_id);
    }
    (fields > 0, fields)
}

/// How many fields changed: one or none.
fn rewrite_entity_refs(holder: &mut Value, source_id: &str, target_id: &str) -> usize {
    let Some(refs) = holder.get_mut("entity_refs").and_then(Value::as_array_mut) else {
        return 0;
    };
    let mut changed = false;
    let mut seen = std::collections::BTreeSet::new();
    let mut next = Vec::with_capacity(refs.len());
    for item in refs.iter() {
        let Some(eid) = item.as_str() else {
            next.push(item.clone());
            continue;
        };
        let mapped = if eid == source_id {
            changed = true;
            target_id
        } else {
            eid
        };
        if seen.insert(mapped.to_owned()) {
            next.push(Value::String(mapped.to_owned()));
        } else {
            changed = true;
        }
    }
    if changed {
        *refs = next;
    }
    usize::from(changed)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FacetRecordKind {
    Activities,
    Experiences,
}

impl FacetRecordKind {
    const ALL: [Self; 2] = [Self::Activities, Self::Experiences];

    fn dir_name(self) -> &'static str {
        match self {
            Self::Activities => "activities",
            Self::Experiences => "experiences",
        }
    }

    fn rewrite(self, row: &mut Value, names: &ActivityNames, target_id: &str) -> (bool, usize) {
        match self {
            Self::Activities => rewrite_activity(row, names, target_id),
            Self::Experiences => rewrite_experience(row, names.source_id, target_id),
        }
    }
}

fn walk_facet_record_files(
    facet_dir: &Path,
    mut visit: impl FnMut(FacetRecordKind, &Path) -> Result<(), EntityMergeError>,
) -> Result<(), EntityMergeError> {
    for kind in FacetRecordKind::ALL {
        for file in list_dir_entries(&facet_dir.join(kind.dir_name())).map_err(refused)? {
            if file.kind != DirEntryKind::File
                || file.path.extension().and_then(|s| s.to_str()) != Some("jsonl")
            {
                continue;
            }
            visit(kind, &file.path)?;
        }
    }
    Ok(())
}

pub(crate) fn merge_activities(
    journal: &Path,
    names: &ActivityNames,
    target_id: &str,
    mut rollback: Option<&mut MergeRollback>,
    injector: Option<&FailureInjector>,
) -> Result<ActivityMergeStats, EntityMergeError> {
    let facets = contained_path(journal, "facets").map_err(refused)?;
    let mut stats = ActivityMergeStats::default();
    let mut artifact_index = 0;
    for facet in list_dir_entries(&facets).map_err(refused)? {
        if facet.kind != DirEntryKind::Directory {
            continue;
        }
        walk_facet_record_files(&facet.path, |kind, path| {
            stats.files_scanned += 1;
            let mut preview_rows: Vec<Value> =
                read_jsonl(path, Vec::new(), MalformedPolicy::Raise).map_err(refused)?;
            if !preview_rows
                .iter_mut()
                .any(|row| kind.rewrite(row, names, target_id).0)
            {
                return Ok(());
            }
            let (newly_locked, _direct_lock) = match rollback.as_deref_mut() {
                Some(rollback) => (rollback.lock_file(path)?, None),
                None => (
                    false,
                    hold_or_reuse_lock(path, LockOptions::default()).map_err(refused)?,
                ),
            };
            #[cfg(test)]
            test_hooks::before_locked_reread(path);
            let mut rows: Vec<Value> =
                read_jsonl(path, Vec::new(), MalformedPolicy::Raise).map_err(refused)?;
            let mut file_changed = false;
            let mut file_records = 0;
            let mut file_fields = 0;
            for row in &mut rows {
                let (changed, fields) = kind.rewrite(row, names, target_id);
                file_fields += fields;
                if changed {
                    file_records += 1;
                    file_changed = true;
                }
            }
            if !file_changed {
                if newly_locked && let Some(rollback) = rollback.as_deref_mut() {
                    rollback.unlock_file(path);
                }
                return Ok(());
            }
            capture_rollback_file(&mut rollback, journal, path)?;
            #[cfg(test)]
            test_hooks::before_write(path)?;
            write_jsonl(path, rows, AtomicWriteOptions::default()).map_err(refused)?;
            stats.records_rewritten += file_records;
            stats.fields_rewritten += file_fields;
            if kind == FacetRecordKind::Activities {
                inject_failure(injector, "activities", artifact_index)?;
                artifact_index += 1;
            }
            stats.files_rewritten += 1;
            Ok(())
        })?;
    }
    Ok(stats)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct SegmentMergeStats {
    pub files_scanned: usize,
    pub labels_rewritten: usize,
    pub corrections_rewritten: usize,
}

/// Whether a speaker file names `id` as a whole JSON string. Ids are slugs
/// (`[a-z0-9_]`), so they appear unescaped; a bare byte search would also
/// match every longer id that contains this one (`sam` in `samantha_ortiz`)
/// and lock thousands of files the merge never changes.
fn mentions_id(raw: &[u8], id: &str) -> bool {
    let quoted = format!("\"{id}\"");
    raw.windows(quoted.len())
        .any(|bytes| bytes == quoted.as_bytes())
}

pub(crate) fn merge_segment_labels(
    journal: &Path,
    source_id: &str,
    target_id: &str,
    mut rollback: Option<&mut MergeRollback>,
    injector: Option<&FailureInjector>,
) -> Result<SegmentMergeStats, EntityMergeError> {
    let mut stats = SegmentMergeStats::default();
    let mut artifact_index = 0;
    for day in day_dirs(journal)
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?
        .into_values()
    {
        for segment in iter_segments(journal, PathOrDay::Directory(&day))
            .map_err(|error| EntityMergeError::Refused(error.to_string()))?
        {
            let talents = segment.path().join("talents");
            // Each file is examined on its own: one that doesn't name the
            // merged id says nothing about the others.
            let mut rewrite = |name: &str, apply: &dyn Fn(&mut Value) -> Result<bool, String>| {
                merge_segment_file(
                    journal,
                    &talents.join(name),
                    source_id,
                    &mut rollback,
                    injector,
                    &mut artifact_index,
                    &mut stats.files_scanned,
                    apply,
                )
            };
            if rewrite("speaker_labels.json", &|value| {
                Ok(rewrite_ids(
                    value,
                    "labels",
                    &["speaker", "candidate"],
                    source_id,
                    target_id,
                ))
            })? {
                stats.labels_rewritten += 1;
            }
            if rewrite("speaker_corrections.json", &|value| {
                Ok(rewrite_ids(
                    value,
                    "corrections",
                    &["original_speaker", "corrected_speaker"],
                    source_id,
                    target_id,
                ))
            })? {
                stats.corrections_rewritten += 1;
            }
            // The owner's own line answers. They are never healed, so one
            // that names the merged id but isn't a valid record refuses the
            // merge rather than leaving that id behind.
            rewrite("owner_line_labels.json", &|value| {
                let valid = value
                    .get("entries")
                    .and_then(Value::as_array)
                    .is_some_and(|entries| entries.iter().all(Value::is_object));
                if !valid {
                    return Err("owner line labels are not a valid record".to_owned());
                }
                Ok(rewrite_ids(
                    value,
                    "entries",
                    &["speaker"],
                    source_id,
                    target_id,
                ))
            })?;
        }
    }
    Ok(stats)
}

/// Replace `source_id` with `target_id` in `fields` of every object in the
/// `list` array. Returns whether anything changed.
fn rewrite_ids(
    value: &mut Value,
    list: &str,
    fields: &[&str],
    source_id: &str,
    target_id: &str,
) -> bool {
    let mut changed = false;
    for item in value
        .get_mut(list)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        let Some(object) = item.as_object_mut() else {
            continue;
        };
        for field in fields {
            if object.get(*field).and_then(Value::as_str) == Some(source_id) {
                object.insert((*field).to_owned(), Value::String(target_id.to_owned()));
                changed = true;
            }
        }
    }
    changed
}

/// Rewrite one segment speaker file that names `source_id`, capturing its
/// before-image first. Returns whether it was rewritten. A file that names
/// the id but can't be read refuses the merge.
#[allow(clippy::too_many_arguments)]
fn merge_segment_file(
    journal: &Path,
    path: &Path,
    source_id: &str,
    rollback: &mut Option<&mut MergeRollback>,
    injector: Option<&FailureInjector>,
    artifact_index: &mut usize,
    files_scanned: &mut usize,
    apply: &dyn Fn(&mut Value) -> Result<bool, String>,
) -> Result<bool, EntityMergeError> {
    if !path_lexists(path).map_err(|error| EntityMergeError::Refused(error.to_string()))? {
        return Ok(false);
    }
    *files_scanned += 1;
    let raw = read_bytes(path, Vec::new())
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
    if !mentions_id(&raw, source_id) {
        return Ok(false);
    }
    let newly_locked = match rollback.as_deref_mut() {
        Some(rollback) => rollback.lock_file(path)?,
        None => false,
    };
    let mut value: Value = read_json(path, Value::Null, MalformedPolicy::Raise)
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
    let changed = apply(&mut value)
        .map_err(|detail| EntityMergeError::Refused(format!("{}: {detail}", path.display())))?;
    if !changed {
        if newly_locked && let Some(rollback) = rollback.as_deref_mut() {
            rollback.unlock_file(path);
        }
        return Ok(false);
    }
    capture_rollback_file(rollback, journal, path)?;
    write_json(
        path,
        &value,
        JsonWriteOptions {
            indent: Some(2),
            sort_keys: false,
            mode: None,
        },
    )
    .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
    inject_failure(injector, "segments", *artifact_index)?;
    *artifact_index += 1;
    Ok(true)
}

fn capture_rollback_file(
    rollback: &mut Option<&mut MergeRollback>,
    journal: &Path,
    path: &Path,
) -> Result<(), EntityMergeError> {
    let Some(rollback) = rollback.as_deref_mut() else {
        return Ok(());
    };
    let relative = super::merge_rollback::journal_relative(
        path.strip_prefix(journal)
            .map_err(|error| EntityMergeError::Refused(error.to_string()))?,
    )?;
    rollback.capture(journal, &relative)?;
    Ok(())
}

/// Every link folder in `facet` that links `entity_id` by its effective id,
/// the folder named by the id first. Links are matched by that id alone, so a
/// folder whose link names the target is never the source's to fold away.
fn source_link_folders(
    journal: &Path,
    facet: &str,
    entity_id: &str,
    target_id: &str,
) -> Result<Vec<String>, EntityMergeError> {
    let dirs = LinkDirs::for_facet(journal, facet);
    let mut folders: Vec<String> = dirs
        .folders_for(entity_id)
        .map_err(refused)?
        .into_iter()
        .filter(|link| link.entity_id != target_id)
        .map(|link| link.dir)
        .collect();
    // Notes under the source's id that no link claimed go with it too.
    if !folders.is_empty() && dirs.state(entity_id).map_err(refused)? == FolderState::Orphan {
        folders.push(entity_id.to_owned());
    }
    Ok(folders)
}

#[cfg(test)]
pub(crate) fn source_link_folders_for_test(
    journal: &Path,
    facet: &str,
    source_id: &str,
    target_id: &str,
) -> Vec<String> {
    source_link_folders(journal, facet, source_id, target_id).unwrap()
}

/// Whether every link the source has can join the target's, checked without
/// writing anything.
fn check_facet_links(
    journal: &Path,
    source_id: &str,
    target_id: &str,
) -> Result<(), EntityMergeError> {
    let facets = contained_path(journal, "facets").map_err(refused)?;
    if !path_lexists(&facets).map_err(refused)? {
        return Ok(());
    }
    for entry in list_dir_entries(&facets).map_err(refused)? {
        if entry.kind != DirEntryKind::Directory {
            continue;
        }
        let facet = entry.name.to_string_lossy().into_owned();
        let dirs = LinkDirs::for_facet(journal, &facet);
        let source_folders = source_link_folders(journal, &facet, source_id, target_id)?;
        if source_folders.is_empty() {
            continue;
        }
        let incoming: Vec<(&LinkDirs, &str)> = source_folders
            .iter()
            .map(|dir| (&dirs, dir.as_str()))
            .collect();
        dirs.check_take_in_all(target_id, &incoming)
            .map_err(refused)?;
    }
    Ok(())
}

fn refused(error: impl fmt::Display) -> EntityMergeError {
    EntityMergeError::Refused(error.to_string())
}

/// Fold every link the source has in each facet into the target's link, in
/// the folder named by the target's id. The source folders are removed at
/// cleanup; every folder is captured before its first write.
pub(crate) fn merge_facets(
    journal: &Path,
    source_id: &str,
    target_id: &str,
    mut rollback: Option<&mut MergeRollback>,
    injector: Option<&FailureInjector>,
) -> Result<FacetMergeStats, EntityMergeError> {
    let facets = contained_path(journal, "facets").map_err(refused)?;
    let mut stats = FacetMergeStats::default();
    let mut artifact_index = 0;
    for entry in list_dir_entries(&facets).map_err(refused)? {
        if entry.kind != DirEntryKind::Directory {
            continue;
        }
        let facet = entry.name.to_string_lossy().into_owned();
        let dirs = LinkDirs::for_facet(journal, &facet);
        let source_folders = source_link_folders(journal, &facet, source_id, target_id)?;
        if source_folders.is_empty() {
            continue;
        }
        let (links, unreadable) = dirs.scan().map_err(refused)?;
        if links
            .iter()
            .any(|link| link.id_written && link.entity_id == source_id && !link.detached())
        {
            // A later scoped read may follow a retired source only when we
            // can prove that this exact facet held a live source link.
            if let Some(id) =
                solstone_core_journal_io::durability::observe_facet_declaration_id(journal, &facet)
            {
                stats.source_facet_ids.push(id);
            }
        }
        stats.unreadable_links += unreadable.len();
        let target_was_linked = dirs.find(target_id).map_err(refused)?.is_some();
        let mut captured = HashSet::new();
        let mut capture = |relative: &str| -> Result<(), LinkFolderError> {
            if let Some(rollback) = rollback.as_deref_mut()
                && captured.insert(relative.to_owned())
            {
                rollback
                    .capture(journal, relative)
                    .map_err(|error| LinkFolderError::Hook(error.to_string()))?;
            }
            Ok(())
        };
        for source_dir in &source_folders {
            capture(&dirs.folder_rel(source_dir)).map_err(refused)?;
        }
        // Every folder the source has here joins the target's in one step.
        let incoming: Vec<(&LinkDirs, &str)> = source_folders
            .iter()
            .map(|dir| (&dirs, dir.as_str()))
            .collect();
        let (target_dir, rows) = dirs
            .take_in_all(target_id, &incoming, LinkFieldPolicy::Merge, &mut capture)
            .map_err(refused)?;
        inject_failure(injector, "facets", artifact_index)?;
        artifact_index += 1;
        stats.observations_appended += rows.added;
        for source_dir in &source_folders {
            // A source folder already named by the target's id was relinked in
            // place and is the result; cleanup never removes it.
            if *source_dir != target_dir {
                stats.removed_source_dirs.push(dirs.folder_rel(source_dir));
            }
        }
        if target_was_linked {
            stats.merged_count += 1;
        } else {
            stats.moved_count += 1;
        }
        stats.touched_facets.push(facet.clone());
    }
    Ok(stats)
}
/// Answers and open questions about the source are about the survivor now.
/// Questions that can't be read are left alone: an answer follows the merge
/// when it's used, and a merge can't mend the file.
fn merge_saved_answers(
    journal: &Path,
    source_id: &str,
    target_id: &str,
    target_name: &str,
    rollback: &mut MergeRollback,
) -> Result<(), EntityMergeError> {
    let path = super::paths::ambiguities_path(journal)?;
    if !path_lexists(&path).map_err(refused)? {
        return Ok(());
    }
    rollback.lock_file(&path)?;
    let mut rows = match super::ambiguity::read_ambiguities(journal, MalformedPolicy::Raise) {
        Ok(rows) => rows,
        Err(error) => {
            log::warn!("entity merge: saved answers left as they are: {error}");
            return Ok(());
        }
    };
    let mut changed = false;
    for row in &mut rows {
        changed |= super::ambiguity::follow_merge(row, source_id, target_id, target_name);
    }
    if !changed {
        return Ok(());
    }
    rollback.capture(journal, "entities/ambiguities.jsonl")?;
    super::write::write_ambiguity_rows(&path, &rows).map_err(Into::into)
}

fn cleanup_merge(
    journal: &Path,
    source_dir: &str,
    removed_source_dirs: &[String],
    mut rollback: Option<&mut MergeRollback>,
) -> Result<(), EntityMergeError> {
    for path in removed_source_dirs {
        if let Some(rollback) = rollback.as_deref_mut() {
            rollback.capture(journal, path)?;
        }
        restore_snapshot(journal, &JournalSnapshot::Missing { path: path.clone() })?;
    }
    restore_snapshot(
        journal,
        &JournalSnapshot::Missing {
            path: format!("entities/{source_dir}"),
        },
    )
    .map_err(Into::into)
}

pub(crate) fn merge_voiceprints(
    journal: &Path,
    source_id: &str,
    target_id: &str,
    fallback_encoder: &EncoderIdentity,
    lock_options: LockOptions,
) -> Result<VoiceprintMergeStats, EntityMergeError> {
    let (_source_dir, source_path) = resolve_voiceprint_path(journal, source_id, false)?;
    let (_target_dir, target_path) = resolve_voiceprint_path(journal, target_id, false)?;
    let _lock = hold_lock(&target_path, lock_options)
        .map_err(|error| EntityWriteError::TrustLock(error.into()))?;
    let source = load_voiceprints(&source_path)?;
    let target = load_voiceprints(&target_path)?;
    ensure_loaded_archives_merge_compatible(source_id, target_id, &source, &target)?;
    let mut accepted_embeddings = Vec::new();
    let mut accepted_metadata = Vec::new();
    let stats = select_voiceprint_samples(
        source.as_ref(),
        target.as_ref(),
        |embedding, norm, metadata| {
            accepted_embeddings.extend(embedding.iter().map(|value| value / norm));
            accepted_metadata.push(metadata.to_owned());
        },
    )?;
    if stats.added > 0 {
        let source = source.as_ref().expect("additions require a source archive");
        let (mut embeddings, mut metadata, envelope) = match target {
            Some(target) => (target.embeddings, target.metadata, target.envelope),
            None => (Vec::new(), Vec::new(), VoiceprintEnvelope::default()),
        };
        let selected_encoder = envelope
            .encoder
            .as_ref()
            .or(source.envelope.encoder.as_ref())
            .unwrap_or(fallback_encoder);
        embeddings.extend(accepted_embeddings);
        metadata.extend(accepted_metadata);
        let bytes = write_voiceprints_npz(&embeddings, &metadata, &envelope, selected_encoder)
            .map_err(refused)?;
        atomic_replace(&target_path, &bytes, AtomicWriteOptions::default()).map_err(refused)?;
    }
    Ok(stats)
}

/// Apply one sample-selection rule for both merge preview and locked commit:
/// seed target keys first, reserve each new source key before rejecting
/// zero-energy rows, keep whole-row fallback for unaddressed metadata, and
/// invoke `on_accept` only for rows that will be appended.
fn select_voiceprint_samples(
    source: Option<&VoiceprintArchive>,
    target: Option<&VoiceprintArchive>,
    mut on_accept: impl FnMut(&[f32], f32, &str),
) -> Result<VoiceprintMergeStats, EntityMergeError> {
    let target_rows = target.map_or(0, |archive| archive.rows);
    let Some(source) = source else {
        return Ok(VoiceprintMergeStats {
            target_total: target_rows,
            ..VoiceprintMergeStats::default()
        });
    };
    let mut existing = target
        .map(|archive| {
            archive
                .metadata
                .iter()
                .map(|metadata| sample_identity(metadata))
                .collect::<Result<HashSet<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let mut stats = VoiceprintMergeStats::default();
    for (embedding, metadata) in source
        .embeddings
        .chunks_exact(EMBEDDING_WIDTH)
        .zip(&source.metadata)
    {
        if !existing.insert(sample_identity(metadata)?) {
            stats.skipped_duplicate += 1;
            continue;
        }
        let norm = embedding
            .iter()
            .map(|value| value * value)
            .sum::<f32>()
            .sqrt();
        if norm > 0.0 {
            on_accept(embedding, norm, metadata);
            stats.added += 1;
        }
    }
    stats.target_total = target_rows + stats.added;
    Ok(stats)
}

fn ensure_voiceprint_merge_compatible(
    journal: &Path,
    source_id: &str,
    target_id: &str,
) -> Result<(Option<VoiceprintArchive>, Option<VoiceprintArchive>), EntityMergeError> {
    let (_source_dir, source_path) = resolve_voiceprint_path(journal, source_id, false)?;
    let (_target_dir, target_path) = resolve_voiceprint_path(journal, target_id, false)?;
    let source = load_voiceprints(&source_path)?;
    let target = load_voiceprints(&target_path)?;
    ensure_loaded_archives_merge_compatible(source_id, target_id, &source, &target)?;
    Ok((source, target))
}

fn ensure_loaded_archives_merge_compatible(
    source_id: &str,
    target_id: &str,
    source: &Option<VoiceprintArchive>,
    target: &Option<VoiceprintArchive>,
) -> Result<(), EntityMergeError> {
    if let Some(archive) = source {
        archive.ensure_editable().map_err(refused)?;
    }
    if let Some(archive) = target {
        archive.ensure_editable().map_err(refused)?;
    }
    if let (Some(source_encoder), Some(target_encoder)) = (
        source
            .as_ref()
            .and_then(|archive| archive.envelope.encoder.as_ref()),
        target
            .as_ref()
            .and_then(|archive| archive.envelope.encoder.as_ref()),
    ) && source_encoder != target_encoder
    {
        return Err(EntityMergeError::VoiceprintEncoderMismatch {
            source_entity_id: source_id.to_owned(),
            target_entity_id: target_id.to_owned(),
            source_encoder_id: source_encoder.id.clone(),
            target_encoder_id: target_encoder.id.clone(),
        });
    }
    Ok(())
}

fn load_voiceprints(path: &Path) -> Result<Option<VoiceprintArchive>, EntityMergeError> {
    if !path_lexists(path).map_err(refused)? {
        return Ok(None);
    }
    let bytes = read_bytes(path, Vec::new()).map_err(refused)?;
    read_voiceprints_npz(&bytes).map(Some).map_err(refused)
}

/// What makes two saved samples the same one: their address or, for a row the store
/// can't read an address from, the whole row. An odd old row never stops a merge,
/// and only an identical row duplicates it.
fn sample_identity(metadata: &str) -> Result<Result<VoiceprintKey, Value>, EntityMergeError> {
    let row: Value = serde_json::from_str(metadata).map_err(|error| {
        EntityMergeError::Refused(format!("invalid voiceprint metadata: {error}"))
    })?;
    Ok(voiceprint_key_from_metadata(&row).map_err(|_| row))
}

struct MergePlan {
    /// The two entities' folders, as found when the merge was planned.
    source_dir: String,
    target_dir: String,
    target_after: Value,
    aliases_added: usize,
    emails_added: usize,
    source_display_name: String,
    source_is_person: bool,
    /// The source's name, as activity records wrote it.
    source_names: Vec<String>,
    /// Who else those records can mean by it.
    others: Others,
    target_display_name: String,
    principal_transferred: bool,
}

fn plan_merge(
    journal: &Path,
    source: ChosenEntity<'_>,
    target: ChosenEntity<'_>,
    options: EntityMergeOptions,
) -> Result<MergePlan, EntityMergeError> {
    if source == target {
        return Err(EntityMergeError::Rejected(EntityMergeRefusal::SameEntity));
    }
    let (source_id, target_id) = (source.id, target.id);
    let resolved = read_identity_map(journal)?.resolved;
    let dir_of = |entity: ChosenEntity<'_>, missing: EntityMergeRefusal| {
        entity
            .dir_in(journal, &resolved)
            .map_err(|error| match error {
                EntityLifecycleError::EntityNotFound { .. } => EntityMergeError::Rejected(missing),
                EntityLifecycleError::EntityChanged { .. } => {
                    EntityMergeError::Rejected(EntityMergeRefusal::Changed)
                }
                error => error.into(),
            })
    };
    let source_dir = dir_of(
        source,
        EntityMergeRefusal::SourceMissing(source_id.to_owned()),
    )?;
    let target_dir = dir_of(
        target,
        EntityMergeRefusal::TargetMissing(target_id.to_owned()),
    )?;
    // One side can say its folder and the other not.
    if source_dir == target_dir {
        return Err(EntityMergeError::Rejected(EntityMergeRefusal::SameEntity));
    }
    let source = read_entity_identity(journal, &source_dir)?
        .ok_or_else(|| {
            EntityMergeError::Rejected(EntityMergeRefusal::SourceMissing(source_id.to_owned()))
        })?
        .value()
        .clone();
    let target = read_entity_identity(journal, &target_dir)?
        .ok_or_else(|| {
            EntityMergeError::Rejected(EntityMergeRefusal::TargetMissing(target_id.to_owned()))
        })?
        .value()
        .clone();
    if source.get("blocked").and_then(Value::as_bool) == Some(true) {
        return Err(EntityMergeError::Rejected(EntityMergeRefusal::SourceHidden));
    }
    if target.get("blocked").and_then(Value::as_bool) == Some(true) {
        return Err(EntityMergeError::Rejected(EntityMergeRefusal::TargetHidden));
    }
    if super::lifecycle::identity_is_principal(&source)
        && super::lifecycle::identity_is_principal(&target)
    {
        return Err(EntityMergeError::Rejected(
            EntityMergeRefusal::BothPrincipal,
        ));
    }
    // A person's voice evidence and speaker names only ever sit on a person, so
    // a person never merges into anything else, nor a place into a person.
    let principal_transferred = super::lifecycle::identity_is_principal(&source);
    let (from, into) = (source["type"].as_str(), target["type"].as_str());
    let from_person = crate::entity_type_is_person(from);
    let into_person = crate::entity_type_is_person(into);
    // The principal flag sits only on one saved as exactly that.
    let owner_loses_flag = principal_transferred && into != Some("Person");
    if owner_loses_flag
        || (from_person && !into_person)
        || (into_person && crate::entity_type_is_place(from))
    {
        let untyped = |kind: Option<&str>| kind.is_none_or(|kind| kind.trim().is_empty());
        return Err(EntityMergeError::Rejected(
            if untyped(from) || untyped(into) {
                EntityMergeRefusal::NoType
            } else if principal_transferred {
                EntityMergeRefusal::PrincipalIntoNonPerson
            } else if from_person {
                EntityMergeRefusal::PersonIntoNonPerson
            } else {
                EntityMergeRefusal::PlaceIntoPerson
            },
        ));
    }
    let (known, unread) = other_entities(
        journal,
        source_id,
        source
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        [&source_dir, &target_dir],
    )?;
    let mut after = target.clone();
    let object = after.as_object_mut().ok_or_else(|| {
        EntityMergeError::Rejected(EntityMergeRefusal::TargetMissing(target_id.to_owned()))
    })?;
    let aliases_before = values(&target, "aka");
    let mut alias_values = aliases_before.clone();
    let mut source_aliases = values(&source, "aka");
    alias_values.extend(source_aliases.iter().cloned());
    // Not its akas: another entity can go by the same word, and a record
    // naming that one must not become the survivor.
    let source_names: Vec<String> = source
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .into_iter()
        .collect();
    let others = Others::read(journal, source_id, &source_names, target_id, &known, unread)
        .map_err(EntityMergeError::Refused)?;
    if options.keep_source_as_aka
        && let Some(name) = source.get("name").and_then(Value::as_str)
    {
        let name = name.to_owned();
        alias_values.push(name.clone());
        source_aliases.push(name);
    }
    let aliases = dedupe_akas(&alias_values);
    object.insert(
        "aka".to_owned(),
        Value::Array(aliases.iter().cloned().map(Value::String).collect()),
    );
    let emails_before = values(&target, "emails");
    let source_emails = values(&source, "emails");
    let emails = dedupe_emails(&emails_before, &source_emails);
    object.insert(
        "emails".to_owned(),
        Value::Array(emails.iter().cloned().map(Value::String).collect()),
    );
    for (field, value) in source.as_object().expect("identity object") {
        if ![
            "id",
            "name",
            "aka",
            "emails",
            "created_at",
            "updated_at",
            "merged_into",
            "blocked",
            "is_principal",
            "label",
        ]
        .contains(&field.as_str())
            && !is_blank(Some(value))
            && is_blank(object.get(field))
        {
            object.insert(field.clone(), value.clone());
        }
    }
    // No voice reader takes a person saved any other way.
    if from_person && into_person {
        object.insert("type".to_owned(), Value::String("Person".to_owned()));
    }
    super::label::apply_merged_label(object, &target, &source);
    if principal_transferred {
        object.insert("is_principal".to_owned(), Value::Bool(true));
        // The owner's own entity has no label, and has no field to clear one in.
        object.remove("label");
    }
    // The survivor has been known since the earlier of the two.
    if let Some(created) = earlier_created(object.get("created_at"), source.get("created_at")) {
        object.insert("created_at".to_owned(), created);
    }
    let source_display_name = source
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(source_id)
        .to_owned();
    let target_display_name = after
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(target_id)
        .to_owned();
    Ok(MergePlan {
        source_dir,
        target_dir,
        target_after: after,
        aliases_added: aliases.len().saturating_sub(aliases_before.len()),
        emails_added: emails.len().saturating_sub(emails_before.len()),
        source_display_name,
        source_is_person: from_person,
        source_names,
        others,
        target_display_name,
        principal_transferred,
    })
}

pub(crate) fn dedupe_akas(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut output = Vec::new();
    for value in values {
        if seen.insert(value.to_lowercase()) {
            output.push(value.clone());
        }
    }
    output.sort_by_key(|value| value.to_lowercase());
    output
}
pub(crate) fn dedupe_emails(target_values: &[String], source_values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    target_values
        .iter()
        .chain(source_values)
        .filter(|value| seen.insert(value.to_lowercase()))
        .cloned()
        .collect()
}

fn values(value: &Value, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn is_blank(value: Option<&Value>) -> bool {
    value.is_none_or(|value| {
        value.is_null()
            || value.as_str().is_some_and(str::is_empty)
            || value.as_array().is_some_and(Vec::is_empty)
    })
}

/// The owner's voice, kept in the principal's folder (`owner_centroid.npz`,
/// written by speaker resolution).
const OWNER_VOICE: &str = "owner_centroid.npz";

/// When the principal is the one merged away, its owner voice goes with it to
/// the survivor, rather than with the folder. The survivor's own wins. Both
/// folders are captured for rollback before any phase runs.
fn move_owner_voice(
    journal: &Path,
    source_dir: &str,
    target_dir: &str,
) -> Result<(), EntityMergeError> {
    if source_dir == target_dir {
        return Ok(());
    }
    let refused = |error: &dyn std::fmt::Display| EntityMergeError::Refused(error.to_string());
    let from = contained_path(journal, &format!("entities/{source_dir}/{OWNER_VOICE}"))
        .map_err(|error| refused(&error))?;
    let to = contained_path(journal, &format!("entities/{target_dir}/{OWNER_VOICE}"))
        .map_err(|error| refused(&error))?;
    if !solstone_core_journal_io::path_lexists(&from).map_err(|error| refused(&error))?
        || solstone_core_journal_io::path_lexists(&to).map_err(|error| refused(&error))?
    {
        return Ok(());
    }
    solstone_core_journal_io::rename_within(
        journal,
        &format!("entities/{source_dir}/{OWNER_VOICE}"),
        &format!("entities/{target_dir}/{OWNER_VOICE}"),
    )
    .map_err(|error| refused(&error))?;
    solstone_core_journal_io::sync_dir(journal, &format!("entities/{target_dir}"))
        .map_err(|error| refused(&error))?;
    Ok(())
}

/// The earlier of two `created_at` values, when both are the same kind.
fn earlier_created(target: Option<&Value>, source: Option<&Value>) -> Option<Value> {
    match (target, source) {
        (Some(Value::Number(t)), Some(Value::Number(s))) => match (t.as_i64(), s.as_i64()) {
            (Some(t), Some(s)) if s < t => Some(Value::from(s)),
            _ => None,
        },
        (Some(Value::String(t)), Some(Value::String(s))) => {
            match (
                solstone_core_time::parse_rfc3339(t).map(|value| value.timestamp()),
                solstone_core_time::parse_rfc3339(s).map(|value| value.timestamp()),
            ) {
                (Ok(tt), Ok(ss)) if ss < tt => Some(Value::String(s.clone())),
                _ => None,
            }
        }
        (None | Some(Value::Null), Some(source)) if !source.is_null() => Some(source.clone()),
        _ => None,
    }
}

/// Every entity but the two being merged, and whether a folder holds one that
/// can't be read. Refuses a source that another's `aka` lists.
fn other_entities(
    journal: &Path,
    source_id: &str,
    source_name: &str,
    own_dirs: [&String; 2],
) -> Result<(Vec<Known>, bool), EntityMergeError> {
    let directory = contained_path(journal, "entities")
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?;
    #[cfg(any(test, feature = "test-hooks"))]
    super::test_counters::test_instrumentation::increment_entities_dir_listing();
    let mut ids = Vec::new();
    let mut known = Vec::new();
    let mut unread = false;
    for entry in list_dir_entries(&directory)
        .map_err(|error| EntityMergeError::Refused(error.to_string()))?
    {
        if entry.kind != DirEntryKind::Directory {
            continue;
        }
        let id = entry.name.to_string_lossy();
        if own_dirs.iter().any(|dir| **dir == id) {
            continue;
        }
        let identity = match observe_entity_identity(journal, &id)? {
            IdentityObservation::Present(identity) => identity,
            IdentityObservation::Absent => continue,
            IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_) => {
                unread = true;
                continue;
            }
        };
        let aka = values(identity.value(), "aka");
        if aka.iter().any(|aka| aka == source_id || aka == source_name) {
            ids.push(id.into_owned());
        }
        known.push(Known {
            id: identity.entity_id().to_owned(),
            name: identity
                .value()
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            aka,
        });
    }
    if ids.is_empty() {
        Ok((known, unread))
    } else {
        Err(EntityMergeError::Refused(format!(
            "Cannot merge '{source_id}': referenced in aka lists of entity ids: {}",
            ids.join(", ")
        )))
    }
}

#[cfg(test)]
pub(crate) mod test_hooks {
    use std::cell::RefCell;
    use std::path::Path;

    use super::EntityMergeError;

    type LockedRereadHook = Box<dyn FnMut(&Path)>;
    type WriteFailureHook = Box<dyn FnMut(&Path) -> bool>;

    thread_local! {
        static LOCKED_REREAD_HOOK: RefCell<Option<LockedRereadHook>> = RefCell::new(None);
        static WRITE_FAILURE_HOOK: RefCell<Option<WriteFailureHook>> = RefCell::new(None);
    }

    pub(super) fn before_locked_reread(path: &Path) {
        let hook = LOCKED_REREAD_HOOK.with(|slot| slot.borrow_mut().take());
        if let Some(mut hook) = hook {
            hook(path);
            LOCKED_REREAD_HOOK.with(|slot| *slot.borrow_mut() = Some(hook));
        }
    }

    pub(super) fn before_write(path: &Path) -> Result<(), EntityMergeError> {
        let hook = WRITE_FAILURE_HOOK.with(|slot| slot.borrow_mut().take());
        let Some(mut hook) = hook else {
            return Ok(());
        };
        let fail = hook(path);
        WRITE_FAILURE_HOOK.with(|slot| *slot.borrow_mut() = Some(hook));
        if fail {
            return Err(EntityMergeError::Refused(format!(
                "forced facet record write failure: {}",
                path.display()
            )));
        }
        Ok(())
    }

    pub(crate) fn with_locked_reread_hook<T>(
        hook: impl FnMut(&Path) + 'static,
        run: impl FnOnce() -> T,
    ) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                LOCKED_REREAD_HOOK.with(|slot| *slot.borrow_mut() = None);
            }
        }
        LOCKED_REREAD_HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
        let _reset = Reset;
        run()
    }

    pub(crate) fn with_write_failure_hook<T>(
        hook: impl FnMut(&Path) -> bool + 'static,
        run: impl FnOnce() -> T,
    ) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                WRITE_FAILURE_HOOK.with(|slot| *slot.borrow_mut() = None);
            }
        }
        WRITE_FAILURE_HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
        let _reset = Reset;
        run()
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use super::*;
    use solstone_core_journal_io::{current_thread_holds_lock, lock_is_held};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn seed_kind_file(journal: &Path, kind: &str, matching: bool) -> PathBuf {
        let rel = format!("facets/work/{kind}/20260102.jsonl");
        let path = journal.join(&rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let row = match (kind, matching) {
            ("activities", true) => json!({"id":"a1","active_entities":["source"]}),
            ("activities", false) => json!({"id":"a1","active_entities":["other"]}),
            ("experiences", true) => json!({"id":"e1","entity_refs":["source"]}),
            ("experiences", false) => json!({"id":"e1","entity_refs":["other"]}),
            _ => unreachable!(),
        };
        fs::write(&path, format!("{row}\n")).unwrap();
        contained_path(journal, &rel).unwrap()
    }

    fn recovery_snapshot_count(journal: &Path) -> u64 {
        let state: Value = serde_json::from_slice(
            &fs::read(journal.join("health/entity-merge-recovery/state.json")).unwrap(),
        )
        .unwrap();
        state["snapshot_count"].as_u64().unwrap()
    }

    #[test]
    fn merge_activities_unchanged_second_read_releases_only_newly_acquired_locks_in_both_kinds() {
        let others = Others::default();
        let source_names = vec!["source".to_owned()];
        let names = ActivityNames {
            source_id: "source",
            source_names: &source_names,
            target_id: "target",
            target_name: "target",
            others: &others,
        };
        for kind in ["activities", "experiences"] {
            for vanish in [false, true] {
                for mode in ["new_rollback_lock", "preexisting_rollback_lock", "direct"] {
                    let temp = tempfile::tempdir().unwrap();
                    let journal = fs::canonicalize(temp.path()).unwrap();
                    let canonical = seed_kind_file(&journal, kind, true);
                    let unchanged_bytes = match kind {
                        "activities" => "{\"id\":\"a1\",\"active_entities\":[\"other\"]}\n",
                        "experiences" => "{\"id\":\"e1\",\"entity_refs\":[\"other\"]}\n",
                        _ => unreachable!(),
                    };
                    let mut rollback =
                        (mode != "direct").then(|| MergeRollback::begin(&journal).unwrap());
                    if mode == "preexisting_rollback_lock" {
                        assert!(rollback.as_mut().unwrap().lock_file(&canonical).unwrap());
                    }
                    let saw_locked = Arc::new(AtomicBool::new(false));
                    let saw_locked_hook = Arc::clone(&saw_locked);
                    let stats = test_hooks::with_locked_reread_hook(
                        move |path| {
                            assert!(
                                lock_is_held(path).unwrap(),
                                "lock must be held during reread"
                            );
                            assert!(
                                current_thread_holds_lock(path),
                                "current thread must hold lock during reread"
                            );
                            saw_locked_hook.store(true, Ordering::SeqCst);
                            if vanish {
                                fs::remove_file(path).unwrap();
                            } else {
                                fs::write(path, unchanged_bytes).unwrap();
                            }
                        },
                        || {
                            merge_activities(&journal, &names, "target", rollback.as_mut(), None)
                                .unwrap()
                        },
                    );
                    assert!(
                        saw_locked.load(Ordering::SeqCst),
                        "{kind}/{vanish}/{mode}: hook did not run"
                    );
                    assert_eq!(stats.files_scanned, 1);
                    assert_eq!(stats.files_rewritten, 0);
                    assert_eq!(stats.records_rewritten, 0);
                    assert_eq!(stats.fields_rewritten, 0);
                    if vanish {
                        assert!(
                            !canonical.exists(),
                            "{kind}/{mode}: vanished file recreated"
                        );
                    } else {
                        assert_eq!(fs::read_to_string(&canonical).unwrap(), unchanged_bytes);
                    }
                    if let Some(ref mut rb) = rollback {
                        assert_eq!(recovery_snapshot_count(&journal), 0);
                        assert!(
                            !journal
                                .join("health/entity-merge-recovery/00000000.json")
                                .exists()
                        );
                        if mode == "preexisting_rollback_lock" {
                            assert!(lock_is_held(&canonical).unwrap());
                            assert!(current_thread_holds_lock(&canonical));
                            assert!(
                                !rb.lock_file(&canonical).unwrap(),
                                "{kind}/{vanish}: preexisting lock was released"
                            );
                        } else {
                            assert!(!lock_is_held(&canonical).unwrap());
                            assert!(!current_thread_holds_lock(&canonical));
                        }
                    } else {
                        assert!(!lock_is_held(&canonical).unwrap());
                        assert!(!current_thread_holds_lock(&canonical));
                    }
                    drop(rollback);
                    assert!(!lock_is_held(&canonical).unwrap());
                }
            }
        }
    }

    #[test]
    fn merge_activities_malformed_second_read_refuses_in_both_kinds() {
        let others = Others::default();
        let source_names = vec!["source".to_owned()];
        let names = ActivityNames {
            source_id: "source",
            source_names: &source_names,
            target_id: "target",
            target_name: "target",
            others: &others,
        };
        for kind in ["activities", "experiences"] {
            let temp = tempfile::tempdir().unwrap();
            let journal = fs::canonicalize(temp.path()).unwrap();
            let canonical = seed_kind_file(&journal, kind, true);
            let mut rollback = MergeRollback::begin(&journal).unwrap();
            let error = test_hooks::with_locked_reread_hook(
                |path| {
                    assert!(lock_is_held(path).unwrap());
                    fs::write(path, "{broken\n").unwrap();
                },
                || merge_activities(&journal, &names, "target", Some(&mut rollback), None),
            )
            .unwrap_err();
            assert!(
                matches!(error, EntityMergeError::Refused(_)),
                "{kind}: {error:?}"
            );
            assert_eq!(fs::read_to_string(&canonical).unwrap(), "{broken\n");
            assert_eq!(recovery_snapshot_count(&journal), 0);
            drop(rollback);
        }
    }
}

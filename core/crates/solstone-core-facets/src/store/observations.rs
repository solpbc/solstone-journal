// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;
use std::path::Path;

pub use solstone_core_entity::{
    HistoryEntry, IncomingObservationRow, ObservationChange, ObservationEntityResolution,
    ObservationErrorSource, ObservationLookup, ObservationLookupError, ObservationOperationCounts,
    ObservationPage, ObservationPageItem, ObservationParseSource, ObservationReadOrder,
    ObservationReadQuery, ObservationRow, ObservationStoreError, ObservationSummary,
    ObservationWriteError, ObservationWriteOutcome, ParsedObservations, PreparedObservationBatch,
    Retired, add_observation, add_observation_for_entity, append_moved_observation_locked,
    apply_observation_change, apply_ops_to_parsed, count_observations, edit_observation_by_owner,
    facet_entity_observations_path, hold_facet_trust_lock, load_observations_for_query,
    normalize_observation_content, observation_day_counts, observation_summary,
    parse_observation_file, read_live_observations, read_parsed_observations,
    record_observation_ops_strict, resolve_observation_entity_dir,
    resolve_observation_entity_dir_with_resolved_ids, retire_moved_observation_locked,
    serialize_observation_rows, set_observation_hidden_by_owner,
};

use super::error::{FacetStoreError, FacetWriteError};
use super::facet_entities::list_scoped_facet_entities;

/// Read facet-scoped entity observations without interpreting JSONL records.
pub fn read_facet_entity_observations(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
) -> Result<Option<String>, FacetStoreError> {
    let path = facet_entity_observations_path(journal_root, facet_dir, entity_dir)?;
    if !solstone_core_journal_io::path_lexists(&path)? {
        return Ok(None);
    }
    solstone_core_journal_io::read_text(&path, String::new())
        .map(Some)
        .map_err(Into::into)
}

/// Atomically replace facet-scoped entity observations without parsing JSONL.
pub fn write_facet_entity_observations(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    content: &str,
) -> Result<(), FacetWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let path = facet_entity_observations_path(journal_root, facet_dir, entity_dir)
        .map_err(FacetStoreError::from)?;
    solstone_core_journal_io::write_text(
        &path,
        content,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(FacetWriteError::ContentWrite)
}

/// Validate operations against frozen JSONL using the owner's normal target rules.
pub fn validate_observation_operations(
    snapshot: Option<&str>,
    operations: &[Value],
    source_day: Option<&str>,
    zone: &jiff::tz::TimeZone,
) -> Result<(), ObservationWriteError> {
    let parsed = if let Some(text) = snapshot {
        parse_observation_file(text, ObservationParseSource::CapturedSnapshot)?
    } else {
        ParsedObservations {
            full_rows: Vec::new(),
        }
    };
    apply_ops_to_parsed(&parsed, operations, source_day, zone).map(|_| ())
}

/// A single observation file replacement prepared before any daily side effect.
pub fn prepare_observation_batch(
    root: &Path,
    facet: &str,
    entity: &str,
    operations: &[Value],
    source_day: Option<&str>,
) -> Result<PreparedObservationBatch, ObservationWriteError> {
    let _trust = hold_facet_trust_lock(root)?;
    let entity_dir = match resolve_observation_entity_dir(root, facet, entity)
        .map_err(|e| ObservationWriteError::Resolve(e.to_string()))?
    {
        ObservationEntityResolution::Resolved { entity_dir } => entity_dir,
        ObservationEntityResolution::NoSuchEntity => {
            return Err(ObservationWriteError::Conflict {
                message: "observation entity disappeared".into(),
            });
        }
    };
    let facet_id = super::declaration::facet_write_identity(root, facet).map_err(|error| {
        ObservationWriteError::Conflict {
            message: error.to_string(),
        }
    })?;
    let scoped = list_scoped_facet_entities(root, facet, true, true)
        .map_err(|e| ObservationWriteError::Resolve(e.to_string()))?;
    let binding = scoped
        .into_iter()
        .find(|entity| entity.relationship_dir == entity_dir && !entity.detached && !entity.blocked)
        .ok_or_else(|| ObservationWriteError::Conflict {
            message: "observation target is not attached or is hidden".into(),
        })?;
    let before = read_facet_entity_observations(root, facet, &entity_dir).map_err(|e| {
        ObservationWriteError::Read(ObservationStoreError::Read(
            solstone_core_journal_io::ReadError::Io {
                path: facet_entity_observations_path(root, facet, &entity_dir).unwrap_or_default(),
                source: std::io::Error::other(e.to_string()),
            },
        ))
    })?;
    let snapshot = if let Some(ref text) = before {
        let path = facet_entity_observations_path(root, facet, &entity_dir)
            .map_err(|e| ObservationWriteError::Resolve(e.to_string()))?;
        parse_observation_file(text, ObservationParseSource::Path(&path))?
    } else {
        ParsedObservations {
            full_rows: Vec::new(),
        }
    };
    let zone = solstone_core_journal_config::owner_zone(root);
    let (after_rows, counts, _) = apply_ops_to_parsed(&snapshot, operations, source_day, &zone)?;
    let content = serialize_observation_rows(&after_rows);
    Ok(PreparedObservationBatch {
        facet: facet.into(),
        facet_id,
        entity_id: binding.entity_id,
        relationship: binding.relationship,
        entity_dir,
        before,
        after: content,
        counts,
    })
}

/// Publish prepared observation batch under the facet trust lock.
pub fn publish_observation_batch(
    root: &Path,
    batch: &PreparedObservationBatch,
    allow_before: bool,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    publish_observation_batch_checked(root, batch, allow_before, || Ok(()), || Ok(()), receipt)
}

/// Publish prepared observations after rechecking the caller at the owner lock.
pub fn publish_observation_batch_checked(
    root: &Path,
    batch: &PreparedObservationBatch,
    allow_before: bool,
    checkpoint: impl Fn() -> Result<(), String>,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let _trust = hold_facet_trust_lock(root).map_err(|e| e.to_string())?;
    checkpoint()?;
    super::declaration::require_facet_write_identity(root, &batch.facet, &batch.facet_id)?;
    let scoped =
        list_scoped_facet_entities(root, &batch.facet, true, true).map_err(|e| e.to_string())?;
    if !scoped.iter().any(|entity| {
        entity.entity_id == batch.entity_id
            && entity.relationship_dir == batch.entity_dir
            && entity.relationship == batch.relationship
            && !entity.detached
            && !entity.blocked
    }) {
        return Err("conflict: observation entity relationship changed after preparation".into());
    }
    let current = read_facet_entity_observations(root, &batch.facet, &batch.entity_dir)
        .map_err(|e| e.to_string())?;
    if current.as_deref() != Some(batch.after.as_str()) {
        if !allow_before || current != batch.before {
            return Err("conflict: observation batch no longer matches its prepared state".into());
        }
        let parsed = parse_observation_file(&batch.after, ObservationParseSource::CapturedSnapshot)
            .map_err(|e| e.to_string())?;
        checkpoint()?;
        // The outer trust guard also holds entity trust through the write.
        // A refusal before this point cannot leave an ambiguous start.
        start()?;
        apply_observation_change(
            root,
            &batch.facet,
            &batch.entity_dir,
            ObservationChange::ReplaceFullSet {
                rows: parsed.full_rows,
            },
        )
        .map_err(|e| e.to_string())?;
    }
    receipt()
}

/// Outcome of moving a single observation row from one facet to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovedObservationResult {
    pub new_id: u64,
    pub from_facet: String,
    pub to_facet: String,
    pub attached_to_destination: bool,
}

/// Move one live observation row from `from_facet` to `to_facet` as the owner.
///
/// Ensures the entity has a live link in `to_facet` (attaching or reactivating
/// it if needed), appends the note into `to_facet` first for crash safety, and
/// only then retires the source row in `from_facet` with `by: "owner"` and
/// `moved_to: to_facet`, so it is never listed as hidden or restored.
pub fn move_observation_by_owner(
    journal_root: &Path,
    from_facet: &str,
    to_facet: &str,
    entity_id: &str,
    obs_id: u64,
) -> Result<MovedObservationResult, super::error::FacetEntityWriteError> {
    let facet_dir = |facet: &str| {
        solstone_core_journal_io::contained_path(journal_root, &format!("facets/{facet}"))
            .map_err(|error| super::error::FacetEntityWriteError::FacetStore(error.into()))
    };
    let same = from_facet == to_facet
        || solstone_core_journal_io::same_directory(&facet_dir(from_facet)?, &facet_dir(to_facet)?)
            .map_err(|error| super::error::FacetEntityWriteError::FacetStore(error.into()))?;
    if same {
        return Err(super::error::FacetEntityWriteError::SameFacet {
            facet: to_facet.to_owned(),
        });
    }
    let outcome = {
        let _facet_trust = hold_facet_trust_lock(journal_root)?;
        let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
        super::declaration::require_declared_facet(journal_root, to_facet)?;

        let id_map = solstone_core_entity::read_identity_map(journal_root)?;
        let entity_dir = id_map.resolved.get(entity_id).ok_or_else(|| {
            super::error::FacetEntityWriteError::EntityNotFound {
                entity_id: entity_id.to_owned(),
            }
        })?;
        let identity = solstone_core_entity::read_entity_identity(journal_root, entity_dir)?
            .ok_or_else(|| super::error::FacetEntityWriteError::EntityNotFound {
                entity_id: entity_id.to_owned(),
            })?;
        if identity.value().get("blocked") == Some(&Value::Bool(true)) {
            return Err(super::error::FacetEntityWriteError::EntityBlocked {
                entity_id: entity_id.to_owned(),
            });
        }

        let from_dirs =
            solstone_core_entity::facet_links::LinkDirs::for_facet(journal_root, from_facet);
        let from_link = from_dirs
            .folders_for_strict(entity_id)?
            .into_iter()
            .find(|link| !link.detached())
            .ok_or_else(|| super::error::FacetEntityWriteError::EntityNotFound {
                entity_id: entity_id.to_owned(),
            })?;
        let parsed = read_parsed_observations(journal_root, from_facet, &from_link.dir)?;
        let source_row = parsed
            .full_rows
            .into_iter()
            .find(|row| row.id == obs_id && row.retired.is_none())
            .ok_or_else(|| super::error::FacetEntityWriteError::EntityNotFound {
                entity_id: format!("{entity_id}#{obs_id}"),
            })?;

        let now = solstone_core_time::utc_z(
            jiff::Timestamp::now(),
            solstone_core_time::Precision::Micros,
        );
        let to_dirs =
            solstone_core_entity::facet_links::LinkDirs::for_facet(journal_root, to_facet);
        let to_links = to_dirs.folders_for_strict(entity_id)?;
        let (to_relationship_dir, attached_to_destination) =
            if let Some(live) = to_links.iter().find(|link| !link.detached()) {
                (live.dir.clone(), false)
            } else if let Some(detached) = to_links.into_iter().next() {
                let mut rel = detached.value.as_object().cloned().unwrap_or_default();
                rel.remove("detached");
                rel.remove("detached_by");
                rel.insert("updated_at".to_owned(), Value::String(now));
                super::write::save_facet_entity_link(
                    journal_root,
                    to_facet,
                    &detached.dir,
                    entity_id,
                    &rel,
                )?;
                (detached.dir, true)
            } else {
                let mut rel = serde_json::Map::new();
                rel.insert("entity_id".to_owned(), Value::String(entity_id.to_owned()));
                rel.insert("description".to_owned(), Value::String(String::new()));
                rel.insert("attached_at".to_owned(), Value::String(now.clone()));
                rel.insert("updated_at".to_owned(), Value::String(now));
                let (placed_dir, _) = to_dirs.place(entity_id, None, &rel, &mut |_| Ok(()))?;
                (placed_dir, true)
            };

        let new_id = append_moved_observation_locked(
            journal_root,
            to_facet,
            &to_relationship_dir,
            &source_row,
        )?;
        retire_moved_observation_locked(journal_root, from_facet, entity_id, obs_id, to_facet)?;

        MovedObservationResult {
            new_id,
            from_facet: from_facet.to_owned(),
            to_facet: to_facet.to_owned(),
            attached_to_destination,
        }
    };
    let _ = super::hidden_names::queue_facet_detections(journal_root, from_facet);
    let _ = super::hidden_names::queue_facet_detections(journal_root, to_facet);
    Ok(outcome)
}

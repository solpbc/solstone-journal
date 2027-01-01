// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable entity identity, history, and ambiguity writes.

#[cfg(test)]
use std::cell::Cell;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value, json};
use solstone_core_journal_io::AtomicWriteError;
use solstone_core_journal_io::AtomicWriteOptions;
use solstone_core_journal_io::JsonWriteOptions;
use solstone_core_journal_io::LockError;
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::MalformedPolicy;
use solstone_core_journal_io::PathError;
use solstone_core_journal_io::ReadError;
use solstone_core_journal_io::Removed;
use solstone_core_journal_io::StagedDirOptions;
use solstone_core_journal_io::StagedWriteError;
use solstone_core_journal_io::hold_lock;
use solstone_core_journal_io::path_lexists;
use solstone_core_journal_io::publish_staged_dir;
use solstone_core_journal_io::read_json;
use solstone_core_journal_io::remove_dir_all;
use solstone_core_journal_io::remove_file;
use solstone_core_journal_io::sync_dir;
use solstone_core_journal_io::write_json;
use solstone_core_journal_io::write_text;
use solstone_core_time::{Precision, utc_z};

use crate::{EntityTrustLockError, ambiguity_id, hold_entity_trust_lock};

use super::ambiguity::validate_row;
use super::error::EntityStoreError;
use super::history::{
    HistoryEvent, PreparedHistoryEvent, guard_visible_event_collision, read_prepared_history,
    read_visible_history,
};
use super::identity::{
    IdentityObservation, IdentitySnapshot, entity_identity_destination_occupied,
    identity_destination_path, observe_entity_identity, read_entity_identity,
};
use super::map::{EntityIdentityMap, read_identity_map};
use super::paths::{ambiguities_path, events_dir, identity_path, prepared_dir};
use super::reconcile::{PreparedHistoryOutcome, classify_prepared_history, python_json_equal};

const HISTORY_SCHEMA_VERSION: u64 = 1;
static VERSION_SEQUENCE: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
thread_local! { static FORCE_IDENTITY_WRITE_FAILURE: Cell<bool> = const { Cell::new(false) }; }
#[cfg(test)]
thread_local! { static FORCE_HISTORY_APPLY_FAILURE: Cell<bool> = const { Cell::new(false) }; }

/// Explicit history metadata for a durable identity write.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityOperationContext {
    pub kind: EntityOperationKind,
    pub caller: Value,
    pub actor: Value,
    pub metadata: Value,
}

/// Supported durable history operation kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityOperationKind {
    Create,
    Update,
    Restore,
    Merge,
}

impl EntityOperationKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Update => "update",
            Self::Restore => "restore",
            Self::Merge => "merge",
        }
    }
}

/// Outcome of one identity save request.
#[derive(Debug, Clone, PartialEq)]
pub struct EntitySaveResult {
    pub entity_dir: String,
    pub changed: bool,
    pub event: Option<Value>,
}

/// Inputs for one ambiguity observation.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbiguityObservation {
    pub scope: Value,
    pub query: String,
    pub normalized_query: String,
    pub observed_tier: i64,
    pub ranked_candidates: Vec<Value>,
    pub origin: Value,
}

/// Inputs for choosing a resolved ambiguity candidate.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbiguityChoiceRequest {
    pub scope: Value,
    pub query: String,
    pub entity_id: String,
    pub origin: Option<Value>,
}

/// One entity eligible for an ambiguity resolution choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguityChoiceEntity {
    pub id: String,
    pub blocked: bool,
}

/// Failure while changing durable entity-store state.
#[derive(Debug)]
pub enum EntityWriteError {
    PublicationRefused(String),
    TrustLock(EntityTrustLockError),
    Read(EntityStoreError),
    InvalidIdentity {
        identity_id: String,
        detail: String,
    },
    InvalidOperationContext {
        detail: String,
    },
    AmbiguityRowInvalid {
        detail: String,
    },
    AmbiguityCountOverflow {
        ambiguity_id: String,
    },
    CreateDestinationOccupied {
        identity_id: String,
        path: PathBuf,
    },
    /// The id belonged to an entity that was merged into `successor`; merges
    /// are permanent and a merged id is never created again.
    IdentityMerged {
        identity_id: String,
        successor: String,
    },
    /// The id belonged to an entity the owner deleted; a deleted entity is
    /// never created again under its id.
    IdentityDeleted {
        identity_id: String,
    },
    /// The entity is hidden, and a hidden entity's name, aliases and emails
    /// stay as they were hidden; nothing was written.
    EntityHidden {
        identity_id: String,
    },
    ReconciliationRepairRequired {
        entity_dir: String,
        version_id: String,
    },
    PreparedStageCollision {
        entity_dir: String,
        version_id: String,
    },
    PreparedStage(StagedWriteError),
    IdentityWrite(AtomicWriteError),
    VisibleEventWrite(AtomicWriteError),
    PreparedEventRemoval(PathError),
    AmbiguityLock(LockError),
    AmbiguityWrite(AtomicWriteError),
    AmbiguityChoiceNotFound {
        scope_key: String,
        normalized_query: String,
    },
    AmbiguityChoiceScopeMismatch {
        ambiguity_id: String,
    },
    AmbiguityChoiceInvalid {
        entity_id: String,
        detail: String,
    },
    CensusIncomplete {
        detail: String,
    },
    CacheRemovalAfterCommit(PathError),
    SearchUpdateAfterCommit(io::Error),
}

impl fmt::Display for EntityWriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SearchUpdateAfterCommit(error) => {
                write!(formatter, "the search update could not be queued: {error}")
            }
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Read(error) => error.fmt(formatter),
            Self::InvalidIdentity {
                identity_id,
                detail,
            } => {
                write!(
                    formatter,
                    "invalid entity identity {identity_id:?}: {detail}"
                )
            }
            Self::PublicationRefused(detail) => formatter.write_str(detail),
            Self::InvalidOperationContext { detail } => {
                write!(formatter, "invalid entity operation context: {detail}")
            }
            Self::IdentityMerged {
                identity_id,
                successor,
            } => write!(
                formatter,
                "'{identity_id}' was merged into '{successor}', and a merged entity is never created again"
            ),
            Self::IdentityDeleted { identity_id } => write!(
                formatter,
                "'{identity_id}' was deleted, and a deleted entity is never created again under its id"
            ),
            Self::EntityHidden { identity_id } => write!(
                formatter,
                "'{identity_id}' is hidden, so its name, aliases and emails can't change until it is unhidden"
            ),
            Self::AmbiguityRowInvalid { detail } => {
                write!(formatter, "invalid entity ambiguity row: {detail}")
            }
            Self::AmbiguityCountOverflow { ambiguity_id } => {
                write!(
                    formatter,
                    "ambiguity occurrence count overflow: {ambiguity_id}"
                )
            }
            Self::CreateDestinationOccupied { identity_id, path } => write!(
                formatter,
                "cannot create entity identity {identity_id:?}; destination already exists: {}",
                path.display()
            ),
            Self::ReconciliationRepairRequired {
                entity_dir,
                version_id,
            } => write!(
                formatter,
                "prepared history for {entity_dir} cannot be reconciled: {version_id}"
            ),
            Self::PreparedStageCollision {
                entity_dir,
                version_id,
            } => write!(
                formatter,
                "prepared history event already exists for {entity_dir}: {version_id}"
            ),
            Self::PreparedStage(error) => error.fmt(formatter),
            Self::IdentityWrite(error)
            | Self::VisibleEventWrite(error)
            | Self::AmbiguityWrite(error) => error.fmt(formatter),
            Self::PreparedEventRemoval(error) | Self::CacheRemovalAfterCommit(error) => {
                error.fmt(formatter)
            }
            Self::AmbiguityLock(error) => error.fmt(formatter),
            Self::AmbiguityChoiceNotFound {
                scope_key,
                normalized_query,
            } => write!(
                formatter,
                "no ambiguity row for {scope_key} query {normalized_query:?}"
            ),
            Self::AmbiguityChoiceScopeMismatch { ambiguity_id } => {
                write!(formatter, "ambiguity row scope mismatch: {ambiguity_id}")
            }
            Self::AmbiguityChoiceInvalid { entity_id, detail } => {
                write!(
                    formatter,
                    "invalid ambiguity choice {entity_id:?}: {detail}"
                )
            }
            Self::CensusIncomplete { detail } => {
                write!(formatter, "entity identity census is incomplete: {detail}")
            }
        }
    }
}

impl Error for EntityWriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::SearchUpdateAfterCommit(error) => Some(error),
            Self::TrustLock(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::PreparedStage(error) => Some(error),
            Self::IdentityWrite(error)
            | Self::VisibleEventWrite(error)
            | Self::AmbiguityWrite(error) => Some(error),
            Self::PreparedEventRemoval(error) | Self::CacheRemovalAfterCommit(error) => Some(error),
            Self::AmbiguityLock(error) => Some(error),
            Self::PublicationRefused(_)
            | Self::InvalidIdentity { .. }
            | Self::InvalidOperationContext { .. }
            | Self::AmbiguityRowInvalid { .. }
            | Self::AmbiguityCountOverflow { .. }
            | Self::CreateDestinationOccupied { .. }
            | Self::IdentityMerged { .. }
            | Self::IdentityDeleted { .. }
            | Self::EntityHidden { .. }
            | Self::ReconciliationRepairRequired { .. }
            | Self::PreparedStageCollision { .. }
            | Self::AmbiguityChoiceNotFound { .. }
            | Self::AmbiguityChoiceScopeMismatch { .. }
            | Self::AmbiguityChoiceInvalid { .. }
            | Self::CensusIncomplete { .. } => None,
        }
    }
}

impl From<EntityTrustLockError> for EntityWriteError {
    fn from(error: EntityTrustLockError) -> Self {
        Self::TrustLock(error)
    }
}

impl From<EntityStoreError> for EntityWriteError {
    fn from(error: EntityStoreError) -> Self {
        Self::Read(error)
    }
}

impl From<PathError> for EntityWriteError {
    fn from(error: PathError) -> Self {
        Self::Read(EntityStoreError::from(error))
    }
}

impl From<ReadError> for EntityWriteError {
    fn from(error: ReadError) -> Self {
        Self::Read(EntityStoreError::from(error))
    }
}

/// Save one identity addressed by its effective identity id.
pub fn save_entity_identity(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
) -> Result<EntitySaveResult, EntityWriteError> {
    save_entity_identity_with_lock_options(journal_root, identity_id, identity, operation, None)
}

/// Save an edit of the identity that the folder `entity_dir` holds.
///
/// `read` is the identity the edit was made from. When the folder no longer
/// holds it, nothing is written and the answer is `None`. An id two folders
/// share names only one of them, so an edit of the other one is refused.
pub fn save_entity_identity_in_folder(
    journal_root: &Path,
    entity_dir: &str,
    read: &Value,
    identity: &Value,
) -> Result<Option<EntitySaveResult>, EntityWriteError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let identity_id = match observe_entity_identity(journal_root, entity_dir)? {
        IdentityObservation::Present(held) if held.value() == read => held.entity_id().to_owned(),
        IdentityObservation::Present(_) | IdentityObservation::Absent => return Ok(None),
        IdentityObservation::Malformed(detail) | IdentityObservation::Unreadable(detail) => {
            return Err(EntityWriteError::InvalidIdentity {
                identity_id: entity_dir.to_owned(),
                detail,
            });
        }
    };
    let map = read_identity_map(journal_root)?;
    if map.resolved.get(&identity_id).map(String::as_str) != Some(entity_dir) {
        return Err(EntityWriteError::InvalidIdentity {
            identity_id: entity_dir.to_owned(),
            detail: "the folder's id resolves to another folder".to_owned(),
        });
    }
    save_entity_identity_with_held_map(journal_root, &identity_id, identity, None, &map).map(Some)
}

/// Save an earlier version the owner is restoring. Its principal flag is the
/// one it had then, so it stands even when a change of type since dropped it.
/// The caller holds the trust lock and has checked that no one else is marked.
pub(super) fn save_restored_entity_identity(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: &EntityOperationContext,
) -> Result<EntitySaveResult, EntityWriteError> {
    let map = read_identity_map(journal_root)?;
    let saved = save_identity(
        journal_root,
        identity_id,
        identity,
        Some(operation),
        &map,
        None,
        true,
    )
    .map_err(|save_err| save_err.error)?;
    if saved.changed {
        notify_entity_change(journal_root)?;
    }
    Ok(saved)
}

#[cfg(test)]
pub(crate) fn save_entity_identity_with_timeout(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
    lock_options: LockOptions,
) -> Result<EntitySaveResult, EntityWriteError> {
    save_entity_identity_with_lock_options(
        journal_root,
        identity_id,
        identity,
        operation,
        Some(lock_options),
    )
}

fn save_entity_identity_with_lock_options(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
    lock_options: Option<LockOptions>,
) -> Result<EntitySaveResult, EntityWriteError> {
    if identity_id.is_empty() {
        return Err(EntityWriteError::InvalidIdentity {
            identity_id: identity_id.to_owned(),
            detail: "identity id is empty".to_owned(),
        });
    }
    let _trust = match lock_options {
        Some(options) => {
            crate::trust_lock::hold_entity_trust_lock_with_options(journal_root, options)?
        }
        None => hold_entity_trust_lock(journal_root)?,
    };
    let map = read_identity_map(journal_root)?;
    save_entity_identity_with_held_map(journal_root, identity_id, identity, operation, &map)
}

/// Save one identity and notify post-change observers. The caller holds the
/// trust lock and read `map` under it.
fn save_entity_identity_with_held_map(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
    map: &EntityIdentityMap,
) -> Result<EntitySaveResult, EntityWriteError> {
    let result =
        save_entity_identity_with_map(journal_root, identity_id, identity, operation, map, None)
            .map_err(|save_err| save_err.error)?;

    if result.changed {
        notify_entity_change(journal_root)?;
    }
    Ok(result)
}

#[derive(Debug)]
pub struct EntitySaveError {
    pub error: EntityWriteError,
    pub durable: bool,
}

impl fmt::Display for EntitySaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(formatter)
    }
}

impl std::error::Error for EntitySaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.error.source()
    }
}

impl From<EntitySaveError> for EntityWriteError {
    fn from(error: EntitySaveError) -> Self {
        error.error
    }
}

#[derive(Debug)]
pub struct PreparedReconcileFailure {
    pub error: EntityWriteError,
    pub durable: bool,
}

impl fmt::Display for PreparedReconcileFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(formatter)
    }
}

impl std::error::Error for PreparedReconcileFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.error.source()
    }
}

impl From<PreparedReconcileFailure> for EntityWriteError {
    fn from(failure: PreparedReconcileFailure) -> Self {
        failure.error
    }
}

pub fn save_entity_identity_with_map(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
    map: &EntityIdentityMap,
    visible_history: Option<&[HistoryEvent]>,
) -> Result<EntitySaveResult, EntitySaveError> {
    save_identity(
        journal_root,
        identity_id,
        identity,
        operation,
        map,
        visible_history,
        false,
    )
}

fn save_identity(
    journal_root: &Path,
    identity_id: &str,
    identity: &Value,
    operation: Option<&EntityOperationContext>,
    map: &EntityIdentityMap,
    visible_history: Option<&[HistoryEvent]>,
    restoring: bool,
) -> Result<EntitySaveResult, EntitySaveError> {
    let mut durable = false;
    if identity_id.is_empty() {
        return Err(EntitySaveError {
            error: EntityWriteError::InvalidIdentity {
                identity_id: identity_id.to_owned(),
                detail: "identity id is empty".to_owned(),
            },
            durable: false,
        });
    }
    let (entity_dir, creating) = match map.resolved.get(identity_id) {
        Some(directory) => (directory.clone(), false),
        None => (identity_id.to_owned(), true),
    };
    if creating {
        match super::retired::retired_state(journal_root, identity_id) {
            Ok(None) => {}
            Ok(Some(super::retired::RetiredState::Merged { successor })) => {
                return Err(EntitySaveError {
                    error: EntityWriteError::IdentityMerged {
                        identity_id: identity_id.to_owned(),
                        successor,
                    },
                    durable: false,
                });
            }
            Ok(Some(super::retired::RetiredState::Deleted)) => {
                return Err(EntitySaveError {
                    error: EntityWriteError::IdentityDeleted {
                        identity_id: identity_id.to_owned(),
                    },
                    durable: false,
                });
            }
            Err(detail) => {
                return Err(EntitySaveError {
                    error: EntityWriteError::InvalidIdentity {
                        identity_id: identity_id.to_owned(),
                        detail,
                    },
                    durable: false,
                });
            }
        }
    }
    if creating {
        match entity_identity_destination_occupied(journal_root, &entity_dir) {
            Ok(true) => {
                let dest = identity_destination_path(journal_root, &entity_dir)
                    .unwrap_or_else(|_| PathBuf::from(&entity_dir));
                return Err(EntitySaveError {
                    error: EntityWriteError::CreateDestinationOccupied {
                        identity_id: identity_id.to_owned(),
                        path: dest,
                    },
                    durable: false,
                });
            }
            Ok(false) => {}
            Err(err) => {
                return Err(EntitySaveError {
                    error: err.into(),
                    durable: false,
                });
            }
        }
    }
    let path = match identity_path(journal_root, &entity_dir) {
        Ok(p) => p,
        Err(err) => {
            return Err(EntitySaveError {
                error: err.into(),
                durable: false,
            });
        }
    };

    match reconcile_prepared_history_reporting(journal_root, &entity_dir) {
        Ok(reconciled) => {
            if reconciled {
                durable = true;
            }
        }
        Err(failure) => {
            return Err(EntitySaveError {
                error: failure.error,
                durable: durable || failure.durable,
            });
        }
    }

    let before = match read_entity_identity(journal_root, &entity_dir) {
        Ok(b) => b,
        Err(err) => {
            return Err(EntitySaveError {
                error: err.into(),
                durable,
            });
        }
    };

    let normalized = match normalized_identity(identity_id, identity) {
        Ok(n) => n,
        Err(err) => {
            return Err(EntitySaveError {
                error: err,
                durable,
            });
        }
    };

    let replaced = before
        .as_ref()
        .filter(|_| !restoring)
        .map(IdentitySnapshot::value);
    let after = identity_as_written(replaced, normalized);

    if before
        .as_ref()
        .is_some_and(|snapshot| renames_hidden_entity(snapshot.value(), &after))
    {
        return Err(EntitySaveError {
            error: EntityWriteError::EntityHidden {
                identity_id: identity_id.to_owned(),
            },
            durable,
        });
    }

    if before
        .as_ref()
        .is_some_and(|snapshot| python_json_equal(snapshot.value(), &after))
        && operation.is_none()
    {
        return Ok(EntitySaveResult {
            entity_dir,
            changed: false,
            event: None,
        });
    }

    if let Err(err) = validate_operation(operation) {
        return Err(EntitySaveError {
            error: err,
            durable,
        });
    }

    let event = match build_history_event(
        &entity_dir,
        before.as_ref(),
        &after,
        operation,
        journal_root,
        visible_history,
    ) {
        Ok(ev) => ev,
        Err(err) => {
            return Err(EntitySaveError {
                error: err,
                durable,
            });
        }
    };

    let version_id = event["version_id"]
        .as_str()
        .expect("writer created version id");

    if let Err(err) = stage_event(journal_root, &entity_dir, version_id, &event) {
        return Err(EntitySaveError {
            error: err,
            durable,
        });
    }
    durable = true;

    if let Err(err) = write_identity_snapshot(&path, &after) {
        return Err(EntitySaveError {
            error: EntityWriteError::IdentityWrite(err),
            durable,
        });
    }

    if let Err(err) = publish_staged_event(journal_root, &entity_dir, version_id, &event) {
        return Err(EntitySaveError {
            error: err,
            durable,
        });
    }

    Ok(EntitySaveResult {
        entity_dir,
        changed: true,
        event: Some(event),
    })
}

/// Whether a write from `before` to `after` changes the name, aliases or
/// emails of an entity that is hidden on both sides. Hiding keeps every name
/// it hides as it was: a new alias would reach detections the hide never
/// matched. Hiding and unhiding themselves change `blocked` and pass.
fn renames_hidden_entity(before: &Value, after: &Value) -> bool {
    use super::lifecycle::entity_is_hidden;
    entity_is_hidden(before)
        && entity_is_hidden(after)
        && ["name", "aka", "emails"]
            .iter()
            .any(|field| name_set(before, field) != name_set(after, field))
}

/// A field's names as a set: absent, null and empty are all none, and order
/// doesn't matter.
fn name_set(identity: &Value, field: &str) -> BTreeSet<String> {
    match identity.get(field) {
        Some(Value::String(name)) if !name.is_empty() => BTreeSet::from([name.clone()]),
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => BTreeSet::new(),
    }
}

/// Exact identity states for a retained daily promotion/alias sequence.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PreparedIdentityChange {
    pub entity_id: String,
    pub entity_dir: String,
    pub before: Option<Value>,
    pub after: Value,
}

pub fn prepare_identity_changes(
    root: &Path,
    entity_id: &str,
    states: &[Value],
) -> Result<Vec<PreparedIdentityChange>, String> {
    let _trust = hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let map = read_identity_map(root).map_err(|e| e.to_string())?;
    let entity_dir = map
        .resolved
        .get(entity_id)
        .cloned()
        .unwrap_or_else(|| entity_id.into());
    let mut before = read_entity_identity(root, &entity_dir)
        .map_err(|e| e.to_string())?
        .map(|s| s.value().clone());
    let mut changes = Vec::new();
    for state in states {
        let after = identity_as_written(
            before.as_ref(),
            normalized_identity(entity_id, state).map_err(|e| e.to_string())?,
        );
        if before.as_ref() != Some(&after) {
            changes.push(PreparedIdentityChange {
                entity_id: entity_id.into(),
                entity_dir: entity_dir.clone(),
                before: before.clone(),
                after: after.clone(),
            });
        }
        before = Some(after);
    }
    Ok(changes)
}

pub fn publish_identity_change(
    root: &Path,
    change: &PreparedIdentityChange,
    allow_before: bool,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), crate::ReviewOwnerError> {
    use crate::{ReviewOwnerConflictKind, ReviewOwnerError};
    let _trust =
        hold_entity_trust_lock(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let map = read_identity_map(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    if map
        .resolved
        .get(&change.entity_id)
        .is_some_and(|dir| dir != &change.entity_dir)
    {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityMoved,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.moved",
                [],
            ),
        ));
    }
    // A merge or delete that landed after preparation retires the id; the
    // next preparation skips it, so this conflict converges.
    if !map.resolved.contains_key(&change.entity_id) {
        match super::retired::retired_state(root, &change.entity_id)
            .map_err(ReviewOwnerError::failed)?
        {
            Some(super::retired::RetiredState::Merged { .. }) => {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::IdentityMerged,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.identity.merged",
                        [],
                    ),
                ));
            }
            Some(super::retired::RetiredState::Deleted) => {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::IdentityDeleted,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.identity.deleted",
                        [],
                    ),
                ));
            }
            None => {}
        }
    }
    let planned = classify_prepared_history_plan(root, &change.entity_dir)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let current = read_entity_identity(root, &change.entity_dir)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?
        .map(|s| s.value().clone());
    // A plan prepared before the flag rule may still carry a flag the writer
    // drops; compare against what the writer will actually leave.
    let after = identity_as_written(change.before.as_ref(), change.after.clone());
    if current
        .as_ref()
        .is_some_and(|current| renames_hidden_entity(current, &after))
    {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityBlocked,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.blocked.hidden",
                [],
            ),
        ));
    }
    // A retained review plan can predate the type choices. Reject it
    // before starting publication, while allowing receipts for past writes.
    if current.as_ref().and_then(|v| v.get("type")) != after.get("type")
        && !after
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(crate::is_saved_type)
    {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityChanged,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.review.type",
                [],
            ),
        ));
    }
    let needs_identity_write = current.as_ref() != Some(&after);
    if needs_identity_write && (!allow_before || current != change.before) {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityChanged,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.changed",
                [],
            ),
        ));
    }
    let needs_history_apply = planned.iter().any(|(_, _, outcome)| {
        matches!(
            outcome,
            PreparedHistoryOutcome::Publish | PreparedHistoryOutcome::Discard
        )
    });
    if needs_identity_write || needs_history_apply {
        let is_new_principal_grant = needs_identity_write
            && change.before.is_none()
            && super::lifecycle::identity_is_principal(&after);
        if is_new_principal_grant {
            let names =
                super::create::read_owner_names_for_principal_grant(root).map_err(|_err| {
                    ReviewOwnerError::from(solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.principal.settings",
                        [],
                    ))
                })?;
            let name = after
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !super::derived::entity_matches_identity_name(name, None, &names) {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::PrincipalGrantRefused,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.principal.grant.refused.name",
                        [],
                    ),
                ));
            }
            if super::lifecycle::has_journal_principal(root)
                .map_err(|e| ReviewOwnerError::failed(e.to_string()))?
            {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::PrincipalGrantRefused,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.principal.grant.refused.exists",
                        [],
                    ),
                ));
            }
        }
        start().map_err(ReviewOwnerError::failed)?;
        apply_prepared_history_plan(root, &change.entity_dir, planned)
            .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
        if needs_identity_write {
            let operation = EntityOperationContext {
                kind: if change.before.is_none() {
                    EntityOperationKind::Create
                } else {
                    EntityOperationKind::Update
                },
                caller: serde_json::json!({"kind":"talent", "name":"entities:entities_review"}),
                actor: serde_json::json!({"kind":"system"}),
                metadata: serde_json::json!({}),
            };
            save_entity_identity(root, &change.entity_id, &after, Some(&operation))
                .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
        }
    }
    receipt().map_err(ReviewOwnerError::failed)
}

/// Create or update an ambiguity observation under the trust and file locks.
pub fn record_ambiguity_observation(
    journal_root: &Path,
    observation: &AmbiguityObservation,
) -> Result<Value, EntityWriteError> {
    record_ambiguity_observation_checked(journal_root, observation, &|| Ok(()))
}

pub fn record_ambiguity_observation_checked(
    journal_root: &Path,
    observation: &AmbiguityObservation,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Value, EntityWriteError> {
    let (_trust, census, typo_enabled) = ambiguity_policy_inputs(journal_root)?;
    let mut choices = super::review_policy::ReviewChoices::new(journal_root, &census);
    mutate_ambiguities_checked(journal_root, checkpoint, |rows| {
        let index = apply_ambiguity_observation(
            journal_root,
            rows,
            observation,
            &census,
            &mut choices,
            typo_enabled,
        )?;
        Ok(rows[index].clone())
    })
}

/// Create or update several ambiguity observations, in order, with one read
/// and one rewrite of the ambiguity file under one hold of the trust and file
/// locks. Each observation applies exactly as `record_ambiguity_observation`
/// would after the ones before it: recording an observation changes only the
/// ambiguity rows, never the entity census or facet links the policy reads.
///
/// Returns how many observations were applied. It deliberately returns no rows:
/// a row repeated by many observations grows with each one, so holding a copy
/// per observation would grow memory with the square of the repeats.
pub fn record_ambiguity_observations(
    journal_root: &Path,
    observations: &[AmbiguityObservation],
) -> Result<usize, EntityWriteError> {
    if observations.is_empty() {
        return Ok(0);
    }
    let (_trust, census, typo_enabled) = ambiguity_policy_inputs(journal_root)?;
    let mut choices = super::review_policy::ReviewChoices::new(journal_root, &census);
    mutate_ambiguities_checked(journal_root, &|| Ok(()), |rows| {
        for observation in observations {
            apply_ambiguity_observation(
                journal_root,
                rows,
                observation,
                &census,
                &mut choices,
                typo_enabled,
            )?;
        }
        Ok(observations.len())
    })
}

/// The trust lock and the policy inputs one ambiguity write reads under it.
fn ambiguity_policy_inputs(
    journal_root: &Path,
) -> Result<(crate::EntityTrustLock, super::census::IdentityCensus, bool), EntityWriteError> {
    let trust = hold_entity_trust_lock(journal_root)?;
    let census =
        super::census::scan_identity_census(journal_root).map_err(EntityWriteError::Read)?;
    let config_read = solstone_core_journal_config::read_journal_config(journal_root).ok();
    let typo_enabled = solstone_core_journal_config::entity_tier8_typo_acceptance_enabled(
        config_read.as_ref().and_then(|r| r.config.as_ref()),
    );
    Ok((trust, census, typo_enabled))
}

fn apply_ambiguity_observation(
    journal_root: &Path,
    rows: &mut Vec<Value>,
    observation: &AmbiguityObservation,
    census: &super::census::IdentityCensus,
    choices: &mut super::review_policy::ReviewChoices<'_>,
    typo_enabled: bool,
) -> Result<usize, EntityWriteError> {
    let scope_key = ambiguity_scope_key(&observation.scope)?;
    let key = format!("{scope_key}|{}", observation.normalized_query);
    let origin_key = origin_key(&observation.origin)?;
    let now = ambiguity_now_iso();
    let existing = rows.iter().position(|row| {
        row.get("normalized_query").and_then(Value::as_str)
            == Some(observation.normalized_query.as_str())
            && row
                .get("scope")
                .is_some_and(|scope| scope_key_for_row(scope).as_deref() == Some(&scope_key))
    });
    if let Some(index) = existing {
        let object = rows[index]
            .as_object_mut()
            .expect("strict rows are objects");
        object.insert(
            "latest_query".to_owned(),
            Value::String(observation.query.clone()),
        );
        // The owner's "no" was about these; seeing the name again can't
        // move it onto anyone else.
        if object.get("status").and_then(Value::as_str) != Some("dismissed") {
            object.insert(
                "observed_tier".to_owned(),
                Value::from(observation.observed_tier),
            );
            object.insert(
                "ranked_candidates".to_owned(),
                Value::Array(observation.ranked_candidates.clone()),
            );
        }
        let origin_keys = object
            .get_mut("origin_keys")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| EntityWriteError::AmbiguityRowInvalid {
                detail: "ambiguity row has invalid origin_keys".to_owned(),
            })?;
        if !origin_keys
            .iter()
            .any(|item| item.as_str() == Some(&origin_key))
        {
            origin_keys.push(Value::String(origin_key));
            object
                .get_mut("origins")
                .and_then(Value::as_array_mut)
                .ok_or_else(|| EntityWriteError::AmbiguityRowInvalid {
                    detail: "ambiguity row has invalid origins".to_owned(),
                })?
                .push(observation.origin.clone());
            let count = object
                .get("occurrence_count")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .checked_add(1)
                .ok_or_else(|| EntityWriteError::AmbiguityCountOverflow {
                    ambiguity_id: object
                        .get("ambiguity_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                })?;
            object.insert("occurrence_count".to_owned(), Value::from(count));
            object.insert("last_seen".to_owned(), Value::String(now.clone()));
        }
        let allow_typo = super::review_policy::typo_scope_is_current(
            journal_root,
            object,
            census,
            typo_enabled,
        )?;
        // Links that can't be read say nothing, so the question stays as it was.
        if let Some(unavailable) = choices.unavailable(object) {
            super::review_policy::apply_ambiguity_review_policy(
                object,
                census,
                &unavailable,
                allow_typo,
                &now,
            );
        }
        return Ok(index);
    }

    let mut row = Map::new();
    row.insert("schema_version".to_owned(), Value::from(1));
    row.insert("ambiguity_id".to_owned(), Value::String(ambiguity_id(&key)));
    row.insert("scope".to_owned(), observation.scope.clone());
    row.insert(
        "normalized_query".to_owned(),
        Value::String(observation.normalized_query.clone()),
    );
    row.insert(
        "original_query".to_owned(),
        Value::String(observation.query.clone()),
    );
    row.insert(
        "latest_query".to_owned(),
        Value::String(observation.query.clone()),
    );
    row.insert(
        "observed_tier".to_owned(),
        Value::from(observation.observed_tier),
    );
    row.insert(
        "ranked_candidates".to_owned(),
        Value::Array(observation.ranked_candidates.clone()),
    );
    row.insert(
        "origins".to_owned(),
        Value::Array(vec![observation.origin.clone()]),
    );
    row.insert(
        "origin_keys".to_owned(),
        Value::Array(vec![Value::String(origin_key)]),
    );
    row.insert("first_seen".to_owned(), Value::String(now.clone()));
    row.insert("last_seen".to_owned(), Value::String(now.clone()));
    row.insert("occurrence_count".to_owned(), Value::from(1));
    row.insert("status".to_owned(), Value::String("open".to_owned()));
    row.insert("resolved_entity_id".to_owned(), Value::Null);
    row.insert("resolved_at".to_owned(), Value::Null);
    let mut audit = Map::new();
    audit.insert("prior_choices".to_owned(), Value::Array(Vec::new()));
    row.insert("audit".to_owned(), Value::Object(audit));
    let allow_typo =
        super::review_policy::typo_scope_is_current(journal_root, &row, census, typo_enabled)?;
    let unavailable = choices.unavailable(&row).unwrap_or_default();
    super::review_policy::apply_ambiguity_review_policy(
        &mut row,
        census,
        &unavailable,
        allow_typo,
        &now,
    );
    let row = Value::Object(row);
    rows.push(row);
    Ok(rows.len() - 1)
}

/// Record or replace a resolved ambiguity choice.
pub fn record_ambiguity_choice(
    journal_root: &Path,
    choice: &AmbiguityChoiceRequest,
    eligible_entities: &[AmbiguityChoiceEntity],
) -> Result<Value, EntityWriteError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let selected = eligible_entities
        .iter()
        .find(|entity| entity.id == choice.entity_id)
        .ok_or_else(|| EntityWriteError::AmbiguityChoiceInvalid {
            entity_id: choice.entity_id.clone(),
            detail: "resolved entity choice is not present in the resolution scope".to_owned(),
        })?;
    if selected.blocked {
        return Err(EntityWriteError::AmbiguityChoiceInvalid {
            entity_id: choice.entity_id.clone(),
            detail: "resolved entity choice is hidden".to_owned(),
        });
    }
    let normalized_query = solstone_core_entity_matching::normalize_resolution_query(&choice.query);
    mutate_ambiguities(journal_root, |rows| {
        let scope_key = ambiguity_scope_key(&choice.scope)?;
        let row = rows
            .iter_mut()
            .find(|row| {
                row.get("normalized_query").and_then(Value::as_str)
                    == Some(normalized_query.as_str())
                    && row.get("scope").is_some_and(|scope| {
                        scope_key_for_row(scope).as_deref() == Some(&scope_key)
                    })
            })
            .ok_or_else(|| EntityWriteError::AmbiguityChoiceNotFound {
                scope_key: scope_key.clone(),
                normalized_query: normalized_query.clone(),
            })?;
        if row.get("scope") != Some(&choice.scope) {
            return Err(EntityWriteError::AmbiguityChoiceScopeMismatch {
                ambiguity_id: row
                    .get("ambiguity_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            });
        }
        let object = row.as_object_mut().expect("strict rows are objects");
        if super::review_policy::is_speaker_only(object) {
            let census = super::census::scan_identity_census(journal_root)
                .map_err(EntityWriteError::Read)?;
            if census
                .get_entity(&choice.entity_id)
                .is_some_and(|chosen| chosen.entity_type.as_deref() != Some("Person"))
            {
                return Err(EntityWriteError::AmbiguityChoiceInvalid {
                    entity_id: choice.entity_id.clone(),
                    detail: "only a person can be whose voice it is".to_owned(),
                });
            }
        }
        let now = ambiguity_now_iso();
        let previous_id = object
            .get("resolved_entity_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if object.get("status").and_then(Value::as_str) == Some("resolved")
            && previous_id
                .as_deref()
                .is_some_and(|id| id != choice.entity_id)
        {
            let previous_at = object
                .get("resolved_at")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let audit = object
                .get_mut("audit")
                .and_then(Value::as_object_mut)
                .ok_or_else(|| EntityWriteError::AmbiguityRowInvalid {
                    detail: "ambiguity row has invalid audit".to_owned(),
                })?;
            let priors = audit
                .get_mut("prior_choices")
                .and_then(Value::as_array_mut)
                .ok_or_else(|| EntityWriteError::AmbiguityRowInvalid {
                    detail: "ambiguity row has invalid audit.prior_choices".to_owned(),
                })?;
            let mut prior = Map::new();
            prior.insert(
                "resolved_entity_id".to_owned(),
                Value::String(previous_id.expect("checked")),
            );
            prior.insert("resolved_at".to_owned(), Value::String(previous_at));
            prior.insert("replaced_at".to_owned(), Value::String(now.clone()));
            if let Some(origin) = &choice.origin {
                prior.insert("replaced_by_origin".to_owned(), origin.clone());
            }
            priors.push(Value::Object(prior));
        }
        object.insert("status".to_owned(), Value::String("resolved".to_owned()));
        object.insert(
            "resolved_entity_id".to_owned(),
            Value::String(choice.entity_id.clone()),
        );
        object.insert("resolved_at".to_owned(), Value::String(now));
        if let Some(review) = object.get_mut("review").and_then(Value::as_object_mut) {
            review.insert("choice".to_owned(), Value::Null);
        }
        Ok(row.clone())
    })
}

/// Record the owner's "none of these" against one durable ambiguity row.
///
/// Returns the row when `ambiguity_id` names one, and `None` when it does not.
/// Only an `open` row is rewritten: a row already carrying `dismissed` is
/// returned untouched so a repeated dismissal is idempotent rather than an
/// error, and a `resolved` row is returned untouched so a dismissal can never
/// quietly drop a recorded choice — the caller decides what to say about a
/// status it did not expect.
///
/// There is no audit entry to write, unlike `record_ambiguity_choice`:
/// `audit.prior_choices` records a choice being *replaced*, and dismissing an
/// open row replaces nothing. A later resolution of a dismissed row therefore
/// still finds the audit trail it would have found anyway.
pub fn dismiss_ambiguity(
    journal_root: &Path,
    ambiguity_id: &str,
) -> Result<Option<Value>, EntityWriteError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let mut dismissed = None;
    mutate_ambiguities(journal_root, |rows| {
        let Some(row) = rows
            .iter_mut()
            .find(|row| row.get("ambiguity_id").and_then(Value::as_str) == Some(ambiguity_id))
        else {
            return Ok(Value::Null);
        };
        let object = row.as_object_mut().expect("strict rows are objects");
        if object.get("status").and_then(Value::as_str) == Some("open") {
            object.insert("status".to_owned(), Value::String("dismissed".to_owned()));
            object.insert(
                "dismissed_at".to_owned(),
                Value::String(ambiguity_now_iso()),
            );
        }
        dismissed = Some(row.clone());
        Ok(row.clone())
    })?;
    Ok(dismissed)
}

/// Who an import brought in under a name the owner had said "no" about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BroughtIn {
    pub normalized_query: String,
    /// The entity's id where it came from.
    pub source_entity_id: String,
    /// The entity it is here.
    pub entity_id: String,
}

/// Write each entry on its name's dismissed journal-wide row, so that a later
/// import of the same entity finds the one it became here.
pub fn record_brought_in(
    journal_root: &Path,
    entries: &[BroughtIn],
) -> Result<(), EntityWriteError> {
    if entries.is_empty() {
        return Ok(());
    }
    let _trust = hold_entity_trust_lock(journal_root)?;
    mutate_ambiguities(journal_root, |rows| {
        for entry in entries {
            let Some(row) = rows.iter_mut().find(|row| {
                super::ambiguity::is_dismissed_journal_name(row)
                    && row["normalized_query"] == entry.normalized_query.as_str()
            }) else {
                continue;
            };
            let object = row.as_object_mut().expect("strict rows are objects");
            let written =
                json!({"source_entity_id": entry.source_entity_id, "entity_id": entry.entity_id});
            let list = object
                .entry("brought_in")
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Some(list) = list.as_array_mut()
                && !list.contains(&written)
            {
                list.push(written);
            }
        }
        Ok(Value::Null)
    })?;
    Ok(())
}

fn classify_prepared_history_plan(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<Vec<(String, HistoryEvent, PreparedHistoryOutcome)>, EntityWriteError> {
    let mut planned = Vec::new();
    for PreparedHistoryEvent { staging_id, event } in
        read_prepared_history(journal_root, entity_dir)?
    {
        let current = read_entity_identity(journal_root, entity_dir)?;
        match classify_prepared_history(entity_dir, &event, current.as_ref())? {
            PreparedHistoryOutcome::RepairRequired => {
                return Err(EntityWriteError::ReconciliationRepairRequired {
                    entity_dir: entity_dir.to_owned(),
                    version_id: staging_id,
                });
            }
            outcome => planned.push((staging_id, event, outcome)),
        }
    }
    Ok(planned)
}

fn apply_prepared_history_plan(
    journal_root: &Path,
    entity_dir: &str,
    planned: Vec<(String, HistoryEvent, PreparedHistoryOutcome)>,
) -> Result<(), PreparedReconcileFailure> {
    #[cfg(test)]
    if FORCE_HISTORY_APPLY_FAILURE.with(Cell::get) {
        return Err(PreparedReconcileFailure {
            error: EntityWriteError::InvalidIdentity {
                identity_id: entity_dir.to_owned(),
                detail: "forced history apply failure".into(),
            },
            durable: false,
        });
    }
    for (done, (staging_id, event, outcome)) in planned.into_iter().enumerate() {
        let publishes = matches!(outcome, PreparedHistoryOutcome::Publish);
        match outcome {
            PreparedHistoryOutcome::Publish => {
                publish_staged_event(journal_root, entity_dir, &staging_id, event.value())
            }
            PreparedHistoryOutcome::Discard => {
                discard_staged_event(journal_root, entity_dir, &staging_id)
            }
            PreparedHistoryOutcome::RepairRequired => unreachable!("repair refused before start"),
        }
        .map_err(|error| PreparedReconcileFailure {
            // Its staged copy goes only once it's published.
            durable: done > 0
                || (publishes && matches!(error, EntityWriteError::PreparedEventRemoval(_))),
            error,
        })?;
    }
    Ok(())
}

pub fn reconcile_prepared_history(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<bool, EntityWriteError> {
    reconcile_prepared_history_reporting(journal_root, entity_dir).map_err(|f| f.error)
}

pub fn reconcile_prepared_history_reporting(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<bool, PreparedReconcileFailure> {
    match classify_prepared_history_plan(journal_root, entity_dir) {
        Ok(planned) => {
            if planned.is_empty() {
                return Ok(false);
            }
            apply_prepared_history_plan(journal_root, entity_dir, planned)?;
            Ok(true)
        }
        Err(EntityWriteError::ReconciliationRepairRequired { .. }) => {
            let mut modified = false;
            let events = match read_prepared_history(journal_root, entity_dir) {
                Ok(events) => events,
                Err(error) => {
                    return Err(PreparedReconcileFailure {
                        error: error.into(),
                        durable: modified,
                    });
                }
            };
            for PreparedHistoryEvent { staging_id, event } in events {
                let current = match read_entity_identity(journal_root, entity_dir) {
                    Ok(current) => current,
                    Err(error) => {
                        return Err(PreparedReconcileFailure {
                            error: error.into(),
                            durable: modified,
                        });
                    }
                };
                match classify_prepared_history(entity_dir, &event, current.as_ref()) {
                    Ok(PreparedHistoryOutcome::Publish) => {
                        if let Err(failure) = apply_prepared_history_plan(
                            journal_root,
                            entity_dir,
                            vec![(staging_id, event, PreparedHistoryOutcome::Publish)],
                        ) {
                            return Err(PreparedReconcileFailure {
                                error: failure.error,
                                durable: modified || failure.durable,
                            });
                        }
                        modified = true;
                    }
                    Ok(PreparedHistoryOutcome::Discard) => {
                        if let Err(failure) = apply_prepared_history_plan(
                            journal_root,
                            entity_dir,
                            vec![(staging_id, event, PreparedHistoryOutcome::Discard)],
                        ) {
                            return Err(PreparedReconcileFailure {
                                error: failure.error,
                                durable: modified || failure.durable,
                            });
                        }
                        modified = true;
                    }
                    Ok(PreparedHistoryOutcome::RepairRequired) => {
                        return Err(PreparedReconcileFailure {
                            error: EntityWriteError::ReconciliationRepairRequired {
                                entity_dir: entity_dir.to_owned(),
                                version_id: staging_id,
                            },
                            durable: modified,
                        });
                    }
                    Err(error) => {
                        return Err(PreparedReconcileFailure {
                            error: error.into(),
                            durable: modified,
                        });
                    }
                }
            }
            Ok(modified)
        }
        Err(error) => Err(PreparedReconcileFailure {
            error,
            durable: false,
        }),
    }
}

/// `identity` as a write leaves it: a stray principal flag is dropped
/// (`drop_stray_principal_flag`), and so is a label on the owner's own entity.
/// `prepare_identity_changes` and `publish_identity_change` apply the same
/// rule, so a prepared state and the written one stay equal.
fn identity_as_written(before: Option<&Value>, mut identity: Value) -> Value {
    super::lifecycle::drop_stray_principal_flag(before, &mut identity);
    super::label::drop_principal_label(&mut identity);
    identity
}

fn normalized_identity(identity_id: &str, identity: &Value) -> Result<Value, EntityWriteError> {
    let mut value = identity.clone();
    let Some(object) = value.as_object_mut() else {
        return Err(EntityWriteError::InvalidIdentity {
            identity_id: identity_id.to_owned(),
            detail: "identity is not an object".to_owned(),
        });
    };
    // The durable identity is addressed by `identity_id`; callers cannot use a
    // stale or omitted payload field to move it to another effective id.
    object.insert("id".to_owned(), Value::String(identity_id.to_owned()));
    Ok(value)
}

fn validate_operation(operation: Option<&EntityOperationContext>) -> Result<(), EntityWriteError> {
    if let Some(operation) = operation
        && !operation.metadata.is_object()
    {
        return Err(EntityWriteError::InvalidOperationContext {
            detail: "metadata must be an object".to_owned(),
        });
    }
    Ok(())
}

fn build_history_event(
    entity_dir: &str,
    before: Option<&IdentitySnapshot>,
    after: &Value,
    operation: Option<&EntityOperationContext>,
    journal_root: &Path,
    visible_history: Option<&[HistoryEvent]>,
) -> Result<Value, EntityWriteError> {
    let kind = operation
        .map(|context| context.kind.as_str())
        .unwrap_or(if before.is_some() { "update" } else { "create" });
    let mut maximum = 0_i128;
    if let Some(events) = visible_history {
        // The slice is valid only because the caller already reconciled under this same lock; this save reconciles again, which must be a no-op, then uses the slice.
        for event in events {
            maximum = maximum.max(event.sequence()?);
        }
    } else {
        for event in read_visible_history(journal_root, entity_dir)? {
            maximum = maximum.max(event.sequence()?);
        }
    }
    let sequence = maximum
        .checked_add(1)
        .ok_or_else(|| EntityWriteError::InvalidIdentity {
            identity_id: entity_dir.to_owned(),
            detail: "history sequence overflow".to_owned(),
        })?;
    let sequence = i64::try_from(sequence).map_err(|_| EntityWriteError::InvalidIdentity {
        identity_id: entity_dir.to_owned(),
        detail: "history sequence exceeds durable JSON integer range".to_owned(),
    })?;
    let mut event = Map::new();
    event.insert(
        "schema_version".to_owned(),
        Value::from(HISTORY_SCHEMA_VERSION),
    );
    event.insert("version_id".to_owned(), Value::String(next_version_id()));
    event.insert("seq".to_owned(), Value::from(sequence));
    event.insert("ts".to_owned(), Value::String(history_now_iso()));
    event.insert("entity_id".to_owned(), Value::String(entity_dir.to_owned()));
    event.insert("kind".to_owned(), Value::String(kind.to_owned()));
    event.insert(
        "caller".to_owned(),
        operation
            .map(|context| context.caller.clone())
            .unwrap_or(Value::Null),
    );
    event.insert(
        "actor".to_owned(),
        operation
            .map(|context| context.actor.clone())
            .unwrap_or(Value::Null),
    );
    event.insert(
        "identity_before".to_owned(),
        before
            .map(|snapshot| snapshot.value().clone())
            .unwrap_or(Value::Null),
    );
    event.insert("identity_after".to_owned(), after.clone());
    event.insert(
        "operation".to_owned(),
        operation
            .map(|context| context.metadata.clone())
            .unwrap_or_else(|| Value::Object(Map::new())),
    );
    Ok(Value::Object(event))
}

fn stage_event(
    journal_root: &Path,
    entity_dir: &str,
    version_id: &str,
    event: &Value,
) -> Result<(), EntityWriteError> {
    let path = prepared_dir(journal_root, entity_dir)?.join(version_id);
    if path_lexists(&path)? {
        return Err(EntityWriteError::PreparedStageCollision {
            entity_dir: entity_dir.to_owned(),
            version_id: version_id.to_owned(),
        });
    }
    publish_staged_dir(
        &path,
        StagedDirOptions {
            directory_mode: Some(0o700),
        },
        |staging| {
            write_json(staging.join("event.json"), event, history_json_options())
                .map_err(io::Error::other)
        },
    )
    .map_err(EntityWriteError::PreparedStage)
}

fn publish_staged_event(
    journal_root: &Path,
    entity_dir: &str,
    version_id: &str,
    event: &Value,
) -> Result<(), EntityWriteError> {
    let event_object = HistoryEvent::from_value(
        event.clone(),
        &prepared_dir(journal_root, entity_dir)?
            .join(version_id)
            .join("event.json"),
    )?;
    let sequence = event_object.sequence()?;
    let event_version_id = event_object.version_id()?;
    let visible_path = events_dir(journal_root, entity_dir)?
        .join(format!("{sequence:020}-{event_version_id}.json"));
    let existing = if path_lexists(&visible_path)? {
        Some(HistoryEvent::from_value(
            read_json(&visible_path, Value::Null, MalformedPolicy::Raise)?,
            &visible_path,
        )?)
    } else {
        None
    };
    guard_visible_event_collision(entity_dir, &event_object, existing.as_ref())?;
    if existing.is_none() {
        write_json(&visible_path, event, history_json_options())
            .map_err(EntityWriteError::VisibleEventWrite)?;
    }
    discard_staged_event(journal_root, entity_dir, version_id)
}

#[expect(
    clippy::disallowed_methods,
    reason = "system internal: discards a staged history event once it is published"
)]
fn discard_staged_event(
    journal_root: &Path,
    entity_dir: &str,
    version_id: &str,
) -> Result<(), EntityWriteError> {
    remove_dir_all(
        journal_root,
        &format!("entities/{entity_dir}/history/prepared/{version_id}"),
    )
    .map_err(EntityWriteError::PreparedEventRemoval)
}

pub(super) fn mutate_ambiguities<F>(
    journal_root: &Path,
    mutate: F,
) -> Result<Value, EntityWriteError>
where
    F: FnOnce(&mut Vec<Value>) -> Result<Value, EntityWriteError>,
{
    mutate_ambiguities_checked(journal_root, &|| Ok(()), mutate)
}

fn mutate_ambiguities_checked<F, T>(
    journal_root: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
    mutate: F,
) -> Result<T, EntityWriteError>
where
    F: FnOnce(&mut Vec<Value>) -> Result<T, EntityWriteError>,
{
    let path = ambiguities_path(journal_root)?;
    let _lock = hold_lock(
        &path,
        LockOptions {
            mode: Some(0o600),
            ..LockOptions::default()
        },
    )
    .map_err(EntityWriteError::AmbiguityLock)?;
    let mut rows = super::ambiguity::read_ambiguities(journal_root, MalformedPolicy::Raise)?;
    checkpoint().map_err(EntityWriteError::PublicationRefused)?;
    let result = mutate(&mut rows)?;
    let contents = ambiguity_contents(&rows)?;
    checkpoint().map_err(EntityWriteError::PublicationRefused)?;
    write_ambiguity_contents(&path, &contents)?;
    Ok(result)
}

/// Write every row, under a lock the caller holds.
pub(super) fn write_ambiguity_rows(path: &Path, rows: &[Value]) -> Result<(), EntityWriteError> {
    write_ambiguity_contents(path, &ambiguity_contents(rows)?)
}

/// The rows as the file holds them, once each one is valid.
fn ambiguity_contents(rows: &[Value]) -> Result<String, EntityWriteError> {
    for row in rows {
        let object = row.as_object().expect("strict reader returns objects");
        validate_row(object).map_err(|detail| EntityWriteError::AmbiguityRowInvalid {
            detail: format!("invalid ambiguity row: {detail}"),
        })?;
    }
    serialize_ambiguity_rows(rows).map_err(EntityWriteError::AmbiguityWrite)
}

fn write_ambiguity_contents(path: &Path, contents: &str) -> Result<(), EntityWriteError> {
    #[cfg(any(test, feature = "test-hooks"))]
    super::test_counters::test_instrumentation::increment_ambiguity_rewrite();
    write_text(path, contents, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(EntityWriteError::AmbiguityWrite)
}

/// Safely remove any obsolete `entities/.identity-map-cache.json` left by an
/// older build without creating `entities/` when absent.
#[expect(
    clippy::disallowed_methods,
    reason = "system internal: retire obsolete derived identity-map cache file"
)]
pub fn retire_obsolete_identity_map_cache(journal_root: &Path) -> Result<(), EntityWriteError> {
    if remove_file(journal_root, "entities/.identity-map-cache.json")
        .map_err(EntityWriteError::CacheRemovalAfterCommit)?
        == Removed::Unlinked
    {
        sync_dir(journal_root, "entities").map_err(EntityWriteError::CacheRemovalAfterCommit)?;
    }
    Ok(())
}

/// Retire any obsolete identity-map cache and enqueue an entity-search update
/// after a durable entity change. Search is still notified even if retiring
/// the obsolete cache fails.
pub fn notify_entity_change(journal_root: &Path) -> Result<(), EntityWriteError> {
    let cache_result = retire_obsolete_identity_map_cache(journal_root);
    let search_result = solstone_core_indexer_todo::enqueue_token(
        journal_root,
        solstone_core_indexer_todo::Token::EntitySearch,
    )
    .map_err(EntityWriteError::SearchUpdateAfterCommit);
    if cache_result.is_err()
        && let Err(ref search_error) = search_result
    {
        log::warn!(
            "entity post-change notification also failed to queue search update: {search_error}"
        );
    }
    cache_result?;
    search_result
}

fn identity_json_options() -> JsonWriteOptions {
    JsonWriteOptions {
        mode: Some(0o600),
        indent: Some(2),
        sort_keys: false,
    }
}

pub(super) fn write_identity_snapshot(
    path: &Path,
    identity: &Value,
) -> Result<(), AtomicWriteError> {
    #[cfg(test)]
    if FORCE_IDENTITY_WRITE_FAILURE.with(Cell::get) {
        return Err(AtomicWriteError::Io {
            path: path.to_path_buf(),
            source: io::Error::other("forced identity write failure"),
        });
    }
    write_json(path, identity, identity_json_options())
}

#[cfg(test)]
pub(crate) fn set_forced_identity_write_failure(enabled: bool) {
    FORCE_IDENTITY_WRITE_FAILURE.with(|value| value.set(enabled));
}

#[cfg(test)]
pub(crate) fn set_forced_history_apply_failure(enabled: bool) {
    FORCE_HISTORY_APPLY_FAILURE.with(|value| value.set(enabled));
}

fn history_json_options() -> JsonWriteOptions {
    JsonWriteOptions {
        mode: Some(0o600),
        indent: Some(2),
        sort_keys: true,
    }
}

#[cfg(test)]
pub(crate) fn write_history_event_json_for_test(
    path: &Path,
    event: &Value,
) -> Result<(), AtomicWriteError> {
    write_json(path, event, history_json_options())
}

fn history_now_iso() -> String {
    format_history_ts(Timestamp::now())
}

fn format_history_ts(now: Timestamp) -> String {
    if now.subsec_microsecond() == 0 {
        utc_z(now, Precision::Secs)
    } else {
        utc_z(now, Precision::Micros)
    }
}

pub(crate) fn ambiguity_now_iso() -> String {
    format_ambiguity_ts(Timestamp::now())
}

fn format_ambiguity_ts(now: Timestamp) -> String {
    utc_z(now, Precision::Secs)
}

fn next_version_id() -> String {
    let sequence = VERSION_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "vh_{:x}",
        md5::compute(format!("{}:{nanos}:{sequence}", std::process::id()))
    )
}

fn ambiguity_scope_key(scope: &Value) -> Result<String, EntityWriteError> {
    scope_key_for_row(scope).ok_or_else(|| EntityWriteError::AmbiguityRowInvalid {
        detail: "invalid ambiguity scope".to_owned(),
    })
}

fn scope_key_for_row(scope: &Value) -> Option<String> {
    let object = scope.as_object()?;
    match object.get("kind").and_then(Value::as_str) {
        Some("journal") if object.get("facet").is_none_or(Value::is_null) => {
            Some("journal".to_owned())
        }
        Some("facet") => object
            .get("facet")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(|facet| format!("facet:{facet}")),
        _ => None,
    }
}

pub(super) fn origin_key(origin: &Value) -> Result<String, EntityWriteError> {
    let mut origin = origin.clone();
    sort_json_keys(&mut origin);
    serialize_value(&origin, AsciiCompactFormatter).map_err(|error| {
        EntityWriteError::AmbiguityRowInvalid {
            detail: format!("cannot serialize ambiguity origin: {error}"),
        }
    })
}

pub(super) fn serialize_ambiguity_rows(rows: &[Value]) -> Result<String, AtomicWriteError> {
    let mut contents = String::new();
    for row in rows {
        let line =
            serialize_value(row, PythonFormatter).map_err(|source| AtomicWriteError::Io {
                path: PathBuf::from("entities/ambiguities.jsonl"),
                source: io::Error::new(io::ErrorKind::InvalidData, source),
            })?;
        contents.push_str(&line);
        contents.push('\n');
    }
    Ok(contents)
}

fn serialize_value<F: serde_json::ser::Formatter>(
    value: &Value,
    formatter: F,
) -> Result<String, serde_json::Error> {
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, formatter);
    value.serialize(&mut serializer)?;
    Ok(String::from_utf8(bytes).expect("JSON serializer emits UTF-8"))
}

fn sort_json_keys(value: &mut Value) {
    match value {
        Value::Object(object) => {
            let mut sorted = std::collections::BTreeMap::new();
            for (key, mut child) in std::mem::take(object) {
                sort_json_keys(&mut child);
                sorted.insert(key, child);
            }
            *object = sorted.into_iter().collect();
        }
        Value::Array(values) => values.iter_mut().for_each(sort_json_keys),
        _ => {}
    }
}

struct PythonFormatter;

impl serde_json::ser::Formatter for PythonFormatter {
    fn begin_array_value<W: ?Sized + io::Write>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()> {
        if first {
            Ok(())
        } else {
            writer.write_all(b", ")
        }
    }

    fn begin_object_key<W: ?Sized + io::Write>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> io::Result<()> {
        if first {
            Ok(())
        } else {
            writer.write_all(b", ")
        }
    }

    fn begin_object_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        writer.write_all(b": ")
    }
}

struct AsciiCompactFormatter;

impl serde_json::ser::Formatter for AsciiCompactFormatter {
    fn write_string_fragment<W: ?Sized + io::Write>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        for character in fragment.chars() {
            if character.is_ascii() {
                writer.write_all(&[character as u8])?;
            } else {
                write_ascii_escape(writer, character)?;
            }
        }
        Ok(())
    }
}

fn write_ascii_escape<W: ?Sized + io::Write>(writer: &mut W, character: char) -> io::Result<()> {
    let mut write_unit = |unit: u16| write!(writer, "\\u{unit:04x}");
    let value = character as u32;
    if value <= 0xFFFF {
        write_unit(value as u16)
    } else {
        let scalar = value - 0x1_0000;
        write_unit((0xD800 + (scalar >> 10)) as u16)?;
        write_unit((0xDC00 + (scalar & 0x3FF)) as u16)
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::{format_ambiguity_ts, format_history_ts};

    #[test]
    fn an_old_review_cannot_publish_an_unsupported_type() {
        let dir = tempfile::tempdir().unwrap();
        let plan = super::PreparedIdentityChange {
            entity_id: "sage".into(),
            entity_dir: "sage".into(),
            before: None,
            after: serde_json::json!({"id":"sage","type":"Organization","name":"Sage"}),
        };
        assert!(
            super::publish_identity_change(
                dir.path(),
                &plan,
                true,
                || panic!("started"),
                || panic!("published")
            )
            .is_err()
        );
        assert!(!dir.path().join("entities/sage/entity.json").exists());
    }

    #[test]
    fn timestamp_formatters_match_the_entity_store_oracle() {
        let zero = "2026-08-05T00:32:02Z".parse::<Timestamp>().unwrap();
        let fractional = "2026-08-05T00:32:02.582506Z".parse::<Timestamp>().unwrap();

        assert_eq!(format_history_ts(zero), "2026-08-05T00:32:02Z");
        assert_eq!(format_history_ts(fractional), "2026-08-05T00:32:02.582506Z");
        assert_eq!(format_ambiguity_ts(fractional), "2026-08-05T00:32:02Z");
    }
}

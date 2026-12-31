// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner-facing journal entity lifecycle operations.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_journal_io::remove_dir_all;
use solstone_core_time::{Precision, utc_z};

use crate::{EntityTrustLockError, hold_entity_trust_lock};

use super::error::EntityStoreError;
use super::history::{guard_restore_does_not_cross_merge, read_visible_history};
use super::identity::{IdentitySnapshot, read_entity_identity};
use super::map::{read_identity_group_map, read_identity_map};
use super::write::{
    EntityOperationContext, EntityOperationKind, EntityWriteError, notify_entity_change,
    save_entity_identity,
};

/// The entity an owner acts on: its id and, from a page, the folder the page
/// showed it in. A folder can be named like another entity's id, so a page
/// gives both, and the id counts only while it resolves to that folder. An id
/// alone is whoever has it now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChosenEntity<'a> {
    pub id: &'a str,
    pub folder: Option<&'a str>,
}

impl<'a> From<&'a str> for ChosenEntity<'a> {
    fn from(id: &'a str) -> Self {
        Self { id, folder: None }
    }
}

impl<'a> From<&'a String> for ChosenEntity<'a> {
    fn from(id: &'a String) -> Self {
        id.as_str().into()
    }
}

impl ChosenEntity<'_> {
    /// Its folder, from `resolved`, a read of the whole identity map.
    /// `EntityNotFound` when it isn't in the journal any more, and
    /// `EntityChanged` when its folder holds an entity but the id isn't that
    /// one's now.
    pub fn dir_in(
        &self,
        journal_root: &Path,
        resolved: &HashMap<String, String>,
    ) -> Result<String, EntityLifecycleError> {
        let entity_id = self.id.to_owned();
        let live = resolved.get(self.id);
        match self.folder {
            None => live
                .cloned()
                .ok_or(EntityLifecycleError::EntityNotFound { entity_id }),
            Some(folder) if live.is_some_and(|live| live == folder) => Ok(folder.to_owned()),
            Some(folder) => Err(match read_entity_identity(journal_root, folder)? {
                Some(_) => EntityLifecycleError::EntityChanged { entity_id },
                None => EntityLifecycleError::EntityNotFound { entity_id },
            }),
        }
    }
}

/// Failure while running an owner-facing entity lifecycle operation.
#[derive(Debug)]
pub enum EntityLifecycleError {
    TrustLock(EntityTrustLockError),
    Store(EntityStoreError),
    Write(EntityWriteError),
    EntityNotFound {
        entity_id: String,
    },
    /// The folder the owner was shown holds an entity, but not (or no longer)
    /// the one with this id.
    EntityChanged {
        entity_id: String,
    },
    EntityAlreadyExists {
        entity_id: String,
    },
    EntityNotBlocked {
        entity_id: String,
    },
    RestoreWhileHidden {
        entity_id: String,
    },
    HistoryVersionNotFound {
        entity_id: String,
        version_id: String,
    },
    RestoreTargetsRecordedMerge,
    RestoreNameChanged,
    RestoreCrossesRecordedMerge,
    InvalidEntityType,
    RestoreSnapshotNotObject {
        entity_id: String,
        version_id: String,
    },
    RestoreSnapshotIdentityMismatch {
        entity_id: String,
        version_id: String,
        snapshot_id: Option<String>,
    },
    RestoreWouldCreateSecondPrincipal {
        entity_id: String,
        existing_entity_id: String,
    },
    /// The owner's own entity can't be given another type.
    PrincipalStaysPerson,
}

impl fmt::Display for EntityLifecycleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Store(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::EntityNotFound { entity_id } => {
                write!(formatter, "entity not found: {entity_id}")
            }
            Self::EntityChanged { entity_id } => {
                write!(formatter, "entity changed: {entity_id}")
            }
            Self::EntityAlreadyExists { entity_id } => {
                write!(formatter, "entity already exists: {entity_id}")
            }
            Self::EntityNotBlocked { entity_id } => {
                write!(formatter, "entity is not hidden: {entity_id}")
            }
            Self::RestoreWhileHidden { entity_id } => {
                write!(formatter, "entity is hidden: {entity_id}")
            }
            Self::HistoryVersionNotFound {
                entity_id,
                version_id,
            } => write!(
                formatter,
                "history version not found for {entity_id}: {version_id}"
            ),
            Self::RestoreNameChanged => {
                formatter.write_str("a later name or alias change blocks undo")
            }
            Self::RestoreTargetsRecordedMerge => formatter
                .write_str("that version is a merge, and a merge can't be restored or undone"),
            Self::RestoreCrossesRecordedMerge => formatter
                .write_str("that version is from before a merge, and a merge can't be undone"),
            Self::InvalidEntityType => formatter.write_str("unsupported entity type"),
            Self::PrincipalStaysPerson => {
                formatter.write_str("the owner's own entity is always a person")
            }
            Self::RestoreSnapshotNotObject {
                entity_id,
                version_id,
            } => write!(
                formatter,
                "restore snapshot is not an object for {entity_id}: {version_id}"
            ),
            Self::RestoreSnapshotIdentityMismatch {
                entity_id,
                version_id,
                snapshot_id,
            } => write!(
                formatter,
                "restore snapshot identity mismatch for {entity_id} at {version_id}: {}",
                snapshot_id.as_deref().unwrap_or("<missing>")
            ),
            Self::RestoreWouldCreateSecondPrincipal {
                entity_id,
                existing_entity_id,
            } => write!(
                formatter,
                "restoring {entity_id} would create a second principal alongside {existing_entity_id}"
            ),
        }
    }
}

impl Error for EntityLifecycleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TrustLock(error) => Some(error),
            Self::Store(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::EntityNotFound { .. }
            | Self::EntityChanged { .. }
            | Self::EntityAlreadyExists { .. }
            | Self::EntityNotBlocked { .. }
            | Self::RestoreWhileHidden { .. }
            | Self::HistoryVersionNotFound { .. }
            | Self::RestoreNameChanged
            | Self::RestoreTargetsRecordedMerge
            | Self::RestoreCrossesRecordedMerge
            | Self::InvalidEntityType
            | Self::PrincipalStaysPerson
            | Self::RestoreSnapshotNotObject { .. }
            | Self::RestoreSnapshotIdentityMismatch { .. }
            | Self::RestoreWouldCreateSecondPrincipal { .. } => None,
        }
    }
}

impl From<EntityTrustLockError> for EntityLifecycleError {
    fn from(error: EntityTrustLockError) -> Self {
        Self::TrustLock(error)
    }
}

impl From<EntityStoreError> for EntityLifecycleError {
    fn from(error: EntityStoreError) -> Self {
        Self::Store(error)
    }
}

impl From<EntityWriteError> for EntityLifecycleError {
    fn from(error: EntityWriteError) -> Self {
        Self::Write(error)
    }
}

/// Whether an identity is the journal's principal: marked `is_principal: true`
/// and of type `Person`. A flag on any other type, or any value other than
/// JSON `true`, names no one.
pub fn identity_is_principal(identity: &Value) -> bool {
    identity.get("is_principal") == Some(&Value::Bool(true))
        && identity.get("type").and_then(Value::as_str) == Some("Person")
}

/// Remove an `is_principal` that names no one: anything but `true` on a
/// `Person`. For a write, `before` is the identity it replaces, and a flag
/// does not survive a change of type in either direction. Every identity read
/// applies this with no `before`, and every identity write with one, so a flag
/// left at rest on another type is never seen and is dropped when the entity
/// is next written. Returns whether a set flag (any truthy value) was removed.
pub(crate) fn drop_stray_principal_flag(before: Option<&Value>, identity: &mut Value) -> bool {
    let Some(object) = identity.as_object_mut() else {
        return false;
    };
    let Some(flag) = object.get("is_principal") else {
        return false;
    };
    let is_person = |value: Option<&Value>| value.and_then(Value::as_str) == Some("Person");
    let keeps = flag == &Value::Bool(true)
        && is_person(object.get("type"))
        && before.is_none_or(|before| is_person(before.get("type")));
    if keeps {
        return false;
    }
    object
        .remove("is_principal")
        .is_some_and(|flag| value_is_truthy(&flag))
}

/// Every live entity marked as the principal, with its folder, in folder
/// order. Each identity carries its effective id in `id`.
fn principal_identities(journal_root: &Path) -> Result<Vec<(String, Value)>, EntityStoreError> {
    let mut found = Vec::new();
    for (entity_dir, entity) in super::journal_entities::live_journal_entities(journal_root)? {
        if identity_is_principal(&entity.value) {
            found.push((entity_dir, entity.value));
        }
    }
    found.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(found)
}

/// The journal's principal and the folder that holds it: the one live,
/// unblocked `Person` marked as the principal, as speaker admission resolves
/// it. With none, or with more than one, no one is the principal.
pub fn journal_principal_entry(
    journal_root: &Path,
) -> Result<Option<(String, Value)>, EntityStoreError> {
    let live = super::journal_entities::live_journal_entities(journal_root)?;
    Ok(
        principal_from_live_entities(&live)
            .map(|(dir, entity)| (dir.clone(), entity.value.clone())),
    )
}

/// Resolve the same unique, unblocked principal in an already enumerated journal.
pub fn principal_from_live_entities(
    live: &[(String, super::JournalEntity)],
) -> Option<&(String, super::JournalEntity)> {
    let mut principals = live
        .iter()
        .filter(|(_, entity)| entity.is_principal() && !entity.is_blocked());
    let first = principals.next()?;
    principals.next().is_none().then_some(first)
}

/// The journal's principal identity, as [`journal_principal_entry`] resolves it.
pub fn read_journal_principal(journal_root: &Path) -> Result<Option<Value>, EntityLifecycleError> {
    Ok(journal_principal_entry(journal_root)?.map(|(_, identity)| identity))
}

/// Whether any live `Person` is marked as the principal, blocked or not, so
/// that no second one is marked beside it.
pub fn has_journal_principal(journal_root: &Path) -> Result<bool, EntityLifecycleError> {
    Ok(!principal_identities(journal_root)?.is_empty())
}

/// Mark the one person named as the owner as the journal's principal, when
/// the journal has none yet.
///
/// Journals started before entity creation marked the owner hold a person
/// with the owner's configured name and no principal. This adopts that person
/// only when exactly one admissible person matches the preferred name, full
/// name or an alias; with none or several it changes nothing. Returns the
/// adopted entity's id.
pub fn adopt_configured_principal(
    journal_root: &Path,
) -> Result<Option<String>, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    if has_journal_principal(journal_root)? {
        return Ok(None);
    }
    let names = super::create::journal_identity_names(journal_root);
    if names.is_empty() {
        return Ok(None);
    }
    let mut matches = super::journal_entities::load_all_journal_entities(journal_root)?
        .into_iter()
        .filter(super::journal_entities::is_admissible_person)
        .filter(|entity| {
            let name = entity
                .value
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let aka = entity
                .value
                .get("aka")
                .and_then(Value::as_array)
                .map(|aka| {
                    aka.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                });
            super::derived::entity_matches_identity_name(name, aka.as_deref(), &names)
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Ok(None);
    }
    let entity = matches.remove(0);
    let mut identity = entity.value;
    let object = identity
        .as_object_mut()
        .expect("identity reader returns an object");
    object.insert("is_principal".to_owned(), Value::Bool(true));
    save_entity_identity(
        journal_root,
        &entity.id,
        &identity,
        Some(&update_operation()),
    )?;
    Ok(Some(entity.id))
}

/// Clear a blocked entity's flag and record an update history event.
pub fn unblock_journal_entity(
    journal_root: &Path,
    entity_id: &str,
) -> Result<Value, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let entity_dir = resolve_entity_dir(journal_root, entity_id)?;
    let identity = read_entity_identity(journal_root, &entity_dir)?
        .expect("resolved identity-map directory contains an identity");
    if !entity_is_hidden(identity.value()) {
        return Err(EntityLifecycleError::EntityNotBlocked {
            entity_id: entity_id.to_owned(),
        });
    }

    let mut identity = identity.value().clone();
    let object = identity
        .as_object_mut()
        .expect("identity reader returns an object");
    object.remove("blocked");
    object.insert("updated_at".to_owned(), Value::String(now_iso()));
    let operation = update_operation();
    let saved = save_entity_identity(journal_root, entity_id, &identity, Some(&operation))?;
    Ok(saved
        .event
        .expect("an explicit operation always produces a history event"))
}

/// Remove one resolved entity directory and notify post-change observers.
#[expect(
    clippy::disallowed_methods,
    reason = "owner removal recorded by its caller: the entity delete records the entity when its held delete settles as deleted"
)]
pub fn delete_entity_directory(
    journal_root: &Path,
    entity_id: &str,
) -> Result<(), EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let entity_dir = resolve_entity_dir(journal_root, entity_id)?;
    remove_dir_all(journal_root, &format!("entities/{entity_dir}"))
        .map_err(EntityStoreError::from)?;
    notify_entity_change(journal_root)?;
    Ok(())
}

/// Put an entity back to an earlier version from its own history, as the owner asks.
pub fn restore_journal_entity_version<'a>(
    journal_root: &Path,
    entity: impl Into<ChosenEntity<'a>>,
    version_id: &str,
    caller: Option<Value>,
) -> Result<Value, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let entity = entity.into();
    let entity_id = entity.id;
    let entity_dir = resolve_entity_dir(journal_root, entity)?;
    let current = read_entity_identity(journal_root, &entity_dir)?
        .expect("resolved identity-map directory contains an identity");
    if entity_is_hidden(current.value()) {
        return Err(EntityLifecycleError::RestoreWhileHidden {
            entity_id: entity_id.to_owned(),
        });
    }
    let events = read_visible_history(journal_root, &entity_dir)?;
    let target = events
        .iter()
        .find(|event| event.value().get("version_id").and_then(Value::as_str) == Some(version_id))
        .ok_or_else(|| EntityLifecycleError::HistoryVersionNotFound {
            entity_id: entity_id.to_owned(),
            version_id: version_id.to_owned(),
        })?;
    guard_restore_does_not_cross_merge(target, &events).map_err(map_restore_guard_error)?;

    let snapshot = target.value().get("identity_after").cloned();
    let Some(snapshot) = snapshot.filter(Value::is_object) else {
        return Err(EntityLifecycleError::RestoreSnapshotNotObject {
            entity_id: entity_id.to_owned(),
            version_id: version_id.to_owned(),
        });
    };
    let snapshot_id = snapshot
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if snapshot_id.as_deref() != Some(entity_id) {
        return Err(EntityLifecycleError::RestoreSnapshotIdentityMismatch {
            entity_id: entity_id.to_owned(),
            version_id: version_id.to_owned(),
            snapshot_id,
        });
    }
    let mut snapshot = snapshot;
    // An older version of the owner's own entity can be from before it was
    // theirs, or of another type. Restoring it doesn't stop it being theirs.
    let is_principal = identity_is_principal(current.value());
    if is_principal && let Some(object) = snapshot.as_object_mut() {
        object.insert("type".to_owned(), Value::String("Person".to_owned()));
        object.insert("is_principal".to_owned(), Value::Bool(true));
    }
    if snapshot.get("type") != current.value().get("type")
        && !snapshot
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|t| crate::ENTITY_TYPES.contains(&t))
    {
        return Err(EntityLifecycleError::InvalidEntityType);
    }
    if !is_principal && identity_is_principal(&snapshot) {
        guard_restore_principal(journal_root, entity_id)?;
    }

    snapshot
        .as_object_mut()
        .expect("identity reader returns an object")
        .remove("blocked");
    super::label::keep_owner_label(current.value(), &mut snapshot);

    let operation = EntityOperationContext {
        kind: EntityOperationKind::Restore,
        caller: caller.unwrap_or(Value::Null),
        actor: Value::Null,
        metadata: json!({"restored_version_id": version_id}),
    };
    let saved = super::write::save_restored_entity_identity(
        journal_root,
        entity_id,
        &snapshot,
        &operation,
    )?;
    Ok(saved
        .event
        .expect("an explicit restore operation always produces a history event"))
}

/// Restore only the name and aliases after checking the expected names under the entity trust lock.
pub fn restore_identity_snapshot(
    journal_root: &Path,
    entity_id: &str,
    snapshot: &Value,
    expected_after: &Value,
    accepted_version: &str,
    metadata: Value,
) -> Result<Value, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let entity_dir = resolve_entity_dir(journal_root, entity_id)?;
    let current = read_entity_identity(journal_root, &entity_dir)?
        .expect("resolved identity-map directory contains an identity");

    let events = read_visible_history(journal_root, &entity_dir)?;
    // A completed restore is replayable even if publishing the queue receipt failed.
    let suggestion = metadata.get("suggestion_id");
    if events.iter().any(|event| {
        event.value().get("operation").is_some_and(|op| {
            op.get("suggestion_id") == suggestion
                && op.get("suggestion_undo") == Some(&Value::Bool(true))
        })
    }) {
        return Ok(events
            .iter()
            .find(|event| {
                event.value().get("operation").is_some_and(|op| {
                    op.get("suggestion_id") == suggestion
                        && op.get("suggestion_undo") == Some(&Value::Bool(true))
                })
            })
            .expect("found undo")
            .value()
            .clone());
    }
    if entity_is_hidden(current.value()) {
        return Err(EntityLifecycleError::RestoreWhileHidden {
            entity_id: entity_id.to_owned(),
        });
    }

    if !name_restore_matches(current.value(), &events, expected_after, accepted_version) {
        return Err(EntityLifecycleError::RestoreNameChanged);
    }

    let Some(snapshot_obj) = snapshot.as_object() else {
        return Err(EntityLifecycleError::RestoreSnapshotNotObject {
            entity_id: entity_id.to_owned(),
            version_id: String::new(),
        });
    };
    let snapshot_id = snapshot_obj
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if snapshot_id.as_deref() != Some(entity_id) {
        return Err(EntityLifecycleError::RestoreSnapshotIdentityMismatch {
            entity_id: entity_id.to_owned(),
            version_id: String::new(),
            snapshot_id,
        });
    }
    let mut restored = current.value().clone();
    let object = restored.as_object_mut().expect("identity object");
    for field in ["name", "aka"] {
        match snapshot.get(field) {
            Some(value) => {
                object.insert(field.to_owned(), value.clone());
            }
            None => {
                object.remove(field);
            }
        }
    }

    let operation = EntityOperationContext {
        kind: EntityOperationKind::Restore,
        caller: Value::Null,
        actor: Value::Null,
        metadata,
    };
    let saved = save_entity_identity(journal_root, entity_id, &restored, Some(&operation))?;
    Ok(saved
        .event
        .expect("an explicit restore operation always produces a history event"))
}

/// The folder `entity` resolves to. Reads every identity in the journal (see
/// [`read_identity_map`]): a caller with many reads the map once and asks
/// [`ChosenEntity::dir_in`].
pub fn resolve_entity_dir<'a>(
    journal_root: &Path,
    entity: impl Into<ChosenEntity<'a>>,
) -> Result<String, EntityLifecycleError> {
    entity
        .into()
        .dir_in(journal_root, &read_identity_map(journal_root)?.resolved)
}

fn guard_restore_principal(
    journal_root: &Path,
    entity_id: &str,
) -> Result<(), EntityLifecycleError> {
    for entity_dir in read_identity_group_map(journal_root)?
        .groups
        .into_values()
        .flatten()
    {
        let Some(identity) = read_entity_identity(journal_root, &entity_dir)? else {
            continue;
        };
        if identity.entity_id() != entity_id && identity_is_principal(identity.value()) {
            return Err(EntityLifecycleError::RestoreWouldCreateSecondPrincipal {
                entity_id: entity_id.to_owned(),
                existing_entity_id: identity.entity_id().to_owned(),
            });
        }
    }
    Ok(())
}

fn map_restore_guard_error(error: EntityStoreError) -> EntityLifecycleError {
    match error {
        EntityStoreError::RestoreTargetsRecordedMerge => {
            EntityLifecycleError::RestoreTargetsRecordedMerge
        }
        EntityStoreError::RestoreCrossesRecordedMerge => {
            EntityLifecycleError::RestoreCrossesRecordedMerge
        }
        other => EntityLifecycleError::Store(other),
    }
}

pub(super) fn update_operation() -> EntityOperationContext {
    EntityOperationContext {
        kind: EntityOperationKind::Update,
        caller: Value::Null,
        actor: Value::Null,
        metadata: json!({}),
    }
}

pub(super) fn now_iso() -> String {
    utc_z(Timestamp::now(), Precision::Micros)
}

pub fn entity_is_hidden(identity: &Value) -> bool {
    identity.get("blocked").is_some_and(value_is_truthy)
}

pub fn entity_is_hide_protected(identity: &IdentitySnapshot) -> bool {
    identity
        .value()
        .get("is_principal")
        .is_some_and(value_is_truthy)
        || identity.had_stray_principal_flag()
}

pub(crate) fn value_is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn name_restore_matches(
    current: &Value,
    events: &[super::history::HistoryEvent],
    expected: &Value,
    version: &str,
) -> bool {
    let same_names = |left: &Value, right: &Value| {
        left.get("name") == right.get("name") && left.get("aka") == right.get("aka")
    };
    let Some(accepted) = events
        .iter()
        .position(|event| event.value().get("version_id").and_then(Value::as_str) == Some(version))
    else {
        return false;
    };
    !entity_is_hidden(current)
        && same_names(current, expected)
        && !events[accepted + 1..].iter().any(|event| {
            let value = event.value();
            super::history::is_recorded_merge(event)
                || value
                    .get("identity_before")
                    .zip(value.get("identity_after"))
                    .is_some_and(|(before, after)| !same_names(before, after))
                || value
                    .get("operation")
                    .and_then(|operation| operation.get("owner_answer"))
                    == Some(&Value::Bool(true))
        })
}

/// Whether the exact name inverse is still available, using the same history guard as restore.
pub fn identity_name_restore_allowed(
    root: &Path,
    entity: &str,
    expected: &Value,
    version: &str,
) -> Result<bool, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(root)?;
    let directory = resolve_entity_dir(root, entity)?;
    let Some(current) = read_entity_identity(root, &directory)? else {
        return Ok(false);
    };
    let events = read_visible_history(root, &directory)?;
    Ok(name_restore_matches(
        current.value(),
        &events,
        expected,
        version,
    ))
}

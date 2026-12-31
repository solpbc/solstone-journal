// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An entity's label: a short everyday word for who or what it is.
//!
//! The owner or the journal writes it. The journal never replaces a label the
//! owner wrote. Clearing a label leaves the entity without one, and the
//! journal may then write a new one.

use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_entity_matching::normalize_resolution_query;

use super::identity::read_entity_identity;
use super::map::read_identity_map;
use super::write::{
    EntityOperationContext, EntityOperationKind, EntityWriteError, save_entity_identity,
};
use crate::hold_entity_trust_lock;

/// The longest label, in characters. Not a number of words: Japanese, Chinese
/// and Thai don't put spaces between them.
pub const LABEL_MAX_CHARS: usize = 40;

/// The most words in a label the journal writes. An owner may type more.
const JOURNAL_LABEL_MAX_WORDS: usize = 2;

const FIELD: &str = "label";
const OWNER: &str = "owner";
const JOURNAL: &str = "journal";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntityLabel {
    pub text: String,
    pub set_by_owner: bool,
}

/// The owner's label is longer than [`LABEL_MAX_CHARS`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LabelTooLong;

/// The label an identity carries, or `None` when it has none. The owner's own
/// entity never has one: a page already says who it is.
pub fn entity_label(identity: &Value) -> Option<EntityLabel> {
    if super::lifecycle::identity_is_principal(identity) {
        return None;
    }
    let label = identity.get(FIELD)?.as_object()?;
    let text = one_line(label.get("text")?.as_str()?);
    (!text.is_empty()).then(|| EntityLabel {
        text,
        set_by_owner: label.get("set_by").and_then(Value::as_str) == Some(OWNER),
    })
}

/// Remove the label the owner's own entity still holds, which nothing shows.
pub(crate) fn drop_principal_label(identity: &mut Value) {
    if super::lifecycle::identity_is_principal(identity)
        && let Some(object) = identity.as_object_mut()
    {
        object.remove(FIELD);
    }
}

/// Apply what the owner left in the label field. Text that matches the label
/// already there changes nothing, so saving the form for another reason never
/// turns the journal's label into the owner's. Empty text removes the label.
pub fn set_owner_label(
    identity: &mut Map<String, Value>,
    text: &str,
    now_ms: i64,
) -> Result<(), LabelTooLong> {
    let text = one_line(text);
    let current = identity
        .get(FIELD)
        .and_then(|label| label.get("text"))
        .and_then(Value::as_str)
        .map(one_line)
        .unwrap_or_default();
    if text == current {
        return Ok(());
    }
    if text.is_empty() {
        identity.remove(FIELD);
        return Ok(());
    }
    if text.chars().count() > LABEL_MAX_CHARS {
        return Err(LabelTooLong);
    }
    identity.insert(FIELD.to_owned(), stored(&text, OWNER, now_ms));
    Ok(())
}

/// A label the journal proposes, as it may be stored. `None` when it's empty,
/// longer than a word or two, or only repeats the entity's type or name.
pub fn journal_label_text(identity: &Value, text: &str) -> Option<String> {
    let text = one_line(text);
    if text.is_empty()
        || text.chars().count() > LABEL_MAX_CHARS
        || text.split(' ').count() > JOURNAL_LABEL_MAX_WORDS
    {
        return None;
    }
    let query = normalize_resolution_query(&text);
    let kind = normalize_resolution_query(solstone_core_entity_matching::canonical_entity_type(
        Some(&text),
    ));
    let repeats_type = crate::ENTITY_TYPES
        .iter()
        .any(|known| normalize_resolution_query(known) == kind);
    let repeats_name = identity
        .get("name")
        .into_iter()
        .chain(
            identity
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten(),
        )
        .filter_map(Value::as_str)
        .any(|name| normalize_resolution_query(name) == query);
    (!repeats_type && !repeats_name).then_some(text)
}

/// Write the journal's label on the entity `read` was read from.
///
/// Returns whether it was written. Nothing is written when the entity is gone,
/// hidden, or the owner themself, when its label is the owner's, or when its
/// name, type or label changed after `read`.
pub fn write_journal_label(
    journal_root: &Path,
    entity_id: &str,
    read: &Value,
    text: &str,
    now_ms: i64,
) -> Result<bool, EntityWriteError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    let map = read_identity_map(journal_root)?;
    let Some(entity_dir) = map.resolved.get(entity_id) else {
        return Ok(false);
    };
    let Some(snapshot) = read_entity_identity(journal_root, entity_dir)? else {
        return Ok(false);
    };
    let current = snapshot.value();
    let changed_since_read = ["name", "type", FIELD]
        .iter()
        .any(|field| current.get(*field) != read.get(*field));
    if changed_since_read
        || super::lifecycle::entity_is_hidden(current)
        || super::lifecycle::identity_is_principal(current)
        || entity_label(current).is_some_and(|label| label.set_by_owner)
    {
        return Ok(false);
    }
    let Some(text) = journal_label_text(current, text) else {
        return Ok(false);
    };
    if entity_label(current).is_some_and(|label| label.text == text) {
        return Ok(false);
    }
    let mut identity = current.clone();
    identity
        .as_object_mut()
        .expect("identity reader returns an object")
        .insert(FIELD.to_owned(), stored(&text, JOURNAL, now_ms));
    let operation = EntityOperationContext {
        kind: EntityOperationKind::Update,
        caller: Value::Null,
        actor: Value::Null,
        metadata: json!({"operation_kind": "journal_label"}),
    };
    Ok(save_entity_identity(journal_root, entity_id, &identity, Some(&operation))?.changed)
}

/// The label two merged entities keep. The owner's word beats the journal's
/// from either side. Otherwise the survivor's stands, and the other fills in
/// when the survivor has none, unless the survivor is the owner themself.
pub(crate) fn merged_label(survivor: &Value, source: &Value) -> Option<Value> {
    if super::lifecycle::identity_is_principal(survivor) {
        return None;
    }
    let kept = entity_label(survivor);
    let other = entity_label(source);
    let from_source = match (&kept, &other) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(kept), Some(other)) => other.set_by_owner && !kept.set_by_owner,
    };
    if from_source {
        source.get(FIELD).cloned()
    } else {
        kept.and_then(|_| survivor.get(FIELD).cloned())
    }
}

/// Carry the merged label onto `after`, which starts as the survivor.
/// Returns whether that changed it.
pub fn apply_merged_label(
    after: &mut Map<String, Value>,
    survivor: &Value,
    source: &Value,
) -> bool {
    match merged_label(survivor, source) {
        Some(label) if after.get(FIELD) != Some(&label) => {
            after.insert(FIELD.to_owned(), label);
            true
        }
        _ => false,
    }
}

/// Keep the owner's current label on an older version being restored. It is
/// their latest word, and a restore is asked for to fix something else.
pub(crate) fn keep_owner_label(current: &Value, restored: &mut Value) {
    if entity_label(current).is_some_and(|label| label.set_by_owner)
        && let (Some(label), Some(object)) = (current.get(FIELD), restored.as_object_mut())
    {
        object.insert(FIELD.to_owned(), label.clone());
    }
}

/// Whether a history event is the journal writing a label and nothing else.
/// Such an event says nothing about who the entity is, so it doesn't stand in
/// the way of undoing something earlier.
pub fn is_journal_label_event(event: &Value) -> bool {
    let without_label = |side: &str| {
        let mut identity = event.get(side)?.as_object()?.clone();
        identity.remove(FIELD);
        Some(identity)
    };
    event
        .get("operation")
        .and_then(|operation| operation.get("operation_kind"))
        .and_then(Value::as_str)
        == Some("journal_label")
        && without_label("identity_before")
            .zip(without_label("identity_after"))
            .is_some_and(|(before, after)| before == after)
}

fn stored(text: &str, set_by: &str, now_ms: i64) -> Value {
    json!({"text": text, "set_by": set_by, "at": now_ms})
}

fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Guarded construction of journal entity identities.

use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value};

use crate::hold_entity_trust_lock;

use super::derived::entity_matches_identity_name;
use super::lifecycle::{
    EntityLifecycleError, has_journal_principal, journal_principal_entry, now_iso, update_operation,
};
use super::map::read_identity_map;
use super::write::{EntityOperationContext, EntitySaveResult, save_entity_identity};

/// Create a new entity only when its identity id is not already resolved.
#[allow(clippy::too_many_arguments)] // Public API mirrors the Python construction inputs.
pub fn create_journal_entity(
    journal_root: &Path,
    entity_id: &str,
    name: &str,
    entity_type: &str,
    aka: Option<&[String]>,
    emails: Option<&[String]>,
    identity_names: &[String],
    skip_principal: bool,
    operation: Option<&EntityOperationContext>,
) -> Result<EntitySaveResult, EntityLifecycleError> {
    let _trust = hold_entity_trust_lock(journal_root)?;
    if read_identity_map(journal_root)?
        .resolved
        .contains_key(entity_id)
    {
        return Err(EntityLifecycleError::EntityAlreadyExists {
            entity_id: entity_id.to_owned(),
        });
    }

    let mut identity = Map::from_iter([
        ("id".to_owned(), Value::String(entity_id.to_owned())),
        ("name".to_owned(), Value::String(name.to_owned())),
        ("type".to_owned(), Value::String(entity_type.to_owned())),
        (
            "created_at".to_owned(),
            Value::Number(Timestamp::now().as_millisecond().into()),
        ),
    ]);
    if let Some(aka) = aka.filter(|aka| !aka.is_empty()) {
        identity.insert(
            "aka".to_owned(),
            Value::Array(aka.iter().cloned().map(Value::String).collect()),
        );
    }
    if let Some(emails) = emails.filter(|emails| !emails.is_empty()) {
        identity.insert(
            "emails".to_owned(),
            Value::Array(
                emails
                    .iter()
                    .map(|email| Value::String(email.to_lowercase()))
                    .collect(),
            ),
        );
    }
    if entity_type == "Person"
        && !skip_principal
        && becomes_journal_principal(journal_root, name, aka, identity_names)?
    {
        identity.insert("is_principal".to_owned(), Value::Bool(true));
    }

    save_entity_identity(journal_root, entity_id, &Value::Object(identity), operation)
        .map_err(Into::into)
}

/// Whether a new entity named `name` becomes the journal's principal: it
/// matches one of the owner's names and the journal has no principal yet.
/// With no names given, the owner's configured names are used. Callers hold
/// the entity trust lock.
pub fn becomes_journal_principal(
    journal_root: &Path,
    name: &str,
    aka: Option<&[String]>,
    identity_names: &[String],
) -> Result<bool, EntityLifecycleError> {
    let configured;
    let identity_names = if identity_names.is_empty() {
        configured = journal_identity_names(journal_root);
        configured.as_slice()
    } else {
        identity_names
    };
    Ok(entity_matches_identity_name(name, aka, identity_names)
        && !has_journal_principal(journal_root)?)
}

fn extract_identity_names(config: Option<&Map<String, Value>>) -> Vec<String> {
    let Some(identity) = config
        .and_then(|config| config.get("identity"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let aliases = identity
        .get("aliases")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    for value in [identity.get("preferred"), identity.get("name")]
        .into_iter()
        .flatten()
        .chain(aliases)
    {
        let Some(raw) = value.as_str() else {
            continue;
        };
        let Ok(name) = solstone_core_journal_config::validate_owner_name(raw) else {
            continue;
        };
        if !names.iter().any(|existing| existing == &name) {
            names.push(name);
        }
    }
    names
}

/// Extract validated owner names and trimmed email addresses from a config object.
pub fn extract_identity_names_and_emails_from_config(
    config: Option<&Map<String, Value>>,
) -> (Vec<String>, Vec<String>) {
    (
        extract_identity_names(config),
        extract_identity_emails(config),
    )
}

/// The owner's configured names: preferred name, full name, then aliases,
/// without blanks or repeats. Empty when the config is absent or unreadable.
pub fn journal_identity_names(journal_root: &Path) -> Vec<String> {
    let config = solstone_core_journal_config::read_journal_config(journal_root)
        .ok()
        .and_then(|read| read.config);
    extract_identity_names(config.as_ref())
}

/// Give the owner their principal Person from their configured name: on an
/// owner-profile save, when setup finishes, and at startup of a finished
/// journal. Existing principals are preserved. An existing name match is
/// adopted only when unambiguous and admissible; blocked or ambiguous matches
/// are left for owner review. Reads and background discovery must not call
/// this writer.
pub fn ensure_configured_principal(journal_root: &Path) -> Result<Option<String>, String> {
    let _trust = hold_entity_trust_lock(journal_root).map_err(|error| error.to_string())?;
    let live = super::journal_entities::load_all_journal_entities(journal_root)
        .map_err(|error| error.to_string())?;
    // Even a blocked principal prevents creating another.
    if live.iter().any(|entity| entity.is_principal()) {
        return Ok(None);
    }
    let names =
        read_owner_names_for_principal_grant(journal_root).map_err(|error| error.to_string())?;
    let Some(name) = names.first() else {
        return Ok(None);
    };
    if super::journal_entities::is_placeholder_name(name)
        || solstone_core_journal_config::validate_owner_name(name).is_err()
    {
        return Ok(None);
    }
    let matches = live
        .into_iter()
        .filter(|entity| entity.entity_type() == Some("Person"))
        .filter(|entity| {
            let candidate = entity.resolution_entity();
            entity_matches_identity_name(&candidate.name, Some(&candidate.aka), &names)
        })
        .collect::<Vec<_>>();
    if !matches.is_empty() {
        return if matches.len() == 1 && super::journal_entities::is_admissible_person(&matches[0]) {
            super::lifecycle::adopt_configured_principal(journal_root)
                .map_err(|error| error.to_string())
        } else {
            Ok(None)
        };
    }
    let own = super::retired::own_entity_id(
        journal_root,
        &solstone_core_entity_matching::entity_slug(name),
        Some("Person"),
    )?;
    let id = super::retired::fresh_entity_id(journal_root, &own)?;
    let emails = journal_identity_emails(journal_root).map_err(|error| error.to_string())?;
    create_journal_entity(
        journal_root,
        &id,
        name,
        "Person",
        Some(&names[1..]),
        Some(&emails),
        &names,
        false,
        None,
    )
    .map_err(|error| error.to_string())?;
    Ok(Some(id))
}

/// Ensure the owner's principal Person exists and sync its `name`, `aka`, and
/// `emails` with the current configured identity after an explicit profile or
/// setup save.
///
/// Preserves the principal's existing `id` and folder (so voiceprints, edges,
/// and entity references stay intact), drops names/emails removed from config
/// while retaining custom entity-only aliases/emails, and leaves hidden,
/// ambiguous, or cleared-name states untouched.
pub fn sync_configured_principal(
    journal_root: &Path,
    previous_names: &[String],
    previous_emails: &[String],
) -> Result<Option<String>, String> {
    let _trust = hold_entity_trust_lock(journal_root).map_err(|error| error.to_string())?;
    if !has_journal_principal(journal_root).map_err(|error| error.to_string())? {
        return ensure_configured_principal(journal_root);
    }
    let Some((_, existing)) =
        journal_principal_entry(journal_root).map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let (names, emails) =
        journal_identity_names_and_emails(journal_root).map_err(|error| error.to_string())?;
    let Some(primary) = names.first() else {
        return Ok(None);
    };
    if super::journal_entities::is_placeholder_name(primary)
        || solstone_core_journal_config::validate_owner_name(primary).is_err()
    {
        return Ok(None);
    }
    let Some(principal_id) = existing
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
    else {
        return Ok(None);
    };

    let removed_names: Vec<&str> = previous_names
        .iter()
        .map(String::as_str)
        .filter(|old| !names.iter().any(|cur| cur == old))
        .collect();
    let mut merged_aka: Vec<String> = Vec::new();
    if let Some(existing_aka) = existing.get("aka").and_then(Value::as_array) {
        for raw in existing_aka.iter().filter_map(Value::as_str) {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed == primary || removed_names.contains(&trimmed) {
                continue;
            }
            if !merged_aka.iter().any(|item| item == trimmed) {
                merged_aka.push(trimmed.to_owned());
            }
        }
    }
    for name in &names[1..] {
        if name != primary && !merged_aka.contains(name) {
            merged_aka.push(name.clone());
        }
    }

    let new_emails_lower: Vec<String> = emails
        .iter()
        .map(|email| email.trim().to_lowercase())
        .filter(|email| !email.is_empty())
        .collect();
    let removed_emails: Vec<String> = previous_emails
        .iter()
        .map(|email| email.trim().to_lowercase())
        .filter(|old| !old.is_empty() && !new_emails_lower.contains(old))
        .collect();
    let mut merged_emails: Vec<String> = Vec::new();
    if let Some(existing_emails) = existing.get("emails").and_then(Value::as_array) {
        for raw in existing_emails.iter().filter_map(Value::as_str) {
            let lower = raw.trim().to_lowercase();
            if lower.is_empty() || removed_emails.contains(&lower) {
                continue;
            }
            if !merged_emails.contains(&lower) {
                merged_emails.push(lower);
            }
        }
    }
    for email in new_emails_lower {
        if !merged_emails.contains(&email) {
            merged_emails.push(email);
        }
    }

    let mut updated = existing.clone();
    {
        let Some(object) = updated.as_object_mut() else {
            return Ok(None);
        };
        object.insert("name".to_owned(), Value::String(primary.clone()));
        if merged_aka.is_empty() {
            object.remove("aka");
        } else {
            object.insert(
                "aka".to_owned(),
                Value::Array(merged_aka.into_iter().map(Value::String).collect()),
            );
        }
        if merged_emails.is_empty() {
            object.remove("emails");
        } else {
            object.insert(
                "emails".to_owned(),
                Value::Array(merged_emails.into_iter().map(Value::String).collect()),
            );
        }
    }

    if updated == existing {
        return Ok(None);
    }
    if let Some(object) = updated.as_object_mut() {
        object.insert("updated_at".to_owned(), Value::String(now_iso()));
    }
    let operation = update_operation();
    save_entity_identity(journal_root, &principal_id, &updated, Some(&operation))
        .map_err(|error| error.to_string())?;
    Ok(Some(principal_id))
}

/// Whether the owner has configured a name a profile save would make into
/// their principal: the same first name `ensure_configured_principal` uses,
/// and not a placeholder. A config that can't be read is an error, so a
/// caller can tell "no name yet" from "could not read".
pub fn owner_name_configured(
    journal_root: &Path,
) -> Result<bool, solstone_core_journal_config::ConfigLoadError> {
    Ok(read_owner_names_for_principal_grant(journal_root)?
        .first()
        .is_some_and(|name| {
            !super::journal_entities::is_placeholder_name(name)
                && solstone_core_journal_config::validate_owner_name(name).is_ok()
        }))
}

fn extract_identity_emails(config: Option<&Map<String, Value>>) -> Vec<String> {
    config
        .and_then(|config| config.get("identity"))
        .and_then(Value::as_object)
        .and_then(|identity| identity.get("email_addresses"))
        .and_then(Value::as_array)
        .map(|addresses| {
            addresses
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|address| !address.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The owner's configured email addresses, trimmed, without blanks. Empty
/// when the config is absent; an unreadable config is an error, so a caller
/// can tell "none set" from "could not read".
pub fn journal_identity_emails(
    journal_root: &Path,
) -> Result<Vec<String>, solstone_core_journal_config::ConfigLoadError> {
    let read = solstone_core_journal_config::read_journal_config(journal_root)?;
    Ok(extract_identity_emails(read.config.as_ref()))
}

/// The owner's configured names (preferred, full name, aliases) and email
/// addresses, trimmed, without blanks or duplicate names. Both lists are empty
/// when the config is absent; an unreadable or malformed config is an error so
/// callers can fail closed in one config read.
pub fn journal_identity_names_and_emails(
    journal_root: &Path,
) -> Result<(Vec<String>, Vec<String>), solstone_core_journal_config::ConfigLoadError> {
    let read = solstone_core_journal_config::read_journal_config(journal_root)?;
    Ok((
        extract_identity_names(read.config.as_ref()),
        extract_identity_emails(read.config.as_ref()),
    ))
}

pub(crate) fn read_owner_names_for_principal_grant(
    journal_root: &Path,
) -> Result<Vec<String>, solstone_core_journal_config::ConfigLoadError> {
    let read = solstone_core_journal_config::read_journal_config(journal_root)?;
    Ok(extract_identity_names(read.config.as_ref()))
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Resolve or create imported entities and attach their facet observations.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_entity::{
    EntityLifecycleError, EntityOperationContext, EntityOperationKind, EntityResolutionEntity,
    EntityResolutionError, EntityResolutionOutcome, EntityStoreError, EntityWriteError,
    PoliteCandidateMeta, PoliteGuards, create_journal_entity, entity_type_is_person,
    hold_entity_trust_lock, journal_identity_names, polite_guards_from_identities,
    read_entity_identity, read_identity_map, record_entity_resolution_with_polite_meta,
    save_entity_identity,
};
use solstone_core_entity_matching::{
    EntityNameCandidate, NameOf, entity_id_for, find_entity_by_email,
};
use solstone_core_time::Precision;

use super::declaration::read_facet_declaration;
use super::error::{
    FacetEntityWriteError, FacetStoreError, FacetWriteError, ObservationStoreError,
    ObservationWriteError,
};
use super::observations::{
    ObservationChange, ObservationReadQuery, ObservationWriteOutcome, apply_observation_change,
    read_live_observations,
};
use super::write::create_facet;

const FUZZY_THRESHOLD: f64 = 90.0;

/// One imported entity and its optional facet-scoped observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedEntityInput {
    pub name: String,
    pub entity_type: Option<String>,
    pub email: Option<String>,
    pub observations: Vec<String>,
}

/// The entity-resolution portion of an outcome that later lost observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedEntityBaseOutcome {
    Resolved,
    Created,
}

/// The recoverable outcome for one supplied seed item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedEntityOutcome {
    Resolved {
        entity_id: String,
    },
    Created {
        entity_id: String,
    },
    SkippedEmptyName,
    SkippedAmbiguous {
        ambiguity_id: Option<String>,
    },
    SkippedSlugCollision {
        derived_entity_id: String,
    },
    ObservationsDropped {
        entity_id: String,
        entity_outcome: SeedEntityBaseOutcome,
        added_count: usize,
        dropped_count: usize,
    },
}

/// The outcome and original position of one supplied seed item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedEntityItemResult {
    pub input_index: usize,
    pub input_name: String,
    pub outcome: SeedEntityOutcome,
}

/// A non-recoverable failure while seeding a batch.
#[derive(Debug)]
pub enum SeedEntitiesError {
    EntityStore(EntityStoreError),
    EntityLifecycle(EntityLifecycleError),
    EntityResolution(EntityResolutionError),
    EntityWrite(EntityWriteError),
    FacetStore(FacetStoreError),
    FacetWrite(FacetWriteError),
    FacetEntityWrite(FacetEntityWriteError),
    ObservationWrite(ObservationWriteError),
    ResolvedEntityVanished { entity_id: String },
    NoFreeEntityId(String),
}

impl fmt::Display for SeedEntitiesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntityStore(error) => error.fmt(formatter),
            Self::EntityLifecycle(error) => error.fmt(formatter),
            Self::EntityResolution(error) => error.fmt(formatter),
            Self::EntityWrite(error) => error.fmt(formatter),
            Self::FacetStore(error) => error.fmt(formatter),
            Self::FacetWrite(error) => error.fmt(formatter),
            Self::FacetEntityWrite(error) => error.fmt(formatter),
            Self::ObservationWrite(error) => error.fmt(formatter),
            Self::ResolvedEntityVanished { entity_id } => {
                write!(
                    formatter,
                    "resolved entity vanished before email merge: {entity_id}"
                )
            }
            Self::NoFreeEntityId(detail) => formatter.write_str(detail),
        }
    }
}

impl Error for SeedEntitiesError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EntityStore(error) => Some(error),
            Self::EntityLifecycle(error) => Some(error),
            Self::EntityResolution(error) => Some(error),
            Self::EntityWrite(error) => Some(error),
            Self::FacetStore(error) => Some(error),
            Self::FacetWrite(error) => Some(error),
            Self::FacetEntityWrite(error) => Some(error),
            Self::ObservationWrite(error) => Some(error),
            Self::ResolvedEntityVanished { .. } | Self::NoFreeEntityId(_) => None,
        }
    }
}

impl From<EntityStoreError> for SeedEntitiesError {
    fn from(error: EntityStoreError) -> Self {
        Self::EntityStore(error)
    }
}

impl From<EntityLifecycleError> for SeedEntitiesError {
    fn from(error: EntityLifecycleError) -> Self {
        Self::EntityLifecycle(error)
    }
}

impl From<EntityResolutionError> for SeedEntitiesError {
    fn from(error: EntityResolutionError) -> Self {
        Self::EntityResolution(error)
    }
}

impl From<EntityWriteError> for SeedEntitiesError {
    fn from(error: EntityWriteError) -> Self {
        Self::EntityWrite(error)
    }
}

impl From<FacetStoreError> for SeedEntitiesError {
    fn from(error: FacetStoreError) -> Self {
        Self::FacetStore(error)
    }
}

impl From<FacetWriteError> for SeedEntitiesError {
    fn from(error: FacetWriteError) -> Self {
        Self::FacetWrite(error)
    }
}

impl From<FacetEntityWriteError> for SeedEntitiesError {
    fn from(error: FacetEntityWriteError) -> Self {
        Self::FacetEntityWrite(error)
    }
}

impl From<ObservationWriteError> for SeedEntitiesError {
    fn from(error: ObservationWriteError) -> Self {
        Self::ObservationWrite(error)
    }
}

impl From<ObservationStoreError> for SeedEntitiesError {
    fn from(error: ObservationStoreError) -> Self {
        Self::ObservationWrite(ObservationWriteError::Read(error))
    }
}

/// Resolve or create imported entities, retaining per-item recoverable outcomes.
pub fn seed_entities(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
    inputs: &[SeedEntityInput],
) -> Result<Vec<SeedEntityItemResult>, SeedEntitiesError> {
    let (mut resolution_entities, mut candidates, mut polite_meta, mut polite_guards) =
        load_candidates(journal_root)?;
    let mut results = Vec::with_capacity(inputs.len());
    let mut facet_ensured = false;

    'inputs: for (input_index, input) in inputs.iter().enumerate() {
        let name = input.name.trim();
        if name.is_empty() {
            results.push(SeedEntityItemResult {
                input_index,
                input_name: input.name.clone(),
                outcome: SeedEntityOutcome::SkippedEmptyName,
            });
            continue;
        }
        let entity_type = input
            .entity_type
            .as_deref()
            .filter(|entity_type| !entity_type.trim().is_empty())
            .unwrap_or("Person");
        let email = input.email.as_deref().filter(|email| !email.is_empty());

        // A place never answers for a person, nor a person for a place, not
        // even by an email address it holds.
        let asked = NameOf::typed(Some(entity_type));
        let mut matched = email
            .and_then(|email| find_entity_by_email(email, &candidates))
            .filter(|index| !asked.leaves_out(polite_meta[*index]));
        if matched.is_none() {
            // Mutating seed resolution keeps Layer A polite matching off (`as_written`)
            // while passing typed candidate metadata so 4+ char cross-type / guarded polite
            // pairs ("田中太郎" vs "田中太郎さん", "Alice Smith" vs "Alice Smith님") veto
            // Tiers 7-8 and low-confidence ambiguity collection cleanly.
            let resolution = record_entity_resolution_with_polite_meta(
                journal_root,
                name,
                &resolution_entities,
                &polite_meta,
                Some(&polite_guards),
                asked.as_written(),
                json!({"kind": "journal"}),
                json!({
                    "lane": "think.entities.seed_entities",
                    "facet": facet_dir,
                    "day": day,
                    "field": "name",
                }),
                FUZZY_THRESHOLD,
                false,
            )?;
            match resolution.outcome {
                EntityResolutionOutcome::Ambiguous => {
                    results.push(SeedEntityItemResult {
                        input_index,
                        input_name: input.name.clone(),
                        outcome: SeedEntityOutcome::SkippedAmbiguous {
                            ambiguity_id: resolution.ambiguity_id,
                        },
                    });
                    continue;
                }
                EntityResolutionOutcome::Resolved => matched = resolution.entity_index,
                EntityResolutionOutcome::NoMatch => {}
            }
        }

        let (entity_id, base_outcome) = if let Some(candidate_index) = matched {
            let entity_id = resolution_entities[candidate_index]
                .id
                .clone()
                .expect("identity-map candidates always have ids");
            if let Some(email) = email {
                merge_email(
                    journal_root,
                    &entity_id,
                    &mut resolution_entities[candidate_index],
                    &mut candidates[candidate_index],
                    email,
                    facet_dir,
                    day,
                )?;
            }
            (entity_id, SeedEntityBaseOutcome::Resolved)
        } else {
            let mut entity_id = solstone_core_entity::own_entity_id(
                journal_root,
                &entity_id_for(name, Some(entity_type)),
                Some(entity_type),
            )
            .map_err(SeedEntitiesError::NoFreeEntityId)?;
            let held_by_one_apart =
                resolution_entities
                    .iter()
                    .zip(&polite_meta)
                    .any(|(entity, meta)| {
                        entity.id.as_deref() == Some(entity_id.as_str()) && asked.leaves_out(*meta)
                    });
            if held_by_one_apart {
                entity_id = solstone_core_entity::fresh_entity_id(journal_root, &entity_id)
                    .map_err(SeedEntitiesError::NoFreeEntityId)?;
            }
            let emails: Vec<String> = email
                .map(|email| vec![email.to_lowercase()])
                .unwrap_or_default();
            match create_journal_entity(
                journal_root,
                &entity_id,
                name,
                entity_type,
                None,
                (!emails.is_empty()).then_some(emails.as_slice()),
                &[],
                false,
                Some(&operation(EntityOperationKind::Create, facet_dir, day)),
            ) {
                Ok(_) => {
                    resolution_entities.push(EntityResolutionEntity {
                        id: Some(entity_id.clone()),
                        name: name.to_owned(),
                        aka: Vec::new(),
                        emails: emails.clone(),
                        blocked: false,
                    });
                    candidates.push(EntityNameCandidate {
                        id: Some(entity_id.clone()),
                        name: name.to_owned(),
                        aka: Vec::new(),
                        emails,
                    });
                    polite_meta.push(PoliteCandidateMeta::typed(Some(entity_type), false));
                    if entity_type_is_person(Some(entity_type)) {
                        polite_guards.record_person_forms(false, std::iter::once(name));
                    }
                    (entity_id, SeedEntityBaseOutcome::Created)
                }
                Err(EntityLifecycleError::EntityAlreadyExists { entity_id }) => {
                    results.push(SeedEntityItemResult {
                        input_index,
                        input_name: input.name.clone(),
                        outcome: SeedEntityOutcome::SkippedSlugCollision {
                            derived_entity_id: entity_id,
                        },
                    });
                    continue;
                }
                Err(error) => return Err(error.into()),
            }
        };

        if input.observations.is_empty() {
            results.push(SeedEntityItemResult {
                input_index,
                input_name: input.name.clone(),
                outcome: normal_outcome(&entity_id, base_outcome),
            });
            continue;
        }

        if !facet_ensured {
            ensure_facet(journal_root, facet_dir)?;
            facet_ensured = true;
        }
        let relationship_dir =
            ensure_facet_relationship(journal_root, facet_dir, &entity_id, name)?;
        let mut existing_contents: HashSet<String> = read_live_observations(
            journal_root,
            facet_dir,
            &relationship_dir,
            ObservationReadQuery {
                limit: 200,
                ..Default::default()
            },
        )?
        .items
        .into_iter()
        .map(|item| item.content)
        .collect();
        let mut added_count = 0;
        for (observation_index, content) in input.observations.iter().enumerate() {
            if existing_contents.contains(content) {
                continue;
            }
            match add_seed_observation(
                journal_root,
                facet_dir,
                &relationship_dir,
                content,
                Some(day),
            ) {
                Ok(ObservationWriteOutcome::Appended { .. }) => {
                    existing_contents.insert(content.clone());
                    added_count += 1;
                }
                Ok(ObservationWriteOutcome::AlreadyPresent { .. }) => {
                    existing_contents.insert(content.clone());
                }
                Ok(_) => {}
                Err(error) if error.is_lock_timeout() => {
                    results.push(SeedEntityItemResult {
                        input_index,
                        input_name: input.name.clone(),
                        outcome: SeedEntityOutcome::ObservationsDropped {
                            entity_id,
                            entity_outcome: base_outcome,
                            added_count,
                            dropped_count: input.observations.len() - observation_index,
                        },
                    });
                    continue 'inputs;
                }
                Err(error) => return Err(error.into()),
            }
        }

        results.push(SeedEntityItemResult {
            input_index,
            input_name: input.name.clone(),
            outcome: normal_outcome(&entity_id, base_outcome),
        });
    }

    Ok(results)
}

type LoadedSeedCandidates = (
    Vec<EntityResolutionEntity>,
    Vec<EntityNameCandidate>,
    Vec<PoliteCandidateMeta>,
    PoliteGuards,
);

fn load_candidates(journal_root: &Path) -> Result<LoadedSeedCandidates, SeedEntitiesError> {
    let identity_map = read_identity_map(journal_root)?;
    let mut entries: Vec<_> = identity_map.resolved.into_iter().collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    let mut resolution_entities = Vec::with_capacity(entries.len());
    let mut candidates = Vec::with_capacity(entries.len());
    let mut polite_meta = Vec::with_capacity(entries.len());
    let mut identities = HashMap::with_capacity(entries.len());
    for (entity_id, entity_dir) in entries {
        let Some(snapshot) = read_entity_identity(journal_root, &entity_dir)? else {
            continue;
        };
        let identity = snapshot.value();
        let name = identity
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let aka = string_array(identity, "aka");
        let emails = string_array(identity, "emails");
        let is_principal = solstone_core_entity::identity_is_principal(identity);
        resolution_entities.push(EntityResolutionEntity {
            id: Some(entity_id.clone()),
            name: name.clone(),
            aka: aka.clone(),
            emails: emails.clone(),
            blocked: identity.get("blocked") == Some(&Value::Bool(true)),
        });
        candidates.push(EntityNameCandidate {
            id: Some(entity_id.clone()),
            name,
            aka,
            emails,
        });
        polite_meta.push(PoliteCandidateMeta::typed(
            identity.get("type").and_then(Value::as_str),
            is_principal,
        ));
        identities.insert(entity_id, snapshot);
    }
    let owner_names = journal_identity_names(journal_root);
    let polite_guards =
        polite_guards_from_identities(&identities, owner_names.iter().map(String::as_str));
    Ok((resolution_entities, candidates, polite_meta, polite_guards))
}

fn merge_email(
    journal_root: &Path,
    entity_id: &str,
    resolution_entity: &mut EntityResolutionEntity,
    candidate: &mut EntityNameCandidate,
    email: &str,
    facet_dir: &str,
    day: &str,
) -> Result<(), SeedEntitiesError> {
    let email = email.to_lowercase();
    if candidate
        .emails
        .iter()
        .any(|existing| existing.to_lowercase() == email)
    {
        return Ok(());
    }
    let _trust = hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::from)?;
    let identity_map = read_identity_map(journal_root)?;
    let Some(entity_dir) = identity_map.resolved.get(entity_id) else {
        return Err(SeedEntitiesError::ResolvedEntityVanished {
            entity_id: entity_id.to_owned(),
        });
    };
    let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
        return Err(SeedEntitiesError::ResolvedEntityVanished {
            entity_id: entity_id.to_owned(),
        });
    };
    let mut updated = identity.value().clone();
    let mut emails: BTreeSet<String> = string_array(&updated, "emails")
        .into_iter()
        .map(|existing| existing.to_lowercase())
        .collect();
    emails.insert(email);
    let emails: Vec<String> = emails.into_iter().collect();
    let object = updated
        .as_object_mut()
        .expect("identity reader returns an object");
    object.insert(
        "emails".to_owned(),
        Value::Array(emails.iter().cloned().map(Value::String).collect()),
    );
    match save_entity_identity(
        journal_root,
        entity_id,
        &updated,
        Some(&operation(EntityOperationKind::Update, facet_dir, day)),
    ) {
        Ok(_) => {}
        // A hidden entity keeps the emails it was hidden with; the new one is
        // skipped, and the name still resolves to it.
        Err(solstone_core_entity::EntityWriteError::EntityHidden { .. }) => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    resolution_entity.emails = emails.clone();
    candidate.emails = emails;
    Ok(())
}

fn ensure_facet(journal_root: &Path, facet_dir: &str) -> Result<(), SeedEntitiesError> {
    if read_facet_declaration(journal_root, facet_dir)?.is_none() {
        create_facet(
            journal_root,
            facet_dir,
            &facet_title(facet_dir),
            "",
            "#667eea",
            "📦",
            None,
        )?;
    }
    Ok(())
}

pub(crate) fn ensure_facet_relationship(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    name: &str,
) -> Result<String, FacetEntityWriteError> {
    let dirs = solstone_core_entity::facet_links::LinkDirs::for_facet(journal_root, facet_dir);
    if let Some(link) = dirs.folders_for_strict(entity_id)?.into_iter().next() {
        return Ok(link.dir);
    }
    // A new link lives in the folder named by the entity's id, bringing along
    // notes already written under the name's own folder.
    let mut relationship = Map::new();
    relationship.insert("attached_at".to_owned(), Value::String(now_iso()));
    let _trust = crate::hold_facet_trust_lock(journal_root)?;
    let name_folder = solstone_core_entity::facet_links::adoptable_name_folder(
        journal_root,
        facet_dir,
        entity_id,
        name,
    )?;
    let (relationship_dir, _) = dirs.place(
        entity_id,
        name_folder.as_deref(),
        &relationship,
        &mut |_| Ok(()),
    )?;
    Ok(relationship_dir)
}

fn normal_outcome(entity_id: &str, outcome: SeedEntityBaseOutcome) -> SeedEntityOutcome {
    match outcome {
        SeedEntityBaseOutcome::Resolved => SeedEntityOutcome::Resolved {
            entity_id: entity_id.to_owned(),
        },
        SeedEntityBaseOutcome::Created => SeedEntityOutcome::Created {
            entity_id: entity_id.to_owned(),
        },
    }
}

fn string_array(identity: &Value, field: &str) -> Vec<String> {
    identity
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn operation(kind: EntityOperationKind, facet_dir: &str, day: &str) -> EntityOperationContext {
    EntityOperationContext {
        kind,
        caller: json!({"lane": "think.entities.seed_entities"}),
        actor: Value::Null,
        metadata: json!({"facet": facet_dir, "day": day, "field": "name"}),
    }
}

fn now_iso() -> String {
    solstone_core_time::utc_z(Timestamp::now(), Precision::Millis)
}

fn facet_title(facet_dir: &str) -> String {
    let mut title = String::new();
    let mut previous_is_cased = false;
    for character in facet_dir.replace(['-', '_'], " ").chars() {
        let is_cased = character.is_lowercase() || character.is_uppercase();
        if is_cased {
            if previous_is_cased {
                title.extend(character.to_lowercase());
            } else {
                title.extend(character.to_uppercase());
            }
        } else {
            title.push(character);
        }
        previous_is_cased = is_cased;
    }
    if title.is_empty() {
        facet_dir.to_owned()
    } else {
        title
    }
}

fn add_seed_observation(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    content: &str,
    source_day: Option<&str>,
) -> Result<ObservationWriteOutcome, ObservationWriteError> {
    #[cfg(all(test, feature = "full-tests"))]
    if take_forced_observation_timeout() {
        return Err(forced_observation_timeout());
    }
    apply_observation_change(
        journal_root,
        facet_dir,
        entity_dir,
        ObservationChange::Append {
            content: content.to_owned(),
            source_day: source_day.map(str::to_owned),
            relation: None,
            actor: "import",
        },
    )
}

#[cfg(all(test, feature = "full-tests"))]
use std::cell::Cell;

#[cfg(all(test, feature = "full-tests"))]
thread_local! { static FORCE_OBSERVATION_TIMEOUT: Cell<bool> = const { Cell::new(false) }; }

#[cfg(all(test, feature = "full-tests"))]
fn take_forced_observation_timeout() -> bool {
    FORCE_OBSERVATION_TIMEOUT.with(|forced| forced.replace(false))
}

#[cfg(all(test, feature = "full-tests"))]
fn set_forced_observation_timeout() {
    FORCE_OBSERVATION_TIMEOUT.with(|forced| forced.set(true));
}

#[cfg(all(test, feature = "full-tests"))]
fn forced_observation_timeout() -> ObservationWriteError {
    use std::time::Duration;

    use solstone_core_journal_io::{LockError, LockTimeout};

    ObservationWriteError::TrustLock(crate::FacetTrustLockError::Lock(LockError::Timeout(
        LockTimeout {
            path: "seed observation".into(),
            timeout: Duration::from_millis(1),
        },
    )))
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::super::facet_entities::list_scoped_facet_entities;
    use super::super::write::save_facet_entity_link;
    use super::*;
    use crate::store_tests::TempDir;
    use solstone_core_entity::{create_journal_entity, delete_entity_directory, read_identity_map};

    fn input(name: &str) -> SeedEntityInput {
        SeedEntityInput {
            name: name.to_owned(),
            entity_type: None,
            email: None,
            observations: Vec::new(),
        }
    }

    fn create_entity(root: &Path, id: &str, name: &str) {
        create_journal_entity(root, id, name, "Person", None, None, &[], false, None).unwrap();
    }

    fn entity_count(root: &Path) -> usize {
        read_identity_map(root).unwrap().resolved.len()
    }

    #[test]
    fn seed_entities_resolves_an_exact_existing_name() {
        let temporary = TempDir::new();
        create_entity(temporary.path(), "alice", "Alice Chen");

        let results =
            seed_entities(temporary.path(), "work", "20260806", &[input("Alice Chen")]).unwrap();

        assert_eq!(entity_count(temporary.path()), 1);
        assert_eq!(
            results[0].outcome,
            SeedEntityOutcome::Resolved {
                entity_id: "alice".to_owned(),
            }
        );
    }

    #[test]
    fn seed_entities_creates_a_new_entity() {
        let temporary = TempDir::new();

        let results =
            seed_entities(temporary.path(), "work", "20260806", &[input("Alice Chen")]).unwrap();

        assert_eq!(entity_count(temporary.path()), 1);
        assert_eq!(
            results[0].outcome,
            SeedEntityOutcome::Created {
                entity_id: "alice_chen".to_owned(),
            }
        );
    }

    /// A contact or a calendar guest is a person, whatever place has the name:
    /// the city gets no email address and the friend is their own entity.
    #[test]
    fn a_contact_named_like_a_place_is_a_person_of_its_own() {
        // The city as it's saved, then as one the owner made a place, then with
        // the friend's address already on it.
        for (id, address, friend) in [
            ("austin__place", None, "austin"),
            ("austin", None, "austin__person"),
            ("austin__place", Some("austin@example.com"), "austin"),
        ] {
            let temporary = TempDir::new();
            let root = temporary.path();
            let held = address.map(str::to_owned).into_iter().collect::<Vec<_>>();
            create_journal_entity(
                root,
                id,
                "Austin",
                "Place",
                None,
                Some(&held),
                &[],
                false,
                None,
            )
            .unwrap();
            let city = root.join(format!("entities/{id}/entity.json"));
            let before = std::fs::read(&city).unwrap();
            let guest = SeedEntityInput {
                email: Some("austin@example.com".to_owned()),
                ..input("Austin")
            };
            let twice = [guest.clone(), guest.clone()];
            let first = seed_entities(root, "work", "20260806", &twice).unwrap();
            assert_eq!(
                first[0].outcome,
                SeedEntityOutcome::Created {
                    entity_id: friend.to_owned()
                }
            );
            let again = seed_entities(root, "work", "20260807", &[guest]).unwrap();
            for result in [&first[1], &again[0]] {
                assert_eq!(
                    result.outcome,
                    SeedEntityOutcome::Resolved {
                        entity_id: friend.to_owned()
                    }
                );
            }
            assert_eq!(std::fs::read(&city).unwrap(), before, "{id} {address:?}");
            assert_eq!(entity_count(root), 2);
        }
    }

    #[test]
    fn seed_entities_is_idempotent_across_calls() {
        let temporary = TempDir::new();
        let inputs = [input("Alice Chen"), input("Bob Diaz")];

        let first = seed_entities(temporary.path(), "work", "20260806", &inputs).unwrap();
        assert_eq!(entity_count(temporary.path()), 2);
        assert_eq!(
            first
                .iter()
                .filter(|item| matches!(item.outcome, SeedEntityOutcome::Created { .. }))
                .count(),
            2
        );

        let second = seed_entities(temporary.path(), "work", "20260806", &inputs).unwrap();
        assert_eq!(entity_count(temporary.path()), 2);
        assert_eq!(
            second
                .iter()
                .filter(|item| matches!(item.outcome, SeedEntityOutcome::Created { .. }))
                .count(),
            0
        );
        assert!(
            second
                .iter()
                .all(|item| matches!(item.outcome, SeedEntityOutcome::Resolved { .. }))
        );
    }

    #[test]
    fn seed_entities_skips_slug_collision_and_continues_the_batch() {
        let temporary = TempDir::new();
        // A non-empty name whose id matches the derived slug resolves at the matcher slug tier.
        // An empty-name identity is therefore the real create-path collision: it remains in the
        // identity map for `create_journal_entity` but is intentionally omitted by matching.
        create_entity(temporary.path(), "some_new_name", "");
        let inputs = [input("Some New Name"), input("Independent Person")];

        let results = seed_entities(temporary.path(), "work", "20260806", &inputs).unwrap();

        assert_eq!(entity_count(temporary.path()), 2);
        assert_eq!(
            results[0].outcome,
            SeedEntityOutcome::SkippedSlugCollision {
                derived_entity_id: "some_new_name".to_owned(),
            }
        );
        assert_eq!(
            results[1].outcome,
            SeedEntityOutcome::Created {
                entity_id: "independent_person".to_owned(),
            }
        );
    }

    #[test]
    fn seed_entities_skips_ambiguous_input_and_continues_the_batch() {
        let temporary = TempDir::new();
        create_entity(temporary.path(), "alex_smith", "Alex Smith");
        create_entity(temporary.path(), "alex_jones", "Alex Jones");
        let inputs = [input("Alex"), input("Independent Person")];

        let results = seed_entities(temporary.path(), "work", "20260806", &inputs).unwrap();

        assert_eq!(entity_count(temporary.path()), 3);
        assert!(matches!(
            results[0].outcome,
            SeedEntityOutcome::SkippedAmbiguous {
                ambiguity_id: Some(_)
            }
        ));
        assert!(matches!(
            results[1].outcome,
            SeedEntityOutcome::Created { .. }
        ));
    }

    #[test]
    fn seed_entities_skips_high_confidence_ambiguity_without_a_durable_id() {
        let temporary = TempDir::new();
        create_entity(temporary.path(), "sam_one", "Sam Person");
        create_entity(temporary.path(), "sam_two", "Sam Person");

        let results =
            seed_entities(temporary.path(), "work", "20260806", &[input("Sam Person")]).unwrap();

        assert_eq!(entity_count(temporary.path()), 2);
        assert!(matches!(
            results[0].outcome,
            SeedEntityOutcome::SkippedAmbiguous { ambiguity_id: None }
        ));
    }

    #[test]
    fn seed_entities_reports_lock_timeout_without_aborting_the_batch() {
        let temporary = TempDir::new();
        let mut observed = input("Observed Person");
        observed.observations = vec!["first".to_owned(), "second".to_owned()];
        set_forced_observation_timeout();

        let results = seed_entities(
            temporary.path(),
            "work",
            "20260806",
            &[observed, input("Independent Person")],
        )
        .unwrap();

        assert_eq!(entity_count(temporary.path()), 2);
        assert_eq!(
            results[0].outcome,
            SeedEntityOutcome::ObservationsDropped {
                entity_id: "observed_person".to_owned(),
                entity_outcome: SeedEntityBaseOutcome::Created,
                added_count: 0,
                dropped_count: 2,
            }
        );
        assert!(matches!(
            results[1].outcome,
            SeedEntityOutcome::Created { .. }
        ));
    }

    #[test]
    fn seed_entities_deduplicates_observations_across_calls() {
        let temporary = TempDir::new();
        let mut observed = input("Observed Person");
        observed.observations = vec!["already seen".to_owned()];

        seed_entities(temporary.path(), "work", "20260806", &[observed.clone()]).unwrap();
        seed_entities(temporary.path(), "work", "20260806", &[observed]).unwrap();

        assert_eq!(
            read_live_observations(
                temporary.path(),
                "work",
                "observed_person",
                ObservationReadQuery::default()
            )
            .unwrap()
            .items
            .len(),
            1
        );
    }

    #[test]
    fn seed_entities_reuses_relationships_by_entity_id_when_directory_labels_diverge() {
        let temporary = TempDir::new();
        create_entity(temporary.path(), "alice", "Alice Chen");
        std::fs::rename(
            temporary.path().join("entities/alice"),
            temporary.path().join("entities/legacy-alice-directory"),
        )
        .unwrap();
        create_facet(temporary.path(), "work", "Work", "", "#667eea", "📦", None).unwrap();
        save_facet_entity_link(
            temporary.path(),
            "work",
            "legacy-alice-label",
            "alice",
            &Map::new(),
        )
        .unwrap();
        let mut observed = input("Alice Chen");
        observed.observations = vec!["already linked".to_owned()];

        seed_entities(temporary.path(), "work", "20260806", &[observed]).unwrap();

        let relationships =
            list_scoped_facet_entities(temporary.path(), "work", true, true).unwrap();
        assert_eq!(relationships.len(), 1);
        assert_eq!(relationships[0].entity_id, "alice");
        assert_eq!(relationships[0].relationship_dir, "legacy-alice-label");
        assert_eq!(
            read_live_observations(
                temporary.path(),
                "work",
                "legacy-alice-label",
                ObservationReadQuery::default()
            )
            .unwrap()
            .items
            .len(),
            1
        );
        assert!(
            read_live_observations(
                temporary.path(),
                "work",
                "alice_chen",
                ObservationReadQuery::default()
            )
            .unwrap()
            .items
            .is_empty()
        );
    }

    #[test]
    fn merge_email_reports_a_resolved_entity_that_vanished_before_the_merge() {
        let temporary = TempDir::new();
        create_entity(temporary.path(), "alice", "Alice Chen");
        delete_entity_directory(temporary.path(), "alice").unwrap();
        let mut resolution_entity = EntityResolutionEntity {
            id: Some("alice".to_owned()),
            name: "Alice Chen".to_owned(),
            aka: Vec::new(),
            emails: Vec::new(),
            blocked: false,
        };
        let mut candidate = EntityNameCandidate {
            id: Some("alice".to_owned()),
            name: "Alice Chen".to_owned(),
            aka: Vec::new(),
            emails: Vec::new(),
        };

        let error = merge_email(
            temporary.path(),
            "alice",
            &mut resolution_entity,
            &mut candidate,
            "alice@example.com",
            "work",
            "20260806",
        )
        .unwrap_err();

        assert!(matches!(
            error,
            SeedEntitiesError::ResolvedEntityVanished { entity_id } if entity_id == "alice"
        ));
    }

    #[test]
    fn seed_entities_does_not_cross_merge_polite_variants_across_types_or_titles() {
        let temporary = TempDir::new();
        create_facet(temporary.path(), "work", "Work", "", "#667eea", "📦", None).unwrap();
        // Existing 2-char and 4+ char opposite-type entities.
        save_entity_identity(
            temporary.path(),
            "tanaka_co",
            &json!({"id": "tanaka_co", "name": "田中", "type": "Company"}),
            None,
        )
        .unwrap();
        save_entity_identity(
            temporary.path(),
            "suzuki_person",
            &json!({"id": "suzuki_person", "name": "鈴木さん", "type": "Person"}),
            None,
        )
        .unwrap();
        save_entity_identity(
            temporary.path(),
            "tanaka_taro_co",
            &json!({"id": "tanaka_taro_co", "name": "田中太郎", "type": "Company"}),
            None,
        )
        .unwrap();
        save_entity_identity(
            temporary.path(),
            "alice_smith_person",
            &json!({"id": "alice_smith_person", "name": "Alice Smith님", "type": "Person"}),
            None,
        )
        .unwrap();

        let results = seed_entities(
            temporary.path(),
            "work",
            "20260806",
            &[
                SeedEntityInput {
                    name: "田中さん".to_owned(),
                    entity_type: Some("Person".to_owned()),
                    email: Some("tanaka-person@example.com".to_owned()),
                    observations: Vec::new(),
                },
                SeedEntityInput {
                    name: "鈴木".to_owned(),
                    entity_type: Some("Company".to_owned()),
                    email: Some("info@suzuki-co.example.com".to_owned()),
                    observations: Vec::new(),
                },
                SeedEntityInput {
                    name: "田中太郎さん".to_owned(),
                    entity_type: Some("Person".to_owned()),
                    email: Some("taro@example.com".to_owned()),
                    observations: Vec::new(),
                },
                SeedEntityInput {
                    name: "Alice Smith".to_owned(),
                    entity_type: Some("Company".to_owned()),
                    email: Some("info@alice-smith.example.com".to_owned()),
                    observations: Vec::new(),
                },
            ],
        )
        .unwrap();

        assert_eq!(results.len(), 4);
        // All 4 must be created cleanly (never resolved onto opposite type or SkippedAmbiguous).
        for item in &results {
            assert!(
                matches!(item.outcome, SeedEntityOutcome::Created { .. }),
                "{}: {:?}",
                item.input_name,
                item.outcome
            );
        }
        for existing_id in [
            "tanaka_co",
            "suzuki_person",
            "tanaka_taro_co",
            "alice_smith_person",
        ] {
            let identity =
                solstone_core_entity::read_entity_identity(temporary.path(), existing_id)
                    .unwrap()
                    .unwrap();
            assert_eq!(identity.value().get("emails"), None, "{existing_id}");
        }
        assert!(
            !temporary.path().join("entities/ambiguities.jsonl").exists(),
            "cross-type 4+ char polite pairs must not record false ambiguity rows"
        );
    }
}

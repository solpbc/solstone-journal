// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read models derived from day-scoped detected-entity records.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::{Map, Value, json};
use solstone_core_entity::hidden_names::{
    HiddenBy, HiddenName, HiddenNames, HideUndecidable, facet_hidden_keys, hidden_name_key,
    read_hidden_names,
};
use solstone_core_entity::{IdentityObservation, observe_contained_entity_identity};
#[cfg(all(test, not(feature = "full-tests")))]
use solstone_core_entity_matching::EntityNameMatchOutcome;
#[cfg(all(test, feature = "full-tests"))]
use solstone_core_entity_matching::MatchTier;
use solstone_core_entity_matching::{
    EntityNameCandidate, KindKeys, NameOf, NameSpelling, SpellingRelation,
    normalize_resolution_query,
};
#[cfg(all(test, feature = "full-tests"))]
use solstone_core_entity_matching::{EntityNameMatchOutcome, find_matching_entity_detailed};
use solstone_core_journal_io::{DirEntryKind, contained_path, list_dir_entries};

use super::detected_entities::{read_detected_entities, read_detected_entities_strict};
use super::error::{FacetEntityWriteError, FacetStoreError};
use super::facet_entities::list_scoped_facet_entities;
use super::relationship_scans::enrich_relationship_with_journal;

#[cfg(all(test, feature = "full-tests"))]
const FUZZY_THRESHOLD: f64 = 90.0;

/// Whether an attached-entity match is confident enough to drop a detection from
/// the owner's review list.
///
/// **The deciding tier decides, not whether the outcome was single or ambiguous.**
///
/// A high-confidence tier (exact, case-insensitive, email, slug) suppresses, and
/// that holds for an ambiguity too: two attached entities colliding on an exact
/// name means the detected name genuinely *is* attached, the open question is
/// only which one it is. That question belongs to the ambiguity and
/// merge-candidate surfaces, not to a list whose contract is "names no attached
/// entity covers."
///
/// A heuristic tier (first-word, token-subset, prefix, fuzzy) does **not**
/// suppress, and this is the correction: those tiers are a *guess*, and hiding a
/// row on a guess removes it from the one surface where the owner could notice
/// the mistake. Suppression is invisible by construction — unlike a false merge,
/// it leaves no wrong record to find. Measured at 9.5% of distinct detection
/// names in a 30-day window before this changed.
#[cfg(all(test, not(feature = "full-tests")))]
fn suppresses_detection(outcome: &EntityNameMatchOutcome) -> bool {
    match outcome {
        EntityNameMatchOutcome::Matched { tier, .. }
        | EntityNameMatchOutcome::Ambiguous { tier, .. } => tier.is_high_confidence(),
        EntityNameMatchOutcome::NoMatch => false,
    }
}

/// A facet's recent detections, as the Entities page lists them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DetectedRecent {
    /// Names no attached or hidden entity covers and the owner hasn't hidden,
    /// one row per type and name, newest first.
    pub detected: Vec<Value>,
    /// Every name the owner hid in the facet, in the order they were hidden,
    /// with its type, count and last day from the recent rows (null when it
    /// wasn't detected recently). Names a hidden entity keeps hidden are not
    /// here: they are reached through the entity.
    pub hidden: Vec<Value>,
}

/// Load recent detections: names attached and hidden entities cover leave
/// the list, and the owner's hidden names come back separately. When what
/// the facet hides can't be read, nothing is listed and the error says so.
pub fn load_detected_entities_recent(
    journal_root: &Path,
    facet_dir: &str,
    days: i64,
) -> Result<DetectedRecent, FacetEntityWriteError> {
    load_detected_entities_recent_at(journal_root, facet_dir, days, Timestamp::now())
}

/// [`load_detected_entities_recent`] relative to an explicit instant.
pub fn load_detected_entities_recent_at(
    journal_root: &Path,
    facet_dir: &str,
    days: i64,
    now: Timestamp,
) -> Result<DetectedRecent, FacetEntityWriteError> {
    let hidden_names = match read_hidden_names(journal_root, facet_dir) {
        HiddenNames::Damaged { path, detail } => {
            return Err(HideUndecidable::HiddenNames { path, detail }.into());
        }
        HiddenNames::Absent => Vec::new(),
        HiddenNames::Present(names) => names,
    };
    let hides = facet_hidden_keys(journal_root, facet_dir)?;
    let covered = exclusion_keys_for_facet(journal_root, facet_dir)?;
    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
        .date();
    let cutoff = cutoff_day(today, days);
    let mut verdicts: HashMap<(String, String), Verdict> = HashMap::new();
    let mut detected: Vec<Value> = Vec::new();
    let mut detected_indices: HashMap<(String, String), usize> = HashMap::new();
    let hidden_keys: Vec<String> = hidden_names.iter().map(HiddenName::key).collect();
    // The types it came up as and the days it did, both latest first.
    let mut hidden_seen: Vec<(Vec<String>, Vec<String>)> =
        vec![Default::default(); hidden_names.len()];

    for day in detected_days(journal_root, facet_dir)?.into_iter().rev() {
        if day < cutoff {
            continue;
        }
        for entity in read_detected_entities(journal_root, facet_dir, &day)? {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let entity_type = entity
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let verdict = *verdicts
                .entry((entity_type.to_owned(), name.clone()))
                .or_insert_with(|| {
                    if covered.cover(&name, NameOf::typed(Some(entity_type))) {
                        return Verdict::Covered;
                    }
                    match hides.hidden_by_typed(&name, Some(entity_type)) {
                        Some(HiddenBy::Owner) => Verdict::OwnerHidden,
                        Some(HiddenBy::Entity(_)) => Verdict::Covered,
                        None => Verdict::Shown,
                    }
                });
            match verdict {
                Verdict::Covered => continue,
                Verdict::OwnerHidden => {
                    let key = hidden_name_key(&name);
                    if let Some(index) = hidden_keys.iter().position(|hidden| *hidden == key) {
                        let (types, days) = &mut hidden_seen[index];
                        if !entity_type.is_empty() && !types.iter().any(|one| one == entity_type) {
                            types.push(entity_type.to_owned());
                        }
                        // One day can hold the name as a person and as a place.
                        if days.last() != Some(&day) {
                            days.push(day.clone());
                        }
                    }
                    continue;
                }
                Verdict::Shown => {}
            }
            if let Some(&index) = detected_indices.get(&(entity_type.to_owned(), name.clone())) {
                let existing = &mut detected[index];
                let count = existing
                    .get("count")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                existing["count"] = Value::from(count + 1);
                continue;
            }
            detected_indices.insert((entity_type.to_owned(), name.clone()), detected.len());
            detected.push(Value::Object(Map::from_iter([
                ("type".to_owned(), Value::String(entity_type.to_owned())),
                ("name".to_owned(), Value::String(name)),
                (
                    "description".to_owned(),
                    entity
                        .get("description")
                        .cloned()
                        .unwrap_or_else(|| Value::String(String::new())),
                ),
                ("count".to_owned(), Value::from(1)),
                ("last_seen".to_owned(), Value::String(day.clone())),
            ])));
        }
    }
    let hidden = hidden_names
        .into_iter()
        .zip(hidden_seen)
        .map(|(entry, (types, days))| {
            json!({
                "name": entry.name,
                "type": types.first(),
                "types": types,
                "count": (!days.is_empty()).then_some(days.len()),
                "last_seen": days.first(),
                "hidden_at": entry.hidden_at,
            })
        })
        .collect();
    Ok(DetectedRecent { detected, hidden })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// An attached entity, or a hidden one, covers the name.
    Covered,
    /// The owner hid the name.
    OwnerHidden,
    Shown,
}

/// Return every detected name at or after `since`, preserving duplicate rows.
pub fn iter_detected_entity_names_since(
    journal_root: &Path,
    since: &str,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    iter_detected_entity_names_since_with_reader(journal_root, since, None, read_detected_entities)
}

/// Read one detected-day file strictly, returning names in source-row order.
pub fn read_detected_entity_names_strict(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<String>, FacetEntityWriteError> {
    read_detected_entities_strict(journal_root, facet_dir, day).map(|entities| {
        entities
            .into_iter()
            .map(|entity| {
                entity
                    .get("name")
                    .and_then(Value::as_str)
                    .expect("strict detected reader requires a name")
                    .trim()
                    .to_owned()
            })
            .collect()
    })
}

/// Read one detected-day file strictly, returning `(name, type)` pairs in source-row order.
pub fn read_detected_entity_names_and_types_strict(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<(String, String)>, FacetEntityWriteError> {
    read_detected_entities_strict(journal_root, facet_dir, day).map(|entities| {
        entities
            .into_iter()
            .map(|entity| {
                let name = entity
                    .get("name")
                    .and_then(Value::as_str)
                    .expect("strict detected reader requires a name")
                    .trim()
                    .to_owned();
                let entity_type = entity
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                (name, entity_type)
            })
            .collect()
    })
}

/// Return every strictly-valid detected name at or after `since`, optionally within one facet.
pub fn iter_detected_entity_names_since_strict(
    journal_root: &Path,
    since: &str,
    facet: Option<&str>,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    iter_detected_entity_names_since_with_reader(
        journal_root,
        since,
        facet,
        read_detected_entities_strict,
    )
}

/// Return every strictly-valid detected `(name, type, facet, day)` at or after `since`,
/// optionally within one facet.
pub fn iter_detected_entity_names_and_types_since_strict(
    journal_root: &Path,
    since: &str,
    facet: Option<&str>,
) -> Result<Vec<(String, String, String, String)>, FacetEntityWriteError> {
    let mut files = Vec::new();
    let facet_dirs = if let Some(facet) = facet {
        vec![facet.to_owned()]
    } else {
        let facets = contained_path(journal_root, "facets")
            .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
        list_dir_entries(&facets)
            .map_err(FacetStoreError::from)?
            .into_iter()
            .filter(|facet| facet.kind == DirEntryKind::Directory)
            .map(|facet| facet.name.to_string_lossy().into_owned())
            .collect()
    };
    for facet_dir in facet_dirs {
        for day in detected_days(journal_root, &facet_dir)? {
            if day.as_str() >= since {
                files.push((facet_dir.clone(), day));
            }
        }
    }
    files.sort();

    let mut rows = Vec::new();
    for (facet, day) in files {
        for entity in read_detected_entities_strict(journal_root, &facet, &day)? {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if !name.is_empty() {
                let entity_type = entity
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                rows.push((
                    name.to_owned(),
                    entity_type.to_owned(),
                    facet.clone(),
                    day.clone(),
                ));
            }
        }
    }
    Ok(rows)
}

fn iter_detected_entity_names_since_with_reader(
    journal_root: &Path,
    since: &str,
    requested_facet: Option<&str>,
    reader: fn(&Path, &str, &str) -> Result<Vec<Value>, FacetEntityWriteError>,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    let mut files = Vec::new();
    let facet_dirs = if let Some(facet) = requested_facet {
        vec![facet.to_owned()]
    } else {
        let facets = contained_path(journal_root, "facets")
            .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
        list_dir_entries(&facets)
            .map_err(FacetStoreError::from)?
            .into_iter()
            .filter(|facet| facet.kind == DirEntryKind::Directory)
            .map(|facet| facet.name.to_string_lossy().into_owned())
            .collect()
    };
    for facet_dir in facet_dirs {
        for day in detected_days(journal_root, &facet_dir)? {
            if day.as_str() >= since {
                files.push((facet_dir.clone(), day));
            }
        }
    }
    files.sort();

    let mut names = Vec::new();
    for (facet, day) in files {
        for entity in reader(journal_root, &facet, &day)? {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if !name.is_empty() {
                names.push((name.to_owned(), facet.clone(), day.clone()));
            }
        }
    }
    Ok(names)
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn exclusion_tier(
    journal_root: &Path,
    facet_dir: &str,
    detected_name: &str,
) -> Result<Option<MatchTier>, FacetEntityWriteError> {
    Ok(
        match find_matching_entity_detailed(
            detected_name,
            &exclusion_candidates(journal_root, facet_dir)?,
            FUZZY_THRESHOLD,
        ) {
            EntityNameMatchOutcome::Matched { tier, .. }
            | EntityNameMatchOutcome::Ambiguous { tier, .. } => Some(tier),
            EntityNameMatchOutcome::NoMatch => None,
        },
    )
}

pub(crate) fn cutoff_day(local_today: Date, days: i64) -> String {
    solstone_core_time::day_key(
        local_today
            .checked_sub(jiff::Span::new().days(days))
            .expect("cutoff day is a real date"),
    )
}

fn exclusion_keys_for_facet(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<KindKeys, FacetEntityWriteError> {
    let scoped = list_scoped_facet_entities(journal_root, facet_dir, false, true)?;
    let has_attached_person = scoped.iter().any(|entity| {
        let entity_type = entity
            .identity
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        entity_type.is_empty() || entity_type.eq_ignore_ascii_case("Person")
    });
    let has_attached_principal = scoped
        .iter()
        .any(|entity| entity.identity.get("is_principal").and_then(Value::as_bool) == Some(true));
    let mut polite_guards = if has_attached_person || has_attached_principal {
        solstone_core_entity::load_journal_polite_guards(journal_root)
            .map_err(FacetEntityWriteError::EntityStore)?
    } else {
        solstone_core_entity_matching::PoliteGuards::new()
    };
    let mut covered = KindKeys::default();
    let mut staged_persons = Vec::new();
    for entity in scoped {
        let enriched =
            enrich_relationship_with_journal(&entity.relationship, Some(&entity.identity));
        let Some(name) = enriched
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        let entity_type = enriched
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let is_person = entity_type.is_empty() || entity_type.eq_ignore_ascii_case("Person");
        let is_principal =
            entity.identity.get("is_principal").and_then(Value::as_bool) == Some(true);
        let candidate = EntityNameCandidate {
            id: enriched
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or(Some(entity.entity_id)),
            name: name.to_owned(),
            aka: string_values(enriched.get("aka")),
            emails: string_values(enriched.get("emails")),
        };
        covered
            .of(Some(entity_type))
            .add_candidate_without_polite(&candidate);
        if is_person {
            polite_guards
                .conflicting_titles
                .record_form(&candidate.name);
            for alias in &candidate.aka {
                polite_guards.conflicting_titles.record_form(alias);
            }
            staged_persons.push((candidate, is_principal));
        }
    }
    for (candidate, is_principal) in staged_persons {
        covered
            .of(Some("Person"))
            .add_candidate_with_polite_filter(&candidate, |base| {
                polite_guards.allows_polite_base(true, is_principal, base)
            });
    }
    covered.of(Some("Person")).leave_to_others(&polite_guards);
    Ok(covered)
}

#[cfg(all(test, feature = "full-tests"))]
fn exclusion_candidates(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Vec<EntityNameCandidate>, FacetEntityWriteError> {
    let mut candidates = Vec::new();
    // Every attached link covers its entity's names, a hidden one included: a
    // hidden entity is reached through the entity, never as a detection.
    // Hidden entities' detached links are covered by `facet_hidden_keys`.
    for entity in list_scoped_facet_entities(journal_root, facet_dir, false, true)? {
        let enriched =
            enrich_relationship_with_journal(&entity.relationship, Some(&entity.identity));
        let Some(name) = enriched
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        candidates.push(EntityNameCandidate {
            id: enriched
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or(Some(entity.entity_id)),
            name: name.to_owned(),
            aka: string_values(enriched.get("aka")),
            emails: string_values(enriched.get("emails")),
        });
    }
    Ok(candidates)
}

/// The days one facet has detected entities for, oldest first.
pub fn detected_days(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Vec<String>, FacetEntityWriteError> {
    let directory = contained_path(journal_root, &format!("facets/{facet_dir}/entities"))
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    let mut days: Vec<_> = list_dir_entries(&directory)
        .map_err(FacetStoreError::from)?
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::File)
        .filter_map(|entry| {
            let stem = entry.path.file_stem()?.to_str()?;
            (entry
                .path
                .extension()
                .and_then(|extension| extension.to_str())
                == Some("jsonl")
                && stem.len() == 8
                && stem.chars().all(|character| character.is_ascii_digit()))
            .then(|| stem.to_owned())
        })
        .collect();
    days.sort();
    Ok(days)
}

/// Reference to an entity link in a facet for detected activity lookup.
pub struct DetectedLinkRef<'a> {
    pub relationship_dir: &'a str,
    pub entity_dir: &'a str,
    pub entity_id: &'a str,
    /// The entity's type: a person's days never count for a place of the same
    /// name, nor a place's for a person.
    pub entity_type: Option<&'a str>,
    /// Its saved record, for its names. Without a name the link answers to its
    /// ids alone. A person's days are only those of someone who can be them, not
    /// of everyone whose name has their id.
    pub identity: &'a Value,
    /// Best YYYYMMDD already known from last_seen and source_day.
    /// Caller has already dropped days later than today.
    pub established_day: Option<&'a str>,
}

/// The slug a numbered id's rows are written under, when it's numbered because
/// something it's apart from holds the id it would have had: the city saved as
/// `austin__place_2` after the owner made `austin__place` a person.
fn slug_behind_number(link: &DetectedLinkRef<'_>, namesakes: &mut Namesakes<'_>) -> Option<String> {
    let (first_id, number) = link.entity_id.rsplit_once('_')?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let holder = namesakes.in_folder(first_id)?;
    if !solstone_core_entity_matching::types_apart(link.entity_type, holder.entity_type.as_deref())
    {
        return None;
    }
    // "Studio 2" has a numbered id of its own.
    let name = link.identity.get("name").and_then(Value::as_str)?;
    let slug = solstone_core_entity_matching::id_name_slug(first_id);
    (solstone_core_entity_matching::entity_slug(name) == slug).then(|| slug.to_owned())
}

/// Look up detected activity days for entity links in one facet.
pub fn load_detected_link_days(
    journal_root: &Path,
    facet_dir: &str,
    links: &[DetectedLinkRef<'_>],
    today: &str,
) -> Result<HashMap<String, String>, FacetEntityWriteError> {
    let mut namesakes = Namesakes::of(journal_root);
    let mut found =
        load_detected_link_days_by_set(journal_root, facet_dir, &[links], today, &mut namesakes)?;
    Ok(found.pop().unwrap_or_default())
}

/// [`load_detected_link_days`] for several sets of links in one facet, each
/// answered as if it were asked for alone, reading a day's file at most once. A
/// caller going through several facets passes them all the same `namesakes`.
pub fn load_detected_link_days_by_set(
    journal_root: &Path,
    facet_dir: &str,
    sets: &[&[DetectedLinkRef<'_>]],
    today: &str,
    namesakes: &mut Namesakes<'_>,
) -> Result<Vec<HashMap<String, String>>, FacetEntityWriteError> {
    if sets.iter().all(|links| links.is_empty()) {
        return Ok(vec![HashMap::new(); sets.len()]);
    }

    let days = detected_days(journal_root, facet_dir)?;
    if days.is_empty() {
        return Ok(vec![HashMap::new(); sets.len()]);
    }

    let mut sets: Vec<_> = sets
        .iter()
        .map(|links| DetectedLinkDays::new(links, namesakes))
        .collect();
    for stem in days.iter().rev() {
        if stem.as_str() > today {
            continue;
        }

        for set in &mut sets {
            set.settle(stem);
        }
        if sets.iter().all(|set| set.pending.is_empty()) {
            break;
        }

        let rows = match read_detected_entities(journal_root, facet_dir, stem) {
            Ok(rows) => rows,
            Err(error) => {
                log::warn!(
                    "skipped unreadable detected-entity day file facet={facet_dir} day={stem}: {error}"
                );
                continue;
            }
        };

        for set in sets.iter_mut().filter(|set| !set.pending.is_empty()) {
            set.count(&rows, stem, namesakes);
        }
    }

    Ok(sets.into_iter().map(|set| set.detected).collect())
}

/// Everybody in the journal by the name they have now, to tell whose a row is
/// when its id doesn't: an id stays when its entity is renamed. They are read
/// only once a link doesn't plainly answer to a row, and each at most once.
pub struct Namesakes<'a> {
    journal_root: &'a Path,
    entities_dir: Option<PathBuf>,
    by_folder: HashMap<String, Option<Rc<Namesake>>>,
    by_name: Option<HashMap<String, Vec<Rc<Namesake>>>>,
}

struct Namesake {
    entity_id: String,
    name: String,
    entity_type: Option<String>,
}

impl<'a> Namesakes<'a> {
    pub fn of(journal_root: &'a Path) -> Self {
        Self {
            journal_root,
            entities_dir: contained_path(journal_root, "entities").ok(),
            by_folder: HashMap::new(),
            by_name: None,
        }
    }

    fn in_folder(&mut self, folder: &str) -> Option<Rc<Namesake>> {
        if let Some(read) = self.by_folder.get(folder) {
            return read.clone();
        }
        let read = match observe_contained_entity_identity(
            self.journal_root,
            self.entities_dir.as_deref()?,
            folder,
        ) {
            Ok(IdentityObservation::Present(identity)) => {
                let text = |key: &str| identity.value().get(key).and_then(Value::as_str);
                Some(Rc::new(Namesake {
                    entity_id: identity.entity_id().to_owned(),
                    name: normalize_resolution_query(text("name").unwrap_or_default()),
                    entity_type: text("type").map(str::to_owned),
                }))
            }
            _ => None,
        };
        self.by_folder.insert(folder.to_owned(), read.clone());
        read
    }

    /// Everybody whose name can be `name`, going by its letters alone.
    fn called(&mut self, name: &str) -> &[Rc<Namesake>] {
        let letters = |name: &str| NameSpelling::new(name).letters().to_owned();
        if self.by_name.is_none() {
            let folders = self
                .entities_dir
                .as_deref()
                .and_then(|entities| list_dir_entries(entities).ok())
                .unwrap_or_default();
            let mut by_name: HashMap<_, Vec<_>> = HashMap::new();
            for folder in folders {
                if folder.kind == DirEntryKind::Directory
                    && let Some(one) = self.in_folder(&folder.name.to_string_lossy())
                {
                    by_name.entry(letters(&one.name)).or_default().push(one);
                }
            }
            self.by_name = Some(by_name);
        }
        let named = self.by_name.as_ref();
        let named = named.and_then(|names| names.get(&letters(name)));
        named.map_or(&[], Vec::as_slice)
    }
}

/// A link under one of the ids its entity's rows can have.
struct KeyedLink<'a> {
    link: &'a DetectedLinkRef<'a>,
    name: Option<Rc<str>>,
    /// Whether the id is one of the link's own, not only its name's slug.
    holds: bool,
}

impl KeyedLink<'_> {
    /// Whether a row can be about this link's entity. A row's id is only its
    /// name's slug, which an entity keeps after a rename and two names can
    /// share. So a row belongs to whoever has its name, a person for a person's
    /// row and anything else for the rest, and to whoever holds the id only
    /// while nobody does, if they can be who it names. `person` is the name in a
    /// person's row, which can be another spelling of theirs when it's nobody's
    /// very name.
    fn answers_to(
        &self,
        name: Option<&str>,
        entity_type: Option<&str>,
        person: Option<&NameSpelling>,
        namesakes: &mut Namesakes<'_>,
    ) -> bool {
        use solstone_core_entity_matching::{entity_type_is_person, type_distance};

        let (Some(name), Some(own_name)) = (name, self.name.as_deref()) else {
            return self.holds;
        };
        let own_side = |own_type: Option<&str>| {
            entity_type_is_person(own_type) == entity_type_is_person(entity_type)
        };
        let respelled = |own_name: &str| {
            person.is_some_and(|person| {
                person.relation(&NameSpelling::new(own_name)) == SpellingRelation::Same
            })
        };
        let exact = own_name == name && own_side(self.link.entity_type);
        let named = exact || (own_side(self.link.entity_type) && respelled(own_name));
        let can_be_them = || {
            person.is_none_or(|person| {
                !entity_type_is_person(self.link.entity_type)
                    || person.to_id_holder(solstone_core_entity::identity_names(self.link.identity))
                        == SpellingRelation::Same
            })
        };
        if !named && !(self.holds && can_be_them()) {
            return false;
        }
        let distance = type_distance(entity_type, self.link.entity_type);
        if exact && self.holds && distance == Some(0) {
            return true;
        }
        let others: Vec<_> = namesakes
            .called(name)
            .iter()
            .filter(|other| {
                other.entity_id != self.link.entity_id
                    && own_side(other.entity_type.as_deref())
                    && (other.name == name || (!exact && respelled(&other.name)))
            })
            .collect();
        if !exact && others.iter().any(|other| other.name == name) {
            return false;
        }
        let mut others = others
            .iter()
            .map(|other| type_distance(entity_type, other.entity_type.as_deref()));
        if !named {
            others.next().is_none()
        } else if self.holds {
            others.all(|other| other >= distance)
        } else {
            others.all(|other| other > distance)
        }
    }
}

/// One set of links while a facet's days are read, newest first.
struct DetectedLinkDays<'a> {
    by_id: HashMap<Cow<'a, str>, Vec<KeyedLink<'a>>>,
    detected: HashMap<String, String>,
    pending: &'a [DetectedLinkRef<'a>],
}

impl<'a> DetectedLinkDays<'a> {
    fn new(links: &'a [DetectedLinkRef<'a>], namesakes: &mut Namesakes<'_>) -> Self {
        // Any of the names can refer to more than one relationship. A row's id is
        // its name's slug, which a place's own id only starts with.
        // Visit each name's matches only on its newest day.
        let mut by_id: HashMap<Cow<'a, str>, Vec<KeyedLink<'a>>> = HashMap::new();
        for link in links {
            let mut keys = BTreeSet::from([
                Cow::Borrowed(link.relationship_dir),
                Cow::Borrowed(link.entity_dir),
                Cow::Borrowed(link.entity_id),
                Cow::Borrowed(solstone_core_entity_matching::id_name_slug(link.entity_id)),
            ]);
            keys.extend(slug_behind_number(link, namesakes).map(Cow::Owned));
            let saved_name = link.identity.get("name").and_then(Value::as_str);
            let name: Option<Rc<str>> =
                saved_name.map(|name| normalize_resolution_query(name).into());
            let slug = saved_name
                .map(solstone_core_entity_matching::entity_slug)
                .filter(|slug| !slug.is_empty() && !keys.contains(slug.as_str()))
                .map(|slug| (Cow::Owned(slug), false));
            for (key, holds) in keys.into_iter().map(|key| (key, true)).chain(slug) {
                by_id.entry(key).or_default().push(KeyedLink {
                    link,
                    name: name.clone(),
                    holds,
                });
            }
        }
        Self {
            by_id,
            detected: HashMap::new(),
            pending: links,
        }
    }

    /// Pass over the links a day this old can't change. A link settled for
    /// this day is settled for every older day too. This only stops the scan.
    /// A file opened for another link of the set still contributes matches for
    /// links with an established day.
    fn settle(&mut self, stem: &str) {
        while let Some((link, rest)) = self.pending.split_first()
            && (self.detected.contains_key(link.relationship_dir)
                || link.established_day.is_some_and(|est| est >= stem))
        {
            self.pending = rest;
        }
    }

    fn count(&mut self, rows: &[Value], stem: &str, namesakes: &mut Namesakes<'_>) {
        for row in rows {
            let Some(id) = row.get("id").and_then(Value::as_str) else {
                continue;
            };
            let Some((id, named)) = self.by_id.remove_entry(id) else {
                continue;
            };
            let row_type = row.get("type").and_then(Value::as_str);
            let written = row.get("name").and_then(Value::as_str);
            let row_name = written
                .map(normalize_resolution_query)
                .filter(|name| !name.is_empty());
            let person = written
                .filter(|_| solstone_core_entity::entity_type_is_person(row_type))
                .map(NameSpelling::new);
            let (named, mut left): (Vec<_>, Vec<_>) = named.into_iter().partition(|link| {
                let name = row_name.as_deref();
                link.answers_to(name, row_type, person.as_ref(), namesakes)
            });
            let distance = |keyed: &KeyedLink<'_>| {
                solstone_core_entity_matching::type_distance(row_type, keyed.link.entity_type)
            };
            // With a place and a person of the name here, a company's row is
            // the place's.
            let nearest = named.iter().filter_map(&distance).min();
            let place_here = named.iter().any(|keyed| {
                solstone_core_entity_matching::entity_type_is_place(keyed.link.entity_type)
            });
            let (found, passed): (Vec<_>, Vec<_>) = named.into_iter().partition(|link| {
                distance(link).is_some_and(|d| !place_here || Some(d) == nearest)
            });
            left.extend(passed);
            for keyed in found {
                self.detected
                    .entry(keyed.link.relationship_dir.to_owned())
                    .or_insert_with(|| stem.to_owned());
            }
            if !left.is_empty() {
                self.by_id.insert(id, left);
            }
        }
    }
}

fn string_values(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

// Classified ROUTINE, not full: `not(feature = "full-tests")` is the sanctioned
// form in this crate for a test that must run on every `make ci` (the
// CI topology check forbids an unclassified `#[cfg(test)]` here, and
// `unit_tests.rs` is the existing precedent). These are pure-logic assertions
// with no filesystem, so they belong on the routine leg: the behaviour they pin
// is what an owner sees, and it should not wait for `ci-full` to be checked.
#[cfg(all(test, not(feature = "full-tests")))]
mod suppression_tests {
    use super::suppresses_detection;
    use solstone_core_entity_matching::{
        EntityNameCandidate, EntityNameMatchOutcome, ExclusionKeys, MatchTier, PoliteCandidateMeta,
        find_matching_entity_detailed_with_polite,
    };

    #[test]
    fn indexed_exclusion_agrees_with_matcher_tiers() {
        let candidates = vec![
            EntityNameCandidate {
                id: Some("sunstone-app".into()),
                name: "Sunstone App".into(),
                aka: vec!["Sunstone".into()],
                emails: vec!["Team@Solpbc.Org".into()],
            },
            EntityNameCandidate {
                id: None,
                name: "Solstone".into(),
                aka: vec!["Sunstone".into()],
                emails: vec![],
            },
            EntityNameCandidate {
                id: Some("tian_zhong".into()),
                name: "田中".into(),
                aka: vec![],
                emails: vec![],
            },
            EntityNameCandidate {
                id: Some("gim_seo_yeon".into()),
                name: "김서연".into(),
                aka: vec![],
                emails: vec![],
            },
            EntityNameCandidate {
                id: Some("neibeo".into()),
                name: "네이버".into(),
                aka: vec![],
                emails: vec![],
            },
        ];
        let keys = ExclusionKeys::from_candidates(&candidates);
        let person_meta = vec![PoliteCandidateMeta::person(false); candidates.len()];
        for name in [
            "Sunstone App",
            "sunstone app",
            "Sunstone",
            "sunstone-app",
            "Team@Solpbc.Org",
            "team@solpbc.org",
            "Solstone",
            "solstone",
            "Sunston",
            "Unrelated Person",
            "田中",
            "田中さん",
            "田中様",
            "田中部長",
            "김서연",
            "김서연님",
            "김서연 씨",
            "김서연 과장님",
            "네이버",
            "네이버 대표님",
            "",
        ] {
            let expected = suppresses_detection(&find_matching_entity_detailed_with_polite(
                name,
                &candidates,
                &person_meta,
                90.0,
            ));
            assert_eq!(keys.contains(name), expected, "{name}");
        }
    }

    fn matched(tier: MatchTier) -> EntityNameMatchOutcome {
        EntityNameMatchOutcome::Matched {
            candidate_index: 0,
            tier,
        }
    }

    fn ambiguous(tier: MatchTier) -> EntityNameMatchOutcome {
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: vec![0, 1],
        }
    }

    #[test]
    fn only_a_high_confidence_match_suppresses_a_detection() {
        for tier in [
            MatchTier::Exact,
            MatchTier::CaseInsensitive,
            MatchTier::Email,
            MatchTier::Slug,
        ] {
            assert!(
                suppresses_detection(&matched(tier)),
                "{tier:?} is high confidence and should suppress"
            );
        }

        for tier in [
            MatchTier::FirstWord,
            MatchTier::TokenSubset,
            MatchTier::Prefix,
            MatchTier::Fuzzy,
        ] {
            assert!(
                !suppresses_detection(&matched(tier)),
                "{tier:?} is a heuristic guess and must not hide the detection"
            );
        }
    }

    #[test]
    fn ambiguity_follows_its_deciding_tier_too() {
        // A high-confidence ambiguity means the name genuinely IS attached and
        // only "which one" is open -- that belongs to the ambiguity and
        // merge-candidate surfaces, so the row still suppresses here.
        for tier in [
            MatchTier::Exact,
            MatchTier::CaseInsensitive,
            MatchTier::Email,
            MatchTier::Slug,
        ] {
            assert!(
                suppresses_detection(&ambiguous(tier)),
                "an exact-key collision at {tier:?} is still an attached name"
            );
        }

        // A heuristic ambiguity is a guess that could not even pick a winner.
        for tier in [
            MatchTier::FirstWord,
            MatchTier::TokenSubset,
            MatchTier::Prefix,
            MatchTier::Fuzzy,
        ] {
            assert!(
                !suppresses_detection(&ambiguous(tier)),
                "a heuristic ambiguity at {tier:?} must reach the owner"
            );
        }
    }

    #[test]
    fn no_match_does_not_suppress() {
        assert!(!suppresses_detection(&EntityNameMatchOutcome::NoMatch));
    }

    #[test]
    fn detections_reach_all_matching_links_until_the_whole_facet_is_resolved() {
        use super::{DetectedLinkRef, load_detected_link_days};

        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("facets/team/entities");
        std::fs::create_dir_all(&dir).unwrap();
        let row = r#"{"id":"shared","type":"Person"}"#;
        for day in ["20260101", "20260102", "20260103"] {
            std::fs::write(dir.join(format!("{day}.jsonl")), row).unwrap();
        }
        let links = [
            DetectedLinkRef {
                relationship_dir: "shared",
                entity_dir: "a",
                entity_id: "a",
                entity_type: None,
                identity: &serde_json::Value::Null,
                established_day: Some("20260102"),
            },
            DetectedLinkRef {
                relationship_dir: "second",
                entity_dir: "shared",
                entity_id: "b",
                entity_type: None,
                identity: &serde_json::Value::Null,
                established_day: None,
            },
            DetectedLinkRef {
                relationship_dir: "third",
                entity_dir: "c",
                entity_id: "shared",
                entity_type: None,
                identity: &serde_json::Value::Null,
                established_day: None,
            },
            DetectedLinkRef {
                relationship_dir: "unseen",
                entity_dir: "unseen",
                entity_id: "unseen",
                entity_type: None,
                identity: &serde_json::Value::Null,
                established_day: None,
            },
        ];
        let read =
            |n| load_detected_link_days(tmp.path(), "team", &links[..n], "20260102").unwrap();
        assert!(read(1).is_empty());
        for day in ["20260102", "20260101"] {
            let days = read(4);
            assert_eq!(days.len(), 3);
            for key in ["shared", "second", "third"] {
                assert_eq!(days[key], day);
            }
            std::fs::remove_file(dir.join(format!("{day}.jsonl"))).unwrap();
        }
        assert!(read(4).is_empty());
    }

    #[test]
    fn sets_of_links_read_together_answer_as_each_does_alone() {
        use super::{DetectedLinkRef, load_detected_link_days, load_detected_link_days_by_set};

        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("facets/team/entities");
        std::fs::create_dir_all(&dir).unwrap();
        for (day, row) in [
            ("20260101", r#"{"id":"ada","type":"Person"}"#),
            ("20260102", r#"{"id":"austin","type":"Company"}"#),
            ("20260103", r#"{"id":"ada","type":"Person"}"#),
        ] {
            std::fs::write(dir.join(format!("{day}.jsonl")), row).unwrap();
        }
        let link = |id, entity_type, established_day| {
            [DetectedLinkRef {
                relationship_dir: id,
                entity_dir: id,
                entity_id: id,
                entity_type: Some(entity_type),
                identity: &serde_json::Value::Null,
                established_day,
            }]
        };
        // The person and the place both answer to the company's row, but only
        // the place would if they were asked for as one set.
        let person = link("austin", "Person", None);
        let place = link("austin__place", "Place", None);
        let ada = link("ada", "Person", Some("20260102"));
        let sets: [&[_]; 4] = [&person, &place, &ada, &[]];
        let mut names = super::Namesakes::of(tmp.path());
        let together =
            load_detected_link_days_by_set(tmp.path(), "team", &sets, "20260103", &mut names)
                .unwrap();
        let alone: Vec<_> = sets
            .iter()
            .map(|links| load_detected_link_days(tmp.path(), "team", links, "20260103").unwrap())
            .collect();
        assert_eq!(together, alone);
        assert_eq!(together[0]["austin"], "20260102");
        assert_eq!(together[1]["austin__place"], "20260102");
        assert_eq!(together[2]["ada"], "20260103");
        assert!(together[3].is_empty());
    }

    #[test]
    fn load_detected_link_days_warns_once_for_an_unreadable_file() {
        use std::sync::Mutex;
        use std::sync::Once;

        static WARN_MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());
        static INIT: Once = Once::new();

        struct TestLogger;
        impl log::Log for TestLogger {
            fn enabled(&self, metadata: &log::Metadata) -> bool {
                metadata.level() <= log::Level::Warn
            }
            fn log(&self, record: &log::Record) {
                if record.level() == log::Level::Warn
                    && let Ok(mut msgs) = WARN_MESSAGES.lock()
                {
                    msgs.push(record.args().to_string());
                }
            }
            fn flush(&self) {}
        }

        INIT.call_once(|| {
            let _ = log::set_logger(&TestLogger);
            log::set_max_level(log::LevelFilter::Warn);
        });

        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        let facet = "work";
        let entities_dir = root.join(format!("facets/{facet}/entities"));
        std::fs::create_dir_all(&entities_dir).unwrap();

        let bad_day = "20260920";
        let good_day = "20260910";
        let today = "20260930";

        std::fs::write(entities_dir.join(format!("{bad_day}.jsonl")), [0xff, 0xfe]).unwrap();
        std::fs::write(
            entities_dir.join(format!("{good_day}.jsonl")),
            b"{\"id\":\"ida\",\"name\":\"Ida\",\"type\":\"Person\"}\n",
        )
        .unwrap();

        let links = [super::DetectedLinkRef {
            relationship_dir: "ida",
            entity_dir: "ida",
            entity_id: "ida",
            entity_type: None,
            identity: &serde_json::json!({"name": "Ida"}),
            established_day: None,
        }];

        if let Ok(mut msgs) = WARN_MESSAGES.lock() {
            msgs.clear();
        }

        let result = super::load_detected_link_days(root, facet, &links, today).unwrap();
        assert_eq!(result.get("ida").map(String::as_str), Some(good_day));

        let msgs = WARN_MESSAGES.lock().unwrap();
        let matching_warns = msgs
            .iter()
            .filter(|msg| msg.contains(facet) && msg.contains(bad_day))
            .count();
        assert_eq!(matching_warns, 1);
        drop(msgs);

        // Several sets of links share one read of the file.
        WARN_MESSAGES.lock().unwrap().clear();
        let sets: [&[_]; 2] = [&links, &links];
        let mut names = super::Namesakes::of(root);
        let results =
            super::load_detected_link_days_by_set(root, facet, &sets, today, &mut names).unwrap();
        assert_eq!(results[0], result);
        assert_eq!(results[1], result);
        let msgs = WARN_MESSAGES.lock().unwrap();
        let shared_warns = msgs
            .iter()
            .filter(|msg| msg.contains(facet) && msg.contains(bad_day))
            .count();
        assert_eq!(shared_warns, 1);
    }

    #[test]
    fn recent_detections_respect_cross_type_and_colliding_principal_polite_guards() {
        use super::load_detected_entities_recent_at;
        use jiff::Timestamp;
        use serde_json::json;

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        crate::create_facet(root, "work", "Work", "", "", "", None).unwrap();

        let write_attached = |id: &str, identity: serde_json::Value| {
            let e = root.join("entities").join(id);
            std::fs::create_dir_all(&e).unwrap();
            std::fs::write(e.join("entity.json"), identity.to_string()).unwrap();
            let l = root.join("facets/work/entities").join(id);
            std::fs::create_dir_all(&l).unwrap();
            std::fs::write(l.join("entity.json"), json!({"entity_id": id}).to_string()).unwrap();
        };

        // Attached principal "김민수" + journal colleague "김민수 과장" (unattached in work).
        write_attached(
            "gim_min_su",
            json!({"id": "gim_min_su", "name": "김민수", "type": "Person", "is_principal": true}),
        );
        let col = root.join("entities/gim_min_su_gwa_jang");
        std::fs::create_dir_all(&col).unwrap();
        std::fs::write(
            col.join("entity.json"),
            json!({"id": "gim_min_su_gwa_jang", "name": "김민수 과장", "type": "Person"})
                .to_string(),
        )
        .unwrap();

        // Attached Company("田中") and attached Person("鈴木さん") + hidden Place("渋谷").
        write_attached(
            "tian_zhong_co",
            json!({"id": "tian_zhong_co", "name": "田中", "type": "Company"}),
        );
        write_attached(
            "ling_mu_san",
            json!({"id": "ling_mu_san", "name": "鈴木さん", "type": "Person"}),
        );
        write_attached(
            "shibuya_place",
            json!({"id": "shibuya_place", "name": "渋谷", "type": "Place", "blocked": true}),
        );
        // Hidden/blocked Person("佐藤さん") must hide Person("佐藤") but not Company("佐藤").
        write_attached(
            "sato_san_hidden",
            json!({"id": "sato_san_hidden", "name": "佐藤さん", "type": "Person", "blocked": true}),
        );

        let rows = [
            json!({"type": "Person", "name": "김민수", "description": "owner exact"}),
            json!({"type": "Person", "name": "김민수님", "description": "colliding polite"}),
            json!({"type": "Person", "name": "田中さん", "description": "person vs company"}),
            json!({"type": "Company", "name": "鈴木", "description": "company vs polite person"}),
            json!({"type": "Person", "name": "鈴木", "description": "person vs polite person"}),
            json!({"type": "Person", "name": "渋谷さん", "description": "person vs hidden place"}),
            json!({"type": "Company", "name": "佐藤", "description": "company vs blocked polite person"}),
            json!({"type": "Person", "name": "佐藤", "description": "person vs blocked polite person"}),
        ]
        .map(|v| v.to_string())
        .join("\n")
            + "\n";
        std::fs::write(root.join("facets/work/entities/20260929.jsonl"), rows).unwrap();

        let now: Timestamp = "2026-09-30T12:00:00Z".parse().unwrap();
        let recent = load_detected_entities_recent_at(root, "work", 7, now).unwrap();
        let mut shown: Vec<(&str, &str)> = recent
            .detected
            .iter()
            .map(|r| (r["type"].as_str().unwrap(), r["name"].as_str().unwrap()))
            .collect();
        shown.sort();
        assert_eq!(
            shown,
            vec![
                ("Company", "佐藤"),
                ("Company", "鈴木"),
                ("Person", "渋谷さん"),
                ("Person", "田中さん"),
                ("Person", "김민수님"),
            ]
        );

        // Attached Person("山田", aka: ["山田部長"]) + saved Person("山田課長")
        // must NOT suppress Person("山田さん") in Recent Detections.
        write_attached(
            "yamada_bucho",
            json!({"id": "yamada_bucho", "name": "山田", "aka": ["山田部長"], "type": "Person"}),
        );
        let kacho = root.join("entities/yamada_kacho");
        std::fs::create_dir_all(&kacho).unwrap();
        std::fs::write(
            kacho.join("entity.json"),
            json!({"id": "yamada_kacho", "name": "山田課長", "type": "Person"}).to_string(),
        )
        .unwrap();
        std::fs::write(
            root.join("facets/work/entities/20260930.jsonl"),
            format!(
                "{}\n",
                json!({"type": "Person", "name": "山田さん", "description": "ambiguous polite"})
            ),
        )
        .unwrap();
        let recent_conflict = load_detected_entities_recent_at(root, "work", 7, now).unwrap();
        assert!(
            recent_conflict
                .detected
                .iter()
                .any(|r| r["type"] == "Person" && r["name"] == "山田さん"),
            "conflicting role titles must keep 山田さん visible in Recent Detections"
        );

        // Colliding-principal parity: attached principal "Alice Smith" + attached colleague
        // "Alice Smith님" must keep "Alice Smith 씨" visible (blocked for BOTH principal and colleague).
        let tmp_colliding = tempfile::tempdir().unwrap();
        let root_c = tmp_colliding.path();
        crate::create_facet(root_c, "work", "Work", "", "", "", None).unwrap();
        for (id, identity) in [
            (
                "alice_owner",
                json!({"id": "alice_owner", "name": "Alice Smith", "type": "Person", "is_principal": true}),
            ),
            (
                "alice_colleague",
                json!({"id": "alice_colleague", "name": "Alice Smith님", "type": "Person"}),
            ),
        ] {
            let e = root_c.join("entities").join(id);
            std::fs::create_dir_all(&e).unwrap();
            std::fs::write(e.join("entity.json"), identity.to_string()).unwrap();
            let l = root_c.join("facets/work/entities").join(id);
            std::fs::create_dir_all(&l).unwrap();
            std::fs::write(l.join("entity.json"), json!({"entity_id": id}).to_string()).unwrap();
        }
        std::fs::write(
            root_c.join("facets/work/entities/20260930.jsonl"),
            format!(
                "{}\n",
                json!({"type": "Person", "name": "Alice Smith 씨", "description": "colliding polite"})
            ),
        )
        .unwrap();
        let recent_colliding = load_detected_entities_recent_at(root_c, "work", 7, now).unwrap();
        assert!(
            recent_colliding
                .detected
                .iter()
                .any(|r| r["type"] == "Person" && r["name"] == "Alice Smith 씨"),
            "colliding principal base must keep Alice Smith 씨 visible in Recent Detections"
        );

        // Facet-hidden (`detached_by: "hide"`) titled Person("山田", aka:["山田部長"])
        // alongside live Person("山田課長") must NOT hide polite Person("山田さん") in Recent Detections.
        let tmp_hidden = tempfile::tempdir().unwrap();
        let root_h = tmp_hidden.path();
        crate::create_facet(root_h, "work", "Work", "", "", "", None).unwrap();
        for (id, identity) in [
            (
                "yamada_bucho",
                json!({"id": "yamada_bucho", "name": "山田", "aka": ["山田部長"], "type": "Person", "blocked": true}),
            ),
            (
                "yamada_kacho",
                json!({"id": "yamada_kacho", "name": "山田課長", "type": "Person"}),
            ),
        ] {
            let e = root_h.join("entities").join(id);
            std::fs::create_dir_all(&e).unwrap();
            std::fs::write(e.join("entity.json"), identity.to_string()).unwrap();
        }
        let hide_link = root_h.join("facets/work/entities/yamada_bucho");
        std::fs::create_dir_all(&hide_link).unwrap();
        std::fs::write(
            hide_link.join("entity.json"),
            json!({"entity_id": "yamada_bucho", "detached": true, "detached_by": "hide"})
                .to_string(),
        )
        .unwrap();
        std::fs::write(
            root_h.join("facets/work/entities/20260930.jsonl"),
            format!(
                "{}\n",
                json!({"type": "Person", "name": "山田さん", "description": "live polite"})
            ),
        )
        .unwrap();
        let recent_hidden = load_detected_entities_recent_at(root_h, "work", 7, now).unwrap();
        assert!(
            recent_hidden
                .detected
                .iter()
                .any(|r| r["type"] == "Person" && r["name"] == "山田さん"),
            "facet-hidden titled Person must not hide polite 山田さん when conflicting title exists"
        );
    }

    #[test]
    fn a_hidden_name_lists_every_type_it_came_up_as_latest_first() {
        use super::load_detected_entities_recent_at;
        use jiff::Timestamp;
        use serde_json::{Value, json};

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        crate::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let entities = root.join("facets/work/entities");
        std::fs::create_dir_all(&entities).unwrap();
        for (day, types) in [
            ("20260928", vec!["Person"]),
            ("20260929", vec!["Place", "Person"]),
            ("20260930", vec!["Place"]),
        ] {
            let rows: String = types
                .iter()
                .map(|kind| format!("{}\n", json!({"type": kind, "name": "Paris"})))
                .collect();
            std::fs::write(entities.join(format!("{day}.jsonl")), rows).unwrap();
        }
        std::fs::write(
            root.join("facets/work/hidden-names.json"),
            json!({"names": [
                {"name": "Paris", "hidden_at": "2026-09-30T07:00:00Z"},
                {"name": "Oslo", "hidden_at": "2026-09-30T07:00:00Z"},
            ]})
            .to_string(),
        )
        .unwrap();
        let now: Timestamp = "2026-09-30T18:00:00Z".parse().unwrap();
        let recent = load_detected_entities_recent_at(root, "work", 7, now).unwrap();
        assert!(recent.detected.is_empty());
        let said = |name: &str| {
            let row = recent
                .hidden
                .iter()
                .find(|row| row["name"] == name)
                .unwrap();
            (
                row["type"].clone(),
                row["types"].clone(),
                row["count"].clone(),
            )
        };
        assert_eq!(
            said("Paris"),
            (json!("Place"), json!(["Place", "Person"]), json!(3))
        );
        assert_eq!(said("Oslo"), (Value::Null, json!([]), Value::Null));
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The days each detected name appears on, across every facet.
//!
//! A hide in any facet keeps a name out everywhere here: this read crosses
//! facets, so a name the owner hid in one must not come back through another.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use solstone_core_entity::hidden_names::{facet_hidden_keys_given, facet_hide_files};
use solstone_core_entity::{
    IdentityObservation, IdentitySnapshot, JournalEntity, entity_identity_files,
    observe_contained_entity_identity,
};
use solstone_core_entity_matching::{EntityNameCandidate, KindKeys, NameOf, NameProbe};
use solstone_core_journal_io::file_stamp::{FileStamp, FileStamps, Standing};
use solstone_core_journal_io::side_by_side::side_by_side;
use solstone_core_journal_io::{DirEntryKind, contained_path, list_dir_entries};

use super::declaration::observe_facet_declaration;
use super::detected_entities::{detected_path, read_detected_name_rows};
use super::detected_entity_activity::detected_days;
use super::error::{FacetEntityWriteError, FacetStoreError};
use super::map::{list_declared_facet_names, list_facet_directories};
use super::paths::declaration_path;

/// One detected name and the days it was found on, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedNameDays {
    pub entity_type: String,
    /// The name as the first row read in the range spells it.
    pub name: String,
    pub days: Vec<String>,
}

/// Years (`YYYY`) on or before `to_day` that hold at least one detected-entity
/// day file in a non-muted declared facet. Reads filenames only so callers can
/// resolve available years before scanning a single year's detections.
pub fn detected_name_years(
    journal_root: &Path,
    to_day: &str,
) -> Result<BTreeSet<String>, FacetEntityWriteError> {
    let mut years = BTreeSet::new();
    for facet in list_declared_facet_names(journal_root)? {
        let muted = observe_facet_declaration(journal_root, &facet)?
            .is_some_and(|declaration| declaration.muted == Some(true));
        if muted {
            continue;
        }
        for day in detected_days(journal_root, &facet)? {
            if day.as_str() <= to_day
                && let Some(year) = day.get(..4)
            {
                years.insert(year.to_owned());
            }
        }
    }
    Ok(years)
}

/// Every detected name with a day in `from_day..=to_day`, across the facets
/// that aren't muted, in type then name order. The names of one entity the
/// owner keeps are one row, under the entity's name and type.
///
/// Left out: a name any facet hides (by the owner, or through a hidden
/// entity), anything that names a blocked entity or the journal's principal
/// (name, alias, email or id, as detections are matched elsewhere), and
/// `also_left_out`, for names a caller knows the owner hid somewhere else.
/// Rows that differ only in case or spacing are one name, whatever the case
/// of their type. When any facet's hides, any entity's identity or a facet's
/// day list can't be read, nothing is listed and the error says so.
pub fn detected_name_days(
    journal_root: &Path,
    from_day: &str,
    to_day: &str,
    also_left_out: &[String],
) -> Result<Vec<DetectedNameDays>, FacetEntityWriteError> {
    detected_name_days_with_basis(journal_root, from_day, to_day, also_left_out)
        .map(|(names, _)| names)
}

/// [`detected_name_days`], and what tells later whether the list may still be
/// shown.
pub fn detected_name_days_with_basis(
    journal_root: &Path,
    from_day: &str,
    to_day: &str,
    also_left_out: &[String],
) -> Result<(Vec<DetectedNameDays>, NameDaysBasis), FacetEntityWriteError> {
    // Each stamp is taken before what it stamps is read: a change in between
    // is then seen later, and never missed.
    let rule_stamps = rule_stamps(journal_root);
    let rules = NameRules::read(journal_root, also_left_out)?;
    let files = detection_files(journal_root, &rules.facets, from_day, to_day)?;
    let read = side_by_side(&files, |(facet, day)| {
        (
            detection_stamp(journal_root, facet, day),
            read_detected_name_rows(journal_root, facet, day),
        )
    });

    // Whether a name is left out, and its key when it isn't, rest on what the
    // row says the name is of and the name.
    let mut verdicts: HashMap<(NameOf, String), Option<String>> = HashMap::new();
    let mut found: BTreeMap<(String, String), (String, String, BTreeSet<&str>)> = BTreeMap::new();
    let mut stamps = Vec::with_capacity(files.len());
    for ((_, day), (stamp, rows)) in files.iter().zip(read) {
        stamps.push(stamp);
        for (entity_type, name) in rows? {
            let asked = NameOf::typed(Some(&entity_type));
            let key = match verdicts.get(&(asked, name.clone())) {
                Some(key) => key.clone(),
                None => {
                    let probe = NameProbe::new(&name);
                    let excluded = rules.left_out.cover_probe(&probe, asked);
                    let key = (!excluded).then(|| probe.normalized().to_owned());
                    verdicts.insert((asked, name.clone()), key.clone());
                    key
                }
            };
            let Some(key) = key else {
                continue;
            };
            found
                .entry((entity_type.to_lowercase(), key))
                .or_insert_with(|| (entity_type, name, BTreeSet::new()))
                .2
                .insert(day);
        }
    }

    // A name on enough days, or one the owner keeps as an entity, is listed.
    // Any other is listed only when it was found on a day the owner captured
    // as it happened.
    let listed_anyway = |entity_type: &str, name: &str, days: usize| {
        let enough = if entity_type.eq_ignore_ascii_case("tool") {
            3
        } else {
            2
        };
        let promoted = rules
            .promoted
            .read_like(name, NameOf::typed(Some(entity_type)));
        days >= enough || promoted
    };
    let in_question: BTreeSet<&str> = found
        .values()
        .filter(|(entity_type, name, days)| !listed_anyway(entity_type, name, days.len()))
        .flat_map(|(_, _, days)| days.iter().copied())
        .collect();
    let in_question: Vec<&str> = in_question.into_iter().collect();
    let history = solstone_core_segment::BackfillDays::new(journal_root);
    let captured: BTreeSet<&str> = in_question
        .iter()
        .zip(side_by_side(&in_question, |day| {
            history.is_only_backfill(day)
        }))
        .filter_map(|(day, only_backfill)| (!only_backfill).then_some(*day))
        .collect();
    found.retain(|_, (entity_type, name, days)| {
        listed_anyway(entity_type, name, days.len())
            || days.iter().any(|day| captured.contains(day))
    });

    let mut shown = Shown::default();
    for ((entity_type, key), (_, _, days)) in &found {
        shown.add(entity_type, key, days.iter().copied());
    }
    let mut kept: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
    let mut names = Vec::new();
    for ((_, key), (entity_type, name, days)) in found {
        match rules.kept.entity_of(&key, is_person_type(&entity_type)) {
            Some(entity) => kept.entry(entity).or_default().extend(days),
            None => names.push(DetectedNameDays {
                entity_type,
                name,
                days: days.into_iter().map(str::to_owned).collect(),
            }),
        }
    }
    names.extend(kept.into_iter().map(|(entity, days)| {
        let (entity_type, name) = rules.kept.entities[entity].clone();
        DetectedNameDays {
            entity_type,
            name,
            days: days.into_iter().map(str::to_owned).collect(),
        }
    }));
    names.sort_by_cached_key(|row| {
        (
            row.entity_type.to_lowercase(),
            row.name.to_lowercase(),
            row.name.clone(),
        )
    });
    let basis = NameDaysBasis {
        from_day: from_day.to_owned(),
        to_day: to_day.to_owned(),
        rules,
        rule_stamps,
        files: files.into_iter().zip(stamps).collect(),
        shown,
    };
    Ok((names, basis))
}

fn is_person_type(entity_type: &str) -> bool {
    let trimmed = entity_type.trim();
    trimmed.is_empty() || trimmed.eq_ignore_ascii_case("person")
}

/// Which names may be listed, and from which facets.
#[derive(Debug, Default)]
struct NameRules {
    /// The declared facets that aren't muted, in name order.
    facets: Vec<String>,
    left_out: KindKeys,
    /// The names of the entities the owner keeps.
    promoted: KindKeys,
    kept: KeptNames,
}

/// Which entity the owner keeps each name belongs to.
#[derive(Debug, Default)]
struct KeptNames {
    /// The type and name of each entity.
    entities: Vec<(String, String)>,
    /// By name and whether the entity is a person: the entity whose own name it
    /// is, else the only one that also goes by it.
    owners: HashMap<(String, bool), NameOwner>,
    /// The same for people, by what a name is without its polite form.
    polite: HashMap<String, NameOwner>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NameOwner {
    Named(usize),
    Alias(usize),
    /// More than one entity has as good a claim.
    Shared {
        named: bool,
    },
}

impl KeptNames {
    fn add(
        &mut self,
        entity_type: &str,
        candidate: &EntityNameCandidate,
        is_person: bool,
        allows_polite: impl Fn(&str) -> bool,
    ) {
        let entity = self.entities.len();
        self.entities
            .push((entity_type.to_owned(), candidate.name.trim().to_owned()));
        let own = std::iter::once((&candidate.name, NameOwner::Named(entity)));
        let others = candidate
            .aka
            .iter()
            .map(|other| (other, NameOwner::Alias(entity)));
        for (name, claim) in own.chain(others) {
            let probe = NameProbe::new(name);
            if probe.normalized().is_empty() {
                continue;
            }
            let key = (probe.normalized().to_owned(), is_person);
            Self::claim(self.owners.entry(key).or_insert(claim), claim);
            let base = probe.polite_base();
            if is_person && !base.is_empty() && allows_polite(base) {
                Self::claim(self.polite.entry(base.to_owned()).or_insert(claim), claim);
            }
        }
    }

    fn claim(owner: &mut NameOwner, claim: NameOwner) {
        *owner = match (*owner, claim) {
            (now, claim) if now == claim => now,
            (NameOwner::Named(a), NameOwner::Alias(_)) => NameOwner::Named(a),
            (NameOwner::Alias(_) | NameOwner::Shared { named: false }, NameOwner::Named(b)) => {
                NameOwner::Named(b)
            }
            (NameOwner::Named(_) | NameOwner::Shared { named: true }, _) => {
                NameOwner::Shared { named: true }
            }
            _ => NameOwner::Shared { named: false },
        };
    }

    /// An entity whose own name is left out names no row. Its other names, when
    /// they may be listed, stay as they were found.
    fn leave_out(&mut self, left_out: &KindKeys) {
        let entities = &self.entities;
        let is_left_out = |(entity_type, name): &(String, String)| {
            let asked = match NameOf::typed(Some(entity_type)) {
                NameOf::THING => NameOf::UNKNOWN,
                known => known,
            };
            left_out.cover(name, asked)
        };
        let stays = |owner: &NameOwner| match owner {
            NameOwner::Named(entity) | NameOwner::Alias(entity) => !is_left_out(&entities[*entity]),
            NameOwner::Shared { .. } => true,
        };
        self.owners.retain(|_, owner| stays(owner));
        self.polite.retain(|_, owner| stays(owner));
    }

    fn entity_of(&self, key: &str, is_person: bool) -> Option<usize> {
        let owner = self.owners.get(&(key.to_owned(), is_person)).or_else(|| {
            let polite = is_person.then(|| self.polite.get(NameProbe::new(key).polite_base()));
            polite.flatten()
        });
        match owner? {
            NameOwner::Named(entity) | NameOwner::Alias(entity) => Some(*entity),
            NameOwner::Shared { .. } => None,
        }
    }

    /// The type and name of the entity a found name is listed under.
    fn listed_under(&self, entity_type: &str, key: &str) -> Option<&(String, String)> {
        let entity = self.entity_of(key, is_person_type(entity_type))?;
        Some(&self.entities[entity])
    }
}

impl NameRules {
    fn read(journal_root: &Path, also_left_out: &[String]) -> Result<Self, FacetEntityWriteError> {
        // Single pass over `entities/`: verify every present identity is
        // readable (failing closed on malformed/unreadable records) and
        // collect exclusion and promoted keys without scanning `entities/`
        // twice.
        let entities = read_entities(journal_root)?;
        let owner_names = solstone_core_entity::journal_identity_names(journal_root);
        let polite_guards = solstone_core_entity::polite_guards_from_identities(
            &entities,
            owner_names.iter().map(String::as_str),
        );
        let mut rules = Self::default();
        for identity in entities.values() {
            let entity = JournalEntity {
                id: identity.entity_id().to_owned(),
                value: identity.value().clone(),
            };
            let names = entity.resolution_entity();
            let candidate = EntityNameCandidate {
                id: names.id,
                name: names.name,
                aka: names.aka,
                emails: names.emails,
            };
            let allow_polite = entity
                .entity_type()
                .is_none_or(|t| t.trim().is_empty() || t.trim().eq_ignore_ascii_case("Person"));
            let is_principal = entity.is_principal();
            if !entity.is_blocked()
                && !is_principal
                && let Some(entity_type) = entity.entity_type().filter(|t| !t.trim().is_empty())
            {
                rules
                    .kept
                    .add(entity_type.trim(), &candidate, allow_polite, |base| {
                        polite_guards.allows_polite_base(true, is_principal, base)
                    });
            }
            let target = if entity.is_blocked() || is_principal {
                &mut rules.left_out
            } else {
                &mut rules.promoted
            }
            .of(entity.entity_type());
            if allow_polite {
                target.add_candidate_with_polite_filter(&candidate, |base| {
                    polite_guards.allows_polite_base(true, is_principal, base)
                });
            } else {
                target.add_candidate_without_polite(&candidate);
            }
        }
        // Hides are read from every facet folder, muted or undeclared
        // included, and one hide anywhere is enough: all of them go in one
        // set, so a name is weighed once and not once for each facet.
        for hides in side_by_side(&list_facet_directories(journal_root)?, |facet| {
            facet_hidden_keys_given(journal_root, facet, &entities)
        }) {
            hides?.add_to(&mut rules.left_out);
        }
        rules
            .left_out
            .of(Some("Person"))
            .leave_to_others(&polite_guards);
        for name in also_left_out {
            let candidate = EntityNameCandidate {
                id: None,
                name: name.clone(),
                aka: Vec::new(),
                emails: Vec::new(),
            };
            rules
                .left_out
                .of_any()
                .add_candidate_without_polite(&candidate);
        }
        rules.kept.leave_out(&rules.left_out);
        for facet in list_declared_facet_names(journal_root)? {
            let muted = observe_facet_declaration(journal_root, &facet)?
                .is_some_and(|declaration| declaration.muted == Some(true));
            if !muted {
                rules.facets.push(facet);
            }
        }
        Ok(rules)
    }

    /// Whether every name listed under `earlier` is one these rules list too.
    fn allow_all_of(&self, earlier: &Self) -> bool {
        earlier
            .facets
            .iter()
            .all(|facet| self.facets.contains(facet))
            && earlier.left_out.cover_all_of(&self.left_out)
            && self.promoted.holds_every_key_of(&earlier.promoted)
    }
}

/// The stamps of every file [`NameRules`] are read from.
fn rule_stamps(journal_root: &Path) -> FileStamps {
    let files = || -> Result<Vec<PathBuf>, FacetEntityWriteError> {
        let mut files = entity_identity_files(journal_root)?;
        files.push(
            contained_path(journal_root, "config/journal.json")
                .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?,
        );
        for facet in list_facet_directories(journal_root)? {
            files.push(declaration_path(journal_root, &facet)?);
            files.extend(facet_hide_files(journal_root, &facet).map_err(FacetStoreError::from)?);
        }
        Ok(files)
    };
    files().map_or_else(|_| FileStamps::unknown(), |files| FileStamps::at(&files))
}

/// Every `(facet, day)` file to read, in the order that decides which spelling
/// of a name is seen first.
fn detection_files(
    journal_root: &Path,
    facets: &[String],
    from_day: &str,
    to_day: &str,
) -> Result<Vec<(String, String)>, FacetEntityWriteError> {
    let mut files = Vec::new();
    for facet in facets {
        for day in detected_days(journal_root, facet)? {
            if day.as_str() >= from_day && day.as_str() <= to_day {
                files.push((facet.clone(), day));
            }
        }
    }
    Ok(files)
}

/// The stamp of one day's detections in a facet, `None` when it can't be told.
fn detection_stamp(journal_root: &Path, facet: &str, day: &str) -> Option<FileStamp> {
    FileStamp::at(&detected_path(journal_root, facet, day).ok()?)
        .ok()
        .flatten()
}

/// The type in lower case and the key of every name listed, by the days it is
/// listed on.
#[derive(Debug, Default)]
struct Shown {
    names: Vec<(String, String)>,
    by_day: BTreeMap<String, Vec<usize>>,
}

impl Shown {
    fn add<'a>(&mut self, entity_type: &str, key: &str, days: impl Iterator<Item = &'a str>) {
        for day in days {
            self.by_day
                .entry(day.to_owned())
                .or_default()
                .push(self.names.len());
        }
        self.names.push((entity_type.to_owned(), key.to_owned()));
    }

    fn on(&self, day: &str) -> impl Iterator<Item = &(String, String)> {
        self.by_day
            .get(day)
            .into_iter()
            .flatten()
            .map(|at| &self.names[*at])
    }
}

/// What a list of detected names rests on: see [`NameDaysBasis::standing`].
#[derive(Debug)]
pub struct NameDaysBasis {
    from_day: String,
    to_day: String,
    rules: NameRules,
    rule_stamps: FileStamps,
    files: BTreeMap<(String, String), Option<FileStamp>>,
    shown: Shown,
}

impl NameDaysBasis {
    /// Whether the list may still be shown, whoever changed the journal since.
    /// [`Standing::Withdrawn`] once
    ///
    /// - a name was hidden, or an entity was blocked or hidden, made the
    ///   owner's own, deleted, merged or renamed;
    /// - an entity on it would be listed by another name or type, or a name
    ///   listed under an entity is no longer that entity's;
    /// - a facet it was read from was muted, deleted or renamed;
    /// - `also_left_out` names one more;
    /// - a name is no longer found, as the same type, on a day it is listed on;
    /// - or any of that can't be read.
    ///
    /// Saving a name nobody had as someone new takes nothing away.
    ///
    /// When no file changed, none is opened. Not looked at: whether a day has
    /// become one that only an import holds, which lists fewer names but takes
    /// none away.
    #[must_use]
    pub fn standing(&self, journal_root: &Path, also_left_out: &[String]) -> Standing {
        self.stands(journal_root, also_left_out)
            .unwrap_or(Standing::Withdrawn)
    }

    fn stands(
        &self,
        journal_root: &Path,
        also_left_out: &[String],
    ) -> Result<Standing, FacetEntityWriteError> {
        let mut standing = Standing::Same;
        let rules;
        let mut facets = &self.rules.facets;
        // An empty name leaves nothing out, so there is nothing to look for.
        // External `also_left_out` hides are exact/non-polite, so a Person's
        // polite key never satisfies them.
        let left_out = also_left_out.iter().all(|name| {
            name.is_empty()
                || [NameOf::PERSON, NameOf::PLACE]
                    .iter()
                    .all(|asked| self.rules.left_out.cover(name, asked.as_written()))
        });
        if !left_out {
            return Ok(Standing::Withdrawn);
        }
        if !rule_stamps(journal_root).same_as(&self.rule_stamps) {
            standing = Standing::Changed;
            rules = NameRules::read(journal_root, also_left_out)?;
            let still_listed_under_it = self.shown.names.iter().all(|(entity_type, key)| {
                let before = self.rules.kept.listed_under(entity_type, key);
                before.is_none() || before == rules.kept.listed_under(entity_type, key)
            });
            if !still_listed_under_it || !rules.allow_all_of(&self.rules) {
                return Ok(Standing::Withdrawn);
            }
            facets = &rules.facets;
        }
        let files = detection_files(journal_root, facets, &self.from_day, &self.to_day)?;
        let stamps = side_by_side(&files, |(facet, day)| {
            detection_stamp(journal_root, facet, day)
        });
        let now: BTreeMap<(String, String), Option<FileStamp>> =
            files.into_iter().zip(stamps).collect();
        let differs = |one: &BTreeMap<_, _>, other: &BTreeMap<_, _>| -> BTreeSet<String> {
            one.iter()
                .filter(|(file, stamp): &(&(String, String), &Option<FileStamp>)| {
                    stamp.is_none() || other.get(*file) != Some(*stamp)
                })
                .map(|((_, day), _)| day.clone())
                .collect()
        };
        let mut changed = differs(&self.files, &now);
        changed.extend(differs(&now, &self.files));
        if changed.is_empty() {
            return Ok(standing);
        }
        for day in &changed {
            let mut missing: BTreeSet<&(String, String)> = self.shown.on(day).collect();
            for (facet, _) in now.keys().filter(|(_, listed)| listed == day) {
                for (entity_type, name) in read_detected_name_rows(journal_root, facet, day)? {
                    let key = NameProbe::new(&name).normalized().to_owned();
                    missing.remove(&(entity_type.to_lowercase(), key));
                }
            }
            if !missing.is_empty() {
                return Ok(Standing::Withdrawn);
            }
        }
        Ok(Standing::Changed)
    }
}

/// Every entity's identity by its folder's name, each file read once. A
/// malformed or unreadable one is an error: it might be a hide.
fn read_entities(
    journal_root: &Path,
) -> Result<HashMap<String, IdentitySnapshot>, FacetEntityWriteError> {
    let directory = contained_path(journal_root, "entities")
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    if !directory.is_dir() {
        return Ok(HashMap::new());
    }
    let folders: Vec<String> = list_dir_entries(&directory)
        .map_err(FacetStoreError::from)?
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::Directory)
        .map(|entry| entry.name.to_string_lossy().into_owned())
        .collect();
    let read = side_by_side(&folders, |folder| {
        observe_contained_entity_identity(journal_root, &directory, folder)
    });
    let mut entities = HashMap::with_capacity(folders.len());
    for (folder, observed) in folders.into_iter().zip(read) {
        match observed? {
            IdentityObservation::Present(identity) => {
                entities.insert(folder, identity);
            }
            IdentityObservation::Absent => {}
            IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_) => {
                return Err(FacetEntityWriteError::IdentityMapLoser {
                    entity_id: folder.clone(),
                    entity_dir: folder,
                });
            }
        }
    }
    Ok(entities)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{Standing, detected_name_days, detected_name_days_with_basis};
    use crate::{create_facet, hide_detected_name, set_facet_muted};

    fn facet(root: &Path, name: &str) {
        create_facet(root, name, name, "", "", "", None).unwrap();
    }

    fn detect(root: &Path, facet: &str, day: &str, rows: &[(&str, &str)]) {
        let folder = root.join("facets").join(facet).join("entities");
        fs::create_dir_all(&folder).unwrap();
        let lines: String = rows
            .iter()
            .map(|(entity_type, name)| {
                format!(
                    "{}\n",
                    serde_json::json!({"type": entity_type, "name": name, "description": ""})
                )
            })
            .collect();
        fs::write(folder.join(format!("{day}.jsonl")), lines).unwrap();
    }

    fn entity(root: &Path, id: &str, identity: serde_json::Value) {
        let folder = root.join("entities").join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
    }

    fn link(root: &Path, facet: &str, id: &str, link: serde_json::Value) {
        let folder = root.join("facets").join(facet).join("entities").join(id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("entity.json"), link.to_string()).unwrap();
    }

    fn names(root: &Path) -> Vec<(String, Vec<String>)> {
        detected_name_days(root, "20250101", "20251231", &[])
            .unwrap()
            .into_iter()
            .map(|found| (found.name, found.days))
            .collect()
    }

    #[test]
    fn days_are_merged_across_facets_sorted_and_bounded() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(root.path(), "work", "20250310", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20250102", &[("Person", "ada  wong")]);
        detect(root.path(), "home", "20250310", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20241231", &[("Person", "Ada Wong")]);
        detect(root.path(), "home", "20260101", &[("Person", "Ada Wong")]);
        assert_eq!(
            names(root.path()),
            [(
                "ada  wong".to_owned(),
                vec!["20250102".to_owned(), "20250310".to_owned()]
            )]
        );
    }

    #[test]
    fn a_name_hidden_in_one_facet_is_left_out_of_every_facet() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Person", "Ada Wong"), ("Person", "Ben Okri")],
        );
        detect(root.path(), "home", "20250311", &[("Person", "Ada Wong")]);
        hide_detected_name(root.path(), "work", "Ada Wong").unwrap();
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn a_blocked_entity_and_the_principal_are_left_out_by_name_and_alias() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "cy",
            serde_json::json!({"id":"cy","name":"Cy Young","type":"Person","aka":["Cyclone"],"blocked":true}),
        );
        entity(
            root.path(),
            "me",
            serde_json::json!({"id":"me","name":"Dana Owner","type":"Person","aka":["Dee"],"is_principal":true}),
        );
        detect(
            root.path(),
            "work",
            "20250310",
            &[
                ("Person", "Cy Young"),
                ("Person", "Cyclone"),
                ("Person", "Dana Owner"),
                ("Person", "Dee"),
                ("Person", "Ben Okri"),
            ],
        );
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    /// The people of a journal by id, name and whether they are hidden, and
    /// the names each of two days found.
    fn people_and_days(people: &[(&str, &str, bool)], found: &[&str]) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        facet(root, "work");
        for (id, name, hidden) in people {
            let person =
                serde_json::json!({"id": id, "name": name, "type": "Person", "blocked": hidden});
            entity(root, id, person);
            let hide =
                serde_json::json!({"entity_id": id, "detached": true, "detached_by": "hide"});
            if *hidden {
                link(root, "work", id, hide);
            }
        }
        let rows: Vec<_> = found.iter().map(|name| ("Person", *name)).collect();
        for day in ["20250310", "20250311"] {
            detect(root, "work", day, &rows);
        }
        journal
    }

    fn listed(root: &Path) -> Vec<String> {
        names(root).into_iter().map(|(name, _)| name).collect()
    }

    #[test]
    fn a_hidden_person_is_left_out_with_nobody_who_only_shares_their_id() {
        let hung = ("hung", "Hùng", true);
        for (people, expected) in [
            (&[hung][..], &["Hưng"][..]),
            (&[hung, ("hung_2", "Hung", false)], &["Hung", "Hưng"]),
            (&[hung, ("hung_2", "Hưng", true)], &[]),
            // Renamed since: nothing says which name the id was read from.
            (&[("hung", "Grace", true)], &[]),
            (&[hung, ("hung__person", "Grace", true)], &[]),
        ] {
            let journal = people_and_days(people, &["Hùng", "Hưng", "Hung"]);
            let mut listed = listed(journal.path());
            listed.sort();
            assert_eq!(listed, expected, "{people:?}");
        }
    }

    #[test]
    fn a_list_is_withdrawn_when_the_one_who_had_a_spelling_goes() {
        let people = [("hung", "Hùng", true), ("hung_2", "Hung", false)];
        let journal = people_and_days(&people, &["Hung", "Hưng"]);
        let root = journal.path();
        let basis = || {
            let (rows, basis) =
                detected_name_days_with_basis(root, "20250101", "20251231", &[]).unwrap();
            (rows.len(), basis)
        };
        let (rows, before) = basis();
        assert_eq!(rows, 2);
        // Someone new frees nothing and hides nothing.
        let grace = serde_json::json!({"id": "grace", "name": "Grace", "type": "Person"});
        entity(root, "grace", grace);
        assert_eq!(before.standing(root, &[]), Standing::Changed);
        fs::remove_dir_all(root.join("entities/hung_2")).unwrap();
        assert_eq!(before.standing(root, &[]), Standing::Withdrawn);
        let (rows, after) = basis();
        assert_eq!(rows, 1);
        // Theirs again: the shorter list may still be shown.
        entity(
            root,
            "hung_2",
            serde_json::json!({"id": "hung_2", "name": "Hung", "type": "Person"}),
        );
        assert_eq!(after.standing(root, &[]), Standing::Changed);
    }

    #[test]
    fn a_muted_facet_adds_no_days_but_its_hides_still_hold() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Person", "Ada Wong"), ("Person", "Ben Okri")],
        );
        detect(
            root.path(),
            "home",
            "20250311",
            &[("Person", "Ben Okri"), ("Person", "Eve Hart")],
        );
        hide_detected_name(root.path(), "home", "Ada Wong").unwrap();
        set_facet_muted(root.path(), "home", true).unwrap();
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn damaged_hides_list_nothing() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        facet(root.path(), "home");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        hide_detected_name(root.path(), "home", "Ada Wong").unwrap();
        let hidden = fs::read_dir(root.path().join("facets/home"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().contains("hidden"))
            })
            .expect("the hide wrote a file in the facet");
        fs::write(hidden, "{").unwrap();
        assert!(detected_name_days(root.path(), "20250101", "20251231", &[]).is_err());
    }

    #[test]
    fn a_blocked_entity_is_left_out_by_email_and_id_too() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "cy_young",
            serde_json::json!({"id":"cy_young","name":"Cy Young","type":"Person","emails":["cy@example.org"],"blocked":true}),
        );
        detect(
            root.path(),
            "work",
            "20250310",
            &[
                ("Person", "cy@example.org"),
                ("Person", "cy_young"),
                ("Person", "Ben Okri"),
            ],
        );
        assert_eq!(
            names(root.path()),
            [("Ben Okri".to_owned(), vec!["20250310".to_owned()])]
        );
    }

    #[test]
    fn an_identity_that_cannot_be_read_lists_nothing() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        let folder = root.path().join("entities/me");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("entity.json"), "{\"name\":\"Dana Ow").unwrap();
        assert!(detected_name_days(root.path(), "20250101", "20251231", &[]).is_err());
    }

    #[test]
    fn a_name_the_caller_knows_is_hidden_elsewhere_is_left_out() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(
            root.path(),
            "work",
            "20250310",
            &[("Place", "Blue Door Clinic"), ("Place", "The Bakery")],
        );
        let found = detected_name_days(
            root.path(),
            "20250101",
            "20251231",
            &["blue door clinic".to_owned()],
        )
        .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "The Bakery");
    }

    #[test]
    fn an_entity_the_owner_keeps_is_one_row_under_its_own_name_and_type() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "harbor",
            serde_json::json!({"id":"harbor","name":"Harbor","type":"Project","aka":["Harbour","harbor.app","Hal","Dock"]}),
        );
        // An entity of its own, though Harbor goes by its name too.
        entity(
            root.path(),
            "harbor_app",
            serde_json::json!({"id":"harbor_app","name":"harbor.app","type":"Tool"}),
        );
        // Two entities go by this one.
        entity(
            root.path(),
            "pier",
            serde_json::json!({"id":"pier","name":"Pier","type":"Company","aka":["Dock"]}),
        );
        detect(
            root.path(),
            "work",
            "20250310",
            &[
                ("Tool", "Harbour"),
                ("Tool", "harbor.app"),
                ("Person", "Hal"),
            ],
        );
        detect(
            root.path(),
            "work",
            "20250311",
            &[
                ("Project", "Harbor"),
                ("Project", "Harbour"),
                ("Company", "Dock"),
            ],
        );
        let rows: Vec<_> = detected_name_days(root.path(), "20250101", "20251231", &[])
            .unwrap()
            .into_iter()
            .map(|row| (row.entity_type, row.name, row.days.len()))
            .collect();
        let row =
            |entity_type: &str, name: &str, days| (entity_type.to_owned(), name.to_owned(), days);
        assert_eq!(
            rows,
            [
                row("Company", "Dock", 1),
                // A person is never one of a project's names.
                row("Person", "Hal", 1),
                row("Project", "Harbor", 2),
                row("Tool", "harbor.app", 1),
            ]
        );
    }

    #[test]
    fn a_persons_polite_form_is_one_row_with_their_name() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "gim_seo_yeon",
            serde_json::json!({"id":"gim_seo_yeon","name":"김서연","type":"Person"}),
        );
        detect(root.path(), "work", "20250310", &[("Person", "김서연")]);
        detect(root.path(), "work", "20250311", &[("Person", "김서연님")]);
        let days = ["20250310", "20250311"].map(str::to_owned).to_vec();
        assert_eq!(names(root.path()), [("김서연".to_owned(), days)]);
    }

    #[test]
    fn a_hidden_name_does_not_come_back_as_the_name_of_its_entity() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        entity(
            root.path(),
            "harbor",
            serde_json::json!({"id":"harbor","name":"Harbor","type":"Project","aka":["Harbour"]}),
        );
        detect(root.path(), "work", "20250310", &[("Project", "Harbour")]);
        let listed = || {
            names(root.path())
                .into_iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>()
        };
        assert_eq!(listed(), ["Harbor"]);
        let left_out = ["Harbor".to_owned()];
        let (_, basis) =
            detected_name_days_with_basis(root.path(), "20250101", "20251231", &[]).unwrap();
        assert_eq!(basis.standing(root.path(), &left_out), Standing::Withdrawn);
        let rows = detected_name_days(root.path(), "20250101", "20251231", &left_out).unwrap();
        assert!(rows.iter().all(|row| row.name != "Harbor"), "{rows:?}");
    }

    #[test]
    fn one_name_under_two_spellings_of_its_type_is_one_row() {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        detect(root.path(), "work", "20250310", &[("Person", "Ben Okri")]);
        detect(root.path(), "work", "20250311", &[("person", "Ben Okri")]);
        assert_eq!(
            names(root.path()),
            [(
                "Ben Okri".to_owned(),
                vec!["20250310".to_owned(), "20250311".to_owned()]
            )]
        );
    }

    #[test]
    fn one_off_unpromoted_backfill_names_are_suppressed_while_promoted_recurring_and_live_survive()
    {
        let root = tempfile::tempdir().unwrap();
        facet(root.path(), "work");
        for d in ["20250401", "20250402"] {
            let seg = root
                .path()
                .join("chronicle")
                .join(d)
                .join("import.email/100000_0");
            fs::create_dir_all(&seg).unwrap();
            fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        }
        let live_seg = root.path().join("chronicle/20250403/default/100000_60");
        fs::create_dir_all(&live_seg).unwrap();
        fs::write(live_seg.join("audio.jsonl"), "{}\n").unwrap();

        entity(
            root.path(),
            "promoted_co",
            serde_json::json!({"id":"promoted_co","name":"Promoted Co","type":"Company"}),
        );

        detect(
            root.path(),
            "work",
            "20250401",
            &[
                ("Person", "One Off Newsletter Author"),
                ("Person", "Recurring Correspondent"),
                ("Company", "Promoted Co"),
            ],
        );
        detect(
            root.path(),
            "work",
            "20250402",
            &[("Person", "Recurring Correspondent")],
        );
        detect(
            root.path(),
            "work",
            "20250403",
            &[("Person", "Live Day Guest")],
        );

        let got = names(root.path());
        assert_eq!(
            got,
            vec![
                ("Promoted Co".to_owned(), vec!["20250401".to_owned()]),
                ("Live Day Guest".to_owned(), vec!["20250403".to_owned()]),
                (
                    "Recurring Correspondent".to_owned(),
                    vec!["20250401".to_owned(), "20250402".to_owned()]
                ),
            ]
        );
    }

    /// Two facets, a name in each, a third that repeats one, one entity the
    /// owner keeps in one of them and two hidden places, one without a name,
    /// listed; then whatever `change` does; then how the list stands.
    fn standing_after(change: impl FnOnce(&Path)) -> Standing {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        facet(root, "work");
        facet(root, "home");
        detect(
            root,
            "work",
            "20250310",
            &[("Person", "Ada Wong"), ("Company", "Kept Co")],
        );
        detect(root, "work", "20250311", &[("Person", "Ada Wong")]);
        detect(root, "home", "20250311", &[("Person", "Ben Okri")]);
        facet(root, "club");
        detect(root, "club", "20250310", &[("Person", "ADA WONG")]);
        entity(
            root,
            "kept_co",
            serde_json::json!({"id":"kept_co","name":"Kept Co","type":"Company"}),
        );
        link(
            root,
            "work",
            "kept_co",
            serde_json::json!({"entity_id":"kept_co"}),
        );
        // Found only by its other name.
        entity(
            root,
            "harbor",
            serde_json::json!({"id":"harbor","name":"Harbor","type":"Project","aka":["Harbour"]}),
        );
        detect(root, "club", "20250311", &[("Project", "Harbour")]);
        hide_detected_name(root, "home", "Eve Hart").unwrap();
        let hidden = ["Blue Door".to_owned(), String::new()];
        let (names, basis) =
            detected_name_days_with_basis(root, "20250101", "20251231", &hidden).unwrap();
        assert_eq!(names.len(), 4);
        assert_eq!(basis.standing(root, &hidden), Standing::Same);
        change(root);
        basis.standing(root, &hidden)
    }

    #[test]
    fn a_list_no_longer_stands_once_the_owner_takes_a_name_away() {
        type Change = fn(&Path);
        let changes: [(&str, Change); 18] = [
            ("a name is hidden", |root| {
                hide_detected_name(root, "home", "Ada Wong").unwrap();
            }),
            ("an entity is blocked", |root| {
                entity(
                    root,
                    "ada",
                    serde_json::json!({"id":"ada","name":"Ada Wong","type":"Person","blocked":true}),
                );
            }),
            ("an entity it had already is blocked", |root| {
                entity(
                    root,
                    "kept_co",
                    serde_json::json!({"id":"kept_co","name":"Kept Co","type":"Company","blocked":true}),
                );
            }),
            ("an entity is the owner", |root| {
                entity(
                    root,
                    "ada",
                    serde_json::json!({"id":"ada","name":"Ada Wong","type":"Person","is_principal":true}),
                );
            }),
            ("a facet is muted", |root| {
                set_facet_muted(root, "home", true).unwrap();
            }),
            ("a facet is muted that spells a name its own way", |root| {
                set_facet_muted(root, "club", true).unwrap();
            }),
            ("a facet is deleted", |root| {
                fs::remove_dir_all(root.join("facets/home")).unwrap();
            }),
            ("a facet is renamed", |root| {
                fs::rename(root.join("facets/home"), root.join("facets/house")).unwrap();
            }),
            (
                "an entity is hidden in one facet, on its link alone",
                |root| {
                    link(
                        root,
                        "work",
                        "kept_co",
                        serde_json::json!({"entity_id":"kept_co","detached":true,"detached_by":"hide"}),
                    );
                },
            ),
            ("an entity is renamed", |root| {
                entity(
                    root,
                    "kept_co",
                    serde_json::json!({"id":"kept_co","name":"Other Co","type":"Company"}),
                );
            }),
            ("an entity is renamed and keeps its old name too", |root| {
                entity(
                    root,
                    "kept_co",
                    serde_json::json!({"id":"kept_co","name":"Other Co","aka":["Kept Co"],"type":"Company"}),
                );
            }),
            ("an entity becomes another kind of thing", |root| {
                entity(
                    root,
                    "kept_co",
                    serde_json::json!({"id":"kept_co","name":"Kept Co","type":"Project"}),
                );
            }),
            ("another entity is saved by a name one also has", |root| {
                entity(
                    root,
                    "harbour",
                    serde_json::json!({"id":"harbour","name":"Harbour","type":"Project"}),
                );
            }),
            ("an entity is merged into another", |root| {
                fs::remove_dir_all(root.join("entities/kept_co")).unwrap();
                entity(
                    root,
                    "other_co",
                    serde_json::json!({"id":"other_co","name":"Other Co","aka":["Kept Co"],"type":"Company"}),
                );
            }),
            ("an entity is deleted", |root| {
                fs::remove_dir_all(root.join("entities/kept_co")).unwrap();
            }),
            ("a name is taken from a day", |root| {
                detect(root, "work", "20250311", &[("Person", "Someone Else")]);
            }),
            ("a day's names are deleted", |root| {
                fs::remove_file(root.join("facets/work/entities/20250310.jsonl")).unwrap();
            }),
            ("the hides can't be read", |root| {
                fs::write(root.join("facets/home/hidden-names.json"), "{").unwrap();
            }),
        ];
        for (what, change) in changes {
            assert_eq!(standing_after(change), Standing::Withdrawn, "{what}");
        }
    }

    #[test]
    fn a_list_still_stands_when_nothing_it_shows_was_taken_away() {
        type Change = fn(&Path);
        let changes: [(&str, Change); 7] = [
            ("another is found beside an entity's other name", |root| {
                detect(
                    root,
                    "club",
                    "20250311",
                    &[("Project", "Harbour"), ("Person", "Cy Young")],
                );
            }),
            ("another name is found", |root| {
                detect(
                    root,
                    "work",
                    "20250311",
                    &[("Person", "ada  wong"), ("Person", "Cy Young")],
                );
            }),
            ("another day is read", |root| {
                detect(root, "home", "20250312", &[("Person", "Cy Young")]);
            }),
            ("a name is found in the other facet instead", |root| {
                detect(
                    root,
                    "home",
                    "20250310",
                    &[("Person", "Ada Wong"), ("Company", "Kept Co")],
                );
                fs::remove_file(root.join("facets/work/entities/20250310.jsonl")).unwrap();
            }),
            ("an entity is added", |root| {
                entity(
                    root,
                    "cy",
                    serde_json::json!({"id":"cy","name":"Cy Young","type":"Person"}),
                );
            }),
            ("a name on the list is saved as someone new", |root| {
                entity(
                    root,
                    "ben",
                    serde_json::json!({"id":"ben","name":"Ben Okri","type":"Person"}),
                );
            }),
            ("a hidden name is shown again", |root| {
                fs::remove_file(root.join("facets/home/hidden-names.json")).unwrap();
            }),
        ];
        for (what, change) in changes {
            assert_eq!(standing_after(change), Standing::Changed, "{what}");
        }
    }

    #[test]
    fn a_list_no_longer_stands_when_one_of_two_kinds_of_a_name_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        facet(root, "work");
        let both = [("Person", "Ada Wong"), ("Place", "Ada Wong")];
        detect(root, "work", "20250310", &both);
        let (names, basis) =
            detected_name_days_with_basis(root, "20250101", "20251231", &[]).unwrap();
        assert_eq!(names.len(), 2);
        detect(root, "work", "20250310", &[("Place", "Ada Wong")]);
        assert_eq!(basis.standing(root, &[]), Standing::Withdrawn);
    }

    #[test]
    fn a_list_no_longer_stands_when_the_caller_leaves_one_more_name_out() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        facet(root, "work");
        detect(root, "work", "20250310", &[("Place", "Blue Door")]);
        let (_, basis) = detected_name_days_with_basis(root, "20250101", "20251231", &[]).unwrap();
        assert_eq!(basis.standing(root, &[]), Standing::Same);
        assert_eq!(
            basis.standing(root, &["blue door".to_owned()]),
            Standing::Withdrawn
        );
    }

    #[test]
    fn principal_polite_exclusion_respects_colliding_colleague_guard() {
        // Without a colliding colleague, the principal's polite variant is excluded.
        let clean = tempfile::tempdir().unwrap();
        facet(clean.path(), "work");
        entity(
            clean.path(),
            "gim_seo_yeon",
            serde_json::json!({"id":"gim_seo_yeon","name":"김서연","type":"Person","is_principal":true}),
        );
        detect(
            clean.path(),
            "work",
            "20250310",
            &[
                ("Person", "김서연"),
                ("Person", "김서연님"),
                ("Person", "김서연 과장님"),
                ("Person", "박지은"),
            ],
        );
        let clean_names: Vec<String> = names(clean.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(clean_names, vec!["김서연 과장님", "박지은"]);

        // With an admitted colleague sharing the base (bare Korean title), polite form stays visible.
        let guarded = tempfile::tempdir().unwrap();
        facet(guarded.path(), "work");
        entity(
            guarded.path(),
            "gim_min_su",
            serde_json::json!({"id":"gim_min_su","name":"김민수","type":"Person","is_principal":true}),
        );
        entity(
            guarded.path(),
            "gim_min_su_gwa_jang",
            serde_json::json!({"id":"gim_min_su_gwa_jang","name":"김민수 과장","type":"Person"}),
        );
        detect(
            guarded.path(),
            "work",
            "20250310",
            &[
                ("Person", "김민수"),
                ("Person", "김민수님"),
                ("Person", "김민수 과장님"),
            ],
        );
        let guarded_names: Vec<String> =
            names(guarded.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(guarded_names, vec!["김민수 과장님", "김민수님"]);

        // External `also_left_out` hides (such as hidden places) never expand via polite honorifics.
        let place_root = tempfile::tempdir().unwrap();
        facet(place_root.path(), "work");
        detect(
            place_root.path(),
            "work",
            "20250310",
            &[("Place", "渋谷"), ("Person", "渋谷さん")],
        );
        let visible: Vec<String> = detected_name_days(
            place_root.path(),
            "20250101",
            "20251231",
            &["渋谷".to_owned()],
        )
        .unwrap()
        .into_iter()
        .map(|found| found.name)
        .collect();
        assert_eq!(visible, vec!["渋谷さん"]);

        // Blocked or hidden non-Person entities never expand via polite honorifics to hide a Person,
        // and blocked/hidden/principal Person entities never expand via polite honorifics to hide
        // a Company/Place/Project/Tool.
        let cross_type = tempfile::tempdir().unwrap();
        facet(cross_type.path(), "work");
        entity(
            cross_type.path(),
            "tian_zhong_co",
            serde_json::json!({"id":"tian_zhong_co","name":"田中","type":"Company","blocked":true}),
        );
        entity(
            cross_type.path(),
            "shibuya_place",
            serde_json::json!({"id":"shibuya_place","name":"渋谷","type":"Place"}),
        );
        link(
            cross_type.path(),
            "work",
            "shibuya_place",
            serde_json::json!({"entity_id":"shibuya_place","detached":true,"detached_by":"hide"}),
        );
        entity(
            cross_type.path(),
            "ling_mu_san",
            serde_json::json!({"id":"ling_mu_san","name":"鈴木さん","type":"Person","blocked":true}),
        );
        entity(
            cross_type.path(),
            "sato_san",
            serde_json::json!({"id":"sato_san","name":"佐藤さん","type":"Person"}),
        );
        link(
            cross_type.path(),
            "work",
            "sato_san",
            serde_json::json!({"entity_id":"sato_san","detached":true,"detached_by":"hide"}),
        );
        entity(
            cross_type.path(),
            "watanabe_san",
            serde_json::json!({"id":"watanabe_san","name":"渡辺さん","type":"Person","is_principal":true}),
        );
        detect(
            cross_type.path(),
            "work",
            "20250310",
            &[
                ("Company", "田中"),
                ("Person", "田中さん"),
                ("Place", "渋谷"),
                ("Person", "渋谷さん"),
                ("Person", "鈴木"),
                ("Company", "鈴木"),
                ("Person", "佐藤"),
                ("Place", "佐藤"),
                ("Person", "渡辺"),
                ("Project", "渡辺"),
            ],
        );
        let mut cross_visible: Vec<(String, String)> =
            detected_name_days(cross_type.path(), "20250101", "20251231", &[])
                .unwrap()
                .into_iter()
                .map(|found| (found.entity_type, found.name))
                .collect();
        cross_visible.sort();
        assert_eq!(
            cross_visible,
            vec![
                ("Company".to_owned(), "鈴木".to_owned()),
                ("Person".to_owned(), "渋谷さん".to_owned()),
                ("Person".to_owned(), "田中さん".to_owned()),
                ("Place".to_owned(), "佐藤".to_owned()),
                ("Project".to_owned(), "渡辺".to_owned()),
            ]
        );

        // Saved Person("高橋さん") must not treat a 1-day backfill-only Company("高橋") as promoted.
        let backfill = tempfile::tempdir().unwrap();
        facet(backfill.path(), "work");
        entity(
            backfill.path(),
            "takahashi_san",
            serde_json::json!({"id":"takahashi_san","name":"高橋さん","type":"Person"}),
        );
        let hist = backfill
            .path()
            .join("chronicle/20250310/import.email/100000_0");
        fs::create_dir_all(&hist).unwrap();
        fs::write(hist.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        detect(
            backfill.path(),
            "work",
            "20250310",
            &[("Person", "高橋"), ("Company", "高橋")],
        );
        let backfill_visible: Vec<(String, String)> =
            detected_name_days(backfill.path(), "20250101", "20251231", &[])
                .unwrap()
                .into_iter()
                .map(|found| (found.entity_type, found.name))
                .collect();
        // The person's row has the name they are saved by.
        assert_eq!(
            backfill_visible,
            vec![("Person".to_owned(), "高橋さん".to_owned())]
        );

        // Conflicting role titles (blocked Person("山田", aka: ["山田部長"]) with
        // a real facet hide link `detached_by: "hide"` + live Person("山田課長"))
        // and colliding-principal bases (principal "Alice Smith" + hidden colleague
        // "Alice Smith님" with `detached_by: "hide"`) must keep polite detections visible.
        let guards_dir = tempfile::tempdir().unwrap();
        facet(guards_dir.path(), "work");
        entity(
            guards_dir.path(),
            "yamada_bucho",
            serde_json::json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person","blocked":true}),
        );
        fs::create_dir_all(guards_dir.path().join("facets/work/entities/yamada_bucho")).unwrap();
        fs::write(
            guards_dir
                .path()
                .join("facets/work/entities/yamada_bucho/entity.json"),
            r#"{"entity_id":"yamada_bucho","detached":true,"detached_by":"hide"}"#,
        )
        .unwrap();
        entity(
            guards_dir.path(),
            "yamada_kacho",
            serde_json::json!({"id":"yamada_kacho","name":"山田課長","type":"Person"}),
        );
        entity(
            guards_dir.path(),
            "alice_owner",
            serde_json::json!({"id":"alice_owner","name":"Alice Smith","type":"Person","is_principal":true}),
        );
        entity(
            guards_dir.path(),
            "alice_colleague",
            serde_json::json!({"id":"alice_colleague","name":"Alice Smith님","type":"Person"}),
        );
        fs::create_dir_all(
            guards_dir
                .path()
                .join("facets/work/entities/alice_colleague"),
        )
        .unwrap();
        fs::write(
            guards_dir
                .path()
                .join("facets/work/entities/alice_colleague/entity.json"),
            r#"{"entity_id":"alice_colleague","detached":true,"detached_by":"hide"}"#,
        )
        .unwrap();
        detect(
            guards_dir.path(),
            "work",
            "20250310",
            &[("Person", "山田さん"), ("Person", "Alice Smith 씨")],
        );
        detect(
            guards_dir.path(),
            "work",
            "20250311",
            &[("Person", "山田さん"), ("Person", "Alice Smith 씨")],
        );
        let mut guards_visible: Vec<(String, String)> =
            detected_name_days(guards_dir.path(), "20250101", "20251231", &[])
                .unwrap()
                .into_iter()
                .map(|found| (found.entity_type, found.name))
                .collect();
        guards_visible.sort();
        assert_eq!(
            guards_visible,
            vec![
                ("Person".to_owned(), "Alice Smith 씨".to_owned()),
                ("Person".to_owned(), "山田さん".to_owned()),
            ]
        );

        // Editing `config/journal.json` (`identity.name`) changes whole-journal
        // colliding-principal `PoliteGuards`, so `NameDaysBasis::standing` must
        // withdraw standing even when `entities/` and `facets/` are untouched.
        let cfg_dir = tempfile::tempdir().unwrap();
        facet(cfg_dir.path(), "work");
        entity(
            cfg_dir.path(),
            "kim_colleague",
            serde_json::json!({"id":"kim_colleague","name":"김민수님","type":"Person"}),
        );
        fs::create_dir_all(cfg_dir.path().join("facets/work/entities/kim_colleague")).unwrap();
        fs::write(
            cfg_dir
                .path()
                .join("facets/work/entities/kim_colleague/entity.json"),
            r#"{"entity_id":"kim_colleague","detached":true,"detached_by":"hide"}"#,
        )
        .unwrap();
        detect(
            cfg_dir.path(),
            "work",
            "20250310",
            &[("Person", "김민수 씨")],
        );
        detect(
            cfg_dir.path(),
            "work",
            "20250311",
            &[("Person", "김민수 씨")],
        );
        let (before_visible, before_basis) =
            detected_name_days_with_basis(cfg_dir.path(), "20250101", "20251231", &[]).unwrap();
        assert!(before_visible.is_empty());
        assert_eq!(before_basis.standing(cfg_dir.path(), &[]), Standing::Same);

        fs::create_dir_all(cfg_dir.path().join("config")).unwrap();
        fs::write(
            cfg_dir.path().join("config/journal.json"),
            r#"{"identity":{"name":"김민수"}}"#,
        )
        .unwrap();
        assert_eq!(
            before_basis.standing(cfg_dir.path(), &[]),
            Standing::Withdrawn
        );

        let (after_visible, after_basis) =
            detected_name_days_with_basis(cfg_dir.path(), "20250101", "20251231", &[]).unwrap();
        assert_eq!(
            after_visible
                .iter()
                .map(|found| (found.entity_type.as_str(), found.name.as_str()))
                .collect::<Vec<_>>(),
            vec![("Person", "김민수 씨")]
        );
        assert_eq!(after_basis.standing(cfg_dir.path(), &[]), Standing::Same);

        // Changing `identity.name` away removes the collision so the colleague's
        // hide covers `"김민수 씨"` again, withdrawing `after_basis`.
        // Vary the file length too. Both writes can have the same
        // modification time on Windows.
        fs::write(
            cfg_dir.path().join("config/journal.json"),
            r#"{"identity":{"name": "박영희"}}"#,
        )
        .unwrap();
        assert_eq!(
            after_basis.standing(cfg_dir.path(), &[]),
            Standing::Withdrawn
        );
    }
}

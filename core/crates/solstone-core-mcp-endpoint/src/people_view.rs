// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deduplicated people range summaries and co-occurrence edges for MCP reads.
//!
//! Every range summary is computed strictly from activities and entities inside
//! the connection's granted facets and categories:
//! - primary presence (`days`, `activities`, `co_occurrence`) counts only
//!   `attendee` and `heard` roles across deduplicated cross-facet moments;
//! - real photo appearances (`visible` on an `import.image` segment carrying
//!   `image_transcript.md` and not `screenshot_transcript.md`) are counted
//!   separately in `in_photo_days` / `in_photo_activities` without inflating
//!   spoken/attended presence or co-occurrence;
//! - `mentioned` and screen-capture / non-photo `on_screen` roles are excluded;
//! - the journal's principal (owner), unnamed voices, blocked entities, and
//!   non-Person entities are excluded.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use serde_json::{Map, Value, json};
use solstone_core_entity::JournalEntity;
use solstone_core_facets::activity_people::{ActivityPeople, NamedPerson, each_person};
use solstone_core_indexer_query::AdmittedCategory;

use crate::dispatch::{DispatchPrincipal, entity_name, entity_reference, fold_literal};
use crate::permissions::ConnectionReadSnapshot;
use crate::references::EntityReference;
use crate::tools::ToolError;
use crate::tools::activities::sort_activity_key;
use solstone_core_segment::activity_images::{ImageSegmentKind, is_real_photo_record};

/// Maximum people names returned per day in `get_week(include=["entities"])`.
pub(crate) const MAX_WEEK_DAY_ENTITIES: usize = 50;
/// Maximum people returned in the page-1 range roster on `get_week(include=["entities"])`.
pub(crate) const MAX_ROSTER_PEOPLE: usize = 200;
/// Maximum co-occurrence pairs returned on page 1 of `get_week(include=["entities"])`.
pub(crate) const MAX_ROSTER_CO_OCCURRENCE: usize = 500;

/// The journal owner and non-person / blocked entity exclusion filter, loaded
/// once per request to keep the owner, blocked entities, and non-Person
/// entities out of people lists and co-occurrence counts, and to say who
/// everyone else is now. Never serialized on wire.
#[derive(Debug)]
pub(crate) struct OwnerIdentity {
    id: Option<String>,
    excluded_ids: BTreeSet<String>,
    excluded_names: BTreeSet<String>,
    /// Places' ids. No one takes part as a place: the owner may have made the
    /// entity one since, and then only the name says who it was.
    places: BTreeSet<String>,
    /// The folded names of the people saved, the other names they go by too.
    people: BTreeSet<String>,
    exclusions: Arc<ActivityEntityExclusions>,
}

impl OwnerIdentity {
    pub(crate) fn load(journal_root: &Path) -> Self {
        let mut id = None;
        let read = solstone_core_entity::live_journal_entities_with_malformed_check(journal_root);
        let read = read.ok();
        let live = read.as_ref().map_or(&[][..], |(live, _)| live);
        let mut excluded_ids =
            solstone_core_entity::hidden_participation_ids_for_live(journal_root, live);
        let mut excluded_names = BTreeSet::new();
        if let Some((_, entity)) = solstone_core_entity::principal_from_live_entities(live) {
            let principal = &entity.value;
            if let Some(pid) = principal
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                id = Some(pid.to_owned());
                excluded_ids.insert(pid.to_owned());
            }
            if let Some(name) = principal
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                excluded_names.insert(fold_literal(name));
            }
            if let Some(aka) = principal.get("aka").and_then(Value::as_array) {
                for alias in aka.iter().filter_map(Value::as_str) {
                    let trimmed = alias.trim();
                    if !trimmed.is_empty() {
                        excluded_names.insert(fold_literal(trimmed));
                    }
                }
            }
        }
        let mut live_person_names = BTreeSet::new();
        let mut candidate_excluded_names = BTreeSet::new();
        let mut places = BTreeSet::new();
        let mut people = BTreeSet::new();
        for (_, entity) in live {
            // The city of Austin doesn't hide a friend called Austin.
            if solstone_core_entity::entity_type_is_place(entity.entity_type()) {
                places.insert(entity.id.clone());
                continue;
            }
            let name = entity_name(&entity.value);
            if !name.is_empty() {
                if excluded_ids.contains(&entity.id) {
                    candidate_excluded_names.insert(fold_literal(&name));
                } else {
                    live_person_names.insert(fold_literal(&name));
                    let other_names = entity.value.get("aka").and_then(Value::as_array);
                    people.extend(
                        std::iter::once(name.as_str())
                            .chain(other_names.into_iter().flatten().filter_map(Value::as_str))
                            .map(|name| fold_literal(name.trim())),
                    );
                }
            }
        }
        for name in candidate_excluded_names {
            if !live_person_names.contains(&name) {
                excluded_names.insert(name);
            }
        }
        Self {
            id,
            excluded_ids,
            excluded_names,
            places,
            people,
            exclusions: Arc::new(ActivityEntityExclusions::of(journal_root, read)),
        }
    }

    /// The other names left out of an activity, from the same read of the
    /// entities.
    pub(crate) fn exclusions(&self) -> Arc<ActivityEntityExclusions> {
        Arc::clone(&self.exclusions)
    }

    /// Who an agent may see for a name on an activity in `facet`, `None` when
    /// they're left out. Without a facet, what any facet hides is left out.
    /// The name can be a placeholder: an unnamed voice.
    pub(crate) fn sees(
        &self,
        facet: Option<&str>,
        name: &str,
        entity_id: Option<&str>,
    ) -> Option<NamedPerson> {
        if self.excludes(entity_id, name) {
            return None;
        }
        self.exclusions.named.for_agents(facet, name, entity_id)
    }

    /// Whether a name on an activity in `facet`, of anything at all, is one the
    /// owner hid, or may be.
    pub(crate) fn hides(&self, facet: Option<&str>, name: &str, entity_id: Option<&str>) -> bool {
        self.exclusions.named.hides(facet, name, entity_id)
    }

    /// [`Self::hides`] for the name of someone, whatever place has it too.
    pub(crate) fn hides_person(
        &self,
        facet: Option<&str>,
        name: &str,
        entity_id: Option<&str>,
    ) -> bool {
        self.exclusions.named.hides_person(facet, name, entity_id)
    }

    /// The id a participant was written down with, unless it's a place's.
    pub(crate) fn someone<'a>(&self, entity_id: Option<&'a str>) -> Option<&'a str> {
        entity_id.filter(|id| !self.places.contains(*id))
    }

    pub(crate) fn matches_id(&self, entity_id: &str) -> bool {
        self.id.as_deref() == Some(entity_id)
    }

    pub(crate) fn matches_name(&self, name: &str) -> bool {
        let trimmed = name.trim();
        !trimmed.is_empty() && self.excluded_names.contains(&fold_literal(trimmed))
    }

    /// Written down with what is now a place's id, it was someone only if a
    /// person of that name is saved. Otherwise the owner has corrected a mistake.
    pub(crate) fn excludes(&self, entity_id: Option<&str>, name: &str) -> bool {
        match (entity_id, self.someone(entity_id)) {
            (_, Some(id)) => self.excluded_ids.contains(id),
            (Some(_), None) => !self.people.contains(&fold_literal(name.trim())),
            (None, None) => self.matches_name(name),
        }
    }
}

/// Entity identifiers and names excluded from `talents/sense.json` fallback
/// resolution: the journal owner (id, canonical name, and `aka`), blocked live
/// entities (id and unambiguous display name), and retired/deleted entity
/// slugs from `entities/retired.json`.
///
/// Unlike [`OwnerIdentity`], this keeps all live non-blocked non-Person
/// entities (such as works, books, projects, companies, tools, and places).
#[derive(Debug)]
pub(crate) struct ActivityEntityExclusions {
    excluded_tokens: BTreeSet<String>,
    named: ActivityPeople,
}

impl ActivityEntityExclusions {
    pub(crate) fn load(journal_root: &Path) -> Self {
        let read = solstone_core_entity::live_journal_entities_with_malformed_check(journal_root);
        Self::of(journal_root, read.ok())
    }

    /// [`Self::load`] from entities just read, `None` when they couldn't be.
    fn of(journal_root: &Path, read: Option<(Vec<(String, JournalEntity)>, bool)>) -> Self {
        let live = read.as_ref().map_or(&[][..], |(live, _)| live);
        let hidden = solstone_core_entity::hidden_participation_ids_for_live(journal_root, live);
        let mut live_ids = BTreeSet::new();
        for (dir, entity) in live {
            live_ids.insert(entity.id.as_str());
            live_ids.insert(dir.as_str());
        }

        let mut excluded_tokens = BTreeSet::new();
        // Deleted entity slugs recorded in `entities/retired.json` (not live again).
        // `hidden_participation_ids_for_live` collects deleted ids/dirs plus
        // blocked/principal/non-person live ids; removing all live ids/dirs leaves
        // strictly the retired/deleted slugs.
        for token in hidden {
            if !live_ids.contains(token.as_str()) {
                let folded = fold_literal(&token);
                if !folded.is_empty() {
                    excluded_tokens.insert(folded);
                }
            }
        }

        // Principal (journal owner): id, canonical name, and aliases.
        if let Some((dir, entity)) = solstone_core_entity::principal_from_live_entities(live) {
            let principal = &entity.value;
            for raw in [
                Some(dir.as_str()),
                Some(entity.id.as_str()),
                principal.get("id").and_then(Value::as_str),
                principal.get("name").and_then(Value::as_str),
            ]
            .into_iter()
            .flatten()
            {
                let folded = fold_literal(raw);
                if !folded.is_empty() {
                    excluded_tokens.insert(folded);
                }
            }
            if let Some(aka) = principal.get("aka").and_then(Value::as_array) {
                for alias in aka.iter().filter_map(Value::as_str) {
                    let folded = fold_literal(alias);
                    if !folded.is_empty() {
                        excluded_tokens.insert(folded);
                    }
                }
            }
        }

        // Blocked live entities: id/dir always excluded; display name excluded
        // only when no live non-blocked entity shares that folded display name.
        let mut live_unblocked_names = BTreeSet::new();
        let mut blocked_candidate_names = BTreeSet::new();
        for (dir, entity) in live {
            let val = &entity.value;
            let blocked = val.get("blocked").and_then(Value::as_bool).unwrap_or(false);
            let is_principal = solstone_core_entity::identity_is_principal(val);
            let name = fold_literal(&entity_name(val));
            if blocked {
                for raw in [dir.as_str(), entity.id.as_str()] {
                    let folded = fold_literal(raw);
                    if !folded.is_empty() {
                        excluded_tokens.insert(folded);
                    }
                }
                if !name.is_empty() {
                    blocked_candidate_names.insert(name);
                }
            } else if !is_principal && !name.is_empty() {
                live_unblocked_names.insert(name);
            }
        }
        for name in blocked_candidate_names {
            if !live_unblocked_names.contains(&name) {
                excluded_tokens.insert(name);
            }
        }

        Self {
            excluded_tokens,
            named: ActivityPeople::of(journal_root, read),
        }
    }

    /// Whether a name an activity in `facet` lists is of someone or something
    /// the owner hid, or may be: by any name they go by, as well as what
    /// [`Self::excludes`] leaves out of what was noted for a segment.
    pub(crate) fn hides(&self, facet: &str, token: &str) -> bool {
        self.named.hides(Some(facet), token, None)
    }

    pub(crate) fn excludes(&self, token: &str) -> bool {
        let folded = fold_literal(token);
        !folded.is_empty() && self.excluded_tokens.contains(&folded)
    }
}

pub(crate) struct PeopleRangeSummary {
    pub(crate) people: Vec<Value>,
    pub(crate) people_truncated: bool,
    pub(crate) co_occurrence: Vec<Value>,
    pub(crate) co_occurrence_truncated: bool,
    pub(crate) targets: Vec<String>,
}

struct AllowedPerson {
    entity_id: String,
    entity_dir: String,
    name: String,
    /// Allowed `(facet_id, facet_dir)` pairs where this entity is attached,
    /// sorted by `facet_id`.
    attached_facets: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PersonKey {
    Entity(String),
    Unlinked(String),
}

impl PersonKey {
    fn wire_id(&self) -> &str {
        match self {
            Self::Entity(id) => id.as_str(),
            Self::Unlinked(key) => key.as_str(),
        }
    }
}

#[derive(Default)]
struct PersonStats {
    display_name: String,
    present_days: BTreeSet<String>,
    activities: usize,
    corresponded_days: BTreeSet<String>,
    corresponded_activities: usize,
    in_photo_days: BTreeSet<String>,
    in_photo_activities: usize,
    facet_counts: BTreeMap<String, usize>,
}

/// Build the deduplicated people range summary and who-with-whom co-occurrence
/// edges across `[day_from, day_to]` strictly from this connection's allowed
/// facets and entities.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_people_range_summary(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    facets: &[(String, String)],
    day_from: &str,
    day_to: &str,
    owner: &OwnerIdentity,
    photo_cache: &mut BTreeMap<(String, String), ImageSegmentKind>,
) -> Result<PeopleRangeSummary, ToolError> {
    people_range(
        journal_root,
        Some(principal),
        snapshot,
        facets,
        day_from,
        day_to,
        owner,
        photo_cache,
        None,
        |folder, facet| {
            solstone_core_entities::photos::has_photo_in_facet(journal_root, folder, facet)
                .map_err(|_| ToolError::FileUnreadable)
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn people_range(
    journal_root: &Path,
    principal: Option<DispatchPrincipal<'_>>,
    snapshot: &ConnectionReadSnapshot,
    facets: &[(String, String)],
    day_from: &str,
    day_to: &str,
    owner: &OwnerIdentity,
    photo_cache: &mut BTreeMap<(String, String), ImageSegmentKind>,
    cancelled: Option<&dyn Fn() -> bool>,
    has_portrait: impl Fn(&str, &str) -> Result<bool, ToolError>,
) -> Result<PeopleRangeSummary, ToolError> {
    let check = || {
        if cancelled.is_some_and(|stop| stop()) {
            Err(ToolError::FileUnreadable)
        } else {
            Ok(())
        }
    };
    let bounded = cancelled.is_some();
    let mut partial = false;
    if !snapshot.categories.contains(&AdmittedCategory::Entities)
        || !snapshot.categories.contains(&AdmittedCategory::Facets)
        || day_from > day_to
    {
        return Ok(PeopleRangeSummary {
            people: Vec::new(),
            people_truncated: false,
            co_occurrence: Vec::new(),
            co_occurrence_truncated: false,
            targets: Vec::new(),
        });
    }

    let identities = solstone_core_facets::read_identity_map(journal_root)
        .map_err(|_| ToolError::FileUnreadable)?;

    let mut allowed_people: BTreeMap<String, AllowedPerson> = BTreeMap::new();
    let mut excluded_names: BTreeSet<String> = BTreeSet::new();

    let mut sorted_facets: Vec<(String, String)> = facets.to_vec();
    sorted_facets.sort_by(|a, b| a.0.cmp(&b.0));

    for (facet_id, facet_dir) in &sorted_facets {
        check()?;
        let mut scoped = solstone_core_facets::list_scoped_facet_entities_with_resolved_ids(
            journal_root,
            facet_dir,
            false,
            true,
            &identities.resolved,
        )
        .map_err(|_| ToolError::FileUnreadable)?;
        scoped.sort_by(|a, b| {
            a.entity_id
                .cmp(&b.entity_id)
                .then_with(|| {
                    (a.relationship_dir != a.entity_id).cmp(&(b.relationship_dir != b.entity_id))
                })
                .then_with(|| a.relationship_dir.cmp(&b.relationship_dir))
        });
        scoped.dedup_by(|a, b| a.entity_id == b.entity_id);

        for item in scoped {
            let name = entity_name(&item.identity);
            let kind = item
                .identity
                .get("type")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let is_person = kind.is_none_or(|k| k.eq_ignore_ascii_case("person"));
            if item.blocked
                || !is_person
                || solstone_core_entity::identity_is_principal(&item.identity)
                || owner.matches_id(&item.entity_id)
            {
                // The city of Austin doesn't hide a friend called Austin.
                if !name.is_empty() && !solstone_core_entity::entity_type_is_place(kind) {
                    excluded_names.insert(fold_literal(&name));
                }
                continue;
            }
            let entry = allowed_people
                .entry(item.entity_id.clone())
                .or_insert_with(|| AllowedPerson {
                    entity_id: item.entity_id.clone(),
                    entity_dir: item.entity_dir.clone(),
                    name,
                    attached_facets: Vec::new(),
                });
            if !entry.attached_facets.iter().any(|(fid, _)| fid == facet_id) {
                entry
                    .attached_facets
                    .push((facet_id.clone(), facet_dir.clone()));
            }
        }
    }

    // Unique display-name -> entity_id lookup across allowed people so records
    // omitting `entity_id` still join onto the entity when unambiguous.
    let mut name_lookup: BTreeMap<String, Option<String>> = BTreeMap::new();
    for person in allowed_people.values() {
        let folded = fold_literal(&person.name);
        name_lookup
            .entry(folded)
            .and_modify(|slot| *slot = None)
            .or_insert_with(|| Some(person.entity_id.clone()));
    }

    struct ScannedActivity {
        day: String,
        sort_key: (String, String, i64, String),
        facet_id: String,
        facet_dir: String,
        record: Map<String, Value>,
    }

    let mut by_day: BTreeMap<String, Vec<ScannedActivity>> = BTreeMap::new();
    let mut remaining = 32 * 1024 * 1024;
    let mut scanned = 0;
    'files: for (facet_id, facet_dir) in &sorted_facets {
        check()?;
        let stems = solstone_core_facets::list_activity_day_stems(journal_root, facet_dir)
            .map_err(|_| ToolError::FileUnreadable)?;
        for day in stems {
            check()?;
            if day.as_str() < day_from || day.as_str() > day_to {
                continue;
            }
            let rel_path = format!("facets/{facet_dir}/activities/{day}.jsonl");
            let day_file_bytes =
                crate::activity_admit::read_contained_source(journal_root, &rel_path)
                    .unwrap_or_default();
            if bounded {
                if day_file_bytes.len() > remaining {
                    partial = true;
                    break 'files;
                }
                remaining -= day_file_bytes.len();
            }
            if day_file_bytes.is_empty() {
                let rows = solstone_core_facets::read_activity_records_strict(
                    journal_root,
                    facet_dir,
                    &day,
                )
                .map_err(|_| ToolError::FileUnreadable)?;
                if !rows.is_empty() {
                    return Err(ToolError::FileUnreadable);
                }
                continue;
            }
            let rows = if bounded {
                solstone_core_facets::parse_activity_records_strict(&day_file_bytes)
                    .map_err(|_| ToolError::FileUnreadable)?
            } else {
                solstone_core_facets::read_activity_records_strict(journal_root, facet_dir, &day)
                    .map_err(|_| ToolError::FileUnreadable)?
            };
            let judged =
                crate::may_see::ActivityDay::new(journal_root, snapshot, facet_dir, &day, &rows);
            for row in rows {
                check()?;
                scanned += 1;
                if bounded && scanned > 10_000 {
                    partial = true;
                    break 'files;
                }
                if judged.shows(&row) != crate::may_see::Shown::Yes
                    || solstone_core_facets::is_body_record(&row)
                {
                    continue;
                }
                let sort_key = sort_activity_key(&day, facet_id, &row);
                by_day
                    .entry(day.clone())
                    .or_default()
                    .push(ScannedActivity {
                        day: day.clone(),
                        sort_key,
                        facet_id: facet_id.clone(),
                        facet_dir: facet_dir.clone(),
                        record: row,
                    });
            }
        }
    }
    let mut stats: BTreeMap<PersonKey, PersonStats> = BTreeMap::new();
    let mut co_acts: BTreeMap<(PersonKey, PersonKey), usize> = BTreeMap::new();
    let mut co_days: BTreeMap<(PersonKey, PersonKey), BTreeSet<String>> = BTreeMap::new();

    let mut pairs = 0usize;
    'days: for (day, mut day_items) in by_day {
        check()?;
        day_items.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
        let merged = solstone_core_facets::merge_moment_copies(
            day_items,
            |item| item.day.as_str(),
            |item| &item.record,
        );
        for moment in merged {
            check()?;
            let mut best_rank: BTreeMap<PersonKey, u8> = BTreeMap::new();
            let mut moment_facets: BTreeMap<PersonKey, BTreeSet<String>> = BTreeMap::new();
            let mut display_names: BTreeMap<PersonKey, String> = BTreeMap::new();

            let mut named = Vec::new();
            let mut given: Vec<(u8, &str)> = Vec::new();
            for copy in std::iter::once(&moment.primary).chain(moment.copies.iter()) {
                let Some(entries) = copy.record.get("participation").and_then(Value::as_array)
                else {
                    continue;
                };
                let photo_rec = is_real_photo_record(journal_root, &day, &copy.record, photo_cache);
                for entry in entries.iter().filter_map(Value::as_object) {
                    let Some(name) = entry.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    let trimmed = name.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let explicit_id = entry.get("entity_id").and_then(Value::as_str);
                    let Some(person) = owner.sees(Some(&copy.facet_dir), trimmed, explicit_id)
                    else {
                        continue;
                    };
                    if solstone_core_entity::is_placeholder_name(&person.name) {
                        continue;
                    }
                    // An id not among this connection's allowed unblocked Person
                    // entities is detached, or outside its facets.
                    if (person.entity_id.as_ref())
                        .is_some_and(|id| !allowed_people.contains_key(id))
                    {
                        continue;
                    }
                    let role = entry
                        .get("role")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let rank = match role {
                        "attendee" => 5,
                        "heard" => 4,
                        "corresponded" => 3,
                        "visible" if photo_rec => 2,
                        "visible" => 0,
                        _ => 1,
                    };
                    named.push((trimmed.to_owned(), person));
                    given.push((rank, &copy.facet_id));
                }
            }
            for each in each_person(named) {
                let folded = fold_literal(&each.person.name);
                let allowed = match &each.person.entity_id {
                    Some(id) => allowed_people.get(id),
                    None if excluded_names.contains(&folded) => continue,
                    None => name_lookup
                        .get(&folded)
                        .and_then(|id| allowed_people.get(id.as_ref()?)),
                };
                let (key, resolved_name) = match allowed {
                    Some(allowed) => (
                        PersonKey::Entity(allowed.entity_id.clone()),
                        allowed.name.clone(),
                    ),
                    None => (
                        PersonKey::Unlinked(format!("name:{folded}")),
                        each.person.name,
                    ),
                };
                for (rank, facet_id) in each.entries.iter().map(|entry| given[*entry]) {
                    best_rank
                        .entry(key.clone())
                        .and_modify(|r| *r = (*r).max(rank))
                        .or_insert(rank);
                    if rank >= 2 {
                        moment_facets
                            .entry(key.clone())
                            .or_default()
                            .insert(facet_id.to_owned());
                        display_names
                            .entry(key.clone())
                            .or_insert_with(|| resolved_name.clone());
                    }
                }
            }

            let mut present_keys: Vec<PersonKey> = Vec::new();
            for (key, rank) in best_rank {
                if rank < 2 {
                    continue;
                }
                let entry = stats.entry(key.clone()).or_default();
                if entry.display_name.is_empty()
                    && let Some(name) = display_names.get(&key)
                {
                    entry.display_name = name.clone();
                }
                if let Some(fids) = moment_facets.get(&key) {
                    for fid in fids {
                        *entry.facet_counts.entry(fid.clone()).or_default() += 1;
                    }
                }
                if rank >= 4 {
                    entry.present_days.insert(day.clone());
                    entry.activities += 1;
                    present_keys.push(key);
                } else if rank == 3 {
                    entry.corresponded_days.insert(day.clone());
                    entry.corresponded_activities += 1;
                } else {
                    entry.in_photo_days.insert(day.clone());
                    entry.in_photo_activities += 1;
                }
            }

            if bounded {
                let n = present_keys.len();
                pairs = pairs.saturating_add(n.saturating_mul(n.saturating_sub(1)) / 2);
                if pairs > 50_000 {
                    partial = true;
                    break 'days;
                }
            }
            present_keys.sort();
            for i in 0..present_keys.len() {
                check()?;
                for j in (i + 1)..present_keys.len() {
                    let pair = (present_keys[i].clone(), present_keys[j].clone());
                    *co_acts.entry(pair.clone()).or_default() += 1;
                    co_days.entry(pair).or_default().insert(day.clone());
                }
            }
        }
    }

    let photos_allowed = snapshot.categories.contains(&AdmittedCategory::ProfilePics)
        && solstone_core_entities::photos::enabled(journal_root)
            .map_err(|_| ToolError::FileUnreadable)?;

    let mut ranked: Vec<(PersonKey, PersonStats)> = stats.into_iter().collect();
    ranked.sort_by(|(a_key, a), (b_key, b)| {
        Reverse(a.present_days.len())
            .cmp(&Reverse(b.present_days.len()))
            .then_with(|| Reverse(a.activities).cmp(&Reverse(b.activities)))
            .then_with(|| {
                Reverse(a.corresponded_days.len()).cmp(&Reverse(b.corresponded_days.len()))
            })
            .then_with(|| {
                Reverse(a.corresponded_activities).cmp(&Reverse(b.corresponded_activities))
            })
            .then_with(|| Reverse(a.in_photo_days.len()).cmp(&Reverse(b.in_photo_days.len())))
            .then_with(|| Reverse(a.in_photo_activities).cmp(&Reverse(b.in_photo_activities)))
            .then_with(|| {
                a.display_name
                    .to_lowercase()
                    .cmp(&b.display_name.to_lowercase())
            })
            .then_with(|| a_key.cmp(b_key))
    });

    let people_truncated = partial || ranked.len() > MAX_ROSTER_PEOPLE;
    let retained: Vec<(PersonKey, PersonStats)> =
        ranked.into_iter().take(MAX_ROSTER_PEOPLE).collect();
    let retained_keys: BTreeSet<PersonKey> = retained.iter().map(|(key, _)| key.clone()).collect();

    let mut people_out = Vec::with_capacity(retained.len());
    let mut targets = Vec::new();
    for (key, st) in retained {
        let mut active_facets: Vec<(String, usize)> = st.facet_counts.into_iter().collect();
        active_facets.sort_by(|a, b| Reverse(a.1).cmp(&Reverse(b.1)).then_with(|| a.0.cmp(&b.0)));

        let mut row = Map::new();
        row.insert("id".to_owned(), json!(key.wire_id()));
        row.insert("name".to_owned(), json!(st.display_name));

        let mut has_photo = false;
        let mut reference_value: Option<String> = None;
        let mut link_entity_id: Option<String> = None;

        if let PersonKey::Entity(ref eid) = key
            && let Some(allowed) = allowed_people.get(eid)
        {
            let mut photo_facets = BTreeSet::new();
            if photos_allowed {
                for (fid, fdir) in &allowed.attached_facets {
                    check()?;
                    if has_portrait(&allowed.entity_dir, fdir)? {
                        photo_facets.insert(fid.clone());
                    }
                }
            }
            has_photo = !photo_facets.is_empty();
            let count_for = |fid: &str| {
                active_facets
                    .iter()
                    .find(|(id, _)| id == fid)
                    .map_or(0, |(_, c)| *c)
            };
            if let Some((primary_fid, primary_fdir)) =
                allowed
                    .attached_facets
                    .iter()
                    .max_by(|(a_fid, _), (b_fid, _)| {
                        photo_facets
                            .contains(a_fid)
                            .cmp(&photo_facets.contains(b_fid))
                            .then_with(|| count_for(a_fid).cmp(&count_for(b_fid)))
                            .then_with(|| b_fid.cmp(a_fid))
                    })
            {
                if let Some(principal) = principal {
                    let reference = entity_reference(
                        principal,
                        snapshot,
                        Some(primary_fdir.as_str()),
                        EntityReference {
                            facet_id: primary_fid.clone(),
                            entity_id: eid.clone(),
                        },
                    )
                    .map_err(|_| ToolError::ReferenceNotFound)?;
                    reference_value = Some(reference);
                }
                let mut audited_facets = BTreeSet::new();
                audited_facets.insert(primary_fid.clone());
                for (fid, _) in &active_facets {
                    audited_facets.insert(fid.clone());
                }
                for fid in audited_facets {
                    targets.push(format!("facet:{fid}/entity:{eid}"));
                }
            }
            link_entity_id = Some(eid.clone());
        }

        if let Some(reference) = reference_value {
            row.insert("reference".to_owned(), json!(reference));
        }
        let facet_ids: Vec<String> = active_facets.into_iter().map(|(fid, _)| fid).collect();
        row.insert("facets".to_owned(), json!(facet_ids));
        row.insert("has_photo".to_owned(), json!(has_photo));
        row.insert("days".to_owned(), json!(st.present_days.len()));
        row.insert("activities".to_owned(), json!(st.activities));
        if st.corresponded_activities > 0 {
            row.insert(
                "corresponded_days".to_owned(),
                json!(st.corresponded_days.len()),
            );
            row.insert(
                "corresponded_activities".to_owned(),
                json!(st.corresponded_activities),
            );
        }
        if st.in_photo_activities > 0 {
            row.insert("in_photo_days".to_owned(), json!(st.in_photo_days.len()));
            row.insert(
                "in_photo_activities".to_owned(),
                json!(st.in_photo_activities),
            );
        }
        let mut active_days = BTreeSet::new();
        active_days.extend(st.present_days.iter().cloned());
        active_days.extend(st.corresponded_days.iter().cloned());
        let span_days = if active_days.is_empty() {
            &st.in_photo_days
        } else {
            &active_days
        };
        if let Some(first) = span_days.first() {
            row.insert("first_day".to_owned(), json!(first));
        }
        if let Some(last) = span_days.last() {
            row.insert("last_day".to_owned(), json!(last));
        }
        let mut value = Value::Object(row);
        if let Some(eid) = link_entity_id {
            crate::journal_links::attach(
                journal_root,
                &mut value,
                solstone_core_journal_link::Place::Person { id: eid },
            );
        }
        people_out.push(value);
    }

    let mut edges: Vec<(PersonKey, PersonKey, usize, usize)> = co_acts
        .into_iter()
        .filter(|((a, b), _)| retained_keys.contains(a) && retained_keys.contains(b))
        .map(|((a, b), acts)| {
            let days = co_days
                .get(&(a.clone(), b.clone()))
                .map_or(0, BTreeSet::len);
            (a, b, acts, days)
        })
        .collect();
    edges.sort_by(|a, b| {
        Reverse(a.2)
            .cmp(&Reverse(b.2))
            .then_with(|| Reverse(a.3).cmp(&Reverse(b.3)))
            .then_with(|| a.0.cmp(&b.0))
            .then_with(|| a.1.cmp(&b.1))
    });

    let co_occurrence_truncated = edges.len() > MAX_ROSTER_CO_OCCURRENCE;
    let co_occurrence = edges
        .into_iter()
        .take(MAX_ROSTER_CO_OCCURRENCE)
        .map(|(a, b, acts, days)| {
            json!({
                "a": a.wire_id(),
                "b": b.wire_id(),
                "activities": acts,
                "days": days,
            })
        })
        .collect();

    Ok(PeopleRangeSummary {
        people: people_out,
        people_truncated,
        co_occurrence,
        co_occurrence_truncated,
        targets,
    })
}

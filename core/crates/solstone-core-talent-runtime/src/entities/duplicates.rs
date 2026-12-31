// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Duplicate discovery between saved entities, without a model.
//!
//! The daily review compares the names one facet detected over its window.
//! This pass looks across the whole registry for what that review can't see:
//! two saved entities that hold one email address or one alias, and two saved
//! entities whose names differ by a middle name or vary across facets. It only
//! suggests. Each pair becomes an open row in the duplicate review and the
//! owner decides; nothing is merged here.
//!
//! Every comparison goes through an index keyed by the shared value (an email,
//! an alias, the start of a name word), so a large registry is never compared
//! pair by pair.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::DiscoveredMergeCandidate;
use solstone_core_entity_matching::{
    ConflictingTitleIndex, honorific_specificity, honorific_titles_conflict, is_name_variant_match,
    normalize_resolution_query, person_name_base_and_title_normalized,
    person_title_variant_compatible, polite_base_normalized, polite_names_match,
};

use super::review::{FORM_WORDS, narrows};

/// The pair's entities hold one email address.
pub const SAME_EMAIL: &str = "same-email";
/// One entity's alias is the other's name or alias.
pub const SHARED_ALIAS: &str = "shared-alias";
/// The names are variants of each other.
pub const NAME_VARIANT: &str = "name-variant";

/// Shorter aliases ("Al", "J") name too many people to pair on.
const MIN_ALIAS_CHARS: usize = 3;
/// An email or alias more saved entities hold than this belongs to a group
/// (a shared inbox, a team's name), not to one person or thing.
const MAX_HOLDERS: usize = 3;
/// The most entities compared under one name word. A word more names carry
/// is left to the other words of those names.
const MAX_NAME_WORD: usize = 48;
/// The leading characters of a name word that group names for comparison;
/// a name variant shares at least this much of one word.
const NAME_WORD_KEY: usize = 4;

/// What one pass found and recorded.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DuplicateDiscovery {
    /// Pairs found, before those already suggested or answered were left out.
    pub found: usize,
    /// New open suggestions written.
    pub recorded: usize,
}

/// A saved entity as discovery reads it.
struct Saved {
    id: String,
    name: String,
    entity_type: String,
    /// The facets it is attached to, not detached from.
    facets: BTreeSet<String>,
    emails: Vec<String>,
    akas: Vec<String>,
}

/// Find duplicate pairs among the journal's saved entities and record each new
/// one as an open suggestion first surfaced on `day`. A pair that already has a
/// row (open, answered or resolved, in any facet), that the owner kept separate
/// as speakers, or whose speaker suggestion they dismissed, is never suggested.
/// The owner's own entity, hidden entities and entities in the trash or merged
/// away are never paired.
pub fn record_duplicate_candidates(
    journal: &Path,
    day: &str,
) -> Result<DuplicateDiscovery, String> {
    let (saved, conflicting_titles, links_complete) = saved_entities(journal)?;
    let (mut pairs, compared) = find_pairs(&saved, &conflicting_titles);
    if links_complete {
        add_person_pairs(&saved, &conflicting_titles, &mut pairs);
    }
    let found = pairs.len();
    log::debug!(
        "entity duplicates: {} saved entities, {compared} name comparisons",
        saved.len()
    );
    let merges = solstone_core_entity::ConfirmedMerges::load(journal)?;
    let dismissed = dismissed_speaker_pairs(journal, &merges)?;
    let keep_separate = active_keep_separate_pairs(journal, &merges)?;
    let mut discovered = Vec::new();
    for ((left, right), (basis, summary)) in pairs {
        let (a, b) = (&saved[left], &saved[right]);
        let Some(canonical) = merges.canonical_pair(&a.id, &b.id)? else {
            continue;
        };
        if dismissed.contains(&canonical) || keep_separate.contains(&canonical) {
            continue;
        }
        let (source, target) = if fuller(b, a) { (a, b) } else { (b, a) };
        let Some(facet) = filing_facet(source, target) else {
            continue;
        };
        discovered.push(DiscoveredMergeCandidate {
            facet,
            source: source.name.clone(),
            source_slug: source.id.clone(),
            target: target.name.clone(),
            target_slug: target.id.clone(),
            basis: basis.to_owned(),
            summary,
        });
    }
    let recorded =
        solstone_core_entity::record_discovered_merge_candidates(journal, day, &discovered)
            .map_err(|error| error.to_string())?;
    if recorded > 0 {
        log::info!("entity duplicates: {found} pairs found, {recorded} new suggestions");
    }
    Ok(DuplicateDiscovery { found, recorded })
}

fn saved_entities(journal: &Path) -> Result<(Vec<Saved>, ConflictingTitleIndex, bool), String> {
    let mut facets: HashMap<String, BTreeSet<String>> = HashMap::new();
    let plan = solstone_core_facets::plan_facet_entity_relationships(journal)
        .map_err(|error| error.to_string())?;
    let links_complete = plan.damaged_paths.is_empty();
    if !links_complete {
        log::warn!(
            "entity duplicates: skipping additional person comparisons ({} damaged facet paths)",
            plan.damaged_paths.len()
        );
    }
    for link in plan.relationships {
        if !link.is_detached {
            facets
                .entry(link.entity_id)
                .or_default()
                .insert(link.facet_dir);
        }
    }
    let strings = |value: &Value, field: &str| -> Vec<String> {
        value
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let all_entities = solstone_core_entity::load_all_journal_entities(journal)
        .map_err(|error| error.to_string())?;
    // Compute conflicting role titles across ALL saved Person entities
    // (including principal, blocked, and untyped legacy Person records) before
    // filtering out principal/blocked entities from pair discovery.
    let mut conflicting_titles = ConflictingTitleIndex::new();
    for entity in &all_entities {
        if !solstone_core_entity::entity_type_is_person(entity.entity_type()) {
            continue;
        }
        if let Some(name) = entity
            .value
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            conflicting_titles.record_form(name);
        }
        for aka in strings(&entity.value, "aka") {
            conflicting_titles.record_form(&aka);
        }
    }
    let saved = all_entities
        .into_iter()
        .filter(|entity| !entity.is_principal() && !entity.is_blocked())
        .filter_map(|entity| {
            let name = entity.value.get("name").and_then(Value::as_str)?.trim();
            if name.is_empty() {
                return None;
            }
            Some(Saved {
                name: name.to_owned(),
                entity_type: entity.entity_type().unwrap_or_default().trim().to_owned(),
                facets: facets.remove(&entity.id).unwrap_or_default(),
                emails: strings(&entity.value, "emails"),
                akas: strings(&entity.value, "aka"),
                id: entity.id.clone(),
            })
        })
        .collect();
    Ok((saved, conflicting_titles, links_complete))
}

type Pairs = BTreeMap<(usize, usize), (&'static str, String)>;

/// Every pair found, keyed by the two entities' places in `saved`, with the
/// strongest basis that found it: an email, then an alias, then the names;
/// and how many name pairs were compared.
fn find_pairs(saved: &[Saved], conflicting_titles: &ConflictingTitleIndex) -> (Pairs, usize) {
    let mut pairs = Pairs::new();

    let mut emails: HashMap<String, Vec<(usize, &str)>> = HashMap::new();
    for (index, entity) in saved.iter().enumerate() {
        for email in &entity.emails {
            let key = email.to_lowercase();
            if key.contains('@') {
                emails.entry(key).or_default().push((index, email));
            }
        }
    }
    for holders in emails.into_values() {
        for (left, right, written) in holder_pairs(&holders) {
            pairs
                .entry((left, right))
                .or_insert((SAME_EMAIL, written.to_owned()));
        }
    }

    // A name enters the index too, so one entity's alias meets the other's
    // name; two bare names meeting are left to the name comparison below.
    let mut aliases: HashMap<String, Vec<(usize, &str, bool)>> = HashMap::new();
    for (index, entity) in saved.iter().enumerate() {
        let names = std::iter::once((entity.name.as_str(), false))
            .chain(entity.akas.iter().map(|aka| (aka.as_str(), true)));
        for (written, is_alias) in names {
            let key = normalize_resolution_query(written);
            if key.chars().count() >= MIN_ALIAS_CHARS {
                aliases
                    .entry(key)
                    .or_default()
                    .push((index, written, is_alias));
            }
        }
    }
    for holders in aliases.into_values() {
        let entities = holders
            .iter()
            .map(|(index, written, _)| (*index, *written))
            .collect::<Vec<_>>();
        for (left, right, _) in holder_pairs(&entities) {
            let alias = holders
                .iter()
                .find(|(index, _, is_alias)| *is_alias && (*index == left || *index == right));
            if let Some((_, written, _)) = alias
                && same_kind(&saved[left], &saved[right])
                && !(solstone_core_entity::entity_type_is_person(Some(&saved[left].entity_type))
                    && has_person_title_conflict(&saved[left], &saved[right], conflicting_titles))
            {
                pairs
                    .entry((left, right))
                    .or_insert((SHARED_ALIAS, (*written).to_owned()));
            }
        }
    }

    let mut words: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, entity) in saved.iter().enumerate() {
        // A pair across facets: an entity attached nowhere has none to cross.
        if entity.facets.is_empty() {
            continue;
        }
        let mut keys = HashSet::new();
        for word in normalize_resolution_query(&entity.name).split_whitespace() {
            if FORM_WORDS.contains(&word) {
                continue;
            }
            let key = word.chars().take(NAME_WORD_KEY).collect::<String>();
            if keys.insert(key.clone()) {
                words.entry(key).or_default().push(index);
            }
        }
    }
    let mut compared = HashSet::new();
    for holders in words.values() {
        if holders.len() > MAX_NAME_WORD {
            continue;
        }
        for (place, &left) in holders.iter().enumerate() {
            for &right in &holders[place + 1..] {
                let key = (left.min(right), left.max(right));
                if pairs.contains_key(&key) || !compared.insert(key) {
                    continue;
                }
                let (a, b) = (&saved[key.0], &saved[key.1]);
                let both_person = solstone_core_entity::entity_type_is_person(Some(&a.entity_type))
                    && solstone_core_entity::entity_type_is_person(Some(&b.entity_type));
                if a.facets.is_disjoint(&b.facets)
                    && same_kind(a, b)
                    && is_name_variant_match(&a.name, &b.name)
                    && !(polite_names_match(&a.name, &b.name) && !both_person)
                    && !narrows(&a.name, &b.name)
                    && !(both_person && has_person_title_conflict(a, b, conflicting_titles))
                {
                    pairs.insert(key, (NAME_VARIANT, String::new()));
                }
            }
        }
    }
    (pairs, compared.len())
}

fn has_person_title_conflict(
    left: &Saved,
    right: &Saved,
    conflicting_titles: &ConflictingTitleIndex,
) -> bool {
    for left_form in std::iter::once(left.name.as_str()).chain(left.akas.iter().map(String::as_str))
    {
        for right_form in
            std::iter::once(right.name.as_str()).chain(right.akas.iter().map(String::as_str))
        {
            if honorific_titles_conflict(left_form, right_form) {
                return true;
            }
        }
    }
    let left_norm = normalize_resolution_query(&left.name);
    let right_norm = normalize_resolution_query(&right.name);
    if person_title_variant_compatible(&left.name, &right.name) {
        let (base, _) = person_name_base_and_title_normalized(&left_norm);
        if conflicting_titles.conflicts_with_base(base) {
            return true;
        }
    }
    let left_base = polite_base_normalized(&left_norm);
    let right_base = polite_base_normalized(&right_norm);
    left_base == right_base && conflicting_titles.conflicts_with_base(left_base)
}

fn add_person_pairs(
    saved: &[Saved],
    conflicting_titles: &ConflictingTitleIndex,
    pairs: &mut Pairs,
) {
    // The broader comparison needs separate facets. Identical
    // personal names, one added middle word, or compatible Japanese/Korean
    // honorific/title variants also warrant review within a facet or when
    // only one person has a facet.
    let mut people = HashMap::new();
    let mut honorific_people: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, entity) in saved.iter().enumerate() {
        if !solstone_core_entity::entity_type_is_person(Some(&entity.entity_type))
            || solstone_core_entity::is_placeholder_name_or_slug(&entity.name)
            || solstone_core_entity::is_non_entity_person_label(&entity.name)
        {
            continue;
        }
        let folded = normalize_resolution_query(&entity.name);
        if let Some((first, middle, last)) =
            solstone_core_entity_matching::person_name_parts(&folded)
        {
            people
                .entry((first.to_owned(), last.to_owned()))
                .or_insert_with(Vec::new)
                .push((index, middle.map(str::to_owned)));
        }
        let (base, _) = person_name_base_and_title_normalized(&folded);
        if !base.is_empty() {
            honorific_people
                .entry(base.to_owned())
                .or_default()
                .push(index);
        }
    }
    for holders in people.values() {
        if holders.len() > MAX_HOLDERS {
            continue;
        }
        for (pos, (left, a)) in holders.iter().enumerate() {
            for (right, b) in &holders[pos + 1..] {
                if a.is_some() && b.is_some() && a != b {
                    continue;
                }
                let (x, y) = (&saved[*left], &saved[*right]);
                if (x.facets.is_empty() && y.facets.is_empty())
                    || has_person_title_conflict(x, y, conflicting_titles)
                    || (!x.emails.is_empty()
                        && !y.emails.is_empty()
                        && !x.emails.iter().any(|email| {
                            y.emails
                                .iter()
                                .any(|other| email.eq_ignore_ascii_case(other))
                        }))
                {
                    continue;
                }
                pairs
                    .entry((*left, *right))
                    .or_insert((NAME_VARIANT, String::new()));
            }
        }
    }
    for (base, holders) in &honorific_people {
        if holders.len() < 2
            || holders.len() > MAX_HOLDERS
            || conflicting_titles.conflicts_with_base(base)
        {
            continue;
        }
        for (pos, &left) in holders.iter().enumerate() {
            for &right in &holders[pos + 1..] {
                let key = (left.min(right), left.max(right));
                if pairs.contains_key(&key) {
                    continue;
                }
                let (x, y) = (&saved[key.0], &saved[key.1]);
                if (x.facets.is_empty() && y.facets.is_empty())
                    || (!x.emails.is_empty()
                        && !y.emails.is_empty()
                        && !x.emails.iter().any(|email| {
                            y.emails
                                .iter()
                                .any(|other| email.eq_ignore_ascii_case(other))
                        }))
                    || !person_title_variant_compatible(&x.name, &y.name)
                    || has_person_title_conflict(x, y, conflicting_titles)
                {
                    continue;
                }
                pairs.insert(key, (NAME_VARIANT, String::new()));
            }
        }
    }
}

/// The distinct entity pairs among one value's holders, each with the value as
/// the first of them wrote it; none when too many hold it.
fn holder_pairs<'a>(holders: &[(usize, &'a str)]) -> Vec<(usize, usize, &'a str)> {
    let mut entities: Vec<(usize, &str)> = Vec::new();
    for &(index, written) in holders {
        if !entities.iter().any(|(held, _)| *held == index) {
            entities.push((index, written));
        }
    }
    if entities.len() < 2 || entities.len() > MAX_HOLDERS {
        return Vec::new();
    }
    let mut pairs = Vec::new();
    for (place, &(left, written)) in entities.iter().enumerate() {
        for &(right, _) in &entities[place + 1..] {
            pairs.push((left.min(right), left.max(right), written));
        }
    }
    pairs
}

/// Both of one type, or a company and a place. No type is a person's.
fn same_kind(a: &Saved, b: &Saved) -> bool {
    solstone_core_entity_matching::same_kind(Some(&a.entity_type), Some(&b.entity_type))
}

/// Whether `a`'s name is the fuller of the two, so it is kept: for compatible
/// Japanese/Korean honorific or title variants of a person, the bare or less
/// decorated name is preferred; otherwise more words, then more characters,
/// then the earlier id.
fn fuller(a: &Saved, b: &Saved) -> bool {
    if solstone_core_entity::entity_type_is_person(Some(&a.entity_type))
        && solstone_core_entity::entity_type_is_person(Some(&b.entity_type))
        && person_title_variant_compatible(&a.name, &b.name)
    {
        let spec_a = honorific_specificity(&a.name);
        let spec_b = honorific_specificity(&b.name);
        if spec_a != spec_b {
            return spec_a < spec_b;
        }
    }
    let size = |entity: &Saved| {
        (
            entity.name.split_whitespace().count(),
            entity.name.chars().count(),
        )
    };
    size(a).cmp(&size(b)).then_with(|| b.id.cmp(&a.id)).is_gt()
}

/// The facet a suggestion is filed under: one both are attached to, else the
/// source's, else the target's; always a facet one of them is in.
fn filing_facet(source: &Saved, target: &Saved) -> Option<String> {
    source
        .facets
        .intersection(&target.facets)
        .next()
        .or_else(|| source.facets.iter().next())
        .or_else(|| target.facets.iter().next())
        .cloned()
}

/// Speaker suggestions the owner dismissed, by confirmed canonical entity pair.
fn dismissed_speaker_pairs(
    journal: &Path,
    merges: &solstone_core_entity::ConfirmedMerges,
) -> Result<BTreeSet<(String, String)>, String> {
    let rows =
        solstone_core_speaker_resolve::speaker_review_candidates::load_candidates_strict(journal)
            .map_err(|error| error.to_string())?;
    merges.canonical_pair_set(
        rows.iter()
            .filter(|row| row.get("status").and_then(Value::as_str) == Some("dismissed"))
            .filter_map(|row| {
                Some((
                    row.get("source_id")?.as_str().filter(|s| !s.is_empty())?,
                    row.get("target_id")?.as_str().filter(|s| !s.is_empty())?,
                ))
            }),
    )
}

/// Active speaker keep-separate assertions folded once, by confirmed canonical pair.
fn active_keep_separate_pairs(
    journal: &Path,
    merges: &solstone_core_entity::ConfirmedMerges,
) -> Result<BTreeSet<(String, String)>, String> {
    let assertions = solstone_core_speaker_resolve::keep_separate::fold_assertions(journal)
        .map_err(|error| error.to_string())?;
    merges.canonical_pair_set(assertions.values().map(|assertion| {
        (
            assertion.entity_id_a.as_str(),
            assertion.entity_id_b.as_str(),
        )
    }))
}

#[cfg(test)]
#[path = "duplicates_tests.rs"]
mod tests;

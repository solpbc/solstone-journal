// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity-review hook.
use solstone_core_cli_copy::MessageDetail;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::contract::{CommitPlan, GateDecision, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};
use caseless::default_case_fold_str;
use serde_json::{Map, Value};
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReviewState {
    packet: String,
}

const REVIEW_WINDOW_DAYS: i64 = solstone_core_facets::PLACE_WINDOW_DAYS;

fn format_name_key(name: &str) -> (String, String) {
    (default_case_fold_str(name), name.to_owned())
}

fn review_days(day: &str) -> Vec<String> {
    let Some(day) = solstone_core_time::parse_day(day) else {
        return Vec::new();
    };
    (1..=REVIEW_WINDOW_DAYS)
        .rev()
        .filter_map(|offset| day.checked_sub(jiff::Span::new().days(offset)).ok())
        .map(solstone_core_time::day_key)
        .collect()
}

/// Whether `name` is, as written, the name of a known entity other than the
/// owner: the confident tiers only (name or alias, ignoring case, email, id,
/// guarded polite honorifics using whole-journal `PoliteGuards`).
fn names_known_other(
    name: &str,
    candidates: &[solstone_core_entity_matching::EntityNameCandidate],
    known_matcher: &solstone_core_entity_matching::ConfidentMatcher,
    owner: &crate::JournalOwner,
) -> bool {
    known_matcher
        .find_for(name, solstone_core_entity_matching::NameOf::PERSON)
        .is_some_and(|index| candidates[index].id.as_deref() != owner.id.as_deref())
}

/// The days the daily log has to have kept a name on. A place needs one, and
/// to have come up on [`solstone_core_facets::PLACE_MIN_DAYS`].
fn threshold(entity_type: &str) -> usize {
    match entity_type {
        "Place" => 1,
        "Person" => 2,
        "Company" | "Project" => 3,
        "Tool" => 5,
        _ => 5,
    }
}

/// The most candidates one review reads. A day with more keeps the rest for a
/// later day, when they recur.
const MAX_CANDIDATES: usize = 20;
/// The most notes one candidate carries: its latest, at most one per window day.
const MAX_CONTEXTS: usize = REVIEW_WINDOW_DAYS as usize;
/// The longest note shown, in characters.
const MAX_CONTEXT_CHARS: usize = 480;
/// The most name pairs one review reads.
const MAX_PAIRS: usize = 60;
/// What the request adds around the talent's own text.
const FRAMING_TOKENS: u32 = 256;

#[derive(Clone, Debug, PartialEq)]
struct ReviewInputs {
    eligible: Vec<Value>,
    hints: Vec<(String, String)>,
    prior: Vec<Value>,
    /// The type each pair name carries on the most days, shown beside it.
    types: BTreeMap<String, String>,
    /// How many window days each pair name was seen, for ranking.
    name_days: BTreeMap<String, usize>,
    /// Resolved proposal slug per normalized hint endpoint name (omitted for
    /// unpromoted candidates whose raw slug is occupied by a distinct entity).
    hint_slugs: BTreeMap<String, String>,
}

fn pair_key(left: &str, right: &str) -> BTreeSet<String> {
    BTreeSet::from([
        solstone_core_entity_matching::entity_slug(left),
        solstone_core_entity_matching::entity_slug(right),
    ])
}

fn name_pair_key(left: &str, right: &str) -> BTreeSet<String> {
    BTreeSet::from([
        solstone_core_entity_matching::normalize_resolution_query(left),
        solstone_core_entity_matching::normalize_resolution_query(right),
    ])
}

fn row_name_pair_key(row: &Value) -> Option<BTreeSet<String>> {
    let source = row["source"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let target = row["target"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    Some(name_pair_key(source, target))
}

/// A suggestion row's source and target ids, from its names when it has none.
fn row_slugs(row: &Value) -> (String, String) {
    let side = |slug: &str, name: &str| {
        row[slug]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                solstone_core_entity_matching::entity_slug(row[name].as_str().unwrap_or_default())
            })
    };
    (side("source_slug", "source"), side("target_slug", "target"))
}

fn row_pair_key(row: &Value) -> BTreeSet<String> {
    let (source, target) = row_slugs(row);
    BTreeSet::from([source, target])
}

/// A candidate seen on more days comes first.
fn candidate_rank(item: &Value) -> (std::cmp::Reverse<u64>, (String, String)) {
    (
        std::cmp::Reverse(item["day_count"].as_u64().unwrap_or_default()),
        format_name_key(item["name"].as_str().unwrap_or_default()),
    )
}

/// A pair's place in line: untouched, unproposed, fewer days, then by name.
type PairRank = (
    bool,
    bool,
    std::cmp::Reverse<usize>,
    (String, String),
    (String, String),
);

/// A pair touching a candidate comes first, then one already proposed, then the
/// pair whose names were seen on more days.
fn pair_rank(inputs: &ReviewInputs, (left, right): &(String, String)) -> PairRank {
    let key = pair_key(left, right);
    let resolved_key = inputs
        .hint_slugs
        .get(&solstone_core_entity_matching::normalize_resolution_query(
            left,
        ))
        .zip(
            inputs
                .hint_slugs
                .get(&solstone_core_entity_matching::normalize_resolution_query(
                    right,
                )),
        )
        .map(|(l, r)| BTreeSet::from([l.clone(), r.clone()]));
    let touches = inputs.eligible.iter().any(|item| {
        item["slug"].as_str().is_some_and(|slug| {
            key.contains(slug) || resolved_key.as_ref().is_some_and(|k| k.contains(slug))
        })
    });
    let proposed = inputs.prior.iter().any(|row| {
        let rk = row_pair_key(row);
        rk == key || resolved_key.as_ref().is_some_and(|k| *k == rk)
    });
    let days = inputs.name_days.get(left).copied().unwrap_or_default()
        + inputs.name_days.get(right).copied().unwrap_or_default();
    (
        !touches,
        !proposed,
        std::cmp::Reverse(days),
        format_name_key(left),
        format_name_key(right),
    )
}

fn sort_for_display(inputs: &mut ReviewInputs) {
    inputs.eligible.sort_by_key(|item| {
        (
            format_name_key(item["name"].as_str().unwrap_or_default()),
            item["type"].as_str().unwrap_or_default().to_owned(),
        )
    });
    inputs
        .hints
        .sort_by_key(|pair| (format_name_key(&pair.0), format_name_key(&pair.1)));
}

/// Keep the highest-ranked candidates and pairs within the count bounds.
fn bound(inputs: &mut ReviewInputs) {
    inputs.eligible.sort_by_key(candidate_rank);
    inputs.eligible.truncate(MAX_CANDIDATES);
    let ranked = {
        let mut hints = inputs.hints.clone();
        hints.sort_by_key(|pair| pair_rank(inputs, pair));
        hints
    };
    inputs.hints = ranked.into_iter().take(MAX_PAIRS).collect();
    keep_prior_for_pairs(inputs);
    sort_for_display(inputs);
}

fn keep_prior_for_pairs(inputs: &mut ReviewInputs) {
    let live_hint_keys = inputs
        .hints
        .iter()
        .flat_map(|(left, right)| [left, right])
        .map(|name| solstone_core_entity_matching::normalize_resolution_query(name))
        .collect::<BTreeSet<_>>();
    inputs
        .hint_slugs
        .retain(|key, _| live_hint_keys.contains(key));
    let live_names = inputs
        .hints
        .iter()
        .map(|(left, right)| name_pair_key(left, right))
        .collect::<BTreeSet<_>>();
    let live_resolved_slugs = inputs
        .hints
        .iter()
        .filter_map(|(left, right)| {
            let l = inputs.hint_slugs.get(
                &solstone_core_entity_matching::normalize_resolution_query(left),
            )?;
            let r = inputs.hint_slugs.get(
                &solstone_core_entity_matching::normalize_resolution_query(right),
            )?;
            Some(BTreeSet::from([l.clone(), r.clone()]))
        })
        .collect::<BTreeSet<_>>();
    inputs.prior.retain(|row| {
        live_resolved_slugs.contains(&row_pair_key(row))
            || row_name_pair_key(row).is_some_and(|key| live_names.contains(&key))
    });
}

/// The input budget at the floor window, less the talent's own text.
fn packet_budget(template: &str, max_output_tokens: u32) -> u32 {
    solstone_core_local::generate::compute_input_budget(
        max_output_tokens,
        solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
    )
    .saturating_sub(solstone_core_tokens::count(
        &template.replace("$review_packet", ""),
    ))
    .saturating_sub(FRAMING_TOKENS)
}

/// The counts above fit the floor for ordinary text. A script that takes more
/// tokens per character can still overflow it, so the lowest-ranked pairs, and
/// then candidates, wait for a later day until the packet fits.
fn fit_to_budget(inputs: &mut ReviewInputs, budget: u32) {
    while solstone_core_tokens::count(&format_review_packet(inputs)) > budget {
        if !inputs.hints.is_empty() {
            let worst = inputs
                .hints
                .iter()
                .enumerate()
                .max_by_key(|(_, pair)| pair_rank(inputs, pair))
                .map(|(index, _)| index)
                .expect("pairs are not empty");
            inputs.hints.remove(worst);
            keep_prior_for_pairs(inputs);
        } else if inputs.eligible.len() > 1 {
            let worst = inputs
                .eligible
                .iter()
                .enumerate()
                .max_by_key(|(_, item)| candidate_rank(item))
                .map(|(index, _)| index)
                .expect("candidates are not empty");
            inputs.eligible.remove(worst);
        } else {
            break;
        }
    }
}

/// Words that name a thing's form, not a different thing.
pub(super) const FORM_WORDS: [&str; 10] = [
    "the",
    "inc",
    "llc",
    "ltd",
    "corp",
    "corporation",
    "co",
    "company",
    "gmbh",
    "plc",
];

/// One name is the other plus words that narrow it: a product of a company, a
/// part of a project, a version of a tool, a surname after a first name. The
/// review's own standard calls those different things, or can't tell them
/// apart, so the pair is not asked: a wrong merge is worse than a missed one.
/// A name that adds only a corporate suffix or a leading article is still asked.
pub(super) fn narrows(left: &str, right: &str) -> bool {
    if solstone_core_entity_matching::polite_names_match(left, right) {
        return false;
    }
    let words = |name: &str| {
        solstone_core_entity_matching::entity_slug(name)
            .split('_')
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let (left_words, right_words) = (words(left), words(right));
    let (longer, shorter) = if left_words.len() > right_words.len() {
        (&left_words, &right_words)
    } else {
        (&right_words, &left_words)
    };
    let n = shorter.len();
    if longer.len() == n || shorter.first().is_none_or(String::is_empty) {
        return false;
    }
    let extra = if longer[..n] == shorter[..] {
        &longer[n..]
    } else if longer[longer.len() - n..] == shorter[..] {
        &longer[..longer.len() - n]
    } else {
        return false;
    };
    !extra.iter().all(|word| FORM_WORDS.contains(&word.as_str()))
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_CONTEXT_CHARS {
        return text.to_owned();
    }
    let cut = text.chars().take(MAX_CONTEXT_CHARS - 1).collect::<String>();
    format!("{}…", cut.trim_end())
}

type CandidateBucket = (
    BTreeSet<String>,
    BTreeMap<String, BTreeSet<String>>,
    Vec<Value>,
);

/// The type carried on the most days, with its day count. A tie for the most days has no
/// dominant type. A company's and a place's days count together, toward whichever has more:
/// a business with an address is read as either. Between those two a tie is a place's.
fn dominant_type(type_days: &BTreeMap<String, BTreeSet<String>>) -> Option<(&str, usize)> {
    let mut counts: Vec<(&str, usize)> = type_days
        .iter()
        .map(|(entity_type, days)| (entity_type.as_str(), days.len()))
        .collect();
    if let (Some(company), Some(place)) = (type_days.get("Company"), type_days.get("Place")) {
        let winner = if company.len() > place.len() {
            "Company"
        } else {
            "Place"
        };
        counts.retain(|(entity_type, _)| !matches!(*entity_type, "Company" | "Place"));
        counts.push((winner, company.union(place).count()));
    }
    let most = counts.iter().map(|(_, days)| *days).max()?;
    let mut leaders = counts.into_iter().filter(|(_, days)| *days == most);
    let leader = leaders.next()?;
    leaders.next().is_none().then_some(leader)
}

/// The days of the review's window each place came up on, by the id it would be
/// saved with. See [`solstone_core_facets::places_that_came_up`]. A day that
/// can't be listed counts for none, so everyone else is still reviewed.
fn place_days(journal: &Path, day: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for day in review_days(day) {
        match solstone_core_facets::places_that_came_up(journal, &day, |_| true) {
            Ok(places) => {
                for place in places {
                    found.entry(place).or_default().insert(day.clone());
                }
            }
            Err(error) => log::warn!("entity review: {day}'s places can't be read: {error}"),
        }
    }
    found
}

/// What a promoted candidate is saved as being. `description` is the review's own
/// words on why it matters, which for a place tell what happened there, who went
/// or whose home it is. A place coming up shows none of that, so a place is only
/// its `kind`. Empty when the answer doesn't say.
fn saved_description(candidate: &Value, answer: &Value) -> String {
    let text = |key: &str| answer[key].as_str().unwrap_or_default().trim();
    if !solstone_core_entity::entity_type_is_place(candidate["type"].as_str()) {
        return text("description").to_owned();
    }
    let mut letters = text("kind").trim_end_matches('.').chars();
    letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(letters)
        .collect()
}

/// Whether it's the place's turn when a person and a place of one name could
/// both be offered on `day`. The review's answer names a candidate by name
/// alone, so only one of them is read at a time. The turns follow no regular
/// step, so a week's rhythm never keeps giving it to the same one.
fn place_goes_first(day: &str) -> bool {
    solstone_core_time::parse_day(day).is_some_and(|day| {
        let since = day
            .since(jiff::civil::date(2000, 1, 1))
            .map_or(0, |span| span.get_days());
        since.count_ones() % 2 == 1
    })
}

/// The bucket every name the owner answers to falls into. No entity slug is
/// empty, so it never collides with another candidate's bucket.
const OWNER_BUCKET: &str = "";

/// Whether an entity this facet knows is already the one the days name. `days`
/// is what they say of it: a place's days are never covered by a person of the
/// name, whichever type they come out as, nor a person's by a place. A person and
/// a thing can share the name, so when the days' own side has it, only that side
/// is asked: one the owner removed is known, whoever else has its name.
fn known_covers_candidate(
    name: &str,
    entity_type: &str,
    days: Option<&str>,
    known: &[solstone_core_facets::ScopedFacetEntity],
    candidates: &[solstone_core_entity_matching::EntityNameCandidate],
    owner: &crate::JournalOwner,
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
) -> bool {
    if name.is_empty() {
        return false;
    }
    let norm = solstone_core_entity_matching::normalize_resolution_query(name);
    fn type_of(known: &solstone_core_facets::ScopedFacetEntity) -> Option<&str> {
        known.identity.get("type").and_then(Value::as_str)
    }
    let own_side = |known: &solstone_core_facets::ScopedFacetEntity| {
        let is_person = solstone_core_entity::entity_type_is_person;
        is_person(type_of(known)) == is_person(days)
    };
    let own_side_has_it = known.iter().zip(candidates).any(|(known, candidate)| {
        own_side(known)
            && solstone_core_entity_matching::normalize_resolution_query(&candidate.name) == norm
    });
    let (known, candidates): (Vec<_>, Vec<_>) = known
        .iter()
        .zip(candidates)
        .filter(|(known, _)| {
            // A name that is still here is none of the hidden people's, though
            // one of them may hold the id it would have.
            let hidden_person =
                known.blocked && solstone_core_entity::entity_type_is_person(type_of(known));
            !hidden_person
                && !solstone_core_entity_matching::types_apart(days, type_of(known))
                && (!own_side_has_it || own_side(known))
        })
        .unzip();
    let slug = solstone_core_entity_matching::entity_slug(name);

    // 1. Non-polite high-confidence tiers (Tier 1 Exact, Tier 2 CaseInsensitive,
    //    Tier 3 Email, Tier 4 Slug) in exact `ConfidentMatcher` priority order.
    //    Evaluated independently of Layer A polite matching so a rejected polite
    //    match (e.g., Person("Aliceさん") against Company("Alice")) can never
    //    shadow a valid Tier 4 slug match (e.g., Company { id: "alice",
    //    name: "A.L.I.C.E." }).
    let exact_case_matches = candidates
        .iter()
        .filter(|candidate| {
            if candidate.name.is_empty() {
                return false;
            }
            candidate.name == name
                || candidate
                    .id
                    .as_deref()
                    .filter(|id| !id.is_empty())
                    .is_some_and(|id| id == name)
                || candidate
                    .aka
                    .iter()
                    .any(|aka| !aka.is_empty() && aka == name)
        })
        .count();
    if exact_case_matches > 0 {
        return exact_case_matches == 1;
    }

    let lower_matches = candidates
        .iter()
        .filter(|candidate| {
            if candidate.name.is_empty() {
                return false;
            }
            let id_matches_norm = candidate
                .id
                .as_deref()
                .filter(|id| !id.is_empty())
                .is_some_and(|id| {
                    solstone_core_entity_matching::normalize_resolution_query(id) == norm
                });
            id_matches_norm
                || solstone_core_entity_matching::normalize_resolution_query(&candidate.name)
                    == norm
                || candidate.aka.iter().any(|aka| {
                    !aka.is_empty()
                        && solstone_core_entity_matching::normalize_resolution_query(aka) == norm
                })
        })
        .count();
    if lower_matches > 0 {
        return lower_matches == 1;
    }

    if name.contains('@') {
        let email_matches = candidates
            .iter()
            .filter(|candidate| {
                !candidate.name.is_empty()
                    && candidate.emails.iter().any(|e| {
                        !e.is_empty()
                            && solstone_core_entity_matching::normalize_resolution_query(e) == norm
                    })
            })
            .count();
        if email_matches > 0 {
            return email_matches == 1;
        }
    }

    if !slug.is_empty() {
        let slug_matches = known
            .iter()
            .zip(candidates.iter())
            .filter(|(known_entity, candidate)| {
                if candidate.name.is_empty() {
                    return false;
                }
                let id_matches = match candidate.id.as_deref().filter(|id| !id.is_empty()) {
                    Some(id) => solstone_core_entity_matching::id_name_slug(id) == slug,
                    None => solstone_core_entity_matching::entity_slug(&candidate.name) == slug,
                };
                if !id_matches {
                    return false;
                }
                let entity = solstone_core_entity::JournalEntity {
                    id: known_entity.entity_id.clone(),
                    value: known_entity.identity.clone(),
                };
                !entity_is_transliteration_collision_for_slug(&entity, name, &slug)
            })
            .count();
        if slug_matches > 0 {
            return slug_matches == 1;
        }
    }

    // 2. Layer A polite match: Person-only, unconflicted base, and principal-guarded.
    if !entity_type.eq_ignore_ascii_case("Person") {
        return false;
    }
    let base = solstone_core_entity_matching::polite_base_normalized(&norm);
    if base.is_empty()
        || polite_guards.conflicting_titles.conflicts_with_base(base)
        || polite_guards.is_blocked_principal_base(base)
    {
        return false;
    }
    let polite_matches = known
        .iter()
        .zip(candidates.iter())
        .filter(|(known_entity, candidate)| {
            let saved_type = known_entity
                .identity
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if !(saved_type.is_empty() || saved_type.eq_ignore_ascii_case("Person")) {
                return false;
            }
            let is_principal = known_entity
                .identity
                .get("is_principal")
                .and_then(Value::as_bool)
                == Some(true);
            if !polite_guards.allows_polite_base(true, is_principal, base)
                || (is_principal && owner.actor(name) != crate::NamedActor::Owner)
            {
                return false;
            }
            std::iter::once(candidate.name.as_str())
                .chain(candidate.aka.iter().map(String::as_str))
                .any(|form| {
                    let form_norm = solstone_core_entity_matching::normalize_resolution_query(form);
                    solstone_core_entity_matching::polite_base_normalized(&form_norm) == base
                })
        })
        .count();
    polite_matches == 1
}

fn alnum_filter_key(value: &str) -> String {
    solstone_core_entity_matching::name_filter_key(value)
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn same_written_identity_name(a: &str, b: &str) -> bool {
    use solstone_core_entity_matching::{NameSpelling, SpellingRelation};
    let fa = alnum_filter_key(a);
    let fb = alnum_filter_key(b);
    (!fa.is_empty() && fa == fb)
        || NameSpelling::new(a).relation(&NameSpelling::new(b)) == SpellingRelation::Same
}

fn entity_answers_to_written_name(
    entity: &solstone_core_entity::JournalEntity,
    candidate_name: &str,
) -> bool {
    let primary = entity
        .value
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty());
    let Some(primary) = primary else {
        return true;
    };
    if same_written_identity_name(primary, candidate_name) {
        return true;
    }
    entity
        .value
        .get("aka")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|alias| same_written_identity_name(alias, candidate_name))
}

/// Whether `entity` holds `slug` via a genuine transliteration collision with
/// `candidate_name` (such as `杉本` vs `山本`, `김윤아` vs `김유나`), rather
/// than being a renamed entity (`entities/jane` -> `"Jane Doe"`), an accented
/// or punctuated spelling (`"José"`/`"Jose"`, ``"`make ci`"``/`"make ci"`), or
/// an alias match.
fn entity_is_transliteration_collision_for_slug(
    entity: &solstone_core_entity::JournalEntity,
    candidate_name: &str,
    slug: &str,
) -> bool {
    if slug.is_empty() || solstone_core_entity_matching::id_name_slug(&entity.id) != slug {
        return false;
    }
    let Some(primary) = entity
        .value
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
    else {
        return false;
    };
    solstone_core_entity_matching::entity_slug(primary) == slug
        && !entity_answers_to_written_name(entity, candidate_name)
}

fn saved_polite_guards<'a, I>(
    entities: &[solstone_core_entity::JournalEntity],
    owner_names: I,
) -> solstone_core_entity_matching::PoliteGuards
where
    I: IntoIterator<Item = &'a str>,
{
    solstone_core_entity::polite_guards_from_entities(entities, owner_names)
}

/// Resolve an endpoint name to an existing unblocked journal entity ID, using
/// exact `name`/`aka`, non-colliding `id == slug` (preserving accents,
/// punctuation, and renames while rejecting transliteration collisions like
/// `杉本` vs `山本`), and unique unconflicted Layer A polite matches for
/// `Person` endpoints. When `entity_type` is present and non-empty, every
/// branch restricts candidates to type-compatible entities (stored type absent,
/// empty, or of the same kind as `entity_type`).
fn resolve_saved_endpoint_id(
    name: &str,
    entity_type: Option<&str>,
    live_entities: &[solstone_core_entity::JournalEntity],
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
) -> Option<String> {
    let norm = solstone_core_entity_matching::normalize_resolution_query(name);
    if norm.is_empty() {
        return None;
    }
    let slug = solstone_core_entity_matching::entity_slug(name);
    let ids = solstone_core_entity_matching::ids_for_name(name, entity_type);
    let expected_type = entity_type.map(str::trim).filter(|t| !t.is_empty());
    let type_matches = |entity: &solstone_core_entity::JournalEntity| -> bool {
        let Some(expected) = expected_type else {
            return true;
        };
        let stored = entity.entity_type();
        solstone_core_entity_matching::same_kind(stored, Some(expected))
            || (stored.is_none_or(|stored| stored.trim().is_empty())
                && !solstone_core_entity_matching::types_apart(stored, Some(expected)))
    };
    let by_id = |held: &[&str]| ids.iter().find(|id| held.contains(&id.as_str())).cloned();
    let mut exact_name: Vec<&str> = live_entities
        .iter()
        .filter(|entity| !entity.is_blocked() && type_matches(entity))
        .filter(|entity| {
            entity
                .value
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|stored| {
                    solstone_core_entity_matching::normalize_resolution_query(stored) == norm
                })
        })
        .map(|entity| entity.id.as_str())
        .collect();
    exact_name.sort();
    exact_name.dedup();
    if exact_name.len() == 1 {
        return Some(exact_name[0].to_owned());
    }
    if exact_name.len() > 1 {
        return by_id(&exact_name);
    }
    let mut exact_aka: Vec<&str> = live_entities
        .iter()
        .filter(|entity| !entity.is_blocked() && type_matches(entity))
        .filter(|entity| {
            entity
                .value
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|alias| {
                    solstone_core_entity_matching::normalize_resolution_query(alias) == norm
                })
        })
        .map(|entity| entity.id.as_str())
        .collect();
    exact_aka.sort();
    exact_aka.dedup();
    if exact_aka.len() == 1 {
        return Some(exact_aka[0].to_owned());
    }
    if exact_aka.len() > 1 {
        return by_id(&exact_aka);
    }
    let with_id: Vec<&str> = live_entities
        .iter()
        .filter(|entity| {
            !entity.is_blocked()
                && type_matches(entity)
                && ids.contains(&entity.id)
                && !entity_is_transliteration_collision_for_slug(entity, name, &slug)
        })
        .map(|entity| entity.id.as_str())
        .collect();
    if let Some(id) = by_id(&with_id) {
        return Some(id);
    }
    let allows_person = expected_type.is_none_or(|t| t.eq_ignore_ascii_case("person"));
    if allows_person {
        let base = solstone_core_entity_matching::polite_base_normalized(&norm);
        if !base.is_empty()
            && !polite_guards.conflicting_titles.conflicts_with_base(base)
            && !polite_guards.is_blocked_principal_base(base)
        {
            let mut polite_matches: Vec<&str> = live_entities
                .iter()
                .filter(|entity| {
                    !entity.is_blocked()
                        && !entity.is_principal()
                        && entity.entity_type().is_none_or(|t| {
                            let trimmed = t.trim();
                            trimmed.is_empty() || trimmed.eq_ignore_ascii_case("person")
                        })
                })
                .filter(|entity| {
                    entity
                        .value
                        .get("name")
                        .and_then(Value::as_str)
                        .into_iter()
                        .chain(
                            entity
                                .value
                                .get("aka")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .filter_map(Value::as_str),
                        )
                        .any(|form| {
                            let form_norm =
                                solstone_core_entity_matching::normalize_resolution_query(form);
                            solstone_core_entity_matching::polite_base_normalized(&form_norm)
                                == base
                        })
                })
                .map(|entity| entity.id.as_str())
                .collect();
            polite_matches.sort();
            polite_matches.dedup();
            if polite_matches.len() == 1 {
                return Some(polite_matches[0].to_owned());
            }
        }
    }
    None
}

fn normalized_hint_types(types: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut normalized = BTreeMap::new();
    for (name, entity_type) in types {
        let key = solstone_core_entity_matching::normalize_resolution_query(name);
        if !key.is_empty() {
            normalized.entry(key).or_insert_with(|| entity_type.clone());
        }
    }
    normalized
}

fn lookup_hint_type<'a>(
    types: &'a BTreeMap<String, String>,
    norm_types: &'a BTreeMap<String, String>,
    name: &str,
) -> Option<&'a str> {
    types.get(name).map(String::as_str).or_else(|| {
        let key = solstone_core_entity_matching::normalize_resolution_query(name);
        norm_types.get(&key).map(String::as_str)
    })
}

/// Resolve a merge-proposal endpoint name to its actual journal entity ID so
/// same-slug distinct people (`杉本` at `shan_ben`, `山本` at `shan_ben_2`)
/// never collapse onto raw `entity_slug`, and polite references (`田中さん`)
/// resolve to their saved `Person` ID (`tian_zhong`). Returns `None` when the
/// raw slug is already occupied by a different (or blocked) entity.
fn resolve_merge_entity_id(
    name: &str,
    entity_type: Option<&str>,
    promoted_ids: &BTreeMap<String, String>,
    live_entities: &[solstone_core_entity::JournalEntity],
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
) -> Option<String> {
    let norm = solstone_core_entity_matching::normalize_resolution_query(name);
    if norm.is_empty() {
        return None;
    }
    if let Some(id) = promoted_ids.get(&norm) {
        return Some(id.clone());
    }
    if let Some(id) = resolve_saved_endpoint_id(name, entity_type, live_entities, polite_guards) {
        return Some(id);
    }
    let slug = solstone_core_entity_matching::entity_id_for(name, entity_type);
    if slug.is_empty() {
        return None;
    }
    // Any existing entity (including a blocked one) holding `slug` still
    // occupies `entities/<slug>` in the identity map and cannot be targeted by
    // a different same-slug person.
    let occupied_by_other = promoted_ids.values().any(|id| id == &slug)
        || live_entities.iter().any(|entity| entity.id == slug);
    if occupied_by_other { None } else { Some(slug) }
}

fn is_person_type_conflict(candidate_type: &str, stored_type: Option<&str>) -> bool {
    let candidate = candidate_type.trim();
    let Some(stored) = stored_type.map(str::trim).filter(|t| !t.is_empty()) else {
        return false;
    };
    if candidate.is_empty() {
        return false;
    }
    candidate.eq_ignore_ascii_case("Person") != stored.eq_ignore_ascii_case("Person")
}

/// Whether `stored` is the thing `candidate_type` names, saved as another type.
/// An agent, a pet or a character is often read as a project or a tool on some
/// days and as a person on others, so one name is one entity across those
/// types. A company is left out: people do share a name with one.
fn is_same_name_read_as_another_type(
    candidate_type: &str,
    canonical_key: &str,
    stored: &solstone_core_entity::JournalEntity,
) -> bool {
    let read_both_ways = |kind: &str| matches!(kind.trim(), "Person" | "Project" | "Tool");
    read_both_ways(candidate_type)
        && stored.entity_type().is_some_and(read_both_ways)
        && holds_name(stored, canonical_key)
}

fn holds_name(entity: &solstone_core_entity::JournalEntity, canonical_key: &str) -> bool {
    entity
        .value
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|name| {
            solstone_core_entity_matching::normalize_resolution_query(name) == canonical_key
        })
}

/// Entity IDs that must be reserved away from `canonical_name` when promoting:
/// 1. Any ID already claimed earlier in this batch (`batch_reserved_ids`).
/// 2. Any existing entity ID whose stored `type` conflicts with `candidate_type`
///    on the `Person` vs non-`Person` boundary (so promoting `Person("田中")` in
///    `work` never attaches or targets cross-facet `Company("田中")` in `home`),
///    except one of the same name that [`is_same_name_read_as_another_type`]
///    accepts, when no entity of the candidate's own kind holds the name.
/// 3. Any existing entity ID whose exact normalized `name` matches a *different*
///    candidate in this batch (`batch_canonical_keys`), for order-independent
///    same-slug promotion. A person isn't when this candidate is one of their
///    other names: [`LinkedPeople`] keeps them from being linked twice.
/// 4. Any existing entity ID (active or blocked, in any facet) that holds this
///    candidate's raw `entity_slug` via a genuine transliteration collision
///    (such as `home` `杉本` at `entities/shan_ben` when `work` promotes `山本`),
///    while leaving accented/punctuated spellings (`José`/`Jose`, `` `make ci` ``)
///    and renamed entities (`entities/jane` -> `"Jane Doe"`) bound to their
///    existing ID so blocked-entity refusals and reactivation remain intact.
fn reserved_ids_for_promotion(
    canonical_name: &str,
    canonical_key: &str,
    candidate_type: &str,
    batch_reserved_ids: &BTreeSet<String>,
    batch_canonical_keys: &BTreeSet<String>,
    existing_entities: &[solstone_core_entity::JournalEntity],
) -> BTreeSet<String> {
    let mut effective_reserved = batch_reserved_ids.clone();
    let slug = solstone_core_entity_matching::entity_slug(canonical_name);
    let own_kind_holds_name = existing_entities.iter().any(|entity| {
        !is_person_type_conflict(candidate_type, entity.entity_type())
            && holds_name(entity, canonical_key)
    });
    for entity in existing_entities {
        if is_person_type_conflict(candidate_type, entity.entity_type())
            && (own_kind_holds_name
                || !is_same_name_read_as_another_type(candidate_type, canonical_key, entity))
        {
            effective_reserved.insert(entity.id.clone());
            continue;
        }
        if let Some(stored) = entity.value.get("name").and_then(Value::as_str) {
            let owner_key = solstone_core_entity_matching::normalize_resolution_query(stored);
            let has_the_name = || {
                if solstone_core_entity::entity_type_is_person(Some(candidate_type)) {
                    entity_answers_to_written_name(entity, canonical_name)
                } else {
                    same_written_identity_name(stored, canonical_name)
                }
            };
            if batch_canonical_keys.contains(&owner_key)
                && owner_key != canonical_key
                && !has_the_name()
            {
                effective_reserved.insert(entity.id.clone());
                continue;
            }
        }
        if entity_is_transliteration_collision_for_slug(entity, canonical_name, &slug) {
            effective_reserved.insert(entity.id.clone());
        }
    }
    effective_reserved
}

/// The people linked so far by one review. Each is set aside so that nobody else
/// takes their id, which would save them again under another spelling.
#[derive(Default)]
struct LinkedPeople {
    names: solstone_core_entity_matching::PersonNames,
    ids: Vec<String>,
}

impl LinkedPeople {
    fn add(&mut self, name: &str, id: &str, saved: &[solstone_core_entity::JournalEntity]) {
        let saved = saved.iter().find(|entity| entity.id == id);
        let names = saved
            .into_iter()
            .flat_map(|entity| solstone_core_entity::identity_names(&entity.value));
        for name in std::iter::once(name).chain(names) {
            self.names.add(name, self.ids.len(), true);
        }
        self.ids.push(id.to_owned());
    }

    /// The ids of those who have a person's `name`, in any spelling or as
    /// another name: the one whose very name it is first, and nobody while that
    /// is a saved person who isn't linked yet.
    fn who_has(
        &self,
        name: &str,
        entity_type: &str,
        saved: &[solstone_core_entity::JournalEntity],
    ) -> Vec<String> {
        use solstone_core_entity_matching::EntityNameMatchOutcome;
        if entity_type != "Person" {
            return Vec::new();
        }
        let key = solstone_core_entity_matching::normalize_resolution_query(name);
        let (linked, others): (Vec<_>, Vec<_>) = saved
            .iter()
            .filter(|entity| {
                solstone_core_entity::entity_type_is_person(entity.entity_type())
                    && holds_name(entity, &key)
            })
            .map(|entity| entity.id.clone())
            .partition(|id| self.ids.contains(id));
        if !linked.is_empty() || !others.is_empty() {
            return linked;
        }
        let indices = match self.names.same(name) {
            Some(EntityNameMatchOutcome::Matched {
                candidate_index, ..
            }) => vec![candidate_index],
            Some(EntityNameMatchOutcome::Ambiguous {
                candidate_indices, ..
            }) => candidate_indices,
            Some(EntityNameMatchOutcome::NoMatch) | None => Vec::new(),
        };
        let ids = indices.into_iter().map(|index| self.ids[index].clone());
        ids.collect()
    }
}

/// The journal's people, to tell a name that can only be someone the owner hid
/// in any facet. Saving it would bring them back as a second person.
struct HiddenPeople {
    matcher: solstone_core_entity_matching::ConfidentMatcher,
    hidden: Vec<bool>,
}

impl HiddenPeople {
    fn among(
        entities: &[solstone_core_entity::JournalEntity],
        polite_guards: &solstone_core_entity_matching::PoliteGuards,
    ) -> Self {
        let people: Vec<_> = entities
            .iter()
            .filter(|entity| solstone_core_entity::entity_type_is_person(entity.entity_type()))
            .collect();
        let candidates: Vec<_> = people
            .iter()
            .map(|entity| {
                let entity = entity.resolution_entity();
                solstone_core_entity_matching::EntityNameCandidate {
                    id: entity.id,
                    name: entity.name,
                    aka: entity.aka,
                    emails: entity.emails,
                }
            })
            .collect();
        let meta: Vec<_> = people
            .iter()
            .map(|entity| {
                solstone_core_entity_matching::PoliteCandidateMeta::person(entity.is_principal())
            })
            .collect();
        Self {
            matcher: solstone_core_entity_matching::ConfidentMatcher::with_explicit_polite_guards(
                &candidates,
                &meta,
                polite_guards.clone(),
            ),
            hidden: people.iter().map(|entity| entity.is_blocked()).collect(),
        }
    }

    /// Whether everyone a person's `name` is, or may be, is hidden.
    fn cover(&self, name: &str) -> bool {
        use solstone_core_entity_matching::{EntityNameMatchOutcome, NameOf};
        match self.matcher.outcome_for(name, NameOf::PERSON) {
            Some(EntityNameMatchOutcome::Matched {
                candidate_index, ..
            }) => self.hidden[candidate_index],
            Some(EntityNameMatchOutcome::Ambiguous {
                candidate_indices, ..
            }) => candidate_indices.iter().all(|index| self.hidden[*index]),
            Some(EntityNameMatchOutcome::NoMatch) | None => false,
        }
    }
}

struct WindowRow {
    day: String,
    name: String,
    entity_type: String,
    description: String,
    slug: String,
    normalized: String,
    is_owner: bool,
}

fn build_review_inputs(journal: &Path, facet: &str, day: &str) -> Result<ReviewInputs, String> {
    // Load saved entities once so `JournalOwner`, `names_known_other`, Layer A
    // polite bucketing, and Layer B/polite merge hints all share whole-journal
    // `PoliteGuards` (including cross-facet conflicting role titles and
    // configured unpromoted owner names).
    let all_entities = solstone_core_entity::load_all_journal_entities(journal)
        .map_err(|error| error.to_string())?;
    let owner = crate::JournalOwner::from_entities(journal, &all_entities);
    let mut polite_guards =
        saved_polite_guards(&all_entities, owner.forms.iter().map(String::as_str));
    let mut buckets: BTreeMap<String, CandidateBucket> = BTreeMap::new();
    // Detached and blocked entities are matched too, as suggest and the
    // observer match them: a name the owner removed is known, not new, and
    // promoting it would undo the owner's detach.
    let known = solstone_core_facets::list_scoped_facet_entities(journal, facet, true, true)
        .map_err(|error| error.to_string())?;
    let candidates = known
        .iter()
        .map(
            |entity| solstone_core_entity_matching::EntityNameCandidate {
                id: Some(entity.entity_id.clone()),
                name: entity
                    .identity
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                aka: entity
                    .identity
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                emails: entity
                    .identity
                    .get("emails")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            },
        )
        .collect::<Vec<_>>();
    let candidate_polite_meta = known
        .iter()
        .map(|entity| {
            solstone_core_entity_matching::PoliteCandidateMeta::typed(
                entity.identity.get("type").and_then(Value::as_str),
                entity.identity.get("is_principal").and_then(Value::as_bool) == Some(true),
            )
        })
        .collect::<Vec<_>>();
    let known_confident_matcher =
        solstone_core_entity_matching::ConfidentMatcher::with_explicit_polite_guards(
            &candidates,
            &candidate_polite_meta,
            polite_guards.clone(),
        );
    // A name the owner hid here, or that a hidden entity linked here
    // matches, is never promoted behind the owner's back.
    let hides = solstone_core_entity::hidden_names::facet_hidden_keys(journal, facet)
        .map_err(|error| error.to_string())?;
    let hidden_people = HiddenPeople::among(&all_entities, &polite_guards);
    let mut known_people = solstone_core_entity_matching::PersonNames::default();
    for (index, entity) in known.iter().enumerate().filter(|(_, entity)| {
        let entity_type = entity.identity.get("type").and_then(Value::as_str);
        solstone_core_entity::entity_type_is_person(entity_type) && !entity.blocked
    }) {
        for name in solstone_core_entity::identity_names(&entity.identity) {
            known_people.add(name, index, true);
        }
    }
    let live = solstone_core_entity::LiveTypes::of(&all_entities);
    let mut window_rows = Vec::new();
    for review_day in review_days(day) {
        for entity in solstone_core_facets::read_detected_entities(journal, facet, &review_day)
            .map_err(|error| error.to_string())?
        {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            let entity_type = entity
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            let description = entity
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            let slug = solstone_core_entity_matching::entity_slug(name);
            if name.is_empty() || entity_type.is_empty() || slug.is_empty() {
                continue;
            }
            let normalized = solstone_core_entity_matching::normalize_resolution_query(name);
            // "Speaker 2" or "Unknown" stands for someone the moment never named.
            if solstone_core_entity::is_placeholder_query(&normalized) {
                continue;
            }
            if hides.is_hidden_typed(name, Some(entity_type)) {
                continue;
            }
            // Repetition is no evidence that a different spelling belongs
            // to the saved person, or that there should be a second person.
            if entity_type == "Person" && !live.possible_people(name).is_empty() {
                continue;
            }
            // Every name the owner answers to is one person: the owner. Saving
            // them separately would list the owner once per name.
            // A misheard form of the owner's name joins them too, unless it is
            // another known person's name as written.
            let is_owner = entity_type == "Person"
                && (owner.actor(name) == crate::NamedActor::Owner
                    || (owner.sounds_like(name)
                        && !names_known_other(
                            name,
                            &candidates,
                            &known_confident_matcher,
                            &owner,
                        )));
            if entity_type == "Person" && !is_owner && hidden_people.cover(name) {
                continue;
            }
            window_rows.push(WindowRow {
                day: review_day.clone(),
                name: name.to_owned(),
                entity_type: entity_type.to_owned(),
                description: description.to_owned(),
                slug,
                normalized,
                is_owner,
            });
        }
    }
    for row in &window_rows {
        if !row.is_owner && row.entity_type == "Person" {
            polite_guards.conflicting_titles.record_form(&row.name);
        }
    }

    // Pre-scan non-owner rows and saved non-Person entities for Layer A polite
    // bucketing: a written base gets a shared Person polite bucket when at
    // least one polite-stripped Person row maps to it, no non-Person row or
    // saved non-Person entity collides with that base, and no conflicting role
    // titles exist for that base across the whole journal. A place collides
    // with no one: 千葉 the city says nothing about whether 千葉さん is 千葉.
    let mut polite_stripped_person_bases = BTreeSet::new();
    let mut non_person_bases = BTreeSet::new();
    for entity in &all_entities {
        if entity.entity_type().is_some_and(|t| {
            let t = t.trim();
            !t.is_empty()
                && !t.eq_ignore_ascii_case("Person")
                && !solstone_core_entity::entity_type_is_place(Some(t))
        }) {
            for form in entity
                .value
                .get("name")
                .and_then(Value::as_str)
                .into_iter()
                .chain(
                    entity
                        .value
                        .get("aka")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                )
            {
                let norm = solstone_core_entity_matching::normalize_resolution_query(form);
                if !norm.is_empty() {
                    non_person_bases.insert(norm.clone());
                    non_person_bases.insert(
                        solstone_core_entity_matching::polite_base_normalized(&norm).to_owned(),
                    );
                }
            }
        }
    }
    for row in &window_rows {
        if row.is_owner {
            continue;
        }
        if row.entity_type == "Person" {
            if let Some(base) =
                solstone_core_entity_matching::strip_polite_honorific_normalized(&row.normalized)
            {
                polite_stripped_person_bases.insert(base.to_owned());
            }
        } else if !solstone_core_entity::entity_type_is_place(Some(&row.entity_type)) {
            non_person_bases.insert(row.normalized.clone());
            non_person_bases.insert(
                solstone_core_entity_matching::polite_base_normalized(&row.normalized).to_owned(),
            );
        }
    }
    let eligible_polite_bases: BTreeSet<String> = polite_stripped_person_bases
        .into_iter()
        .filter(|base| {
            !non_person_bases.contains(base)
                && !polite_guards.conflicting_titles.conflicts_with_base(base)
                && !polite_guards.is_blocked_principal_base(base)
        })
        .collect();

    // A place's days never count toward a person of its name, so they have a
    // bucket of their own, under the id the place would be saved with. Anything
    // else that isn't a person's joins them there.
    let place_buckets: BTreeSet<String> = window_rows
        .iter()
        .filter(|row| solstone_core_entity::entity_type_is_place(Some(&row.entity_type)))
        .map(|row| solstone_core_entity_matching::entity_id_for(&row.name, Some(&row.entity_type)))
        .collect();
    let mut names = BTreeSet::new();
    let mut name_buckets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in &window_rows {
        let bucket_key = if row.is_owner {
            OWNER_BUCKET.to_owned()
        } else if row.entity_type == "Person" {
            let base = solstone_core_entity_matching::polite_base_normalized(&row.normalized);
            if eligible_polite_bases.contains(base) {
                format!("person_polite:{base}")
            } else {
                row.slug.clone()
            }
        } else {
            let place = solstone_core_entity_matching::entity_id_for(
                &row.name,
                Some(solstone_core_entity_matching::PLACE_TYPE),
            );
            if place_buckets.contains(&place) {
                place
            } else {
                row.slug.clone()
            }
        };
        let bucket = buckets.entry(bucket_key.clone()).or_default();
        bucket.0.insert(row.day.clone());
        bucket
            .1
            .entry(row.entity_type.clone())
            .or_default()
            .insert(row.day.clone());
        bucket.2.push(serde_json::json!({
            "day": row.day,
            "name": row.name,
            "description": row.description,
        }));
        if !row.is_owner {
            names.insert(row.name.clone());
            name_buckets
                .entry(row.name.clone())
                .or_default()
                .insert(bucket_key);
        }
    }
    let place_first = place_goes_first(day);
    // The days each place came up on. Read once, when the log has kept one.
    let mut came_up: Option<BTreeMap<String, BTreeSet<String>>> = None;
    // The bucket each candidate comes from, by its name in resolution form.
    let mut offered: BTreeMap<String, String> = BTreeMap::new();
    let mut eligible = Vec::new();
    for (bucket_key, (days, type_days, contexts)) in &buckets {
        let mut contexts = contexts.clone();
        let Some((entity_type, type_day_count)) = dominant_type(type_days) else {
            continue;
        };
        if !solstone_core_entity::is_saved_type(entity_type)
            || type_day_count < threshold(entity_type)
        {
            continue;
        }
        let is_place_bucket = place_buckets.contains(bucket_key);
        let mut seen_days = days.len();
        if solstone_core_entity::entity_type_is_place(Some(entity_type)) {
            let came_up = match &mut came_up {
                Some(came_up) => came_up,
                unread => unread.insert(place_days(journal, day)),
            };
            if let Some(more) = came_up.get(bucket_key) {
                seen_days = days.union(more).count();
            }
            if seen_days < solstone_core_facets::PLACE_MIN_DAYS {
                continue;
            }
        }
        contexts.sort_by_key(|context| {
            (
                context["day"].as_str().unwrap_or_default().to_owned(),
                format_name_key(context["name"].as_str().unwrap_or_default()),
                context["description"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            )
        });
        let preferred_name = contexts
            .iter()
            .map(|context| {
                (
                    context["name"].as_str().unwrap_or_default(),
                    context["day"].as_str().unwrap_or_default(),
                )
            })
            .min_by_key(|(name, day)| {
                (
                    solstone_core_entity_matching::honorific_specificity(name),
                    std::cmp::Reverse(*day),
                    format_name_key(name),
                )
            })
            .map(|(name, _)| name)
            .unwrap_or_default();
        // The owner is saved under one name whichever of theirs the days used:
        // the principal's own, so promotion reaches the principal. Before there
        // is one, prefer a bare name over a polite-suffixed variant, then the
        // fullest name; if only a polite variant of a configured owner form was
        // seen, resolve to that bare owner form so principal creation succeeds.
        let name = if bucket_key == OWNER_BUCKET {
            let fullest = contexts
                .iter()
                .map(|context| context["name"].as_str().unwrap_or_default())
                .filter(|name| !crate::is_owner_self_pronoun(name))
                .map(|name| owner.canonical_polite_form(name).unwrap_or(name))
                .max_by_key(|name| {
                    (
                        std::cmp::Reverse(solstone_core_entity_matching::honorific_specificity(
                            name,
                        )),
                        name.split_whitespace().count(),
                        name.chars().count(),
                        std::cmp::Reverse(format_name_key(name)),
                    )
                });
            match (owner.name.as_deref(), fullest) {
                (Some(principal), _) => principal,
                (None, Some(fullest)) => fullest,
                (None, None) => continue,
            }
        } else {
            preferred_name
        };
        let name = name.to_owned();
        let slug = solstone_core_entity_matching::entity_slug(&name);
        // A promotion finds a person by any spelling of their name, and would
        // put back one the owner removed.
        if !is_place_bucket && entity_type == "Person" && known_people.same(&name).is_some() {
            continue;
        }
        if known_covers_candidate(
            &name,
            entity_type,
            Some(if is_place_bucket {
                solstone_core_entity_matching::PLACE_TYPE
            } else {
                entity_type
            }),
            &known,
            &candidates,
            &owner,
            &polite_guards,
        ) {
            continue;
        }
        let key = solstone_core_entity_matching::normalize_resolution_query(&name);
        if let Some(other) = offered.get(&key)
            && place_buckets.contains(other) != is_place_bucket
        {
            // The person of this name and the place of it are both ready.
            if place_buckets.contains(other) == place_first {
                continue;
            }
            eligible.retain(|item: &Value| {
                item["name"].as_str().is_none_or(|name| {
                    solstone_core_entity_matching::normalize_resolution_query(name) != key
                })
            });
        }
        offered.insert(key, bucket_key.clone());
        eligible.push(serde_json::json!({"name":name,"slug":slug,"type":entity_type,"day_count":days.len(),"seen_days":seen_days,"contexts":contexts}));
    }
    eligible.sort_by_key(|item| {
        (
            format_name_key(item["name"].as_str().unwrap_or_default()),
            item["type"].as_str().unwrap_or_default().to_owned(),
        )
    });

    // Each pair name's days and type, read from its own bucket. A name with two
    // is the candidate offered today, else the one whose turn it is.
    let bucket_of = |name: &str| -> Option<&String> {
        let own = name_buckets.get(name)?;
        let offered = offered.get(&solstone_core_entity_matching::normalize_resolution_query(
            name,
        ));
        offered
            .and_then(|key| own.get(key))
            .or_else(|| {
                own.iter()
                    .find(|key| place_buckets.contains(*key) == place_first)
            })
            .or_else(|| own.first())
    };
    let mut name_days = BTreeMap::new();
    let mut types = BTreeMap::new();
    for name in &names {
        if let Some((days, type_days, _)) = bucket_of(name).and_then(|key| buckets.get(key)) {
            name_days.insert(name.clone(), days.len());
            if let Some((entity_type, _)) = dominant_type(type_days) {
                types.insert(name.clone(), entity_type.to_owned());
            }
        }
    }
    let names = names.into_iter().collect::<Vec<_>>();
    let mut hints = Vec::new();
    for (index, left) in names.iter().enumerate() {
        for right in names.iter().skip(index + 1) {
            if solstone_core_entity_matching::entity_slug(left)
                == solstone_core_entity_matching::entity_slug(right)
            {
                continue;
            }
            if bucket_of(left).is_some() && bucket_of(left) == bucket_of(right) {
                continue;
            }
            if solstone_core_entity_matching::honorific_titles_conflict(left, right) {
                continue;
            }
            let left_type = types.get(left).map(String::as_str);
            let right_type = types.get(right).map(String::as_str);
            // A person and a place are never one, however close the names are.
            if solstone_core_entity_matching::types_apart(left_type, right_type) {
                continue;
            }
            let both_person = left_type == Some("Person") && right_type == Some("Person");
            let is_polite_pair = solstone_core_entity_matching::polite_names_match(left, right);
            let polite_pair_allowed = is_polite_pair && both_person && {
                let left_norm = solstone_core_entity_matching::normalize_resolution_query(left);
                let base = solstone_core_entity_matching::polite_base_normalized(&left_norm);
                !polite_guards.conflicting_titles.conflicts_with_base(base)
                    && !polite_guards.is_blocked_principal_base(base)
            };
            let is_variant = if is_polite_pair {
                polite_pair_allowed
            } else {
                solstone_core_entity_matching::is_name_variant_match(left, right)
            };
            let is_near = !(is_polite_pair && !polite_pair_allowed)
                && !solstone_core_entity_matching::has_role_title_mismatch(left, right)
                && crate::possible_names::retrieval::near_spelling(left, right);
            let is_person_title_hint = both_person
                && !is_polite_pair
                && solstone_core_entity_matching::person_title_variant_compatible(left, right)
                && {
                    let left_norm = solstone_core_entity_matching::normalize_resolution_query(left);
                    let (base, _) =
                        solstone_core_entity_matching::person_name_base_and_title_normalized(
                            &left_norm,
                        );
                    let polite_side = solstone_core_entity_matching::has_polite_honorific(left)
                        || solstone_core_entity_matching::has_polite_honorific(right);
                    !polite_guards.conflicting_titles.conflicts_with_base(base)
                        && !(polite_side && polite_guards.is_blocked_principal_base(base))
                };
            if is_variant || is_near || is_person_title_hint {
                let pair = if format_name_key(left) <= format_name_key(right) {
                    (left.clone(), right.clone())
                } else {
                    (right.clone(), left.clone())
                };
                if !hints.contains(&pair) {
                    hints.push(pair);
                }
            }
        }
    }
    hints.sort_by_key(|pair| (format_name_key(&pair.0), format_name_key(&pair.1)));
    let prior = solstone_core_entity::load_merge_candidates(journal, Some(facet), None)
        .map_err(|error| error.to_string())?;
    let refusals = owner_refusals(journal).unwrap_or_else(|| {
        hints.clear();
        solstone_core_entity::PairRefusals::default()
    });
    select_review_inputs(
        eligible,
        hints,
        prior,
        types,
        name_days,
        &all_entities,
        &polite_guards,
        &refusals,
    )
}

/// The owner's answers about pairs. `None` while they can't be read: the review
/// then asks about no pair, and the rest of it goes ahead.
fn owner_refusals(journal: &Path) -> Option<solstone_core_entity::PairRefusals<'static>> {
    solstone_core_entity::PairRefusals::load(journal)
        .inspect_err(|error| log::warn!("entity review: asking about no pairs: {error}"))
        .ok()
}

fn may_ask(
    refusals: Option<&solstone_core_entity::PairRefusals<'_>>,
    one: &str,
    other: &str,
) -> Result<bool, String> {
    refusals.map_or(Ok(false), |refusals| refusals.may_suggest(one, other))
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum HintEndpoint {
    Saved(String),
    Candidate(String),
}

/// Choose what one review reads from what the window holds: the candidates'
/// latest notes, and the pairs a merge could settle, within the bounds.
#[allow(clippy::too_many_arguments)]
fn select_review_inputs(
    mut eligible: Vec<Value>,
    mut hints: Vec<(String, String)>,
    mut prior: Vec<Value>,
    types: BTreeMap<String, String>,
    name_days: BTreeMap<String, usize>,
    saved_entities: &[solstone_core_entity::JournalEntity],
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
    refusals: &solstone_core_entity::PairRefusals<'_>,
) -> Result<ReviewInputs, String> {
    // The latest notes carry a candidate; older ones repeat it.
    for item in &mut eligible {
        if let Some(contexts) = item["contexts"].as_array_mut() {
            let latest = contexts.split_off(contexts.len().saturating_sub(MAX_CONTEXTS));
            *contexts = latest
                .into_iter()
                .map(|mut context| {
                    let short = shorten(context["description"].as_str().unwrap_or_default());
                    context["description"] = Value::String(short);
                    context
                })
                .collect();
        }
    }
    // A proposal is accepted as a merge of two saved entities, so a pair is
    // asked only when both endpoints resolve to a live saved entity or are
    // today's canonical candidates. Deduplicate by resolved endpoint pair,
    // preferring bare names over polite spellings when both resolve to the
    // same saved entity, and skip any pair already settled by name or by
    // resolved proposal slugs.
    let candidate_names: BTreeSet<String> = eligible
        .iter()
        .filter_map(|item| item["name"].as_str())
        .map(solstone_core_entity_matching::normalize_resolution_query)
        .filter(|norm| !norm.is_empty())
        .collect();
    let resolve_endpoint = |name: &str| -> Option<HintEndpoint> {
        if let Some(id) = resolve_saved_endpoint_id(
            name,
            types.get(name).map(String::as_str),
            saved_entities,
            polite_guards,
        ) {
            return Some(HintEndpoint::Saved(id));
        }
        let norm = solstone_core_entity_matching::normalize_resolution_query(name);
        candidate_names
            .contains(&norm)
            .then_some(HintEndpoint::Candidate(norm))
    };
    let proposal_slug_for = |name: &str, endpoint: &HintEndpoint| -> Option<String> {
        match endpoint {
            HintEndpoint::Saved(id) => Some(id.clone()),
            HintEndpoint::Candidate(_) => {
                let slug = solstone_core_entity_matching::entity_id_for(
                    name,
                    types.get(name).map(String::as_str),
                );
                (!slug.is_empty() && !saved_entities.iter().any(|e| e.id == slug)).then_some(slug)
            }
        }
    };
    let mut settled_names = BTreeSet::new();
    let mut settled_slugs = BTreeSet::new();
    for row in prior.iter().filter(|row| {
        matches!(
            row["status"].as_str(),
            Some("accepted" | "dismissed" | "resolved")
        )
    }) {
        if let Some(key) = row_name_pair_key(row) {
            settled_names.insert(key);
        }
        settled_slugs.insert(row_pair_key(row));
    }
    hints.sort_by_key(|(left, right)| {
        (
            solstone_core_entity_matching::honorific_specificity(left)
                + solstone_core_entity_matching::honorific_specificity(right),
            format_name_key(left),
            format_name_key(right),
        )
    });
    let mut asked = BTreeSet::new();
    let mut hint_slugs = BTreeMap::new();
    let mut kept_hints = Vec::with_capacity(hints.len());
    for (left, right) in hints {
        let (Some(left_ep), Some(right_ep)) = (resolve_endpoint(&left), resolve_endpoint(&right))
        else {
            continue;
        };
        if left_ep == right_ep {
            continue;
        }
        let allows_narrowing = types.get(&left).map(String::as_str) == Some("Person")
            && types.get(&right).map(String::as_str) == Some("Person")
            && solstone_core_entity_matching::person_title_variant_compatible(&left, &right);
        if narrows(&left, &right) && !allows_narrowing {
            continue;
        }
        if settled_names.contains(&name_pair_key(&left, &right)) {
            continue;
        }
        let left_slug = proposal_slug_for(&left, &left_ep);
        let right_slug = proposal_slug_for(&right, &right_ep);
        if let (Some(ls), Some(rs)) = (&left_slug, &right_slug)
            && settled_slugs.contains(&BTreeSet::from([ls.clone(), rs.clone()]))
        {
            continue;
        }
        if let (HintEndpoint::Saved(ls), HintEndpoint::Saved(rs)) = (&left_ep, &right_ep)
            && !refusals.may_suggest(ls, rs)?
        {
            continue;
        }
        if !asked.insert(BTreeSet::from([left_ep, right_ep])) {
            continue;
        }
        if let Some(ls) = left_slug {
            hint_slugs.insert(
                solstone_core_entity_matching::normalize_resolution_query(&left),
                ls,
            );
        }
        if let Some(rs) = right_slug {
            hint_slugs.insert(
                solstone_core_entity_matching::normalize_resolution_query(&right),
                rs,
            );
        }
        kept_hints.push((left, right));
    }
    hints = kept_hints;
    prior.sort_by_key(|row| {
        (
            default_case_fold_str(row["source"].as_str().unwrap_or_default()),
            default_case_fold_str(row["target"].as_str().unwrap_or_default()),
            row["status"].as_str().unwrap_or("open").to_owned(),
        )
    });
    let mut inputs = ReviewInputs {
        eligible,
        hints,
        prior,
        types,
        name_days,
        hint_slugs,
    };
    bound(&mut inputs);
    Ok(inputs)
}

fn format_review_packet(inputs: &ReviewInputs) -> String {
    let mut lines = vec!["These are recurring people and things noticed across recent days in one area of the owner's life.".to_owned(), String::new(), "## Recurring candidates".to_owned(), String::new()];
    if inputs.eligible.is_empty() {
        lines.extend(["None.".to_owned(), String::new()]);
    }
    for item in &inputs.eligible {
        lines.extend([
            format!("### {}", item["name"].as_str().unwrap_or_default()),
            format!("Type: {}", item["type"].as_str().unwrap_or_default()),
            format!(
                "Distinct days seen: {}",
                item.get("seen_days").unwrap_or(&item["day_count"])
            ),
            "What happened:".to_owned(),
        ]);
        for context in item["contexts"].as_array().into_iter().flatten() {
            lines.push(format!(
                "- {}: {} — {}",
                context["day"].as_str().unwrap_or_default(),
                context["name"].as_str().unwrap_or_default(),
                context["description"]
                    .as_str()
                    .filter(|value| !value.is_empty())
                    .unwrap_or("No description saved.")
            ));
        }
        lines.push(String::new());
    }
    lines.extend(["## Possible name variants".to_owned(), String::new()]);
    if inputs.hints.is_empty() {
        lines.push("None.".to_owned())
    }
    // Numbered, so a merge names its pair by number instead of copying names.
    let typed = |name: &str| match inputs.types.get(name) {
        Some(entity_type) => format!("\"{name}\" ({entity_type})"),
        None => format!("\"{name}\""),
    };
    for (index, (left, right)) in inputs.hints.iter().enumerate() {
        lines.push(format!(
            "{}. {} and {}",
            index + 1,
            typed(left),
            typed(right)
        ));
    }
    lines.join("\n").trim().to_owned() + "\n"
}

/// Every name and alias a live entity the owner hasn't hidden answers to, with
/// the id that holds it. Duplicate discovery compares the whole journal, so an
/// alias the review gives one entity that another already answers to, in any
/// facet, would become evidence that the two are one; the review leaves such
/// an alias out.
fn journal_name_claims(journal: &Path) -> Result<NameClaims, String> {
    let mut claims = NameClaims::default();
    for entity in
        solstone_core_entity::load_all_journal_entities(journal).map_err(|e| e.to_string())?
    {
        if entity.is_blocked() {
            continue;
        }
        let names = entity
            .value
            .get("name")
            .and_then(Value::as_str)
            .into_iter()
            .chain(
                entity
                    .value
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str),
            );
        for name in names {
            let query = solstone_core_entity_matching::normalize_resolution_query(name.trim());
            if !query.is_empty() {
                claims.claim(&query, &entity.id, entity.entity_type());
            }
        }
    }
    Ok(claims)
}

/// The names taken, as an entity of each kind sees them: a person's name isn't
/// taken for a place, nor a place's for a person.
#[derive(Default)]
struct NameClaims {
    people: solstone_core_entity_matching::PersonNames,
    for_people: BTreeMap<String, String>,
    for_places: BTreeMap<String, String>,
    for_others: BTreeMap<String, String>,
}

impl NameClaims {
    fn claim(&mut self, query: &str, entity_id: &str, entity_type: Option<&str>) {
        let person = solstone_core_entity::entity_type_is_person(entity_type);
        if person {
            self.people.add(query, 0, true);
        }
        let place = solstone_core_entity::entity_type_is_place(entity_type);
        for (names, taken) in [
            (&mut self.for_people, !place),
            (&mut self.for_places, !person),
            (&mut self.for_others, true),
        ] {
            if taken {
                names
                    .entry(query.to_owned())
                    .or_insert_with(|| entity_id.to_owned());
            }
        }
    }

    fn seen_by(&self, entity_type: &str) -> &BTreeMap<String, String> {
        if solstone_core_entity::entity_type_is_person(Some(entity_type)) {
            &self.for_people
        } else if solstone_core_entity::entity_type_is_place(Some(entity_type)) {
            &self.for_places
        } else {
            &self.for_others
        }
    }
}

/// The suggestion keys each pair of entities already holds, in any facet and
/// either direction. One pair is one question for the whole journal, as in
/// duplicate discovery, so the review files no second row for a pair that
/// already has one under another facet or the other way round.
fn filed_pairs(journal: &Path) -> Result<BTreeMap<BTreeSet<String>, BTreeSet<String>>, String> {
    let mut keys: BTreeMap<BTreeSet<String>, BTreeSet<String>> = BTreeMap::new();
    for row in solstone_core_entity::load_merge_candidates(journal, None, None)
        .map_err(|e| e.to_string())?
    {
        let (source, target) = row_slugs(&row);
        let key = solstone_core_entity::entity_merge_row_key(
            row["facet"].as_str().unwrap_or_default(),
            &source,
            &target,
        );
        let pair = BTreeSet::from([source, target]);
        keys.entry(pair).or_default().insert(key);
    }
    Ok(keys)
}

/// Whether filing this suggestion would add a second row for its pair: the
/// pair has a row, and none of them is this one. Refreshing this one's row
/// asks nothing new.
fn filed_elsewhere(
    filed: &BTreeMap<BTreeSet<String>, BTreeSet<String>>,
    facet: &str,
    source_slug: &str,
    target_slug: &str,
) -> bool {
    let own = solstone_core_entity::entity_merge_row_key(facet, source_slug, target_slug);
    filed
        .get(&BTreeSet::from([
            source_slug.to_owned(),
            target_slug.to_owned(),
        ]))
        .is_some_and(|keys| !keys.contains(&own))
}

/// A merge names its pair by number and the name to keep; it becomes a
/// proposal from the other name to that one. A merge whose `same` is false is
/// the model saying the names differ, so it is no proposal. A pair already
/// proposed in the other direction keeps that direction: the review refreshes a
/// proposal and never files its reverse. Older outputs that name `source` and
/// `canonical`, or carry no `same`, pass through the same rules.
fn resolve_merges(output: &str, inputs: Option<&Value>) -> String {
    let Ok(mut data) = serde_json::from_str::<Value>(output) else {
        return output.to_owned();
    };
    let Some(merges) = data.get("merges").and_then(Value::as_array).cloned() else {
        return output.to_owned();
    };
    let hints: Vec<(String, String)> = inputs
        .and_then(|inputs| inputs.get("hints"))
        .and_then(|hints| serde_json::from_value(hints.clone()).ok())
        .unwrap_or_default();
    let prior = inputs
        .and_then(|inputs| inputs.get("prior"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let has_hint_slugs = inputs.and_then(|inputs| inputs.get("hint_slugs")).is_some();
    let hint_slugs: BTreeMap<String, String> = inputs
        .and_then(|inputs| inputs.get("hint_slugs"))
        .and_then(|map| serde_json::from_value(map.clone()).ok())
        .unwrap_or_default();
    let slug = solstone_core_entity_matching::entity_slug;
    let norm = solstone_core_entity_matching::normalize_resolution_query;
    let open = |source: &str, target: &str| {
        let s_norm = norm(source);
        let t_norm = norm(target);
        prior.iter().find(|row| {
            if row["status"].as_str().unwrap_or("open") != "open" {
                return false;
            }
            let (rs_slug, rt_slug) = row_slugs(row);
            if has_hint_slugs
                && let (Some(ss), Some(ts)) = (hint_slugs.get(&s_norm), hint_slugs.get(&t_norm))
            {
                return rs_slug == *ss && rt_slug == *ts;
            }
            if let (Some(rs), Some(rt)) = (
                row["source"].as_str().filter(|v| !v.trim().is_empty()),
                row["target"].as_str().filter(|v| !v.trim().is_empty()),
            ) {
                norm(rs) == s_norm && norm(rt) == t_norm
            } else {
                rs_slug == slug(source) && rt_slug == slug(target)
            }
        })
    };
    let mut resolved = Vec::new();
    for row in merges {
        if row.get("same").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let evidence = row["evidence"].clone();
        let (source, canonical) = if let Some(number) = row.get("pair") {
            let Some((left, right)) = number
                .as_u64()
                .and_then(|number| usize::try_from(number).ok())
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| hints.get(index))
            else {
                continue;
            };
            let keep_raw = row["keep"].as_str().unwrap_or_default().trim();
            let keep_norm = norm(keep_raw);
            if keep_norm == norm(left) {
                (right.clone(), left.clone())
            } else if keep_norm == norm(right) {
                (left.clone(), right.clone())
            } else {
                let keep = slug(keep_raw);
                if keep == slug(left) && slug(left) != slug(right) {
                    (right.clone(), left.clone())
                } else if keep == slug(right) && slug(left) != slug(right) {
                    (left.clone(), right.clone())
                } else {
                    continue;
                }
            }
        } else {
            (
                row["source"].as_str().unwrap_or_default().to_owned(),
                row["canonical"].as_str().unwrap_or_default().to_owned(),
            )
        };
        let (source, canonical) = match (open(&source, &canonical), open(&canonical, &source)) {
            (None, Some(_)) => (canonical, source),
            _ => (source, canonical),
        };
        resolved
            .push(serde_json::json!({"source":source,"canonical":canonical,"evidence":evidence}));
    }
    data["merges"] = Value::Array(resolved);
    serde_json::to_string(&data).unwrap_or_else(|_| output.to_owned())
}
pub fn gate(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    let Some(day) = prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .filter(|day| !day.is_empty())
    else {
        return Ok(GateDecision::Skip("no_day".to_owned()));
    };
    let Some(facet) = prepared
        .config
        .get("facet")
        .and_then(Value::as_str)
        .filter(|facet| !facet.is_empty())
    else {
        return Ok(GateDecision::Skip("no_facet".to_owned()));
    };
    // A facet whose hides can't be read is not reviewed: any name in it
    // might be hidden.
    if let Err(error) =
        solstone_core_entity::hidden_names::facet_hidden_keys(&context.journal, facet)
    {
        log::warn!("entity review skipped facet={facet}: {error}");
        return Ok(GateDecision::Skip("hidden_unreadable".to_owned()));
    }
    let inputs = build_review_inputs(&context.journal, facet, day)
        .map_err(|detail| stage_error("gate", "entities:entities_review", prepared, detail))?;
    if inputs.eligible.is_empty() && inputs.hints.is_empty() {
        return Ok(GateDecision::Skip("no_candidates".to_owned()));
    }
    Ok(GateDecision::Proceed)
}
pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    let facet = prepared
        .config
        .get("facet")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let day = prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let inputs = build_review_inputs(&context.journal, facet, day).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entities_review",
            prepared,
            e.to_string(),
        ))
    })?;
    let mut owner_before = Map::new();
    for row in &inputs.eligible {
        let name = row["name"].as_str().ok_or_else(|| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entities_review",
                prepared,
                "candidate missing name",
            ))
        })?;
        let key = solstone_core_entity_matching::normalize_resolution_query(name);
        if key.is_empty() {
            return Err(RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entities_review",
                prepared,
                "candidate missing name",
            )));
        }
        let snapshot = solstone_core_facets::review_promotion_snapshot_typed(
            &context.journal,
            facet,
            row["type"].as_str(),
            name,
        )
        .map_err(|e| {
            RuntimeOutcome::StageFailed(stage_error(
                "build",
                "entities:entities_review",
                prepared,
                e,
            ))
        })?;
        owner_before.insert(key, snapshot);
    }
    let after = build_review_inputs(&context.journal, facet, day).map_err(|e| {
        RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entities_review",
            prepared,
            e,
        ))
    })?;
    if inputs != after {
        return Err(RuntimeOutcome::StageFailed(stage_error(
            "build",
            "entities:entities_review",
            prepared,
            solstone_core_cli_copy::render_for(
                prepared.stage_locale(),
                "journal.cli.talent.hook.review.changed",
                &[],
            ),
        )));
    }
    let mut inputs = inputs;
    let max_output_tokens = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_default();
    let template = prepared
        .config
        .get("user_instruction")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    fit_to_budget(&mut inputs, packet_budget(&template, max_output_tokens));
    owner_before.retain(|key, _| {
        inputs.eligible.iter().any(|item| {
            item["name"].as_str().is_some_and(|name| {
                solstone_core_entity_matching::normalize_resolution_query(name) == *key
            })
        })
    });
    prepared.config.insert(
        "_daily_review_owner_before".to_owned(),
        Value::Object(owner_before),
    );
    prepared.config.insert(
        "_daily_review_inputs".to_owned(),
        serde_json::json!({"eligible":inputs.eligible,"hints":inputs.hints,"prior":inputs.prior,"types":inputs.types,"hint_slugs":inputs.hint_slugs}),
    );
    Ok(PrePostState::EntitiesReview(ReviewState {
        packet: format_review_packet(&inputs),
    }))
}
pub fn apply_prompt_override(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::EntitiesReview(state) = state else {
        return Err(stage_error(
            "prompt_override",
            "entities:entities_review",
            prepared,
            "missing review state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([(
            "review_packet".to_owned(),
            Value::String(state.packet.clone()),
        )]),
    );
    Ok(())
}
pub fn parse(
    output: &str,
    prepared: &PreparedTalent,
    _: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    Ok(ParsedOutput::Text(resolve_merges(
        output,
        prepared.config.get("_daily_review_inputs"),
    )))
}
pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    _: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "entities:entities_review",
            prepared,
            MessageDetail::message("journal.cli.talent.daily.commit.text", []),
        ));
    };
    let (Some(facet), Some(day)) = (
        prepared.config.get("facet").and_then(Value::as_str),
        prepared.config.get("day").and_then(Value::as_str),
    ) else {
        return Ok(CommitPlan::NoOutput);
    };
    Ok(CommitPlan::Write(WriteIntent::EntitiesReview {
        output,
        facet: facet.to_owned(),
        day: day.to_owned(),
    }))
}
pub fn prepare_publication(
    journal: &Path,
    output: &str,
    facet: &str,
    day: &str,
    prepared: &PreparedTalent,
) -> Result<Vec<crate::writers::PreparedDailyAction>, solstone_core_entity::ReviewOwnerError> {
    use crate::writers::PreparedDailyAction;
    let facet_id = solstone_core_facets::observe_facet_write_identity(journal, facet)?;
    let data: Value = serde_json::from_str(output).map_err(|e| e.to_string())?;
    let promotions = data
        .get("promotions")
        .and_then(Value::as_array)
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.promotions", []))?;
    let merges = data
        .get("merges")
        .and_then(Value::as_array)
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.merges", []))?;
    let inputs = prepared
        .config
        .get("_daily_review_inputs")
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.inputs", []))?;
    let owner_before = prepared
        .config
        .get("_daily_review_owner_before")
        .and_then(Value::as_object)
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.owner", []))?;
    let eligible = inputs
        .get("eligible")
        .and_then(Value::as_array)
        .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.eligibility", []))?;
    let hints: Vec<(String, String)> = serde_json::from_value(
        inputs
            .get("hints")
            .cloned()
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.hints", []))?,
    )
    .map_err(|e| e.to_string())?;
    let mut actions = Vec::new();
    let mut promoted = 0usize;
    let mut aliased = 0usize;
    let mut skipped = 0usize;
    let mut seen = BTreeSet::new();
    let mut batch_principal_taken = false;
    let mut batch_reserved_ids = BTreeSet::new();
    let mut promoted_ids: BTreeMap<String, String> = BTreeMap::new();
    let batch_canonical_keys: BTreeSet<String> = eligible
        .iter()
        .filter_map(|candidate| {
            candidate
                .get("name")
                .and_then(Value::as_str)
                .map(solstone_core_entity_matching::normalize_resolution_query)
        })
        .filter(|key| !key.is_empty())
        .collect();
    // Every promotion is prepared before any publishes, so the journal cannot
    // show what earlier promotions in this batch will claim. It starts from
    // what every entity already answers to, so no alias is given to one entity
    // that another holds, whichever facets they are in.
    let mut batch_claims = journal_name_claims(journal)?;
    let mut linked_people = LinkedPeople::default();
    for row in promotions {
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let norm_name = solstone_core_entity_matching::normalize_resolution_query(name);
        let slug = solstone_core_entity_matching::entity_slug(name);
        if row.get("promote").and_then(Value::as_bool) != Some(true) || norm_name.is_empty() {
            skipped += 1;
            continue;
        }
        let Some(candidate) = eligible
            .iter()
            .find(|candidate| {
                candidate
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|candidate_name| {
                        solstone_core_entity_matching::normalize_resolution_query(candidate_name)
                            == norm_name
                    })
            })
            .or_else(|| {
                let mut by_slug = eligible.iter().filter(|candidate| {
                    candidate.get("slug").and_then(Value::as_str) == Some(slug.as_str())
                        && candidate.get("name").and_then(Value::as_str).is_some_and(
                            |candidate_name| same_written_identity_name(candidate_name, name),
                        )
                });
                let first = by_slug.next()?;
                by_slug.next().is_none().then_some(first)
            })
        else {
            skipped += 1;
            continue;
        };
        let description = saved_description(candidate, row);
        if description.is_empty() {
            skipped += 1;
            continue;
        }
        let canonical_name = candidate
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.name", []))?;
        let canonical_key =
            solstone_core_entity_matching::normalize_resolution_query(canonical_name);
        if !seen.insert(canonical_key.clone()) {
            skipped += 1;
            continue;
        }
        let candidate_type = candidate
            .get("type")
            .and_then(Value::as_str)
            .filter(|kind| solstone_core_entity::is_saved_type(kind))
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.type", []))?;
        let mut canonical = solstone_core_entity_matching::PersonNames::default();
        if candidate_type == "Person" {
            canonical.add(canonical_name, 0, true);
        }
        let aliases = row
            .get("aliases")
            .and_then(Value::as_array)
            .ok_or_else(|| MessageDetail::message("journal.cli.talent.daily.review.aliases", []))?
            .iter()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|alias| {
                !alias.is_empty()
                    && (candidate_type != "Person"
                        || (!crate::is_owner_self_pronoun(alias)
                            && canonical.possible(alias).is_none()
                            && batch_claims.people.possible(alias).is_none()))
            })
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let _facet_guard =
            solstone_core_facets::hold_facet_trust_lock(journal).map_err(|e| e.to_string())?;
        let _entity_guard =
            solstone_core_entity::hold_entity_trust_lock(journal).map_err(|e| e.to_string())?;
        let expected = owner_before
            .get(&canonical_key)
            .or_else(|| owner_before.get(&slug))
            .ok_or_else(|| {
                MessageDetail::message("journal.cli.talent.daily.review.promotion", [])
            })?;
        if &solstone_core_facets::review_promotion_snapshot_typed(
            journal,
            facet,
            Some(candidate_type),
            canonical_name,
        )? != expected
        {
            return Err(solstone_core_entity::ReviewOwnerError::conflict_message(
                solstone_core_entity::ReviewOwnerConflictKind::PromotionOwnerState,
                MessageDetail::message("journal.cli.talent.daily.review.promotion.changed", []),
            ));
        }
        let existing_entities =
            solstone_core_entity::load_all_journal_entities(journal).map_err(|e| e.to_string())?;
        // Someone can be hidden while the review is out.
        let hidden = || {
            let owner_names = solstone_core_entity::journal_identity_names(journal);
            let guards =
                saved_polite_guards(&existing_entities, owner_names.iter().map(String::as_str));
            HiddenPeople::among(&existing_entities, &guards).cover(canonical_name)
        };
        if candidate_type == "Person"
            && (batch_claims.people.possible(canonical_name).is_some() || hidden())
        {
            skipped += 1;
            continue;
        }
        let linked = linked_people.who_has(canonical_name, candidate_type, &existing_entities);
        if !linked.is_empty() {
            // Between two of them, nothing says whose it is.
            if let [id] = linked.as_slice() {
                promoted_ids.insert(canonical_key, id.clone());
            }
            skipped += 1;
            continue;
        }
        let effective_reserved = reserved_ids_for_promotion(
            canonical_name,
            &canonical_key,
            candidate_type,
            &batch_reserved_ids,
            &batch_canonical_keys,
            &existing_entities,
        );
        let promotion = match solstone_core_facets::prepare_review_promotion_with_reserved_ids(
            journal,
            facet,
            candidate_type,
            canonical_name,
            &description,
            &aliases,
            batch_principal_taken,
            batch_claims.seen_by(candidate_type),
            &effective_reserved,
        ) {
            // Nothing says which of them it is, or it is hidden, and a later
            // try would find the same.
            Err(error)
                if matches!(
                    error.kind(),
                    Some(
                        solstone_core_entity::ReviewOwnerConflictKind::NameMatchesMultiple
                            | solstone_core_entity::ReviewOwnerConflictKind::PromotedEntityBlocked
                    )
                ) =>
            {
                skipped += 1;
                continue;
            }
            promotion => promotion?,
        };
        // A merged entity is never created again. A name a live entity
        // carries (one the owner added again under a new id) resolves to that
        // entity and is promoted as usual, and a name kept from a deleted one
        // was given the next free id when it was prepared.
        if let Some(change) = &promotion.identity
            && solstone_core_entity::retired_state(journal, &change.entity_id)?.is_some()
        {
            skipped += 1;
            continue;
        }
        batch_reserved_ids.insert(promotion.attachment.entity_id.clone());
        if let Some(change) = &promotion.identity {
            batch_reserved_ids.insert(change.entity_id.clone());
        }
        if let Some(change) = &promotion.identity
            && change.before.is_none()
            && change.after.get("is_principal").and_then(Value::as_bool) == Some(true)
        {
            batch_principal_taken = true;
        }
        for claim in &promotion.claims {
            batch_claims.claim(claim, &promotion.attachment.entity_id, Some(candidate_type));
        }
        if candidate_type == "Person" {
            let id = &promotion.attachment.entity_id;
            linked_people.add(canonical_name, id, &existing_entities);
        }
        promoted_ids.insert(
            canonical_key.clone(),
            promotion.attachment.entity_id.clone(),
        );
        if let Some(change) = promotion.identity {
            actions.push(PreparedDailyAction::Identity {
                facet: facet.into(),
                facet_id: facet_id.clone(),
                change,
            });
        }

        actions.push(PreparedDailyAction::Attachment {
            change: promotion.attachment,
        });
        if let Some(change) = promotion.aliases {
            aliased += aliases.len();
            actions.push(PreparedDailyAction::Aliases {
                facet: facet.into(),
                facet_id: facet_id.clone(),
                change,
            });
        }
        promoted += 1;
    }
    let hint_pairs = hints
        .into_iter()
        .map(|(a, b)| name_pair_key(&a, &b))
        .collect::<BTreeSet<_>>();
    let hint_types: BTreeMap<String, String> = inputs
        .get("types")
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default();
    let hint_types_norm = normalized_hint_types(&hint_types);
    let mut proposals = Vec::new();
    let _entity_guard = if merges.is_empty() {
        None
    } else {
        Some(solstone_core_entity::hold_entity_trust_lock(journal).map_err(|e| e.to_string())?)
    };
    let (filed, refusals, live_entities, live_polite_guards) = if merges.is_empty() {
        (
            BTreeMap::new(),
            None,
            Vec::new(),
            solstone_core_entity_matching::PoliteGuards::new(),
        )
    } else {
        let loaded =
            solstone_core_entity::load_all_journal_entities(journal).map_err(|e| e.to_string())?;
        let owner_names = solstone_core_entity::journal_identity_names(journal);
        let guards = saved_polite_guards(&loaded, owner_names.iter().map(String::as_str));
        (
            filed_pairs(journal)?,
            owner_refusals(journal),
            loaded,
            guards,
        )
    };
    for row in merges {
        let source = row
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let target = row
            .get("canonical")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let summary = row
            .get("evidence")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        if source.is_empty()
            || target.is_empty()
            || summary.is_empty()
            || !hint_pairs.contains(&name_pair_key(source, target))
        {
            skipped += 1;
            continue;
        }
        let (Some(a), Some(b)) = (
            resolve_merge_entity_id(
                source,
                lookup_hint_type(&hint_types, &hint_types_norm, source),
                &promoted_ids,
                &live_entities,
                &live_polite_guards,
            ),
            resolve_merge_entity_id(
                target,
                lookup_hint_type(&hint_types, &hint_types_norm, target),
                &promoted_ids,
                &live_entities,
                &live_polite_guards,
            ),
        ) else {
            skipped += 1;
            continue;
        };
        if a.is_empty()
            || b.is_empty()
            || a == b
            || filed_elsewhere(&filed, facet, &a, &b)
            || !may_ask(refusals.as_ref(), &a, &b)?
        {
            skipped += 1;
            continue;
        }
        proposals.push(serde_json::json!({"facet":facet,"day":day,"source":source,"source_slug":a,"target":target,"target_slug":b,"summary":summary}));
    }
    if !proposals.is_empty() {
        let prior = inputs
            .get("prior")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                MessageDetail::message("journal.cli.talent.daily.review.proposals", [])
            })?;
        let current = solstone_core_entity::load_merge_candidates(journal, Some(facet), None)
            .map_err(|e| e.to_string())?;
        for proposal in &proposals {
            let same_key = |row: &&Value| {
                row.get("source_slug") == proposal.get("source_slug")
                    && row.get("target_slug") == proposal.get("target_slug")
            };
            let expected = prior.iter().find(same_key);
            let actual = current.iter().find(same_key);
            if actual.is_some_and(|row| {
                matches!(
                    row.get("status").and_then(Value::as_str),
                    Some("accepted" | "dismissed")
                )
            }) {
                continue;
            }
            if actual != expected {
                return Err(solstone_core_entity::ReviewOwnerError::conflict_message(
                    solstone_core_entity::ReviewOwnerConflictKind::MergeProposalPreparation,
                    MessageDetail::message("journal.cli.talent.daily.review.proposals.changed", []),
                ));
            }
        }
        actions.push(PreparedDailyAction::MergeProposals {
            facet: facet.into(),
            facet_id: facet_id.clone(),
            batch: solstone_core_entity::prepare_merge_proposals(journal, &proposals)?,
        });
    }
    let mut outcome = serde_json::json!({"promoted":promoted,"aliased":aliased,"merges":proposals.len(),"skipped":skipped,"errored":0,"error":null,"ts":jiff::Timestamp::now().as_millisecond()});
    crate::partial_input::copy_marker(output, outcome.as_object_mut().expect("outcome object"));
    let path = journal
        .join("facets")
        .join(facet)
        .join("entities")
        .join(format!("{day}_review_outcome.json"));
    actions.push(crate::writers::prepare_frozen_output_action(
        journal,
        &path,
        format!("{outcome}\n").into_bytes(),
        prepared,
    )?);
    Ok(actions)
}

pub fn apply_result(
    journal: &std::path::Path,
    output: &str,
    facet: &str,
    day: &str,
) -> Result<(), String> {
    apply_result_cancellable(
        journal,
        output,
        facet,
        day,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn apply_result_cancellable(
    journal: &std::path::Path,
    output: &str,
    facet: &str,
    day: &str,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    let _trust = solstone_core_facets::hold_facet_trust_lock(journal).map_err(|e| e.to_string())?;
    crate::writers::check_cancellation(cancellation)?;

    let mut counts = BTreeMap::from([
        ("promoted", 0usize),
        ("aliased", 0),
        ("merges", 0),
        ("skipped", 0),
        ("errored", 0),
    ]);
    let mut error = None;
    let result = (|| -> Result<(), String> {
        let Value::Object(data) = serde_json::from_str(output)
            .map_err(|_| super::outcome_error("journal.cli.talent.outcome.review.parse", []))?
        else {
            return Err(super::outcome_error(
                "journal.cli.talent.outcome.object",
                [],
            ));
        };
        let (Some(promotions), Some(merges)) = (
            data.get("promotions").and_then(Value::as_array),
            data.get("merges").and_then(Value::as_array),
        ) else {
            return Err(super::outcome_error(
                "journal.cli.talent.outcome.review.arrays",
                [],
            ));
        };
        let inputs = build_review_inputs(journal, facet, day)?;
        let eligible_by_norm = inputs
            .eligible
            .iter()
            .filter_map(|row| {
                row["name"].as_str().map(|name| {
                    (
                        solstone_core_entity_matching::normalize_resolution_query(name),
                        row,
                    )
                })
            })
            .collect::<BTreeMap<_, _>>();
        let mut eligible_by_slug: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for row in &inputs.eligible {
            if let Some(slug) = row["slug"].as_str() {
                eligible_by_slug
                    .entry(slug.to_owned())
                    .or_default()
                    .push(row);
            }
        }
        let mut seen = BTreeSet::new();
        let mut batch_reserved_ids = BTreeSet::new();
        let mut promoted_ids: BTreeMap<String, String> = BTreeMap::new();
        let batch_canonical_keys: BTreeSet<String> = inputs
            .eligible
            .iter()
            .filter_map(|candidate| {
                candidate["name"]
                    .as_str()
                    .map(solstone_core_entity_matching::normalize_resolution_query)
            })
            .filter(|key| !key.is_empty())
            .collect();
        let mut claims: Option<NameClaims> = None;
        let mut linked_people = LinkedPeople::default();
        for answer in promotions {
            let Some(row) = answer.as_object() else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            let (Some(name), Some(_), Some(promote), Some(aliases)) = (
                row.get("name").and_then(Value::as_str),
                row.get("description").and_then(Value::as_str),
                row.get("promote").and_then(Value::as_bool),
                row.get("aliases").and_then(Value::as_array),
            ) else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            let norm_name = solstone_core_entity_matching::normalize_resolution_query(name.trim());
            let slug = solstone_core_entity_matching::entity_slug(name.trim());
            let Some(candidate) = eligible_by_norm.get(&norm_name).copied().or_else(|| {
                eligible_by_slug
                    .get(&slug)
                    .filter(|list| list.len() == 1)
                    .map(|list| list[0])
                    .filter(|candidate| {
                        candidate["name"].as_str().is_some_and(|candidate_name| {
                            same_written_identity_name(candidate_name, name.trim())
                        })
                    })
            }) else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            let canonical_name = candidate["name"].as_str().unwrap_or_default();
            let canonical_key =
                solstone_core_entity_matching::normalize_resolution_query(canonical_name);
            let description = saved_description(candidate, answer);
            if !promote || description.is_empty() || !seen.insert(canonical_key.clone()) {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            }
            let canonical_slug = candidate["slug"].as_str().unwrap_or_default();
            let candidate_type = candidate["type"].as_str().unwrap_or_default();
            if !solstone_core_entity::is_saved_type(candidate_type) {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            }
            crate::writers::check_cancellation(cancellation)?;
            let entity_id = {
                let _facet_guard = solstone_core_facets::hold_facet_trust_lock(journal)
                    .map_err(|e| e.to_string())?;
                let _entity_guard = solstone_core_entity::hold_entity_trust_lock(journal)
                    .map_err(|e| e.to_string())?;
                let existing_entities = solstone_core_entity::load_all_journal_entities(journal)
                    .map_err(|e| e.to_string())?;
                if candidate_type == "Person"
                    && !solstone_core_entity::LiveTypes::of(&existing_entities)
                        .possible_people(canonical_name)
                        .is_empty()
                {
                    *counts.get_mut("skipped").unwrap() += 1;
                    continue;
                }
                let linked =
                    linked_people.who_has(canonical_name, candidate_type, &existing_entities);
                if !linked.is_empty() {
                    if let [id] = linked.as_slice() {
                        promoted_ids.insert(canonical_key, id.clone());
                    }
                    *counts.get_mut("skipped").unwrap() += 1;
                    continue;
                }
                let effective_reserved = reserved_ids_for_promotion(
                    canonical_name,
                    &canonical_key,
                    candidate_type,
                    &batch_reserved_ids,
                    &batch_canonical_keys,
                    &existing_entities,
                );
                match solstone_core_facets::attach_or_reactivate_entity_with_reserved_ids(
                    journal,
                    facet,
                    candidate_type,
                    canonical_name,
                    &description,
                    &effective_reserved,
                ) {
                    Ok(outcome) => {
                        *counts.get_mut("promoted").unwrap() += 1;
                        let id = outcome.relationship["entity_id"]
                            .as_str()
                            .map(str::to_owned);
                        if let Some(ref created_id) = id {
                            batch_reserved_ids.insert(created_id.clone());
                            promoted_ids.insert(canonical_key.clone(), created_id.clone());
                            if candidate_type == "Person" {
                                linked_people.add(canonical_name, created_id, &existing_entities);
                            }
                            if let Some(ref mut claim_map) = claims {
                                claim_map.claim(&canonical_key, created_id, Some(candidate_type));
                            }
                        }
                        id
                    }
                    Err(solstone_core_facets::FacetEntityWriteError::EntityExists { .. }) => {
                        *counts.get_mut("skipped").unwrap() += 1;
                        let existing_entities =
                            solstone_core_entity::load_all_journal_entities(journal)
                                .map_err(|e| e.to_string())?;
                        let owner_names = solstone_core_entity::journal_identity_names(journal);
                        let existing_guards = saved_polite_guards(
                            &existing_entities,
                            owner_names.iter().map(String::as_str),
                        );
                        let existing_id = resolve_merge_entity_id(
                            canonical_name,
                            candidate["type"].as_str(),
                            &promoted_ids,
                            &existing_entities,
                            &existing_guards,
                        );
                        if let Some(ref id) = existing_id {
                            promoted_ids.insert(canonical_key, id.clone());
                        }
                        existing_id
                    }
                    // A merged entity is never created again, and a hidden one
                    // never linked; the detection is not an error, and nothing
                    // is attached for it.
                    Err(
                        solstone_core_facets::FacetEntityWriteError::EntityBlocked { .. }
                        | solstone_core_facets::FacetEntityWriteError::EntityWrite(
                            solstone_core_entity::EntityWriteError::IdentityMerged { .. },
                        ),
                    ) => {
                        *counts.get_mut("skipped").unwrap() += 1;
                        None
                    }
                    Err(error_value) => {
                        *counts.get_mut("errored").unwrap() += 1;
                        error = Some(super::outcome_error(
                            "journal.cli.talent.outcome.facet.write",
                            [("error", &error_value)],
                        ));
                        None
                    }
                }
            };
            let Some(entity_id) = entity_id else { continue };
            if claims.is_none() && !aliases.is_empty() {
                claims = Some(journal_name_claims(journal)?);
            }
            for alias in aliases {
                let Some(alias) = alias
                    .as_str()
                    .map(str::trim)
                    .filter(|alias| !alias.is_empty())
                else {
                    *counts.get_mut("skipped").unwrap() += 1;
                    continue;
                };
                let held_by_other = claims.as_ref().is_some_and(|claims| {
                    claims
                        .seen_by(candidate_type)
                        .get(&solstone_core_entity_matching::normalize_resolution_query(
                            alias,
                        ))
                        .is_some_and(|holder| *holder != entity_id)
                });
                if solstone_core_entity_matching::entity_slug(alias) == canonical_slug
                    || (candidate_type == "Person"
                        && claims
                            .as_ref()
                            .is_some_and(|claims| claims.people.possible(alias).is_some()))
                    || held_by_other
                {
                    *counts.get_mut("skipped").unwrap() += 1;
                    continue;
                }
                crate::writers::check_cancellation(cancellation)?;
                match solstone_core_facets::add_entity_aka(
                    journal,
                    facet,
                    &entity_id,
                    alias,
                    serde_json::json!({}),
                    |_| Ok(()),
                ) {
                    Ok(_) => *counts.get_mut("aliased").unwrap() += 1,
                    // A hidden entity keeps the names it was hidden with.
                    Err(
                        solstone_core_facets::FacetEntityWriteError::AkaConflict { .. }
                        | solstone_core_facets::FacetEntityWriteError::EntityWrite(
                            solstone_core_entity::EntityWriteError::EntityHidden { .. },
                        ),
                    ) => *counts.get_mut("skipped").unwrap() += 1,
                    Err(error_value) => {
                        *counts.get_mut("errored").unwrap() += 1;
                        error = Some(super::outcome_error(
                            "journal.cli.talent.outcome.facet.write",
                            [("error", &error_value)],
                        ));
                    }
                }
            }
        }
        let hint_pairs = inputs
            .hints
            .into_iter()
            .map(|(left, right)| name_pair_key(&left, &right))
            .collect::<BTreeSet<_>>();
        let input_types_norm = normalized_hint_types(&inputs.types);
        let mut filed = None;
        let mut refusals = None;
        let mut live_entities = None;
        let mut live_polite_guards = None;
        for row in merges {
            let Some(row) = row.as_object() else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            let (Some(source), Some(canonical), Some(evidence)) = (
                row.get("source")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty()),
                row.get("canonical")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty()),
                row.get("evidence")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty()),
            ) else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            if !hint_pairs.contains(&name_pair_key(source, canonical)) {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            }
            if live_entities.is_none() {
                let loaded = solstone_core_entity::load_all_journal_entities(journal)
                    .map_err(|e| e.to_string())?;
                let owner_names = solstone_core_entity::journal_identity_names(journal);
                live_polite_guards = Some(saved_polite_guards(
                    &loaded,
                    owner_names.iter().map(String::as_str),
                ));
                live_entities = Some(loaded);
            }
            let entities = live_entities.as_deref().unwrap_or(&[]);
            let empty_guards = solstone_core_entity_matching::PoliteGuards::new();
            let guards = live_polite_guards.as_ref().unwrap_or(&empty_guards);
            let (Some(source_slug), Some(target_slug)) = (
                resolve_merge_entity_id(
                    source,
                    lookup_hint_type(&inputs.types, &input_types_norm, source),
                    &promoted_ids,
                    entities,
                    guards,
                ),
                resolve_merge_entity_id(
                    canonical,
                    lookup_hint_type(&inputs.types, &input_types_norm, canonical),
                    &promoted_ids,
                    entities,
                    guards,
                ),
            ) else {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            };
            if filed.is_none() {
                filed = Some(filed_pairs(journal)?);
            }
            let refusals = refusals.get_or_insert_with(|| owner_refusals(journal));
            if source_slug == target_slug
                || filed
                    .as_ref()
                    .is_some_and(|filed| filed_elsewhere(filed, facet, &source_slug, &target_slug))
                || !may_ask(refusals.as_ref(), &source_slug, &target_slug)?
            {
                *counts.get_mut("skipped").unwrap() += 1;
                continue;
            }
            match solstone_core_entity::record_merge_candidate_checked(
                journal,
                facet,
                day,
                source,
                &source_slug,
                canonical,
                &target_slug,
                evidence,
                Some("name-variant"),
                None,
                None,
                &|| crate::writers::check_cancellation(cancellation),
            ) {
                Ok(_) => *counts.get_mut("merges").unwrap() += 1,
                Err(solstone_core_entity::EntityReviewCandidateError::KeptSeparate) => {
                    *counts.get_mut("skipped").unwrap() += 1;
                }
                Err(error_value) => {
                    *counts.get_mut("errored").unwrap() += 1;
                    error = Some(super::outcome_error(
                        "journal.cli.talent.outcome.review.candidate",
                        [("error", &error_value)],
                    ));
                }
            }
        }
        Ok(())
    })();
    if let Err(detail) = result {
        error = Some(detail);
    }
    crate::writers::check_cancellation(cancellation)?;
    write_outcome(journal, facet, day, &counts, error.as_deref(), output)
}

fn write_outcome(
    journal: &Path,
    facet: &str,
    day: &str,
    counts: &BTreeMap<&str, usize>,
    error: Option<&str>,
    output: &str,
) -> Result<(), String> {
    let path = journal
        .join("facets")
        .join(facet)
        .join("entities")
        .join(format!("{day}_review_outcome.json"));
    let mut payload = counts
        .iter()
        .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
        .collect::<Map<_, _>>();
    payload.insert(
        "error".to_owned(),
        error.map_or(Value::Null, |value| Value::String(value.to_owned())),
    );
    payload.insert(
        "ts".to_owned(),
        Value::from(jiff::Timestamp::now().as_millisecond()),
    );
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::partial_input::copy_marker(output, &mut payload);
    fs::write(path, format!("{}\n", Value::Object(payload))).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "review_place_tests.rs"]
mod place_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(root: &Path, day: &str, name: &str) {
        detect_in(root, "work", day, name);
    }

    fn detect_in(root: &Path, facet: &str, day: &str, name: &str) {
        solstone_core_facets::upsert_detection_segment(
            root,
            facet,
            day,
            "090000_300",
            &[solstone_core_facets::DetectedEntityInput {
                entity_type: "Person".to_owned(),
                name: name.to_owned(),
                description: "Recurring collaborator.".to_owned(),
            }],
        )
        .unwrap();
    }

    #[test]
    fn names_sharing_a_slug_keep_their_notes_and_stay_one_review_candidate() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        // Different people to the reader, then one person spelled two ways: the
        // store can't tell these apart, so both stay whole and review weighs them.
        for (left, right) in [("张三", "章三"), ("José", "Jose")] {
            for day in ["20260108", "20260109"] {
                solstone_core_facets::upsert_detection_segment(
                    root.path(),
                    "work",
                    day,
                    "090000_300",
                    &[left, right].map(|name| solstone_core_facets::DetectedEntityInput {
                        entity_type: "Person".to_owned(),
                        name: name.to_owned(),
                        description: format!("note about {name}"),
                    }),
                )
                .unwrap();
            }
        }
        let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
        assert_eq!(inputs.eligible.len(), 2);
        for (slug, names) in [("zhang_san", ["张三", "章三"]), ("jose", ["José", "Jose"])] {
            let candidate = inputs
                .eligible
                .iter()
                .find(|item| item["slug"] == slug)
                .unwrap();
            for name in names {
                assert!(
                    candidate["contexts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|context| context["description"]
                            == format!("note about {name}").as_str()),
                    "{candidate}"
                );
            }
        }
    }

    /// The store and the review, scored over every pair of the name trap catalog.
    ///
    /// A pair of different people must not share a row unless the two are
    /// written identically, which no name-only key can tell apart. A pair of one
    /// person that the slug joined must stay joined in review, so moving the
    /// store off the slug adds no split. The bars are the slug-keyed store's own
    /// join count and the identical-spelling rows of the catalog.
    #[cfg(feature = "full-tests")]
    #[test]
    fn identity_traps_score_merges_and_splits() {
        let traps = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/entity_identity_traps.jsonl"
        ));
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let days = ["20260108", "20260109"];
        let input = |name: &str, description: &str| solstone_core_facets::DetectedEntityInput {
            entity_type: "Person".to_owned(),
            name: name.to_owned(),
            description: description.to_owned(),
        };
        let (mut pairs, mut merged_different, mut lost_evidence) = (0, 0, 0);
        let (mut joined_same, mut split_same) = (0, 0);
        for line in traps.lines() {
            let trap: Value = serde_json::from_str(line).unwrap();
            let (a, b) = (trap["a"].as_str().unwrap(), trap["b"].as_str().unwrap());
            let reading = trap["reading"].as_str().unwrap();
            let same_written = solstone_core_entity_matching::normalize_resolution_query(a)
                == solstone_core_entity_matching::normalize_resolution_query(b);
            pairs += 1;
            for day in days {
                let path = root
                    .path()
                    .join(format!("facets/work/entities/{day}.jsonl"));
                if path.exists() {
                    std::fs::remove_file(path).unwrap();
                }
            }
            // One segment naming both, then two segments naming one each.
            solstone_core_facets::upsert_detection_segment(
                root.path(),
                "work",
                days[0],
                "090000_300",
                &[input(a, "note a"), input(b, "note b")],
            )
            .unwrap();
            for (segment, name, note) in [("090000_300", a, "note a"), ("100000_300", b, "note b")]
            {
                solstone_core_facets::upsert_detection_segment(
                    root.path(),
                    "work",
                    days[1],
                    segment,
                    &[input(name, note)],
                )
                .unwrap();
            }
            for day in days {
                let rows =
                    solstone_core_facets::read_detected_entities(root.path(), "work", day).unwrap();
                let both_notes = ["note a", "note b"]
                    .iter()
                    .all(|note| rows.iter().any(|row| row["description"] == *note));
                if !same_written {
                    assert!(both_notes, "{a} / {b} lost a note on {day}: {rows:?}");
                }
                if reading == "different" && rows.len() == 1 {
                    merged_different += 1;
                    assert!(same_written, "{a} / {b} share a row on {day}: {rows:?}");
                }
                if !both_notes {
                    lost_evidence += 1;
                }
            }
            if reading == "same" {
                let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
                if inputs.eligible.len() == 1 {
                    joined_same += 1;
                } else {
                    split_same += 1;
                    assert!(
                        !matches!(
                            (a, b),
                            ("田中", "田中さん") | ("佐藤", "佐藤様") | ("김서연", "김서연님")
                        ),
                        "expected polite pair {a} / {b} to join in review"
                    );
                }
            }
        }
        eprintln!(
            "identity traps: {pairs} pairs; different people on one row {merged_different} \
             (over two writes each); notes lost {lost_evidence}; one person joined in review \
             {joined_same}; split {split_same}"
        );
        assert_eq!(pairs, 1239);
        // Identical spellings of two people, one row for each of the two writes.
        assert!(merged_different <= 2 * 15, "{merged_different}");
        // The slug-keyed store joined 227 of the 675 one-person pairs; Layer A
        // polite honorifics additionally join 田中/田中さん, 佐藤/佐藤様, and 김서연/김서연님.
        assert!(joined_same >= 230, "{joined_same}");
        assert!(split_same <= 445, "{split_same}");
    }

    /// Save a journal entity, so a pair naming it can be asked.
    fn save(root: &Path, name: &str, entity_type: &str) {
        let id = solstone_core_entity_matching::entity_slug(name);
        solstone_core_entity::save_entity_identity(
            root,
            &id,
            &serde_json::json!({"id":id,"name":name,"type":entity_type}),
            None,
        )
        .unwrap();
    }

    #[test]
    fn review_window_and_name_key_match_reference() {
        // Derived from solstone/apps/entities/talent/entities_review.py:40-52,74-87.
        assert_eq!(
            review_days("20260108"),
            [
                "20260101", "20260102", "20260103", "20260104", "20260105", "20260106", "20260107"
            ]
        );
        assert!(format_name_key("Ada") < format_name_key("beta"));
        assert_eq!(format_name_key("Straße").0, "strasse");
        let root = tempfile::tempdir().unwrap();
        detect(root.path(), "20260101", "Marcus Feldhaus");
        detect(root.path(), "20260102", "Marcus Feldhans");
        save(root.path(), "Marcus Feldhaus", "Person");
        save(root.path(), "Marcus Feldhans", "Person");
        assert_eq!(
            build_review_inputs(root.path(), "work", "20260108")
                .unwrap()
                .hints,
            [("Marcus Feldhans".to_owned(), "Marcus Feldhaus".to_owned())]
        );
    }

    fn detect_typed(root: &Path, day: &str, detections: &[(&str, &str)]) {
        solstone_core_facets::upsert_detection_segment(
            root,
            "work",
            day,
            "090000_300",
            &detections
                .iter()
                .map(
                    |(name, entity_type)| solstone_core_facets::DetectedEntityInput {
                        entity_type: (*entity_type).to_owned(),
                        name: (*name).to_owned(),
                        description: "Came up again.".to_owned(),
                    },
                )
                .collect::<Vec<_>>(),
        )
        .unwrap();
    }

    #[test]
    fn a_name_is_judged_on_the_type_it_carries_on_the_most_days() {
        let root = tempfile::tempdir().unwrap();
        let days = [
            "20260101", "20260102", "20260103", "20260104", "20260105", "20260106",
        ];
        // Per name, the type it carries on each day in the window.
        let typed: [(&str, &[&str]); 6] = [
            ("Atlas", &["Project", "Project", "Project", "Tool"]),
            ("Beacon", &["Project", "Project", "Tool", "Tool"]),
            ("Cleo", &["Person", "Person", "Company"]),
            ("Delta", &["Project", "Project", "Tool"]),
            (
                "Ember",
                &["Project", "Project", "Tool", "Tool", "Company", "Company"],
            ),
            ("Fern", &["Person", "Person"]),
        ];
        for (index, day) in days.iter().enumerate() {
            let detections = typed
                .iter()
                .filter_map(|(name, types)| {
                    types.get(index).map(|entity_type| (*name, *entity_type))
                })
                .collect::<Vec<_>>();
            detect_typed(root.path(), day, &detections);
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let eligible = inputs
            .eligible
            .iter()
            .map(|candidate| {
                (
                    candidate["name"].as_str().unwrap(),
                    candidate["type"].as_str().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        // Beacon and Ember tie for the most days; Delta is short of the Project bar.
        assert_eq!(
            eligible,
            [("Atlas", "Project"), ("Cleo", "Person"), ("Fern", "Person")]
        );
    }

    #[test]
    fn candidates_ignore_entities_attached_to_other_facets() {
        // Derived from solstone/apps/entities/talent/entities_review.py:116-167.
        let root = tempfile::tempdir().unwrap();
        for day in ["20260101", "20260102"] {
            detect_in(root.path(), "work", day, "Ada");
        }
        solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "personal",
            "Person",
            "Ada",
            "",
        )
        .unwrap();
        let inputs = build_review_inputs(root.path(), "work", "20260103").unwrap();
        assert!(
            inputs
                .eligible
                .iter()
                .any(|candidate| candidate["name"] == "Ada")
        );
    }

    fn eligible_names(root: &Path, day: &str) -> Vec<String> {
        build_review_inputs(root, "work", day)
            .unwrap()
            .eligible
            .iter()
            .map(|candidate| candidate["name"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn repeated_detections_without_marks_never_promote_a_second_person() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "jose",
            &serde_json::json!({"id":"jose","name":"José","type":"Person"}),
            None,
        )
        .unwrap();
        for day in ["20260101", "20260102"] {
            detect(root, day, "Jose");
            detect(root, day, "Grace Hopper");
        }
        assert_eq!(eligible_names(root, "20260103"), ["Grace Hopper"]);
        apply_result(root,r#"{"promotions":[{"name":"Jose","description":"A colleague.","promote":true,"aliases":[]},{"name":"Grace Hopper","description":"Writes compilers.","promote":true,"aliases":["Jose","Gráce Hopper"]}],"merges":[]}"#,"work","20260103").unwrap();
        assert!(!root.join("entities/jose_2").exists());
        assert!(!root.join("facets/work/entities/jose").exists());
        let grace = solstone_core_entity::read_entity_identity(root, "grace_hopper")
            .unwrap()
            .unwrap();
        assert!(grace.value()["aka"].as_array().is_none_or(Vec::is_empty));
    }

    /// The journal with one person saved in `home` as `held`, and `name`
    /// coming up in `work` beside Grace Hopper.
    fn journal_with(held: Value, name: &str) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for facet in ["home", "work"] {
            solstone_core_facets::create_facet(root, facet, facet, "", "", "", None).unwrap();
        }
        let id = held["id"].as_str().unwrap();
        for (path, value) in [
            (format!("entities/{id}"), held.clone()),
            (
                format!("facets/home/entities/{id}"),
                serde_json::json!({"entity_id": id}),
            ),
        ] {
            fs::create_dir_all(root.join(&path)).unwrap();
            fs::write(root.join(path).join("entity.json"), value.to_string()).unwrap();
        }
        for day in ["20260101", "20260102"] {
            detect(root, day, name);
            detect(root, day, "Grace Hopper");
        }
        journal
    }

    fn promotions_of(names: &[&str]) -> Value {
        names
            .iter()
            .map(|name| {
                serde_json::json!(
                    {"name": name, "description": "A colleague.", "promote": true, "aliases": []}
                )
            })
            .collect()
    }

    fn promotion_of(name: &str) -> String {
        serde_json::json!({"promotions": promotions_of(&[name]), "merges": []}).to_string()
    }

    fn promote(root: &Path, name: &str) {
        apply_result(root, &promotion_of(name), "work", "20260103").unwrap();
    }

    /// Whom the review that is out links `name` to.
    fn publishes(root: &Path, name: &str, prepared: &PreparedTalent) -> Vec<String> {
        linked_by(
            prepare_publication(root, &promotion_of(name), "work", "20260103", prepared).unwrap(),
        )
    }

    fn linked_by(actions: Vec<crate::writers::PreparedDailyAction>) -> Vec<String> {
        actions
            .into_iter()
            .filter_map(|action| match action {
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    Some(change.entity_id)
                }
                _ => None,
            })
            .collect()
    }

    /// Whom the review that is out links to, and whom one made on request does.
    /// Neither may fail.
    fn both_reviews_link(root: &Path, output: Value) -> [Vec<String>; 2] {
        let output = output.to_string();
        let prepared = review_that_is_out(root, "20260103");
        let actions = prepare_publication(root, &output, "work", "20260103", &prepared).unwrap();
        apply_result(root, &output, "work", "20260103").unwrap();
        let outcome = root.join("facets/work/entities/20260103_review_outcome.json");
        let outcome: Value = serde_json::from_slice(&fs::read(outcome).unwrap()).unwrap();
        assert_eq!(outcome["error"], Value::Null, "{output}");
        let mut linked = [linked_by(actions), work_entity_ids(root)];
        linked.iter_mut().for_each(|ids| ids.sort());
        linked
    }

    fn save_person(root: &Path, id: &str, name: &str, hidden: bool) {
        let person = serde_json::json!({"id":id,"name":name,"type":"Person","blocked":hidden});
        solstone_core_entity::save_entity_identity(root, id, &person, None).unwrap();
    }

    #[test]
    fn a_name_is_promoted_as_the_person_who_has_it_whoever_holds_its_id() {
        for (name, own, other) in [
            ("Nguyễn Thị Hoà", "Nguyễn Thị Hòa", "Nguyễn Thị Hoa"),
            ("José García.", "José García", "Jose Garcia"),
            ("山 本", "山本", "杉本"),
            ("عل\u{64a}", "عل\u{6cc}", "Ly"),
        ] {
            let plain = solstone_core_entity_matching::entity_slug(name);
            let numbered = format!("{plain}_2");
            for (own_id, other_id) in [(&plain, &numbered), (&numbered, &plain)] {
                let held = serde_json::json!({"id":own_id,"name":own,"type":"Person"});
                let journal = journal_with(held, name);
                let root = journal.path();
                save_person(root, other_id, other, false);
                let prepared = review_that_is_out(root, "20260103");
                let case = format!("{name} at {own_id}");
                assert_eq!(
                    publishes(root, name, &prepared),
                    [own_id.as_str()],
                    "{case}"
                );
                promote(root, name);
                assert_eq!(work_entity_ids(root), [own_id.as_str()], "{case}");
            }
        }
    }

    #[test]
    fn a_name_two_people_have_is_passed_over_and_the_day_is_done() {
        for name in ["José García", "José García."] {
            let held =
                serde_json::json!({"id":"jose_garcia_2","name":"José García","type":"Person"});
            let journal = journal_with(held, name);
            let root = journal.path();
            save_person(root, "jose_garcia_3", "José García", false);
            let prepared = review_that_is_out(root, "20260103");
            assert!(publishes(root, name, &prepared).is_empty(), "{name}");
            assert_eq!(publishes(root, "Grace Hopper", &prepared), ["grace_hopper"]);
        }
    }

    #[test]
    fn a_hidden_one_of_the_name_never_stops_the_review() {
        for (hidden, shown) in [
            ("jose_garcia", "jose_garcia_2"),
            ("jose_garcia_2", "jose_garcia"),
        ] {
            for name in ["José García", "José García."] {
                let held = serde_json::json!(
                    {"id":hidden,"name":"José García","type":"Person","blocked":true}
                );
                let journal = journal_with(held, name);
                let root = journal.path();
                save_person(root, shown, "José García", false);
                let promotions = promotions_of(&[name, "Grace Hopper"]);
                let output = serde_json::json!({"promotions": promotions, "merges": []});
                let linked = ["grace_hopper", shown];
                assert_eq!(
                    both_reviews_link(root, output),
                    [linked, linked],
                    "{name}, {hidden} is hidden"
                );
            }
        }
        // A tool's name is offered even when only a hidden one has it.
        for shown in [None, Some("atlas_2")] {
            let held =
                serde_json::json!({"id":"atlas","name":"Atlas","type":"Tool","blocked":true});
            let journal = journal_with(held, "Grace Hopper");
            let root = journal.path();
            if let Some(id) = shown {
                let tool = serde_json::json!({"id":id,"name":"Atlas","type":"Tool"});
                solstone_core_entity::save_entity_identity(root, id, &tool, None).unwrap();
            }
            for day in ["20251229", "20251230", "20251231", "20260101", "20260102"] {
                detect_typed(root, day, &[("Atlas", "Tool")]);
            }
            assert!(eligible_names(root, "20260103").contains(&"Atlas".to_owned()));
            let promotions = promotions_of(&["Atlas", "Grace Hopper"]);
            let output = serde_json::json!({"promotions": promotions, "merges": []});
            let linked: Vec<_> = shown.into_iter().chain(["grace_hopper"]).collect();
            assert_eq!(both_reviews_link(root, output), [linked.clone(), linked]);
        }
    }

    #[test]
    fn one_person_spelled_two_ways_in_a_night_is_saved_once() {
        let sean = ["Sean O'Brien", "Sean O’Brien"];
        let robert = ["Robert Lee", "Bob Lee"];
        for (id, saved, aka, names) in [
            ("sean_o_brien", "Sean O'Brien", None, sean),
            ("ada", "Ada", None, sean),
            ("robert_lee", "Robert Lee", Some("Bob Lee"), robert),
        ] {
            for names in [names, [names[1], names[0]]] {
                let aka: Vec<_> = aka.into_iter().collect();
                let held = serde_json::json!({"id":id,"name":saved,"aka":aka,"type":"Person"});
                let journal = journal_with(held, names[0]);
                let root = journal.path();
                for day in ["20260101", "20260102"] {
                    detect(root, day, names[1]);
                }
                let output = serde_json::json!({
                    "promotions": promotions_of(&names),
                    "merges": [
                        {"source": names[0], "canonical": names[1], "evidence": "One name."}
                    ],
                });
                // With nobody saved, the first of them is a new person.
                let new = solstone_core_entity_matching::entity_slug(names[0]);
                let linked = [if id == "ada" { new.as_str() } else { id }];
                assert_eq!(
                    both_reviews_link(root, output),
                    [linked, linked],
                    "{names:?}, {saved} is saved"
                );
                // Nor are they asked about as two.
                let asked =
                    solstone_core_entity::load_merge_candidates(root, Some("work"), None).unwrap();
                assert!(asked.is_empty(), "{asked:?}");
            }
        }
    }

    #[test]
    fn a_name_of_two_people_still_links_the_one_whose_own_it_is() {
        for names in [["Robert Lee", "Bob Lee"], ["Bob Lee", "Robert Lee"]] {
            let held = serde_json::json!(
                {"id":"robert_lee","name":"Robert Lee","aka":["Bob Lee"],"type":"Person"}
            );
            let journal = journal_with(held, names[0]);
            let root = journal.path();
            save_person(root, "bob_lee", "Bob Lee", false);
            for day in ["20260101", "20260102"] {
                detect(root, day, names[1]);
            }
            let promotions = promotions_of(&names);
            let output = serde_json::json!({"promotions": promotions, "merges": []});
            let linked = ["bob_lee", "robert_lee"];
            assert_eq!(both_reviews_link(root, output), [linked, linked]);
        }
    }

    #[test]
    fn the_other_name_of_one_namesake_never_links_the_next_one() {
        let (own, other) = ("Robert Lee", "Bob Lee");
        let (first, second) = ("robert_lee", "robert_lee_2");
        // Who has the other name, what is promoted, and whom it links.
        for (known_as, names, linked) in [
            (first, &[other, own][..], &[first][..]),
            (first, &[own, other], &[first]),
            (first, &[other], &[first]),
            (second, &[other, own], &[second]),
            // The plain id is the first one's, and the other name the second's.
            (second, &[own, other], &[first, second]),
            (second, &[other], &[second]),
        ] {
            let held = serde_json::json!(
                {"id":known_as,"name":own,"aka":[other],"type":"Person"}
            );
            let journal = journal_with(held, own);
            let root = journal.path();
            let namesake = if known_as == first { second } else { first };
            save_person(root, namesake, own, false);
            for day in ["20260101", "20260102"] {
                detect(root, day, other);
            }
            let promotions = promotions_of(names);
            let output = serde_json::json!({"promotions": promotions, "merges": []});
            assert_eq!(
                both_reviews_link(root, output),
                [linked, linked],
                "{names:?}, {known_as} is {other} too"
            );
        }
    }

    #[test]
    fn a_name_two_linked_people_share_is_suggested_as_neither() {
        let held = serde_json::json!(
            {"id":"robert_lee","name":"Robert Lee","aka":["Bob Lee"],"type":"Person"}
        );
        let journal = journal_with(held, "Robert Lee");
        let root = journal.path();
        let bobby = serde_json::json!(
            {"id":"bobb_lee","name":"Bobb Lee","aka":["Bob Lee"],"type":"Person"}
        );
        solstone_core_entity::save_entity_identity(root, "bobb_lee", &bobby, None).unwrap();
        for day in ["20260101", "20260102"] {
            detect(root, day, "Bobb Lee");
            detect(root, day, "Bob Lee");
        }
        let hints = build_review_inputs(root, "work", "20260103").unwrap().hints;
        assert!(hints.contains(&("Bob Lee".to_owned(), "Bobb Lee".to_owned())));
        let output = serde_json::json!({
            "promotions": promotions_of(&["Robert Lee", "Bobb Lee", "Bob Lee"]),
            "merges": [
                {"source": "Bob Lee", "canonical": "Bobb Lee", "evidence": "Close names."}
            ],
        });
        let linked = ["bobb_lee", "robert_lee"];
        assert_eq!(both_reviews_link(root, output), [linked, linked]);
        for row in solstone_core_entity::load_merge_candidates(root, Some("work"), None).unwrap() {
            assert_ne!(row["source_slug"], "robert_lee", "{row}");
        }
    }

    #[test]
    fn a_removed_person_stays_removed_while_a_namesake_is_here() {
        for (gone, here) in [
            ("ada_lovelace", "ada_lovelace_2"),
            ("ada_lovelace_2", "ada_lovelace"),
        ] {
            let held = serde_json::json!({"id":gone,"name":"Ada Lovelace","type":"Person"});
            let journal = journal_with(held, "Ada Lovelace");
            let root = journal.path();
            save_person(root, here, "Ada Lovelace", false);
            for id in [gone, here] {
                let link = root.join("facets/work/entities").join(id);
                fs::create_dir_all(&link).unwrap();
                let entity = serde_json::json!({"entity_id": id}).to_string();
                fs::write(link.join("entity.json"), entity).unwrap();
            }
            solstone_core_facets::detach_facet_entity(root, "work", gone).unwrap();
            assert_eq!(eligible_names(root, "20260103"), ["Grace Hopper"], "{gone}");
            promote(root, "Ada Lovelace");
            assert_eq!(work_entity_ids(root), [here], "{gone}");
        }
    }

    #[test]
    fn a_person_hidden_while_the_review_is_out_is_not_promoted() {
        let held = serde_json::json!({"id":"tian_zhong","name":"田中","type":"Person"});
        let journal = journal_with(held, "田中さん");
        let root = journal.path();
        let prepared = review_that_is_out(root, "20260103");
        assert_eq!(publishes(root, "田中さん", &prepared).len(), 1);
        save_person(root, "tian_zhong", "田中", true);
        assert!(publishes(root, "田中さん", &prepared).is_empty());
        assert_eq!(publishes(root, "Grace Hopper", &prepared), ["grace_hopper"]);
    }

    #[test]
    fn someone_who_only_shares_an_id_is_promoted_as_a_new_person() {
        for held in [
            serde_json::json!({"id":"shan_ben","name":"山本","type":"Person"}),
            serde_json::json!({"id":"shan_ben","name":"田中","type":"Person"}),
            serde_json::json!({"id":"shan_ben","name":"山本","type":"Person","blocked":true}),
        ] {
            let journal = journal_with(held.clone(), "杉本");
            let root = journal.path();
            assert!(eligible_names(root, "20260103").contains(&"杉本".to_owned()));
            let prepared = solstone_core_facets::prepare_review_promotion(
                root,
                "work",
                "Person",
                "杉本",
                "A colleague.",
                &[],
                false,
                &BTreeMap::new(),
            )
            .unwrap();
            assert_eq!(prepared.identity.unwrap().entity_id, "shan_ben_2", "{held}");
            promote(root, "杉本");
            let named = |id: &str| {
                solstone_core_entity::read_entity_identity(root, id)
                    .unwrap()
                    .unwrap()
                    .value()["name"]
                    .clone()
            };
            assert_eq!(named("shan_ben"), held["name"]);
            assert_eq!(named("shan_ben_2"), "杉本");
        }
    }

    #[test]
    fn a_name_that_may_be_a_hidden_persons_is_not_promoted() {
        for (id, hidden, name) in [
            ("jose", "José", "Jose"),
            ("jose", "José", "José"),
            ("hung", "Hùng", "Hưng"),
            ("wang_wei", "王伟", "Wang Wei"),
            ("tian_zhong", "田中", "田中さん"),
        ] {
            let held = serde_json::json!({"id":id,"name":hidden,"type":"Person","blocked":true});
            let journal = journal_with(held, name);
            let root = journal.path();
            assert_eq!(eligible_names(root, "20260103"), ["Grace Hopper"], "{name}");
            promote(root, name);
            let saved = fs::read_dir(root.join("entities"))
                .unwrap()
                .filter(|entry| entry.as_ref().unwrap().path().is_dir())
                .count();
            assert_eq!(saved, 1, "{name}");
            assert!(!root.join("facets/work/entities").join(id).exists());
        }
        // Someone else goes by it, so it is theirs.
        let held = serde_json::json!({"id":"jose_2","name":"José","type":"Person","blocked":true});
        let journal = journal_with(held, "Jose");
        save(journal.path(), "Jose", "Person");
        assert!(eligible_names(journal.path(), "20260103").contains(&"Jose".to_owned()));
    }

    #[test]
    fn a_name_near_a_hidden_persons_is_reviewed_only_once_someone_else_has_it() {
        for (hidden, other) in [("hung", "hung_2"), ("hung_2", "hung")] {
            let held =
                serde_json::json!({"id":hidden,"name":"Hùng","type":"Person","blocked":true});
            let journal = journal_with(held, "Hưng");
            let root = journal.path();
            let link = root.join("facets/work/entities").join(hidden);
            fs::create_dir_all(&link).unwrap();
            let hide = serde_json::json!({"entity_id":hidden,"detached":true,"detached_by":"hide"});
            fs::write(link.join("entity.json"), hide.to_string()).unwrap();
            for day in ["20260101", "20260102"] {
                detect(root, day, "Hung");
            }
            assert_eq!(eligible_names(root, "20260103"), ["Grace Hopper"]);

            // With nothing else to ask about, the day is done.
            solstone_core_facets::hide_detected_name(root, "work", "Grace Hopper").unwrap();
            let inputs = build_review_inputs(root, "work", "20260103").unwrap();
            assert!(inputs.eligible.is_empty() && inputs.hints.is_empty());
            let config = serde_json::json!({"day":"20260103","facet":"work"});
            let prepared = PreparedTalent::new(
                "entities:entities_review".into(),
                config.as_object().unwrap().clone(),
            );
            let context = ExecutionContext {
                journal: root.to_path_buf(),
            };
            assert_eq!(
                gate(&prepared, &context).unwrap(),
                GateDecision::Skip("no_candidates".to_owned())
            );

            let person = serde_json::json!({"id":other,"name":"Hung","type":"Person"});
            solstone_core_entity::save_entity_identity(root, other, &person, None).unwrap();
            assert_eq!(eligible_names(root, "20260103"), ["Hung"], "{other}");
        }
    }

    #[test]
    fn a_name_the_owner_hid_is_not_promoted_and_comes_back_on_unhide() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada Lovelace");
            detect(root.path(), day, "Grace Hopper");
        }
        solstone_core_facets::hide_detected_name(root.path(), "work", "ada lovelace").unwrap();
        assert_eq!(
            eligible_names(root.path(), "20260103"),
            vec!["Grace Hopper"]
        );
        solstone_core_facets::unhide_detected_name(root.path(), "work", "Ada Lovelace").unwrap();
        assert_eq!(
            eligible_names(root.path(), "20260103"),
            vec!["Ada Lovelace", "Grace Hopper"]
        );
    }

    #[test]
    fn a_name_a_hidden_entity_matches_is_not_promoted() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada L.");
            detect(root.path(), day, "Grace Hopper");
        }
        let entity = root.path().join("entities/ada");
        fs::create_dir_all(&entity).unwrap();
        fs::write(
            entity.join("entity.json"),
            serde_json::json!({"id":"ada","name":"Ada Lovelace","aka":["Ada L."],"type":"Person","blocked":true})
                .to_string(),
        )
        .unwrap();
        let link = root.path().join("facets/work/entities/ada");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            serde_json::json!({"entity_id":"ada","detached":true,"detached_by":"hide"}).to_string(),
        )
        .unwrap();
        assert_eq!(
            eligible_names(root.path(), "20260103"),
            vec!["Grace Hopper"]
        );
    }

    #[test]
    fn a_facet_whose_hidden_names_cant_be_read_is_not_reviewed() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Grace Hopper");
        }
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let prepared = PreparedTalent::new(
            "entities:entities_review".into(),
            serde_json::json!({"day":"20260103","facet":"work"})
                .as_object()
                .unwrap()
                .clone(),
        );
        assert_eq!(gate(&prepared, &context).unwrap(), GateDecision::Proceed);
        fs::write(root.path().join("facets/work/hidden-names.json"), "{").unwrap();
        assert!(build_review_inputs(root.path(), "work", "20260103").is_err());
        assert!(matches!(
            gate(&prepared, &context).unwrap(),
            GateDecision::Skip(_)
        ));
    }

    #[test]
    fn low_confidence_name_matches_remain_review_candidates() {
        // Derived from solstone/apps/entities/talent/entities_review.py:158-162.
        let root = tempfile::tempdir().unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada");
        }
        solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "work",
            "Person",
            "Ada Lovelace",
            "",
        )
        .unwrap();
        let matched = solstone_core_entity_matching::find_matching_entity(
            "Ada",
            &[solstone_core_entity_matching::EntityNameCandidate {
                id: Some("ada_lovelace".to_owned()),
                name: "Ada Lovelace".to_owned(),
                aka: Vec::new(),
                emails: Vec::new(),
            }],
            90.0,
        )
        .unwrap();
        assert!(!matched.tier.is_high_confidence());
        let inputs = build_review_inputs(root.path(), "work", "20260103").unwrap();
        assert!(
            inputs
                .eligible
                .iter()
                .any(|candidate| candidate["name"] == "Ada")
        );
    }

    #[test]
    fn promotions_aliases_merges_and_outcomes_persist() {
        // Derived from solstone/apps/entities/talent/entities_review.py:251-485.
        let root = tempfile::tempdir().unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada Lovelace");
        }
        detect(root.path(), "20260101", "Marcus Feldhaus");
        detect(root.path(), "20260102", "Marcus Feldhans");
        save(root.path(), "Marcus Feldhaus", "Person");
        save(root.path(), "Marcus Feldhans", "Person");
        apply_result(root.path(), r#"{"promotions":[{"name":"Ada Lovelace","description":"Writes analytical notes.","promote":true,"aliases":["Countess Ada"]}],"merges":[{"source":"Marcus Feldhans","canonical":"Marcus Feldhaus","evidence":"same recurring person"}]}"#, "work", "20260108").unwrap();
        let attached =
            solstone_core_facets::list_scoped_facet_entities(root.path(), "work", false, false)
                .unwrap();
        let entity = attached
            .iter()
            .find(|entity| entity.entity_id == "ada_lovelace")
            .unwrap();
        assert_eq!(entity.identity["type"], "Person");
        assert!(
            entity.identity["aka"]
                .as_array()
                .unwrap()
                .contains(&Value::String("Countess Ada".to_owned()))
        );
        assert_eq!(
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None)
                .unwrap()
                .len(),
            1
        );
        let sidecar: Value = serde_json::from_str(
            &fs::read_to_string(
                root.path()
                    .join("facets/work/entities/20260108_review_outcome.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(sidecar["promoted"], 1);
        assert_eq!(sidecar["aliased"], 1);
        assert_eq!(sidecar["merges"], 1);
    }

    #[test]
    fn a_promotion_of_a_merged_name_is_skipped_not_errored() {
        let root = tempfile::tempdir().unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Sunstone");
        }
        fs::create_dir_all(root.path().join("entities/solstone")).unwrap();
        fs::write(
            root.path().join("entities/solstone/entity.json"),
            r#"{"id":"solstone","name":"Solstone","type":"Project"}"#,
        )
        .unwrap();
        fs::write(
            root.path().join("entities/retired.json"),
            r#"{"ids":{"sunstone":{"state":"merged","dir":"sunstone","successor":"solstone"}}}"#,
        )
        .unwrap();
        apply_result(root.path(), r#"{"promotions":[{"name":"Sunstone","description":"An earlier project name.","promote":true,"aliases":[]}],"merges":[]}"#, "work", "20260108").unwrap();
        assert!(!root.path().join("entities/sunstone").exists());
        let sidecar: Value = serde_json::from_str(
            &fs::read_to_string(
                root.path()
                    .join("facets/work/entities/20260108_review_outcome.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(sidecar["promoted"], 0);
        assert_eq!(sidecar["errored"], 0);
        assert!(sidecar["error"].is_null());
    }

    #[test]
    fn malformed_result_writes_error_outcome() {
        // Derived from solstone/apps/entities/talent/entities_review.py:426-485.
        let root = tempfile::tempdir().unwrap();
        apply_result(root.path(), "not json", "work", "20260108").unwrap();
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(
                root.path()
                    .join("facets/work/entities/20260108_review_outcome.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["error"], "invalid JSON");
    }

    #[test]
    fn placeholder_labels_are_never_review_candidates() {
        let root = tempfile::tempdir().unwrap();
        for day in ["20260106", "20260107"] {
            detect_typed(
                root.path(),
                day,
                &[
                    ("Speaker 2", "Person"),
                    ("Unknown", "Person"),
                    ("Colleague", "Person"),
                    ("Participant 1", "Project"),
                    ("Ada", "Person"),
                ],
            );
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let names = inputs
            .eligible
            .iter()
            .map(|candidate| candidate["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Ada"]);
        assert!(inputs.hints.is_empty());
    }

    fn owner_journal() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();
        root
    }

    /// The review of `day` as it is while the model answers it.
    fn review_that_is_out(root: &Path, day: &str) -> PreparedTalent {
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": day,
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: root.to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        crate::daily_prepare::thaw(&packet).unwrap().0
    }

    fn review_and_publish(root: &Path, promotions: Value) {
        let prepared = review_that_is_out(root, "20260108");
        let output = serde_json::json!({"promotions": promotions, "merges": []}).to_string();
        for action in prepare_publication(root, &output, "work", "20260108", &prepared).unwrap() {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        root,
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        root,
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }
    }

    fn work_entity_ids(root: &Path) -> Vec<String> {
        solstone_core_facets::list_scoped_facet_entities(root, "work", false, false)
            .unwrap()
            .into_iter()
            .map(|entity| entity.entity_id)
            .collect()
    }

    #[test]
    fn review_never_brings_back_an_entity_the_owner_detached() {
        let mut wrong = Vec::new();
        let ada = ["Ada Lovelace", "Ada Lovelace"];
        // (what has the name, in the order it was added, which was removed, and
        // the name as saved and as the days have it)
        let cases: [(&[&str], &str, [&str; 2]); 7] = [
            (&["Person"], "Person", ada),
            (&["Person", "Tool"], "Person", ada),
            (&["Tool", "Person"], "Person", ada),
            (&["Person", "Tool"], "Tool", ada),
            (&["Tool", "Person"], "Tool", ada),
            (&["Person"], "Person", ["Sean O'Brien", "Sean O’Brien"]),
            // Saved as shan_ben_2.
            (&["Person"], "Person", ["山本", "山 本"]),
        ];
        let both = cases
            .into_iter()
            .flat_map(|case| [(case, true), (case, false)]);
        for ((kinds, removed, [saved, heard]), nightly) in both {
            let root = owner_journal();
            save_person(root.path(), "shan_ben", "杉本", false);
            let ids: Vec<_> = kinds
                .iter()
                .map(|kind| {
                    let added = solstone_core_facets::attach_or_reactivate_entity_for_owner(
                        root.path(),
                        "work",
                        kind,
                        saved,
                        "Owner's note.",
                    )
                    .unwrap();
                    added.relationship["entity_id"].as_str().unwrap().to_owned()
                })
                .collect();
            let gone = &ids[kinds.iter().position(|kind| *kind == removed).unwrap()];
            solstone_core_facets::detach_facet_entity(root.path(), "work", gone).unwrap();
            // A tool is offered once it came up on five days.
            for day in 3..=7 {
                let came_up = [(heard, removed), ("Grace Hopper", "Person")];
                detect_typed(root.path(), &format!("2026010{day}"), &came_up);
            }
            let offered = build_review_inputs(root.path(), "work", "20260108")
                .unwrap()
                .eligible
                .iter()
                .map(|candidate| candidate["name"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>();

            let promotions = promotions_of(&[heard, "Grace Hopper"]);
            if nightly {
                review_and_publish(root.path(), promotions);
            } else {
                let output = serde_json::json!({"promotions": promotions, "merges": []});
                apply_result(root.path(), &output.to_string(), "work", "20260108").unwrap();
            }
            let here: BTreeSet<_> = work_entity_ids(root.path()).into_iter().collect();
            let expected: BTreeSet<_> = ids
                .iter()
                .filter(|id| *id != gone)
                .cloned()
                .chain(["grace_hopper".to_owned()])
                .collect();
            let link =
                solstone_core_facets::list_scoped_facet_entities(root.path(), "work", true, true)
                    .unwrap()
                    .into_iter()
                    .find(|entity| entity.entity_id == *gone)
                    .unwrap();
            let note = &link.relationship["description"];
            if offered != ["Grace Hopper"]
                || here != expected
                || !link.detached
                || note != "Owner's note."
            {
                wrong.push(format!(
                    "{heard}, {removed} removed, {kinds:?} saved, nightly {nightly}: offered {offered:?}, then in the facet {here:?}, {gone} noted {note}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_name_hidden_after_the_review_was_prepared_is_not_promoted() {
        let root = owner_journal();
        for day in ["20260106", "20260107"] {
            detect(root.path(), day, "Grace Hopper");
            detect(root.path(), day, "Alan Turing");
        }
        let prepared = review_that_is_out(root.path(), "20260108");
        // While the model is thinking, the owner hides one of the names.
        solstone_core_facets::hide_detected_name(root.path(), "work", "Grace Hopper").unwrap();
        let hidden = serde_json::json!({"promotions": [
            {"name":"Grace Hopper","description":"Writes compilers.","promote":true,"aliases":[]},
        ], "merges": []})
        .to_string();
        assert!(prepare_publication(root.path(), &hidden, "work", "20260108", &prepared).is_err());
        // Twin: a name nobody hid is still promoted from the same review.
        let visible = serde_json::json!({"promotions": [
            {"name":"Alan Turing","description":"Breaks codes.","promote":true,"aliases":[]},
        ], "merges": []})
        .to_string();
        assert!(
            !prepare_publication(root.path(), &visible, "work", "20260108", &prepared)
                .unwrap()
                .is_empty()
        );
        assert!(work_entity_ids(root.path()).is_empty());
    }

    #[test]
    fn a_misheard_owner_name_joins_the_owner_unless_a_known_person_has_it() {
        let root = owner_journal();
        solstone_core_entity::save_entity_identity(
            root.path(),
            "jordan_rivera",
            &serde_json::json!({"id":"jordan_rivera","name":"Jordan Rivera","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        // Someone else whose name is one letter off the owner's.
        solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "work",
            "Person",
            "Jordan Rivero",
            "A neighbour.",
        )
        .unwrap();
        for day in ["20260106", "20260107"] {
            detect_typed(
                root.path(),
                day,
                &[("Jordan Riviera", "Person"), ("Jordan Rivero", "Person")],
            );
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let owner = inputs
            .eligible
            .iter()
            .find(|candidate| candidate["slug"] == "jordan_rivera")
            .unwrap();
        assert_eq!(owner["day_count"], 2);
        assert!(
            inputs
                .eligible
                .iter()
                .all(|candidate| candidate["slug"] != "jordan_riviera")
        );
        // The neighbour stays themself: already attached, so not eligible, and
        // never folded into the owner.
        assert!(
            inputs
                .eligible
                .iter()
                .all(|candidate| candidate["slug"] != "jordan_rivero")
        );
        assert!(inputs.hints.is_empty());
    }

    #[test]
    fn near_spellings_of_one_name_are_offered_as_possible_variants() {
        let root = tempfile::tempdir().unwrap();
        detect(root.path(), "20260101", "Marcus Feldhaus");
        detect(root.path(), "20260102", "Marcus Feldhans");
        // Too short to call, and a different first letter: never offered.
        detect(root.path(), "20260103", "Fryer");
        detect(root.path(), "20260104", "Friar");
        detect(root.path(), "20260105", "Russell Banks");
        detect(root.path(), "20260106", "Dussell Banks");
        for name in [
            "Marcus Feldhaus",
            "Marcus Feldhans",
            "Fryer",
            "Friar",
            "Russell Banks",
            "Dussell Banks",
        ] {
            save(root.path(), name, "Person");
        }
        assert_eq!(
            build_review_inputs(root.path(), "work", "20260108")
                .unwrap()
                .hints,
            [("Marcus Feldhans".to_owned(), "Marcus Feldhaus".to_owned())]
        );
    }

    #[test]
    fn a_settled_pair_is_not_asked_again_and_only_todays_pairs_bring_their_proposals() {
        let root = tempfile::tempdir().unwrap();
        detect_typed(
            root.path(),
            "20260101",
            &[
                ("Acme", "Company"),
                ("Acme Inc", "Company"),
                ("Globex", "Company"),
                ("Globex Corp", "Company"),
            ],
        );
        for name in ["Acme", "Acme Inc", "Globex", "Globex Corp"] {
            save(root.path(), name, "Company");
        }
        let propose = |source: &str, target: &str| {
            solstone_core_entity::record_merge_candidate(
                root.path(),
                "work",
                "20260101",
                source,
                &solstone_core_entity_matching::entity_slug(source),
                target,
                &solstone_core_entity_matching::entity_slug(target),
                "same person",
                None,
                None,
                None,
            )
            .unwrap();
        };
        propose("Acme Inc", "Acme");
        propose("Globex Corp", "Globex");
        propose("Initech LLC", "Initech");
        solstone_core_entity::dismiss_merge_candidate(root.path(), "work", "globex_corp", "globex")
            .unwrap();
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        assert_eq!(inputs.hints, [("Acme".to_owned(), "Acme Inc".to_owned())]);
        let prior = inputs
            .prior
            .iter()
            .map(|row| row["source"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(prior, ["Acme Inc"]);
        let packet = format_review_packet(&inputs);
        assert!(packet.contains("1. \"Acme\" (Company) and \"Acme Inc\" (Company)"));
        assert!(!packet.contains("Prior merge"));
    }

    #[test]
    fn a_pair_is_asked_only_when_a_merge_could_stand_and_the_names_can_be_one_thing() {
        let root = tempfile::tempdir().unwrap();
        detect_typed(
            root.path(),
            "20260101",
            &[
                ("Acme", "Company"),
                ("Acme Cloud", "Tool"),
                ("Acme Inc", "Company"),
                ("Orbit", "Project"),
                ("Orbit Mobile", "Project"),
                ("Lin", "Person"),
                ("Lin Okafor", "Person"),
                ("Quill", "Tool"),
                ("Quill App", "Tool"),
            ],
        );
        for (name, entity_type) in [
            ("Acme", "Company"),
            ("Acme Cloud", "Tool"),
            ("Acme Inc", "Company"),
            ("Orbit", "Project"),
            ("Orbit Mobile", "Project"),
            ("Lin", "Person"),
            ("Lin Okafor", "Person"),
            ("Quill", "Tool"),
        ] {
            save(root.path(), name, entity_type);
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        // A product, a part and a surname narrow their name; an unsaved name
        // can't be merged; a corporate suffix is still asked.
        assert_eq!(inputs.hints, [("Acme".to_owned(), "Acme Inc".to_owned())]);
    }

    #[test]
    fn a_day_with_more_candidates_than_one_review_reads_keeps_the_most_recurring() {
        let root = tempfile::tempdir().unwrap();
        for index in 0..(MAX_CANDIDATES + 3) {
            let name = format!("Person {index:02}");
            // The last three are seen on two days, the rest on three.
            let days = if index >= MAX_CANDIDATES { 2 } else { 3 };
            for day in ["20260101", "20260102", "20260103"].iter().take(days) {
                detect(root.path(), day, &name);
            }
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        assert_eq!(inputs.eligible.len(), MAX_CANDIDATES);
        assert!(inputs.eligible.iter().all(|item| item["day_count"] == 3));
    }

    #[test]
    fn a_packet_over_its_budget_leaves_pairs_then_candidates_for_a_later_day() {
        let root = tempfile::tempdir().unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada Lovelace");
            detect(root.path(), day, "Grace Hopper");
        }
        detect_typed(
            root.path(),
            "20260103",
            &[("Acme", "Company"), ("Acme Inc", "Company")],
        );
        save(root.path(), "Acme", "Company");
        save(root.path(), "Acme Inc", "Company");
        let mut inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        assert_eq!((inputs.eligible.len(), inputs.hints.len()), (2, 1));
        let one_candidate = {
            let mut fewer = inputs.clone();
            fewer.hints.clear();
            fewer.eligible.truncate(1);
            solstone_core_tokens::count(&format_review_packet(&fewer))
        };
        fit_to_budget(&mut inputs, one_candidate);
        assert!(inputs.hints.is_empty());
        assert_eq!(inputs.eligible.len(), 1);
        assert!(solstone_core_tokens::count(&format_review_packet(&inputs)) <= one_candidate);
    }

    #[test]
    fn a_numbered_merge_becomes_its_pair_and_never_reverses_an_open_proposal() {
        let inputs = serde_json::json!({
            "hints": [["Ada", "Ada Lovelace"], ["Bob", "Bobby"]],
            "prior": [{"source":"Bobby","source_slug":"bobby","target":"Bob","target_slug":"bob","status":"open"}],
        });
        let output = r#"{"promotions":[],"merges":[{"pair":1,"keep":"Ada Lovelace","evidence":"same person"},{"pair":2,"keep":"Bobby","evidence":"same person"},{"pair":3,"keep":"Ada","evidence":"no such pair"},{"pair":1,"keep":"Grace","evidence":"neither name"}]}"#;
        let resolved: Value = serde_json::from_str(&resolve_merges(output, Some(&inputs))).unwrap();
        assert_eq!(
            resolved["merges"],
            serde_json::json!([
                {"source":"Ada","canonical":"Ada Lovelace","evidence":"same person"},
                {"source":"Bobby","canonical":"Bob","evidence":"same person"},
            ])
        );
        let named = r#"{"promotions":[],"merges":[{"source":"Ada","canonical":"Ada Lovelace","evidence":"same person"}]}"#;
        let resolved: Value = serde_json::from_str(&resolve_merges(named, Some(&inputs))).unwrap();
        assert_eq!(resolved["merges"][0]["canonical"], "Ada Lovelace");
    }

    #[test]
    fn a_merge_whose_own_verdict_says_different_is_no_proposal() {
        let inputs = serde_json::json!({
            "hints": [["Python", "python3"], ["Ada", "Ada Lovelace"], ["Bob", "Bobby"]],
            "prior": [],
        });
        let output = r#"{"promotions":[],"merges":[{"pair":1,"keep":"Python","evidence":"versioning implies different tools","same":false},{"pair":2,"keep":"Ada Lovelace","evidence":"same person","same":true},{"pair":3,"keep":"Bobby","evidence":"same person"}]}"#;
        let resolved: Value = serde_json::from_str(&resolve_merges(output, Some(&inputs))).unwrap();
        assert_eq!(
            resolved["merges"],
            serde_json::json!([
                {"source":"Ada","canonical":"Ada Lovelace","evidence":"same person"},
                {"source":"Bob","canonical":"Bobby","evidence":"same person"},
            ])
        );
    }

    fn frozen_review(root: &Path) -> crate::PreparedTalent {
        use crate::{ExecutionContext, PreparedTalent};
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: root.to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        crate::daily_prepare::thaw(&packet).unwrap().0
    }

    #[test]
    fn the_review_gives_no_alias_that_an_entity_in_another_facet_answers_to() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for day in ["20260101", "20260102"] {
            detect(root.path(), day, "Ada Lovelace");
        }
        // Attached to no facet the review reads, and still a live entity.
        solstone_core_entity::save_entity_identity(
            root.path(),
            "grace_hopper",
            &serde_json::json!({"id":"grace_hopper","name":"Grace Hopper","type":"Person","aka":["Amazing Grace"]}),
            None,
        )
        .unwrap();
        let prepared = frozen_review(root.path());
        let output = r#"{"promotions":[{"name":"Ada Lovelace","description":"Writes analytical notes.","promote":true,"aliases":["Amazing Grace","Grace Hopper","Countess Ada"]}],"merges":[]}"#;
        let aliases = prepare_publication(root.path(), output, "work", "20260108", &prepared)
            .unwrap()
            .into_iter()
            .find_map(|action| match action {
                crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                    Some(change.after["aka"].clone())
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(aliases, serde_json::json!(["Countess Ada"]));
    }

    #[test]
    fn the_review_files_no_second_suggestion_for_a_pair_another_facet_holds() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        detect(root.path(), "20260101", "Marcus Feldhaus");
        detect(root.path(), "20260102", "Marcus Feldhans");
        save(root.path(), "Marcus Feldhaus", "Person");
        save(root.path(), "Marcus Feldhans", "Person");
        let output = r#"{"promotions":[],"merges":[{"source":"Marcus Feldhans","canonical":"Marcus Feldhaus","evidence":"same recurring person"}]}"#;
        // Asked before the owner's answer, and published on both sides of it.
        let prepared = frozen_review(root.path());
        let proposes = |root: &Path| {
            prepare_publication(root, output, "work", "20260108", &prepared)
                .unwrap()
                .into_iter()
                .any(|action| {
                    matches!(
                        action,
                        crate::writers::PreparedDailyAction::MergeProposals { .. }
                    )
                })
        };
        assert!(proposes(root.path()));
        // The same pair, suggested the other way in another facet and set aside.
        solstone_core_entity::record_merge_candidate(
            root.path(),
            "home",
            "20260105",
            "Marcus Feldhaus",
            "marcus_feldhaus",
            "Marcus Feldhans",
            "marcus_feldhans",
            "same person",
            None,
            None,
            None,
        )
        .unwrap();
        solstone_core_entity::dismiss_merge_candidate(
            root.path(),
            "home",
            "marcus_feldhaus",
            "marcus_feldhans",
        )
        .unwrap();
        assert!(!proposes(root.path()));
        // The next review has nothing to ask.
        let next = frozen_review(root.path());
        assert!(!next.config.contains_key("_daily_review_inputs"));
        apply_result(root.path(), output, "work", "20260108").unwrap();
        assert!(
            solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None)
                .unwrap()
                .is_empty()
        );
    }

    /// Replays recorded review inputs against packets built by the evaluation
    /// harness. Run by hand: REVIEW_PARITY_DIR=<dir of case files> cargo test
    /// -p solstone-core-talent-runtime --lib review_packets_match_recorded -- --ignored
    #[test]
    #[ignore = "needs recorded inputs"]
    fn review_packets_match_recorded() {
        let dir = std::env::var("REVIEW_PARITY_DIR").expect("REVIEW_PARITY_DIR");
        let mut checked = 0;
        for entry in fs::read_dir(dir).unwrap() {
            let case: Value =
                serde_json::from_str(&fs::read_to_string(entry.unwrap().path()).unwrap()).unwrap();
            let field = |key: &str| case[key].clone();
            let saved_ids: BTreeSet<String> = serde_json::from_value(field("saved")).unwrap();
            let saved_entities: Vec<solstone_core_entity::JournalEntity> = saved_ids
                .into_iter()
                .map(|id| solstone_core_entity::JournalEntity {
                    value: serde_json::json!({"id": id}),
                    id,
                })
                .collect();
            let inputs = select_review_inputs(
                serde_json::from_value(field("eligible")).unwrap(),
                serde_json::from_value(field("hints")).unwrap(),
                serde_json::from_value(field("prior")).unwrap(),
                serde_json::from_value(field("types")).unwrap(),
                serde_json::from_value(field("name_days")).unwrap(),
                &saved_entities,
                &solstone_core_entity_matching::PoliteGuards::new(),
                &solstone_core_entity::PairRefusals::default(),
            )
            .unwrap();
            assert_eq!(
                format_review_packet(&inputs),
                case["packet"].as_str().unwrap(),
                "{}",
                case["id"]
            );
            assert_eq!(
                serde_json::to_value(&inputs.hints).unwrap(),
                case["hints_used"],
                "{}",
                case["id"]
            );
            checked += 1;
        }
        assert!(checked > 0);
        eprintln!("{checked} packets match");
    }

    #[test]
    fn every_owner_name_reaches_the_principal_instead_of_a_new_person() {
        let root = owner_journal();
        solstone_core_entity::save_entity_identity(
            root.path(),
            "jordan_rivera",
            &serde_json::json!({"id":"jordan_rivera","name":"Jordan Rivera","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        // The owner under two of their names, and someone else under two of theirs.
        detect_typed(
            root.path(),
            "20260106",
            &[("Jo", "Person"), ("Marcus Feldhaus", "Person")],
        );
        detect_typed(
            root.path(),
            "20260107",
            &[("Jordy", "Person"), ("Marcus Feldhans", "Person")],
        );
        for name in ["Marcus Feldhaus", "Marcus Feldhans"] {
            save(root.path(), name, "Person");
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let owner = inputs
            .eligible
            .iter()
            .find(|candidate| candidate["slug"] == "jordan_rivera")
            .unwrap();
        assert_eq!(owner["name"], "Jordan Rivera");
        assert_eq!(owner["day_count"], 2);
        assert_eq!(
            inputs.hints,
            [("Marcus Feldhans".to_owned(), "Marcus Feldhaus".to_owned())]
        );

        review_and_publish(
            root.path(),
            serde_json::json!([
                {"name": "Jordan Rivera", "description": "The owner.", "promote": true, "aliases": []},
                {"name": "Jo", "description": "The owner again.", "promote": true, "aliases": []},
            ]),
        );
        assert_eq!(work_entity_ids(root.path()), ["jordan_rivera"]);
        for name in ["jo", "jordy"] {
            assert!(
                solstone_core_entity::read_entity_identity(root.path(), name)
                    .unwrap()
                    .is_none()
            );
        }
        // Attached, the owner is no longer a candidate in this facet.
        let again = build_review_inputs(root.path(), "work", "20260108").unwrap();
        assert!(
            again
                .eligible
                .iter()
                .all(|candidate| candidate["slug"] != "jordan_rivera")
        );
    }

    #[test]
    fn before_there_is_a_principal_the_owner_is_one_candidate_under_their_fullest_name() {
        let root = owner_journal();
        detect_typed(
            root.path(),
            "20260106",
            &[("Jo", "Person"), ("you", "Person")],
        );
        detect_typed(
            root.path(),
            "20260107",
            &[("Jordan Rivera", "Person"), ("Jo", "Person")],
        );
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let names = inputs
            .eligible
            .iter()
            .map(|candidate| candidate["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Jordan Rivera"]);

        review_and_publish(
            root.path(),
            serde_json::json!([
                {"name": "Jordan Rivera", "description": "The owner.", "promote": true, "aliases": []},
            ]),
        );
        let owner = crate::JournalOwner::load(root.path()).unwrap();
        assert_eq!(owner.id.as_deref(), Some("jordan_rivera"));
        assert_eq!(work_entity_ids(root.path()), ["jordan_rivera"]);
    }

    #[test]
    fn retained_review_marks_the_configured_owner_including_the_preferred_name() {
        use crate::{ExecutionContext, JournalOwner, NamedActor, PreparedTalent};
        use serde_json::json;

        for (candidate_name, promo_name) in [("Jordan Rivera", "Jordan Rivera"), ("Jo", "Jo")] {
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            fs::create_dir_all(root.path().join("config")).unwrap();
            fs::write(
                root.path().join("config/journal.json"),
                r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
            )
            .unwrap();
            detect(root.path(), "20260106", candidate_name);
            detect(root.path(), "20260107", candidate_name);

            let prepared = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                json!({
                    "day": "20260108",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let context = ExecutionContext {
                journal: root.path().to_path_buf(),
            };
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();

            let output = json!({
                "promotions": [{
                    "name": promo_name,
                    "description": "Journal owner.",
                    "promote": true,
                    "aliases": []
                }],
                "merges": []
            })
            .to_string();

            let actions =
                prepare_publication(root.path(), &output, "work", "20260108", &prepared).unwrap();
            for action in actions {
                match action {
                    crate::writers::PreparedDailyAction::Identity { change, .. } => {
                        solstone_core_entity::publish_identity_change(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    crate::writers::PreparedDailyAction::Attachment { change } => {
                        solstone_core_facets::publish_review_attachment(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    _ => {}
                }
            }

            let principals = solstone_core_entity::load_all_journal_entities(root.path())
                .unwrap()
                .into_iter()
                .filter(|e| e.is_principal() && solstone_core_entity::is_admissible_person(e))
                .collect::<Vec<_>>();
            assert_eq!(principals.len(), 1);
            let principal_id = &principals[0].id;
            let owner = JournalOwner::load(root.path()).unwrap();
            assert_eq!(owner.id.as_deref(), Some(principal_id.as_str()));
            assert_eq!(owner.actor("Jordan Rivera"), NamedActor::Owner);
            assert_eq!(owner.actor("Jo"), NamedActor::Owner);
            assert_eq!(owner.actor("Jordy"), NamedActor::Owner);
        }
    }

    fn history_count(root: &Path, entity_id: &str) -> usize {
        let events_dir = root.join("entities").join(entity_id).join("history/events");
        if !events_dir.exists() {
            return 0;
        }
        fs::read_dir(events_dir)
            .unwrap()
            .filter_map(Result::ok)
            .count()
    }

    #[test]
    fn two_owner_names_publish_one_principal_and_replay_is_exact() {
        use crate::{ExecutionContext, JournalOwner, NamedActor, PreparedTalent};
        use serde_json::json;

        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera","preferred":"Jo","aliases":["Jordy"]}}"#,
        )
        .unwrap();

        for name in ["Jordan Rivera", "Jo"] {
            detect(root.path(), "20260106", name);
            detect(root.path(), "20260107", name);
        }

        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();

        let output = json!({
            "promotions": [
                {
                    "name": "Jordan Rivera",
                    "description": "Owner full name.",
                    "promote": true,
                    "aliases": ["Captain"]
                },
                {
                    "name": "Jo",
                    "description": "Owner preferred name.",
                    "promote": true,
                    "aliases": ["Skipper"]
                }
            ],
            "merges": []
        })
        .to_string();

        let actions =
            prepare_publication(root.path(), &output, "work", "20260108", &prepared).unwrap();

        for action in &actions {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        root.path(),
                        change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        root.path(),
                        change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                    solstone_core_facets::publish_review_aliases(
                        root.path(),
                        "work",
                        change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }

        let principals = solstone_core_entity::load_all_journal_entities(root.path())
            .unwrap()
            .into_iter()
            .filter(|e| e.is_principal() && solstone_core_entity::is_admissible_person(e))
            .collect::<Vec<_>>();
        assert_eq!(principals.len(), 1);
        assert_eq!(principals[0].id, "jordan_rivera");

        // "Jo" is the owner too, so it was offered as the same candidate and
        // nothing is saved under it.
        assert!(
            solstone_core_entity::read_entity_identity(root.path(), "jo")
                .unwrap()
                .is_none()
        );
        assert_eq!(principals[0].value["aka"], json!(["Captain"]));

        let owner = JournalOwner::load(root.path()).unwrap();
        assert_eq!(owner.id.as_deref(), Some("jordan_rivera"));
        assert_eq!(owner.actor("Jordan Rivera"), NamedActor::Owner);
        assert_eq!(owner.actor("Jo"), NamedActor::Owner);
        assert_eq!(owner.actor("Jordy"), NamedActor::Owner);

        let count1 = history_count(root.path(), "jordan_rivera");
        assert!(count1 > 0);

        for action in &actions {
            if let crate::writers::PreparedDailyAction::Aliases { change, .. } = action {
                solstone_core_facets::publish_review_aliases(
                    root.path(),
                    "work",
                    change,
                    false,
                    || Ok(()),
                    || Ok(()),
                )
                .unwrap();
            }
        }

        let count2 = history_count(root.path(), "jordan_rivera");
        assert_eq!(count1, count2);

        let owner2 = JournalOwner::load(root.path()).unwrap();
        assert_eq!(owner2.id.as_deref(), Some("jordan_rivera"));
    }

    #[test]
    fn frozen_principal_grants_follow_the_prepared_plan_when_the_owner_changes() {
        use crate::{ExecutionContext, PreparedTalent};
        use serde_json::json;

        // 1. Unapplied grant, then another entity is saved with is_principal before publish
        let root1 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root1.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root1.path().join("config")).unwrap();
        fs::write(
            root1.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        detect(root1.path(), "20260106", "Jordan Rivera");
        detect(root1.path(), "20260107", "Jordan Rivera");

        let prepared1 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context1 = ExecutionContext {
            journal: root1.path().to_path_buf(),
        };
        let packet1 = crate::daily_prepare::freeze(prepared1, &context1).unwrap();
        let (prepared1, _) = crate::daily_prepare::thaw(&packet1).unwrap();

        let output1 = json!({
            "promotions": [{
                "name": "Jordan Rivera",
                "description": "Owner.",
                "promote": true,
                "aliases": []
            }],
            "merges": []
        })
        .to_string();

        let actions1 =
            prepare_publication(root1.path(), &output1, "work", "20260108", &prepared1).unwrap();
        let identity_change1 = actions1
            .iter()
            .find_map(|a| match a {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    Some(change.clone())
                }
                _ => None,
            })
            .unwrap();

        solstone_core_entity::save_entity_identity(
            root1.path(),
            "other_owner",
            &json!({"id":"other_owner","name":"Other Owner","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();

        let mut started1 = false;
        let err1 = solstone_core_entity::publish_identity_change(
            root1.path(),
            &identity_change1,
            true,
            || {
                started1 = true;
                Ok(())
            },
            || Ok(()),
        )
        .unwrap_err();
        assert_eq!(
            err1.kind(),
            Some(solstone_core_entity::ReviewOwnerConflictKind::PrincipalGrantRefused)
        );
        assert!(!started1);
        assert!(
            !root1
                .path()
                .join("entities/jordan_rivera/entity.json")
                .exists()
        );
        assert_eq!(history_count(root1.path(), "jordan_rivera"), 0);

        // 2. A plan prepared while some other principal exists mints no one: the
        //    configured name is the owner's, and so is the principal.
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root2.path().join("config")).unwrap();
        fs::write(
            root2.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root2.path(),
            "alex_smith",
            &json!({"id":"alex_smith","name":"Alex Smith","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        detect(root2.path(), "20260106", "Jordan Rivera");
        detect(root2.path(), "20260107", "Jordan Rivera");

        let prepared2 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context2 = ExecutionContext {
            journal: root2.path().to_path_buf(),
        };
        let packet2 = crate::daily_prepare::freeze(prepared2, &context2).unwrap();
        let (prepared2, _) = crate::daily_prepare::thaw(&packet2).unwrap();

        let actions2 =
            prepare_publication(root2.path(), &output1, "work", "20260108", &prepared2).unwrap();
        assert!(
            !actions2
                .iter()
                .any(|a| matches!(a, crate::writers::PreparedDailyAction::Identity { .. }))
        );
        assert!(
            solstone_core_entity::read_entity_identity(root2.path(), "jordan_rivera")
                .unwrap()
                .is_none()
        );

        // 3. An already-applied grant, published again, adds no history event and stays principal
        let root3 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root3.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root3.path().join("config")).unwrap();
        fs::write(
            root3.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        detect(root3.path(), "20260106", "Jordan Rivera");
        detect(root3.path(), "20260107", "Jordan Rivera");

        let prepared3 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context3 = ExecutionContext {
            journal: root3.path().to_path_buf(),
        };
        let packet3 = crate::daily_prepare::freeze(prepared3, &context3).unwrap();
        let (prepared3, _) = crate::daily_prepare::thaw(&packet3).unwrap();

        let actions3 =
            prepare_publication(root3.path(), &output1, "work", "20260108", &prepared3).unwrap();
        let identity_change3 = actions3
            .iter()
            .find_map(|a| match a {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    Some(change.clone())
                }
                _ => None,
            })
            .unwrap();
        solstone_core_entity::publish_identity_change(
            root3.path(),
            &identity_change3,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let c1 = history_count(root3.path(), "jordan_rivera");
        solstone_core_entity::publish_identity_change(
            root3.path(),
            &identity_change3,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let c2 = history_count(root3.path(), "jordan_rivera");
        assert_eq!(c1, c2);
        let j3 = solstone_core_entity::read_entity_identity(root3.path(), "jordan_rivera")
            .unwrap()
            .unwrap();
        assert_eq!(j3.value().get("is_principal"), Some(&Value::Bool(true)));
    }

    #[test]
    fn an_unapplied_grant_refuses_unreadable_settings_and_applied_actions_replay() {
        use crate::{ExecutionContext, PreparedTalent};
        use serde_json::json;

        // 1. Prepare grant while settings valid, replace with not-json, publish fails
        let root1 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root1.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root1.path().join("config")).unwrap();
        fs::write(
            root1.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        detect(root1.path(), "20260106", "Jordan Rivera");
        detect(root1.path(), "20260107", "Jordan Rivera");

        let prepared1 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context1 = ExecutionContext {
            journal: root1.path().to_path_buf(),
        };
        let packet1 = crate::daily_prepare::freeze(prepared1, &context1).unwrap();
        let (prepared1, _) = crate::daily_prepare::thaw(&packet1).unwrap();

        let output1 = json!({
            "promotions": [{
                "name": "Jordan Rivera",
                "description": "Owner.",
                "promote": true,
                "aliases": []
            }],
            "merges": []
        })
        .to_string();

        let actions1 =
            prepare_publication(root1.path(), &output1, "work", "20260108", &prepared1).unwrap();
        let identity_change1 = actions1
            .iter()
            .find_map(|a| match a {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    Some(change.clone())
                }
                _ => None,
            })
            .unwrap();

        fs::write(root1.path().join("config/journal.json"), b"not-json").unwrap();

        let mut started1 = false;
        let err1 = solstone_core_entity::publish_identity_change(
            root1.path(),
            &identity_change1,
            true,
            || {
                started1 = true;
                Ok(())
            },
            || Ok(()),
        )
        .unwrap_err();
        assert!(matches!(
            err1,
            solstone_core_entity::ReviewOwnerError::Failed { .. }
        ));
        assert!(!started1);
        assert!(
            !root1
                .path()
                .join("entities/jordan_rivera/entity.json")
                .exists()
        );
        assert_eq!(history_count(root1.path(), "jordan_rivera"), 0);

        // 2. Readable config with no owner names, and missing settings file
        let root_no_names = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_no_names.path(), "work", "Work", "", "", "", None)
            .unwrap();
        fs::create_dir_all(root_no_names.path().join("config")).unwrap();
        fs::write(
            root_no_names.path().join("config/journal.json"),
            r#"{"identity":{}}"#,
        )
        .unwrap();
        let promo_no_names = solstone_core_facets::prepare_review_promotion(
            root_no_names.path(),
            "work",
            "Person",
            "Jordan Rivera",
            "Desc",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        let change_no_names = promo_no_names.identity.unwrap();
        assert_ne!(
            change_no_names.after.get("is_principal"),
            Some(&Value::Bool(true))
        );
        solstone_core_entity::publish_identity_change(
            root_no_names.path(),
            &change_no_names,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        let root_missing = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_missing.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let promo_missing = solstone_core_facets::prepare_review_promotion(
            root_missing.path(),
            "work",
            "Person",
            "Jordan Rivera",
            "Desc",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        let change_missing = promo_missing.identity.unwrap();
        assert_ne!(
            change_missing.after.get("is_principal"),
            Some(&Value::Bool(true))
        );
        solstone_core_entity::publish_identity_change(
            root_missing.path(),
            &change_missing,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        // 3. After successful grant, replay with changed name, and separately corrupt file
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root2.path().join("config")).unwrap();
        fs::write(
            root2.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        detect(root2.path(), "20260106", "Jordan Rivera");
        detect(root2.path(), "20260107", "Jordan Rivera");

        let prepared2 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context2 = ExecutionContext {
            journal: root2.path().to_path_buf(),
        };
        let packet2 = crate::daily_prepare::freeze(prepared2, &context2).unwrap();
        let (prepared2, _) = crate::daily_prepare::thaw(&packet2).unwrap();

        let actions2 =
            prepare_publication(root2.path(), &output1, "work", "20260108", &prepared2).unwrap();
        let identity_change2 = actions2
            .iter()
            .find_map(|a| match a {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    Some(change.clone())
                }
                _ => None,
            })
            .unwrap();
        solstone_core_entity::publish_identity_change(
            root2.path(),
            &identity_change2,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        let count_before = history_count(root2.path(), "jordan_rivera");

        fs::write(
            root2.path().join("config/journal.json"),
            r#"{"identity":{"name":"Someone Else"}}"#,
        )
        .unwrap();
        solstone_core_entity::publish_identity_change(
            root2.path(),
            &identity_change2,
            false,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(history_count(root2.path(), "jordan_rivera"), count_before);

        fs::write(root2.path().join("config/journal.json"), b"not-json").unwrap();
        solstone_core_entity::publish_identity_change(
            root2.path(),
            &identity_change2,
            false,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(history_count(root2.path(), "jordan_rivera"), count_before);

        let j2 = solstone_core_entity::read_entity_identity(root2.path(), "jordan_rivera")
            .unwrap()
            .unwrap();
        assert_eq!(j2.value().get("is_principal"), Some(&Value::Bool(true)));

        // 4. Principal-preserving alias: name matches owner, alias action has is_principal on both sides
        let root3 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root3.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root3.path().join("config")).unwrap();
        fs::write(
            root3.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        detect(root3.path(), "20260106", "Jordan Rivera");
        detect(root3.path(), "20260107", "Jordan Rivera");

        let prepared3 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260108",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context3 = ExecutionContext {
            journal: root3.path().to_path_buf(),
        };
        let packet3 = crate::daily_prepare::freeze(prepared3, &context3).unwrap();
        let (prepared3, _) = crate::daily_prepare::thaw(&packet3).unwrap();

        let output_alias = json!({
            "promotions": [{
                "name": "Jordan Rivera",
                "description": "Owner with alias.",
                "promote": true,
                "aliases": ["Skipper"]
            }],
            "merges": []
        })
        .to_string();

        let actions3 =
            prepare_publication(root3.path(), &output_alias, "work", "20260108", &prepared3)
                .unwrap();
        let mut id_act = None;
        let mut att_act = None;
        let mut ali_act = None;
        for a in actions3 {
            match a {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    id_act = Some(change)
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    att_act = Some(change)
                }
                crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                    ali_act = Some(change)
                }
                _ => {}
            }
        }
        let id_act = id_act.unwrap();
        let att_act = att_act.unwrap();
        let ali_act = ali_act.unwrap();

        assert_eq!(
            ali_act.before.as_ref().unwrap().get("is_principal"),
            Some(&Value::Bool(true))
        );
        assert_eq!(ali_act.after.get("is_principal"), Some(&Value::Bool(true)));

        solstone_core_entity::publish_identity_change(
            root3.path(),
            &id_act,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        solstone_core_facets::publish_review_attachment(
            root3.path(),
            &att_act,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        fs::write(root3.path().join("config/journal.json"), b"not-json").unwrap();

        solstone_core_facets::publish_review_aliases(
            root3.path(),
            "work",
            &ali_act,
            true,
            || Ok(()),
            || Ok(()),
        )
        .unwrap();

        let j3 = solstone_core_entity::read_entity_identity(root3.path(), "jordan_rivera")
            .unwrap()
            .unwrap();
        assert_eq!(j3.value().get("is_principal"), Some(&Value::Bool(true)));
        assert_eq!(j3.value()["aka"], json!(["Skipper"]));
    }

    #[test]
    fn review_does_not_grant_principal_outside_a_new_matching_person() {
        use crate::JournalOwner;
        use serde_json::json;

        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();

        // 1. Company whose name is configured owner
        let promo_co = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Company",
            "Jordan Rivera",
            "A company.",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        assert_ne!(
            promo_co
                .identity
                .as_ref()
                .unwrap()
                .after
                .get("is_principal"),
            Some(&Value::Bool(true))
        );

        // 2. Person whose name does not match
        let promo_diff = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Sam Lee",
            "A coworker.",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        assert_ne!(
            promo_diff
                .identity
                .as_ref()
                .unwrap()
                .after
                .get("is_principal"),
            Some(&Value::Bool(true))
        );

        // 3. Person named Sam Lee with model aliases ["Jordan Rivera"]
        let promo_alias = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Sam Lee",
            "A coworker.",
            &["Jordan Rivera".into()],
            false,
            &Default::default(),
        )
        .unwrap();
        assert_ne!(
            promo_alias
                .identity
                .as_ref()
                .unwrap()
                .after
                .get("is_principal"),
            Some(&Value::Bool(true))
        );

        // 4. An existing principal stays the only principal when owner-name person is created
        solstone_core_entity::save_entity_identity(
            root.path(),
            "taylor_green",
            &json!({"id":"taylor_green","name":"Taylor Green","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        let promo_existing_p = solstone_core_facets::prepare_review_promotion(
            root.path(),
            "work",
            "Person",
            "Jordan Rivera",
            "Owner candidate.",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        assert_ne!(
            promo_existing_p
                .identity
                .as_ref()
                .unwrap()
                .after
                .get("is_principal"),
            Some(&Value::Bool(true))
        );

        // 5. An existing unmarked person with owner name is not selected/merged; promotion does not add flag
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root2.path().join("config")).unwrap();
        fs::write(
            root2.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root2.path(),
            "jordan_rivera",
            &json!({"id":"jordan_rivera","name":"Jordan Rivera","type":"Person"}),
            None,
        )
        .unwrap();
        let promo_unmarked = solstone_core_facets::prepare_review_promotion(
            root2.path(),
            "work",
            "Person",
            "Jordan Rivera",
            "Adopting existing.",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        assert!(promo_unmarked.identity.is_none());
        let j2 = solstone_core_entity::read_entity_identity(root2.path(), "jordan_rivera")
            .unwrap()
            .unwrap();
        assert_ne!(j2.value().get("is_principal"), Some(&Value::Bool(true)));

        // 6. Two pre-existing principals are not rewritten. The new owner-name person is unmarked. JournalOwner.id is None
        let root3 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root3.path(), "work", "Work", "", "", "", None).unwrap();
        fs::create_dir_all(root3.path().join("config")).unwrap();
        fs::write(
            root3.path().join("config/journal.json"),
            r#"{"identity":{"name":"Jordan Rivera"}}"#,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root3.path(),
            "p1",
            &json!({"id":"p1","name":"P1","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root3.path(),
            "p2",
            &json!({"id":"p2","name":"P2","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        let promo_two_p = solstone_core_facets::prepare_review_promotion(
            root3.path(),
            "work",
            "Person",
            "Jordan Rivera",
            "New person.",
            &[],
            false,
            &Default::default(),
        )
        .unwrap();
        assert_ne!(
            promo_two_p
                .identity
                .as_ref()
                .unwrap()
                .after
                .get("is_principal"),
            Some(&Value::Bool(true))
        );
        let owner3 = JournalOwner::load(root3.path()).unwrap();
        assert!(owner3.id.is_none());
    }

    #[test]
    fn review_never_promotes_me_myself_i_and_strips_owner_pronoun_aliases() {
        use crate::{ExecutionContext, PreparedTalent};
        use serde_json::json;

        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        // No principal yet: only "Me", "Myself", "I" recurring across 3 days must never
        // surface as standalone candidates or become the owner's display name.
        for day in ["20260401", "20260402", "20260403"] {
            let path = root
                .path()
                .join(format!("facets/work/entities/{day}.jsonl"));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(
                path,
                "{\"name\":\"Me\",\"type\":\"Person\",\"description\":\"Sent a message.\"}\n\
                 {\"name\":\"Myself\",\"type\":\"Person\",\"description\":\"Took a note.\"}\n\
                 {\"name\":\"I\",\"type\":\"Person\",\"description\":\"Spoke.\"}\n\
                 {\"name\":\"Alice Rivera\",\"type\":\"Person\",\"description\":\"Design collaborator.\"}\n",
            )
            .unwrap();
        }
        let inputs = build_review_inputs(root.path(), "work", "20260403").unwrap();
        let names = inputs
            .eligible
            .iter()
            .filter_map(|item| item.get("name").and_then(Value::as_str))
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["Alice Rivera"]);

        // Promoting Alice Rivera with ["Me", "You", "Myself", "I", "Ally"] strips owner
        // self-pronouns from aka while keeping real aliases.
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "day": "20260403",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
        let output = json!({
            "promotions": [{
                "name": "Alice Rivera",
                "promote": true,
                "description": "Design collaborator on work projects.",
                "aliases": ["Me", "You", "Myself", "I", "Ally"]
            }],
            "merges": []
        })
        .to_string();
        let actions =
            prepare_publication(root.path(), &output, "work", "20260403", &prepared).unwrap();
        for action in actions {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        root.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        root.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                    solstone_core_facets::publish_review_aliases(
                        root.path(),
                        "work",
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }
        let saved = solstone_core_entity::read_entity_identity(root.path(), "alice_rivera")
            .unwrap()
            .unwrap();
        let aka = saved
            .value()
            .get("aka")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        assert_eq!(aka, vec!["Ally"]);
    }

    #[test]
    fn daily_review_asks_about_no_pair_kept_separate_in_any_store() {
        for store in solstone_core_entity::test_refusals::REFUSAL_STORES {
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            let people = [
                ("alex_lee", "Alex Lee"),
                ("alex_chen_lee", "Alex Chen Lee"),
                ("sam_patel", "Sam Patel"),
                ("sam_ray_patel", "Sam Ray Patel"),
            ];
            for (id, name) in people {
                solstone_core_entity::save_entity_identity(
                    root.path(),
                    id,
                    &serde_json::json!({"id":id,"name":name,"type":"Person"}),
                    None,
                )
                .unwrap();
            }
            for day in ["20260401", "20260402"] {
                detect_typed(root.path(), day, &people.map(|(_, name)| (name, "Person")));
            }
            let asked = || {
                let mut asked: Vec<_> = build_review_inputs(root.path(), "work", "20260403")
                    .unwrap()
                    .hints
                    .iter()
                    .map(|(one, _)| one.split(' ').next().unwrap().to_owned())
                    .collect();
                asked.sort();
                asked
            };
            assert_eq!(asked(), ["Alex", "Sam"]);
            solstone_core_entity::test_refusals::keep_separate_in(
                root.path(),
                store,
                "alex_lee",
                "alex_chen_lee",
            );
            assert_eq!(asked(), ["Sam"], "{store}");
        }
    }

    #[test]
    fn daily_review_carries_entity_dismissals_across_confirmed_merges() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for (id, name) in [
            ("alex_chen", "Alex Chen"),
            ("alex_chen_lee", "Alex Chen Lee"),
            ("alex_lee", "Alex Lee"),
            ("sam_patel", "Sam Patel"),
            ("sam_ray_patel", "Sam Ray Patel"),
        ] {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &serde_json::json!({"id":id,"name":name,"type":"Person"}),
                None,
            )
            .unwrap();
        }
        solstone_core_entity::record_merge_candidate(
            root.path(),
            "work",
            "20260401",
            "Alex Chen",
            "alex_chen",
            "Alex Lee",
            "alex_lee",
            "synthetic",
            None,
            None,
            None,
        )
        .unwrap();
        solstone_core_entity::dismiss_merge_candidate(root.path(), "work", "alex_chen", "alex_lee")
            .unwrap();
        // Detected names over recent days include the carried-refusal pair AND a positive control pair.
        let det_dir = root.path().join("facets/work/entities");
        fs::create_dir_all(&det_dir).unwrap();
        for day in ["20260401", "20260402"] {
            fs::write(
                det_dir.join(format!("{day}.jsonl")),
                concat!(
                    "{\"name\":\"Alex Chen Lee\",\"type\":\"Person\",\"description\":\"met\"}\n",
                    "{\"name\":\"Alex Lee\",\"type\":\"Person\",\"description\":\"met\"}\n",
                    "{\"name\":\"Sam Patel\",\"type\":\"Person\",\"description\":\"met\"}\n",
                    "{\"name\":\"Sam Ray Patel\",\"type\":\"Person\",\"description\":\"met\"}\n",
                ),
            )
            .unwrap();
        }
        // Freeze a real prepared packet BEFORE the merge so its hints genuinely contain (Alex Chen Lee, Alex Lee).
        let pre_merge_prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260403",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = crate::ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(pre_merge_prepared, &context).unwrap();
        let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();

        let encoder = solstone_core_entity::EncoderIdentity {
            id: "unresolved".into(),
            sha256: "0".repeat(64),
            width: 256,
        };
        solstone_core_entity::commit_entity_merge(
            root.path(),
            "alex_chen",
            "alex_chen_lee",
            solstone_core_entity::EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &encoder,
        )
        .unwrap();

        let inputs = build_review_inputs(root.path(), "work", "20260403").unwrap();
        assert!(
            !inputs.hints.iter().any(|(a, b)| {
                (a == "Alex Chen Lee" && b == "Alex Lee")
                    || (a == "Alex Lee" && b == "Alex Chen Lee")
            }),
            "carried dismissal should drop (Alex Chen Lee, Alex Lee) hint: {:?}",
            inputs.hints
        );
        assert!(
            inputs.hints.iter().any(|(a, b)| {
                (a == "Sam Patel" && b == "Sam Ray Patel")
                    || (a == "Sam Ray Patel" && b == "Sam Patel")
            }),
            "positive control pair must remain in hints: {:?}",
            inputs.hints
        );

        let output = serde_json::json!({
            "promotions": [],
            "merges": [{
                "source": "Alex Lee",
                "canonical": "Alex Chen Lee",
                "evidence": "synthetic",
            }],
        })
        .to_string();
        let actions =
            prepare_publication(root.path(), &output, "work", "20260403", &prepared).unwrap();
        assert!(
            !actions.iter().any(|action| matches!(
                action,
                crate::writers::PreparedDailyAction::MergeProposals { .. }
            )),
            "carried dismissal must emit no MergeProposals action"
        );
        let outcome_bytes = actions
            .iter()
            .find_map(|action| match action {
                crate::writers::PreparedDailyAction::Output { after, .. } => Some(after),
                _ => None,
            })
            .expect("outcome action");
        let outcome: Value = serde_json::from_slice(outcome_bytes).unwrap();
        assert_eq!(outcome["merges"], 0);
        assert_eq!(outcome["skipped"], 1);

        // apply_result_cancellable also skips recording any open merge candidate, including when
        // one side is an unsaved recurring candidate that select_review_inputs keeps in hints
        // (falsifying apply_result_cancellable's own confirmed-merge guard independently).
        let apply_root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(apply_root.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for (id, name) in [
            ("alex_chen", "Alex Chen"),
            ("alex_chen_lee", "Alex Chen Lee"),
        ] {
            solstone_core_entity::save_entity_identity(
                apply_root.path(),
                id,
                &serde_json::json!({"id":id,"name":name,"type":"Person"}),
                None,
            )
            .unwrap();
        }
        solstone_core_entity::record_merge_candidate(
            apply_root.path(),
            "home",
            "20260401",
            "Alex Chen",
            "alex_chen",
            "Alex Lee",
            "alex_lee",
            "synthetic",
            None,
            None,
            None,
        )
        .unwrap();
        solstone_core_entity::dismiss_merge_candidate(
            apply_root.path(),
            "home",
            "alex_chen",
            "alex_lee",
        )
        .unwrap();
        solstone_core_entity::commit_entity_merge(
            apply_root.path(),
            "alex_chen",
            "alex_chen_lee",
            solstone_core_entity::EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &encoder,
        )
        .unwrap();
        let apply_det_dir = apply_root.path().join("facets/work/entities");
        fs::create_dir_all(&apply_det_dir).unwrap();
        for day in ["20260401", "20260402"] {
            fs::write(
                apply_det_dir.join(format!("{day}.jsonl")),
                concat!(
                    "{\"name\":\"Alex Chen Lee\",\"type\":\"Person\",\"description\":\"met\"}\n",
                    "{\"name\":\"Alex Lee\",\"type\":\"Person\",\"description\":\"met\"}\n",
                ),
            )
            .unwrap();
        }
        // Alex Lee is unsaved (recurring eligible candidate), so build_review_inputs keeps the hint.
        let apply_inputs = build_review_inputs(apply_root.path(), "work", "20260403").unwrap();
        assert!(
            apply_inputs.hints.iter().any(|(a, b)| {
                (a == "Alex Chen Lee" && b == "Alex Lee")
                    || (a == "Alex Lee" && b == "Alex Chen Lee")
            }),
            "unsaved recurring candidate must remain in hints so apply_result's own guard is tested"
        );
        apply_result(apply_root.path(), &output, "work", "20260403").unwrap();
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(
                apply_root
                    .path()
                    .join("facets/work/entities/20260403_review_outcome.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert!(outcome["error"].is_null(), "{outcome}");
        assert_eq!(outcome["merges"], 0, "{outcome}");
        assert_eq!(outcome["skipped"], 1, "{outcome}");
        assert!(
            solstone_core_entity::load_merge_candidates(
                apply_root.path(),
                Some("work"),
                Some("open"),
            )
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    fn polite_person_variants_bucket_under_bare_name_and_promote_same_slug_neighbors_cleanly() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();

        // Day 1 bare, Day 2 polite (verify bare name wins over later polite spelling, and detection rows stay distinct).
        detect_typed(
            root.path(),
            "20260108",
            &[
                ("田中", "Person"),
                ("김서연", "Person"),
                ("杉本", "Person"),
                ("山本", "Person"),
            ],
        );
        detect_typed(
            root.path(),
            "20260109",
            &[
                ("田中さん", "Person"),
                ("田中様", "Person"),
                ("김서연님", "Person"),
                ("杉本さん", "Person"),
                ("山本", "Person"),
            ],
        );

        let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
        let names: Vec<&str> = inputs
            .eligible
            .iter()
            .filter_map(|item| item["name"].as_str())
            .collect();
        assert_eq!(names, vec!["山本", "杉本", "田中", "김서연"]);
        assert!(
            inputs.hints.is_empty(),
            "polite-bucketed window must emit zero self-hints: {:?}",
            inputs.hints
        );

        // Detection rows on disk kept their distinct written spellings.
        let day2 =
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260109").unwrap();
        let day2_names: BTreeSet<&str> =
            day2.iter().filter_map(|row| row["name"].as_str()).collect();
        assert!(day2_names.contains("田中さん"));
        assert!(day2_names.contains("田中様"));
        assert!(day2_names.contains("杉本さん"));

        // Promote both 杉本 and 山本 (both slug "shan_ben") through build -> prepare_publication -> publish.
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260110",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let context = ExecutionContext {
            journal: root.path().to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
        let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
        let output = serde_json::json!({
            "promotions": [
                {"name": "杉本", "promote": true, "description": "Colleague Sugimoto.", "aliases": ["杉本さん"]},
                {"name": "山本", "promote": true, "description": "Colleague Yamamoto.", "aliases": []}
            ],
            "merges": []
        })
        .to_string();
        let actions =
            prepare_publication(root.path(), &output, "work", "20260110", &prepared).unwrap();
        for action in actions {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        root.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        root.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                    solstone_core_facets::publish_review_aliases(
                        root.path(),
                        "work",
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }
        let shan_ben = solstone_core_entity::read_entity_identity(root.path(), "shan_ben")
            .unwrap()
            .unwrap();
        let shan_ben_2 = solstone_core_entity::read_entity_identity(root.path(), "shan_ben_2")
            .unwrap()
            .unwrap();
        assert_eq!(shan_ben.value()["name"], "杉本");
        assert_eq!(shan_ben_2.value()["name"], "山本");

        // Verify apply_result_cancellable promotes both cleanly as well.
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        detect_typed(
            root2.path(),
            "20260108",
            &[("杉本", "Person"), ("山本", "Person")],
        );
        detect_typed(
            root2.path(),
            "20260109",
            &[("杉本さん", "Person"), ("山本", "Person")],
        );
        apply_result(root2.path(), &output, "work", "20260110").unwrap();
        let s1 = solstone_core_entity::read_entity_identity(root2.path(), "shan_ben")
            .unwrap()
            .unwrap();
        let s2 = solstone_core_entity::read_entity_identity(root2.path(), "shan_ben_2")
            .unwrap()
            .unwrap();
        assert_eq!(s1.value()["name"], "杉本");
        assert_eq!(s2.value()["name"], "山本");
    }

    #[test]
    fn older_detections_are_readable_but_not_promoted() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        for day in 4..=9 {
            detect_typed(
                root.path(),
                &format!("202601{day:02}"),
                &[("Atlas", "Organization"), ("Cedar", "Company")],
            );
        }
        let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
        assert_eq!(inputs.eligible.len(), 1);
        assert_eq!(inputs.eligible[0]["name"], "Cedar");
        assert_eq!(
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260109")
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn saved_company_does_not_suppress_polite_person_or_emit_cross_type_hint() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        save(root.path(), "田中", "Company");
        let link = root.path().join("facets/work/entities/tian_zhong");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
        )
        .unwrap();
        detect_typed(root.path(), "20260108", &[("田中さん", "Person")]);
        detect_typed(root.path(), "20260109", &[("田中さん", "Person")]);
        let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
        assert_eq!(inputs.eligible.len(), 1);
        assert_eq!(inputs.eligible[0]["name"], "田中さん");
        assert_eq!(inputs.eligible[0]["type"], "Person");

        // Unsaved Company("田中") + Person("田中さん") in one window emits zero cross-type hints.
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        for day in ["20260107", "20260108", "20260109"] {
            detect_typed(
                root2.path(),
                day,
                &[("田中", "Company"), ("田中さん", "Person")],
            );
        }
        let inputs2 = build_review_inputs(root2.path(), "work", "20260110").unwrap();
        assert_eq!(inputs2.eligible.len(), 2, "eligible={:?}", inputs2.eligible);
        assert!(inputs2.hints.is_empty(), "hints={:?}", inputs2.hints);

        // Attached principal "김민수" with colliding colleague "김민수 과장" must not suppress "김민수님".
        let root3 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root3.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root3.path(),
            "gim_min_su",
            &serde_json::json!({
                "id": "gim_min_su",
                "name": "김민수",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        let link3 = root3.path().join("facets/work/entities/gim_min_su");
        fs::create_dir_all(&link3).unwrap();
        fs::write(
            link3.join("entity.json"),
            serde_json::json!({"entity_id": "gim_min_su"}).to_string(),
        )
        .unwrap();
        save(root3.path(), "김민수 과장", "Person");
        for day in ["20260108", "20260109"] {
            detect_typed(root3.path(), day, &[("김민수님", "Person")]);
        }
        let inputs3 = build_review_inputs(root3.path(), "work", "20260110").unwrap();
        assert_eq!(inputs3.eligible.len(), 1, "eligible={:?}", inputs3.eligible);
        assert_eq!(inputs3.eligible[0]["name"], "김민수님");
    }

    #[test]
    fn layer_b_person_title_hints_respect_types_and_whole_journal_title_conflicts() {
        // 1. Clean Person bare + role title stay separate buckets and emit hints.
        let root_ok = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_ok.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for day in ["20260108", "20260109"] {
            detect_typed(
                root_ok.path(),
                day,
                &[
                    ("田中", "Person"),
                    ("田中部長", "Person"),
                    ("김서연", "Person"),
                    ("김서연 과장님", "Person"),
                ],
            );
        }
        let ok = build_review_inputs(root_ok.path(), "work", "20260110").unwrap();
        assert_eq!(ok.eligible.len(), 4);
        assert!(
            ok.hints
                .contains(&("田中".to_owned(), "田中部長".to_owned())),
            "hints={:?}",
            ok.hints
        );
        assert!(
            ok.hints
                .contains(&("김서연".to_owned(), "김서연 과장님".to_owned())),
            "hints={:?}",
            ok.hints
        );

        // 2. Cross-type Company/CEO and conflicting near-spelling titles emit zero hints.
        let root_block = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_block.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for day in ["20260107", "20260108", "20260109"] {
            detect_typed(
                root_block.path(),
                day,
                &[
                    ("トヨタ", "Company"),
                    ("トヨタ社長", "Person"),
                    ("네이버", "Company"),
                    ("네이버 대표님", "Person"),
                    ("김민수 부장님", "Person"),
                    ("김민수 본부장님", "Person"),
                    ("김민수 부사장님", "Person"),
                    ("김민수 사장님", "Person"),
                    ("長谷川副部長", "Person"),
                    ("長谷川部長", "Person"),
                    ("長谷川社長様", "Person"),
                    ("長谷川副社長様", "Person"),
                    ("田中太郎社長", "Person"),
                    ("田中太郎副社長", "Person"),
                ],
            );
        }
        let blocked = build_review_inputs(root_block.path(), "work", "20260110").unwrap();
        assert!(blocked.hints.is_empty(), "hints={:?}", blocked.hints);

        // 3. 3-way conflicting-title triangle in window emits zero hints.
        let root_tri = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_tri.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for day in ["20260108", "20260109"] {
            detect_typed(
                root_tri.path(),
                day,
                &[
                    ("田中", "Person"),
                    ("田中部長", "Person"),
                    ("田中課長", "Person"),
                ],
            );
        }
        let tri = build_review_inputs(root_tri.path(), "work", "20260110").unwrap();
        assert!(tri.hints.is_empty(), "hints={:?}", tri.hints);

        // 4. Whole-journal conflict: saved 田中部長 elsewhere blocks window 田中 + 田中課長 hint.
        let root_cross = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_cross.path(), "work", "Work", "", "", "", None)
            .unwrap();
        save(root_cross.path(), "田中部長", "Person");
        for day in ["20260108", "20260109"] {
            detect_typed(
                root_cross.path(),
                day,
                &[("田中", "Person"), ("田中課長", "Person")],
            );
        }
        let cross = build_review_inputs(root_cross.path(), "work", "20260110").unwrap();
        assert!(cross.hints.is_empty(), "hints={:?}", cross.hints);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn identity_traps_different_pairs_add_zero_new_merges() {
        let traps = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/entity_identity_traps.jsonl"
        ));
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let days = ["20260108", "20260109"];
        let input = |name: &str| solstone_core_facets::DetectedEntityInput {
            entity_type: "Person".to_owned(),
            name: name.to_owned(),
            description: format!("note about {name}"),
        };
        let (mut different_pairs, mut review_joined, mut confident_matched, mut name_matched) =
            (0usize, 0usize, 0usize, 0usize);
        for line in traps.lines() {
            let trap: Value = serde_json::from_str(line).unwrap();
            if trap["reading"].as_str().unwrap() != "different" {
                continue;
            }
            different_pairs += 1;
            let (a, b) = (trap["a"].as_str().unwrap(), trap["b"].as_str().unwrap());
            for day in days {
                let path = root
                    .path()
                    .join(format!("facets/work/entities/{day}.jsonl"));
                if path.exists() {
                    std::fs::remove_file(path).unwrap();
                }
                solstone_core_facets::upsert_detection_segment(
                    root.path(),
                    "work",
                    day,
                    "090000_300",
                    &[input(a), input(b)],
                )
                .unwrap();
            }
            let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
            if inputs.eligible.len() == 1 {
                review_joined += 1;
            }
            let cand_a = [solstone_core_entity_matching::EntityNameCandidate {
                id: Some(solstone_core_entity_matching::entity_slug(a)),
                name: a.to_owned(),
                aka: vec![],
                emails: vec![],
            }];
            let cand_b = [solstone_core_entity_matching::EntityNameCandidate {
                id: Some(solstone_core_entity_matching::entity_slug(b)),
                name: b.to_owned(),
                aka: vec![],
                emails: vec![],
            }];
            let person_meta = [solstone_core_entity_matching::PoliteCandidateMeta::person(
                false,
            )];
            let confident_ab = matches!(
                solstone_core_entity_matching::ConfidentMatcher::with_polite_guards(
                    &cand_a,
                    &person_meta
                )
                .outcome(b),
                Some(solstone_core_entity_matching::EntityNameMatchOutcome::Matched { .. })
            );
            let confident_ba = matches!(
                solstone_core_entity_matching::ConfidentMatcher::with_polite_guards(
                    &cand_b,
                    &person_meta
                )
                .outcome(a),
                Some(solstone_core_entity_matching::EntityNameMatchOutcome::Matched { .. })
            );
            if confident_ab || confident_ba {
                confident_matched += 1;
            }
            let name_ab = solstone_core_entity_matching::find_matching_entity_with_polite(
                b,
                &cand_a,
                &person_meta,
                90.0,
            )
            .is_some();
            let name_ba = solstone_core_entity_matching::find_matching_entity_with_polite(
                a,
                &cand_b,
                &person_meta,
                90.0,
            )
            .is_some();
            if name_ab || name_ba {
                name_matched += 1;
            }
        }
        eprintln!(
            "different-pair safety: pairs={different_pairs} review_joined={review_joined} \
             confident_matched={confident_matched} name_matched={name_matched}"
        );
        assert_eq!(different_pairs, 553);
        // Exact upper bounds measured on unmodified baseline: zero new merges across all 553 pairs.
        assert!(review_joined <= 257, "{review_joined}");
        assert!(confident_matched <= 257, "{confident_matched}");
        assert!(name_matched <= 341, "{name_matched}");
    }

    #[test]
    fn first_principal_promotion_from_polite_owner_variants_uses_bare_configured_name() {
        for (configured_name, detections, expected_name, expected_id, polite_probe) in [
            (
                "田中",
                vec![("田中", "Person"), ("田中さん", "Person")],
                "田中",
                "tian_zhong",
                "田中さん",
            ),
            (
                "田中",
                vec![("田中さん", "Person")],
                "田中",
                "tian_zhong",
                "田中さん",
            ),
            (
                "田中 太郎",
                vec![("田中", "Person"), ("田中 太郎さん", "Person")],
                "田中 太郎",
                "tian_zhong_tai_lang",
                "田中 太郎さん",
            ),
            (
                "渡辺さん",
                vec![("渡辺", "Person"), ("渡辺様", "Person")],
                "渡辺さん",
                "du_bian_san",
                "渡辺",
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            fs::create_dir_all(root.path().join("config")).unwrap();
            fs::write(
                root.path().join("config/journal.json"),
                serde_json::json!({"identity": {"name": configured_name}}).to_string(),
            )
            .unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            for day in ["20260108", "20260109"] {
                detect_typed(root.path(), day, &detections);
            }
            let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
            assert_eq!(inputs.eligible.len(), 1, "detections={detections:?}");
            assert_eq!(
                inputs.eligible[0]["name"].as_str(),
                Some(expected_name),
                "detections={detections:?}"
            );

            let prepared = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                serde_json::json!({
                    "day": "20260110",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let context = ExecutionContext {
                journal: root.path().to_path_buf(),
            };
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
            let output = serde_json::json!({
                "promotions": [{
                    "name": expected_name,
                    "promote": true,
                    "description": "Journal owner.",
                    "aliases": []
                }],
                "merges": []
            })
            .to_string();
            let actions =
                prepare_publication(root.path(), &output, "work", "20260110", &prepared).unwrap();
            for action in actions {
                match action {
                    crate::writers::PreparedDailyAction::Identity { change, .. } => {
                        solstone_core_entity::publish_identity_change(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    crate::writers::PreparedDailyAction::Attachment { change } => {
                        solstone_core_facets::publish_review_attachment(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    _ => {}
                }
            }
            let saved = solstone_core_entity::read_entity_identity(root.path(), expected_id)
                .unwrap()
                .unwrap();
            assert_eq!(saved.value()["name"], expected_name);
            assert_eq!(saved.value()["is_principal"], Value::Bool(true));
            let owner = crate::JournalOwner::load(root.path()).unwrap();
            assert_eq!(owner.actor(polite_probe), crate::NamedActor::Owner);
        }
    }

    #[test]
    fn cross_facet_same_slug_batch_promotion_succeeds_in_either_order() {
        for order in [["山本", "杉本"], ["杉本", "山本"]] {
            // Prepare + publish path.
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None)
                .unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            save(root.path(), "杉本", "Person");
            let home_link = root.path().join("facets/home/entities/shan_ben");
            fs::create_dir_all(&home_link).unwrap();
            fs::write(
                home_link.join("entity.json"),
                serde_json::json!({"entity_id": "shan_ben"}).to_string(),
            )
            .unwrap();
            detect_typed(
                root.path(),
                "20260108",
                &[("杉本", "Person"), ("山本", "Person")],
            );
            detect_typed(
                root.path(),
                "20260109",
                &[("杉本さん", "Person"), ("山本", "Person")],
            );

            let prepared = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                serde_json::json!({
                    "day": "20260110",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let context = ExecutionContext {
                journal: root.path().to_path_buf(),
            };
            let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
            let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
            let output = serde_json::json!({
                "promotions": order.map(|n| serde_json::json!({
                    "name": n,
                    "promote": true,
                    "description": format!("Colleague {n}."),
                    "aliases": []
                })),
                "merges": []
            })
            .to_string();
            let actions =
                prepare_publication(root.path(), &output, "work", "20260110", &prepared).unwrap();
            for action in actions {
                match action {
                    crate::writers::PreparedDailyAction::Identity { change, .. } => {
                        solstone_core_entity::publish_identity_change(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    crate::writers::PreparedDailyAction::Attachment { change } => {
                        solstone_core_facets::publish_review_attachment(
                            root.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    _ => {}
                }
            }
            let e1 = solstone_core_entity::read_entity_identity(root.path(), "shan_ben")
                .unwrap()
                .unwrap();
            let e2 = solstone_core_entity::read_entity_identity(root.path(), "shan_ben_2")
                .unwrap()
                .unwrap();
            assert_eq!(e1.value()["name"], "杉本", "order={order:?}");
            assert_eq!(e2.value()["name"], "山本", "order={order:?}");
            assert!(
                root.path()
                    .join("facets/work/entities/shan_ben/entity.json")
                    .is_file()
            );
            assert!(
                root.path()
                    .join("facets/work/entities/shan_ben_2/entity.json")
                    .is_file()
            );

            // apply_result path.
            let root2 = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root2.path(), "home", "Home", "", "", "", None)
                .unwrap();
            solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None)
                .unwrap();
            save(root2.path(), "杉本", "Person");
            let home_link2 = root2.path().join("facets/home/entities/shan_ben");
            fs::create_dir_all(&home_link2).unwrap();
            fs::write(
                home_link2.join("entity.json"),
                serde_json::json!({"entity_id": "shan_ben"}).to_string(),
            )
            .unwrap();
            detect_typed(
                root2.path(),
                "20260108",
                &[("杉本", "Person"), ("山本", "Person")],
            );
            detect_typed(
                root2.path(),
                "20260109",
                &[("杉本さん", "Person"), ("山本", "Person")],
            );
            apply_result(root2.path(), &output, "work", "20260110").unwrap();
            let a1 = solstone_core_entity::read_entity_identity(root2.path(), "shan_ben")
                .unwrap()
                .unwrap();
            let a2 = solstone_core_entity::read_entity_identity(root2.path(), "shan_ben_2")
                .unwrap()
                .unwrap();
            assert_eq!(a1.value()["name"], "杉本", "apply order={order:?}");
            assert_eq!(a2.value()["name"], "山本", "apply order={order:?}");
        }
    }

    /// What one name in `work` becomes when `home` already holds it as another
    /// type: the entities the journal has afterwards, and the one `work` uses.
    fn promoted_beside(
        saved: &[(&str, &str, &str)],
        name: &str,
        read_as: &str,
    ) -> (Vec<String>, Vec<String>) {
        let root = tempfile::tempdir().unwrap();
        for facet in ["home", "work"] {
            solstone_core_facets::create_facet(root.path(), facet, facet, "", "", "", None)
                .unwrap();
        }
        for (id, name, kind) in saved {
            solstone_core_entity::save_entity_identity(
                root.path(),
                id,
                &serde_json::json!({"id": id, "name": name, "type": kind}),
                None,
            )
            .unwrap();
            let link = root.path().join(format!("facets/home/entities/{id}"));
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": id}).to_string(),
            )
            .unwrap();
        }
        for day in ["20260105", "20260106", "20260107", "20260108", "20260109"] {
            detect_typed(root.path(), day, &[(name, read_as)]);
        }
        let output = serde_json::json!({
            "promotions": [{"name": name, "promote": true, "description": "Helps with the garden plans", "aliases": []}],
            "merges": []
        })
        .to_string();
        apply_result(root.path(), &output, "work", "20260110").unwrap();
        let folders = |path: &str| {
            let mut names: Vec<String> = fs::read_dir(root.path().join(path))
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .filter(|entry| entry.path().join("entity.json").is_file())
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        };
        (folders("entities"), folders("facets/work/entities"))
    }

    #[test]
    fn one_name_read_as_a_person_and_as_a_tool_or_project_stays_one_entity() {
        for (stored, read_as) in [
            ("Project", "Person"),
            ("Tool", "Person"),
            ("Person", "Project"),
            ("Person", "Tool"),
        ] {
            assert_eq!(
                promoted_beside(&[("tucker", "Tucker", stored)], "tucker", read_as),
                (vec!["tucker".to_owned()], vec!["tucker".to_owned()]),
                "{stored} read as {read_as}"
            );
        }
        // A person and a company can share a name.
        for (stored, read_as) in [("Company", "Person"), ("Person", "Company")] {
            assert_eq!(
                promoted_beside(&[("cooley", "Cooley", stored)], "Cooley", read_as),
                (
                    vec!["cooley".to_owned(), "cooley_2".to_owned()],
                    vec!["cooley_2".to_owned()]
                ),
                "{stored} read as {read_as}"
            );
        }
        // An entity already saved as the type the days name comes first.
        assert_eq!(
            promoted_beside(
                &[
                    ("tucker", "Tucker", "Project"),
                    ("tucker_2", "Tucker", "Person")
                ],
                "Tucker",
                "Person"
            )
            .1,
            ["tucker_2"]
        );
    }

    #[test]
    fn saved_polite_person_does_not_suppress_company_and_conflicting_aka_blocks_polite_hint() {
        // Saved Person("鈴木さん") must not suppress detected Company("鈴木").
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        save(root.path(), "鈴木さん", "Person");
        let link = root.path().join("facets/work/entities/ling_mu_san");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            serde_json::json!({"entity_id": "ling_mu_san"}).to_string(),
        )
        .unwrap();
        for day in ["20260107", "20260108", "20260109"] {
            detect_typed(root.path(), day, &[("鈴木", "Company")]);
        }
        let inputs = build_review_inputs(root.path(), "work", "20260110").unwrap();
        assert_eq!(inputs.eligible.len(), 1);
        assert_eq!(inputs.eligible[0]["name"], "鈴木");
        assert_eq!(inputs.eligible[0]["type"], "Company");

        // Saved conflicting-title aliases on 田中 / 田中さん block polite hints between them.
        let root2 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root2.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root2.path(),
            "tian_zhong",
            &serde_json::json!({
                "id": "tian_zhong",
                "name": "田中",
                "type": "Person",
                "aka": ["田中部長"]
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root2.path(),
            "tian_zhong_san",
            &serde_json::json!({
                "id": "tian_zhong_san",
                "name": "田中さん",
                "type": "Person",
                "aka": ["田中課長"]
            }),
            None,
        )
        .unwrap();
        for day in ["20260108", "20260109"] {
            detect_typed(
                root2.path(),
                day,
                &[("田中", "Person"), ("田中さん", "Person")],
            );
        }
        let inputs2 = build_review_inputs(root2.path(), "work", "20260110").unwrap();
        assert_eq!(inputs2.eligible.len(), 2, "eligible={:?}", inputs2.eligible);
        assert!(inputs2.hints.is_empty(), "hints={:?}", inputs2.hints);

        // Hidden/blocked Person("鈴木さん") must hide Person("鈴木") but NOT drop Company("鈴木")
        // from build_review_inputs.
        let root3 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root3.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root3.path(),
            "ling_mu_san",
            &serde_json::json!({
                "id": "ling_mu_san",
                "name": "鈴木さん",
                "type": "Person",
                "blocked": true
            }),
            None,
        )
        .unwrap();
        let link3 = root3.path().join("facets/work/entities/ling_mu_san");
        fs::create_dir_all(&link3).unwrap();
        fs::write(
            link3.join("entity.json"),
            serde_json::json!({"entity_id": "ling_mu_san", "detached": true, "detached_by": "hide"})
                .to_string(),
        )
        .unwrap();
        for day in ["20260107", "20260108", "20260109"] {
            detect_typed(
                root3.path(),
                day,
                &[("鈴木", "Person"), ("鈴木", "Company")],
            );
        }
        let inputs3 = build_review_inputs(root3.path(), "work", "20260110").unwrap();
        assert_eq!(inputs3.eligible.len(), 1, "eligible={:?}", inputs3.eligible);
        assert_eq!(inputs3.eligible[0]["name"], "鈴木");
        assert_eq!(inputs3.eligible[0]["type"], "Company");

        // Partial same-slug promotion: "杉本" already saved in another facet at entities/shan_ben,
        // both "杉本" and "山本" are eligible in work, model promotes ONLY "山本" (promote: false for "杉本").
        // "山本" must mint "shan_ben_2" rather than attaching existing "shan_ben" ("杉本").
        let root4 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root4.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root4.path(), "home", "Home", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root4.path(),
            "shan_ben",
            &serde_json::json!({
                "id": "shan_ben",
                "name": "杉本",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let home_link = root4.path().join("facets/home/entities/shan_ben");
        fs::create_dir_all(&home_link).unwrap();
        fs::write(
            home_link.join("entity.json"),
            serde_json::json!({"entity_id": "shan_ben"}).to_string(),
        )
        .unwrap();
        detect_typed(
            root4.path(),
            "20260108",
            &[("杉本", "Person"), ("山本", "Person")],
        );
        detect_typed(
            root4.path(),
            "20260109",
            &[("杉本さん", "Person"), ("山本", "Person")],
        );
        let inputs4 = build_review_inputs(root4.path(), "work", "20260110").unwrap();
        let eligible_names4: BTreeSet<&str> = inputs4
            .eligible
            .iter()
            .filter_map(|e| e["name"].as_str())
            .collect();
        assert_eq!(eligible_names4, BTreeSet::from(["山本", "杉本"]));
        let result4 = serde_json::json!({
            "promotions": [
                { "name": "杉本", "promote": false, "description": "", "aliases": [] },
                { "name": "山本", "promote": true, "description": "Client lead", "aliases": [] }
            ],
            "merges": []
        })
        .to_string();
        let prepared4 = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260110",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let ctx4 = ExecutionContext {
            journal: root4.path().to_path_buf(),
        };
        let packet4 = crate::daily_prepare::freeze(prepared4, &ctx4).unwrap();
        let (prepared4, _) = crate::daily_prepare::thaw(&packet4).unwrap();
        let actions4 =
            prepare_publication(root4.path(), &result4, "work", "20260110", &prepared4).unwrap();
        let attached_ids4: Vec<String> = actions4
            .iter()
            .filter_map(|action| match action {
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    Some(change.entity_id.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            attached_ids4,
            vec!["shan_ben_2".to_owned()],
            "prepare_publication must mint shan_ben_2 for 山本 instead of attaching 杉本 (shan_ben)"
        );

        // apply_result path for the same partial-promotion batch.
        apply_result(root4.path(), &result4, "work", "20260110").unwrap();
        let shan_ben_work = root4
            .path()
            .join("facets/work/entities/shan_ben/entity.json");
        assert!(
            !shan_ben_work.exists(),
            "杉本 (entities/shan_ben) must not be attached when only 山本 was promoted"
        );
        let yamamoto_id = solstone_core_entity::load_all_journal_entities(root4.path())
            .unwrap()
            .into_iter()
            .find(|e| e.value.get("name").and_then(Value::as_str) == Some("山本"))
            .map(|e| e.id)
            .expect("山本 identity must be created");
        assert_eq!(yamamoto_id, "shan_ben_2");
    }

    #[test]
    fn same_slug_merge_proposals_resolve_minted_ids_and_veto_cross_person_merges() {
        // 1. Both prepare_publication and apply_result must record target_slug == "shan_ben_2"
        //    when 杉本 holds entities/shan_ben, 山本 is minted as shan_ben_2, and the model
        //    confirms merging 山本部長 into 山本; a spoofed merge ("山本", "杉本部長") when
        //    only ("杉本", "杉本部長") was hinted must be skipped.
        let setup_journal = || {
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None)
                .unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            save(root.path(), "杉本", "Person");
            let home_link = root.path().join("facets/home/entities/shan_ben");
            fs::create_dir_all(&home_link).unwrap();
            fs::write(
                home_link.join("entity.json"),
                serde_json::json!({"entity_id": "shan_ben"}).to_string(),
            )
            .unwrap();
            detect_typed(
                root.path(),
                "20260108",
                &[
                    ("杉本", "Person"),
                    ("杉本課長", "Person"),
                    ("山本", "Person"),
                    ("山本部長", "Person"),
                ],
            );
            detect_typed(
                root.path(),
                "20260109",
                &[
                    ("杉本さん", "Person"),
                    ("杉本課長", "Person"),
                    ("山本", "Person"),
                    ("山本部長", "Person"),
                ],
            );
            root
        };

        let output = serde_json::json!({
            "promotions": [
                { "name": "杉本", "promote": true, "description": "Home friend", "aliases": [] },
                { "name": "山本", "promote": true, "description": "Work client", "aliases": [] },
                { "name": "山本部長", "promote": true, "description": "Work client dept head", "aliases": [] }
            ],
            "merges": [
                { "source": "山本部長", "canonical": "山本", "evidence": "same work client" },
                { "source": "杉本課長", "canonical": "山本", "evidence": "spoofed cross-person slug collision" }
            ]
        })
        .to_string();

        // prepare_publication path.
        let root_prep = setup_journal();
        let inputs_prep = build_review_inputs(root_prep.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs_prep.hints,
            vec![
                ("山本".to_owned(), "山本部長".to_owned()),
                ("杉本".to_owned(), "杉本課長".to_owned()),
            ],
            "expected exact canonical hints with zero folded polite spellings"
        );
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260110",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let ctx = ExecutionContext {
            journal: root_prep.path().to_path_buf(),
        };
        let packet = crate::daily_prepare::freeze(prepared, &ctx).unwrap();
        let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
        let actions =
            prepare_publication(root_prep.path(), &output, "work", "20260110", &prepared).unwrap();
        for action in actions {
            match action {
                crate::writers::PreparedDailyAction::Identity { change, .. } => {
                    solstone_core_entity::publish_identity_change(
                        root_prep.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    solstone_core_facets::publish_review_attachment(
                        root_prep.path(),
                        &change,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                crate::writers::PreparedDailyAction::MergeProposals { batch, .. } => {
                    solstone_core_entity::publish_merge_proposals(
                        root_prep.path(),
                        &batch,
                        true,
                        || Ok(()),
                        || Ok(()),
                    )
                    .unwrap();
                }
                _ => {}
            }
        }
        let prep_merges =
            solstone_core_entity::load_merge_candidates(root_prep.path(), Some("work"), None)
                .unwrap();
        assert_eq!(prep_merges.len(), 1, "prep_merges={prep_merges:?}");
        assert_eq!(prep_merges[0]["source"], "山本部長");
        assert_eq!(prep_merges[0]["target"], "山本");
        assert_eq!(prep_merges[0]["target_slug"], "shan_ben_2");

        // apply_result path.
        let root_apply = setup_journal();
        apply_result(root_apply.path(), &output, "work", "20260110").unwrap();
        let apply_merges =
            solstone_core_entity::load_merge_candidates(root_apply.path(), Some("work"), None)
                .unwrap();
        assert_eq!(apply_merges.len(), 1, "apply_merges={apply_merges:?}");
        assert_eq!(apply_merges[0]["source"], "山本部長");
        assert_eq!(apply_merges[0]["target"], "山本");
        assert_eq!(apply_merges[0]["target_slug"], "shan_ben_2");

        // 2. Attached Person { name: "田中", aka: ["田中部長"] } with saved Person("田中課長")
        //    must NOT silently suppress recurring Person("田中さん") as already_known.
        let root_conflict = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_conflict.path(), "work", "Work", "", "", "", None)
            .unwrap();
        solstone_core_entity::save_entity_identity(
            root_conflict.path(),
            "tian_zhong",
            &serde_json::json!({
                "id": "tian_zhong",
                "name": "田中",
                "type": "Person",
                "aka": ["田中部長"]
            }),
            None,
        )
        .unwrap();
        let link = root_conflict.path().join("facets/work/entities/tian_zhong");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
        )
        .unwrap();
        save(root_conflict.path(), "田中課長", "Person");
        for day in ["20260108", "20260109"] {
            detect_typed(root_conflict.path(), day, &[("田中さん", "Person")]);
        }
        let inputs_conflict =
            build_review_inputs(root_conflict.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs_conflict.eligible.len(),
            1,
            "eligible={:?}",
            inputs_conflict.eligible
        );
        assert_eq!(inputs_conflict.eligible[0]["name"], "田中さん");

        // 3. Conflicting department-qualified titles emit zero near_spelling hints.
        let root_dept = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_dept.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for day in ["20260108", "20260109"] {
            detect_typed(
                root_dept.path(),
                day,
                &[
                    ("김민수 영업팀장님", "Person"),
                    ("김민수 영업부장님", "Person"),
                    ("박지훈 해외영업팀장님", "Person"),
                    ("박지훈 해외영업부장님", "Person"),
                    ("長谷川営業部長", "Person"),
                    ("長谷川営業課長", "Person"),
                ],
            );
        }
        let inputs_dept = build_review_inputs(root_dept.path(), "work", "20260110").unwrap();
        assert!(
            inputs_dept.hints.is_empty(),
            "department-qualified conflicting titles must emit zero hints: {:?}",
            inputs_dept.hints
        );

        // 4. JournalOwner::actor per-form colliding colleague guard and polite-stored principal.
        let root_owner = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_owner.path(),
            "gim_seo_yeon",
            &serde_json::json!({
                "id": "gim_seo_yeon",
                "name": "김서연",
                "aka": ["서연"],
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        save(root_owner.path(), "서연 과장", "Person");
        let owner = crate::JournalOwner::load(root_owner.path()).unwrap();
        assert_eq!(owner.actor("김서연님"), crate::NamedActor::Owner);
        assert_eq!(owner.actor("서연님"), crate::NamedActor::Other);

        let root_polite_owner = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            root_polite_owner.path(),
            "watanabe_san",
            &serde_json::json!({
                "id": "watanabe_san",
                "name": "渡辺さん",
                "type": "Person",
                "is_principal": true
            }),
            None,
        )
        .unwrap();
        let polite_owner = crate::JournalOwner::load(root_polite_owner.path()).unwrap();
        assert_eq!(polite_owner.actor("渡辺"), crate::NamedActor::Owner);
        assert_eq!(polite_owner.actor("渡辺様"), crate::NamedActor::Owner);

        // 5. Blocked same-slug entity ("杉本" at entities/shan_ben, blocked: true) in another
        //    facet must neither receive a merge proposal targeting unpromoted "山本" nor abort
        //    promotion of "山本" when both "杉本" and "山本" are eligible in work.
        let root_blocked = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_blocked.path(), "home", "Home", "", "", "", None)
            .unwrap();
        solstone_core_facets::create_facet(root_blocked.path(), "work", "Work", "", "", "", None)
            .unwrap();
        solstone_core_entity::save_entity_identity(
            root_blocked.path(),
            "shan_ben",
            &serde_json::json!({
                "id": "shan_ben",
                "name": "杉本",
                "type": "Person",
                "blocked": true
            }),
            None,
        )
        .unwrap();
        let blocked_home_link = root_blocked.path().join("facets/home/entities/shan_ben");
        fs::create_dir_all(&blocked_home_link).unwrap();
        fs::write(
            blocked_home_link.join("entity.json"),
            serde_json::json!({"entity_id": "shan_ben"}).to_string(),
        )
        .unwrap();
        detect_typed(
            root_blocked.path(),
            "20260108",
            &[
                ("杉本", "Person"),
                ("山本", "Person"),
                ("山本部長", "Person"),
            ],
        );
        detect_typed(
            root_blocked.path(),
            "20260109",
            &[
                ("杉本さん", "Person"),
                ("山本", "Person"),
                ("山本部長", "Person"),
            ],
        );

        // 5a: If 山本 is left unpromoted while 山本部長->山本 is merged, resolve_merge_entity_id
        //     must see entities/shan_ben is occupied by blocked 杉本 and skip the merge proposal.
        let unpromoted_merge = serde_json::json!({
            "promotions": [
                { "name": "杉本", "promote": false, "description": "", "aliases": [] },
                { "name": "山本", "promote": false, "description": "", "aliases": [] },
                { "name": "山本部長", "promote": true, "description": "Dept head", "aliases": [] }
            ],
            "merges": [
                { "source": "山本部長", "canonical": "山本", "evidence": "same person" }
            ]
        })
        .to_string();
        let prep_blocked_unpromoted = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260110",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let ctx_blocked = ExecutionContext {
            journal: root_blocked.path().to_path_buf(),
        };
        let pkt_blocked =
            crate::daily_prepare::freeze(prep_blocked_unpromoted, &ctx_blocked).unwrap();
        let (thawed_blocked, _) = crate::daily_prepare::thaw(&pkt_blocked).unwrap();
        let acts_unpromoted = prepare_publication(
            root_blocked.path(),
            &unpromoted_merge,
            "work",
            "20260110",
            &thawed_blocked,
        )
        .unwrap();
        assert!(
            !acts_unpromoted.iter().any(|action| matches!(
                action,
                crate::writers::PreparedDailyAction::MergeProposals { .. }
            )),
            "merge targeting unpromoted 山本 must not point at blocked 杉本 (shan_ben)"
        );

        // 5b: Promoting 山本 when blocked 杉本 holds entities/shan_ben must mint shan_ben_2
        //     rather than aborting with PromotedEntityBlocked / EntityBlocked.
        let promote_yamamoto = serde_json::json!({
            "promotions": [
                { "name": "杉本", "promote": false, "description": "", "aliases": [] },
                { "name": "山本", "promote": true, "description": "Work client", "aliases": [] },
                { "name": "山本部長", "promote": true, "description": "Dept head", "aliases": [] }
            ],
            "merges": [
                { "source": "山本部長", "canonical": "山本", "evidence": "same person" }
            ]
        })
        .to_string();
        let acts_promoted = prepare_publication(
            root_blocked.path(),
            &promote_yamamoto,
            "work",
            "20260110",
            &thawed_blocked,
        )
        .unwrap();
        let attached_blocked: Vec<String> = acts_promoted
            .iter()
            .filter_map(|action| match action {
                crate::writers::PreparedDailyAction::Attachment { change } => {
                    Some(change.entity_id.clone())
                }
                _ => None,
            })
            .collect();
        assert!(
            attached_blocked.contains(&"shan_ben_2".to_owned()),
            "山本 must mint shan_ben_2 past blocked 杉本: {attached_blocked:?}"
        );
        apply_result(root_blocked.path(), &promote_yamamoto, "work", "20260110").unwrap();
        let merges_blocked =
            solstone_core_entity::load_merge_candidates(root_blocked.path(), Some("work"), None)
                .unwrap();
        assert_eq!(merges_blocked.len(), 1, "merges_blocked={merges_blocked:?}");
        assert_eq!(merges_blocked[0]["target_slug"], "shan_ben_2");

        // 6. select_review_inputs endpoint existence by normalized written name:
        //    (a) saved 山本 at suffixed entities/shan_ben_2 (shan_ben absent) keeps hint ("山本", "山本部長"),
        //    (b) saved 杉本 at entities/shan_ben in home does NOT admit 1-day 山本 into ("山本", "山本部長").
        let root_suffixed = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_suffixed.path(), "work", "Work", "", "", "", None)
            .unwrap();
        solstone_core_entity::save_entity_identity(
            root_suffixed.path(),
            "shan_ben_2",
            &serde_json::json!({
                "id": "shan_ben_2",
                "name": "山本",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        detect_typed(
            root_suffixed.path(),
            "20260108",
            &[("山本", "Person"), ("山本部長", "Person")],
        );
        detect_typed(root_suffixed.path(), "20260109", &[("山本部長", "Person")]);
        let inputs_suffixed =
            build_review_inputs(root_suffixed.path(), "work", "20260110").unwrap();
        assert!(
            inputs_suffixed
                .hints
                .contains(&("山本".to_owned(), "山本部長".to_owned())),
            "saved 山本 at shan_ben_2 must keep hint: {:?}",
            inputs_suffixed.hints
        );

        let root_spurious = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_spurious.path(), "home", "Home", "", "", "", None)
            .unwrap();
        solstone_core_facets::create_facet(root_spurious.path(), "work", "Work", "", "", "", None)
            .unwrap();
        save(root_spurious.path(), "杉本", "Person");
        let spurious_link = root_spurious.path().join("facets/home/entities/shan_ben");
        fs::create_dir_all(&spurious_link).unwrap();
        fs::write(
            spurious_link.join("entity.json"),
            serde_json::json!({"entity_id": "shan_ben"}).to_string(),
        )
        .unwrap();
        detect_typed(
            root_spurious.path(),
            "20260108",
            &[("山本", "Person"), ("山本部長", "Person")],
        );
        detect_typed(root_spurious.path(), "20260109", &[("山本部長", "Person")]);
        let inputs_spurious =
            build_review_inputs(root_spurious.path(), "work", "20260110").unwrap();
        assert!(
            inputs_spurious.hints.is_empty(),
            "saved 杉本 (shan_ben) must not admit 1-day 山本 into hint: {:?}",
            inputs_spurious.hints
        );

        // 7. Cross-facet same-slug isolation WITHOUT bare 杉本 detected in work:
        //    (a) home holds active 杉本 at entities/shan_ben, work detects ONLY 山本 + 山本部長
        //    (b) home holds blocked 杉本 at entities/shan_ben, work detects ONLY 山本 + 山本部長
        //    (c) home holds active 杉本 at entities/shan_ben, work detects polite-only 杉本さん + 山本 + 山本部長
        //    In all three cases, 山本 must mint shan_ben_2 (never attach or block on 杉本)
        //    and the merge proposal ("山本部長" -> "山本") must carry target_slug == "shan_ben_2".
        for (label, blocked, work_has_polite_sugimoto) in [
            ("home_active_only", false, false),
            ("home_blocked_only", true, false),
            ("work_polite_sugimoto_only", false, true),
        ] {
            let setup_case = || {
                let root = tempfile::tempdir().unwrap();
                solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None)
                    .unwrap();
                solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                    .unwrap();
                let mut id_json = serde_json::json!({
                    "id": "shan_ben",
                    "name": "杉本",
                    "type": "Person"
                });
                if blocked {
                    id_json["blocked"] = serde_json::json!(true);
                }
                solstone_core_entity::save_entity_identity(root.path(), "shan_ben", &id_json, None)
                    .unwrap();
                let home_link = root.path().join("facets/home/entities/shan_ben");
                fs::create_dir_all(&home_link).unwrap();
                fs::write(
                    home_link.join("entity.json"),
                    serde_json::json!({"entity_id": "shan_ben"}).to_string(),
                )
                .unwrap();
                for day in ["20260108", "20260109"] {
                    let mut rows = vec![("山本", "Person"), ("山本部長", "Person")];
                    if work_has_polite_sugimoto {
                        rows.push(("杉本さん", "Person"));
                    }
                    detect_typed(root.path(), day, &rows);
                }
                root
            };
            let output_case = serde_json::json!({
                "promotions": [
                    { "name": "山本", "promote": true, "description": "Work client", "aliases": [] },
                    { "name": "山本部長", "promote": true, "description": "Dept head", "aliases": [] }
                ],
                "merges": [
                    { "source": "山本部長", "canonical": "山本", "evidence": "same work client" }
                ]
            })
            .to_string();

            // prepare_publication path.
            let r_prep = setup_case();
            let prep_talent = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                serde_json::json!({
                    "day": "20260110",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let ctx_case = ExecutionContext {
                journal: r_prep.path().to_path_buf(),
            };
            let pkt_case = crate::daily_prepare::freeze(prep_talent, &ctx_case).unwrap();
            let (thawed_case, _) = crate::daily_prepare::thaw(&pkt_case).unwrap();
            let acts_case = prepare_publication(
                r_prep.path(),
                &output_case,
                "work",
                "20260110",
                &thawed_case,
            )
            .unwrap();
            for action in acts_case {
                match action {
                    crate::writers::PreparedDailyAction::Identity { change, .. } => {
                        solstone_core_entity::publish_identity_change(
                            r_prep.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    crate::writers::PreparedDailyAction::Attachment { change } => {
                        solstone_core_facets::publish_review_attachment(
                            r_prep.path(),
                            &change,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    crate::writers::PreparedDailyAction::MergeProposals { batch, .. } => {
                        solstone_core_entity::publish_merge_proposals(
                            r_prep.path(),
                            &batch,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                    _ => {}
                }
            }
            assert!(
                !r_prep
                    .path()
                    .join("facets/work/entities/shan_ben/entity.json")
                    .exists(),
                "{label}: prepare_publication must not attach home's 杉本 (shan_ben) into work"
            );
            let prep_yamamoto =
                solstone_core_entity::read_entity_identity(r_prep.path(), "shan_ben_2")
                    .unwrap()
                    .expect("山本 must mint shan_ben_2");
            assert_eq!(prep_yamamoto.value()["name"], "山本", "{label}");
            let prep_m =
                solstone_core_entity::load_merge_candidates(r_prep.path(), Some("work"), None)
                    .unwrap();
            assert_eq!(prep_m.len(), 1, "{label}: {prep_m:?}");
            assert_eq!(prep_m[0]["target_slug"], "shan_ben_2", "{label}");

            // apply_result path.
            let r_apply = setup_case();
            apply_result(r_apply.path(), &output_case, "work", "20260110").unwrap();
            assert!(
                !r_apply
                    .path()
                    .join("facets/work/entities/shan_ben/entity.json")
                    .exists(),
                "{label}: apply_result must not attach home's 杉本 (shan_ben) into work"
            );
            let apply_yamamoto =
                solstone_core_entity::read_entity_identity(r_apply.path(), "shan_ben_2")
                    .unwrap()
                    .expect("山本 must mint shan_ben_2");
            assert_eq!(apply_yamamoto.value()["name"], "山本", "{label}");
            let apply_m =
                solstone_core_entity::load_merge_candidates(r_apply.path(), Some("work"), None)
                    .unwrap();
            assert_eq!(apply_m.len(), 1, "{label}: {apply_m:?}");
            assert_eq!(apply_m[0]["target_slug"], "shan_ben_2", "{label}");
        }
    }

    #[test]
    fn accented_renamed_slug_custody_polite_shadowing_and_saved_polite_merge_resolution() {
        // 1. Accented ("José"/"Jose") and renamed ("Jane Doe" at entities/jane / "Jane")
        //    must stay bound to their existing entity IDs across blocked, cross-facet, and
        //    detached states through both prepare_publication and apply_result.
        for (entity_id, stored_name, detected_name) in
            [("jose", "José", "Jose"), ("jane", "Jane Doe", "Jane")]
        {
            let duplicate_id = format!("{entity_id}_2");
            let promote_output = serde_json::json!({
                "promotions": [{
                    "name": detected_name,
                    "promote": true,
                    "description": "Met at conference",
                    "aliases": []
                }],
                "merges": []
            })
            .to_string();

            // 1a. Blocked entity in `home` must never be offered or promoted (never mint `_2`).
            let setup_blocked = || {
                let root = tempfile::tempdir().unwrap();
                solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None)
                    .unwrap();
                solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                    .unwrap();
                solstone_core_entity::save_entity_identity(
                    root.path(),
                    entity_id,
                    &serde_json::json!({
                        "id": entity_id,
                        "name": stored_name,
                        "type": "Person",
                        "blocked": true
                    }),
                    None,
                )
                .unwrap();
                let home_link = root
                    .path()
                    .join(format!("facets/home/entities/{entity_id}"));
                fs::create_dir_all(&home_link).unwrap();
                fs::write(
                    home_link.join("entity.json"),
                    serde_json::json!({"entity_id": entity_id}).to_string(),
                )
                .unwrap();
                for day in ["20260108", "20260109"] {
                    detect_typed(root.path(), day, &[(detected_name, "Person")]);
                }
                root
            };
            assert!(eligible_names(setup_blocked().path(), "20260110").is_empty());

            let rb_apply = setup_blocked();
            apply_result(rb_apply.path(), &promote_output, "work", "20260110").unwrap();
            assert!(
                !rb_apply
                    .path()
                    .join(format!("entities/{duplicate_id}"))
                    .exists(),
                "{entity_id}: apply_result must not mint {duplicate_id} past blocked entity"
            );
            assert!(
                !rb_apply
                    .path()
                    .join(format!("facets/work/entities/{entity_id}/entity.json"))
                    .exists(),
                "{entity_id}: apply_result must not attach blocked entity"
            );

            // 1b. With an explicit alias, the active entity in `home` must attach existing ID (never mint `_2`).
            let setup_cross = || {
                let root = tempfile::tempdir().unwrap();
                solstone_core_facets::create_facet(root.path(), "home", "Home", "", "", "", None)
                    .unwrap();
                solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                    .unwrap();
                solstone_core_entity::save_entity_identity(
                    root.path(),
                    entity_id,
                    &serde_json::json!({
                        "id": entity_id,
                        "name": stored_name,
                        "aka": if stored_name=="José" {vec!["Jose"]} else {vec![]},
                        "type": "Person"
                    }),
                    None,
                )
                .unwrap();
                let home_link = root
                    .path()
                    .join(format!("facets/home/entities/{entity_id}"));
                fs::create_dir_all(&home_link).unwrap();
                fs::write(
                    home_link.join("entity.json"),
                    serde_json::json!({"entity_id": entity_id}).to_string(),
                )
                .unwrap();
                for day in ["20260108", "20260109"] {
                    detect_typed(root.path(), day, &[(detected_name, "Person")]);
                }
                root
            };
            let rc_prep = setup_cross();
            let pt_c = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                serde_json::json!({
                    "day": "20260110",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let pkt_c = crate::daily_prepare::freeze(
                pt_c,
                &ExecutionContext {
                    journal: rc_prep.path().to_path_buf(),
                },
            )
            .unwrap();
            let (thawed_c, _) = crate::daily_prepare::thaw(&pkt_c).unwrap();
            let acts_c = prepare_publication(
                rc_prep.path(),
                &promote_output,
                "work",
                "20260110",
                &thawed_c,
            )
            .unwrap();
            let attached_c: Vec<String> = acts_c
                .iter()
                .filter_map(|action| match action {
                    crate::writers::PreparedDailyAction::Attachment { change } => {
                        Some(change.entity_id.clone())
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                attached_c,
                vec![entity_id.to_owned()],
                "{entity_id}: prepare_publication must reuse existing ID"
            );

            let rc_apply = setup_cross();
            apply_result(rc_apply.path(), &promote_output, "work", "20260110").unwrap();
            assert!(
                rc_apply
                    .path()
                    .join(format!("facets/work/entities/{entity_id}/entity.json"))
                    .is_file(),
                "{entity_id}: apply_result must attach existing ID"
            );
            assert!(
                !rc_apply
                    .path()
                    .join(format!("entities/{duplicate_id}"))
                    .exists(),
                "{entity_id}: apply_result must not mint duplicate {duplicate_id}"
            );

            // 1c. Detached entity in `work` stays known (never re-queued or duplicated).
            let rd = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(rd.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                rd.path(),
                entity_id,
                &serde_json::json!({
                    "id": entity_id,
                    "name": stored_name,
                    "type": "Person"
                }),
                None,
            )
            .unwrap();
            let det_link = rd.path().join(format!("facets/work/entities/{entity_id}"));
            fs::create_dir_all(&det_link).unwrap();
            fs::write(
                det_link.join("entity.json"),
                serde_json::json!({"entity_id": entity_id, "detached": true}).to_string(),
            )
            .unwrap();
            for day in ["20260108", "20260109"] {
                detect_typed(rd.path(), day, &[(detected_name, "Person")]);
            }
            let inputs_d = build_review_inputs(rd.path(), "work", "20260110").unwrap();
            assert!(
                inputs_d.eligible.is_empty(),
                "{entity_id}: detached entity must remain known: {:?}",
                inputs_d.eligible
            );
            let loaded_d = solstone_core_entity::load_all_journal_entities(rd.path()).unwrap();
            let reserved_d = reserved_ids_for_promotion(
                detected_name,
                &solstone_core_entity_matching::normalize_resolution_query(detected_name),
                "Person",
                &BTreeSet::new(),
                &BTreeSet::new(),
                &loaded_d,
            );
            assert!(
                !reserved_d.contains(entity_id),
                "{entity_id}: non-colliding detached entity ID must not be reserved away"
            );
        }

        // 2. Rejected polite match on attached Person must never shadow Tier 4 Slug match
        //    on another attached non-Person entity.
        let root_shadow = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root_shadow.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for (id, name, etype) in [
            ("alice_san", "Aliceさん", "Person"),
            ("alice", "A.L.I.C.E.", "Company"),
            ("tian_zhong_san", "田中さん", "Person"),
            ("tian_zhong", "『田中』", "Company"),
        ] {
            solstone_core_entity::save_entity_identity(
                root_shadow.path(),
                id,
                &serde_json::json!({"id": id, "name": name, "type": etype}),
                None,
            )
            .unwrap();
            let link = root_shadow
                .path()
                .join(format!("facets/work/entities/{id}"));
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": id}).to_string(),
            )
            .unwrap();
        }
        for day in ["20260107", "20260108", "20260109"] {
            detect_typed(
                root_shadow.path(),
                day,
                &[("Alice", "Company"), ("田中", "Company")],
            );
        }
        let inputs_shadow = build_review_inputs(root_shadow.path(), "work", "20260110").unwrap();
        assert!(
            inputs_shadow.eligible.is_empty(),
            "attached Company slug matches must not be shadowed by Person polite forms: {:?}",
            inputs_shadow.eligible
        );

        // 3. Saved Person("田中") (without "田中さん" in aka) + detected "田中さん" & "田中部長":
        //    hint ("田中さん", "田中部長") survives select_review_inputs, and merging "田中部長"
        //    into "田中さん" resolves target_slug == "tian_zhong" (not "tian_zhong_san").
        let setup_saved_polite = || {
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                root.path(),
                "tian_zhong",
                &serde_json::json!({"id": "tian_zhong", "name": "田中", "type": "Person"}),
                None,
            )
            .unwrap();
            let link = root.path().join("facets/work/entities/tian_zhong");
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
            )
            .unwrap();
            for day in ["20260108", "20260109"] {
                detect_typed(
                    root.path(),
                    day,
                    &[("田中さん", "Person"), ("田中部長", "Person")],
                );
            }
            root
        };
        let polite_merge_output = serde_json::json!({
            "promotions": [
                { "name": "田中部長", "promote": true, "description": "Dept head Tanaka", "aliases": [] }
            ],
            "merges": [
                { "source": "田中部長", "canonical": "田中さん", "evidence": "same person" }
            ]
        })
        .to_string();

        let rp_prep = setup_saved_polite();
        let inputs_rp = build_review_inputs(rp_prep.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs_rp.hints,
            vec![("田中さん".to_owned(), "田中部長".to_owned())],
            "saved Person(田中) must keep polite hint endpoint"
        );
        let pt_rp = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            serde_json::json!({
                "day": "20260110",
                "facet": "work",
                "type": "generate",
                "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let pkt_rp = crate::daily_prepare::freeze(
            pt_rp,
            &ExecutionContext {
                journal: rp_prep.path().to_path_buf(),
            },
        )
        .unwrap();
        let (thawed_rp, _) = crate::daily_prepare::thaw(&pkt_rp).unwrap();
        let acts_rp = prepare_publication(
            rp_prep.path(),
            &polite_merge_output,
            "work",
            "20260110",
            &thawed_rp,
        )
        .unwrap();
        for action in acts_rp {
            if let crate::writers::PreparedDailyAction::MergeProposals { batch, .. } = action {
                solstone_core_entity::publish_merge_proposals(
                    rp_prep.path(),
                    &batch,
                    true,
                    || Ok(()),
                    || Ok(()),
                )
                .unwrap();
            }
        }
        let prep_rp_merges =
            solstone_core_entity::load_merge_candidates(rp_prep.path(), Some("work"), None)
                .unwrap();
        assert_eq!(prep_rp_merges.len(), 1);
        assert_eq!(prep_rp_merges[0]["target_slug"], "tian_zhong");

        let rp_apply = setup_saved_polite();
        apply_result(rp_apply.path(), &polite_merge_output, "work", "20260110").unwrap();
        let apply_rp_merges =
            solstone_core_entity::load_merge_candidates(rp_apply.path(), Some("work"), None)
                .unwrap();
        assert_eq!(apply_rp_merges.len(), 1);
        assert_eq!(apply_rp_merges[0]["target_slug"], "tian_zhong");

        // 4. Saved accented entity ("Café" at entities/cafe) keeps hint ("Cafe", "Cafe Inc")
        //    and resolves source_slug == "cafe".
        let r_accent = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r_accent.path(), "work", "Work", "", "", "", None)
            .unwrap();
        solstone_core_entity::save_entity_identity(
            r_accent.path(),
            "cafe",
            &serde_json::json!({"id": "cafe", "name": "Café", "type": "Company"}),
            None,
        )
        .unwrap();
        let cafe_link = r_accent.path().join("facets/work/entities/cafe");
        fs::create_dir_all(&cafe_link).unwrap();
        fs::write(
            cafe_link.join("entity.json"),
            serde_json::json!({"entity_id": "cafe"}).to_string(),
        )
        .unwrap();
        detect_typed(
            r_accent.path(),
            "20260107",
            &[("Cafe", "Company"), ("Cafe Inc", "Company")],
        );
        detect_typed(r_accent.path(), "20260108", &[("Cafe Inc", "Company")]);
        detect_typed(r_accent.path(), "20260109", &[("Cafe Inc", "Company")]);
        let inputs_acc = build_review_inputs(r_accent.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs_acc.hints,
            vec![("Cafe".to_owned(), "Cafe Inc".to_owned())]
        );
        let acc_output = serde_json::json!({
            "promotions": [
                { "name": "Cafe Inc", "promote": true, "description": "Coffee roaster", "aliases": [] }
            ],
            "merges": [
                { "source": "Cafe", "canonical": "Cafe Inc", "evidence": "same company" }
            ]
        })
        .to_string();
        apply_result(r_accent.path(), &acc_output, "work", "20260110").unwrap();
        let acc_merges =
            solstone_core_entity::load_merge_candidates(r_accent.path(), Some("work"), None)
                .unwrap();
        assert_eq!(acc_merges.len(), 1);
        assert_eq!(acc_merges[0]["source_slug"], "cafe");
        assert_eq!(acc_merges[0]["target_slug"], "cafe_inc");

        // 5. Prior open and dismissed merge proposals under a different spelling of the same
        //    saved entity (田中/田中さん on tian_zhong; Café/Cafe on cafe) must:
        //    (a) remain in inputs.prior when open (zero MergeProposalPreparation conflict and
        //        preserved direction when reversed in resolve_merges -> prepare_publication),
        //    (b) suppress the hint when dismissed (never re-asked).
        for (entity_id, stored_name, etype, other_name, other_slug, hint_variant, days) in [
            (
                "tian_zhong",
                "田中",
                "Person",
                "田中部長",
                "tian_zhong_bu_chang",
                "田中さん",
                &["20260108", "20260109"][..],
            ),
            (
                "cafe",
                "Café",
                "Company",
                "Cafe Inc",
                "cafe_inc",
                "Cafe",
                &["20260107", "20260108", "20260109"][..],
            ),
        ] {
            let root_prior = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root_prior.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                root_prior.path(),
                entity_id,
                &serde_json::json!({"id": entity_id, "name": stored_name, "type": etype}),
                None,
            )
            .unwrap();
            let link = root_prior
                .path()
                .join(format!("facets/work/entities/{entity_id}"));
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": entity_id}).to_string(),
            )
            .unwrap();
            for (idx, day) in days.iter().enumerate() {
                if idx == 0 {
                    detect_typed(
                        root_prior.path(),
                        day,
                        &[(hint_variant, etype), (other_name, etype)],
                    );
                } else {
                    detect_typed(root_prior.path(), day, &[(other_name, etype)]);
                }
            }
            // Open prior row in reverse direction: stored_name -> other_name.
            assert_eq!(
                solstone_core_entity_matching::entity_slug(other_name),
                other_slug
            );
            solstone_core_entity::record_merge_candidate(
                root_prior.path(),
                "work",
                "20260106",
                stored_name,
                entity_id,
                other_name,
                other_slug,
                "earlier open proposal",
                Some("name-variant"),
                None,
                None,
            )
            .unwrap();
            let inputs_open = build_review_inputs(root_prior.path(), "work", "20260110").unwrap();
            assert_eq!(
                inputs_open.prior.len(),
                1,
                "{entity_id}: open prior row under {stored_name} must be retained for {hint_variant}"
            );
            let pt_open = PreparedTalent::new(
                "entities:entities_review".to_owned(),
                serde_json::json!({
                    "day": "20260110",
                    "facet": "work",
                    "type": "generate",
                    "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                })
                .as_object()
                .unwrap()
                .clone(),
            );
            let pkt_open = crate::daily_prepare::freeze(
                pt_open,
                &ExecutionContext {
                    journal: root_prior.path().to_path_buf(),
                },
            )
            .unwrap();
            let (thawed_open, _) = crate::daily_prepare::thaw(&pkt_open).unwrap();
            // Model replies in opposite direction (keep hint_variant -> source=other_name, canonical=hint_variant).
            let raw_model_out = serde_json::json!({
                "promotions": [
                    { "name": other_name, "promote": true, "description": "Recurring", "aliases": [] }
                ],
                "merges": [
                    { "pair": 1, "keep": hint_variant, "same": true, "evidence": "confirmed again" }
                ]
            })
            .to_string();
            let resolved_out = resolve_merges(
                &raw_model_out,
                thawed_open.config.get("_daily_review_inputs"),
            );
            let acts_open = prepare_publication(
                root_prior.path(),
                &resolved_out,
                "work",
                "20260110",
                &thawed_open,
            )
            .unwrap();
            assert!(
                acts_open.iter().any(|action| matches!(
                    action,
                    crate::writers::PreparedDailyAction::MergeProposals { .. }
                )),
                "{entity_id}: reversed open proposal must refresh cleanly without MergeProposalPreparation conflict"
            );

            // Once dismissed, the variant-spelled pair must never be re-asked.
            solstone_core_entity::dismiss_merge_candidate(
                root_prior.path(),
                "work",
                entity_id,
                other_slug,
            )
            .unwrap();
            let inputs_dismissed =
                build_review_inputs(root_prior.path(), "work", "20260110").unwrap();
            assert!(
                inputs_dismissed.hints.is_empty(),
                "{entity_id}: dismissed proposal must suppress variant hint: {:?}",
                inputs_dismissed.hints
            );
        }

        // 6. Same-facet same-slug collision: when Person("山本") is ALREADY attached at
        //    entities/shan_ben in `work`, polite-bucketed Person("杉本") + Person("杉本さん")
        //    must NOT be suppressed as already_known and must promote cleanly to `shan_ben_2`.
        let root_same_facet = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(
            root_same_facet.path(),
            "work",
            "Work",
            "",
            "",
            "",
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            root_same_facet.path(),
            "shan_ben",
            &serde_json::json!({"id": "shan_ben", "name": "山本", "type": "Person"}),
            None,
        )
        .unwrap();
        let y_link = root_same_facet.path().join("facets/work/entities/shan_ben");
        fs::create_dir_all(&y_link).unwrap();
        fs::write(
            y_link.join("entity.json"),
            serde_json::json!({"entity_id": "shan_ben"}).to_string(),
        )
        .unwrap();
        detect_typed(root_same_facet.path(), "20260108", &[("杉本", "Person")]);
        detect_typed(
            root_same_facet.path(),
            "20260109",
            &[("杉本さん", "Person")],
        );
        let inputs_sf = build_review_inputs(root_same_facet.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs_sf.eligible.len(),
            1,
            "杉本/杉本さん must stay eligible alongside attached 山本 (shan_ben): {:?}",
            inputs_sf.eligible
        );
        assert_eq!(inputs_sf.eligible[0]["name"], "杉本");
        let sf_output = serde_json::json!({
            "promotions": [
                { "name": "杉本", "promote": true, "description": "Colleague Sugimoto", "aliases": ["杉本さん"] }
            ],
            "merges": []
        })
        .to_string();
        apply_result(root_same_facet.path(), &sf_output, "work", "20260110").unwrap();
        let sugimoto =
            solstone_core_entity::read_entity_identity(root_same_facet.path(), "shan_ben_2")
                .unwrap()
                .expect("杉本 must mint shan_ben_2 alongside attached 山本");
        assert_eq!(sugimoto.value()["name"], "杉本");
    }

    #[test]
    fn cross_type_saved_entities_do_not_hijack_person_hints_or_polite_buckets_and_narrows_precedes_dedup()
     {
        // 1. Saved Company("田中") alone must never satisfy a Person Layer B hint
        //    ("田中", "田中部長") in select_review_inputs, prepare_publication, or apply_result.
        let r1 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r1.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            r1.path(),
            "tian_zhong",
            &serde_json::json!({"id": "tian_zhong", "name": "田中", "type": "Company"}),
            None,
        )
        .unwrap();
        let co_link = r1.path().join("facets/work/entities/tian_zhong");
        fs::create_dir_all(&co_link).unwrap();
        fs::write(
            co_link.join("entity.json"),
            serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
        )
        .unwrap();
        detect_typed(
            r1.path(),
            "20260108",
            &[("田中", "Person"), ("田中部長", "Person")],
        );
        detect_typed(r1.path(), "20260109", &[("田中部長", "Person")]);
        let inputs1 = build_review_inputs(r1.path(), "work", "20260110").unwrap();
        assert!(
            inputs1.hints.is_empty(),
            "Company(田中) must not satisfy Person(田中) hint: {:?}",
            inputs1.hints
        );

        // 2. With BOTH Company("田中") (tian_zhong) and Person("田中さん") (tian_zhong_san)
        //    saved, Person("田中") + Person("田中部長") resolves to Person("田中さん")
        //    (tian_zhong_san), never Company("田中"), even when model output varies whitespace
        //    or NFKC width in the merge endpoints.
        for use_prepared in [true, false] {
            let r2 = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(r2.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                r2.path(),
                "tian_zhong",
                &serde_json::json!({"id": "tian_zhong", "name": "田中", "type": "Company"}),
                None,
            )
            .unwrap();
            solstone_core_entity::save_entity_identity(
                r2.path(),
                "tian_zhong_san",
                &serde_json::json!({"id": "tian_zhong_san", "name": "田中さん", "type": "Person"}),
                None,
            )
            .unwrap();
            // Case/NFKC-variant lookup: halfwidth "ﾀﾅｶ" trims to "ﾀﾅｶ" (missing raw
            // hint_types key "タナカ") and relies on normalized hint_types lookup to keep
            // entity_type=Some("Person") and pick Person(ta_na_ka_san) over Company(ta_na_ka).
            solstone_core_entity::save_entity_identity(
                r2.path(),
                "ta_na_ka",
                &serde_json::json!({"id": "ta_na_ka", "name": "タナカ", "type": "Company"}),
                None,
            )
            .unwrap();
            solstone_core_entity::save_entity_identity(
                r2.path(),
                "ta_na_ka_san",
                &serde_json::json!({"id": "ta_na_ka_san", "name": "タナカさん", "type": "Person"}),
                None,
            )
            .unwrap();
            for eid in ["tian_zhong", "tian_zhong_san", "ta_na_ka", "ta_na_ka_san"] {
                let link = r2.path().join(format!("facets/work/entities/{eid}"));
                fs::create_dir_all(&link).unwrap();
                fs::write(
                    link.join("entity.json"),
                    serde_json::json!({"entity_id": eid}).to_string(),
                )
                .unwrap();
            }
            detect_typed(
                r2.path(),
                "20260108",
                &[
                    ("田中", "Person"),
                    ("田中部長", "Person"),
                    ("タナカ", "Person"),
                    ("タナカ部長", "Person"),
                ],
            );
            detect_typed(
                r2.path(),
                "20260109",
                &[("田中部長", "Person"), ("タナカ部長", "Person")],
            );
            let inputs2 = build_review_inputs(r2.path(), "work", "20260110").unwrap();
            assert!(
                inputs2
                    .hints
                    .contains(&("田中".to_owned(), "田中部長".to_owned()))
                    && inputs2
                        .hints
                        .contains(&("タナカ".to_owned(), "タナカ部長".to_owned())),
                "unexpected hints: {:?}",
                inputs2.hints
            );
            assert_eq!(
                inputs2.hint_slugs.get("田中").map(String::as_str),
                Some("tian_zhong_san"),
                "Person(田中) must resolve to Person(tian_zhong_san), not Company(tian_zhong)"
            );
            assert_eq!(
                inputs2.hint_slugs.get("タナカ").map(String::as_str),
                Some("ta_na_ka_san"),
                "Person(タナカ) must resolve to Person(ta_na_ka_san), not Company(ta_na_ka)"
            );
            let out2 = serde_json::json!({
                "promotions": [
                    { "name": "田中部長", "promote": true, "description": "Department lead", "aliases": [] },
                    { "name": "タナカ部長", "promote": true, "description": "Katakana lead", "aliases": [] }
                ],
                "merges": [
                    { "source": "田中部長", "canonical": "田中", "evidence": "same person" },
                    { "source": "タナカ部長", "canonical": "ﾀﾅｶ", "evidence": "same person via NFKC" }
                ]
            })
            .to_string();
            if use_prepared {
                let pt = PreparedTalent::new(
                    "entities:entities_review".to_owned(),
                    serde_json::json!({
                        "day": "20260110",
                        "facet": "work",
                        "type": "generate",
                        "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                );
                let pkt = crate::daily_prepare::freeze(
                    pt,
                    &ExecutionContext {
                        journal: r2.path().to_path_buf(),
                    },
                )
                .unwrap();
                let (thawed, _) = crate::daily_prepare::thaw(&pkt).unwrap();
                let acts =
                    prepare_publication(r2.path(), &out2, "work", "20260110", &thawed).unwrap();
                for action in acts {
                    if let crate::writers::PreparedDailyAction::MergeProposals { batch, .. } =
                        action
                    {
                        solstone_core_entity::publish_merge_proposals(
                            r2.path(),
                            &batch,
                            true,
                            || Ok(()),
                            || Ok(()),
                        )
                        .unwrap();
                    }
                }
                let merges =
                    solstone_core_entity::load_merge_candidates(r2.path(), Some("work"), None)
                        .unwrap();
                let targets: BTreeSet<String> = merges
                    .iter()
                    .filter_map(|m| m["target_slug"].as_str().map(str::to_owned))
                    .collect();
                assert_eq!(
                    targets,
                    BTreeSet::from(["tian_zhong_san".to_owned(), "ta_na_ka_san".to_owned()]),
                    "prepared merge proposals must target Person entities only"
                );
            } else {
                apply_result(r2.path(), &out2, "work", "20260110").unwrap();
                let merges =
                    solstone_core_entity::load_merge_candidates(r2.path(), Some("work"), None)
                        .unwrap();
                let targets: BTreeSet<String> = merges
                    .iter()
                    .filter_map(|m| m["target_slug"].as_str().map(str::to_owned))
                    .collect();
                assert_eq!(
                    targets,
                    BTreeSet::from(["tian_zhong_san".to_owned(), "ta_na_ka_san".to_owned()]),
                    "apply_result merge proposals must target Person entities only"
                );
            }
        }

        // 3. Saved Company("田中") — whether attached to `work` or only in another facet `home`
        //    — must seed non_person_bases so window Person("田中さん") (2 days) + Person("田中")
        //    (1 day) does NOT fold onto bare "田中" (neither suppressing Person("田中さん") nor
        //    attaching Company("田中")).
        for attach_to_work in [true, false] {
            let r3 = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(r3.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_facets::create_facet(r3.path(), "home", "Home", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                r3.path(),
                "tian_zhong",
                &serde_json::json!({"id": "tian_zhong", "name": "田中", "type": "Company"}),
                None,
            )
            .unwrap();
            let target_facet = if attach_to_work { "work" } else { "home" };
            let link = r3
                .path()
                .join(format!("facets/{target_facet}/entities/tian_zhong"));
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
            )
            .unwrap();
            detect_typed(
                r3.path(),
                "20260108",
                &[("田中さん", "Person"), ("田中", "Person")],
            );
            detect_typed(r3.path(), "20260109", &[("田中さん", "Person")]);
            let inputs3 = build_review_inputs(r3.path(), "work", "20260110").unwrap();
            assert_eq!(
                inputs3.eligible.len(),
                1,
                "attach_to_work={attach_to_work}: Person(田中さん) must stay eligible: {:?}",
                inputs3.eligible
            );
            assert_eq!(inputs3.eligible[0]["name"], "田中さん");
            assert!(
                inputs3.hints.is_empty(),
                "attach_to_work={attach_to_work}: Company(田中) must not create cross-type hint: {:?}",
                inputs3.hints
            );
            let out3 = serde_json::json!({
                "promotions": [
                    { "name": "田中さん", "promote": true, "description": "Colleague Tanaka", "aliases": [] }
                ],
                "merges": []
            })
            .to_string();
            apply_result(r3.path(), &out3, "work", "20260110").unwrap();
            let promoted_person =
                solstone_core_entity::read_entity_identity(r3.path(), "tian_zhong_san")
                    .unwrap()
                    .expect("Person(田中さん) must promote to tian_zhong_san");
            assert_eq!(promoted_person.value()["type"], "Person");
            assert_eq!(
                r3.path().join("facets/work/entities/tian_zhong").exists(),
                attach_to_work,
                "cross-facet Company(田中) must never be attached to work"
            );
        }

        // 4. In select_review_inputs, narrows() runs before endpoint-pair deduplication (`asked`)
        //    so a narrowing variant ("Acme", "Acme Labs") never shadows a valid non-narrowing
        //    variant ("Acme Corp", "Acme Labs") that resolves to the same saved entity.
        let r4 = tempfile::tempdir().unwrap();
        solstone_core_entity::save_entity_identity(
            r4.path(),
            "acme",
            &serde_json::json!({
                "id": "acme",
                "name": "Acme",
                "aka": ["Acme Corp"],
                "type": "Company"
            }),
            None,
        )
        .unwrap();
        let saved4 = solstone_core_entity::load_all_journal_entities(r4.path()).unwrap();
        let eligible4 = vec![serde_json::json!({
            "name": "Acme Labs",
            "slug": "acme_labs",
            "type": "Company",
            "day_count": 3,
            "contexts": []
        })];
        let hints4 = vec![
            ("Acme".to_owned(), "Acme Labs".to_owned()),
            ("Acme Corp".to_owned(), "Acme Labs".to_owned()),
        ];
        let types4 = BTreeMap::from([
            ("Acme".to_owned(), "Company".to_owned()),
            ("Acme Corp".to_owned(), "Company".to_owned()),
            ("Acme Labs".to_owned(), "Company".to_owned()),
        ]);
        let name_days4 = BTreeMap::from([
            ("Acme".to_owned(), 1),
            ("Acme Corp".to_owned(), 1),
            ("Acme Labs".to_owned(), 3),
        ]);
        let selected4 = select_review_inputs(
            eligible4,
            hints4,
            Vec::new(),
            types4,
            name_days4,
            &saved4,
            &solstone_core_entity_matching::PoliteGuards::new(),
            &solstone_core_entity::PairRefusals::default(),
        )
        .unwrap();
        assert_eq!(
            selected4.hints,
            vec![("Acme Corp".to_owned(), "Acme Labs".to_owned())],
            "non-narrowing pair must survive when an earlier-sorted narrowing pair shares endpoints"
        );

        // 5. Department-qualified conflicting role titles across saved entities
        //    (attached { name: "田中", aka: ["田中営業部長"] } + saved "田中営業課長")
        //    must block Layer A polite suppression of recurring Person("田中さん").
        let r5 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r5.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            r5.path(),
            "tian_zhong",
            &serde_json::json!({
                "id": "tian_zhong",
                "name": "田中",
                "aka": ["田中営業部長"],
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            r5.path(),
            "tanaka_sales_kacho",
            &serde_json::json!({
                "id": "tanaka_sales_kacho",
                "name": "田中営業課長",
                "type": "Person"
            }),
            None,
        )
        .unwrap();
        let link5 = r5.path().join("facets/work/entities/tian_zhong");
        fs::create_dir_all(&link5).unwrap();
        fs::write(
            link5.join("entity.json"),
            serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
        )
        .unwrap();
        detect_typed(r5.path(), "20260108", &[("田中さん", "Person")]);
        detect_typed(r5.path(), "20260109", &[("田中さん", "Person")]);
        let inputs5 = build_review_inputs(r5.path(), "work", "20260110").unwrap();
        assert_eq!(
            inputs5.eligible.len(),
            1,
            "department-qualified conflicting titles must block polite suppression of 田中さん: {:?}",
            inputs5.eligible
        );
        assert_eq!(inputs5.eligible[0]["name"], "田中さん");

        // 6. Cross-facet Company("田中") in `home` + 2-day Person("田中") and 2-day
        //    Person("田中さん") / Person("田中部長") in `work`: promoting both Persons and
        //    proposing a merge into "田中" must mint a fresh Person entity (`tian_zhong_2`),
        //    never attach Company("田中") to `work` or target `tian_zhong` in any proposal.
        for (variant_name, use_prepared) in [
            ("田中さん", true),
            ("田中さん", false),
            ("田中部長", true),
            ("田中部長", false),
        ] {
            let r6 = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(r6.path(), "work", "Work", "", "", "", None)
                .unwrap();
            solstone_core_facets::create_facet(r6.path(), "home", "Home", "", "", "", None)
                .unwrap();
            solstone_core_entity::save_entity_identity(
                r6.path(),
                "tian_zhong",
                &serde_json::json!({"id": "tian_zhong", "name": "田中", "type": "Company"}),
                None,
            )
            .unwrap();
            let home_co = r6.path().join("facets/home/entities/tian_zhong");
            fs::create_dir_all(&home_co).unwrap();
            fs::write(
                home_co.join("entity.json"),
                serde_json::json!({"entity_id": "tian_zhong"}).to_string(),
            )
            .unwrap();
            for day in ["20260108", "20260109"] {
                detect_typed(
                    r6.path(),
                    day,
                    &[("田中", "Person"), (variant_name, "Person")],
                );
            }
            let out6 = serde_json::json!({
                "promotions": [
                    { "name": "田中", "promote": true, "description": "Colleague Tanaka", "aliases": [] },
                    { "name": variant_name, "promote": true, "description": "Colleague Tanaka variant", "aliases": [] }
                ],
                "merges": [
                    { "source": variant_name, "canonical": "田中", "evidence": "same person" }
                ]
            })
            .to_string();
            if use_prepared {
                let pt = PreparedTalent::new(
                    "entities:entities_review".to_owned(),
                    serde_json::json!({
                        "day": "20260110",
                        "facet": "work",
                        "type": "generate",
                        "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                );
                let pkt = crate::daily_prepare::freeze(
                    pt,
                    &ExecutionContext {
                        journal: r6.path().to_path_buf(),
                    },
                )
                .unwrap();
                let (thawed, _) = crate::daily_prepare::thaw(&pkt).unwrap();
                let acts =
                    prepare_publication(r6.path(), &out6, "work", "20260110", &thawed).unwrap();
                for action in acts {
                    match action {
                        crate::writers::PreparedDailyAction::Identity { change, .. } => {
                            solstone_core_entity::publish_identity_change(
                                r6.path(),
                                &change,
                                true,
                                || Ok(()),
                                || Ok(()),
                            )
                            .unwrap();
                        }
                        crate::writers::PreparedDailyAction::Attachment { change } => {
                            solstone_core_facets::publish_review_attachment(
                                r6.path(),
                                &change,
                                true,
                                || Ok(()),
                                || Ok(()),
                            )
                            .unwrap();
                        }
                        crate::writers::PreparedDailyAction::MergeProposals { batch, .. } => {
                            solstone_core_entity::publish_merge_proposals(
                                r6.path(),
                                &batch,
                                true,
                                || Ok(()),
                                || Ok(()),
                            )
                            .unwrap();
                        }
                        _ => {}
                    }
                }
            } else {
                apply_result(r6.path(), &out6, "work", "20260110").unwrap();
            }
            let company = solstone_core_entity::read_entity_identity(r6.path(), "tian_zhong")
                .unwrap()
                .expect("Company(田中) must remain intact");
            assert_eq!(company.value()["type"], "Company");
            assert!(
                !r6.path().join("facets/work/entities/tian_zhong").exists(),
                "variant={variant_name} prep={use_prepared}: Company(田中) must never attach to work"
            );
            let person = solstone_core_entity::read_entity_identity(r6.path(), "tian_zhong_2")
                .unwrap()
                .expect("Person(田中) must mint tian_zhong_2");
            assert_eq!(person.value()["type"], "Person");
            assert_eq!(person.value()["name"], "田中");
            let merges =
                solstone_core_entity::load_merge_candidates(r6.path(), Some("work"), None).unwrap();
            assert_eq!(
                merges.len(),
                1,
                "variant={variant_name} prep={use_prepared}: merges={merges:?}"
            );
            assert_eq!(merges[0]["target_slug"], "tian_zhong_2");
            assert_ne!(merges[0]["source_slug"], "tian_zhong");
        }

        // 7. Tier 1 exact-case parity in known_covers_candidate: when both "Ada" and "ada"
        //    are attached, detecting "Ada" resolves uniquely at Tier 1 (not re-queued).
        let r7 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r7.path(), "work", "Work", "", "", "", None).unwrap();
        for (eid, ename) in [("ada", "Ada"), ("ada_2", "ada")] {
            solstone_core_entity::save_entity_identity(
                r7.path(),
                eid,
                &serde_json::json!({"id": eid, "name": ename, "type": "Person"}),
                None,
            )
            .unwrap();
            let link = r7.path().join(format!("facets/work/entities/{eid}"));
            fs::create_dir_all(&link).unwrap();
            fs::write(
                link.join("entity.json"),
                serde_json::json!({"entity_id": eid}).to_string(),
            )
            .unwrap();
        }
        detect_typed(r7.path(), "20260108", &[("Ada", "Person")]);
        detect_typed(r7.path(), "20260109", &[("Ada", "Person")]);
        let inputs7 = build_review_inputs(r7.path(), "work", "20260110").unwrap();
        assert!(
            inputs7.eligible.is_empty(),
            "exact-case Tier 1 match must cover Ada even when ada is also attached: {:?}",
            inputs7.eligible
        );

        // 8. Slug fallback in prepare_publication and apply_result rejects same-slug
        //    transliteration hallucinations (eligible has only 杉本, model outputs 山本).
        for use_prepared in [true, false] {
            let r8 = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(r8.path(), "work", "Work", "", "", "", None)
                .unwrap();
            detect_typed(r8.path(), "20260108", &[("杉本", "Person")]);
            detect_typed(r8.path(), "20260109", &[("杉本", "Person")]);
            let hallucinated = serde_json::json!({
                "promotions": [
                    { "name": "山本", "promote": true, "description": "Wrong person description", "aliases": [] }
                ],
                "merges": []
            })
            .to_string();
            if use_prepared {
                let pt = PreparedTalent::new(
                    "entities:entities_review".to_owned(),
                    serde_json::json!({
                        "day": "20260110",
                        "facet": "work",
                        "type": "generate",
                        "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
                    })
                    .as_object()
                    .unwrap()
                    .clone(),
                );
                let pkt = crate::daily_prepare::freeze(
                    pt,
                    &ExecutionContext {
                        journal: r8.path().to_path_buf(),
                    },
                )
                .unwrap();
                let (thawed, _) = crate::daily_prepare::thaw(&pkt).unwrap();
                let acts =
                    prepare_publication(r8.path(), &hallucinated, "work", "20260110", &thawed)
                        .unwrap();
                assert!(
                    !acts.iter().any(|action| matches!(
                        action,
                        crate::writers::PreparedDailyAction::Identity { .. }
                            | crate::writers::PreparedDailyAction::Attachment { .. }
                    )),
                    "prepare_publication must not promote 杉本 from hallucinated 山本"
                );
            } else {
                apply_result(r8.path(), &hallucinated, "work", "20260110").unwrap();
                assert!(
                    solstone_core_entity::load_all_journal_entities(r8.path())
                        .unwrap()
                        .is_empty(),
                    "apply_result must not promote 杉本 from hallucinated 山本"
                );
            }
        }

        // 9. Colliding-principal parity in known_covers_candidate and resolve_saved_endpoint_id:
        //    principal Person("Alice Smith") + colleague Person("Alice Smith님") must keep
        //    recurring "Alice Smith 씨" visible in review and refuse polite endpoint resolution.
        let r9 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r9.path(), "work", "Work", "", "", "", None).unwrap();
        for (id, value) in [
            (
                "alice_owner",
                serde_json::json!({"id":"alice_owner","name":"Alice Smith","type":"Person","is_principal":true}),
            ),
            (
                "alice_colleague",
                serde_json::json!({"id":"alice_colleague","name":"Alice Smith님","type":"Person"}),
            ),
        ] {
            solstone_core_entity::save_entity_identity(r9.path(), id, &value, None).unwrap();
            solstone_core_facets::save_facet_entity_link(
                r9.path(),
                "work",
                id,
                id,
                &serde_json::Map::new(),
            )
            .unwrap();
        }
        detect_typed(r9.path(), "20260108", &[("Alice Smith 씨", "Person")]);
        detect_typed(r9.path(), "20260109", &[("Alice Smith 씨", "Person")]);
        let r9_inputs = build_review_inputs(r9.path(), "work", "20260110").unwrap();
        assert!(
            r9_inputs
                .eligible
                .iter()
                .any(|item| item["name"] == "Alice Smith 씨"),
            "colliding-principal base must not silently suppress Alice Smith 씨 in known_covers_candidate: {:?}",
            r9_inputs.eligible
        );
        let r9_entities = solstone_core_entity::load_all_journal_entities(r9.path()).unwrap();
        let r9_owner = solstone_core_entity::journal_identity_names(r9.path());
        let r9_guards = saved_polite_guards(&r9_entities, r9_owner.iter().map(String::as_str));
        assert_eq!(
            resolve_saved_endpoint_id("Alice Smith 씨", Some("Person"), &r9_entities, &r9_guards),
            None,
            "colliding-principal base must not resolve onto colleague in resolve_saved_endpoint_id"
        );

        // 10. Parity across facet-hidden (`detached_by: "hide"`) blocked titled Person,
        //     untyped legacy Person, and unpromoted configured owner in config/journal.json.
        let r10 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r10.path(), "work", "Work", "", "", "", None).unwrap();
        std::fs::create_dir_all(r10.path().join("config")).unwrap();
        std::fs::write(
            r10.path().join("config/journal.json"),
            serde_json::json!({"identity":{"name":"김민수"}}).to_string(),
        )
        .unwrap();
        // Blocked titled Person hidden in `work` via `detached_by: "hide"` + live untyped legacy `山田課長`.
        solstone_core_entity::save_entity_identity(
            r10.path(),
            "yamada_bucho",
            &serde_json::json!({"id":"yamada_bucho","name":"山田","aka":["山田部長"],"type":"Person","blocked":true}),
            None,
        )
        .unwrap();
        let hide_dir = r10.path().join("facets/work/entities/yamada_bucho");
        std::fs::create_dir_all(&hide_dir).unwrap();
        std::fs::write(
            hide_dir.join("entity.json"),
            serde_json::json!({"entity_id":"yamada_bucho","detached":true,"detached_by":"hide"})
                .to_string(),
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            r10.path(),
            "yamada_kacho",
            &serde_json::json!({"id":"yamada_kacho","name":"山田課長"}),
            None,
        )
        .unwrap();
        // Saved colleague sharing configured (unpromoted) owner name "김민수".
        solstone_core_entity::save_entity_identity(
            r10.path(),
            "kim_colleague",
            &serde_json::json!({"id":"kim_colleague","name":"김민수님","type":"Person"}),
            None,
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            r10.path(),
            "work",
            "kim_colleague",
            "kim_colleague",
            &serde_json::Map::new(),
        )
        .unwrap();
        detect_typed(
            r10.path(),
            "20260108",
            &[("山田さん", "Person"), ("김민수 씨", "Person")],
        );
        detect_typed(
            r10.path(),
            "20260109",
            &[("山田さん", "Person"), ("김민수 씨", "Person")],
        );
        let r10_inputs = build_review_inputs(r10.path(), "work", "20260110").unwrap();
        assert!(
            r10_inputs
                .eligible
                .iter()
                .any(|item| item["name"] == "山田さん"),
            "facet-hidden blocked 山田部長 + untyped 山田課長 must keep 山田さん visible: {:?}",
            r10_inputs.eligible
        );
        assert!(
            r10_inputs
                .eligible
                .iter()
                .any(|item| item["name"] == "김민수 씨"),
            "configured unpromoted owner 김민수 must guard saved colleague 김민수님 from suppressing 김민수 씨: {:?}",
            r10_inputs.eligible
        );
        let r10_entities = solstone_core_entity::load_all_journal_entities(r10.path()).unwrap();
        let r10_owner = solstone_core_entity::journal_identity_names(r10.path());
        let r10_guards = saved_polite_guards(&r10_entities, r10_owner.iter().map(String::as_str));
        assert_eq!(
            resolve_saved_endpoint_id("김민수 씨", Some("Person"), &r10_entities, &r10_guards),
            None,
            "configured unpromoted owner must guard colleague in resolve_saved_endpoint_id"
        );

        // 11. Colliding-principal base (`is_blocked_principal_base`) must block
        //     pure polite pairs (`김민수 씨` + `김민수님`) AND polite-vs-titled
        //     pairs (`김민수 씨` + `김민수 과장님`) from leaking through
        //     `is_person_title_hint` in `build_review_inputs`.
        let r11 = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(r11.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            r11.path(),
            "kim_owner",
            &serde_json::json!({"id":"kim_owner","name":"김민수","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            r11.path(),
            "kim_colleague_mgr",
            &serde_json::json!({"id":"kim_colleague_mgr","name":"김민수 과장","type":"Person"}),
            None,
        )
        .unwrap();
        detect_typed(
            r11.path(),
            "20260108",
            &[
                ("김민수 씨", "Person"),
                ("김민수님", "Person"),
                ("김민수 과장님", "Person"),
            ],
        );
        detect_typed(
            r11.path(),
            "20260109",
            &[
                ("김민수 씨", "Person"),
                ("김민수님", "Person"),
                ("김민수 과장님", "Person"),
            ],
        );
        let r11_inputs = build_review_inputs(r11.path(), "work", "20260110").unwrap();
        assert!(
            r11_inputs.hints.is_empty(),
            "colliding-principal polite pairs must emit zero review hints: {:?}",
            r11_inputs.hints
        );
    }
}

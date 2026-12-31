// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Resolution boundary that records entity-name ambiguities.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::path::Path;

use serde_json::{Value, json};

use solstone_core_entity_matching::{
    ConfidentMatcher, EntityNameCandidate, EntityNameMatchOutcome, MatchTier, NameMatcher, NameOf,
    PoliteCandidateMeta, PoliteGuards, candidate_has_role_title_mismatch, char_len,
    find_matching_entity_detailed, first_word_match, matchable_resolution_query,
    normalize_resolution_query, polite_heuristic_veto_untyped, prefix_token_match,
    single_token_first_word_match, token_sort, token_subset_match, vowel_signs_differ,
};

use crate::{
    AmbiguityObservation, EntityStoreError, EntityTrustLockError, EntityWriteError,
    hold_entity_trust_lock, load_resolved_ambiguity_choice,
};

/// One caller-supplied entity available for resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityResolutionEntity {
    pub id: Option<String>,
    pub name: String,
    pub aka: Vec<String>,
    pub emails: Vec<String>,
    pub blocked: bool,
}

/// One ranked candidate retained in an ambiguous resolution result.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolutionCandidate {
    pub id: String,
    pub name: String,
    pub tier: MatchTier,
    pub score: f64,
}

impl ResolutionCandidate {
    fn to_value(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "tier": i64::from(self.tier as u8),
            "score": self.score,
        })
    }
}

/// Result category for an entity-resolution attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityResolutionOutcome {
    Resolved,
    Ambiguous,
    NoMatch,
}

/// Result of resolving one query against the caller-supplied entity slice.
#[derive(Debug, Clone, PartialEq)]
pub struct EntityResolution {
    pub outcome: EntityResolutionOutcome,
    pub entity_index: Option<usize>,
    pub tier: Option<MatchTier>,
    pub candidates: Vec<ResolutionCandidate>,
    pub ambiguity_id: Option<String>,
    /// The owner has answered this name, about someone or something else. A
    /// caller that records the question itself must not: it would take the
    /// answer's row.
    pub keeps_answer: bool,
    /// The question is whether a person's name is a shorter or other spelling
    /// of someone's, which [`possible_person_origin`] says in its record.
    pub possible_person: bool,
}

/// Failure while resolving an entity name or recording an ambiguous result.
#[derive(Debug)]
pub enum EntityResolutionError {
    TrustLock(EntityTrustLockError),
    Read(EntityStoreError),
    Write(EntityWriteError),
    /// A recorded choice names an ID absent from the entities slice supplied to
    /// this call; it does not mean that the entity is absent from the journal.
    ResolvedChoiceEntityAbsent {
        ambiguity_id: String,
        entity_id: String,
    },
    ResolvedChoiceEntityBlocked {
        ambiguity_id: String,
        entity_id: String,
    },
}

impl fmt::Display for EntityResolutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TrustLock(error) => error.fmt(formatter),
            Self::Read(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::ResolvedChoiceEntityAbsent {
                ambiguity_id,
                entity_id,
            } => write!(
                formatter,
                "resolved ambiguity {ambiguity_id} names entity {entity_id:?} absent from this resolution call"
            ),
            Self::ResolvedChoiceEntityBlocked {
                ambiguity_id,
                entity_id,
            } => write!(
                formatter,
                "resolved ambiguity {ambiguity_id} names hidden entity {entity_id:?}"
            ),
        }
    }
}

impl Error for EntityResolutionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TrustLock(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::ResolvedChoiceEntityAbsent { .. } | Self::ResolvedChoiceEntityBlocked { .. } => {
                None
            }
        }
    }
}

impl From<EntityTrustLockError> for EntityResolutionError {
    fn from(error: EntityTrustLockError) -> Self {
        Self::TrustLock(error)
    }
}

impl From<EntityStoreError> for EntityResolutionError {
    fn from(error: EntityStoreError) -> Self {
        Self::Read(error)
    }
}

impl From<EntityWriteError> for EntityResolutionError {
    fn from(error: EntityWriteError) -> Self {
        Self::Write(error)
    }
}

/// Rank retained candidates by similarity, then raw name and ID.
pub(crate) fn rank_resolution_candidates(
    query: &str,
    tier: MatchTier,
    entities: &[&EntityResolutionEntity],
) -> Vec<ResolutionCandidate> {
    let mut by_id = BTreeMap::new();
    for entity in entities {
        let Some(id) = entity.id.as_deref().filter(|id| !id.is_empty()) else {
            continue;
        };
        if entity.name.is_empty() {
            continue;
        }
        by_id.entry(id).or_insert(*entity);
    }

    let mut candidates: Vec<_> = by_id
        .into_iter()
        .map(|(id, entity)| ResolutionCandidate {
            id: id.to_owned(),
            name: entity.name.clone(),
            tier,
            score: candidate_similarity_score(query, entity),
        })
        .collect();
    candidates.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.id.cmp(&right.id))
    });
    candidates
}

/// Collect all low-confidence candidates without the matcher's uniqueness guards.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn collect_low_confidence_candidates(
    match_query: &str,
    entities: &[EntityResolutionEntity],
    fuzzy_threshold: f64,
) -> (Option<MatchTier>, Vec<ResolutionCandidate>) {
    collect_low_confidence_candidates_with_polite(
        match_query,
        entities,
        None,
        NameOf::UNKNOWN,
        fuzzy_threshold,
    )
}

pub(crate) fn collect_low_confidence_candidates_with_polite(
    match_query: &str,
    entities: &[EntityResolutionEntity],
    polite_guard: Option<&ConfidentMatcher>,
    asked: NameOf,
    fuzzy_threshold: f64,
) -> (Option<MatchTier>, Vec<ResolutionCandidate>) {
    if match_query.is_empty() || entities.is_empty() {
        return (None, Vec::new());
    }

    let normalized_query = normalize_resolution_query(match_query);
    let candidate_vetoed = |index: usize, entity: &EntityResolutionEntity| {
        let forms: Vec<String> = std::iter::once(entity.name.as_str())
            .chain(entity.aka.iter().map(String::as_str))
            .filter(|form| !form.is_empty())
            .map(str::to_owned)
            .collect();
        candidate_has_role_title_mismatch(match_query, &forms)
            || match polite_guard {
                Some(guard) => {
                    guard.is_another_person(index, match_query, &forms)
                        || guard.vetoes_polite_heuristic(
                            index,
                            &normalized_query,
                            &forms,
                            asked.allows_polite(),
                        )
                }
                None => {
                    forms
                        .iter()
                        .any(|form| vowel_signs_differ(match_query, form))
                        || polite_heuristic_veto_untyped(&normalized_query, &forms)
                }
            }
    };

    if char_len(match_query) >= 3 {
        let first_word_matches: Vec<_> = entities
            .iter()
            .enumerate()
            .filter(|(_, entity)| first_word_match(&normalized_query, &entity.name))
            .collect();
        if !first_word_matches.is_empty() {
            let allowed: Vec<_> = first_word_matches
                .into_iter()
                .filter_map(|(index, entity)| (!candidate_vetoed(index, entity)).then_some(entity))
                .collect();
            return if allowed.is_empty() {
                (None, Vec::new())
            } else {
                (
                    Some(MatchTier::FirstWord),
                    rank_resolution_candidates(match_query, MatchTier::FirstWord, &allowed),
                )
            };
        }

        let query_first = match_query
            .split_whitespace()
            .next()
            .map(normalize_resolution_query);
        if let Some(query_first) = query_first
            && query_first != normalized_query
            && char_len(&query_first) >= 3
        {
            let long_to_short_matches: Vec<_> = entities
                .iter()
                .enumerate()
                .filter(|(_, entity)| single_token_first_word_match(&query_first, &entity.name))
                .collect();
            if !long_to_short_matches.is_empty() {
                let allowed: Vec<_> = long_to_short_matches
                    .into_iter()
                    .filter_map(|(index, entity)| {
                        (!candidate_vetoed(index, entity)).then_some(entity)
                    })
                    .collect();
                return if allowed.is_empty() {
                    (None, Vec::new())
                } else {
                    (
                        Some(MatchTier::FirstWord),
                        rank_resolution_candidates(match_query, MatchTier::FirstWord, &allowed),
                    )
                };
            }
        }
    }

    let subset_matches: Vec<_> = entities
        .iter()
        .enumerate()
        .filter(|(_, entity)| {
            !entity.name.is_empty()
                && token_subset_match(&normalized_query, &normalize_resolution_query(&entity.name))
        })
        .collect();
    if !subset_matches.is_empty() {
        let allowed: Vec<_> = subset_matches
            .into_iter()
            .filter_map(|(index, entity)| (!candidate_vetoed(index, entity)).then_some(entity))
            .collect();
        return if allowed.is_empty() {
            (None, Vec::new())
        } else {
            (
                Some(MatchTier::TokenSubset),
                rank_resolution_candidates(match_query, MatchTier::TokenSubset, &allowed),
            )
        };
    }

    let prefix_matches: Vec<_> = entities
        .iter()
        .enumerate()
        .filter(|(_, entity)| {
            !entity.name.is_empty()
                && prefix_token_match(&normalized_query, &normalize_resolution_query(&entity.name))
        })
        .collect();
    if !prefix_matches.is_empty() {
        let allowed: Vec<_> = prefix_matches
            .into_iter()
            .filter_map(|(index, entity)| (!candidate_vetoed(index, entity)).then_some(entity))
            .collect();
        return if allowed.is_empty() {
            (None, Vec::new())
        } else {
            (
                Some(MatchTier::Prefix),
                rank_resolution_candidates(match_query, MatchTier::Prefix, &allowed),
            )
        };
    }

    if char_len(match_query) >= 4 {
        let fuzzy_scored: Vec<_> = entities
            .iter()
            .enumerate()
            .filter_map(|(index, entity)| {
                let score = candidate_similarity_score(match_query, entity);
                (score >= fuzzy_threshold).then_some((index, entity, score))
            })
            .collect();
        if !fuzzy_scored.is_empty() {
            let best_score = fuzzy_scored
                .iter()
                .map(|(_, _, score)| *score)
                .fold(f64::NEG_INFINITY, f64::max);
            if fuzzy_scored.iter().any(|(index, entity, score)| {
                *score == best_score && candidate_vetoed(*index, entity)
            }) {
                return (None, Vec::new());
            }
            let allowed: Vec<_> = fuzzy_scored
                .into_iter()
                .filter_map(|(index, entity, _)| {
                    (!candidate_vetoed(index, entity)).then_some(entity)
                })
                .collect();
            return if allowed.is_empty() {
                (None, Vec::new())
            } else {
                (
                    Some(MatchTier::Fuzzy),
                    rank_resolution_candidates(match_query, MatchTier::Fuzzy, &allowed),
                )
            };
        }
    }

    (None, Vec::new())
}

/// Resolve a query, recording an ambiguity in mutation mode.
///
/// Fail-closed with respect to Layer A polite matching so untyped or mixed-type
/// callers (such as archive merges and entity seeding) never cross-match
/// `Person("田中さん")` against `Company("田中")`. Callers with typed
/// candidate metadata opt in via [`record_entity_resolution_with_polite_meta`].
pub fn record_entity_resolution(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
) -> Result<EntityResolution, EntityResolutionError> {
    record_entity_resolution_checked(
        journal_root,
        query,
        entities,
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        &|| Ok(()),
    )
}

/// Guarded Layer A polite-aware variant of [`record_entity_resolution`].
///
/// Pass `polite_guards: Some(&guards)` when whole-journal [`PoliteGuards`] have
/// already been loaded; passing `None` loads whole-journal guards from
/// `journal_root` and merges `entities` so facet- or day-scoped callers remain
/// guarded against cross-facet conflicting titles and colliding principals.
/// `asked` says what the name was said of: a person's name never resolves to a
/// place, nor a place's to a person. Pass [`NameOf::as_written`] when a mutating
/// caller keeps Layer A polite matching off while still enforcing
/// [`ConfidentMatcher::vetoes_polite_heuristic`] against 4+ character
/// cross-type/guarded polite pairs in Tiers 5-8 and low-confidence candidate
/// collection.
#[allow(clippy::too_many_arguments)]
pub fn record_entity_resolution_with_polite_meta(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    polite_meta: &[PoliteCandidateMeta],
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
) -> Result<EntityResolution, EntityResolutionError> {
    record_entity_resolution_impl(
        journal_root,
        query,
        entities,
        Some(polite_meta),
        polite_guards,
        asked,
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        false,
        &|| Ok(()),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn record_entity_resolution_checked(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EntityResolution, EntityResolutionError> {
    record_entity_resolution_impl(
        journal_root,
        query,
        entities,
        None,
        None,
        NameOf::UNKNOWN.as_written(),
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        false,
        checkpoint,
    )
}

/// Resolve a query using names, aliases, emails, and name-derived slugs only.
///
/// Written entity IDs are never treated as match evidence in this mode. This
/// prevents an unrelated entity ID from resolving merely because it equals the
/// query's derived slug.
pub fn record_entity_resolution_from_name_evidence(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
) -> Result<EntityResolution, EntityResolutionError> {
    record_entity_resolution_impl(
        journal_root,
        query,
        entities,
        None,
        None,
        NameOf::UNKNOWN.as_written(),
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        true,
        &|| Ok(()),
    )
}

/// Guarded Layer A polite-aware variant of
/// [`record_entity_resolution_from_name_evidence`].
#[allow(clippy::too_many_arguments)]
pub fn record_entity_resolution_from_name_evidence_with_polite_meta(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    polite_meta: &[PoliteCandidateMeta],
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
) -> Result<EntityResolution, EntityResolutionError> {
    record_entity_resolution_impl(
        journal_root,
        query,
        entities,
        Some(polite_meta),
        polite_guards,
        asked,
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        true,
        &|| Ok(()),
    )
}

/// [`record_entity_resolution_from_name_evidence_with_polite_meta`] that only
/// reads, and never answers with an entity `ruled_out` marks, whatever the
/// match would rest on. `ruled_out` goes by position in `entities`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_name_evidence_ruling_out(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    ruled_out: &[bool],
    polite_meta: &[PoliteCandidateMeta],
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
) -> Result<EntityResolution, EntityResolutionError> {
    resolve_impl(
        journal_root,
        query,
        entities,
        ruled_out,
        Some(polite_meta),
        polite_guards,
        asked,
        scope,
        origin,
        fuzzy_threshold,
        true,
        true,
        &|| Ok(()),
    )
}

/// What [`activity_name`] finds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActivityName {
    pub entity_id: Option<String>,
    /// The owner has said who this name is in this facet. With no
    /// `entity_id`, that is nobody to link: never look for the next one along.
    pub answered: bool,
}

/// Who a name in one of a facet's activities is.
///
/// The owner's answer comes first: when the owner has said who this name is in
/// this facet, that is the result, whatever the day's text named. An answer
/// that names someone merged away since names their survivor. One that names a
/// hidden entity, or one that is gone with nobody standing for it, links the
/// name to no one. ⛔ A merged or deleted id is never the result just because
/// a detection made that id again from the name.
///
/// Any other name is matched against the day's detected names.
pub fn resolve_activity_name(
    journal_root: &Path,
    query: &str,
    detected: &[EntityResolutionEntity],
    facet: &str,
    origin: Value,
    fuzzy_threshold: f64,
) -> Result<Option<String>, EntityResolutionError> {
    activity_name(
        journal_root,
        query,
        detected,
        facet,
        origin,
        fuzzy_threshold,
    )
    .map(|name| name.entity_id)
}

/// [`resolve_activity_name`], and whether the owner's answer decided it.
pub fn activity_name(
    journal_root: &Path,
    query: &str,
    detected: &[EntityResolutionEntity],
    facet: &str,
    origin: Value,
    fuzzy_threshold: f64,
) -> Result<ActivityName, EntityResolutionError> {
    activity_name_impl(
        journal_root,
        query,
        detected,
        None,
        None,
        NameOf::UNKNOWN.as_written(),
        facet,
        origin,
        fuzzy_threshold,
    )
}

/// Guarded Layer A polite-aware variant of [`activity_name`] for callers whose
/// candidate slice carries typed [`PoliteCandidateMeta`] (for example
/// `Person`-only participation rosters or typed day-detected rows).
#[allow(clippy::too_many_arguments)]
pub fn activity_name_with_polite_meta(
    journal_root: &Path,
    query: &str,
    detected: &[EntityResolutionEntity],
    polite_meta: &[PoliteCandidateMeta],
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    facet: &str,
    origin: Value,
    fuzzy_threshold: f64,
) -> Result<ActivityName, EntityResolutionError> {
    activity_name_impl(
        journal_root,
        query,
        detected,
        Some(polite_meta),
        polite_guards,
        asked,
        facet,
        origin,
        fuzzy_threshold,
    )
}

/// `origin` as a question about a possible person records it, so an answer
/// stays with the observations that prompted it.
pub fn possible_person_origin(origin: &Value) -> Value {
    let mut origin = origin.clone();
    if let Some(origin) = origin.as_object_mut() {
        origin.insert("name_evidence".into(), Value::from("possible_person"));
    }
    origin
}

/// `entities` with the ones `blank` picks left blank: a blank one matches
/// nothing, and every position still holds.
fn blank_where(
    entities: &[EntityResolutionEntity],
    blank: impl Fn(usize) -> bool,
) -> Cow<'_, [EntityResolutionEntity]> {
    if !(0..entities.len()).any(&blank) {
        return Cow::Borrowed(entities);
    }
    let blanked = |(index, entity): (usize, &EntityResolutionEntity)| {
        if !blank(index) {
            return entity.clone();
        }
        EntityResolutionEntity {
            id: None,
            name: String::new(),
            aka: Vec::new(),
            emails: Vec::new(),
            blocked: entity.blocked,
        }
    };
    Cow::Owned(entities.iter().enumerate().map(blanked).collect())
}

// Keep a confirmation on the observations that prompted it. A later
// namesake with this exact spelling can still answer for a new observation.
fn answer_applies(root: &Path, row: &Value, origin: &Value) -> Result<bool, EntityResolutionError> {
    let Some(origins) = row["origins"].as_array() else {
        return Ok(true);
    };
    if !origins
        .iter()
        .any(|o| o["name_evidence"] == "possible_person")
    {
        return Ok(true);
    }
    if origins.contains(&possible_person_origin(origin)) {
        return Ok(true);
    }
    // A day's detections can be empty even when someone else now has
    // this exact name. Check the saved roster before reusing the answer.
    let query = row["normalized_query"].as_str().unwrap_or_default();
    let saved = crate::load_all_journal_entities(root).map_err(EntityResolutionError::Read)?;
    let answered = row["resolved_entity_id"].as_str().and_then(|chosen| {
        answered_or_survivor(root, chosen, |id| {
            saved
                .iter()
                .map(|person| &person.id)
                .find(|held| *held == id)
        })
    });
    Ok(!saved.iter().any(|person| {
        if !crate::entity_type_is_person(person.entity_type())
            || person.is_blocked()
            || Some(&person.id) == answered
        {
            return false;
        }
        let person = person.resolution_entity();
        std::iter::once(&person.name)
            .chain(&person.aka)
            .any(|s| normalize_resolution_query(s) == query)
    }))
}

#[allow(clippy::too_many_arguments)]
fn activity_name_impl(
    journal_root: &Path,
    query: &str,
    detected: &[EntityResolutionEntity],
    polite_meta: Option<&[PoliteCandidateMeta]>,
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    facet: &str,
    origin: Value,
    fuzzy_threshold: f64,
) -> Result<ActivityName, EntityResolutionError> {
    let scope = serde_json::json!({"kind":"facet","facet":facet});
    let written = normalize_resolution_query(query);
    if let Some(row) = load_resolved_ambiguity_choice(journal_root, &scope, &written)?
        && answer_applies(journal_root, &row, &origin)?
        && let Some(answer) = row["resolved_entity_id"].as_str()
        && !answer_is_about_another(journal_root, answer, &written, asked, detected, polite_meta)?
    {
        return Ok(ActivityName {
            entity_id: answered_entity(journal_root, answer, detected)?,
            answered: true,
        });
    }
    let result = match polite_meta {
        Some(meta) => record_entity_resolution_with_polite_meta(
            journal_root,
            query,
            detected,
            meta,
            polite_guards,
            asked,
            scope,
            origin,
            fuzzy_threshold,
            false,
        )?,
        None => record_entity_resolution(
            journal_root,
            query,
            detected,
            scope,
            origin,
            fuzzy_threshold,
            false,
        )?,
    };
    Ok(ActivityName {
        entity_id: (result.outcome == EntityResolutionOutcome::Resolved)
            .then(|| {
                result
                    .entity_index
                    .and_then(|index| detected[index].id.clone())
            })
            .flatten(),
        answered: false,
    })
}

/// Whether the owner's answer about the name `written` says nothing about what
/// `asked` is. An answer that "Austin" is the city is never about a person. One
/// that "Atlas" is the tool isn't either, once a person is called Atlas.
///
/// `entities` is the caller's own list, which the journal may not hold, and the
/// answer may not be on it.
fn answer_is_about_another(
    journal_root: &Path,
    entity_id: &str,
    written: &str,
    asked: NameOf,
    entities: &[EntityResolutionEntity],
    polite_meta: Option<&[PoliteCandidateMeta]>,
) -> Result<bool, EntityResolutionError> {
    if asked.is_unknown() {
        return Ok(false);
    }
    let has_the_name = |entity: &EntityResolutionEntity, meta: PoliteCandidateMeta| {
        !entity.blocked
            && !asked.is_across(meta)
            && std::iter::once(&entity.name)
                .chain(&entity.aka)
                .any(|name| normalize_resolution_query(name) == written)
    };
    let listed = answered_or_survivor(journal_root, entity_id, |id| {
        entities
            .iter()
            .position(|entity| entity.id.as_deref() == Some(id))
    })
    .and_then(|index| polite_meta?.get(index).copied());
    if let Some(answer) = listed {
        if asked.leaves_out(answer) {
            return Ok(true);
        }
        if !asked.is_across(answer) {
            return Ok(false);
        }
    }
    if listed.is_some()
        && entities
            .iter()
            .zip(polite_meta.unwrap_or_default())
            .any(|(entity, meta)| has_the_name(entity, *meta))
    {
        return Ok(true);
    }
    let saved =
        crate::load_all_journal_entities(journal_root).map_err(EntityResolutionError::Read)?;
    let meta_of = |entity: &crate::JournalEntity| {
        PoliteCandidateMeta::typed(entity.entity_type(), entity.is_principal())
    };
    let answer = listed.or_else(|| {
        answered_or_survivor(journal_root, entity_id, |id| {
            saved.iter().find(|entity| entity.id == id)
        })
        .map(meta_of)
    });
    Ok(answer.is_some_and(|answer| {
        asked.leaves_out(answer)
            || (asked.is_across(answer)
                && saved
                    .iter()
                    .any(|entity| has_the_name(&entity.resolution_entity(), meta_of(entity))))
    }))
}

/// The entity an answer in a facet's activities stands for now.
fn answered_entity(
    journal_root: &Path,
    entity_id: &str,
    detected: &[EntityResolutionEntity],
) -> Result<Option<String>, EntityResolutionError> {
    let entities =
        crate::load_all_journal_entities(journal_root).map_err(EntityResolutionError::Read)?;
    if let Some(entity) = answered_or_survivor(journal_root, entity_id, |id| {
        entities.iter().find(|entity| entity.id == id)
    }) {
        return Ok((!entity.is_blocked()).then(|| entity.id.clone()));
    }
    // Merged or deleted with nobody standing for it, or the record of that
    // can't be read. An id the journal never held is only as good as the day's
    // own detection of it.
    let never_held = matches!(crate::retired_state(journal_root, entity_id), Ok(None));
    Ok((never_held
        && detected
            .iter()
            .any(|entity| entity.id.as_deref() == Some(entity_id) && !entity.blocked))
    .then(|| entity_id.to_owned()))
}

/// Resolve a query against the supplied entity slice.
///
/// A high-confidence collision is returned with `ambiguity_id: None`: it is
/// reported in-process but deliberately not recorded, because the shared
/// ambiguity artifact cannot carry high-confidence tiers. Low-confidence
/// ambiguities keep their existing durable-recording behavior.
#[allow(clippy::too_many_arguments)]
fn record_entity_resolution_impl(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    polite_meta: Option<&[PoliteCandidateMeta]>,
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
    name_evidence_only: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EntityResolution, EntityResolutionError> {
    resolve_impl(
        journal_root,
        query,
        entities,
        &[],
        polite_meta,
        polite_guards,
        asked,
        scope,
        origin,
        fuzzy_threshold,
        read_only,
        name_evidence_only,
        checkpoint,
    )
}

#[allow(clippy::too_many_arguments)]
fn resolve_impl(
    journal_root: &Path,
    query: &str,
    entities: &[EntityResolutionEntity],
    ruled_out: &[bool],
    polite_meta: Option<&[PoliteCandidateMeta]>,
    polite_guards: Option<&PoliteGuards>,
    asked: NameOf,
    scope: Value,
    origin: Value,
    fuzzy_threshold: f64,
    read_only: bool,
    name_evidence_only: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<EntityResolution, EntityResolutionError> {
    if query.trim().is_empty() {
        return Ok(no_match());
    }

    let _trust = (!read_only)
        .then(|| hold_entity_trust_lock(journal_root))
        .transpose()?;
    checkpoint().map_err(|detail| {
        EntityResolutionError::Write(EntityWriteError::PublicationRefused(detail))
    })?;
    let normalized_query = normalize_resolution_query(query);
    let match_query = matchable_resolution_query(query);
    let is_placeholder = matches!(
        origin.get("lane").and_then(Value::as_str),
        Some("apps.speakers.attribution" | "talent.speaker_attribution")
    ) && crate::is_placeholder_query(&normalized_query);

    let mut keeps_answer = false;
    if !is_placeholder
        && let Some(row) = load_resolved_ambiguity_choice(journal_root, &scope, &normalized_query)?
    {
        // A day may only have detected the earlier person. A new origin
        // must never be added to an answer that does not apply to it.
        let applies = answer_applies(journal_root, &row, &origin)?;
        let ambiguity_id = row
            .get("ambiguity_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let entity_id = row
            .get("resolved_entity_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        // An answer naming someone merged away since names their survivor.
        let answered = answered_or_survivor(journal_root, &entity_id, |id| {
            entities
                .iter()
                .position(|entity| entity.id.as_deref() == Some(id))
        });
        let about_another = answer_is_about_another(
            journal_root,
            &entity_id,
            &normalized_query,
            asked,
            entities,
            polite_meta,
        )?;
        let ruled_out = answered.is_some_and(|index| ruled_out.get(index) == Some(&true));
        keeps_answer = !applies || about_another || ruled_out;
        if !keeps_answer {
            let Some(entity_index) = answered else {
                return Err(EntityResolutionError::ResolvedChoiceEntityAbsent {
                    ambiguity_id,
                    entity_id,
                });
            };
            if entities[entity_index].blocked {
                return Err(EntityResolutionError::ResolvedChoiceEntityBlocked {
                    ambiguity_id,
                    entity_id,
                });
            }
            return Ok(EntityResolution {
                outcome: EntityResolutionOutcome::Resolved,
                entity_index: Some(entity_index),
                tier: None,
                candidates: Vec::new(),
                ambiguity_id: None,
                keeps_answer,
                possible_person: false,
            });
        }
    }

    if entities.is_empty() {
        return Ok(no_match());
    }

    let entities = blank_where(entities, |index| ruled_out.get(index) == Some(&true));
    let entities = entities.as_ref();
    let candidates: Vec<_> = entities
        .iter()
        .map(|entity| EntityNameCandidate {
            id: if name_evidence_only {
                None
            } else {
                entity.id.clone()
            },
            name: entity.name.clone(),
            aka: entity.aka.clone(),
            emails: entity.emails.clone(),
        })
        .collect();
    let effective_guards = match polite_meta {
        Some(meta) => Some(match polite_guards {
            Some(guards) => guards.clone(),
            None => {
                let mut guards = crate::load_journal_polite_guards(journal_root)
                    .map_err(EntityResolutionError::Read)?;
                for (entity, m) in entities.iter().zip(meta.iter()) {
                    if !m.is_person || entity.name.is_empty() {
                        continue;
                    }
                    let forms = std::iter::once(entity.name.as_str())
                        .chain(entity.aka.iter().map(String::as_str));
                    if entity.blocked {
                        guards.record_blocked_person_forms(forms);
                    } else {
                        guards.record_person_forms(m.is_principal, forms);
                    }
                }
                guards
            }
        }),
        None => None,
    };
    if !is_placeholder {
        let outcome = match (polite_meta, effective_guards.as_ref()) {
            (Some(meta), Some(guards)) => {
                NameMatcher::with_explicit_polite_guards(&candidates, meta, guards.clone())
                    .find_detailed_for(&match_query, fuzzy_threshold, asked)
            }
            _ => find_matching_entity_detailed(&match_query, &candidates, fuzzy_threshold),
        };
        match outcome {
            EntityNameMatchOutcome::Matched {
                candidate_index,
                tier,
            } if tier.is_high_confidence() => {
                return Ok(EntityResolution {
                    outcome: EntityResolutionOutcome::Resolved,
                    entity_index: Some(candidate_index),
                    tier: Some(tier),
                    candidates: Vec::new(),
                    ambiguity_id: None,
                    keeps_answer,
                    possible_person: false,
                });
            }
            EntityNameMatchOutcome::Ambiguous {
                tier,
                candidate_indices,
            } if tier.is_high_confidence() => {
                let colliding_entities = candidate_indices
                    .iter()
                    .map(|index| &entities[*index])
                    .collect::<Vec<_>>();
                let candidates = equalize_ambiguous_candidate_scores(rank_resolution_candidates(
                    &match_query,
                    tier,
                    &colliding_entities,
                ));
                return Ok(EntityResolution {
                    outcome: EntityResolutionOutcome::Ambiguous,
                    entity_index: None,
                    tier: Some(tier),
                    candidates,
                    ambiguity_id: None,
                    keeps_answer,
                    possible_person: false,
                });
            }
            EntityNameMatchOutcome::Ambiguous {
                tier: tier @ (MatchTier::TokenSubset | MatchTier::FirstWord),
                candidate_indices,
            } => {
                let pool = candidate_indices
                    .iter()
                    .map(|i| &entities[*i])
                    .collect::<Vec<_>>();
                let candidates = rank_resolution_candidates(&match_query, tier, &pool);
                if !candidates.is_empty() {
                    return record_resolution_ambiguity(
                        AmbiguityRecordContext {
                            journal_root,
                            query,
                            normalized_query,
                            scope,
                            origin: possible_person_origin(&origin),
                            possible_person: true,
                            read_only,
                            keeps_answer,
                            checkpoint,
                        },
                        tier,
                        candidates,
                    );
                }
            }
            EntityNameMatchOutcome::Matched { .. }
            | EntityNameMatchOutcome::Ambiguous { .. }
            | EntityNameMatchOutcome::NoMatch => {}
        }
    }

    let polite_guard = polite_meta.zip(effective_guards).map(|(meta, guards)| {
        ConfidentMatcher::with_explicit_polite_guards(&candidates, meta, guards)
    });
    // Left out here as they are above.
    let left_out = |index: usize| {
        polite_meta
            .and_then(|meta| meta.get(index))
            .is_some_and(|meta| asked.leaves_out(*meta))
    };
    let entities = blank_where(entities, left_out);
    let entities = entities.as_ref();
    let (tier, candidates) = collect_low_confidence_candidates_with_polite(
        &match_query,
        entities,
        polite_guard.as_ref(),
        asked,
        fuzzy_threshold,
    );
    if let Some(tier) = tier
        && !candidates.is_empty()
    {
        return record_resolution_ambiguity(
            AmbiguityRecordContext {
                journal_root,
                query,
                normalized_query,
                scope,
                origin,
                possible_person: false,
                read_only,
                keeps_answer,
                checkpoint,
            },
            tier,
            candidates,
        );
    }

    Ok(no_match())
}

struct AmbiguityRecordContext<'a> {
    journal_root: &'a Path,
    query: &'a str,
    normalized_query: String,
    scope: Value,
    origin: Value,
    possible_person: bool,
    read_only: bool,
    keeps_answer: bool,
    checkpoint: &'a dyn Fn() -> Result<(), String>,
}

fn record_resolution_ambiguity(
    context: AmbiguityRecordContext<'_>,
    tier: MatchTier,
    candidates: Vec<ResolutionCandidate>,
) -> Result<EntityResolution, EntityResolutionError> {
    let ambiguity_id = if context.read_only || context.keeps_answer {
        String::new()
    } else {
        let observation = AmbiguityObservation {
            scope: context.scope,
            query: context.query.to_owned(),
            normalized_query: context.normalized_query,
            observed_tier: i64::from(tier as u8),
            ranked_candidates: candidates
                .iter()
                .map(ResolutionCandidate::to_value)
                .collect(),
            origin: context.origin,
        };
        crate::record_ambiguity_observation_checked(
            context.journal_root,
            &observation,
            context.checkpoint,
        )?
        .get("ambiguity_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
    };
    Ok(EntityResolution {
        outcome: EntityResolutionOutcome::Ambiguous,
        entity_index: None,
        tier: Some(tier),
        candidates,
        ambiguity_id: Some(ambiguity_id),
        keeps_answer: context.keeps_answer,
        possible_person: context.possible_person,
    })
}

fn equalize_ambiguous_candidate_scores(
    mut candidates: Vec<ResolutionCandidate>,
) -> Vec<ResolutionCandidate> {
    // The matcher refused to rank these candidates, so differing similarity scores
    // would re-assert a ranking it deliberately declined to make.
    let Some(max_score) = candidates
        .iter()
        .map(|candidate| candidate.score)
        .max_by(f64::total_cmp)
    else {
        return candidates;
    };
    for candidate in &mut candidates {
        candidate.score = max_score;
    }
    candidates.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.id.cmp(&right.id))
    });
    candidates
}

fn candidate_similarity_score(query: &str, entity: &EntityResolutionEntity) -> f64 {
    let sorted_query = token_sort(query);
    std::iter::once(entity.name.as_str())
        .chain(entity.aka.iter().map(String::as_str))
        .filter(|choice| !choice.is_empty())
        .map(|choice| {
            rapidfuzz::fuzz::ratio(sorted_query.chars(), token_sort(choice).chars()) * 100.0
        })
        .max_by(f64::total_cmp)
        .unwrap_or(0.0)
}

fn no_match() -> EntityResolution {
    EntityResolution {
        outcome: EntityResolutionOutcome::NoMatch,
        entity_index: None,
        tier: None,
        candidates: Vec::new(),
        ambiguity_id: None,
        keeps_answer: false,
        possible_person: false,
    }
}

/// Find the entity an owner's answer names, following the merges it went
/// through since: an answer outlives a merge of the one it chose.
pub fn answered_or_survivor<T>(
    journal_root: &Path,
    entity_id: &str,
    find: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let mut current = entity_id.to_owned();
    for _ in 0..16 {
        if let Some(found) = find(&current) {
            return Some(found);
        }
        current = crate::merged_successor(journal_root, &current)
            .ok()
            .flatten()?;
    }
    None
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native tiered entity name matching mirrors
//! `solstone.think.entities.matching.find_matching_entity` for typed candidate
//! records. Python raises `IndexError` from `_first_word_key` at
//! `matching.py:131` for whitespace-only entity names during map building, and
//! at `matching.py:368` for all-whitespace queries in tier 5. Rust never panics
//! for whitespace-only input: a whitespace-only entity name creates no
//! first-word bucket, but still participates in exact/lower/id/email/fuzzy maps
//! and can remain matchable.
//! The typed `EntityNameCandidate` shape makes Python's malformed-input raise
//! paths unrepresentable; any future JSON adapter must accept only string field
//! values and string list members before constructing candidates.
//! Rust `rapidfuzz::fuzz::ratio` returns 0.0..=1.0, so tier 8 multiplies by
//! 100.0 at the scoring site to compare on Python's 0..=100 threshold scale.
//! Slug generation is scoped to the `entity_slug(name)` call path and does not
//! implement general slugify features: `allow_unicode`, custom `replacements`,
//! `stopwords`, or word-boundary truncation.
//! Native matching deliberately refuses ambiguous decisions at the exact,
//! case-insensitive, email, slug, and fuzzy tiers. When two or more distinct
//! candidate records satisfy the same deciding key, this module reports
//! ambiguity instead of copying `solstone.think.entities.matching.find_matching_entity`'s
//! last-write-wins or first-tie behavior. The public wrapper maps
//! that ambiguity to no match, so callers that do not need candidate detail
//! remain conservative. This matters for speaker bootstrap: two same-named
//! `Person` entities must not silently cross-attach voiceprints through
//! `bootstrap_voiceprints`.

use std::cmp::Ordering;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, OnceLock};

use crate::kind::{NameOf, blank_left_out, id_name_slug};
use crate::normalize::{
    ConflictingTitleIndex, candidate_has_role_title_mismatch, insert_person_guard_bases,
    name_filter_key, normalize_resolution_query, polite_base_normalized,
    strip_polite_honorific_normalized,
};
use crate::slug::entity_slug;
use crate::spelling::{NameSpelling, SpellingRelation, plain_name, vowel_signs_differ};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum MatchTier {
    Exact = 1,
    CaseInsensitive = 2,
    Email = 3,
    Slug = 4,
    FirstWord = 5,
    TokenSubset = 6,
    Prefix = 7,
    Fuzzy = 8,
}

impl MatchTier {
    pub fn is_high_confidence(self) -> bool {
        self <= MatchTier::Slug
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityNameCandidate {
    pub id: Option<String>,
    pub name: String,
    pub aka: Vec<String>,
    pub emails: Vec<String>,
}

/// Per-candidate metadata controlling guarded Layer A polite-honorific matching
/// and which candidates a name of a known kind can't mean ([`NameOf`]).
///
/// Only candidates with `is_person == true` enter the polite index, excluding
/// any base with conflicting role titles across the pool and any principal form
/// shadowed by a non-principal `Person`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoliteCandidateMeta {
    pub is_person: bool,
    pub is_place: bool,
    pub is_principal: bool,
}

impl PoliteCandidateMeta {
    /// The metadata of an entity stored or detected with `entity_type`.
    pub fn typed(entity_type: Option<&str>, is_principal: bool) -> Self {
        Self {
            is_person: crate::kind::entity_type_is_person(entity_type),
            is_place: crate::kind::entity_type_is_place(entity_type),
            is_principal,
        }
    }

    /// The metadata of an entity already known to be a person.
    pub fn person(is_principal: bool) -> Self {
        Self {
            is_person: true,
            is_place: false,
            is_principal,
        }
    }
}

/// A matcher over the candidates left once some are left out, built the first
/// time a name needs it.
struct View<M> {
    candidates: Vec<EntityNameCandidate>,
    matcher: OnceLock<Box<M>>,
}

/// The same matcher over the candidates a name of each kind can mean. A side
/// that would leave no one out is `None`, and the whole pool answers for it.
struct Views<M> {
    without_places: Option<View<M>>,
    without_people: Option<View<M>>,
    /// Each person's name, other names and first name, and each place's name
    /// and other names, to the candidates that go by it. Empty with no place.
    namesakes: BTreeMap<String, BTreeSet<usize>>,
    guards: Arc<PoliteHeuristicGuards>,
    build: fn(&[EntityNameCandidate], Arc<PoliteHeuristicGuards>) -> M,
}

impl<M> Views<M> {
    fn build(
        candidates: &[EntityNameCandidate],
        guards: Arc<PoliteHeuristicGuards>,
        build: fn(&[EntityNameCandidate], Arc<PoliteHeuristicGuards>) -> M,
    ) -> Self {
        let meta = &guards.meta;
        let has_places = meta.iter().any(|meta| meta.is_place);
        let mut namesakes = BTreeMap::new();
        for (index, (candidate, meta)) in candidates.iter().zip(meta).enumerate() {
            if !has_places || candidate.name.is_empty() || !(meta.is_person || meta.is_place) {
                continue;
            }
            for name in std::iter::once(&candidate.name).chain(&candidate.aka) {
                let key = normalize_resolution_query(name);
                if !key.is_empty() {
                    insert_candidate(&mut namesakes, key, index);
                }
            }
            if meta.is_person
                && let Some(first) = first_word_key(&candidate.name)
            {
                insert_candidate(&mut namesakes, first, index);
            }
        }
        let view = |asked: NameOf| {
            meta.iter()
                .any(|meta| asked.leaves_out(*meta))
                .then(|| View {
                    candidates: blank_left_out(candidates, meta, asked),
                    matcher: OnceLock::new(),
                })
        };
        Self {
            without_places: view(NameOf::PERSON),
            without_people: view(NameOf::PLACE),
            namesakes,
            guards,
            build,
        }
    }

    /// The matcher that answers for `asked`, or `None` for the whole pool.
    fn view(&self, asked: NameOf) -> Option<&M> {
        let view = if asked.leaves_out_places() {
            self.without_places.as_ref()
        } else if asked.leaves_out_people() {
            self.without_people.as_ref()
        } else {
            None
        }?;
        Some(
            view.matcher
                .get_or_init(|| Box::new((self.build)(&view.candidates, self.guards.clone()))),
        )
    }

    /// An answer for a name nothing says the kind of. When a place and a person
    /// both go by it, it's a tie between them, never quietly the place.
    fn or_unclear(&self, name: &str, outcome: EntityNameMatchOutcome) -> EntityNameMatchOutcome {
        if self.namesakes.is_empty() {
            return outcome;
        }
        let (tier, found) = match &outcome {
            EntityNameMatchOutcome::Matched {
                candidate_index,
                tier,
            } => (*tier, vec![*candidate_index]),
            EntityNameMatchOutcome::Ambiguous {
                tier,
                candidate_indices,
            } => (*tier, candidate_indices.clone()),
            EntityNameMatchOutcome::NoMatch => return outcome,
        };
        let meta = &self.guards.meta;
        let found_place = found.iter().any(|index| meta[*index].is_place);
        let found_person = found.iter().any(|index| meta[*index].is_person);
        let others = self
            .namesakes
            .get(&normalize_resolution_query(name))
            .into_iter()
            .flatten()
            .filter(|index| {
                let meta = meta[**index];
                (found_place && meta.is_person) || (found_person && meta.is_place)
            })
            .copied()
            .collect::<BTreeSet<_>>();
        if others.iter().all(|index| found.contains(index)) {
            return outcome;
        }
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: others
                .into_iter()
                .chain(found)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        }
    }
}

/// Shared Layer A polite-matching guard tables built from a pool of entities:
/// - `conflicting_titles`: any written base held under two distinct role titles
/// - `other_person_guard_bases`: bases held by non-principal `Person` entities
/// - `principal_polite_bases`: polite bases held by principal `Person` entities
///
/// Whenever a base is held by both a principal and another `Person`
/// (`is_blocked_principal_base`), Layer A polite matching is denied for *all*
/// candidates on that base so ambiguous polite mentions cannot silently attach
/// to either the principal or the colleague.
#[derive(Clone, Debug, Default)]
pub struct PoliteGuards {
    pub conflicting_titles: ConflictingTitleIndex,
    pub other_person_guard_bases: HashSet<String>,
    pub principal_polite_bases: HashSet<String>,
    /// What saved people who aren't hidden go by, normalized, by its slug.
    spellings: BTreeMap<String, HashSet<String>>,
}

impl PoliteGuards {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one admissible `Person` entity's written forms (`name` and `aka`).
    pub fn record_person_forms<'a, I>(&mut self, is_principal: bool, forms: I)
    where
        I: IntoIterator<Item = &'a str>,
    {
        for raw in forms {
            if raw.is_empty() {
                continue;
            }
            self.conflicting_titles.record_form(raw);
            if is_principal {
                let norm = normalize_resolution_query(raw);
                let base = polite_base_normalized(&norm);
                if !base.is_empty() {
                    self.principal_polite_bases.insert(base.to_owned());
                }
            } else {
                insert_person_guard_bases(&mut self.other_person_guard_bases, raw);
            }
        }
    }

    /// [`Self::record_person_forms`] for a saved person who isn't hidden, whose
    /// spellings are then no one else's to hide.
    pub fn record_saved_person<'a>(
        &mut self,
        is_principal: bool,
        forms: impl IntoIterator<Item = &'a str>,
    ) {
        for form in forms {
            self.spellings
                .entry(entity_slug(form))
                .or_default()
                .insert(normalize_resolution_query(form));
            self.record_person_forms(is_principal, [form]);
        }
    }

    /// The spellings, normalized, that read as `name` does and that a saved
    /// person who isn't hidden goes by.
    pub fn spellings_like(&self, name: &str) -> Option<&HashSet<String>> {
        self.spellings.get(&entity_slug(name))
    }

    /// Record a blocked `Person` entity's written forms (`name` and `aka`) into
    /// `conflicting_titles` only so a blocked titled `Person` (`山田`, aka
    /// `["山田部長"]`) alongside a live `山田課長` still blocks polite
    /// matching/hiding on `山田` without polluting live collision tables.
    pub fn record_blocked_person_forms<'a, I>(&mut self, forms: I)
    where
        I: IntoIterator<Item = &'a str>,
    {
        for raw in forms {
            if !raw.is_empty() {
                self.conflicting_titles.record_form(raw);
            }
        }
    }

    /// Merge live candidates and metadata into this guard set.
    pub fn extend_from_candidates(
        &mut self,
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
    ) {
        for (candidate, m) in candidates.iter().zip(meta.iter()) {
            if !m.is_person || candidate.name.is_empty() {
                continue;
            }
            self.record_person_forms(
                m.is_principal,
                std::iter::once(candidate.name.as_str())
                    .chain(candidate.aka.iter().map(String::as_str)),
            );
        }
    }

    /// Build guard tables from parallel `(candidates, meta)` slices.
    pub fn from_candidates(
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
    ) -> Self {
        let mut guards = Self::new();
        guards.extend_from_candidates(candidates, meta);
        guards
    }

    /// Whether `base` is shared by both a principal and a non-principal `Person`.
    pub fn is_blocked_principal_base(&self, base: &str) -> bool {
        !base.is_empty()
            && self.principal_polite_bases.contains(base)
            && self.other_person_guard_bases.contains(base)
    }

    /// Whether `raw_name` resolves to a principal polite base permitted by
    /// every whole-journal guard (no shadowing live non-principal `Person`, no
    /// conflicting role titles).
    pub fn matches_unshadowed_principal(&self, raw_name: &str) -> bool {
        let norm = normalize_resolution_query(raw_name);
        let base = polite_base_normalized(&norm);
        self.principal_polite_bases.contains(base) && self.allows_polite_base(true, true, base)
    }

    /// Whether a candidate with `(is_person, is_principal)` may participate in
    /// Layer A polite matching on `base`.
    pub fn allows_polite_base(&self, is_person: bool, is_principal: bool, base: &str) -> bool {
        !base.is_empty()
            && is_person
            && !self.conflicting_titles.conflicts_with_base(base)
            && !self.is_blocked_principal_base(base)
            && !(is_principal && self.other_person_guard_bases.contains(base))
            && !(!is_principal && self.principal_polite_bases.contains(base))
    }

    /// Deterministic canonical representation of the guard tables for cache
    /// invalidation digests.
    pub fn digest_text(&self) -> String {
        let mut titles: Vec<(&str, &str)> = self
            .conflicting_titles
            .entries()
            .iter()
            .map(|(stem, role)| (stem.as_str(), *role))
            .collect();
        titles.sort_unstable();
        let mut others: Vec<&str> = self
            .other_person_guard_bases
            .iter()
            .map(String::as_str)
            .collect();
        others.sort_unstable();
        let mut principals: Vec<&str> = self
            .principal_polite_bases
            .iter()
            .map(String::as_str)
            .collect();
        principals.sort_unstable();
        format!("titles:{titles:?}|others:{others:?}|principals:{principals:?}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityNameMatch {
    pub candidate_index: usize,
    pub tier: MatchTier,
}

/// Detailed result of one tiered entity-name match attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityNameMatchOutcome {
    Matched {
        candidate_index: usize,
        tier: MatchTier,
    },
    Ambiguous {
        tier: MatchTier,
        candidate_indices: Vec<usize>,
    },
    NoMatch,
}

pub fn find_matching_entity(
    detected_name: &str,
    candidates: &[EntityNameCandidate],
    fuzzy_threshold: f64,
) -> Option<EntityNameMatch> {
    match find_matching_entity_detailed(detected_name, candidates, fuzzy_threshold) {
        EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        } => Some(EntityNameMatch {
            candidate_index,
            tier,
        }),
        EntityNameMatchOutcome::Ambiguous { .. } | EntityNameMatchOutcome::NoMatch => None,
    }
}

/// Guarded Layer A polite-aware variant of [`find_matching_entity`].
pub fn find_matching_entity_with_polite(
    detected_name: &str,
    candidates: &[EntityNameCandidate],
    meta: &[PoliteCandidateMeta],
    fuzzy_threshold: f64,
) -> Option<EntityNameMatch> {
    match find_matching_entity_detailed_with_polite(
        detected_name,
        candidates,
        meta,
        fuzzy_threshold,
    ) {
        EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        } => Some(EntityNameMatch {
            candidate_index,
            tier,
        }),
        EntityNameMatchOutcome::Ambiguous { .. } | EntityNameMatchOutcome::NoMatch => None,
    }
}

/// Find one entity name match, retaining collisions at deciding tiers.
/// The high-confidence tiers of [`find_matching_entity_detailed`]: as
/// written, ignoring case, by email, and by entity id or name slug. Its
/// lookups are built once, so many names can be matched against the same
/// candidates.
///
/// [`ConfidentMatcher::new`] is fail-closed with respect to Layer A polite
/// matching (no polite honorific expansion) so untyped or mixed-type callers
/// cannot cross-match `Person("田中さん")` against `Company("田中")` or bypass
/// conflicting-title and colliding-principal guards. Callers with typed
/// metadata opt in via [`ConfidentMatcher::with_polite_guards`].
#[derive(Clone)]
struct PoliteHeuristicGuards {
    meta: Vec<PoliteCandidateMeta>,
    guards: PoliteGuards,
}

impl PoliteHeuristicGuards {
    fn allow_polite_base(&self, candidate_index: usize, base: &str) -> bool {
        let Some(m) = self.meta.get(candidate_index).copied() else {
            return false;
        };
        self.guards
            .allows_polite_base(m.is_person, m.is_principal, base)
    }
}

// Conservative surname-first cases. A first word is not a general
// surname signal: keep ordinary given-name matching unchanged.
fn vietnamese_family_name(name: &str) -> bool {
    matches!(
        name,
        "nguyễn"
            | "trần"
            | "lê"
            | "phạm"
            | "hoàng"
            | "huỳnh"
            | "phan"
            | "vũ"
            | "võ"
            | "đặng"
            | "bùi"
            | "đỗ"
            | "hồ"
            | "ngô"
            | "dương"
            | "lý"
            | "đinh"
            | "đoàn"
            | "trịnh"
            | "tạ"
            | "nguyen"
            | "tran"
            | "pham"
            | "huynh"
    )
}

/// The names people go by. It tells a name that is one of theirs from one that
/// may be.
#[derive(Default)]
pub struct PersonNames {
    written: BTreeMap<String, BTreeSet<usize>>,
    plain: BTreeMap<String, BTreeSet<usize>>,
    families: BTreeMap<String, BTreeSet<usize>>,
    spellings: Vec<(usize, NameSpelling)>,
    /// Where in `spellings` each bare form and each reading is.
    bare: BTreeMap<String, Vec<usize>>,
    readings: BTreeMap<String, Vec<usize>>,
}

/// Whether a name is typed the way an id is, like `jose-munoz`.
fn typed_as_an_id(name: &str) -> bool {
    name.contains(['-', '_'])
        && name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
}

impl PersonNames {
    pub fn add(&mut self, name: &str, index: usize, primary: bool) {
        self.add_spelling(name, NameSpelling::new(name), index, primary);
    }

    fn add_spelling(&mut self, name: &str, spelling: NameSpelling, index: usize, primary: bool) {
        let key = normalize_resolution_query(name);
        let plain = plain_name(&key);
        if plain.is_empty() {
            return;
        }
        if primary
            && let Some((first, _)) = key.split_once(' ')
            && vietnamese_family_name(first)
        {
            insert_candidate(&mut self.families, plain_name(first), index);
        }
        insert_candidate(&mut self.plain, plain, index);
        insert_candidate(&mut self.written, key, index);
        let at = self.spellings.len();
        for (map, form) in [
            (&mut self.bare, spelling.bare()),
            (&mut self.readings, spelling.reading()),
        ] {
            if !form.is_empty() {
                map.entry(form.to_owned()).or_default().push(at);
            }
        }
        self.spellings.push((index, spelling));
    }

    /// The people one of whose names is `name`, and the people one of whose
    /// names it may be.
    fn related(&self, name: &str) -> (BTreeSet<usize>, BTreeSet<usize>) {
        if typed_as_an_id(name) {
            // An id finds its holder. As a name it is only what is written.
            let key = normalize_resolution_query(name);
            let held = |map: &BTreeMap<String, BTreeSet<usize>>, form: &str| {
                map.get(form).cloned().unwrap_or_default()
            };
            return (
                held(&self.written, &key),
                held(&self.plain, &plain_name(&key)),
            );
        }
        let asked = NameSpelling::new(name);
        let (mut same, mut unclear) = (BTreeSet::new(), BTreeSet::new());
        for at in [
            self.bare.get(asked.bare()),
            self.readings.get(asked.reading()),
        ]
        .into_iter()
        .flatten()
        .flatten()
        {
            let (index, spelling) = &self.spellings[*at];
            match asked.relation(spelling) {
                SpellingRelation::Same => same.insert(*index),
                SpellingRelation::Unclear => unclear.insert(*index),
                SpellingRelation::Apart => false,
            };
        }
        (same, unclear)
    }

    /// The people with this name, in other spacing, punctuation or tone
    /// placement.
    pub fn same(&self, name: &str) -> Option<EntityNameMatchOutcome> {
        outcome_among(&self.related(name).0, MatchTier::Slug)
    }

    pub fn possible(&self, name: &str) -> Option<EntityNameMatchOutcome> {
        let (same, unclear) = self.related(name);
        if !same.is_empty() {
            return None;
        }
        let (tier, ids) = if unclear.is_empty() {
            (MatchTier::FirstWord, self.family(name)?)
        } else {
            (MatchTier::TokenSubset, &unclear)
        };
        Some(EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: ids.iter().copied().collect(),
        })
    }

    /// The people whose family name alone is `name`.
    fn family(&self, name: &str) -> Option<&BTreeSet<usize>> {
        self.families
            .get(&plain_name(&normalize_resolution_query(name)))
    }

    /// Include a later namesake when reconsidering an earlier answer.
    /// A name that is only someone's own takes the ordinary matching path.
    pub fn review_pool(&self, name: &str) -> Vec<usize> {
        let (same, mut pool) = self.related(name);
        pool.extend(self.family(name).into_iter().flatten());
        if pool.is_subset(&same) {
            return Vec::new();
        }
        pool.extend(same);
        pool.into_iter().collect()
    }

    pub fn exact(&self, name: &str) -> Option<EntityNameMatchOutcome> {
        map_outcome(
            &self.written,
            &normalize_resolution_query(name),
            MatchTier::CaseInsensitive,
        )
    }
}

pub struct ConfidentMatcher {
    people: PersonNames,
    exact_case: BTreeMap<String, BTreeSet<usize>>,
    /// Who has each name or other name. `lower` has their ids too.
    named: BTreeMap<String, BTreeSet<usize>>,
    lower: BTreeMap<String, BTreeSet<usize>>,
    polite: BTreeMap<String, BTreeSet<usize>>,
    email: BTreeMap<String, BTreeSet<usize>>,
    id: BTreeMap<String, BTreeSet<usize>>,
    is_person: Vec<bool>,
    written_keys: Vec<Vec<String>>,
    polite_guards: Option<Arc<PoliteHeuristicGuards>>,
    views: Option<Views<ConfidentMatcher>>,
}

/// Whether Layer A polite matching is vetoed on heuristic Tiers 5-8 when a
/// caller supplies no typed [`PoliteCandidateMeta`] / [`PoliteGuards`] (fail
/// closed: untyped default matchers must never match `"네이버 씨"`,
/// `"Alice Smith 님"`, `"Alice Smith님"`, or `"佐藤健太郎様"` onto bare
/// entities through FirstWord, TokenSubset, Prefix, or Fuzzy tiers).
pub fn polite_heuristic_veto_untyped(detected_lower: &str, candidate_forms: &[String]) -> bool {
    polite_heuristic_veto_with(detected_lower, candidate_forms, |_| false)
}

fn polite_heuristic_veto_with(
    detected_lower: &str,
    candidate_forms: &[String],
    base_allowed: impl Fn(&str) -> bool,
) -> bool {
    if let Some(query_base) = strip_polite_honorific_normalized(detected_lower) {
        if !base_allowed(query_base) {
            return candidate_forms.iter().any(|form| {
                let form_norm = normalize_resolution_query(form);
                polite_base_normalized(&form_norm) == query_base
            });
        }
        return false;
    }
    candidate_forms.iter().any(|form| {
        let form_norm = normalize_resolution_query(form);
        strip_polite_honorific_normalized(&form_norm)
            .is_some_and(|cand_base| cand_base == detected_lower && !base_allowed(cand_base))
    })
}

impl ConfidentMatcher {
    pub fn new(candidates: &[EntityNameCandidate]) -> Self {
        Self::build(candidates, None)
    }

    /// Build a high-confidence matcher with guarded Layer A polite-honorific
    /// matching for `Person` candidates, deriving guards from `(candidates, meta)`.
    pub fn with_polite_guards(
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
    ) -> Self {
        Self::with_explicit_polite_guards(
            candidates,
            meta,
            PoliteGuards::from_candidates(candidates, meta),
        )
    }

    /// Build a high-confidence matcher using caller-supplied whole-journal
    /// [`PoliteGuards`] so facet- or day-scoped candidate slices still respect
    /// conflicting titles and colliding principals across the entire journal.
    pub fn with_explicit_polite_guards(
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
        guards: PoliteGuards,
    ) -> Self {
        let guards = Arc::new(PoliteHeuristicGuards {
            meta: meta.to_vec(),
            guards,
        });
        let build: fn(&[EntityNameCandidate], Arc<PoliteHeuristicGuards>) -> Self =
            |candidates, guards| Self::build(candidates, Some(guards));
        Self {
            views: Some(Views::build(candidates, guards.clone(), build)),
            ..build(candidates, guards)
        }
    }

    fn build(
        candidates: &[EntityNameCandidate],
        polite_guards: Option<Arc<PoliteHeuristicGuards>>,
    ) -> Self {
        let mut matcher = Self {
            people: PersonNames::default(),
            exact_case: BTreeMap::new(),
            named: BTreeMap::new(),
            lower: BTreeMap::new(),
            polite: BTreeMap::new(),
            email: BTreeMap::new(),
            id: BTreeMap::new(),
            is_person: Vec::with_capacity(candidates.len()),
            written_keys: Vec::with_capacity(candidates.len()),
            polite_guards,
            views: None,
        };
        for (candidate_index, candidate) in candidates.iter().enumerate() {
            let name = candidate.name.as_str();
            let entity_id = candidate.id.as_deref().unwrap_or("");
            let person = matcher
                .polite_guards
                .as_ref()
                .and_then(|g| g.meta.get(candidate_index))
                .is_none_or(|m| m.is_person);
            matcher.is_person.push(person);
            if name.is_empty() {
                matcher.written_keys.push(Vec::new());
                continue;
            }

            let mut keys = Vec::new();
            let name_key = alnum_written_key(name);
            if !name_key.is_empty() {
                keys.push(name_key);
            }
            for aka in &candidate.aka {
                if !aka.is_empty() {
                    let aka_key = alnum_written_key(aka);
                    if !aka_key.is_empty() && !keys.contains(&aka_key) {
                        keys.push(aka_key);
                    }
                }
            }
            matcher.written_keys.push(keys);

            let allow_polite_base = |base: &str| -> bool {
                matcher
                    .polite_guards
                    .as_ref()
                    .is_some_and(|guards| guards.allow_polite_base(candidate_index, base))
            };

            insert_candidate(&mut matcher.exact_case, name.to_string(), candidate_index);
            let name_lower = normalize_resolution_query(name);
            // A generated id like "dung" or "tanaka" is how Dũng or たなか reads,
            // and not a second spelling.
            let mut id_is_a_reading = false;
            if person {
                let forms = std::iter::once(name).chain(candidate.aka.iter().map(String::as_str));
                for (position, form) in forms.enumerate().filter(|(_, form)| !form.is_empty()) {
                    let spelling = NameSpelling::new(form);
                    id_is_a_reading |= !spelling.is_plain() && spelling.reading() == entity_id;
                    matcher
                        .people
                        .add_spelling(form, spelling, candidate_index, position == 0);
                }
                id_is_a_reading &= !entity_id.contains('_');
            }
            let name_polite = polite_base_normalized(&name_lower);
            if allow_polite_base(name_polite) {
                insert_candidate(&mut matcher.polite, name_polite.to_owned(), candidate_index);
            }
            if entity_id.is_empty() {
                let name_slug = entity_slug(name);
                if !name_slug.is_empty() {
                    insert_candidate(&mut matcher.id, name_slug, candidate_index);
                }
            } else {
                let key = normalize_resolution_query(entity_id);
                if !id_is_a_reading || key == name_lower {
                    insert_candidate(
                        &mut matcher.exact_case,
                        entity_id.to_string(),
                        candidate_index,
                    );
                    insert_candidate(&mut matcher.lower, key, candidate_index);
                }
                insert_candidate(
                    &mut matcher.id,
                    id_name_slug(entity_id).to_string(),
                    candidate_index,
                );
            }

            insert_candidate(&mut matcher.named, name_lower.clone(), candidate_index);
            insert_candidate(&mut matcher.lower, name_lower, candidate_index);
            for aka in &candidate.aka {
                if !aka.is_empty() {
                    insert_candidate(&mut matcher.exact_case, aka.clone(), candidate_index);
                    let aka_lower = normalize_resolution_query(aka);
                    let aka_polite = polite_base_normalized(&aka_lower);
                    if allow_polite_base(aka_polite) {
                        insert_candidate(
                            &mut matcher.polite,
                            aka_polite.to_owned(),
                            candidate_index,
                        );
                    }
                    insert_candidate(&mut matcher.named, aka_lower.clone(), candidate_index);
                    insert_candidate(&mut matcher.lower, aka_lower, candidate_index);
                }
            }

            for email in &candidate.emails {
                if !email.is_empty() {
                    insert_candidate(
                        &mut matcher.email,
                        normalize_resolution_query(email),
                        candidate_index,
                    );
                }
            }
        }
        matcher
    }

    fn slug_matches_written_name(&self, outcome: &EntityNameMatchOutcome, query_key: &str) -> bool {
        if query_key.is_empty() {
            return false;
        }
        match outcome {
            EntityNameMatchOutcome::Matched {
                candidate_index, ..
            } => self
                .written_keys
                .get(*candidate_index)
                .is_some_and(|keys| keys.iter().any(|k| k == query_key)),
            EntityNameMatchOutcome::Ambiguous {
                candidate_indices, ..
            } => candidate_indices.iter().all(|&index| {
                self.written_keys
                    .get(index)
                    .is_some_and(|keys| keys.iter().any(|k| k == query_key))
            }),
            EntityNameMatchOutcome::NoMatch => false,
        }
    }

    /// A confident name match or an ambiguity that prevents one, even
    /// when there is only one suggestion. For a name of unknown kind.
    pub fn outcome(&self, detected_name: &str) -> Option<EntityNameMatchOutcome> {
        self.outcome_for(detected_name, NameOf::UNKNOWN)
    }

    /// Like [`Self::outcome`], for a name whose kind the caller knows. Only a
    /// person's name takes part in Layer A polite matching.
    pub fn outcome_for(
        &self,
        detected_name: &str,
        asked: NameOf,
    ) -> Option<EntityNameMatchOutcome> {
        let Some(views) = &self.views else {
            return self.outcome_in_pool(detected_name, asked);
        };
        match views.view(asked) {
            Some(view) => view.outcome_in_pool(detected_name, asked),
            None => self.outcome_in_pool(detected_name, asked).map(|outcome| {
                if asked.is_unknown() {
                    views.or_unclear(detected_name, outcome)
                } else {
                    outcome
                }
            }),
        }
    }

    /// Whoever answers to `written` on the other side of the line between
    /// people and everything else, when one on the side that was asked for has
    /// the name too. A name only the other side has still finds that one.
    fn namesakes_across(&self, written: &str, asked: NameOf) -> BTreeSet<usize> {
        let across = |index: &usize| {
            self.polite_guards
                .as_ref()
                .and_then(|guards| guards.meta.get(*index))
                .is_some_and(|meta| asked.is_across(*meta))
        };
        if !self
            .named
            .get(written)
            .is_some_and(|named| named.iter().any(|index| !across(index)))
        {
            return BTreeSet::new();
        }
        self.lower
            .get(written)
            .into_iter()
            .flatten()
            .copied()
            .filter(across)
            .collect()
    }

    fn outcome_in_pool(
        &self,
        detected_name: &str,
        asked: NameOf,
    ) -> Option<EntityNameMatchOutcome> {
        if detected_name.is_empty() {
            return None;
        }
        let allow_polite = asked.allows_polite();
        let detected_lower = normalize_resolution_query(detected_name);
        // Set aside before letter case is compared, or a tool "ATLAS" would
        // take what was said of a person "Atlas" written in capitals.
        let aside = self.namesakes_across(&detected_lower, asked);
        if let Some(outcome) = map_outcome(&self.exact_case, detected_name, MatchTier::Exact)
            .and_then(|outcome| without(outcome, &aside))
        {
            return Some(outcome);
        }
        if let Some(outcome) = map_outcome(&self.lower, &detected_lower, MatchTier::CaseInsensitive)
            .and_then(|outcome| without(outcome, &aside))
        {
            return Some(outcome);
        }
        if detected_name.contains('@')
            && let Some(outcome) = map_outcome(&self.email, &detected_lower, MatchTier::Email)
        {
            return Some(outcome);
        }
        if let Some(outcome) = self.people.same(detected_name) {
            return Some(outcome);
        }
        // The same tokens without their accents, a name in plain letters, or a
        // family name alone can suggest even a single person without
        // identifying them.
        if let Some(outcome) = self.people.possible(detected_name) {
            return Some(outcome);
        }
        let detected_slug = entity_slug(detected_name);
        let slug_outcome = self.id.get(&detected_slug).and_then(|holders| {
            // Every name with this reading shares the id. Someone who was
            // renamed can still be found by it, in plain letters.
            if NameSpelling::new(detected_name).is_plain() {
                return outcome_among(holders, MatchTier::Slug);
            }
            let things: BTreeSet<usize> = holders
                .iter()
                .copied()
                .filter(|index| !self.is_person[*index])
                .collect();
            outcome_among(&things, MatchTier::Slug)
        });
        // Non-transliteration Tier 4 Slug matches (e.g. `A.L.I.C.E.` at `alice`
        // or `『田中』` at `tian_zhong`) take precedence over Layer A polite
        // matching so polite variants cannot shadow an existing slug match.
        // Renames (`entities/jane` -> `"Jane Doe"`) defer to Layer A polite
        // matching first and still fall back to Tier 4 Slug if polite misses.
        if let Some(ref outcome) = slug_outcome {
            let query_key = alnum_written_key(detected_name);
            if self.slug_matches_written_name(outcome, &query_key) {
                return slug_outcome;
            }
        }
        if allow_polite && !self.polite.is_empty() {
            let detected_polite = polite_base_normalized(&detected_lower);
            if let Some(outcome) =
                map_outcome(&self.polite, detected_polite, MatchTier::CaseInsensitive)
            {
                return Some(outcome);
            }
        }
        slug_outcome
    }

    /// Whether Layer A polite guards veto heuristic (Tiers 5-8) matching of
    /// `detected_lower` against `candidate_index`, so long names like
    /// `"Alice Smith님"` vs `Company("Alice Smith")`, untyped default matchers,
    /// or guarded principals cannot bypass Layer A guards through Tiers 5-8.
    pub fn vetoes_polite_heuristic(
        &self,
        candidate_index: usize,
        detected_lower: &str,
        candidate_forms: &[String],
        allow_polite: bool,
    ) -> bool {
        polite_heuristic_veto_with(detected_lower, candidate_forms, |base| {
            allow_polite
                && self
                    .polite_guards
                    .as_ref()
                    .is_some_and(|guards| guards.allow_polite_base(candidate_index, base))
        })
    }

    /// Whether the candidate is a person whose name has other vowel signs than
    /// `detected_name`, so no looser step may take one for the other.
    pub fn is_another_person(
        &self,
        candidate_index: usize,
        detected_name: &str,
        candidate_forms: &[String],
    ) -> bool {
        self.is_person[candidate_index]
            && candidate_forms
                .iter()
                .any(|form| vowel_signs_differ(detected_name, form))
    }

    /// The one candidate a name names with high confidence; a tie is no match.
    pub fn find(&self, detected_name: &str) -> Option<usize> {
        self.find_for(detected_name, NameOf::UNKNOWN)
    }

    /// Like [`Self::find`], for a name whose kind the caller knows.
    pub fn find_for(&self, detected_name: &str, asked: NameOf) -> Option<usize> {
        match self.outcome_for(detected_name, asked)? {
            EntityNameMatchOutcome::Matched {
                candidate_index, ..
            } => Some(candidate_index),
            _ => None,
        }
    }
}

pub fn find_matching_entity_detailed(
    detected_name: &str,
    candidates: &[EntityNameCandidate],
    fuzzy_threshold: f64,
) -> EntityNameMatchOutcome {
    if detected_name.is_empty() || candidates.is_empty() {
        return EntityNameMatchOutcome::NoMatch;
    }
    NameMatcher::new(candidates).find_detailed(detected_name, fuzzy_threshold)
}

/// Guarded Layer A polite-aware variant of [`find_matching_entity_detailed`].
pub fn find_matching_entity_detailed_with_polite(
    detected_name: &str,
    candidates: &[EntityNameCandidate],
    meta: &[PoliteCandidateMeta],
    fuzzy_threshold: f64,
) -> EntityNameMatchOutcome {
    if detected_name.is_empty() || candidates.is_empty() {
        return EntityNameMatchOutcome::NoMatch;
    }
    NameMatcher::with_polite_guards(candidates, meta).find_detailed(detected_name, fuzzy_threshold)
}

/// Every tier of [`find_matching_entity_detailed`], with the candidates'
/// lookups built once, so many names can be matched against the same
/// candidates at the cost of the name rather than of the candidate list.
pub struct NameMatcher {
    confident: ConfidentMatcher,
    /// Each candidate's name, and its normalized form; None when the name is empty.
    names: Vec<String>,
    /// Each candidate's `name` and non-empty `aka` values for role-title mismatch vetoes.
    forms: Vec<Vec<String>>,
    normalized: Vec<Option<String>>,
    first_word_map: BTreeMap<String, Vec<usize>>,
    /// Fuzzy keys in first-insertion order, each already token-sorted.
    fuzzy: Vec<(String, BTreeSet<usize>)>,
    views: Option<Views<NameMatcher>>,
}

impl NameMatcher {
    pub fn new(candidates: &[EntityNameCandidate]) -> Self {
        Self::build(candidates, ConfidentMatcher::new(candidates))
    }

    /// Build a full-tier matcher with guarded Layer A polite-honorific matching
    /// for `Person` candidates, deriving guards from `(candidates, meta)`.
    pub fn with_polite_guards(
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
    ) -> Self {
        Self::with_explicit_polite_guards(
            candidates,
            meta,
            PoliteGuards::from_candidates(candidates, meta),
        )
    }

    /// Build a full-tier matcher using caller-supplied whole-journal
    /// [`PoliteGuards`].
    pub fn with_explicit_polite_guards(
        candidates: &[EntityNameCandidate],
        meta: &[PoliteCandidateMeta],
        guards: PoliteGuards,
    ) -> Self {
        let guards = Arc::new(PoliteHeuristicGuards {
            meta: meta.to_vec(),
            guards,
        });
        let build: fn(&[EntityNameCandidate], Arc<PoliteHeuristicGuards>) -> Self =
            |candidates, guards| {
                Self::build(
                    candidates,
                    ConfidentMatcher::build(candidates, Some(guards)),
                )
            };
        Self {
            views: Some(Views::build(candidates, guards.clone(), build)),
            ..build(candidates, guards)
        }
    }

    fn build(candidates: &[EntityNameCandidate], confident: ConfidentMatcher) -> Self {
        let mut first_word_map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut fuzzy_candidates = OrderedFuzzyCandidates::default();
        let mut normalized = Vec::with_capacity(candidates.len());
        let mut forms = Vec::with_capacity(candidates.len());
        for (candidate_index, candidate) in candidates.iter().enumerate() {
            let name = candidate.name.as_str();
            if name.is_empty() {
                normalized.push(None);
                forms.push(Vec::new());
                continue;
            }
            normalized.push(Some(normalize_resolution_query(name)));
            let mut candidate_forms = vec![name.to_owned()];
            if let Some(first_word) = first_word_key(name) {
                first_word_map
                    .entry(first_word)
                    .or_default()
                    .push(candidate_index);
            }

            fuzzy_candidates.insert(name, candidate_index);
            for aka in &candidate.aka {
                if !aka.is_empty() {
                    candidate_forms.push(aka.clone());
                    fuzzy_candidates.insert(aka, candidate_index);
                }
            }
            forms.push(candidate_forms);
        }
        let fuzzy = fuzzy_candidates
            .iter()
            .map(|(key, indices)| (token_sort(key), indices.clone()))
            .collect();
        Self {
            confident,
            names: candidates
                .iter()
                .map(|candidate| candidate.name.clone())
                .collect(),
            forms,
            normalized,
            first_word_map,
            fuzzy,
            views: None,
        }
    }

    fn candidate_vetoed(
        &self,
        detected_name: &str,
        detected_lower: &str,
        candidate_index: usize,
        allow_polite: bool,
    ) -> bool {
        candidate_has_role_title_mismatch(detected_name, &self.forms[candidate_index])
            || self.confident.is_another_person(
                candidate_index,
                detected_name,
                &self.forms[candidate_index],
            )
            || self.confident.vetoes_polite_heuristic(
                candidate_index,
                detected_lower,
                &self.forms[candidate_index],
                allow_polite,
            )
    }

    pub fn find_detailed(
        &self,
        detected_name: &str,
        fuzzy_threshold: f64,
    ) -> EntityNameMatchOutcome {
        self.find_detailed_for(detected_name, fuzzy_threshold, NameOf::UNKNOWN)
    }

    /// Like [`Self::find_detailed`], for a name whose kind the caller knows.
    pub fn find_detailed_for(
        &self,
        detected_name: &str,
        fuzzy_threshold: f64,
        asked: NameOf,
    ) -> EntityNameMatchOutcome {
        let Some(views) = &self.views else {
            return self.find_in_pool(detected_name, fuzzy_threshold, asked);
        };
        match views.view(asked) {
            Some(view) => view.find_in_pool(detected_name, fuzzy_threshold, asked),
            None => {
                let outcome = self.find_in_pool(detected_name, fuzzy_threshold, asked);
                if asked.is_unknown() {
                    views.or_unclear(detected_name, outcome)
                } else {
                    outcome
                }
            }
        }
    }

    fn find_in_pool(
        &self,
        detected_name: &str,
        fuzzy_threshold: f64,
        asked: NameOf,
    ) -> EntityNameMatchOutcome {
        if detected_name.is_empty() || self.names.is_empty() {
            return EntityNameMatchOutcome::NoMatch;
        }

        let allow_polite = asked.allows_polite();
        let detected_lower = normalize_resolution_query(detected_name);
        if let Some(outcome) = self.confident.outcome_in_pool(detected_name, asked) {
            return outcome;
        }

        if char_len(detected_name) >= 3 {
            if let Some(matches) = self.first_word_map.get(&detected_lower)
                && matches.len() == 1
            {
                return if self.candidate_vetoed(
                    detected_name,
                    &detected_lower,
                    matches[0],
                    allow_polite,
                ) {
                    EntityNameMatchOutcome::NoMatch
                } else {
                    matched_outcome(matches[0], MatchTier::FirstWord)
                };
            }

            if let Some(detected_first) = detected_name.split_whitespace().next() {
                let detected_first = normalize_resolution_query(detected_first);
                if detected_first != detected_lower
                    && char_len(&detected_first) >= 3
                    && let Some(matches) = self.first_word_map.get(&detected_first)
                    && matches.len() == 1
                {
                    let matched_name = self.names[matches[0]].as_str();
                    if single_token_first_word_match(&detected_first, matched_name) {
                        return if self.candidate_vetoed(
                            detected_name,
                            &detected_lower,
                            matches[0],
                            allow_polite,
                        ) {
                            EntityNameMatchOutcome::NoMatch
                        } else {
                            matched_outcome(matches[0], MatchTier::FirstWord)
                        };
                    }
                }
            }
        }

        let subset_matches: Vec<usize> = self
            .normalized
            .iter()
            .enumerate()
            .filter_map(|(candidate_index, name)| {
                token_subset_match(&detected_lower, name.as_deref()?).then_some(candidate_index)
            })
            .collect();
        if subset_matches.len() == 1 {
            return if self.candidate_vetoed(
                detected_name,
                &detected_lower,
                subset_matches[0],
                allow_polite,
            ) {
                EntityNameMatchOutcome::NoMatch
            } else {
                matched_outcome(subset_matches[0], MatchTier::TokenSubset)
            };
        }

        let prefix_matches: Vec<usize> = self
            .normalized
            .iter()
            .enumerate()
            .filter_map(|(candidate_index, name)| {
                prefix_token_match(&detected_lower, name.as_deref()?).then_some(candidate_index)
            })
            .collect();
        if prefix_matches.len() == 1 {
            return if self.candidate_vetoed(
                detected_name,
                &detected_lower,
                prefix_matches[0],
                allow_polite,
            ) {
                EntityNameMatchOutcome::NoMatch
            } else {
                matched_outcome(prefix_matches[0], MatchTier::Prefix)
            };
        }

        if char_len(detected_name) >= 4
            && let Some(outcome) = extract_one_fuzzy(
                detected_name,
                &self.fuzzy,
                fuzzy_threshold,
                |candidate_index| {
                    self.candidate_vetoed(
                        detected_name,
                        &detected_lower,
                        candidate_index,
                        allow_polite,
                    )
                },
            )
        {
            return outcome;
        }

        EntityNameMatchOutcome::NoMatch
    }
}

fn alnum_written_key(text: &str) -> String {
    name_filter_key(text)
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn insert_candidate(
    map: &mut BTreeMap<String, BTreeSet<usize>>,
    key: String,
    candidate_index: usize,
) {
    map.entry(key).or_default().insert(candidate_index);
}

fn map_outcome(
    map: &BTreeMap<String, BTreeSet<usize>>,
    key: &str,
    tier: MatchTier,
) -> Option<EntityNameMatchOutcome> {
    outcome_among(map.get(key)?, tier)
}

/// The one candidate, or a tie between several. None when there are none.
fn outcome_among(
    candidate_indices: &BTreeSet<usize>,
    tier: MatchTier,
) -> Option<EntityNameMatchOutcome> {
    let first = *candidate_indices.first()?;
    Some(if candidate_indices.len() == 1 {
        matched_outcome(first, tier)
    } else {
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: candidate_indices.iter().copied().collect(),
        }
    })
}

/// `outcome` without the candidates set aside, or `None` when that's all of
/// them.
fn without(
    outcome: EntityNameMatchOutcome,
    aside: &BTreeSet<usize>,
) -> Option<EntityNameMatchOutcome> {
    let (tier, mut indices) = match outcome {
        EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        } => (tier, vec![candidate_index]),
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices,
        } => (tier, candidate_indices),
        EntityNameMatchOutcome::NoMatch => return None,
    };
    indices.retain(|index| !aside.contains(index));
    let first = *indices.first()?;
    Some(if indices.len() == 1 {
        matched_outcome(first, tier)
    } else {
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: indices,
        }
    })
}

fn matched_outcome(candidate_index: usize, tier: MatchTier) -> EntityNameMatchOutcome {
    EntityNameMatchOutcome::Matched {
        candidate_index,
        tier,
    }
}

pub fn token_subset_match(name_a_lower: &str, name_b_lower: &str) -> bool {
    let tokens_a: Vec<&str> = unique_sorted_tokens(name_a_lower);
    let tokens_b: Vec<&str> = unique_sorted_tokens(name_b_lower);
    let (shorter, longer) = match tokens_a.len().cmp(&tokens_b.len()) {
        Ordering::Greater => (&tokens_b, &tokens_a),
        _ => (&tokens_a, &tokens_b),
    };
    shorter.len() >= 2 && shorter.iter().all(|token| longer.contains(token))
}

pub fn prefix_token_match(name_a_lower: &str, name_b_lower: &str) -> bool {
    let mut sorted_a: Vec<&str> = name_a_lower.split_whitespace().collect();
    let mut sorted_b: Vec<&str> = name_b_lower.split_whitespace().collect();
    sorted_a.sort_unstable();
    sorted_b.sort_unstable();
    if sorted_a.len() != sorted_b.len() {
        return false;
    }
    sorted_a.iter().zip(sorted_b.iter()).all(|(left, right)| {
        left == right
            || (char_len(left) >= 4 && right.starts_with(left))
            || (char_len(right) >= 4 && left.starts_with(right))
    })
}

fn first_word_key(name: &str) -> Option<String> {
    let first_word = normalize_resolution_query(name)
        .split_whitespace()
        .next()?
        .to_owned();
    (char_len(&first_word) >= 3).then_some(first_word)
}

pub fn first_word_match(query_lower: &str, entity_name: &str) -> bool {
    char_len(query_lower) >= 3 && first_word_key(entity_name).as_deref() == Some(query_lower)
}

pub fn single_token_first_word_match(query_first: &str, entity_name: &str) -> bool {
    !entity_name.is_empty()
        && entity_name.split_whitespace().count() == 1
        && first_word_match(query_first, entity_name)
}

fn unique_sorted_tokens(text: &str) -> Vec<&str> {
    let mut tokens: Vec<&str> = text.split_whitespace().collect();
    tokens.sort_unstable();
    tokens.dedup();
    tokens
}

pub fn token_sort(text: &str) -> String {
    let mut tokens: Vec<&str> = text.split_whitespace().collect();
    tokens.sort_unstable();
    tokens.join(" ")
}

/// Score two names the way Python `rapidfuzz.fuzz.token_sort_ratio` does.
///
/// Rust `rapidfuzz::fuzz::ratio` returns 0.0..=1.0, so this scales to Python's
/// 0..=100 range at the single scoring site callers compare thresholds against.
pub fn token_sort_ratio(left: &str, right: &str) -> f64 {
    rapidfuzz::fuzz::ratio(token_sort(left).chars(), token_sort(right).chars()) * 100.0
}

fn extract_one_fuzzy(
    query: &str,
    fuzzy_candidates: &[(String, BTreeSet<usize>)],
    fuzzy_threshold: f64,
    is_vetoed: impl Fn(usize) -> bool,
) -> Option<EntityNameMatchOutcome> {
    let sorted_query = token_sort(query);
    let mut best_score = None;
    let mut best_indices = BTreeSet::new();
    for (sorted_candidate, candidate_indices) in fuzzy_candidates {
        let score = rapidfuzz::fuzz::ratio(sorted_query.chars(), sorted_candidate.chars()) * 100.0;
        if score >= fuzzy_threshold {
            match best_score {
                Some(current_score) if score < current_score => {}
                Some(current_score) if score == current_score => {
                    best_indices.extend(candidate_indices.iter().copied());
                }
                _ => {
                    best_score = Some(score);
                    best_indices = candidate_indices.clone();
                }
            }
        }
    }
    if best_indices.is_empty() {
        return None;
    }
    if best_indices.len() == 1 {
        let winner = *best_indices
            .first()
            .expect("one fuzzy candidate index exists");
        (!is_vetoed(winner)).then(|| matched_outcome(winner, MatchTier::Fuzzy))
    } else if best_indices.iter().any(|&index| is_vetoed(index)) {
        None
    } else {
        Some(EntityNameMatchOutcome::Ambiguous {
            tier: MatchTier::Fuzzy,
            candidate_indices: best_indices.into_iter().collect(),
        })
    }
}

pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

#[derive(Debug, Default)]
struct OrderedFuzzyCandidates {
    keys: Vec<String>,
    values: BTreeMap<String, BTreeSet<usize>>,
}

impl OrderedFuzzyCandidates {
    fn insert(&mut self, key: &str, candidate_index: usize) {
        match self.values.entry(key.to_string()) {
            Entry::Vacant(entry) => {
                self.keys.push(entry.key().clone());
                entry.insert(BTreeSet::from([candidate_index]));
            }
            Entry::Occupied(entry) => {
                entry.into_mut().insert(candidate_index);
            }
        }
    }

    fn iter(&self) -> impl Iterator<Item = (&str, &BTreeSet<usize>)> {
        self.keys.iter().filter_map(|key| {
            self.values
                .get(key)
                .map(|candidate_indices| (key.as_str(), candidate_indices))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(
        id: Option<&str>,
        name: &str,
        aka: &[&str],
        emails: &[&str],
    ) -> EntityNameCandidate {
        EntityNameCandidate {
            id: id.map(str::to_string),
            name: name.to_string(),
            aka: aka.iter().map(|item| (*item).to_string()).collect(),
            emails: emails.iter().map(|item| (*item).to_string()).collect(),
        }
    }

    fn assert_match(
        query: &str,
        candidates: &[EntityNameCandidate],
        fuzzy_threshold: f64,
        expected_index: usize,
        expected_id: Option<&str>,
        expected_tier: MatchTier,
    ) {
        let result = find_matching_entity(query, candidates, fuzzy_threshold)
            .expect("query should match one candidate");
        assert_eq!(result.candidate_index, expected_index);
        assert_eq!(
            candidates[result.candidate_index].id.as_deref(),
            expected_id
        );
        assert_eq!(result.tier, expected_tier);
    }

    fn assert_no_match(query: &str, candidates: &[EntityNameCandidate], fuzzy_threshold: f64) {
        assert_eq!(
            find_matching_entity(query, candidates, fuzzy_threshold),
            None
        );
    }

    fn assert_ambiguous(
        query: &str,
        candidates: &[EntityNameCandidate],
        fuzzy_threshold: f64,
        tier: MatchTier,
        candidate_indices: Vec<usize>,
    ) {
        assert_eq!(
            find_matching_entity_detailed(query, candidates, fuzzy_threshold),
            EntityNameMatchOutcome::Ambiguous {
                tier,
                candidate_indices,
            }
        );
    }

    fn assert_detailed_match(
        query: &str,
        candidates: &[EntityNameCandidate],
        fuzzy_threshold: f64,
        candidate_index: usize,
        tier: MatchTier,
    ) {
        assert_eq!(
            find_matching_entity_detailed(query, candidates, fuzzy_threshold),
            EntityNameMatchOutcome::Matched {
                candidate_index,
                tier,
            }
        );
    }

    #[test]
    fn exact_name_matches_tier_1() {
        let candidates = [candidate(
            Some("robert_johnson"),
            "Robert Johnson",
            &[],
            &[],
        )];
        assert_match(
            "Robert Johnson",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::Exact,
        );
    }

    #[test]
    fn exact_id_matches_tier_1() {
        let candidates = [candidate(
            Some("robert_johnson"),
            "Robert Johnson",
            &[],
            &[],
        )];
        assert_match(
            "robert_johnson",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::Exact,
        );
    }

    #[test]
    fn exact_aka_matches_tier_1() {
        let candidates = [candidate(
            Some("robert_johnson"),
            "Robert Johnson",
            &["Bob"],
            &[],
        )];
        assert_match(
            "Bob",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::Exact,
        );
    }

    #[test]
    fn case_insensitive_name_id_and_aka_match_tier_2() {
        let candidates = [candidate(
            Some("robert_johnson"),
            "Robert Johnson",
            &["Bob"],
            &[],
        )];
        assert_match(
            "robert johnson",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::CaseInsensitive,
        );
        assert_match(
            "ROBERT_JOHNSON",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::CaseInsensitive,
        );
        assert_match(
            "bob",
            &candidates,
            90.0,
            0,
            Some("robert_johnson"),
            MatchTier::CaseInsensitive,
        );
    }

    #[test]
    fn unified_normalization_resolves_opaque_unicode_pairs_at_tier_2() {
        let cases = [
            ("Straße Handel", "STRASSE HANDEL"),
            ("ΟΔΥΣΣΕΥΣ", "οδυσσευσ"),
            ("ﬁrefly labs", "firefly labs"),
        ];
        for (query, name) in cases {
            let candidates = [candidate(Some("xx_opaque_identity"), name, &[], &[])];
            assert_match(
                query,
                &candidates,
                90.0,
                0,
                Some("xx_opaque_identity"),
                MatchTier::CaseInsensitive,
            );
        }
    }

    #[test]
    fn email_matches_tier_3_when_query_contains_at() {
        let candidates = [candidate(
            Some("alice"),
            "Alice Example",
            &[],
            &["alice@example.com"],
        )];
        assert_match(
            "alice@example.com",
            &candidates,
            90.0,
            0,
            Some("alice"),
            MatchTier::Email,
        );
        assert_match(
            "ALICE@EXAMPLE.COM",
            &candidates,
            90.0,
            0,
            Some("alice"),
            MatchTier::Email,
        );
    }

    #[test]
    fn email_map_is_gated_by_at_sign() {
        let candidates = [candidate(Some("alice"), "Alice Example", &[], &["handle"])];
        assert_no_match("handle", &candidates, 90.0);
    }

    #[test]
    fn slugified_query_matches_raw_id_tier_4() {
        let candidates = [candidate(Some("some_name"), "Different", &[], &[])];
        assert_match(
            "Some Name",
            &candidates,
            100.0,
            0,
            Some("some_name"),
            MatchTier::Slug,
        );
    }

    #[test]
    fn first_word_short_to_long_matches_tier_5() {
        let candidates = [candidate(Some("javier_garcia"), "Javier Garcia", &[], &[])];
        assert_match(
            "Javier",
            &candidates,
            90.0,
            0,
            Some("javier_garcia"),
            MatchTier::FirstWord,
        );
    }

    #[test]
    fn first_word_long_to_short_matches_single_token_tier_5() {
        let candidates = [candidate(Some("javier"), "Javier", &[], &[])];
        assert_match(
            "Javier Garcia",
            &candidates,
            90.0,
            0,
            Some("javier"),
            MatchTier::FirstWord,
        );
    }

    #[test]
    fn ambiguous_first_word_matches_return_none() {
        let short_to_long = [
            candidate(Some("jg"), "Javier Garcia", &[], &[]),
            candidate(Some("jr"), "Javier Rodriguez", &[], &[]),
        ];
        assert_no_match("Javier", &short_to_long, 100.0);

        let long_to_short = [
            candidate(Some("j"), "Javier", &[], &[]),
            candidate(Some("jr"), "Javier Rodriguez", &[], &[]),
        ];
        assert_no_match("Javier Garcia", &long_to_short, 100.0);
    }

    #[test]
    fn first_word_requires_three_characters() {
        let candidates = [candidate(Some("li_wei"), "Li Wei", &[], &[])];
        assert_no_match("Li", &candidates, 90.0);
    }

    #[test]
    fn token_subset_matches_both_directions_tier_6() {
        let long_name = [candidate(
            Some("josh_jones_dilworth"),
            "Josh Jones Dilworth",
            &[],
            &[],
        )];
        assert_match(
            "Jones Dilworth",
            &long_name,
            100.0,
            0,
            Some("josh_jones_dilworth"),
            MatchTier::TokenSubset,
        );

        let short_name = [candidate(
            Some("jones_dilworth"),
            "Jones Dilworth",
            &[],
            &[],
        )];
        assert_match(
            "Josh Jones Dilworth",
            &short_name,
            100.0,
            0,
            Some("jones_dilworth"),
            MatchTier::TokenSubset,
        );
    }

    #[test]
    fn token_subset_single_token_non_first_token_returns_none_at_default_threshold() {
        let candidates = [candidate(
            Some("josh_jones_dilworth"),
            "Josh Jones Dilworth",
            &[],
            &[],
        )];
        assert_no_match("Dilworth", &candidates, 90.0);
    }

    #[test]
    fn ambiguous_token_subset_returns_none() {
        let candidates = [
            candidate(Some("josh"), "Josh Jones Dilworth", &[], &[]),
            candidate(Some("mary"), "Mary Jones Dilworth", &[], &[]),
        ];
        assert_no_match("Jones Dilworth", &candidates, 100.0);
    }

    #[test]
    fn prefix_matches_both_directions_tier_7() {
        let full = [candidate(
            Some("christopher_dewolfe"),
            "Christopher DeWolfe",
            &[],
            &[],
        )];
        assert_match(
            "Chris DeWolfe",
            &full,
            100.0,
            0,
            Some("christopher_dewolfe"),
            MatchTier::Prefix,
        );

        let short = [candidate(Some("chris_dewolfe"), "Chris DeWolfe", &[], &[])];
        assert_match(
            "Christopher DeWolfe",
            &short,
            100.0,
            0,
            Some("chris_dewolfe"),
            MatchTier::Prefix,
        );
    }

    #[test]
    fn prefix_requires_four_characters() {
        let candidates = [candidate(
            Some("jonathan_smith"),
            "Jonathan Smith",
            &[],
            &[],
        )];
        assert_no_match("Jon Smith", &candidates, 90.0);
        assert_match(
            "Jona Smith",
            &candidates,
            100.0,
            0,
            Some("jonathan_smith"),
            MatchTier::Prefix,
        );
    }

    #[test]
    fn prefix_requires_same_token_count_at_default_threshold() {
        let candidates = [candidate(
            Some("cjd"),
            "Christopher James DeWolfe",
            &[],
            &[],
        )];
        assert_no_match("Chris DeWolfe", &candidates, 90.0);
    }

    #[test]
    fn ambiguous_prefix_returns_none() {
        let candidates = [
            candidate(Some("cd"), "Christopher DeWolfe", &[], &[]),
            candidate(Some("chd"), "Christine DeWolfe", &[], &[]),
        ];
        assert_no_match("Chris DeWolfe", &candidates, 100.0);
    }

    #[test]
    fn fuzzy_typo_matches_tier_8() {
        let candidates = [candidate(
            Some("christopher_dewolfe"),
            "Christopher DeWolfe",
            &[],
            &[],
        )];
        assert_match(
            "Christoph DeWolffe",
            &candidates,
            90.0,
            0,
            Some("christopher_dewolfe"),
            MatchTier::Fuzzy,
        );
    }

    #[test]
    fn fuzzy_below_threshold_returns_none() {
        let candidates = [candidate(
            Some("christopher_dewolfe"),
            "Christopher DeWolfe",
            &[],
            &[],
        )];
        assert_no_match("Christoph DeWolffe", &candidates, 99.0);
    }

    #[test]
    fn fuzzy_cutoff_is_inclusive() {
        let candidates = [candidate(
            Some("christopher_dewolfe"),
            "Christopher DeWolfe",
            &[],
            &[],
        )];
        assert_match(
            "Christoph DeWolffe",
            &candidates,
            91.89189189189189,
            0,
            Some("christopher_dewolfe"),
            MatchTier::Fuzzy,
        );
    }

    #[test]
    fn fuzzy_tie_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("first"), "Alicia X", &[], &[]),
            candidate(Some("second"), "Alicia Y", &[], &[]),
        ];
        // The retired Python matcher kept the first tied fuzzy key; native must
        // refuse to choose between distinct entities.
        assert_no_match("Alicia", &candidates, 50.0);
        assert_ambiguous("Alicia", &candidates, 50.0, MatchTier::Fuzzy, vec![0, 1]);
    }

    #[test]
    fn rapidfuzz_ratio_is_scaled_to_python_percent() {
        let score =
            rapidfuzz::fuzz::ratio("Alicia Johnson".chars(), "Alice Johnson".chars()) * 100.0;
        assert!((score - 88.88888888888889).abs() < 1e-9);
    }

    #[test]
    fn high_confidence_boundary_matches_python_tiers() {
        assert!(MatchTier::Exact.is_high_confidence());
        assert!(MatchTier::CaseInsensitive.is_high_confidence());
        assert!(MatchTier::Email.is_high_confidence());
        assert!(MatchTier::Slug.is_high_confidence());
        assert!(!MatchTier::FirstWord.is_high_confidence());
        assert!(!MatchTier::TokenSubset.is_high_confidence());
        assert!(!MatchTier::Prefix.is_high_confidence());
        assert!(!MatchTier::Fuzzy.is_high_confidence());
    }

    #[test]
    fn id_present_does_not_add_name_slug() {
        let candidates = [candidate(Some("custom_id"), "Some Name", &[], &[])];
        assert_no_match("some_name", &candidates, 100.0);
    }

    #[test]
    fn id_absent_synthetic_name_slug_matches_idless() {
        let candidates = [candidate(None, "Some Name", &[], &[])];
        assert_match("some_name", &candidates, 100.0, 0, None, MatchTier::Slug);
    }

    #[test]
    fn raw_id_not_slugified() {
        let candidates = [candidate(Some("some-id"), "Unrelated", &[], &[])];
        assert_no_match("some id", &candidates, 100.0);
    }

    #[test]
    fn first_word_ignores_aka() {
        let candidates = [candidate(
            Some("robert"),
            "Robert Johnson",
            &["Bob Johnson"],
            &[],
        )];
        assert_no_match("Bob", &candidates, 90.0);
    }

    #[test]
    fn token_subset_uses_name_only_not_aka() {
        let candidates = [candidate(
            Some("r"),
            "Robert Johnson",
            &["Josh Jones Dilworth"],
            &[],
        )];
        assert_no_match("Jones Dilworth", &candidates, 100.0);
    }

    #[test]
    fn prefix_uses_name_only_not_aka() {
        let candidates = [candidate(
            Some("r"),
            "Robert Johnson",
            &["Christopher DeWolfe"],
            &[],
        )];
        assert_no_match("Chris DeWolfe", &candidates, 100.0);
    }

    #[test]
    fn fuzzy_candidates_exclude_id() {
        let candidates = [candidate(
            Some("robert_johnson"),
            "Completely Different",
            &[],
            &[],
        )];
        assert_no_match("robert_johnsn", &candidates, 90.0);
    }

    #[test]
    fn long_to_short_ambiguity_counted_before_single_token_check() {
        let candidates = [
            candidate(Some("javier"), "Javier", &[], &[]),
            candidate(Some("jr"), "Javier Rodriguez", &[], &[]),
        ];
        assert_no_match("Javier Garcia", &candidates, 100.0);
    }

    #[test]
    fn leading_and_trailing_space_queries_match_first_word_after_normalization() {
        let candidates = [candidate(Some("jg"), "Javier Garcia", &[], &[])];
        assert_match(
            " Javier",
            &candidates,
            100.0,
            0,
            Some("jg"),
            MatchTier::FirstWord,
        );
        assert_match(
            "Javier ",
            &candidates,
            100.0,
            0,
            Some("jg"),
            MatchTier::FirstWord,
        );
    }

    #[test]
    fn whitespace_only_query_returns_none() {
        let candidates = [candidate(Some("alice"), "Alice", &[], &[])];
        assert_no_match("   ", &candidates, 90.0);
    }

    #[test]
    fn whitespace_only_entity_name_skips_first_word_but_stays_matchable() {
        let candidates = [candidate(Some("x"), "   ", &[], &[])];
        // Python raises IndexError for all three cases during map building, so
        // these pin Rust's intentional non-panicking divergence, not parity.
        assert_no_match("Bob", &candidates, 90.0);
        assert_match("x", &candidates, 90.0, 0, Some("x"), MatchTier::Exact);
        assert_match("   ", &candidates, 90.0, 0, Some("x"), MatchTier::Exact);
    }

    #[test]
    fn fuzzy_len_under_four_skipped() {
        let candidates = [candidate(Some("alice"), "Alice", &[], &[])];
        assert_no_match("Ali", &candidates, 50.0);
    }

    #[test]
    fn duplicate_exact_key_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("a"), "Alex Doe", &[], &[]),
            candidate(Some("b"), "Alex Doe", &[], &[]),
        ];
        // The retired Python matcher last-wrote duplicate exact keys; native
        // must refuse to choose between distinct entities.
        assert_no_match("Alex Doe", &candidates, 90.0);
        assert_ambiguous("Alex Doe", &candidates, 90.0, MatchTier::Exact, vec![0, 1]);
    }

    #[test]
    fn duplicate_case_insensitive_key_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("first"), "Alex Doe", &[], &[]),
            candidate(Some("second"), "alex doe", &[], &[]),
        ];
        // The retired Python matcher last-wrote duplicate folded keys; native
        // must refuse to choose between distinct entities.
        assert_no_match("ALEX DOE", &candidates, 90.0);
        assert_ambiguous(
            "ALEX DOE",
            &candidates,
            90.0,
            MatchTier::CaseInsensitive,
            vec![0, 1],
        );
    }

    #[test]
    fn duplicate_id_key_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("shared_slug"), "First", &[], &[]),
            candidate(Some("shared_slug"), "Second", &[], &[]),
        ];
        // The retired Python matcher last-wrote duplicate ID keys; native must
        // refuse to choose between distinct entities.
        assert_no_match("shared slug", &candidates, 90.0);
        assert_ambiguous(
            "shared slug",
            &candidates,
            90.0,
            MatchTier::Slug,
            vec![0, 1],
        );
    }

    #[test]
    fn duplicate_email_key_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("first"), "First", &[], &["shared@example.com"]),
            candidate(Some("second"), "Second", &[], &["shared@example.com"]),
        ];
        // The retired Python matcher last-wrote duplicate email keys; native
        // must refuse to choose between distinct entities.
        assert_no_match("SHARED@EXAMPLE.COM", &candidates, 90.0);
        assert_ambiguous(
            "SHARED@EXAMPLE.COM",
            &candidates,
            90.0,
            MatchTier::Email,
            vec![0, 1],
        );
    }

    #[test]
    fn duplicate_fuzzy_key_reports_ambiguous_candidate_indices() {
        let candidates = [
            candidate(Some("first"), "Alice Doe", &[], &[]),
            candidate(Some("second"), "Alice Doe", &[], &[]),
        ];
        // The retired Python matcher last-wrote duplicate fuzzy keys; native
        // must refuse to choose between distinct entities.
        assert_no_match("Alce Doe", &candidates, 80.0);
        assert_ambiguous("Alce Doe", &candidates, 80.0, MatchTier::Fuzzy, vec![0, 1]);
    }

    #[test]
    fn repeated_exact_key_contributions_from_one_candidate_still_match() {
        // Regression guard: ambiguity deduplicates by candidate index, not key contribution.
        let candidates = [candidate(Some("Alex"), "Alex", &["Alex"], &[])];
        assert_match("Alex", &candidates, 90.0, 0, Some("Alex"), MatchTier::Exact);
        assert_detailed_match("Alex", &candidates, 90.0, 0, MatchTier::Exact);
    }

    #[test]
    fn fuzzy_tied_contributions_from_one_candidate_still_match() {
        // Regression guard: ambiguity deduplicates by candidate index, not key contribution.
        let candidates = [candidate(
            Some("first"),
            "Completely Different",
            &["Alicia X", "Alicia Y"],
            &[],
        )];
        assert_match(
            "Alicia",
            &candidates,
            50.0,
            0,
            Some("first"),
            MatchTier::Fuzzy,
        );
        assert_detailed_match("Alicia", &candidates, 50.0, 0, MatchTier::Fuzzy);
    }

    #[test]
    fn empty_name_skips_all_maps() {
        let candidates = [candidate(
            Some("id_only"),
            "",
            &["Alias"],
            &["id@example.com"],
        )];
        assert_no_match("id_only", &candidates, 90.0);
        assert_no_match("Alias", &candidates, 90.0);
        assert_no_match("id@example.com", &candidates, 90.0);
    }

    #[test]
    fn polite_honorifics_match_confidently_while_role_titles_and_conflicts_are_vetoed() {
        let person = PoliteCandidateMeta {
            is_person: true,
            is_place: false,
            is_principal: false,
        };
        let company = PoliteCandidateMeta {
            is_person: false,
            is_place: false,
            is_principal: false,
        };
        let principal = PoliteCandidateMeta {
            is_person: true,
            is_place: false,
            is_principal: true,
        };

        // Untyped default ConfidentMatcher / find_matching_entity is fail-closed
        // with respect to Layer A polite matching.
        let ja = [candidate(Some("tian_zhong"), "田中", &[], &[])];
        assert_eq!(ConfidentMatcher::new(&ja).outcome("田中さん"), None);
        assert_no_match("田中さん", &ja, 90.0);

        // Guarded Person Layer A polite matching across Japanese and Korean forms.
        for query in ["田中さん", "田中様", "田中さま"] {
            assert_eq!(
                find_matching_entity_with_polite(query, &ja, &[person], 90.0),
                Some(EntityNameMatch {
                    candidate_index: 0,
                    tier: MatchTier::CaseInsensitive,
                })
            );
            assert_eq!(
                ConfidentMatcher::with_polite_guards(&ja, &[person]).outcome(query),
                Some(EntityNameMatchOutcome::Matched {
                    candidate_index: 0,
                    tier: MatchTier::CaseInsensitive,
                })
            );
        }
        let ko = [candidate(Some("gim_seo_yeon"), "김서연", &[], &[])];
        for query in ["김서연님", "김서연 님", "김서연 씨"] {
            assert_eq!(
                find_matching_entity_with_polite(query, &ko, &[person], 90.0),
                Some(EntityNameMatch {
                    candidate_index: 0,
                    tier: MatchTier::CaseInsensitive,
                })
            );
        }

        // Guarded polite matching excludes non-Person, conflicting-title, and guarded principals.
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&ja, &[company]).outcome("田中さん"),
            None
        );
        let conflict_pool = [
            candidate(Some("t1"), "田中", &["田中部長"], &[]),
            candidate(Some("t2"), "田中課長", &[], &[]),
        ];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&conflict_pool, &[person, person])
                .outcome("田中さん"),
            None
        );
        let principal_pool = [
            candidate(Some("owner"), "김민수", &[], &[]),
            candidate(Some("colleague"), "김민수 과장", &[], &[]),
        ];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&principal_pool, &[principal, person])
                .outcome("김민수님"),
            None
        );

        // Tier 4 Slug priority over Layer A polite for non-transliteration matches,
        // while transliteration collisions still defer to Layer A polite, and renames stay matched.
        let slug_vs_polite = [
            candidate(None, "Alice.", &[], &[]),
            candidate(Some("alice_san"), "Aliceさん", &[], &[]),
        ];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&slug_vs_polite, &[company, person])
                .outcome("Alice"),
            Some(EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                tier: MatchTier::Slug,
            })
        );
        let ja_slug_vs_polite = [
            candidate(Some("tian_zhong"), "『田中』", &[], &[]),
            candidate(Some("tian_zhong_san"), "田中さん", &[], &[]),
        ];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&ja_slug_vs_polite, &[company, person])
                .outcome("田中"),
            Some(EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                tier: MatchTier::Slug,
            })
        );
        let translit_vs_polite = [
            candidate(Some("shan_ben"), "山本", &[], &[]),
            candidate(Some("shan_ben_san"), "杉本さん", &[], &[]),
        ];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&translit_vs_polite, &[person, person])
                .outcome("杉本"),
            Some(EntityNameMatchOutcome::Matched {
                candidate_index: 1,
                tier: MatchTier::CaseInsensitive,
            })
        );
        let renamed = [candidate(Some("jane"), "Jane Doe", &[], &[])];
        assert_eq!(
            ConfidentMatcher::with_polite_guards(&renamed, &[person]).outcome("Jane!"),
            Some(EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                tier: MatchTier::Slug,
            })
        );

        // Role titles never match automatically (including space-separated Tier 5 FirstWord).
        assert_no_match("田中部長", &ja, 90.0);
        assert_no_match("김서연 과장님", &ko, 90.0);
        assert_no_match(
            "トヨタ社長",
            &[candidate(Some("toyota"), "トヨタ", &[], &[])],
            90.0,
        );
        assert_no_match(
            "네이버 대표님",
            &[candidate(Some("naver"), "네이버", &[], &[])],
            90.0,
        );
        assert_no_match(
            "네이버",
            &[candidate(Some("naver_ceo"), "네이버 대표님", &[], &[])],
            90.0,
        );
        // Department-qualified role titles are also vetoed across Tier 5 FirstWord and Tier 8 Fuzzy.
        assert_no_match(
            "네이버 개발팀장님",
            &[candidate(Some("naver"), "네이버", &[], &[])],
            70.0,
        );
        assert_no_match(
            "김민수 영업팀장님",
            &[candidate(Some("gim_min_su"), "김민수", &[], &[])],
            70.0,
        );
        assert_no_match(
            "長谷川 営業部長",
            &[candidate(Some("hasegawa"), "長谷川", &[], &[])],
            70.0,
        );
        assert_no_match(
            "長谷川営業部長",
            &[candidate(Some("hasegawa"), "長谷川", &[], &[])],
            70.0,
        );
        // Bare Korean titles/products stay out of ConfidentMatcher.
        assert_eq!(
            ConfidentMatcher::new(&[candidate(Some("macbook"), "맥북", &[], &[])])
                .outcome("맥북 프로"),
            None
        );
        assert_eq!(
            ConfidentMatcher::new(&[candidate(Some("claude"), "클로드", &[], &[])])
                .outcome("클로드 프로"),
            None
        );

        // Post-merge { name: "田中", aka: ["田中部長"] } matches "田中さん" with polite guards
        // and never matches "田中課長".
        let merged = [candidate(Some("tian_zhong"), "田中", &["田中部長"], &[])];
        assert_eq!(
            find_matching_entity_with_polite("田中さん", &merged, &[person], 90.0),
            Some(EntityNameMatch {
                candidate_index: 0,
                tier: MatchTier::CaseInsensitive,
            })
        );
        assert_no_match("田中課長", &merged, 90.0);
        assert_eq!(
            find_matching_entity_with_polite("田中課長", &merged, &[person], 90.0),
            None
        );

        // Conflicting role titles (including compound/prefixed ranks) are vetoed across all tiers including Fuzzy.
        for (saved_name, query) in [
            ("김민수 부장님", "김민수 본부장님"),
            ("김민수 부사장님", "김민수 사장님"),
            ("김민수 대표이사님", "김민수 이사님"),
            ("長谷川副部長", "長谷川部長"),
            ("長谷川社長", "長谷川副社長"),
            ("長谷川社長様", "長谷川副社長様"),
            ("長谷川部長さん", "長谷川副部長さん"),
            ("佐々木教授", "佐々木准教授"),
            ("田中部長", "田中課長"),
            ("김민수 영업팀장님", "김민수 영업부장님"),
            ("김민수 해외영업팀장님", "김민수 해외영업부장님"),
            ("長谷川営業部長", "長谷川営業課長"),
        ] {
            let cands = [candidate(Some("c1"), saved_name, &[], &[])];
            assert_no_match(query, &cands, 70.0);
            let rev = [candidate(Some("c2"), query, &[], &[])];
            assert_no_match(saved_name, &rev, 70.0);
        }

        // Pinyin/romanization collisions never match.
        assert_no_match("杉本さん", &[candidate(None, "山本", &[], &[])], 90.0);
        assert_no_match("김유나님", &[candidate(None, "김윤아", &[], &[])], 90.0);
        assert_no_match("田中太郎", &[candidate(None, "田中花子", &[], &[])], 90.0);

        // Vetoed candidates must NEVER drop out before uniqueness or best_score tracking
        // and promote a different tied or lower-scoring candidate into a new auto-merge.
        assert_no_match(
            "John Kim",
            &[
                candidate(Some("jk_mgr"), "John Kim 과장님", &[], &[]),
                candidate(Some("jk_jr"), "John Kim Jr", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "박 김민수",
            &[
                candidate(Some("pkm_mgr"), "박 김민수 과장님", &[], &[]),
                candidate(Some("pkm_daeri"), "박 김민수 대리", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "Hasegawa Taro",
            &[
                candidate(Some("ht_bucho"), "Hasegawa Taro部長", &[], &[]),
                candidate(Some("ht_tarosuke"), "Hasegawa Tarosuke", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "長谷川 太郎副部長",
            &[
                candidate(Some("ht_b"), "長谷川 太郎部長", &[], &[]),
                candidate(Some("ht_fb"), "長谷川 太副部長", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "김민수 부장님",
            &[
                candidate(Some("kms_bb"), "김민수 본부장님", &[], &[]),
                candidate(Some("kms_bw"), "김민수 부원", &[], &[]),
            ],
            70.0,
        );

        // Cross-tier non-fallthrough: a vetoed unique winner at Tiers 5–7 must
        // return NoMatch immediately rather than falling through to a lower-tier candidate.
        assert_no_match(
            "長谷川健",
            &[
                candidate(Some("hk_bucho"), "長谷川健 部長", &[], &[]),
                candidate(Some("hk_ta"), "長谷川健太", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "Alice 과장님",
            &[
                candidate(Some("alice"), "Alice", &[], &[]),
                candidate(Some("alicea_mgr"), "Alicea 과장님", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "John Smith",
            &[
                candidate(Some("js_mgr"), "John Smith 과장님", &[], &[]),
                candidate(Some("js_son"), "John Smithson", &[], &[]),
            ],
            90.0,
        );
        assert_no_match(
            "Christopher",
            &[
                candidate(Some("chris_vb"), "Christopher副部長", &[], &[]),
                candidate(Some("christophes"), "Christophes", &[], &[]),
            ],
            90.0,
        );

        // Latin-script + Japanese role titles and different-department conflicts veto cleanly.
        assert_no_match(
            "Toyota 社長",
            &[candidate(Some("toyota"), "Toyota", &[], &[])],
            70.0,
        );
        assert_no_match(
            "Google社長",
            &[candidate(Some("google"), "Google", &[], &[])],
            70.0,
        );
        assert_no_match(
            "Toyota 副社長",
            &[candidate(Some("toyota_ceo"), "Toyota 社長", &[], &[])],
            70.0,
        );
        assert_no_match(
            "김민수 영업팀장님",
            &[candidate(Some("kms_dev"), "김민수 개발부장님", &[], &[])],
            70.0,
        );
        assert_no_match(
            "長谷川営業部長",
            &[candidate(Some("h_dev"), "長谷川開発課長", &[], &[])],
            70.0,
        );

        // Long-name polite queries (>= 90% fuzzy ratio, e.g. "Alice Smith님" vs
        // "Alice Smith" = 95.65%) must not bypass Layer A polite guards via Tier 8
        // fuzzy matching or bare Korean role titles via TokenSubset/Prefix/Fuzzy.
        let non_person = PoliteCandidateMeta {
            is_person: false,
            is_place: false,
            is_principal: false,
        };
        let person = PoliteCandidateMeta {
            is_person: true,
            is_place: false,
            is_principal: false,
        };
        let principal = PoliteCandidateMeta {
            is_person: true,
            is_place: false,
            is_principal: true,
        };
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "Alice Smith님",
                &[candidate(Some("alice_co"), "Alice Smith", &[], &[])],
                &[non_person],
                90.0,
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "Alice Smith님",
                &[
                    candidate(Some("alice_owner"), "Alice Smith", &[], &[]),
                    candidate(Some("alice_mgr"), "Alice Smith 과장", &[], &[]),
                ],
                &[principal, person],
                90.0,
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "Alice Smith 씨",
                &[
                    candidate(Some("alice_owner"), "Alice Smith", &[], &[]),
                    candidate(Some("alice_colleague"), "Alice Smith님", &[], &[]),
                ],
                &[principal, person],
                90.0,
            ),
            EntityNameMatchOutcome::NoMatch
        );
        let polite_person_matcher = NameMatcher::with_polite_guards(
            &[candidate(Some("alice_nim"), "Alice Smith님", &[], &[])],
            &[person],
        );
        assert_eq!(
            polite_person_matcher.find_detailed_for("Alice Smith", 90.0, NameOf::THING),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "Alice Smith 과장",
                &[candidate(Some("alice"), "Alice Smith", &[], &[])],
                &[person],
                90.0,
            ),
            EntityNameMatchOutcome::NoMatch
        );

        // After an owner-approved merge attaches a titled alias to a bare person
        // (`Minsu Kim` + aka `Minsu Kim 과장님`; `長谷川健太郎` + aka `長谷川健太郎部長`),
        // bare heuristic queries (`Minsu`, `長谷川健`) still match cleanly, while
        // title-only candidates and conflicting-title queries remain vetoed.
        let merged_people = [
            candidate(Some("minsu_kim"), "Minsu Kim", &["Minsu Kim 과장님"], &[]),
            candidate(
                Some("hasegawa_kentaro"),
                "長谷川健太郎",
                &["長谷川健太郎部長"],
                &[],
            ),
            candidate(Some("tanaka"), "田中", &["田中部長"], &[]),
        ];
        let merged_meta = [person, person, person];
        assert_eq!(
            find_matching_entity_detailed_with_polite("Minsu", &merged_people, &merged_meta, 90.0),
            EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                tier: MatchTier::FirstWord,
            }
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "長谷川健",
                &merged_people,
                &merged_meta,
                90.0
            ),
            EntityNameMatchOutcome::Matched {
                candidate_index: 1,
                tier: MatchTier::Prefix,
            }
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "田中課長",
                &merged_people,
                &merged_meta,
                90.0
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "Minsu",
                &[candidate(Some("minsu_mgr"), "Minsu Kim 과장님", &[], &[])],
                &[person],
                90.0,
            ),
            EntityNameMatchOutcome::NoMatch
        );

        // Reverse post-merge direction: once an owner approves merging a titled
        // alias onto a bare `Person` record, spacing/bare variants of that exact
        // same title still match through heuristic tiers (`FirstWord`/`Prefix`),
        // while conflicting titles remain vetoed.
        let kim_merged = [candidate(Some("kim_sy"), "김서연", &["김서연 과장님"], &[])];
        let namgung_merged = [candidate(
            Some("namgung_sy"),
            "남궁서연",
            &["남궁서연 과장님"],
            &[],
        )];
        let tanaka_merged = [candidate(
            Some("tanaka_k"),
            "田中健太郎",
            &["田中健太郎部長"],
            &[],
        )];
        assert!(matches!(
            find_matching_entity_detailed_with_polite("김서연 과장", &kim_merged, &[person], 90.0),
            EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                ..
            }
        ));
        assert!(matches!(
            find_matching_entity_detailed_with_polite(
                "남궁서연과장님",
                &namgung_merged,
                &[person],
                90.0
            ),
            EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                ..
            }
        ));
        assert!(matches!(
            find_matching_entity_detailed_with_polite(
                "田中健太郎 部長",
                &tanaka_merged,
                &[person],
                90.0
            ),
            EntityNameMatchOutcome::Matched {
                candidate_index: 0,
                ..
            }
        ));
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "김서연 부장님",
                &kim_merged,
                &[person],
                90.0
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "남궁서연부장님",
                &namgung_merged,
                &[person],
                90.0
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite(
                "田中健太郎課長",
                &tanaka_merged,
                &[person],
                90.0
            ),
            EntityNameMatchOutcome::NoMatch
        );
        assert!(!candidate_has_role_title_mismatch(
            "김서연과장님",
            &["김서연".to_string(), "김서연 과장님".to_string()],
        ));
        assert!(!candidate_has_role_title_mismatch(
            "田中 部長",
            &["田中".to_string(), "田中部長".to_string()],
        ));
        assert!(candidate_has_role_title_mismatch(
            "田中課長",
            &["田中".to_string(), "田中部長".to_string()],
        ));

        // Space-before-`님` Korean titles and unspaced Latin+Korean `-님` titles
        // must never auto-match bare entities or conflicting titles across
        // FirstWord / Prefix / Fuzzy tiers.
        let naver = [candidate(Some("naver"), "네이버", &[], &[])];
        let kim_bare = [candidate(Some("kim_sy"), "김서연", &[], &[])];
        let kim_hq = [candidate(Some("kim_hq"), "김민수 본부장 님", &[], &[])];
        let google = [candidate(Some("google"), "Google", &[], &[])];
        let alice = [candidate(Some("alice"), "Alice", &[], &[])];
        let company = PoliteCandidateMeta {
            is_person: false,
            is_place: false,
            is_principal: false,
        };
        assert_eq!(
            find_matching_entity_detailed_with_polite("네이버 대표 님", &naver, &[company], 90.0),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite("김서연 과장 님", &kim_bare, &[person], 90.0),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite("김민수 부장 님", &kim_hq, &[person], 90.0),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite("Google대표님", &google, &[company], 90.0),
            EntityNameMatchOutcome::NoMatch
        );
        assert_eq!(
            find_matching_entity_detailed_with_polite("Alice과장님", &alice, &[person], 90.0),
            EntityNameMatchOutcome::NoMatch
        );
        assert!(!crate::is_name_variant_match("네이버", "네이버 대표 님"));
        assert!(!crate::is_name_variant_match("김서연", "김서연 과장 님"));
        assert!(!crate::is_name_variant_match("Google", "Google대표님"));

        // Untyped default `find_matching_entity` / `NameMatcher::new` must fail
        // closed across Tiers 5-8 on polite-suffixed names (FirstWord,
        // TokenSubset, Prefix, Fuzzy, and reverse bare->polite).
        let alice_smith = [candidate(Some("alice_smith"), "Alice Smith", &[], &[])];
        let sato_k = [candidate(Some("sato_k"), "佐藤健太郎", &[], &[])];
        let sato_k_sama = [candidate(Some("sato_k_sama"), "佐藤健太郎様", &[], &[])];
        assert_eq!(find_matching_entity("네이버 씨", &naver, 90.0), None);
        assert_eq!(find_matching_entity("네이버 님", &naver, 90.0), None);
        assert_eq!(find_matching_entity("Alice 님", &alice, 90.0), None);
        assert_eq!(
            find_matching_entity("Alice Smith 님", &alice_smith, 90.0),
            None
        );
        assert_eq!(
            find_matching_entity("Alice Smith님", &alice_smith, 90.0),
            None
        );
        assert_eq!(
            find_matching_entity("Alice Smithさん", &alice_smith, 90.0),
            None
        );
        assert_eq!(find_matching_entity("佐藤健太郎様", &sato_k, 90.0), None);
        assert_eq!(find_matching_entity("佐藤健太郎", &sato_k_sama, 90.0), None);
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The keys a detected name is matched on to tell whether an entity covers it.

use std::collections::HashSet;

use crate::kind::{NameOf, entity_type_is_person, entity_type_is_place, id_name_slug};
use crate::matcher::EntityNameCandidate;
use crate::normalize::{normalize_resolution_query, polite_base_normalized};
use crate::slug::entity_slug;

/// The high-confidence keys of a set of entities (the matcher's tiers 1-4:
/// exact, case-insensitive, email and slug), indexed once so that many
/// detected names can be checked against them cheaply.
///
/// A detected name is covered when it equals a name, alias or id exactly,
/// equals one after normalization or Layer A polite-honorific stripping, is an
/// email address equal to one of the entities' emails after normalization, or
/// has the slug of an entity's id (or of its name when it has no id). The
/// heuristic tiers (first word, token subset, prefix, fuzzy) never cover a
/// detected name: they are a guess, and a guess must not take a name out of
/// the owner's sight.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExclusionKeys {
    exact: HashSet<String>,
    normalized: HashSet<String>,
    polite: HashSet<String>,
    email: HashSet<String>,
    slug: HashSet<String>,
}

/// One detected name's keys, computed once and checked against many sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameProbe<'a> {
    name: &'a str,
    normalized: String,
    polite_base: String,
    slug: String,
}

impl<'a> NameProbe<'a> {
    pub fn new(name: &'a str) -> Self {
        let normalized = normalize_resolution_query(name);
        let polite_base = polite_base_normalized(&normalized).to_owned();
        Self {
            name,
            normalized,
            polite_base,
            slug: entity_slug(name),
        }
    }

    /// The name as given.
    pub fn name(&self) -> &str {
        self.name
    }

    /// The name's `normalize_resolution_query` key.
    pub fn normalized(&self) -> &str {
        &self.normalized
    }

    /// The name's Layer A polite-stripped base key.
    pub fn polite_base(&self) -> &str {
        &self.polite_base
    }
}

impl ExclusionKeys {
    /// The keys of every candidate. A candidate with an empty name adds none.
    pub fn from_candidates(candidates: &[EntityNameCandidate]) -> Self {
        let mut keys = Self::default();
        for candidate in candidates {
            keys.add_candidate(candidate);
        }
        keys
    }

    /// Add a single pre-normalized Layer A polite base key.
    pub fn add_polite_base(&mut self, base: &str) {
        if !base.is_empty() {
            self.polite.insert(base.to_owned());
        }
    }

    /// Add one candidate's keys. A candidate with an empty name adds none.
    pub fn add_candidate(&mut self, candidate: &EntityNameCandidate) {
        self.add_candidate_inner(candidate, Some(None));
    }

    /// Add one candidate's keys without Layer A polite-honorific expansion
    /// (used for non-Person entities or fully unguarded fallback).
    pub fn add_candidate_without_polite(&mut self, candidate: &EntityNameCandidate) {
        self.add_candidate_inner(candidate, None);
    }

    /// Add one candidate's keys, applying Layer A polite-honorific expansion
    /// per form only when that form's polite base is absent from `blocked_bases`.
    /// Matches `JournalOwner::actor`'s per-base colliding-colleague guard.
    pub fn add_candidate_with_polite_guard(
        &mut self,
        candidate: &EntityNameCandidate,
        blocked_bases: &HashSet<String>,
    ) {
        self.add_candidate_with_polite_filter(candidate, |base| !blocked_bases.contains(base));
    }

    /// Add one candidate's keys, applying Layer A polite-honorific expansion
    /// per form only when `allow_base(base)` returns `true` (used to combine
    /// colliding-colleague and conflicting-title guards).
    pub fn add_candidate_with_polite_filter(
        &mut self,
        candidate: &EntityNameCandidate,
        allow_base: impl Fn(&str) -> bool,
    ) {
        if candidate.name.is_empty() {
            return;
        }
        self.add_exact_filtered(&candidate.name, Some(&allow_base));
        for alias in &candidate.aka {
            if !alias.is_empty() {
                self.add_exact_filtered(alias, Some(&allow_base));
            }
        }
        match candidate.id.as_deref().filter(|id| !id.is_empty()) {
            Some(id) => {
                self.add_exact_filtered(id, None);
                self.slug.insert(id_name_slug(id).to_owned());
            }
            None => {
                let slug = entity_slug(&candidate.name);
                if !slug.is_empty() {
                    self.slug.insert(slug);
                }
            }
        }
        for email in &candidate.emails {
            if !email.is_empty() {
                self.email.insert(normalize_resolution_query(email));
            }
        }
    }

    fn add_candidate_inner(
        &mut self,
        candidate: &EntityNameCandidate,
        polite_guard: Option<Option<&HashSet<String>>>,
    ) {
        match polite_guard {
            None => self.add_candidate_with_polite_filter(candidate, |_| false),
            Some(None) => self.add_candidate_with_polite_filter(candidate, |_| true),
            Some(Some(blocked)) => {
                self.add_candidate_with_polite_filter(candidate, |base| !blocked.contains(base))
            }
        }
    }

    fn add_exact_filtered(&mut self, value: &str, allow_base: Option<&dyn Fn(&str) -> bool>) {
        self.exact.insert(value.to_owned());
        let normalized = normalize_resolution_query(value);
        if let Some(allow) = allow_base {
            let base = polite_base_normalized(&normalized);
            if !base.is_empty() && allow(base) {
                self.polite.insert(base.to_owned());
            }
        }
        self.normalized.insert(normalized);
    }

    /// Add every key of `other`, so that one check stands for a check of each.
    pub fn add_keys(&mut self, other: &Self) {
        self.exact.extend(other.exact.iter().cloned());
        self.normalized.extend(other.normalized.iter().cloned());
        self.polite.extend(other.polite.iter().cloned());
        self.email.extend(other.email.iter().cloned());
        self.slug.extend(other.slug.iter().cloned());
    }

    /// Add a `normalize_resolution_query` key on its own: it covers the names
    /// that normalize to it and nothing else.
    pub fn add_normalized_key(&mut self, key: &str) {
        self.normalized.insert(key.to_owned());
    }

    /// Whether every key of `other` is here too, so that these keys cover
    /// every name `other` covers.
    pub fn holds_every_key_of(&self, other: &Self) -> bool {
        other.exact.is_subset(&self.exact)
            && other.normalized.is_subset(&self.normalized)
            && other.polite.is_subset(&self.polite)
            && other.email.is_subset(&self.email)
            && other.slug.is_subset(&self.slug)
    }

    /// Whether no candidate added a key.
    pub fn is_empty(&self) -> bool {
        self.exact.is_empty()
            && self.normalized.is_empty()
            && self.polite.is_empty()
            && self.slug.is_empty()
            && self.email.is_empty()
    }

    /// Whether these keys cover the detected `name`.
    pub fn contains(&self, name: &str) -> bool {
        if self.exact.contains(name) {
            return true;
        }
        self.contains_probe(&NameProbe::new(name))
    }

    /// Whether these keys cover the detected `name` without Layer A
    /// polite-honorific matching (for non-Person probes).
    pub fn contains_without_polite(&self, name: &str) -> bool {
        if self.exact.contains(name) {
            return true;
        }
        self.contains_probe_without_polite(&NameProbe::new(name))
    }

    /// Whether these keys cover the probed name.
    pub fn contains_probe(&self, probe: &NameProbe<'_>) -> bool {
        self.contains_probe_without_polite(probe)
            || (!probe.polite_base.is_empty() && self.polite.contains(&probe.polite_base))
    }

    /// Whether these keys cover the probed name without Layer A
    /// polite-honorific matching (for non-Person probes).
    pub fn contains_probe_without_polite(&self, probe: &NameProbe<'_>) -> bool {
        self.exact.contains(probe.name)
            || self.normalized.contains(&probe.normalized)
            || (probe.name.contains('@') && self.email.contains(&probe.normalized))
            || self.slug.contains(&probe.slug)
    }
}

/// Exclusion keys by the kind of entity each comes from, so that the city of
/// Austin never covers a friend called Austin, nor the friend the city.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KindKeys {
    people: ExclusionKeys,
    places: ExclusionKeys,
    others: ExclusionKeys,
}

impl KindKeys {
    /// The keys that come from entities of `entity_type`.
    pub fn of(&mut self, entity_type: Option<&str>) -> &mut ExclusionKeys {
        if entity_type_is_person(entity_type) {
            &mut self.people
        } else if entity_type_is_place(entity_type) {
            &mut self.places
        } else {
            &mut self.others
        }
    }

    /// The keys that cover a name whatever it was said of.
    pub fn of_any(&mut self) -> &mut ExclusionKeys {
        &mut self.others
    }

    /// Whether these keys cover the detected `name`. Polite forms count when
    /// `asked` allows them.
    pub fn cover(&self, name: &str, asked: NameOf) -> bool {
        self.cover_probe(&NameProbe::new(name), asked)
    }

    /// Whether these keys cover the probed name.
    pub fn cover_probe(&self, probe: &NameProbe<'_>, asked: NameOf) -> bool {
        let covers = |keys: &ExclusionKeys| {
            if asked.allows_polite() {
                keys.contains_probe(probe)
            } else {
                keys.contains_probe_without_polite(probe)
            }
        };
        covers(&self.others)
            || (!asked.leaves_out_people() && covers(&self.people))
            || (!asked.leaves_out_places() && covers(&self.places))
    }

    /// Whether every key of `other` is here too, from the same kind of entity.
    pub fn holds_every_key_of(&self, other: &Self) -> bool {
        self.people.holds_every_key_of(&other.people)
            && self.places.holds_every_key_of(&other.places)
            && self.others.holds_every_key_of(&other.others)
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
            id: id.map(str::to_owned),
            name: name.to_owned(),
            aka: aka.iter().map(|value| (*value).to_owned()).collect(),
            emails: emails.iter().map(|value| (*value).to_owned()).collect(),
        }
    }

    #[test]
    fn each_high_confidence_key_covers_a_name_and_a_guess_does_not() {
        let keys = ExclusionKeys::from_candidates(&[candidate(
            Some("robert_smith"),
            "Robert Smith",
            &["Bobby"],
            &["Bob@Example.com"],
        )]);
        assert!(keys.contains("Robert Smith"));
        assert!(keys.contains("robert  SMITH"));
        assert!(keys.contains("bobby"));
        assert!(keys.contains("bob@example.com"));
        assert!(keys.contains("robert_smith"));
        assert!(keys.contains("Robert-Smith"));
        assert!(!keys.contains("Robert"));
        assert!(!keys.contains("Rob Smith"));
        assert!(!keys.contains("bob@example.org"));
    }

    #[test]
    fn an_email_key_only_covers_an_email_shaped_name() {
        let keys = ExclusionKeys::from_candidates(&[candidate(None, "Ada", &[], &["ada at work"])]);
        assert!(!keys.contains("ADA AT WORK"));
    }

    #[test]
    fn one_set_of_every_key_covers_what_each_set_covers() {
        let one = candidate(Some("robert_smith"), "Robert Smith", &["Bobby"], &[]);
        let two = candidate(None, "Ada", &[], &["ada@example.com"]);
        let parts = [
            ExclusionKeys::from_candidates(std::slice::from_ref(&one)),
            ExclusionKeys::from_candidates(std::slice::from_ref(&two)),
        ];
        let mut all = ExclusionKeys::default();
        assert!(all.is_empty());
        all.add_normalized_key("grace hopper");
        for part in &parts {
            assert!(!all.holds_every_key_of(part));
            all.add_keys(part);
            assert!(all.holds_every_key_of(part));
        }
        for name in [
            "bobby",
            "Robert-Smith",
            "ADA",
            "ada@example.com",
            "Bob",
            "Grace",
        ] {
            let each = parts.iter().any(|part| part.contains(name));
            assert_eq!(all.contains(name), each, "{name}");
        }
        assert!(all.contains("Grace  Hopper"));
        assert!(!parts[0].holds_every_key_of(&all));
    }

    #[test]
    fn a_nameless_candidate_adds_no_key() {
        let keys = ExclusionKeys::from_candidates(&[candidate(Some("ghost"), "", &[], &[])]);
        assert!(keys.is_empty());
        assert!(!keys.contains("ghost"));
    }

    #[test]
    fn a_candidate_without_an_id_is_covered_by_its_name_slug() {
        let keys = ExclusionKeys::from_candidates(&[candidate(None, "Grace Hopper", &[], &[])]);
        assert!(keys.contains("grace_hopper"));
        let probe = NameProbe::new("Grace  Hopper");
        assert!(keys.contains_probe(&probe));
        assert_eq!(probe.normalized(), "grace hopper");
    }

    #[test]
    fn polite_keys_cover_polite_variants_but_never_role_titles_or_romanization_collisions() {
        let ja = ExclusionKeys::from_candidates(&[candidate(Some("tian_zhong"), "田中", &[], &[])]);
        let ko =
            ExclusionKeys::from_candidates(&[candidate(Some("gim_seo_yeon"), "김서연", &[], &[])]);
        let mut combined = ExclusionKeys::default();
        combined.add_keys(&ja);
        combined.add_keys(&ko);
        assert!(combined.holds_every_key_of(&ja));
        assert!(combined.holds_every_key_of(&ko));
        assert!(!ja.holds_every_key_of(&combined));

        assert!(combined.contains("田中さん"));
        assert!(combined.contains("田中様"));
        assert!(combined.contains("김서연님"));
        assert!(combined.contains("김서연 씨"));

        // Role titles and bare Korean titles never match ExclusionKeys.
        assert!(!combined.contains("田中部長"));
        assert!(!combined.contains("김서연 과장님"));

        let company = ExclusionKeys::from_candidates(&[
            candidate(Some("toyota"), "トヨタ", &[], &[]),
            candidate(Some("naver"), "네이버", &[], &[]),
            candidate(Some("macbook"), "맥북", &[], &[]),
            candidate(Some("claude"), "클로드", &[], &[]),
        ]);
        assert!(!company.contains("トヨタ社長"));
        assert!(!company.contains("네이버 대표님"));
        assert!(!company.contains("맥북 프로"));
        assert!(!company.contains("클로드 프로"));

        // Post-merge { name: "田中", aka: ["田中部長"] } does not cover "田中課長".
        let merged = ExclusionKeys::from_candidates(&[candidate(
            Some("tian_zhong"),
            "田中",
            &["田中部長"],
            &[],
        )]);
        assert!(merged.contains("田中さん"));
        assert!(!merged.contains("田中課長"));

        // Pinyin/romanization collisions never match.
        let sugimoto = ExclusionKeys::from_candidates(&[candidate(None, "杉本", &[], &[])]);
        assert!(sugimoto.contains("杉本さん"));
        let yamamoto = ExclusionKeys::from_candidates(&[candidate(None, "山本", &[], &[])]);
        assert!(!yamamoto.contains("杉本さん"));
        let yoona = ExclusionKeys::from_candidates(&[candidate(None, "김윤아", &[], &[])]);
        assert!(!yoona.contains("김유나님"));

        // add_candidate_without_polite excludes exact/slug without covering polite forms.
        let mut exact_only = ExclusionKeys::default();
        exact_only.add_candidate_without_polite(&candidate(Some("gim_min_su"), "김민수", &[], &[]));
        assert!(exact_only.contains("김민수"));
        assert!(!exact_only.contains("김민수님"));

        // contains_without_polite / contains_probe_without_polite never match polite keys.
        let polite_person =
            ExclusionKeys::from_candidates(&[candidate(Some("ling_mu_san"), "鈴木さん", &[], &[])]);
        assert!(polite_person.contains("鈴木"));
        assert!(!polite_person.contains_without_polite("鈴木"));
        assert!(!polite_person.contains_probe_without_polite(&NameProbe::new("鈴木")));
        assert!(polite_person.contains_without_polite("鈴木さん"));
        // add_candidate_with_polite_guard disables polite expansion per colliding form only.
        let mut per_form = ExclusionKeys::default();
        let blocked = HashSet::from(["서연".to_owned()]);
        per_form.add_candidate_with_polite_guard(
            &candidate(Some("gim_seo_yeon"), "김서연", &["서연"], &[]),
            &blocked,
        );
        assert!(per_form.contains("김서연님"));
        assert!(per_form.contains("서연"));
        assert!(!per_form.contains("서연님"));
    }
}

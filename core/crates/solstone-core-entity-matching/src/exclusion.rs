// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The keys a detected name is matched on to tell whether an entity covers it.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::kind::{NameOf, entity_type_is_person, entity_type_is_place, id_name_slug};
use crate::matcher::{EntityNameCandidate, PoliteGuards};
use crate::normalize::{normalize_resolution_query, polite_base_normalized};
use crate::slug::entity_slug;
use crate::spelling::{clearly_another, is_plain_form_of};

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
///
/// A person's id is only how one of their names reads, and other people's names
/// read the same. So [`KindKeys`] leaves out, of the names that only an id of a
/// person covers, each that is clearly another's or that someone else goes by.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExclusionKeys {
    exact: HashSet<String>,
    normalized: HashSet<String>,
    polite: HashSet<String>,
    email: HashSet<String>,
    slug: Readings,
    /// Ids as written, normalized.
    id: Readings,
    /// Names, normalized, that someone else goes by.
    elsewhere: BTreeSet<String>,
}

/// An id's keys, each with the names of its entity that the id was read from,
/// or an empty one where none of them reads so. A plain form of another of those
/// names is left out: Hung beside Hùng doesn't make Hưng theirs.
type Readings = BTreeMap<String, BTreeSet<String>>;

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
        self.add_exact_filtered(&candidate.name, &allow_base);
        for alias in &candidate.aka {
            if !alias.is_empty() {
                self.add_exact_filtered(alias, &allow_base);
            }
        }
        let id = candidate.id.as_deref().filter(|id| !id.is_empty());
        let slug = id.map_or_else(
            || entity_slug(&candidate.name),
            |id| id_name_slug(id).to_owned(),
        );
        let names = std::iter::once(&candidate.name).chain(&candidate.aka);
        let alike: Vec<_> = names.filter(|name| entity_slug(name) == slug).collect();
        let is_plain_form = |name| alike.iter().any(|other| is_plain_form_of(name, other));
        let mut read_from: BTreeSet<_> = (alike.iter().copied())
            .filter(|name| alike.len() == 1 || !is_plain_form(name))
            .cloned()
            .collect();
        if read_from.is_empty() {
            read_from.insert(String::new());
        }
        if let Some(id) = id {
            let id = normalize_resolution_query(id);
            self.id.entry(id).or_default().extend(read_from.clone());
        }
        if !slug.is_empty() {
            self.slug.entry(slug).or_default().extend(read_from);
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

    fn add_exact_filtered(&mut self, value: &str, allow_base: &dyn Fn(&str) -> bool) {
        self.exact.insert(value.to_owned());
        let normalized = normalize_resolution_query(value);
        let base = polite_base_normalized(&normalized);
        if !base.is_empty() && allow_base(base) {
            self.polite.insert(base.to_owned());
        }
        self.normalized.insert(normalized);
    }

    /// Add every key of `other`, so that one check stands for a check of each.
    pub fn add_keys(&mut self, other: &Self) {
        self.exact.extend(other.exact.iter().cloned());
        self.normalized.extend(other.normalized.iter().cloned());
        self.polite.extend(other.polite.iter().cloned());
        self.email.extend(other.email.iter().cloned());
        for (mine, theirs) in [(&mut self.slug, &other.slug), (&mut self.id, &other.id)] {
            for (reading, names) in theirs {
                let read_from = mine.entry(reading.clone()).or_default();
                read_from.extend(names.iter().cloned());
            }
        }
        self.elsewhere.extend(other.elsewhere.iter().cloned());
    }

    /// Of people's keys, leave each name that only an id covers to a saved
    /// person who goes by it.
    pub fn leave_to_others(&mut self, guards: &PoliteGuards) {
        let readings = self.slug.keys().chain(self.id.keys());
        let theirs: Vec<_> = readings
            .filter_map(|reading| guards.spellings_like(reading))
            .flatten()
            .filter(|name| {
                let probe = NameProbe::new(name);
                !self.covers_name(&probe) && self.may_read_as(&probe)
            })
            .cloned()
            .collect();
        self.elsewhere.extend(theirs);
    }

    /// The names these people's keys leave to others, normalized.
    pub fn left_to_others(&self) -> &BTreeSet<String> {
        &self.elsewhere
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
            && (other.slug.keys()).all(|slug| self.slug.contains_key(slug))
            && (other.id.keys()).all(|id| self.id.contains_key(id))
    }

    /// Of people's keys, whether each name these leave to others is one that
    /// `other` does too.
    fn leaves_no_more_than(&self, other: &Self) -> bool {
        [(&self.slug, &other.slug), (&self.id, &other.id)]
            .into_iter()
            .all(|(mine, theirs)| {
                (theirs.iter()).all(|(reading, names)| {
                    mine.get(reading).is_some_and(|own| names.is_subset(own))
                })
            })
            && (self.elsewhere.iter()).all(|name| !other.cover_person(&NameProbe::new(name), false))
    }

    /// Whether no candidate added a key.
    pub fn is_empty(&self) -> bool {
        self.exact.is_empty()
            && self.normalized.is_empty()
            && self.polite.is_empty()
            && self.slug.is_empty()
            && self.id.is_empty()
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
        self.covers_name(probe)
            || self.slug.contains_key(&probe.slug)
            || self.id.contains_key(&probe.normalized)
    }

    /// Whether a name, alias or email covers the probed name, and not only an
    /// id.
    pub fn covers_name(&self, probe: &NameProbe<'_>) -> bool {
        self.exact.contains(probe.name)
            || self.normalized.contains(&probe.normalized)
            || (probe.name.contains('@') && self.email.contains(&probe.normalized))
    }

    /// Whether the probed name may be one a person's id was read from.
    pub fn may_read_as(&self, probe: &NameProbe<'_>) -> bool {
        [self.slug.get(&probe.slug), self.id.get(&probe.normalized)]
            .into_iter()
            .flatten()
            .flatten()
            .any(|name| !clearly_another(name, probe.name))
    }

    fn cover_person(&self, probe: &NameProbe<'_>, polite: bool) -> bool {
        self.covers_name(probe)
            || (polite && !probe.polite_base.is_empty() && self.polite.contains(&probe.polite_base))
            || (self.may_read_as(probe) && !self.elsewhere.contains(&probe.normalized))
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
            || (!asked.leaves_out_people()
                && self.people.cover_person(probe, asked.allows_polite()))
            || (!asked.leaves_out_places() && covers(&self.places))
    }

    /// Whether these keys cover the detected `name`, or an id here only reads
    /// like it, whoever else's it may be.
    pub fn read_like(&self, name: &str, asked: NameOf) -> bool {
        let probe = NameProbe::new(name);
        self.cover_probe(&probe, asked)
            || (!asked.leaves_out_people() && self.people.contains_probe_without_polite(&probe))
    }

    /// Whether these keys cover every name `other` covers.
    pub fn cover_all_of(&self, other: &Self) -> bool {
        self.holds_every_key_of(other) && self.people.leaves_no_more_than(&other.people)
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

    /// The keys of one person or thing for each of `held`, as every caller
    /// gathers them.
    fn keys_of(kind: &str, held: &[(&str, &[&str])]) -> KindKeys {
        let mut keys = KindKeys::default();
        for (id, names) in held {
            keys.of(Some(kind))
                .add_candidate(&candidate(Some(*id), names[0], &names[1..], &[]));
        }
        keys
    }

    /// Whether `keys` cover a detected person. Naming no type changes nothing.
    fn cover_person(keys: &KindKeys, name: &str) -> bool {
        let covered = keys.cover(name, NameOf::PERSON);
        assert_eq!(keys.cover(name, NameOf::UNKNOWN), covered, "{name}");
        covered
    }

    /// Two people's names that read as one id.
    const TWO_PEOPLE: [(&str, &str); 10] = [
        ("Hùng", "Hưng"),
        ("Dũng", "Dụng"),
        ("Phương", "Phượng"),
        ("Tuấn", "Tuân"),
        ("山本", "杉本"),
        ("王伟", "王薇"),
        ("王伟", "汪伟"),
        ("王薇", "汪伟"),
        ("张三", "章三"),
        ("김유나", "김윤아"),
    ];

    /// One name written two ways that read as one id.
    const ONE_NAME: [(&str, &str); 50] = [
        ("Нұрлан", "Нурлан"),
        ("Қанат", "Канат"),
        ("Өмір", "Омир"),
        ("Юлія", "Юлия"),
        ("Эмма", "Емма"),
        ("عبداللہ", "عبدالله"),
        ("ہما", "هما"),
        ("ภัทร", "พัทร"),
        ("ธนพร", "ทนพร"),
        ("ณัฐ", "นัฐ"),
        ("Κώστας", "Κόστας"),
        ("Արմէն", "Արմեն"),
        ("しょうた", "しようた"),
        ("三ヶ島", "三ケ島"),
        ("फ़ातिमा", "फातिमा"),
        ("ज़ोया", "जोया"),
        ("इक़बाल", "इक्बाल"),
        ("रिज़वान", "रिज्वान"),
        ("นิ่ม", "นิม"),
        ("စန်း", "စန်"),
        ("Ζαΐμης", "ΖΑΪΜΗΣ"),
        ("Adébáyọ̀", "Adébáyọ"),
        ("高橋", "髙橋"),
        ("渡辺", "渡邊"),
        ("渡辺", "渡邉"),
        ("渡邊", "渡邉"),
        ("斎藤", "齋藤"),
        ("沢田", "澤田"),
        ("斉藤", "齊藤"),
        ("桜井", "櫻井"),
        ("広田", "廣田"),
        ("島田", "嶋田"),
        ("真田", "眞田"),
        ("関口", "關口"),
        ("富田", "冨田"),
        ("Ștefan", "Ştefan"),
        ("علی", "علي"),
        ("चाँदनी", "चांदनी"),
        ("احمد", "أحمد"),
        ("إيمان", "أيمان"),
        ("آية", "أية"),
        ("Федор", "Фёдор"),
        ("ゆき", "ユキ"),
        ("José", "Jose"),
        ("Erdoğan", "Erdoǧan"),
        ("Băsescu", "Bǎsescu"),
        ("Ayşe Işık", "AYŞE IŞIK"),
        ("Yıldız", "Yildiz"),
        ("Søren Kjær", "Søren Kjaer"),
        ("Guðrún", "Gudrun"),
    ];

    #[test]
    fn a_person_never_covers_another_whose_name_only_reads_like_theirs() {
        for (one, two) in TWO_PEOPLE {
            for (held, other) in [(one, two), (two, one)] {
                let plain = entity_slug(held);
                let keys = keys_of("Person", &[(&plain, &[held])]);
                assert!(cover_person(&keys, held), "{held}");
                assert!(!cover_person(&keys, other), "{other} with {held}");
                // Any of their names may be the one it is near.
                let keys = keys_of("Person", &[(&plain, &[held, other])]);
                assert!(cover_person(&keys, other), "{other} is {held}'s too");
                // Both are held: neither lets the other go.
                let numbered = format!("{plain}_2");
                let keys = keys_of("Person", &[(&plain, &[held]), (&numbered, &[other])]);
                assert!(cover_person(&keys, held) && cover_person(&keys, other));
                // A numbered id is no one's reading.
                let keys = keys_of("Person", &[(&numbered, &[held])]);
                assert!(cover_person(&keys, held) && cover_person(&keys, &numbered));
                assert!(!cover_person(&keys, other) && !cover_person(&keys, &plain));
                // Someone renamed since: which name the id came from is lost.
                let keys = keys_of("Person", &[(&plain, &[held]), (&plain, &["Grace"])]);
                assert!(cover_person(&keys, other), "{other} with {plain}");
                // A company keeps every name that reads like its id.
                let keys = keys_of("Company", &[(&plain, &[held])]);
                assert!(keys.cover(other, NameOf::typed(Some("Company"))));
            }
        }
    }

    #[test]
    fn a_person_covers_each_way_their_own_name_is_written() {
        for (one, two) in ONE_NAME {
            for (held, other) in [(one, two), (two, one)] {
                let plain = entity_slug(held);
                let keys = keys_of("Person", &[(&plain, &[held])]);
                assert!(cover_person(&keys, other), "{other} with {held}");
                assert!(cover_person(&keys, &plain), "{plain} with {held}");
            }
        }
        for (names, written) in [
            (&["山本"][..], "Shan Ben"),
            (&["高橋"], "Gao Qiao"),
            (&["ゆき"], "Yuki"),
            (&["José Muñoz"], "jose-munoz"),
            (&["Dvořák"], "Dvorák"),
            (&["Nguyễn Phượng"], "Nguyễn Phuong"),
            // Its words don't line up.
            (&["山本健太"], "杉本 健太"),
            // Hưng with a letter that only changes how it is drawn.
            (&["Hùng", "Hưng"], "Hư\u{200d}ng"),
        ] {
            let plain = entity_slug(names[0]);
            let keys = keys_of("Person", &[(&plain, names)]);
            assert!(cover_person(&keys, written), "{written} with {names:?}");
        }
    }

    #[test]
    fn a_persons_plain_spelling_covers_no_more_than_the_name_it_is_of() {
        for (names, covered, freed) in [
            (&["Hùng", "Hung"][..], &["Hùng", "Hung"][..], &["Hưng"][..]),
            (&["Hung", "Hùng"], &["Hùng", "Hung"], &["Hưng"]),
            (
                &["Nguyễn Hùng", "Nguyễn Hung"],
                &["Nguyễn Hung", "Nguyen Hùng", "Nguyen Hung"],
                &["Nguyễn Hưng", "Nguyen Hưng"],
            ),
            (&["山本", "Shan Ben"], &["山本", "Shan-Ben"], &["杉本"]),
            // A letter joined to the next is no other letter.
            (&["इकबाल", "इक़बाल"], &["इकबाल", "इक़बाल", "इक्बाल"], &[]),
            // No other name of theirs reads like the id.
            (&["Hung"], &["Hung", "Hùng", "Hưng"], &[]),
            (&["Trần Văn Minh", "Hung"], &["Hung", "Hùng", "Hưng"], &[]),
            // Phương isn't Phượng with a mark left off, nor is นิม นิ่ม.
            (&["Phượng", "Phương"], &["Phư\u{200d}ơng"], &[]),
            (&["นิ่ม", "นิม"], &["นิ้ม"], &[]),
        ] {
            let id = entity_slug(names[names.len() - 1]);
            let keys = keys_of("Person", &[(&id, names)]);
            for name in covered {
                assert!(cover_person(&keys, name), "{name} with {names:?}");
            }
            for name in freed {
                assert!(!cover_person(&keys, name), "{name} with {names:?}");
            }
        }
    }

    #[test]
    fn a_persons_keys_only_free_the_names_of_other_people() {
        let names = || {
            let pairs = TWO_PEOPLE.into_iter().chain(ONE_NAME);
            pairs.flat_map(|(one, two)| [one, two])
        };
        for with_plain in [false, true] {
            let mut freed = BTreeSet::new();
            for held in names() {
                let id = entity_slug(held);
                let plain = id.replace('_', " ");
                let both = [held, plain.as_str()];
                let theirs = if with_plain { &both[..] } else { &both[..1] };
                // A thing's id covers every name that reads like it, as a
                // person's did.
                let before = [candidate(Some(&id), held, &theirs[1..], &[])];
                let before = ExclusionKeys::from_candidates(&before);
                let now = keys_of("Person", &[(&id, theirs)]);
                for name in names() {
                    match (before.contains(name), cover_person(&now, name)) {
                        (true, false) => {
                            freed.insert((held, name));
                        }
                        (was, is) => assert_eq!(was, is, "{name} with {theirs:?}"),
                    }
                }
            }
            let others = TWO_PEOPLE
                .into_iter()
                .flat_map(|(one, two)| [(one, two), (two, one)]);
            let others: BTreeSet<_> = others.collect();
            assert_eq!(freed, others, "with a plain alias: {with_plain}");
        }
    }
}

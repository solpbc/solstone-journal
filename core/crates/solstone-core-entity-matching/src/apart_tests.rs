// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A person and a place that share a name, in every matcher.

use crate::{
    ConfidentMatcher, EntityNameCandidate, EntityNameMatchOutcome, ExclusionKeys, KindKeys,
    MatchTier, NameMatcher, NameOf, PoliteCandidateMeta, entity_id_for,
};

struct Pool {
    candidates: Vec<EntityNameCandidate>,
    meta: Vec<PoliteCandidateMeta>,
}

impl Pool {
    /// Each `(name, type)`, saved under the id a new entity of it gets.
    fn new(entities: &[(&str, &str)]) -> Self {
        Self {
            candidates: entities
                .iter()
                .map(|(name, kind)| EntityNameCandidate {
                    id: Some(entity_id_for(name, Some(kind))),
                    name: (*name).to_owned(),
                    aka: Vec::new(),
                    emails: Vec::new(),
                })
                .collect(),
            meta: entities
                .iter()
                .map(|(_, kind)| PoliteCandidateMeta::typed(Some(kind), false))
                .collect(),
        }
    }

    fn outcome(&self, name: &str, asked: NameOf) -> EntityNameMatchOutcome {
        NameMatcher::with_polite_guards(&self.candidates, &self.meta)
            .find_detailed_for(name, 90.0, asked)
    }

    /// The id `name` finds, for one that isn't unclear.
    fn finds(&self, name: &str, asked: NameOf) -> Option<&str> {
        match self.outcome(name, asked) {
            EntityNameMatchOutcome::Matched {
                candidate_index, ..
            } => self.candidates[candidate_index].id.as_deref(),
            EntityNameMatchOutcome::NoMatch => None,
            unclear => panic!("{name}: {unclear:?}"),
        }
    }

    /// The ids `name` could be, for one that is unclear.
    fn unclear(&self, name: &str) -> Vec<&str> {
        match self.outcome(name, NameOf::UNKNOWN) {
            EntityNameMatchOutcome::Ambiguous {
                candidate_indices, ..
            } => candidate_indices
                .into_iter()
                .filter_map(|index| self.candidates[index].id.as_deref())
                .collect(),
            clear => panic!("{name}: {clear:?}"),
        }
    }
}

#[test]
fn marks_and_family_names_can_suggest_even_a_single_person_without_choosing_them() {
    for (saved, query) in [
        ("José Muñoz", "Jose Munoz"),
        ("Dũng", "Dung"),
        ("Dung", "Dũng"),
        ("Hùng", "Hưng"),
        ("かず", "かす"),
        ("عَلِيّ", "علي"),
        ("Nguyễn Minh", "Nguyễn"),
        ("Lê Hạnh", "Lê"),
    ] {
        let mut pool = Pool::new(&[(saved, "Person")]);
        let id = pool.candidates[0].id.clone().unwrap();
        assert_eq!(pool.unclear(query), [id.as_str()]);
        assert!(matches!(
            pool.outcome(query, NameOf::PERSON),
            EntityNameMatchOutcome::Ambiguous { .. }
        ));
        assert_eq!(pool.finds(saved, NameOf::PERSON), Some(id.as_str()));
        pool.candidates[0].aka.push(query.to_owned());
        assert_eq!(pool.finds(query, NameOf::PERSON), Some(id.as_str()));
    }
    let company = Pool::new(&[("José Muñoz", "Company")]);
    assert_eq!(
        company.finds("Jose Munoz", NameOf::THING),
        Some("jose_munoz")
    );
    let both = Pool::new(&[("Dũng", "Person"), ("Dung", "Person")]);
    assert!(matches!(
        both.outcome("Dung", NameOf::PERSON),
        EntityNameMatchOutcome::Matched {
            candidate_index: 1,
            ..
        }
    ));
    assert!(matches!(
        both.outcome("DU\u{303}NG", NameOf::PERSON),
        EntityNameMatchOutcome::Matched {
            candidate_index: 0,
            ..
        }
    ));
}

#[test]
fn a_person_and_a_place_are_never_candidates_for_each_others_names() {
    let pool = Pool::new(&[("Austin", "Place"), ("Austin Rivera", "Person")]);
    // The city would win at the first tier if it were left in, and then be
    // refused, which would lose Austin Rivera.
    assert_eq!(pool.finds("Austin", NameOf::PERSON), Some("austin_rivera"));
    assert_eq!(pool.finds("austin", NameOf::PERSON), Some("austin_rivera"));
    assert_eq!(pool.finds("Austin", NameOf::PLACE), Some("austin__place"));

    let only_rivera = Pool::new(&[("Austin Rivera", "Person")]);
    for name in ["Austin", "Austin Rivera", "austin_rivera", "Austin Riverra"] {
        assert_eq!(only_rivera.finds(name, NameOf::PLACE), None, "{name}");
    }
    let only_city = Pool::new(&[("Austin", "Place")]);
    for name in ["Austin", "austin", "Austin Rivera", "Austinn"] {
        assert_eq!(only_city.finds(name, NameOf::PERSON), None, "{name}");
    }
    // An entity saved with no type is a person.
    let untyped = Pool {
        meta: vec![PoliteCandidateMeta::typed(None, false)],
        ..Pool::new(&[("Austin", "Person")])
    };
    assert_eq!(untyped.finds("Austin", NameOf::PLACE), None);
}

#[test]
fn a_confident_match_leaves_out_the_same_ones() {
    let pool = Pool::new(&[("Austin", "Place"), ("Austin", "Person")]);
    let matcher = ConfidentMatcher::with_polite_guards(&pool.candidates, &pool.meta);
    assert_eq!(matcher.find_for("Austin", NameOf::PLACE), Some(0));
    assert_eq!(matcher.find_for("Austin", NameOf::PERSON), Some(1));
    assert_eq!(matcher.find_for("Austin", NameOf::UNKNOWN), None);
    assert_eq!(matcher.find("Austin"), None);
    // An id is one entity's, whoever shares the name.
    assert_eq!(matcher.find("austin__place"), Some(0));
}

#[test]
fn a_name_of_unknown_type_never_picks_between_a_person_and_a_place() {
    let looser = Pool::new(&[("Austin", "Place"), ("Austin Rivera", "Person")]);
    assert_eq!(looser.unclear("Austin"), ["austin__place", "austin_rivera"]);
    assert_eq!(
        looser.finds("Austin Rivera", NameOf::UNKNOWN),
        Some("austin_rivera")
    );
    assert_eq!(
        looser.finds("austin__place", NameOf::UNKNOWN),
        Some("austin__place")
    );
    let exact = Pool::new(&[("Austin", "Person"), ("Austin", "Place")]);
    assert_eq!(exact.unclear("Austin"), ["austin", "austin__place"]);
    // One that only the place answers to is the place's.
    let city = Pool::new(&[("Austin", "Place"), ("Priya", "Person")]);
    assert_eq!(city.finds("Austin", NameOf::UNKNOWN), Some("austin__place"));
}

#[test]
fn a_company_and_a_place_find_each_other() {
    let place = Pool::new(&[("Snooze", "Place")]);
    let company = Pool::new(&[("Snooze", "Company")]);
    assert_eq!(place.finds("Snooze", NameOf::THING), Some("snooze__place"));
    assert_eq!(company.finds("Snooze", NameOf::PLACE), Some("snooze"));
    // By the slug, which a place's own id no longer is.
    let cafe = Pool::new(&[("Café Luna", "Place")]);
    assert_eq!(
        cafe.finds("Cafe Luna", NameOf::PLACE),
        Some("cafe_luna__place")
    );
    let austin = Pool::new(&[("Austin", "Place")]);
    let confident = ConfidentMatcher::with_polite_guards(&austin.candidates, &austin.meta);
    assert_eq!(confident.find_for("Austin Place", NameOf::THING), None);
}

#[test]
fn a_place_leaves_a_persons_polite_name_alone() {
    let city = Pool::new(&[("千葉", "Place"), ("千葉", "Person")]);
    let id = city.candidates[1].id.clone();
    assert_eq!(city.finds("千葉さん", NameOf::PERSON), id.as_deref());
    let mut keys = KindKeys::default();
    keys.of(Some("Place"))
        .add_keys(&ExclusionKeys::from_candidates(&city.candidates[..1]));
    assert!(!keys.cover("千葉さん", NameOf::PERSON));
    assert!(!keys.cover("千葉", NameOf::PERSON));
    assert!(keys.cover("千葉", NameOf::PLACE));
    assert!(keys.cover("千葉", NameOf::THING));
}

#[test]
fn hidden_keys_cover_only_the_kind_they_came_from() {
    let keys_of = |kind: &str| {
        let mut keys = KindKeys::default();
        keys.of(Some(kind))
            .add_keys(&ExclusionKeys::from_candidates(
                &Pool::new(&[("Paris", kind)]).candidates,
            ));
        keys
    };
    let cover = |kind: &str| {
        let keys = keys_of(kind);
        [
            NameOf::PERSON,
            NameOf::PLACE,
            NameOf::THING,
            NameOf::UNKNOWN,
        ]
        .map(|asked| keys.cover("Paris", asked))
    };
    assert_eq!(cover("Person"), [true, false, true, true]);
    assert_eq!(cover("Place"), [false, true, true, true]);
    assert_eq!(cover("Company"), [true; 4]);
    let mut by_name = KindKeys::default();
    by_name.of_any().add_normalized_key("paris");
    assert!(by_name.cover("Paris", NameOf::PERSON) && by_name.cover("Paris", NameOf::PLACE));
}

#[test]
fn an_unclear_name_reports_the_tier_it_was_found_at() {
    let pool = Pool::new(&[("Austin", "Place"), ("Austin Rivera", "Person")]);
    let EntityNameMatchOutcome::Ambiguous { tier, .. } = pool.outcome("Austin", NameOf::UNKNOWN)
    else {
        panic!("unclear");
    };
    assert_eq!(tier, MatchTier::Exact);
}

/// With no place in the pool, a name of any other kind finds what it found
/// before there were places. The expected answers were read from the matcher as
/// it was then, for a name that may match a polite form and for one matched
/// only as it's written.
#[test]
fn with_no_place_every_kind_of_match_is_as_it_was() {
    use MatchTier::*;

    type Found = Option<(MatchTier, &'static [usize])>;
    let pool = [
        (
            "priya_raman",
            "Priya Raman",
            "Person",
            None,
            Some("priya@example.com"),
        ),
        ("priya_shah", "Priya Shah", "Person", None, None),
        ("acme", "Acme", "Company", Some("Acme Inc"), None),
        ("acme_cloud", "Acme Cloud", "Project", None, None),
        ("tanaka", "田中", "Person", None, None),
        ("jordan_lee", "Jordan Lee", "Person", None, None),
        ("jordan", "Jordan", "Company", None, None),
        ("atlas", "Atlas", "Tool", None, None),
        ("jose_munoz", "José Muñoz", "Person", None, None),
        ("omar_haddad", "Omar Haddad", "Person", None, None),
        ("sam_ito", "Sam Ito", "Person", None, None),
        ("sam_ito_2", "Sam Ito", "Company", None, None),
    ];
    let expected: &[(&str, Found, Found)] = &[
        ("Priya Raman", Some((Exact, &[0])), Some((Exact, &[0]))),
        (
            "PRIYA RAMAN",
            Some((CaseInsensitive, &[0])),
            Some((CaseInsensitive, &[0])),
        ),
        (
            "priya@example.com",
            Some((Email, &[0])),
            Some((Email, &[0])),
        ),
        ("priya_raman", Some((Exact, &[0])), Some((Exact, &[0]))),
        ("jose-munoz", Some((Slug, &[8])), Some((Slug, &[8]))),
        ("Priya", None, None),
        (
            "Raman Priya",
            Some((TokenSubset, &[0])),
            Some((TokenSubset, &[0])),
        ),
        (
            "Shah Priya",
            Some((TokenSubset, &[1])),
            Some((TokenSubset, &[1])),
        ),
        ("Acme", Some((Exact, &[2])), Some((Exact, &[2]))),
        (
            "acme inc",
            Some((CaseInsensitive, &[2])),
            Some((CaseInsensitive, &[2])),
        ),
        ("Acme Cl", None, None),
        ("Acme Clouds", Some((Prefix, &[3])), Some((Prefix, &[3]))),
        ("田中さん", Some((CaseInsensitive, &[4])), None),
        ("Jordan", Some((Exact, &[6])), Some((Exact, &[6]))),
        ("Jordan L", None, None),
        ("Atlass", Some((Prefix, &[7])), Some((Prefix, &[7]))),
        ("Priya Ramann", Some((Prefix, &[0])), Some((Prefix, &[0]))),
        ("Omar", Some((FirstWord, &[9])), Some((FirstWord, &[9]))),
        ("Umar Haddad", Some((Fuzzy, &[9])), Some((Fuzzy, &[9]))),
        ("Hadad Omar", Some((Fuzzy, &[9])), Some((Fuzzy, &[9]))),
        (
            "Sam Ito",
            Some((Exact, &[10, 11])),
            Some((Exact, &[10, 11])),
        ),
        (
            "sam ito",
            Some((CaseInsensitive, &[10, 11])),
            Some((CaseInsensitive, &[10, 11])),
        ),
        ("Sam", None, None),
        ("Nobody", None, None),
        ("", None, None),
    ];
    let candidates: Vec<_> = pool
        .iter()
        .map(|(id, name, _, aka, email)| EntityNameCandidate {
            id: Some((*id).to_owned()),
            name: (*name).to_owned(),
            aka: aka.iter().map(ToString::to_string).collect(),
            emails: email.iter().map(ToString::to_string).collect(),
        })
        .collect();
    let meta: Vec<_> = pool
        .iter()
        .map(|(_, _, kind, _, _)| PoliteCandidateMeta::typed(Some(kind), false))
        .collect();
    let matcher = NameMatcher::with_polite_guards(&candidates, &meta);
    let confident = ConfidentMatcher::with_polite_guards(&candidates, &meta);
    let read = |outcome| match outcome {
        EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        } => Some((tier, vec![candidate_index])),
        EntityNameMatchOutcome::Ambiguous {
            candidate_indices,
            tier,
        } => Some((tier, candidate_indices)),
        EntityNameMatchOutcome::NoMatch => None,
    };
    for (name, polite, written) in expected {
        for (asked, found) in [
            (NameOf::PERSON, polite),
            (NameOf::UNKNOWN, polite),
            (NameOf::PERSON.as_written(), written),
            (NameOf::UNKNOWN.as_written(), written),
            (NameOf::THING, written),
        ] {
            let found = found.map(|(tier, indices)| (tier, indices.to_vec()));
            assert_eq!(
                read(matcher.find_detailed_for(name, 90.0, asked)),
                found,
                "{name} {asked:?}"
            );
            assert_eq!(
                confident.outcome_for(name, asked).and_then(read),
                found.filter(|(tier, _)| tier.is_high_confidence()),
                "{name} {asked:?}, sure"
            );
        }
    }
}

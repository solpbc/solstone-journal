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
/// only as it's written. One thing has changed since: a name a person and a
/// company share is the person's when it's said of a person, and the company's
/// when it's said of a thing. It's still a tie when nothing says which.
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
    let unknown_as_written = NameOf::UNKNOWN.as_written();
    for (name, polite, written) in expected {
        for (asked, found) in [
            (NameOf::PERSON, polite),
            (NameOf::UNKNOWN, polite),
            (NameOf::PERSON.as_written(), written),
            (unknown_as_written, written),
            (NameOf::THING, written),
        ] {
            let found = found.map(|(tier, indices)| match indices {
                [person, company] if asked != NameOf::UNKNOWN && asked != unknown_as_written => {
                    let said_of_a_thing = asked == NameOf::THING;
                    (tier, vec![if said_of_a_thing { *company } else { *person }])
                }
                _ => (tier, indices.to_vec()),
            });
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

/// The pool with a numbered id on each, as when someone else has the plain one.
fn numbered(mut pool: Pool) -> Pool {
    for candidate in &mut pool.candidates {
        candidate.id.as_mut().unwrap().push_str("_2");
    }
    pool
}

/// One saved person, under the plain id and then under a numbered one.
fn saved_either_way(name: &str) -> [Pool; 2] {
    let person = || Pool::new(&[(name, "Person")]);
    [person(), numbered(person())]
}

/// Every way one name of a pair is taken for the other. Both people saved,
/// each name finds its own.
fn taken_for(pairs: &[(&str, &str)]) -> Vec<String> {
    let mut taken = Vec::new();
    for &(one, other) in pairs {
        for (saved, query) in [(one, other), (other, one)] {
            for pool in saved_either_way(saved) {
                let outcome = pool.outcome(query, NameOf::PERSON);
                if outcome != EntityNameMatchOutcome::NoMatch {
                    taken.push(format!("{query} for {saved}: {outcome:?}"));
                }
            }
            let mut both = Pool::new(&[(saved, "Person"), (query, "Person")]);
            both.candidates[1].id.as_mut().unwrap().push_str("_2");
            for candidate in &both.candidates {
                assert_eq!(
                    both.finds(&candidate.name, NameOf::PERSON),
                    candidate.id.as_deref()
                );
            }
        }
    }
    taken
}

#[test]
fn people_who_only_share_a_latin_spelling_are_never_taken_for_each_other() {
    let taken = taken_for(&[
        ("山本", "杉本"),
        ("王伟", "王薇"),
        ("张三", "章三"),
        ("김유나", "김윤아"),
    ]);
    assert!(taken.is_empty(), "{taken:#?}");
}

#[test]
fn a_mark_that_changes_the_letter_makes_another_name() {
    let taken = taken_for(&[
        ("कमल", "कमला"),
        ("राम", "रमा"),
        ("राम", "रीमा"),
        ("रमा", "रीमा"),
        ("रीमा", "रूमी"),
        ("प्रिय", "प्रिया"),
        ("রবি", "রাবি"),
        ("రవి", "రావి"),
        ("ரவி", "ராவி"),
        ("รุ่ง", "รุ้ง"),
        ("ແກ້ວ", "ແກວ"),
        ("សុខ", "សុខា"),
        // One name begins with the other, or nearly all of it is the same.
        ("सुनील", "सुनीला"),
        ("सुनील शर्मा", "सुनीला शर्मा"),
        ("कमल चतुर्वेदी", "कमला चतुर्वेदी"),
    ]);
    assert!(taken.is_empty(), "{taken:#?}");
}

#[test]
fn a_dot_left_off_a_borrowed_letter_is_asked_about() {
    for (one, other) in [("ज़ाकिर", "जाकिर"), ("चाँदनी", "चांदनी"), ("ਸਿੰਘ", "ਸਿਂਘ")]
    {
        for (saved, query) in [(one, other), (other, one)] {
            for pool in saved_either_way(saved) {
                assert_eq!(pool.unclear(query).len(), 1, "{query} for {saved}");
            }
        }
    }
}

#[test]
fn a_vowel_sign_leaves_part_of_a_name_and_a_company_found_as_before() {
    let sunita = Pool::new(&[("सुनीता चतुर्वेदी", "Person")]);
    for query in ["सुनीता", "सुनीता चतुर्वेदी जी"] {
        assert!(
            matches!(
                sunita.outcome(query, NameOf::PERSON),
                EntityNameMatchOutcome::Matched { .. }
            ),
            "{query}"
        );
    }
    let shop = Pool::new(&[("सुनीला", "Company")]);
    assert_eq!(
        shop.outcome("सुनील", NameOf::THING),
        EntityNameMatchOutcome::Matched {
            candidate_index: 0,
            tier: MatchTier::Prefix,
        }
    );
}

#[test]
fn one_persons_name_is_found_however_the_same_letters_are_written() {
    let mut missed = Vec::new();
    for (saved, query) in [
        ("山本", "山本"),
        ("山本", "山本さん"),
        ("山本", "『山本』"),
        ("山本", "山 本"),
        ("山本", "山\u{3000}本"),
        ("王伟", "王 伟"),
        ("神田", "\u{fa19}田"),
        ("辻", "辻\u{e0100}"),
        ("タナカ", "ﾀﾅｶ"),
        ("محمد", "مح\u{640}مد"),
        ("محمد", "مح\u{200d}مد"),
        ("Jane Doe", "Ｊａｎｅ　Ｄｏｅ"),
        ("Jane Doe", "Ja\u{34f}ne Doe"),
        ("कमला", "कमला"),
        ("फ\u{93c}ातिमा", "\u{95e}ातिमा"),
        ("রবি", "রবি."),
        ("Nguyễn Hùng", "NGUYE\u{302}\u{303}N HU\u{300}NG"),
        ("Conan O'Brien", "Conan O’Brien"),
        ("Conan O’Brien", "Conan O'Brien"),
        ("김유나", "김 유나"),
        ("김 유나", "김유나"),
        ("たなかたろう", "たなか たろう"),
        ("たなか たろう", "たなかたろう"),
        ("รุ้ง", "รุ้ง"),
    ] {
        for pool in saved_either_way(saved) {
            let outcome = pool.outcome(query, NameOf::PERSON);
            if !matches!(outcome, EntityNameMatchOutcome::Matched { .. }) {
                missed.push(format!("{query} for {saved}: {outcome:?}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
    let mut named = Pool::new(&[("山本", "Person")]);
    named.candidates[0].aka.push("杉本".to_owned());
    assert_eq!(named.finds("杉本", NameOf::PERSON), Some("shan_ben"));
}

#[test]
fn a_tone_may_sit_on_either_vowel_and_a_letter_may_have_two_codes() {
    for (one, other) in [
        ("Trần Hòa", "Trần Hoà"),
        ("Hòe", "Hoè"),
        ("Thúy", "THUÝ"),
        ("Thu\u{309}y", "Thuỷ"),
        ("عل\u{6cc}", "عل\u{64a}"),
        ("\u{110}ức", "\u{d0}ức"),
        ("\u{218}tefan", "\u{15e}tefan"),
        ("Ayşe Işık", "AYŞE IŞIK"),
        ("Gökhan Yıldırım", "Gökhan Yildirim"),
        ("Yeşim", "YEŞİM"),
    ] {
        for (saved, query) in [(one, other), (other, one)] {
            for pool in saved_either_way(saved) {
                let outcome = pool.outcome(query, NameOf::PERSON);
                assert!(
                    matches!(outcome, EntityNameMatchOutcome::Matched { .. }),
                    "{query} for {saved}: {outcome:?}"
                );
            }
        }
    }
    // Only a word ending in oa, oe or uy has the choice.
    for (one, other) in [("Tomás", "Tómas"), ("Trần Thúy", "Trần Thủy")] {
        for (saved, query) in [(one, other), (other, one)] {
            for pool in saved_either_way(saved) {
                assert_eq!(pool.unclear(query).len(), 1, "{query} for {saved}");
            }
        }
    }
}

#[test]
fn a_name_that_may_be_a_saved_persons_is_asked_about() {
    for (one, other) in [
        ("たなか", "Tanaka"),
        ("Иван Петров", "Ivan Petrov"),
        ("王伟", "Wang Wei"),
        ("ゆき", "ユキ"),
        ("Hùng", "Hưng"),
        ("Hùng", "Hưng."),
        ("José", "Jose"),
        ("Søren Kjær", "Søren Kjaer"),
    ] {
        for (saved, query) in [(one, other), (other, one)] {
            for pool in saved_either_way(saved) {
                assert_eq!(
                    pool.outcome(query, NameOf::PERSON),
                    EntityNameMatchOutcome::Ambiguous {
                        tier: MatchTier::TokenSubset,
                        candidate_indices: vec![0],
                    },
                    "{query} for {saved}"
                );
            }
        }
    }
}

#[test]
fn an_old_name_finds_a_renamed_person_only_in_plain_letters() {
    let renamed = |old: &str, new: &str| {
        let mut pool = Pool::new(&[(old, "Person")]);
        pool.candidates[0].name = new.to_owned();
        pool
    };
    let jane = renamed("Jane Smith", "Jane Doe");
    for query in ["Jane Smith", "jane_smith", "Jane Doe"] {
        assert_eq!(jane.finds(query, NameOf::PERSON), Some("jane_smith"));
    }
    let tanaka = renamed("山本", "田中");
    assert_eq!(tanaka.finds("Shan Ben", NameOf::PERSON), Some("shan_ben"));
    assert_eq!(tanaka.finds("田中", NameOf::PERSON), Some("shan_ben"));
    assert_eq!(tanaka.finds("杉本", NameOf::PERSON), None);
}

/// What `name` finds in both matchers, which have to agree: the positions of
/// the entities it could be.
fn found_in_both(
    entities: &[(&str, &str, &str, Option<&str>)],
    name: &str,
    asked: NameOf,
) -> Vec<usize> {
    let candidates: Vec<_> = entities
        .iter()
        .map(|(id, name, _, aka)| EntityNameCandidate {
            id: Some((*id).to_owned()),
            name: (*name).to_owned(),
            aka: aka.iter().map(ToString::to_string).collect(),
            emails: Vec::new(),
        })
        .collect();
    let meta: Vec<_> = entities
        .iter()
        .map(|(_, _, kind, _)| PoliteCandidateMeta::typed(Some(kind), false))
        .collect();
    let read = |outcome| match outcome {
        EntityNameMatchOutcome::Matched {
            candidate_index, ..
        } => vec![candidate_index],
        EntityNameMatchOutcome::Ambiguous {
            candidate_indices, ..
        } => candidate_indices,
        EntityNameMatchOutcome::NoMatch => Vec::new(),
    };
    let found = read(
        NameMatcher::with_polite_guards(&candidates, &meta).find_detailed_for(name, 90.0, asked),
    );
    let sure = ConfidentMatcher::with_polite_guards(&candidates, &meta)
        .outcome_for(name, asked)
        .map(read)
        .unwrap_or_default();
    assert_eq!(found, sure, "{name} {asked:?}");
    found
}

#[test]
fn a_name_a_person_and_a_thing_share_is_the_one_it_was_said_of() {
    for kind in ["Tool", "Project", "Company", "Organization", "Place"] {
        for (person_id, thing_id) in [("atlas", "atlas_2"), ("atlas_2", "atlas")] {
            // Either can be the one spelled as it was said, or neither.
            for (person, thing) in [("Atlas", "Atlas"), ("ATLAS", "Atlas"), ("Atlas", "ATLAS")] {
                let pool = [
                    (person_id, person, "Person", None),
                    (thing_id, thing, kind, None),
                ];
                for name in ["Atlas", "ATLAS", "atlas", "aTLAS"] {
                    let case = format!("{name}: {person_id} {person}, {thing_id} {thing} {kind}");
                    assert_eq!(found_in_both(&pool, name, NameOf::PERSON), [0], "{case}");
                    let asked = NameOf::typed(Some(kind));
                    assert_eq!(found_in_both(&pool, name, asked), [1], "{case}");
                }
            }
        }
    }
}

#[test]
fn an_id_kept_from_an_old_name_is_not_the_name() {
    // The tool was renamed from Atlas and kept its id.
    let pool = [
        ("atlas", "Compass", "Tool", None),
        ("atlas_2", "Atlas", "Person", None),
    ];
    for name in ["Atlas", "atlas", "ATLAS"] {
        assert_eq!(found_in_both(&pool, name, NameOf::PERSON), [1], "{name}");
    }
    // Nothing on that side is called Atlas, so a thing's name finds what it did.
    assert_eq!(found_in_both(&pool, "Atlas", NameOf::THING), [1]);
    assert_eq!(found_in_both(&pool, "atlas", NameOf::THING), [0]);
}

#[test]
fn another_name_counts_on_the_side_that_was_asked_for() {
    let person_known_as = [
        ("jordan_lee", "Jordan Lee", "Person", Some("Jordan")),
        ("jordan", "Jordan", "Tool", None),
    ];
    for name in ["Jordan", "jordan"] {
        assert_eq!(found_in_both(&person_known_as, name, NameOf::PERSON), [0]);
        assert_eq!(found_in_both(&person_known_as, name, NameOf::THING), [1]);
    }
    let tool_known_as = [
        ("jordan", "Jordan", "Person", None),
        ("jordan_desk", "Jordan Desk", "Tool", Some("Jordan")),
    ];
    assert_eq!(found_in_both(&tool_known_as, "Jordan", NameOf::PERSON), [0]);
    assert_eq!(found_in_both(&tool_known_as, "Jordan", NameOf::THING), [1]);
}

#[test]
fn two_on_one_side_are_told_apart_only_as_they_were() {
    // The exact spelling still decides between two things, with a person of
    // the name there or not.
    let things = [
        ("atlas", "Atlas", "Project", None),
        ("atlas_2", "ATLAS", "Tool", None),
        ("atlas_3", "atlas", "Person", None),
    ];
    for pool in [&things[..2], &things[..]] {
        assert_eq!(found_in_both(pool, "Atlas", NameOf::THING), [0]);
        assert_eq!(found_in_both(pool, "ATLAS", NameOf::THING), [1]);
        assert_eq!(found_in_both(pool, "aTLAS", NameOf::THING), [0, 1]);
    }
    let two_people = [
        ("sam_ito", "Sam Ito", "Person", None),
        ("sam_ito_2", "Sam Ito", "Person", None),
        ("sam_ito_3", "Sam Ito", "Company", None),
    ];
    assert_eq!(
        found_in_both(&two_people, "Sam Ito", NameOf::PERSON),
        [0, 1]
    );
    assert_eq!(found_in_both(&two_people, "Sam Ito", NameOf::THING), [2]);
    // Nothing says which kind, so it could be any of them.
    assert_eq!(
        found_in_both(&two_people, "Sam Ito", NameOf::UNKNOWN),
        [0, 1, 2]
    );
}

#[test]
fn a_name_only_the_other_side_has_finds_what_it_did() {
    let only_a_tool = [("atlas", "Atlas", "Tool", None)];
    assert_eq!(found_in_both(&only_a_tool, "Atlas", NameOf::PERSON), [0]);
    let only_a_person = [("nadia", "Nadia", "Person", None)];
    assert_eq!(found_in_both(&only_a_person, "Nadia", NameOf::THING), [0]);
    // A first name is a guess, so it doesn't count as the person's name.
    let first_name = [
        ("jordan_lee", "Jordan Lee", "Person", None),
        ("jordan", "Jordan", "Company", None),
    ];
    assert_eq!(found_in_both(&first_name, "Jordan", NameOf::PERSON), [1]);
}

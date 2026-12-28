// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places in the nightly review, beside people and companies of the same name.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use super::*;

fn journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    for facet in ["work", "home"] {
        solstone_core_facets::create_facet(root.path(), facet, facet, "", "", "", None).unwrap();
    }
    root
}

/// One recording's `(name, type)`s, each described by its type.
fn heard(root: &Path, facet: &str, day: &str, at: &str, found: &[(&str, &str)]) {
    solstone_core_facets::upsert_detection_segment(
        root,
        facet,
        day,
        &format!("{day}/mic/{at}_300"),
        &found
            .iter()
            .map(|(name, kind)| solstone_core_facets::DetectedEntityInput {
                entity_type: (*kind).to_owned(),
                name: (*name).to_owned(),
                description: format!("a {kind}"),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

/// What a night's review would ask about, as `(name, type)`.
fn offered(root: &Path, facet: &str, day: &str) -> Vec<(String, String)> {
    build_review_inputs(root, facet, day)
        .unwrap()
        .eligible
        .iter()
        .map(|item| {
            let text = |key: &str| item[key].as_str().unwrap().to_owned();
            (text("name"), text("type"))
        })
        .collect()
}

/// A night's review whose model saves every candidate, describing each by the
/// notes it was shown and giving it one other name.
fn night(root: &Path, facet: &str, day: &str) {
    let promotions: Vec<Value> = build_review_inputs(root, facet, day)
        .unwrap()
        .eligible
        .iter()
        .map(|item| {
            let kind = item["type"].as_str().unwrap();
            let name = item["name"].as_str().unwrap();
            json!({
                "name": name,
                "promote": true,
                "description": item["contexts"][0]["description"],
                "aliases": [format!("{name} the {}", kind.to_lowercase())],
                "kind": format!("kind of {kind}"),
            })
        })
        .collect();
    if promotions.is_empty() {
        return;
    }
    let prepared = crate::PreparedTalent::new(
        "entities:entities_review".to_owned(),
        json!({
            "day": day,
            "facet": facet,
            "type": "generate",
            "hook": {"pre": "entities:entities_review", "post": "entities:entities_review"},
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    let context = crate::ExecutionContext {
        journal: root.to_path_buf(),
    };
    let packet = crate::daily_prepare::freeze(prepared, &context).unwrap();
    let (prepared, _) = crate::daily_prepare::thaw(&packet).unwrap();
    let output = json!({"promotions": promotions, "merges": []}).to_string();
    for action in prepare_publication(root, &output, facet, day, &prepared).unwrap() {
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
            crate::writers::PreparedDailyAction::Aliases { change, .. } => {
                solstone_core_facets::publish_review_aliases(
                    root,
                    facet,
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

/// Every saved entity's id with its type, description in `facet`, and other
/// names.
fn saved(root: &Path, facet: &str) -> BTreeMap<String, (String, String, Vec<String>)> {
    solstone_core_facets::list_scoped_facet_entities(root, facet, true, true)
        .unwrap()
        .into_iter()
        .map(|entity| {
            let aka = entity.identity["aka"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|name| name.as_str().unwrap().to_owned())
                .collect();
            (
                entity.entity_id,
                (
                    entity.identity["type"].as_str().unwrap().to_owned(),
                    entity.relationship["description"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                    aka,
                ),
            )
        })
        .collect()
}

fn ids(root: &Path) -> BTreeSet<String> {
    solstone_core_entity::load_all_journal_entities(root)
        .unwrap()
        .into_iter()
        .map(|entity| entity.id)
        .collect()
}

fn pair(name: &str, kind: &str) -> (String, String) {
    (name.to_owned(), kind.to_owned())
}

const WEEK: [&str; 7] = [
    "20260101", "20260102", "20260103", "20260104", "20260105", "20260106", "20260107",
];

#[test]
fn a_place_is_saved_after_two_days_and_shares_them_with_a_company() {
    // Per case, the type the name carried on each day, and what is offered.
    let cases: [(&[&str], Option<&str>); 10] = [
        (&["Place"], None),
        (&["Place", "Place"], Some("Place")),
        (&["Company", "Company"], None),
        (&["Company", "Company", "Company"], Some("Company")),
        (&["Company", "Company", "Place"], Some("Company")),
        (&["Place", "Company"], Some("Place")),
        (&["Company", "Place", "Company", "Place"], Some("Place")),
        (&["Place", "Tool"], None),
        (&["Place", "Place", "Project", "Project"], None),
        (&["Company", "Place", "Project", "Project"], None),
    ];
    for (types, expected) in cases {
        let root = journal();
        for (day, kind) in WEEK.iter().zip(types) {
            heard(root.path(), "work", day, "090000", &[("Snooze", kind)]);
        }
        let expected: Vec<_> = expected
            .map(|kind| pair("Snooze", kind))
            .into_iter()
            .collect();
        assert_eq!(
            offered(root.path(), "work", "20260108"),
            expected,
            "{types:?}"
        );
    }
}

/// What the reader named in a moment, whether or not the daily log kept it.
fn came_up(root: &Path, day: &str, at: &str, facet: &str, found: &[(&str, &str)]) {
    let talents = root.join(format!("chronicle/{day}/mic/{at}_300/talents"));
    std::fs::create_dir_all(&talents).unwrap();
    let entities: Vec<_> = found
        .iter()
        .map(|(name, kind)| json!({"name": name, "type": kind, "role": "mentioned"}))
        .collect();
    let read = json!({"facets": [{"facet": facet}], "entities": entities});
    std::fs::write(talents.join("sense.json"), read.to_string()).unwrap();
}

#[test]
fn a_place_logged_once_is_saved_once_it_has_come_up_on_two_days() {
    // Which days the log kept the name on and as what, the days it only came
    // up on, and what is offered on the 8th.
    type Days<'a> = &'a [(&'a str, &'a str)];
    type Offered<'a> = Option<(&'a str, u64)>;
    let cases: [(Days, Days, Offered); 12] = [
        (&[("20260103", "Place")], &[], None),
        // Any day of the week, before it was logged or after.
        (
            &[("20260103", "Place")],
            &[("20260101", "Place")],
            Some(("Place", 2)),
        ),
        (
            &[("20260101", "Place")],
            &[("20260107", "Place"), ("20260105", "Place")],
            Some(("Place", 3)),
        ),
        // The same day twice is one day, and so is any day outside the week.
        (&[("20260103", "Place")], &[("20260103", "Place")], None),
        (&[("20260103", "Place")], &[("20251231", "Place")], None),
        (&[("20260103", "Place")], &[("20260108", "Place")], None),
        // A business with an address, read as a company that day.
        (
            &[("20260103", "Place")],
            &[("20260104", "Company")],
            Some(("Place", 2)),
        ),
        // Only a company's or a place's days are the place's.
        (&[("20260103", "Place")], &[("20260104", "Person")], None),
        (&[("20260103", "Place")], &[("20260104", "Tool")], None),
        // One the log never kept is never saved.
        (
            &[],
            &[
                ("20260103", "Place"),
                ("20260104", "Place"),
                ("20260105", "Place"),
            ],
            None,
        ),
        // A company still needs three logged days.
        (
            &[("20260103", "Company"), ("20260104", "Company")],
            &[("20260105", "Company"), ("20260106", "Place")],
            None,
        ),
        // And a person two.
        (
            &[("20260103", "Person")],
            &[("20260104", "Person"), ("20260105", "Place")],
            None,
        ),
    ];
    for (logged, only_came_up, expected) in cases {
        let root = journal();
        for (day, kind) in logged {
            heard(root.path(), "work", day, "090000", &[("Snooze", kind)]);
        }
        for (day, kind) in only_came_up {
            // In another facet, and spelled as it was there.
            came_up(root.path(), day, "120000", "home", &[("snooze", kind)]);
        }
        let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
        let found: Vec<_> = inputs
            .eligible
            .iter()
            .map(|item| {
                (
                    item["type"].as_str().unwrap(),
                    item["seen_days"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            found,
            Vec::from_iter(expected),
            "{logged:?} {only_came_up:?}"
        );
        // It's saved where it was logged and nowhere else.
        assert_eq!(offered(root.path(), "home", "20260108"), []);
        if let Some((_, days)) = expected {
            let packet = format_review_packet(&inputs);
            assert!(
                packet.contains(&format!("Distinct days seen: {days}\n")),
                "{packet}"
            );
        }
    }
}

#[test]
fn a_place_the_owner_hid_or_removed_stays_out_however_often_it_comes_up() {
    for removed in [false, true] {
        let root = journal();
        let id = solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "work",
            "Place",
            "Snooze",
            "",
        )
        .unwrap()
        .relationship["entity_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let (file, field) = if removed {
            (format!("facets/work/entities/{id}/entity.json"), "detached")
        } else {
            (format!("entities/{id}/entity.json"), "blocked")
        };
        let path = root.path().join(file);
        let mut entity: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        entity[field] = json!(true);
        std::fs::write(&path, entity.to_string()).unwrap();
        heard(
            root.path(),
            "work",
            WEEK[0],
            "090000",
            &[("Snooze", "Place"), ("Luna", "Place")],
        );
        for day in WEEK {
            let both = [("Snooze", "Place"), ("Luna", "Place")];
            came_up(root.path(), day, "120000", "work", &both);
        }
        assert_eq!(
            offered(root.path(), "work", "20260108"),
            [pair("Luna", "Place")],
            "removed {removed}"
        );
    }
}

#[test]
fn an_unreadable_moment_names_nothing_and_keeps_no_other_from_counting() {
    let root = journal();
    heard(
        root.path(),
        "work",
        WEEK[0],
        "090000",
        &[("Snooze", "Place")],
    );
    for (at, text) in [
        ("100000", "{"),
        ("101000", "[]"),
        ("102000", "{\"entities\": 3}"),
        ("103000", "{\"entities\": [3, {\"type\": \"Place\"}]}"),
    ] {
        came_up(root.path(), WEEK[1], at, "work", &[]);
        let read = format!("chronicle/{}/mic/{at}_300/talents/sense.json", WEEK[1]);
        std::fs::write(root.path().join(read), text).unwrap();
    }
    // Nor does a day that can't be listed: this one leads only to itself.
    #[cfg(unix)]
    {
        let day = root.path().join("chronicle").join(WEEK[2]);
        std::os::unix::fs::symlink(&day, &day).unwrap();
        assert!(solstone_core_facets::places_that_came_up(root.path(), WEEK[2], |_| true).is_err());
    }
    assert_eq!(offered(root.path(), "work", "20260108"), []);
    came_up(
        root.path(),
        WEEK[1],
        "120000",
        "work",
        &[("Snooze", "Place")],
    );
    assert_eq!(offered(root.path(), "work", "20260108").len(), 1);
}

#[test]
fn two_rows_on_one_day_are_one_day() {
    let root = journal();
    let both = [("Café Luna", "Place"), ("Cafe Luna", "Company")];
    heard(root.path(), "work", WEEK[0], "090000", &both);
    assert_eq!(
        solstone_core_facets::read_detected_entities(root.path(), "work", WEEK[0])
            .unwrap()
            .len(),
        2
    );
    assert_eq!(offered(root.path(), "work", "20260108"), []);
    heard(root.path(), "work", WEEK[1], "090000", &both[..1]);
    assert_eq!(offered(root.path(), "work", "20260108").len(), 1);
}

#[test]
fn a_person_and_a_place_of_one_name_are_both_saved_each_as_itself() {
    let expected = BTreeMap::from([
        (
            "austin".to_owned(),
            (
                "Person".to_owned(),
                "a Person".to_owned(),
                vec!["Austin the person".to_owned()],
            ),
        ),
        (
            "austin__place".to_owned(),
            (
                "Place".to_owned(),
                "Kind of Place".to_owned(),
                vec!["Austin the place".to_owned()],
            ),
        ),
    ]);
    let mut first = BTreeSet::new();
    // Start on each day of the week, so each of the two goes first somewhere.
    for start in 8..15 {
        let root = journal();
        for day in 1..=30 {
            let day = format!("202601{day:02}");
            heard(
                root.path(),
                "work",
                &day,
                "090000",
                &[("Austin", "Person"), ("Austin", "Place")],
            );
        }
        for night_of in start..start + 14 {
            let day = format!("202601{night_of:02}");
            let asked = offered(root.path(), "work", &day);
            assert!(asked.len() <= 1, "one answer can't name both: {asked:?}");
            if night_of == start {
                first.extend(asked);
            }
            night(root.path(), "work", &day);
        }
        assert_eq!(saved(root.path(), "work"), expected);
    }
    assert_eq!(
        first,
        BTreeSet::from([pair("Austin", "Person"), pair("Austin", "Place")])
    );
}

#[test]
fn only_a_person_and_a_place_take_turns() {
    // The owner and a company of the owner's name are both asked about, every
    // night, as they always were.
    let root = journal();
    let config = root.path().join("config/journal.json");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(
        &config,
        json!({"identity": {"name": "Robin Vale", "preferred": "Robin"}}).to_string(),
    )
    .unwrap();
    for (index, day) in WEEK.iter().enumerate() {
        let kind = ["Company", "Person"][index % 2];
        heard(root.path(), "work", day, "090000", &[("Robin Vale", kind)]);
    }
    for night_of in 8..11 {
        assert_eq!(
            offered(root.path(), "work", &format!("202601{night_of:02}")),
            [pair("Robin Vale", "Company"), pair("Robin Vale", "Person")]
        );
    }
}

#[test]
fn a_friend_and_a_city_each_get_the_other_name_they_share() {
    let root = journal();
    let claims = |kind: &str| {
        let claims = journal_name_claims(root.path()).unwrap();
        claims.seen_by(kind).get("rio").cloned()
    };
    let city =
        solstone_core_facets::attach_or_reactivate_entity(root.path(), "home", "Place", "Rio", "")
            .unwrap();
    let city = city.relationship["entity_id"].as_str().unwrap().to_owned();
    assert_eq!(claims("Person"), None);
    assert_eq!(claims("Place"), Some(city.clone()));
    assert_eq!(claims("Company"), Some(city));
}

#[test]
fn a_name_declined_as_one_is_still_asked_as_the_other() {
    let root = journal();
    for day in 1..=28 {
        let day = format!("202602{day:02}");
        heard(
            root.path(),
            "work",
            &day,
            "090000",
            &[("Austin", "Person"), ("Austin", "Place")],
        );
    }
    // Nothing is ever saved: whichever the model turns down, the other's turn
    // comes within any week.
    let asked: Vec<_> = (3..=28)
        .map(|day| {
            let asked = offered(root.path(), "work", &format!("202602{day:02}"));
            assert_eq!(asked.len(), 1);
            asked[0].1.clone()
        })
        .collect();
    for week in asked.windows(7) {
        for kind in ["Person", "Place"] {
            assert!(week.iter().any(|asked| asked == kind), "{week:?}");
        }
    }
}

#[test]
fn a_saved_place_or_company_takes_the_other_ones_days_and_keeps_its_type() {
    for (kind, other, id) in [
        ("Place", "Company", "snooze__place"),
        ("Company", "Place", "snooze"),
    ] {
        let root = journal();
        for day in &WEEK[..3] {
            heard(root.path(), "work", day, "090000", &[("Snooze", kind)]);
        }
        night(root.path(), "work", "20260104");
        assert_eq!(ids(root.path()), BTreeSet::from([id.to_owned()]));
        for day in &WEEK[3..] {
            for facet in ["work", "home"] {
                heard(root.path(), facet, day, "100000", &[("Snooze", other)]);
            }
        }
        for facet in ["work", "home"] {
            night(root.path(), facet, "20260108");
            let entities = saved(root.path(), facet);
            assert_eq!(entities.keys().collect::<Vec<_>>(), [id], "{facet}");
            assert_eq!(entities[id].0, kind, "{facet}");
        }
        assert_eq!(ids(root.path()), BTreeSet::from([id.to_owned()]));
    }
}

#[test]
fn a_saved_city_never_stands_in_for_a_person_nor_a_person_for_the_city() {
    for (first, then, id) in [
        ("Place", "Person", "austin"),
        ("Person", "Place", "austin__place"),
    ] {
        for facet in ["work", "home"] {
            let root = journal();
            solstone_core_facets::attach_or_reactivate_entity_for_owner(
                root.path(),
                "work",
                first,
                "Austin",
                "the owner's note",
            )
            .unwrap();
            let before = saved(root.path(), "work");
            for day in &WEEK[..2] {
                heard(root.path(), facet, day, "090000", &[("Austin", then)]);
            }
            night(root.path(), facet, "20260108");
            assert_eq!(saved(root.path(), facet)[id].0, then, "{facet}");
            let after = saved(root.path(), "work");
            assert!(before.iter().all(|(id, entity)| after[id] == *entity));
        }
    }
}

#[test]
fn a_city_says_nothing_about_a_persons_polite_name() {
    // The city, saved or only named, and a person named with and without さん.
    for is_saved in [false, true] {
        let root = journal();
        if is_saved {
            solstone_core_facets::attach_or_reactivate_entity_for_owner(
                root.path(),
                "work",
                "Place",
                "千葉",
                "",
            )
            .unwrap();
        }
        heard(
            root.path(),
            "work",
            WEEK[0],
            "090000",
            &[("千葉", "Person"), ("千葉", "Place")],
        );
        heard(
            root.path(),
            "work",
            WEEK[1],
            "090000",
            &[("千葉さん", "Person")],
        );
        assert_eq!(
            offered(root.path(), "work", "20260108"),
            [pair("千葉", "Person")],
            "{is_saved}"
        );
    }
}

#[test]
fn a_company_and_a_place_can_be_suggested_as_one_and_a_person_never() {
    let root = journal();
    heard(
        root.path(),
        "work",
        WEEK[6],
        "090000",
        &[
            ("Acme", "Place"),
            ("Acme Inc", "Company"),
            ("Marcus Feldhaus", "Person"),
            ("Marcus Feldhans", "Place"),
        ],
    );
    for (name, kind) in [
        ("Acme", "Place"),
        ("Acme Inc", "Company"),
        ("Marcus Feldhaus", "Person"),
        ("Marcus Feldhans", "Place"),
    ] {
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root.path(),
            "work",
            kind,
            name,
            "",
        )
        .unwrap();
    }
    let inputs = build_review_inputs(root.path(), "work", "20260108").unwrap();
    assert_eq!(inputs.hints, [pair("Acme", "Acme Inc")]);
}

#[test]
fn a_suggestion_made_before_the_place_is_saved_points_to_it_afterwards() {
    let root = journal();
    solstone_core_facets::attach_or_reactivate_entity_for_owner(
        root.path(),
        "work",
        "Place",
        "Acme",
        "",
    )
    .unwrap();
    for day in &WEEK[..2] {
        let both = [("Acme", "Place"), ("Acme Inc", "Place")];
        heard(root.path(), "work", day, "090000", &both);
    }
    apply_result(
        root.path(),
        r#"{"promotions":[],"merges":[{"source":"Acme Inc","canonical":"Acme","evidence":"one shop"}]}"#,
        "work",
        "20260108",
    )
    .unwrap();
    let ends = || {
        solstone_core_entity::load_merge_candidates(root.path(), Some("work"), None)
            .unwrap()
            .iter()
            .map(|row| {
                let text = |key: &str| row[key].as_str().unwrap().to_owned();
                (text("source_slug"), text("target_slug"))
            })
            .collect::<Vec<_>>()
    };
    let expected = [pair("acme_inc__place", "acme__place")];
    assert_eq!(ends(), expected);
    night(root.path(), "work", "20260108");
    assert_eq!(
        ids(root.path()),
        BTreeSet::from(["acme__place".to_owned(), "acme_inc__place".to_owned()])
    );
    assert_eq!(ends(), expected);
}

#[test]
fn a_place_is_saved_as_its_kind_and_never_by_what_happened_there() {
    let saved = |entity_type: &str, kind: Value| {
        let answer = json!({"description": " Where the owner lives. ", "kind": kind});
        saved_description(&json!({"type": entity_type}), &answer)
    };
    assert_eq!(saved("Place", json!(" wine bar. ")), "Wine bar");
    assert_eq!(saved("Place", json!("喫茶店")), "喫茶店");
    // Without a kind there is nothing true to say, so it isn't saved that night.
    assert_eq!(saved("Place", json!(" ")), "");
    assert_eq!(saved("Place", Value::Null), "");
    assert_eq!(saved("Person", json!("friend")), "Where the owner lives.");
    assert_eq!(saved("Company", Value::Null), "Where the owner lives.");
}

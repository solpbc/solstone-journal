// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An Experience follows an activity that later evidence joins to another.

use solstone_core_facets::{
    ActivityRef, ExperienceActivitiesMutation, ExperienceRecord, create_owner_experience,
    get_experience, hydrate_experience, mutate_experience_activities, set_experience_hidden,
    upsert_detected_experience,
};
use solstone_core_journal_io::durability::{ArtifactId, artifact};
use solstone_core_system::owner_ask::{self, DETECT_CAUSE};

use super::*;

const FIRST: &str = "work_090500_300";
const SECOND: &str = "work_093000_300";
const CREATED: &str = "2026-08-13T09:55:00Z";

fn act(id: &str) -> ActivityRef {
    ActivityRef {
        day: DAY.to_owned(),
        stream: STREAM.to_owned(),
        id: id.to_owned(),
        facet: Some("work".to_owned()),
    }
}

/// Two activities with a gap between them, and a second facet.
fn two_activities() -> Bed {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    for (key, sense, minute) in [
        ("090500_300", &work(), 11),
        ("091000_300", &work(), 16),
        ("093000_300", &work(), 36),
        ("093500_300", &work(), 41),
        ("094000_300", &idle, 46),
    ] {
        bed.deliver(DAY, key, sense, at(9, minute));
    }
    bed.settle(at(9, 53));
    let ids: Vec<_> = bed.records(DAY).into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids, [FIRST, SECOND]);
    solstone_core_facets::create_facet(&bed.journal, "home", "Home", "", "", "", None).unwrap();
    bed
}

/// What fills the gap arrives, and with `earlier` something from before both, which
/// gives the joined activity an id of its own. Returns that id.
fn fill_the_gap(bed: &Bed, earlier: bool) -> &'static str {
    bed.deliver(DAY, "091500_300", &work(), at(11, 0));
    bed.deliver(DAY, "092000_300", &work(), at(11, 1));
    bed.deliver(DAY, "092500_300", &work(), at(11, 2));
    if earlier {
        bed.deliver(DAY, "090000_300", &work(), at(11, 3));
        return "work_090000_300";
    }
    FIRST
}

fn check(bed: &Bed, now: i64) -> Result<(), String> {
    let context = bed.context(DAY, now);
    let mut log = test_log(&context, "settle");
    crate::settle::run(&context, &mut log, Some(STREAM), 1, false).map(|_| ())
}

fn create(bed: &Bed, facet: &str, activities: &[&str]) -> ExperienceRecord {
    let activities = activities.iter().map(|id| act(id)).collect();
    let title = Some(format!("A morning at {facet}"));
    let journal = &bed.journal;
    create_owner_experience(
        journal,
        facet,
        activities,
        title,
        None,
        "owner:web",
        CREATED,
    )
    .unwrap()
}

fn now(bed: &Bed, was: &ExperienceRecord) -> ExperienceRecord {
    let row = get_experience(&bed.journal, &was.primary_facet, DAY, &was.id);
    row.unwrap().expect("the experience is still there")
}

fn held(row: &ExperienceRecord) -> Vec<&str> {
    row.activities.iter().map(|act| act.id.as_str()).collect()
}

/// The experiences to be written again, each as often as it was asked for.
fn asked(bed: &Bed) -> Vec<String> {
    let asks = owner_ask::read(&bed.journal).unwrap().into_values();
    asks.filter(|ask| ask.cause.as_deref() == Some(DETECT_CAUSE))
        .flat_map(|ask| ask.experiences)
        .map(|one| one.experience_id)
        .collect()
}

#[test]
fn an_experience_holds_the_joined_activity_once() {
    for earlier in [false, true] {
        for (facet, holds) in [
            ("work", vec![FIRST, SECOND]),
            ("home", vec![FIRST, SECOND]),
            ("home", vec![SECOND]),
            ("work", vec![FIRST]),
        ] {
            let case = format!("{facet} {holds:?} {earlier}");
            let bed = two_activities();
            let was = create(&bed, facet, &holds);

            let joined = fill_the_gap(&bed, earlier);
            bed.settle(at(11, 10));

            assert_eq!(bed.records(DAY).len(), 1, "{case}");
            let row = now(&bed, &was);
            assert_eq!(held(&row), [joined], "{case}");
            let shown = hydrate_experience(&bed.journal, row.clone(), None)
                .hydrated
                .activities;
            assert!(!shown[0].missing, "{case}");
            if holds == [joined] {
                // It only grew, and nothing about the experience changed.
                assert_eq!(row, was, "{case}");
                continue;
            }
            assert_eq!(
                (&row.started_at, &row.ended_at),
                (&shown[0].started_at, &shown[0].ended_at)
            );
            assert_eq!(asked(&bed), [was.id.as_str()], "{case}");
            // Nothing here was the owner's doing.
            assert_eq!(row.owner_holds, was.owner_holds, "{case}");
            assert_eq!(row.membership_source, was.membership_source, "{case}");
            assert_eq!(row.edits, was.edits, "{case}");
        }
    }
}

#[test]
fn a_muted_experience_follows_and_isnt_written_again() {
    let bed = two_activities();
    let was = create(&bed, "work", &[SECOND]);
    let journal = &bed.journal;
    set_experience_hidden(
        journal,
        "work",
        DAY,
        &was.id,
        true,
        "owner:web",
        None,
        CREATED,
    )
    .unwrap();

    let joined = fill_the_gap(&bed, true);
    bed.settle(at(11, 10));

    assert_eq!(held(&now(&bed, &was)), [joined]);
    assert!(asked(&bed).is_empty());
}

#[test]
fn an_experience_isnt_given_what_the_owner_took_out_of_it() {
    for earlier in [false, true] {
        let bed = two_activities();
        let was = create(&bed, "work", &[FIRST, SECOND]);
        let change = ExperienceActivitiesMutation {
            remove: vec![act(SECOND)],
            ..Default::default()
        };
        let journal = &bed.journal;
        mutate_experience_activities(journal, "work", DAY, &was.id, change, "owner:web", CREATED)
            .unwrap();

        let joined = fill_the_gap(&bed, earlier);
        bed.settle(at(11, 10));

        // Detection offers it whatever the owner took out.
        let (from, to) = ("2026-08-13T09:00:00", "2026-08-13T09:40:00");
        let found = vec![act(joined)];
        upsert_detected_experience(
            journal, "work", DAY, None, "Work", None, found, from, to, CREATED,
        )
        .unwrap();

        let row = now(&bed, &was);
        assert_eq!(held(&row), [FIRST], "{earlier}");
        // One it holds is never one it may not hold.
        let out = row.owner_holds.excludes_activity("work", &act(joined));
        assert_eq!(out, earlier);
        assert!(asked(&bed).is_empty(), "{earlier}");
    }
}

/// The owner's title, which one of the smaller activities had.
fn name_the_second(bed: &Bed) {
    let title = Map::from_iter([("title".to_owned(), Value::from("The later half"))]);
    solstone_core_facets::update_activity_record(
        &bed.journal,
        "work",
        DAY,
        SECOND,
        &title,
        "owner:update",
        "",
        CREATED,
    )
    .unwrap()
    .unwrap();
}

/// `stop` keeps the join from finishing, and its result ends that.
fn a_join_finishes_on_the_next_check(stop: impl Fn(&Bed) -> Box<dyn Fn()>, saved: bool) {
    for earlier in [false, true] {
        let bed = two_activities();
        let was = create(&bed, "home", &[SECOND]);
        name_the_second(&bed);
        let joined = fill_the_gap(&bed, earlier);
        let go_on = stop(&bed);

        assert!(check(&bed, at(11, 10)).is_err());

        // What the experience names is there, whichever it is.
        let row = now(&bed, &was);
        assert_eq!(
            held(&row),
            [if saved { joined } else { SECOND }],
            "{earlier}"
        );
        let shown = hydrate_experience(&bed.journal, row, None)
            .hydrated
            .activities;
        assert!(!shown[0].missing, "{earlier}");
        assert!(crate::settle::holds_day(&bed.journal, DAY));

        go_on();
        check(&bed, at(11, 20)).unwrap();

        let [(id, _)] = bed.records(DAY).try_into().expect("one activity");
        assert_eq!(id, joined);
        assert_eq!(held(&now(&bed, &was)), [joined]);
        assert_eq!(asked(&bed), [was.id.as_str()], "{earlier}");
        let whole = solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, joined);
        let whole = whole.unwrap().unwrap();
        assert_eq!(whole["title"], "The later half");
        let edits = whole["edits"].as_array().unwrap().iter();
        assert_eq!(
            edits.filter(|edit| edit["carried_from"] == SECOND).count(),
            1
        );
    }
}

#[test]
fn a_join_that_couldnt_ask_for_an_experience_is_finished_by_the_next_check() {
    a_join_finishes_on_the_next_check(
        |bed| {
            let asks = bed.journal.join(artifact(ArtifactId::OwnerAsks).path);
            fs::create_dir_all(&asks).unwrap();
            Box::new(move || fs::remove_dir(&asks).unwrap())
        },
        true,
    );
}

#[cfg(unix)]
#[test]
fn a_join_that_couldnt_save_an_experience_is_finished_by_the_next_check() {
    use std::os::unix::fs::PermissionsExt;

    let probe = tempdir().unwrap();
    fs::set_permissions(probe.path(), fs::Permissions::from_mode(0o500)).unwrap();
    if fs::write(probe.path().join("probe"), b"").is_ok() {
        // Root writes anywhere.
        return;
    }
    a_join_finishes_on_the_next_check(
        |bed| {
            let days = bed.journal.join("facets").join("home").join("experiences");
            let allow =
                |mode| fs::set_permissions(&days, fs::Permissions::from_mode(mode)).unwrap();
            allow(0o500);
            let days = days.clone();
            Box::new(move || {
                fs::set_permissions(&days, fs::Permissions::from_mode(0o700)).unwrap();
            })
        },
        false,
    );
}

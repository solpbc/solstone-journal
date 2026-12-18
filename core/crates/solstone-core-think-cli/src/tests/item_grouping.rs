// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An item from a syncing source is one activity, whichever path writes it.

use super::*;

const DAY: &str = "20260813";
const NOW: i64 = 1_786_615_200_000;

/// A UTC journal with one facet and two screenshots a minute apart on a
/// syncing `screenshots` stream, both thought, neither holding an activity.
fn shots() -> (tempfile::TempDir, tempfile::TempDir, context::ThinkContext) {
    let journal = tempdir().unwrap();
    let roots = tempdir().unwrap();
    fs::create_dir_all(journal.path().join("config")).unwrap();
    fs::write(
        journal.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"UTC"},"providers":{"active":{"provider":"openai","model":"test-model"}}}"#,
    )
    .unwrap();
    fs::create_dir_all(journal.path().join("streams")).unwrap();
    fs::write(
        journal.path().join("streams/shots.json"),
        r#"{"name":"shots","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"source":"screenshots","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
    )
    .unwrap();
    solstone_core_facets::create_facet(journal.path(), "work", "work", "", "", "", None).unwrap();
    let (talent_root, apps_root) = talent_roots(roots.path(), &[]);
    let (context, _recorder) = recorder_context(journal.path(), DAY, NOW);
    let sense = serde_json::json!({"density":"active","content_type":"work","activity_summary":"work",
        "facets":[{"facet":"work","level":"high","activity":"work"}]});
    for key in ["100000_1", "100100_1"] {
        let dir = journal
            .path()
            .join("chronicle")
            .join(DAY)
            .join("shots")
            .join(key);
        fs::create_dir_all(dir.join("talents")).unwrap();
        fs::write(dir.join("screenshot_screen.png"), b"png").unwrap();
        fs::write(dir.join("talents/sense.json"), sense.to_string()).unwrap();
    }
    (
        journal,
        roots,
        context.with_talent_roots(talent_root, apps_root),
    )
}

fn later(context: &context::ThinkContext, now_ms: i64) -> context::ThinkContext {
    let mut next = context.clone();
    next.now_ms = now_ms;
    next.with_event_clock(Arc::new(move || now_ms))
}

fn rows(context: &context::ThinkContext) -> Vec<Vec<String>> {
    let mut rows = solstone_core_facets::load_activity_records(&context.journal, "work", DAY, true)
        .unwrap()
        .into_iter()
        .map(|record| {
            record["segments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|segment| segment.as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

fn fill_in(context: &context::ThinkContext) {
    let week_on = later(context, NOW + 7 * 86_400_000);
    segment::ensure_historical_day_activities(&week_on, &mut test_log(&week_on, "daily"), 1, true)
        .unwrap();
}

/// The settle rebuild as of `now_ms`: what writes a syncing stream's items
/// for today, yesterday and any day waiting on it.
fn settle(context: &context::ThinkContext, now_ms: i64) {
    let then = later(context, now_ms);
    crate::settle::run(
        &then,
        &mut test_log(&then, "settle"),
        Some("shots"),
        1,
        true,
    )
    .unwrap();
}

fn activities_file(context: &context::ThinkContext) -> std::path::PathBuf {
    context
        .journal
        .join("facets/work/activities")
        .join(format!("{DAY}.jsonl"))
}

#[test]
fn an_item_is_one_activity_whether_it_settles_or_is_filled_in_later() {
    let (_journal, _roots, context) = shots();
    settle(&context, NOW + 86_400_000);
    assert_eq!(rows(&context), [vec!["100000_1"], vec!["100100_1"]]);
    // The fill-in replays only segments no row holds, so it adds nothing here.
    fill_in(&context);
    assert_eq!(rows(&context), [vec!["100000_1"], vec!["100100_1"]]);

    // The same evidence reaching the fill-in first: settle, reading the day
    // after it, groups the items the same way and leaves the file as it is.
    let (_journal, _roots, context) = shots();
    fill_in(&context);
    assert_eq!(rows(&context), [vec!["100000_1"], vec!["100100_1"]]);
    let written = fs::read(activities_file(&context)).unwrap();
    settle(&context, NOW + 86_400_000);
    assert_eq!(fs::read(activities_file(&context)).unwrap(), written);
}

#[test]
fn an_activity_an_older_version_made_of_two_items_stays_as_written() {
    for age_days in [1, 10] {
        let (_journal, _roots, context) = shots();
        fill_in(&context);
        // What the older grouping wrote: one activity over both screenshots.
        let path = activities_file(&context);
        let text = fs::read_to_string(&path).unwrap();
        let mut merged: serde_json::Value =
            serde_json::from_str(text.lines().next().unwrap()).unwrap();
        merged["segments"] = serde_json::json!(["100000_1", "100100_1"]);
        fs::write(&path, format!("{merged}\n")).unwrap();
        let written = fs::read(&path).unwrap();

        let then = later(&context, NOW + age_days * 86_400_000);
        crate::settle::note(&then, "shots", &[DAY]).unwrap();
        settle(&context, NOW + age_days * 86_400_000);
        assert_eq!(fs::read(&path).unwrap(), written, "age {age_days}");
        assert_eq!(rows(&context), [vec!["100000_1", "100100_1"]]);
    }
}

#[test]
fn filling_in_one_day_leaves_reading_all_of_history_to_the_end_of_the_walk() {
    let (_journal, _roots, context) = shots();
    let before = segment::SPAN_READS.with(|reads| reads.get());
    fill_in(&context);
    assert_eq!(rows(&context), [vec!["100000_1"], vec!["100100_1"]]);
    // The day's own activities are written; what history as a whole earns is
    // not read here, and nothing says it was.
    assert_eq!(segment::SPAN_READS.with(|reads| reads.get()), before);
    assert!(
        !context
            .journal
            .join("awareness/backfill_span_state.json")
            .exists()
    );
}

#[test]
#[cfg(feature = "glow-dev")]
fn glow_siblings_settle_together_without_absorbing_the_next_send_or_ordinary_input() {
    for refresh_first in [false, true] {
        check_glow_grouping(refresh_first, false);
        check_glow_grouping(refresh_first, true);
    }
}

#[cfg(feature = "glow-dev")]
fn check_glow_grouping(refresh_first: bool, weak_edges: bool) {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    let (_journal, _roots, context) = shots();
    solstone_core_facets::create_facet(&context.journal, "personal", "personal", "", "", "", None)
        .unwrap();
    let root = context.journal.join("chronicle").join(DAY).join("shots");
    let receipts = context.journal.join("config/glow/received");
    fs::create_dir_all(&receipts).unwrap();
    let session = "00000000-0000-4000-8000-000000000030";
    for (i, key) in ["095700_1", "095800_1", "095900_1", "100000_1"]
        .iter()
        .enumerate()
    {
        let dir = root.join(key);
        fs::create_dir_all(dir.join("talents")).unwrap();
        let id = format!("00000000-0000-4000-8000-{i:012}");
        let mut manifest = json!({"id":id,"owner":true,"source":"glow","duration_ms":1000,"opened_at":format!("2026-08-13T{}:{}:00.000+00:00",&key[..2],&key[2..4]),"text":"work","text_at_ms":1000,"typing_ms":[[0,1000]],"media":[]});
        if i < 3 {
            manifest["session_id"] = json!(session);
        }
        let bytes = manifest.to_string();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        fs::write(dir.join("glow.json"), &bytes).unwrap();
        fs::write(
            receipts.join(id),
            json!({"done":true,"day":DAY,"stream":"shots","key":key,"cid":"test"}).to_string(),
        )
        .unwrap();
        fs::write(dir.join("events.jsonl"),json!({"record_type":"device_ingest","source":"glow","day":DAY,"stream":"shots","segment":key,"cid":"test","files":[{"written":"glow.json","size":bytes.len(),"sha256":digest}]}).to_string()).unwrap();
        let facet = if i == 0 { "personal" } else { "work" };
        let level = if weak_edges && matches!(i, 0 | 2) {
            "low"
        } else {
            "high"
        };
        let sense = json!({"density":"active","content_type":(["planning","writing","work","work"][i]),"activity_summary":key,"entities":[{"name":key}],"facets":[{"facet":facet,"level":level,"activity":key}]});
        fs::write(dir.join("talents/sense.json"), sense.to_string()).unwrap();
        assert!(solstone_core_segment::glow::load(&dir).is_some());
    }
    let first = root.join("095700_1");
    let away = context.journal.join("away");
    fs::rename(&first, &away).unwrap();
    if refresh_first {
        let keys = ["095800_1", "095900_1", "100000_1", "100100_1"]
            .map(|key| (key.to_owned(), Some("shots".to_owned())));
        segment::replay_activity_state(
            &context,
            &mut test_log(&context, "refresh"),
            &keys,
            true,
            1,
            true,
            false,
        )
        .unwrap();
    } else {
        settle(&context, NOW + 86_400_000);
    }
    assert_eq!(
        rows(&context),
        [
            vec!["095800_1", "095900_1"],
            vec!["100000_1"],
            vec!["100100_1"]
        ]
    );
    fs::rename(&away, &first).unwrap();
    let then = later(&context, NOW + 86_500_000);
    crate::settle::note(&then, "shots", &[DAY]).unwrap();
    settle(&context, then.now_ms);
    assert!(
        solstone_core_facets::load_activity_records(&context.journal, "personal", DAY, true)
            .unwrap()
            .is_empty()
    );
    let expected = [
        vec!["095700_1", "095800_1", "095900_1"],
        vec!["100000_1"],
        vec!["100100_1"],
    ];
    assert_eq!(rows(&context), expected);
    fill_in(&context);
    assert_eq!(rows(&context), expected);

    let keys = expected
        .iter()
        .flatten()
        .map(|key| (key.to_string(), Some("shots".to_owned())))
        .collect::<Vec<_>>();
    segment::replay_activity_state(
        &then,
        &mut test_log(&then, "refresh"),
        &keys,
        true,
        1,
        true,
        false,
    )
    .unwrap();
    assert_eq!(rows(&context), expected);
    assert!(
        solstone_core_facets::load_activity_records(&context.journal, "personal", DAY, true)
            .unwrap()
            .is_empty()
    );

    use solstone_core_system::activity_state::{Rederived, rederive, rederive_with};
    let record = solstone_core_facets::load_activity_records(&context.journal, "work", DAY, true)
        .unwrap()
        .into_iter()
        .find(|r| r["segments"].as_array().unwrap().len() == 3)
        .unwrap();
    // The opening segment supplies the type. Removing it must leave the
    // surviving siblings in the established activity without its evidence.
    fs::rename(&first, &away).unwrap();
    let Rederived::Changed(narrow) = rederive(&context.journal, DAY, &record) else {
        panic!("lost siblings");
    };
    assert_eq!(narrow["segments"], json!(["095800_1", "095900_1"]));
    assert_eq!(narrow["description"], "095900_1");
    fs::rename(&away, &first).unwrap();
    let Rederived::Changed(restored) = rederive_with(&context.journal, DAY, &record, true) else {
        panic!("lost restored session");
    };
    assert_eq!(restored["segments"], record["segments"]);
    if weak_edges {
        assert_eq!(restored["active_entities"], record["segments"]);
        let middle = root.join("095800_1");
        fs::rename(&middle, &away).unwrap();
        assert!(matches!(
            rederive(&context.journal, DAY, &record),
            Rederived::Removed
        ));
        // A different, legacy facet can keep the published row alive even
        // without an ID. An undeclared name cannot.
        let declaration = context.journal.join("facets/personal/facet.json");
        fs::write(&declaration, "{}").unwrap();
        let path = first.join("talents/sense.json");
        let original = fs::read(&path).unwrap();
        let mut sense: serde_json::Value = serde_json::from_slice(&original).unwrap();
        sense["facets"][0]["level"] = json!("high");
        fs::write(&path, sense.to_string()).unwrap();
        assert!(
            matches!(rederive(&context.journal, DAY, &record),Rederived::Changed(row) if row["facet"]=="work")
        );
        sense["facets"][0]["facet"] = json!("undeclared");
        fs::write(&path, sense.to_string()).unwrap();
        assert!(matches!(
            rederive(&context.journal, DAY, &record),
            Rederived::Removed
        ));
        // A renamed destination can be temporarily unreadable. Narrow
        // membership and withhold old evidence until it can be resolved.
        let successor = "11111111-1111-4111-8111-111111111111";
        fs::write(
            context.journal.join("facets/retired.json"),
            json!({"names":{"previous":{"state":"renamed","successor":successor}}}).to_string(),
        )
        .unwrap();
        sense["facets"][0]["facet"] = json!("previous");
        fs::write(&path, sense.to_string()).unwrap();
        fs::remove_file(&declaration).unwrap();
        fs::create_dir(&declaration).unwrap();
        let Rederived::Changed(held) = rederive(&context.journal, DAY, &record) else {
            panic!("unreadable successor must not delete an activity");
        };
        assert_eq!(held["segments"], json!(["095700_1", "095900_1"]));
        assert_eq!(held["active_entities"], json!([]));
        fs::remove_dir(&declaration).unwrap();
        fs::write(&declaration, json!({"id":successor}).to_string()).unwrap();
        assert!(
            matches!(rederive(&context.journal, DAY, &record),Rederived::Changed(row) if row["active_entities"] == held["segments"])
        );
        fs::write(&path, original).unwrap();
        fs::rename(&away, &middle).unwrap();
        assert!(
            matches!(rederive_with(&context.journal,DAY,&record,true),Rederived::Changed(row) if row["segments"]==record["segments"])
        );
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

//! Calendar notes as an agent connection sees them: both kinds of hit from
//! search, each fetchable and each a place the search cursor can stand.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[cfg(unix)]
use crate::dispatch::DispatchError;
use crate::dispatch::{DispatchPrincipal, run_mcp_probe};
use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
#[cfg(unix)]
use crate::tools::ToolError;

const CONNECTION: &str = "bearer:calendar-test";
const FACET: &str = "123e4567-e89b-42d3-a456-426614174000";
const GOLDEN: &str = include_str!("../../../fixtures/calendar_notes/golden.jsonl");
const DAY: &str = "20261027";

fn golden(index: usize) -> &'static str {
    GOLDEN.lines().nth(index).unwrap()
}

fn journal() -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix("solstone-mcp-calendar-")
        .tempdir_in(crate::test_scratch())
        .unwrap();
    let root = journal.path();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        json!({"identity": {"timezone": "America/Denver"}}).to_string(),
    )
    .unwrap();
    let facet = root.join("facets/work");
    fs::create_dir_all(&facet).unwrap();
    fs::write(
        facet.join("facet.json"),
        json!({"id": FACET, "title": "Work", "description": "work"}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(root.join("streams")).unwrap();
    fs::write(
        root.join("streams/phone_calendar.json"),
        json!({
            "name": "phone_calendar", "kind": "observer", "host": null, "platform": null,
            "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
            "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "source": "calendar",
        })
        .to_string(),
    )
    .unwrap();
    journal
}

fn grant(journal: &Path, scope: ReadScope) {
    PermissionStore::open(journal)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: vec!["calendar".to_owned(), "transcripts".to_owned()],
                scope,
            },
        )
        .unwrap();
}

fn calendar_file(journal: &Path, day: &str, segment: &str, lines: &[&str]) {
    let dir = journal
        .join("chronicle")
        .join(day)
        .join("phone_calendar")
        .join(segment);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("stream.json"),
        r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
    )
    .unwrap();
    let mut bytes = lines.join("\n").into_bytes();
    bytes.push(b'\n');
    fs::write(
        dir.join(format!("calendar_{:x}.jsonl", Sha256::digest(&bytes))),
        bytes,
    )
    .unwrap();
}

/// Ordinary capture on a day: a summary in the work facet.
fn capture(journal: &Path, day: &str, segment: &str, text: &str) {
    let dir = journal
        .join("chronicle")
        .join(day)
        .join("desk")
        .join(segment);
    fs::create_dir_all(dir.join("talents")).unwrap();
    fs::write(dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    fs::write(dir.join("talents/audio.md"), format!("{text}\n")).unwrap();
}

fn index(journal: &Path) {
    let report = solstone_core_indexer_store::scan::scan_journal(journal, true).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
}

fn search(journal: &Path, arguments: Value) -> Value {
    run_mcp_probe(journal, CONNECTION, "search", &arguments).unwrap()
}

/// Page through a day's search with `limit: 1`, by the cursor alone.
fn every_page(journal: &Path, day: &str) -> Vec<Value> {
    let mut results = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..50 {
        let mut arguments = json!({"query": "", "day": day, "limit": 1});
        if let Some(cursor) = &cursor {
            arguments["cursor"] = json!(cursor);
        }
        let page = search(journal, arguments);
        results.extend(page["results"].as_array().unwrap().iter().cloned());
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_owned()),
            None => return results,
        }
    }
    panic!("paging did not end");
}

fn calendar_results(results: &[Value]) -> Vec<(String, String)> {
    let mut found = results
        .iter()
        .filter(|result| result.get("calendar").is_some())
        .map(|result| {
            let title = ["design review", "Halloween", "standup"]
                .into_iter()
                .find(|title| result["snippet"].as_str().unwrap().contains(title))
                .unwrap_or("other");
            (
                result["calendar"]["version"].as_str().unwrap().to_owned(),
                title.to_owned(),
            )
        })
        .collect::<Vec<_>>();
    found.sort();
    found
}

#[test]
fn paging_a_busy_day_by_cursor_returns_each_calendar_hit_once() {
    let journal = journal();
    let root = journal.path();
    grant(root, ReadScope::WholeJournal);
    // A meeting booked and held the same day, and a second event from the
    // same file that happens on another day.
    let booked = golden(0).replace("2026-10-19T09:42:00-06:00", "2026-10-27T06:41:00-06:00");
    let other = golden(2).replace("2026-10-20T16:31:00-06:00", "2026-10-27T06:42:00-06:00");
    calendar_file(root, DAY, "064000_300", &[&booked, &other]);
    for (segment, text) in [
        ("080000_300", "planning the quarterly roadmap"),
        ("090000_300", "reviewing the budget sheet"),
        ("100000_300", "drafting the launch post"),
    ] {
        capture(root, DAY, segment, text);
    }
    index(root);
    let results = every_page(root, "2026-10-27");
    assert!(results.len() >= 6, "{results:?}");
    assert_eq!(
        calendar_results(&results),
        [
            ("latest".to_owned(), "design review".to_owned()),
            ("recorded".to_owned(), "Halloween".to_owned()),
            ("recorded".to_owned(), "design review".to_owned()),
        ]
    );
    // Each hit says when its version was recorded.
    let times = results
        .iter()
        .filter_map(|result| result["calendar"]["changed_at"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        times,
        ["2026-10-27T06:41:00-06:00", "2026-10-27T06:42:00-06:00"].into()
    );
    // The second event is listed on the day it happens, not here.
    let halloween = every_page(root, "20261031");
    assert_eq!(
        calendar_results(&halloween),
        [("latest".to_owned(), "Halloween".to_owned())]
    );
}

#[test]
fn a_whole_journal_connection_fetches_both_hits_and_a_facet_connection_sees_neither() {
    let journal = journal();
    let root = journal.path();
    calendar_file(root, "20261019", "094000_300", &[golden(0)]);
    capture(root, DAY, "080000_300", "design notes for the review");
    capture(root, "20261019", "080000_300", "a quiet morning");
    index(root);
    grant(root, ReadScope::WholeJournal);
    for (day, version) in [(DAY, "latest"), ("20261019", "recorded")] {
        let page = search(root, json!({"query": "", "day": day, "limit": 10}));
        let hit = page["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|result| result.get("calendar").is_some())
            .unwrap_or_else(|| panic!("calendar hit on {day}: {page}"));
        assert_eq!(hit["calendar"]["version"], version);
        assert_eq!(hit["calendar"]["changed_at"], "2026-10-19T09:42:00-06:00");
        assert_eq!(hit["date"], day);
        assert!(page["coverage"].get("outside_facets").is_none(), "{page}");
        let fetch = || {
            crate::dispatch::dispatch_authenticated_tool_call(
                root,
                DispatchPrincipal {
                    connection: CONNECTION,
                    agent_identity: CONNECTION,
                },
                crate::jsonrpc::ToolName::Fetch,
                Some(&json!({"reference": hit["reference"]})),
                jiff::Timestamp::now(),
            )
            .map(|output| output.value)
        };
        let fetched = fetch().unwrap();
        assert!(fetched["text"].as_str().unwrap().contains("design review"));
        // No list of recordings holds a calendar note, but a search finds it,
        // so one that can't be opened isn't "not found".
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |mode| {
                let notes = root.join("chronicle/20261019/phone_calendar");
                fs::set_permissions(notes, fs::Permissions::from_mode(mode)).unwrap();
            };
            mode(0o000);
            let locked = fetch();
            mode(0o755);
            assert!(
                matches!(locked, Err(DispatchError::Tool(ToolError::FileUnreadable))),
                "{locked:?}"
            );
        }
    }
    grant(
        root,
        ReadScope::Facets {
            ids: vec![FACET.to_owned()],
        },
    );
    for day in [DAY, "20261019"] {
        let page = search(root, json!({"query": "", "day": day, "limit": 10}));
        let results = page["results"].as_array().unwrap();
        assert!(
            !results.is_empty(),
            "the facet's own content is still found"
        );
        assert!(
            results
                .iter()
                .all(|result| result.get("calendar").is_none()),
            "{page}"
        );
        assert!(
            page["coverage"]["outside_facets"]
                .as_str()
                .is_some_and(|note| note.contains("Calendar events")),
            "the boundary is named, not left to read as an empty day: {page}"
        );
    }
}

#[test]
fn a_note_with_long_notes_is_found_fetched_and_anchors_a_cursor() {
    let journal = journal();
    let root = journal.path();
    grant(root, ReadScope::WholeJournal);
    let long = "the agenda runs long ".repeat(6_000);
    let line = golden(0)
        .replace("2026-10-19T09:42:00-06:00", "2026-10-27T06:41:00-06:00")
        .replace(
            r#""notes":"bring the mocks""#,
            &format!(r#""notes":"{long}""#),
        );
    calendar_file(root, DAY, "064000_300", &[&line]);
    capture(root, DAY, "080000_300", "planning the quarterly roadmap");
    capture(root, DAY, "090000_300", "reviewing the budget sheet");
    index(root);
    let results = every_page(root, DAY);
    let calendar = results
        .iter()
        .filter(|result| result.get("calendar").is_some())
        .collect::<Vec<_>>();
    assert_eq!(calendar.len(), 2, "{results:?}");
    // Every hit anchored the next page, and every hit can be read back.
    assert!(results.len() >= 4);
    for hit in calendar {
        let fetched = run_mcp_probe(
            root,
            CONNECTION,
            "fetch",
            &json!({"reference": hit["reference"]}),
        )
        .unwrap();
        let text = fetched["text"].as_str().unwrap();
        assert!(text.contains("the agenda runs long"));
        assert!(text.len() < long.len());
    }
}

#[test]
fn calendar_segments_are_not_listed_as_transcripts_of_the_day() {
    let journal = journal();
    let root = journal.path();
    grant(root, ReadScope::WholeJournal);
    calendar_file(root, "20261019", "094000_300", &[golden(0)]);
    capture(root, "20261019", "100000_300", "a working session");
    fs::write(
        root.join("chronicle/20261019/desk/100000_300/audio.jsonl"),
        concat!(
            "{\"source\":\"recording\"}\n",
            "{\"start\":\"00:00:02\",\"text\":\"spoken words\"}\n",
        ),
    )
    .unwrap();
    index(root);
    let listed = run_mcp_probe(
        root,
        CONNECTION,
        "list_transcripts",
        &json!({"day": "20261019"}),
    )
    .unwrap();
    let transcripts = listed["transcripts"].as_array().unwrap();
    // The capture is listed; the calendar segment is not.
    let times = transcripts
        .iter()
        .map(|transcript| transcript["time"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(times, ["10:00-10:05"], "{listed}");
}

fn grant_categories(journal: &Path, categories: &[&str], scope: ReadScope) {
    PermissionStore::open(journal)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: categories
                    .iter()
                    .map(|category| (*category).to_owned())
                    .collect(),
                scope,
            },
        )
        .unwrap();
}

fn scheduled_beside_activities(journal: &Path) -> Vec<Value> {
    let listed =
        run_mcp_probe(journal, CONNECTION, "list_activities", &json!({"day": DAY})).unwrap();
    listed["activities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|activity| activity.get("scheduled").cloned().unwrap_or(Value::Null))
        .collect()
}

#[test]
fn an_activity_lists_the_meeting_it_ran_during_only_to_a_connection_that_reads_the_calendar() {
    let journal = journal();
    let root = journal.path();
    // Golden line 0: "design review", 10:00–11:00 Denver, organized by Alex.
    calendar_file(root, "20261019", "094000_300", &[golden(0)]);
    let alex = root.join("entities/alex_rivera");
    fs::create_dir_all(&alex).unwrap();
    fs::write(
        alex.join("entity.json"),
        json!({"id": "alex_rivera", "name": "Alex Rivera", "type": "Person", "emails": ["alex@example.com"]})
            .to_string(),
    )
    .unwrap();
    fs::create_dir_all(root.join("facets/work/activities")).unwrap();
    let during = json!({"id": "meeting_100200_300", "activity": "meeting", "segments": ["100200_1800", "103200_540"], "description": "talked through the mocks", "created_at": 1});
    let after = json!({"id": "coding_120000_300", "activity": "coding", "segments": ["120000_1800"], "description": "wrote code", "created_at": 2});
    fs::write(
        root.join(format!("facets/work/activities/{DAY}.jsonl")),
        format!("{during}\n{after}\n"),
    )
    .unwrap();
    index(root);

    grant_categories(
        root,
        &["facets", "calendar", "entities"],
        ReadScope::WholeJournal,
    );
    assert_eq!(
        scheduled_beside_activities(root),
        [
            json!([{"title": "design review", "start": "10:00", "end": "11:00", "people": ["Alex Rivera"]}]),
            Value::Null,
        ]
    );
    // Without the people grant, the meeting comes without names.
    grant_categories(root, &["facets", "calendar"], ReadScope::WholeJournal);
    assert_eq!(
        scheduled_beside_activities(root),
        [
            json!([{"title": "design review", "start": "10:00", "end": "11:00"}]),
            Value::Null,
        ]
    );

    // The calendar belongs to no facet, and without calendar permission a connection
    // doesn't read it at all.
    grant_categories(
        root,
        &["facets", "calendar"],
        ReadScope::Facets {
            ids: vec![FACET.to_owned()],
        },
    );
    assert_eq!(
        scheduled_beside_activities(root),
        [Value::Null, Value::Null]
    );
    grant_categories(root, &["facets", "transcripts"], ReadScope::WholeJournal);
    assert_eq!(
        scheduled_beside_activities(root),
        [Value::Null, Value::Null]
    );
}

fn place_beside_activities(journal: &Path) -> Vec<Value> {
    let listed =
        run_mcp_probe(journal, CONNECTION, "list_activities", &json!({"day": DAY})).unwrap();
    listed["activities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|activity| activity.get("place").cloned().unwrap_or(Value::Null))
        .collect()
}

#[test]
fn an_activity_says_where_a_device_was_only_to_a_connection_that_reads_the_whole_journal() {
    let journal = journal();
    let root = journal.path();
    // A visit the phone reported near Denver, 10:00–11:00 Denver time.
    let segment = root.join(format!("chronicle/{DAY}/phone_mobile-segment/100000_300"));
    fs::create_dir_all(&segment).unwrap();
    fs::write(
        segment.join("location.jsonl"),
        concat!(
            r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#,
            "\n",
            r#"{"arrival":"2026-10-27T16:00:00Z","departure":"2026-10-27T17:00:00Z","h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#,
            "\n"
        ),
    )
    .unwrap();
    solstone_core_location::reconcile_journal(
        root,
        &mut solstone_core_location::Reconciler::default(),
    )
    .unwrap();
    fs::create_dir_all(root.join("facets/work/activities")).unwrap();
    let during = json!({"id": "meeting_100200_300", "activity": "meeting", "segments": ["100200_1800"], "description": "talked through the mocks", "created_at": 1});
    let after = json!({"id": "coding_120000_300", "activity": "coding", "segments": ["120000_1800"], "description": "wrote code", "created_at": 2});
    fs::write(
        root.join(format!("facets/work/activities/{DAY}.jsonl")),
        format!("{during}\n{after}\n"),
    )
    .unwrap();
    index(root);

    grant_categories(root, &["facets", "places"], ReadScope::WholeJournal);
    let places = place_beside_activities(root);
    let words = places[0]["words"].as_str().unwrap();
    assert!(words.starts_with("near Denver"), "{places:?}");
    assert!(
        places[0]["device"]
            .as_str()
            .is_some_and(|device| !device.is_empty())
    );
    assert!(
        !words.contains("39.75") && !words.contains("105.0"),
        "{words}"
    );
    assert_eq!(places[1], Value::Null, "nothing covers 12:00");

    // A day's location belongs to no facet, and without places permission a
    // connection doesn't read it at all.
    grant_categories(
        root,
        &["facets", "places"],
        ReadScope::Facets {
            ids: vec![FACET.to_owned()],
        },
    );
    assert_eq!(place_beside_activities(root), [Value::Null, Value::Null]);
    grant_categories(root, &["facets", "transcripts"], ReadScope::WholeJournal);
    assert_eq!(place_beside_activities(root), [Value::Null, Value::Null]);
}

#[test]
fn calendar_links_and_version_changed_to_filters_on_search_and_fetch() {
    let journal = journal();
    let root = journal.path();
    calendar_file(root, "20261019", "094000_300", &[golden(0)]);
    calendar_file(root, "20261020", "163000_300", &[golden(1), golden(2)]);
    capture(root, DAY, "080000_300", "design notes for the review");
    index(root);

    grant(root, ReadScope::WholeJournal);

    // 1. C1: Every calendar hit from kind=["calendar"] and unfiltered search carries a Place::Day link,
    //    and both single fetch and batch fetch carry the exact same link.
    let cal_only = search(
        root,
        json!({"query": "design", "kind": ["calendar"], "limit": 10}),
    );
    let hits = cal_only["results"].as_array().unwrap();
    assert_eq!(hits.len(), 2, "{cal_only}");
    let mut refs = Vec::new();
    for hit in hits {
        let link = hit["link"]
            .as_str()
            .unwrap_or_else(|| panic!("calendar search hit missing link: {hit}"));
        let sealed = link.strip_prefix("https://go.solstone.app/j#").unwrap();
        assert_eq!(
            solstone_core_journal_link::open(root, sealed).unwrap(),
            solstone_core_journal_link::Place::Day {
                day: hit["date"].as_str().unwrap().to_owned(),
            }
        );
        let fetched = run_mcp_probe(
            root,
            CONNECTION,
            "fetch",
            &json!({"reference": hit["reference"]}),
        )
        .unwrap();
        assert_eq!(fetched["link"].as_str(), Some(link), "{fetched}");
        refs.push(hit["reference"].clone());
    }
    let batched = run_mcp_probe(root, CONNECTION, "fetch", &json!({"references": refs})).unwrap();
    let batch_items = batched["items"].as_array().unwrap();
    assert_eq!(batch_items.len(), 2, "{batched}");
    for (item, hit) in batch_items.iter().zip(hits.iter()) {
        assert_eq!(item["result"]["link"], hit["link"], "{item}");
    }

    let unfiltered = search(root, json!({"query": "design", "limit": 10}));
    let unfiltered_cal: Vec<_> = unfiltered["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit.get("calendar").is_some())
        .collect();
    assert_eq!(unfiltered_cal.len(), 2, "{unfiltered}");
    for hit in unfiltered_cal {
        assert!(
            hit["link"]
                .as_str()
                .is_some_and(|l| l.starts_with("https://go.solstone.app/j#")),
            "{hit}"
        );
    }

    // 2. C2: calendar_version="latest" deduplicates to latest only (works with blank query too).
    let latest_only = search(
        root,
        json!({"calendar_version": "latest", "day_from": "20261001", "day_to": "20261130", "limit": 10}),
    );
    let latest_hits = latest_only["results"].as_array().unwrap();
    assert_eq!(latest_hits.len(), 3, "{latest_only}");
    assert!(
        latest_hits
            .iter()
            .all(|h| h["calendar"]["version"] == "latest" && h["link"].is_string()),
        "{latest_only}"
    );

    // calendar_version="recorded" returns only recorded-day change notes.
    let recorded_only = search(
        root,
        json!({"calendar_version": "recorded", "day_from": "20261001", "day_to": "20261130", "limit": 10}),
    );
    let recorded_hits = recorded_only["results"].as_array().unwrap();
    assert_eq!(recorded_hits.len(), 3, "{recorded_only}");
    assert!(
        recorded_hits
            .iter()
            .all(|h| h["calendar"]["version"] == "recorded" && h["link"].is_string()),
        "{recorded_only}"
    );

    // calendar_changed_to filters inclusively by changed_at date (both YYYY-MM-DD and YYYYMMDD).
    let cutoff = search(
        root,
        json!({
            "calendar_version": "latest",
            "calendar_changed_to": "2026-10-19",
            "day_from": "20261001",
            "day_to": "20261130",
            "limit": 10
        }),
    );
    let cutoff_hits = cutoff["results"].as_array().unwrap();
    assert_eq!(cutoff_hits.len(), 1, "{cutoff}");
    assert_eq!(cutoff_hits[0]["date"], "20261027");
    assert_eq!(
        cutoff_hits[0]["calendar"]["changed_at"],
        "2026-10-19T09:42:00-06:00"
    );

    // 3. Cursor pagination honors calendar_version and refuses mismatched calendar_version / calendar_changed_to.
    let page1 = search(
        root,
        json!({"calendar_version": "latest", "day_from": "20261001", "day_to": "20261130", "limit": 1}),
    );
    let cursor = page1["next_cursor"]
        .as_str()
        .expect("next_cursor")
        .to_owned();
    let page2 = search(
        root,
        json!({"calendar_version": "latest", "day_from": "20261001", "day_to": "20261130", "limit": 1, "cursor": cursor}),
    );
    assert_eq!(page2["results"].as_array().unwrap().len(), 1, "{page2}");
    assert_ne!(page2["results"][0]["date"], page1["results"][0]["date"]);
    assert!(
        run_mcp_probe(
            root,
            CONNECTION,
            "search",
            &json!({"calendar_version": "recorded", "day_from": "20261001", "day_to": "20261130", "limit": 1, "cursor": cursor}),
        )
        .is_err(),
        "cursor minted for latest must fail for recorded"
    );
    assert!(
        run_mcp_probe(
            root,
            CONNECTION,
            "search",
            &json!({"calendar_version": "latest", "calendar_changed_to": "2026-10-19", "day_from": "20261001", "day_to": "20261130", "limit": 1, "cursor": cursor}),
        )
        .is_err(),
        "cursor minted without calendar_changed_to must fail when calendar_changed_to is added"
    );

    // 3b. search(summary=true) matches calendar_version and calendar_changed_to counts exactly.
    let sum_latest = run_mcp_probe(
        root,
        CONNECTION,
        "search",
        &json!({"calendar_version": "latest", "day_from": "20261001", "day_to": "20261130", "summary": true}),
    )
    .unwrap();
    assert_eq!(sum_latest["summary"], true);
    assert_eq!(
        sum_latest["total_matches"],
        json!(latest_hits.len()),
        "{sum_latest}"
    );
    assert_eq!(sum_latest["by_kind"][0]["kind"], "calendar");
    assert_eq!(sum_latest["by_kind"][0]["count"], json!(latest_hits.len()));
    assert!(sum_latest.get("count_is_lower_bound").is_none());

    let sum_as_of = run_mcp_probe(
        root,
        CONNECTION,
        "search",
        &json!({
            "calendar_version": "latest",
            "calendar_changed_to": "2026-10-19",
            "day_from": "20261001",
            "day_to": "20261130",
            "summary": true
        }),
    )
    .unwrap();
    assert_eq!(
        sum_as_of["total_matches"],
        json!(cutoff_hits.len()),
        "{sum_as_of}"
    );

    // 4. Audit log records calendar_version and calendar_changed_to.
    let audit = crate::activity::read_activity(
        root,
        &crate::activity::ActivityQuery {
            connection: Some(CONNECTION.to_owned()),
            tool: Some(solstone_core_mcp_audit::ToolName::Search),
            limit: 50,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        audit.entries.iter().any(|entry| {
            entry.request.as_ref().is_some_and(|req| {
                req.arguments
                    .get("calendar_version")
                    .and_then(Value::as_str)
                    == Some("latest")
                    && req
                        .arguments
                        .get("calendar_changed_to")
                        .and_then(Value::as_str)
                        == Some("20261019")
            })
        }),
        "expected audit entry recording calendar_version and calendar_changed_to"
    );

    // 5. Connection without calendar permission is refused when passing calendar_version or calendar_changed_to.
    grant_categories(root, &["transcripts"], ReadScope::WholeJournal);
    for args in [
        json!({"calendar_version": "latest"}),
        json!({"calendar_changed_to": "2026-10-19"}),
    ] {
        let err = run_mcp_probe(root, CONNECTION, "search", &args).unwrap_err();
        assert_eq!(
            err,
            crate::dispatch::McpProbeError::PermissionDenied,
            "{args} expected calendar permission refusal, got: {err:?}"
        );
    }
}

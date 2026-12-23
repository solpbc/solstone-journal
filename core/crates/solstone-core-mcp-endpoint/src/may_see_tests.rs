// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A read succeeds exactly when the connection's own lists show the thing.
//!
//! For each state of a journal and each kind of connection, every activity,
//! segment and entity the journal's files hold is read by a name written from
//! those files, the way an agent could write one for itself, through the real
//! dispatch. What the connection is shown comes from its own lists' answers,
//! never from the functions under test.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows, recorder_id};

use crate::dispatch::{DispatchError, DispatchPrincipal, codec, run_mcp_probe};
use crate::permissions::{
    PermissionDecision, PermissionStore, ReadPermission, ReadScope, evaluate_connection_read,
};
use crate::references::{
    ActivityAddress, ReferenceKind, ReferenceTarget, SegmentAddress, SourceSpanReference,
};
use crate::tools::ToolError;

const CONNECTION: &str = "bearer:may-see";
const HEALTH: &str = "123e4567-e89b-42d3-a456-426614174000";
const WORK: &str = "223e4567-e89b-42d3-a456-426614174000";
const DAY: &str = "20261010";
const WEEK: &str = "20261004";
const BODY_STREAM: &str = "import.apple_health";
const BODY_LABEL: &str = "Apple Health · imported";
const PRINCIPAL: DispatchPrincipal<'static> = DispatchPrincipal {
    connection: CONNECTION,
    agent_identity: CONNECTION,
};

fn reading(id: &str, at: &str) -> BodyRow {
    let mut row = BodyRow::new(
        RowKind::Reading,
        id.into(),
        "apple_health",
        "HKQuantityTypeIdentifierHeartRate",
        "heart rate".into(),
    );
    row.at = Some(at.into());
    row.value = Some("61".into());
    row.unit = Some("count/min".into());
    row.by = Some("Synthetic Watch".into());
    row
}

fn run(id: &str, start: &str, end: &str) -> BodyRow {
    let mut row = BodyRow::new(
        RowKind::Experience,
        id.into(),
        "apple_health",
        "HKWorkoutActivityTypeRunning",
        "running".into(),
    );
    row.experience = Some("workout".into());
    row.start = Some(start.into());
    row.end = Some(end.into());
    row.by = Some("Synthetic Watch".into());
    row
}

fn moved(id: &str, of: &str) -> BodyRow {
    let mut row = BodyRow::new(
        RowKind::Moved,
        id.into(),
        "apple_health",
        "walking",
        "walking".into(),
    );
    row.of = Some(of.into());
    row
}

fn window(root: &Path, key: &str, rows: &[BodyRow], facet: Option<&str>) {
    let dir = root.join("chronicle").join(DAY).join(BODY_STREAM).join(key);
    fs::create_dir_all(dir.join("talents")).unwrap();
    fs::write(dir.join("body.jsonl"), encode_rows(rows)).unwrap();
    fs::write(dir.join("body.jsonl.lock"), "").unwrap();
    fs::write(dir.join("stream.json"), "{}").unwrap();
    if let Some(facet) = facet {
        fs::write(
            dir.join("talents/facets.json"),
            json!([{ "facet": facet }]).to_string(),
        )
        .unwrap();
    }
}

fn spoken(root: &Path, key: &str, facet: Option<&str>, words: &str) {
    let dir = root.join("chronicle").join(DAY).join("desk").join(key);
    fs::create_dir_all(dir.join("talents")).unwrap();
    if let Some(facet) = facet {
        fs::write(
            dir.join("talents/facets.json"),
            json!([{ "facet": facet }]).to_string(),
        )
        .unwrap();
    }
    fs::write(
        dir.join("audio.jsonl"),
        format!("{{\"source\":\"recording\"}}\n{{\"start\":\"00:00:02\",\"text\":\"{words}\"}}\n"),
    )
    .unwrap();
}

fn entity(root: &Path, facet: &str, id: &str, name: &str) {
    let link = root.join("facets").join(facet).join("entities").join(id);
    fs::create_dir_all(&link).unwrap();
    fs::write(
        link.join("entity.json"),
        json!({"entity_id": id, "last_seen": DAY}).to_string(),
    )
    .unwrap();
    let identity = root.join("entities").join(id);
    fs::create_dir_all(&identity).unwrap();
    fs::write(
        identity.join("entity.json"),
        json!({"id": id, "name": name, "type": "Person"}).to_string(),
    )
    .unwrap();
}

fn activities(root: &Path, facet: &str, records: &[Value]) {
    let path = root.join(format!("facets/{facet}/activities/{DAY}.jsonl"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: String = records.iter().map(|record| format!("{record}\n")).collect();
    fs::write(path, text).unwrap();
}

/// A journal holding one of everything a list leaves out, beside what it shows.
pub(crate) fn journal() -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix("solstone-mcp-may-see-")
        .tempdir_in(crate::test_scratch())
        .unwrap();
    let root = journal.path();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        json!({"identity": {"timezone": "America/Denver"}}).to_string(),
    )
    .unwrap();
    for (name, id) in [("health", HEALTH), ("work", WORK)] {
        let facet = root.join("facets").join(name);
        fs::create_dir_all(&facet).unwrap();
        fs::write(
            facet.join("facet.json"),
            json!({"id": id, "title": name, "description": name}).to_string(),
        )
        .unwrap();
    }
    fs::create_dir_all(root.join("streams")).unwrap();
    fs::write(
        root.join("streams/import.apple_health.json"),
        json!({
            "name": BODY_STREAM, "kind": "import:apple_health", "host": null, "platform": null,
            "created_at": 0, "last_day": null, "last_segment": null, "seq": 1,
        })
        .to_string(),
    )
    .unwrap();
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

    // The zone that places the body source's windows.
    fs::create_dir_all(root.join("imports")).unwrap();
    fs::write(
        root.join("imports/.apple_health-zone.json"),
        json!({ "zone": "America/Denver" }).to_string(),
    )
    .unwrap();

    // What was said: one segment in each facet and one in none.
    spoken(root, "090000_300", Some("work"), "standup words");
    spoken(root, "100000_300", Some("health"), "walk words");
    spoken(root, "110000_300", None, "unfiled words");
    // One that holds body data beside what was said: hiding the day's body
    // data takes all of it.
    spoken(root, "113000_300", Some("health"), "mixed words");
    fs::write(
        root.join(format!("chronicle/{DAY}/desk/113000_300/body.jsonl")),
        encode_rows(&[reading("x1", "2026-10-10 11:31:00 -0600")]),
    )
    .unwrap();
    // Body windows: one in each facet, and one whose rows all moved away.
    window(
        root,
        "063000_300",
        &[
            reading("a1", "2026-10-10 06:31:00 -0600"),
            run(
                "run1",
                "2026-10-10 06:31:00 -0600",
                "2026-10-10 06:34:00 -0600",
            ),
        ],
        Some("health"),
    );
    window(
        root,
        "064000_300",
        &[reading("b1", "2026-10-10 06:41:00 -0600")],
        Some("work"),
    );
    window(
        root,
        "065000_300",
        &[moved("m1", "elsewhere")],
        Some("health"),
    );
    // A Strava workout tile and a calendar note: neither is read as a segment.
    let tile = root
        .join("chronicle")
        .join(DAY)
        .join("import.strava")
        .join("070000_300");
    fs::create_dir_all(tile.join("talents")).unwrap();
    fs::write(
        tile.join("workout.json"),
        json!({
            "schema": "solstone.import.strava.tile.v1", "activity_id": 9,
            "tile": {"index": 0, "count": 1},
            "workout": {"name": "Morning Run", "type": "Run", "distance_m": 10200.0}
        })
        .to_string(),
    )
    .unwrap();
    fs::write(tile.join("stream.json"), "{}").unwrap();
    fs::write(
        tile.join("talents/facets.json"),
        json!([{ "facet": "health" }]).to_string(),
    )
    .unwrap();
    let calendar = root
        .join("chronicle")
        .join(DAY)
        .join("phone_calendar")
        .join("120000_300");
    fs::create_dir_all(&calendar).unwrap();
    fs::write(
        calendar.join("stream.json"),
        r#"{"stream":"phone_calendar","prev_day":null,"prev_segment":null,"seq":1}"#,
    )
    .unwrap();
    fs::write(
        calendar.join("calendar_0.jsonl"),
        "{\"title\":\"Planning\",\"start\":\"2026-10-10T12:00:00-06:00\"}\n",
    )
    .unwrap();

    activities(
        root,
        "work",
        &[
            json!({"id": "meeting_1", "activity": "meeting", "title": "Standup",
                "stream": "desk", "segments": ["090000_300"], "created_at": 1,
                "level_avg": 0.9}),
            json!({"id": "meeting_2", "activity": "meeting", "title": "Hidden review",
                "segments": ["090000_300"], "created_at": 2, "hidden": true}),
            json!({"id": "plan_1", "activity": "meeting", "title": "Retired plan",
                "source": "anticipated", "created_at": 3}),
        ],
    );
    activities(
        root,
        "health",
        &[
            json!({"id": "walk_1", "activity": "walking", "title": "Walk",
                "segments": ["100000_300"], "created_at": 1}),
            // The standup again, as the health facet holds it: one moment in
            // two facets, which a list shows once.
            json!({"id": "meeting_1h", "activity": "meeting", "title": "Standup",
                "stream": "desk", "segments": ["090000_300"], "created_at": 1,
                "level_avg": 0.2}),
            // A Strava line thinking once wrote, still standing.
            json!({"id": "exercise_1", "activity": "exercise", "title": "Morning Run",
                "stream": "import.strava", "segments": ["070000_300"], "created_at": 2}),
            // And one a code record has folded in: superseded.
            json!({"id": "exercise_2", "activity": "exercise", "title": "Folded Run",
                "stream": "import.strava", "segments": ["071000_300"], "created_at": 3}),
            json!({"id": "body_code", "source": "body", "activity": "workout",
                "account": {"key": "import.strava\u{1f}1"},
                "converted": {"primary": "p", "decided_at": "t", "lines": {
                    format!("{DAY}|health|exercise_2"):
                        {"sha256": "x", "hidden": false, "fields": {}}}}}),
            json!({"id": "body_run1", "source": "body", "activity": "workout",
                "account": {"key": format!("{BODY_STREAM}\u{1f}run1"),
                    "start": "2026-10-10 06:31:00 -0600", "end": "2026-10-10 06:34:00 -0600",
                    "type": "running",
                    "recorder": recorder_id(BODY_STREAM, Some("Synthetic Watch"))}}),
        ],
    );
    // A folder a facet merge leaves behind: never a facet, whatever it holds.
    let scratch = root.join("facets/.merge-scratch");
    fs::create_dir_all(scratch.join("activities")).unwrap();
    fs::write(
        scratch.join("facet.json"),
        json!({"id": WORK, "title": "scratch", "description": "scratch"}).to_string(),
    )
    .unwrap();
    fs::write(
        scratch.join(format!("activities/{DAY}.jsonl")),
        format!(
            "{}\n",
            json!({"id": "scratch_1", "activity": "meeting", "title": "Scratch", "created_at": 1})
        ),
    )
    .unwrap();

    entity(root, "work", "alice", "Alice Example");
    entity(root, "health", "bob", "Bob Example");

    let report = solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    journal
}

fn grant(root: &Path, kinds: &[&str], scope: ReadScope) {
    PermissionStore::open(root)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
                scope,
            },
        )
        .unwrap();
}

fn snapshot(root: &Path) -> crate::permissions::ConnectionReadSnapshot {
    match evaluate_connection_read(root, CONNECTION) {
        PermissionDecision::Snapshot(snapshot) => snapshot,
        PermissionDecision::Denied { reason } => panic!("no snapshot: {reason}"),
    }
}

/// Every page of one list, or nothing when the connection may not call it.
fn pages(root: &Path, tool: &str, arguments: Value) -> Vec<Value> {
    let mut answers = Vec::new();
    let mut arguments = arguments;
    loop {
        let Ok(answer) = run_mcp_probe(root, CONNECTION, tool, &arguments) else {
            return answers;
        };
        let next = answer.get("next_cursor").cloned();
        answers.push(answer);
        match next {
            Some(Value::String(cursor)) => arguments["cursor"] = json!(cursor),
            _ => return answers,
        }
    }
}

/// Every reference string anywhere in an answer.
fn references(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                if let (true, Some(text)) = (
                    matches!(key.as_str(), "reference" | "source"),
                    value.as_str(),
                ) {
                    found.push(text.to_owned());
                }
                references(value, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| references(item, found)),
        _ => {}
    }
}

#[derive(Default, Debug)]
struct Shown {
    /// (facet id, day, record identity)
    activities: BTreeSet<(String, String, String)>,
    /// (day, stream, segment)
    segments: BTreeSet<(String, String, String)>,
    /// (facet id, entity id)
    entities: BTreeSet<(String, String)>,
}

/// What this connection's own lists show it, read from their answers.
fn shown(root: &Path) -> Shown {
    let mut answers = Vec::new();
    answers.extend(pages(
        root,
        "list_activities",
        json!({"day_from": "20261003", "day_to": "20261017", "limit": 100}),
    ));
    answers.extend(pages(root, "get_week", json!({"week": WEEK})));
    answers.extend(pages(
        root,
        "list_transcripts",
        json!({"day": DAY, "limit": 100}),
    ));
    answers.extend(pages(
        root,
        "list_transcripts",
        json!({"day": DAY, "source": BODY_LABEL, "limit": 100}),
    ));
    answers.extend(pages(root, "list_entities", json!({"limit": 100})));
    let mut found = Vec::new();
    for answer in &answers {
        references(answer, &mut found);
    }
    let generation = snapshot(root).generation;
    // A facet's id, by the folder a name is written with.
    let facet_id = |folder: &str| {
        fs::read_to_string(root.join("facets").join(folder).join("facet.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|facet| facet["id"].as_str().map(str::to_owned))
    };
    let mut shown = Shown::default();
    for reference in found {
        if crate::names::is_name(&reference) {
            if let Some((entity, facet)) = crate::names::parse_entity(&reference) {
                shown
                    .entities
                    .insert((facet_id(&facet).expect("a listed facet"), entity));
            } else if let Some((day, stream, segment)) = segment_named(root, &reference) {
                shown.segments.insert((day, stream, segment));
            } else if let Some(activity) = crate::names::parse_activity(&reference) {
                shown.activities.insert((
                    facet_id(&activity.facet).expect("a listed facet"),
                    activity.day,
                    activity.record_identity,
                ));
            }
            continue;
        }
        // A sealed reference, which a list still gives for what has no name.
        for kind in [
            ReferenceKind::Activity,
            ReferenceKind::Segment,
            ReferenceKind::Entity,
        ] {
            match codec().resolve(&reference, kind, CONNECTION, generation) {
                Ok(ReferenceTarget::Activity(activity)) => {
                    shown.activities.insert((
                        activity.facet_id,
                        activity.day,
                        activity.record_identity,
                    ));
                }
                Ok(ReferenceTarget::Segment(segment)) => {
                    shown
                        .segments
                        .insert((segment.day, segment.stream, segment.segment));
                }
                Ok(ReferenceTarget::Entity(entity)) => {
                    shown.entities.insert((entity.facet_id, entity.entity_id));
                }
                _ => {}
            }
        }
    }
    shown
}

/// The segment a listed name stands for, found from the files: the stream
/// folder on that day whose code the name ends with, holding that key.
fn segment_named(root: &Path, name: &str) -> Option<(String, String, String)> {
    let parts: Vec<&str> = name.split('/').collect();
    let [day, key, code] = parts.as_slice() else {
        return None;
    };
    folders(&root.join("chronicle").join(day))
        .into_iter()
        .find(|stream| {
            root.join("chronicle")
                .join(day)
                .join(stream)
                .join(key)
                .is_dir()
                && crate::names::source_code(root, stream).as_deref() == Some(*code)
        })
        .map(|stream| ((*day).to_owned(), stream, (*key).to_owned()))
}

/// One tool call through the real dispatch, keeping why it was refused.
fn wire(root: &Path, tool: &str, arguments: Value) -> Result<Value, DispatchError> {
    let entry = crate::registry::tool_by_wire_name(tool).expect("a known tool");
    crate::dispatch::dispatch_authenticated_tool_call(
        root,
        PRINCIPAL,
        entry.tool_name,
        Some(&arguments),
        jiff::Timestamp::now(),
    )
    .map(|output| output.value)
}

fn read(root: &Path, tool: &str, reference: &str) -> Result<Value, DispatchError> {
    wire(root, tool, json!({ "reference": reference }))
}

/// Refused as something that isn't there, or as a kind of thing this
/// connection holds no permission for: neither says whether it exists.
fn refused<T>(result: &Result<T, DispatchError>) -> bool {
    matches!(
        result,
        Err(DispatchError::Tool(ToolError::ReferenceNotFound)
            | DispatchError::PermissionDenied(_)
            | DispatchError::KindDenied(_))
    )
}

fn not_found<T>(result: &Result<T, DispatchError>) -> bool {
    matches!(
        result,
        Err(DispatchError::Tool(ToolError::ReferenceNotFound))
    )
}

fn folders(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[derive(Default, Debug)]
struct Tally {
    read: usize,
    refused: usize,
}

impl Tally {
    fn count(&mut self, read: bool) {
        if read {
            self.read += 1;
        } else {
            self.refused += 1;
        }
    }
}

/// Read everything the journal's files hold by a name written from them, and
/// hold each read to what the connection's own lists show.
fn hold_reads_to_lists(
    root: &Path,
    state: &str,
    kinds: &[&str],
    by_id: bool,
    tallies: &mut [Tally; 3],
) {
    // `get_activity_sources` is offered with facets plus any activity source
    // category: without one, no activity's sources are read.
    let reads_sources = kinds.contains(&"transcripts")
        || kinds.contains(&"messages")
        || kinds.contains(&"screen_text")
        || kinds.contains(&"body")
        || kinds.contains(&"notes")
        || kinds.contains(&"documents")
        || kinds.contains(&"photos");
    let shown = shown(root);
    let facet_ids = |folder: &str| {
        fs::read_to_string(root.join("facets").join(folder).join("facet.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|facet| facet["id"].as_str().map(str::to_owned))
            .unwrap_or_default()
    };

    // The facets this connection's own list names.
    let reached: BTreeSet<String> = pages(root, "list_facets", json!({}))
        .iter()
        .flat_map(|answer| answer["facets"].as_array().cloned().unwrap_or_default())
        .filter_map(|facet| facet["id"].as_str().map(str::to_owned))
        .collect();
    // What copies of one moment share, for each activity the lists show.
    let moment = |record: &Value| {
        let stream = record["stream"].as_str()?;
        let segments = record["segments"].as_array()?;
        Some(format!("{stream}|{}", Value::Array(segments.clone())))
    };
    let mut listed_moments = BTreeSet::new();
    for folder in folders(&root.join("facets")) {
        let facet_id = facet_ids(&folder);
        let text = fs::read_to_string(root.join(format!("facets/{folder}/activities/{DAY}.jsonl")))
            .unwrap_or_default();
        for record in text.lines().filter(|line| !line.trim().is_empty()) {
            let record: Value = serde_json::from_str(record).unwrap();
            let id = record["id"].as_str().unwrap().to_owned();
            if !folder.starts_with('.')
                && shown
                    .activities
                    .contains(&(facet_id.clone(), DAY.to_owned(), id))
                && let Some(moment) = moment(&record)
            {
                listed_moments.insert(moment);
            }
        }
    }

    for folder in folders(&root.join("facets")) {
        let facet_id = facet_ids(&folder);
        let Ok(text) =
            fs::read_to_string(root.join(format!("facets/{folder}/activities/{DAY}.jsonl")))
        else {
            continue;
        };
        for record in text.lines().filter(|line| !line.trim().is_empty()) {
            let record: Value = serde_json::from_str(record).unwrap();
            let id = record["id"].as_str().unwrap();
            // A dot folder is no facet, so nothing in it is listed under any.
            // A moment held by two facets is listed once, under one of them:
            // its other copy reads too, for a connection that reaches the
            // copy's facet, and is a row of that facet's own list.
            let listed = !folder.starts_with('.')
                && (shown
                    .activities
                    .contains(&(facet_id.clone(), DAY.to_owned(), id.to_owned()))
                    || (reached.contains(&facet_id)
                        && moment(&record).is_some_and(|moment| listed_moments.contains(&moment))));
            // By folder and by id: both name the same facet.
            for facet in [folder.as_str(), facet_id.as_str()] {
                if facet == facet_id && (folder.starts_with('.') || !by_id) {
                    continue;
                }
                let name = format!("{DAY}/{facet}/{id}");
                let fetched = read(root, "fetch", &name);
                assert_eq!(
                    fetched.is_ok(),
                    listed,
                    "{state}: fetch of {name}, listed {listed}: {fetched:?}"
                );
                assert!(
                    fetched.is_ok() || refused(&fetched),
                    "{state}: {name}: {fetched:?}"
                );
                let sources = read(root, "get_activity_sources", &name);
                assert_eq!(
                    !refused(&sources),
                    listed && reads_sources,
                    "{state}: sources of {name}, listed {listed}: {sources:?}"
                );
                tallies[0].count(listed);
            }
        }
    }

    for stream in folders(&root.join("chronicle").join(DAY)) {
        for segment in folders(&root.join("chronicle").join(DAY).join(&stream)) {
            let listed =
                shown
                    .segments
                    .contains(&(DAY.to_owned(), stream.clone(), segment.clone()));
            let name = format!(
                "{DAY}/{segment}/{}",
                crate::names::source_code(root, &stream).unwrap()
            );
            let transcript = read(root, "get_transcript", &name);
            assert_eq!(
                transcript.is_ok(),
                listed,
                "{state}: read of {stream}/{segment} as {name}, listed {listed}: {transcript:?}"
            );
            assert!(
                transcript.is_ok() || refused(&transcript),
                "{state}: {stream}/{segment}: {transcript:?}"
            );
            tallies[1].count(listed);
        }
    }

    for folder in folders(&root.join("facets")) {
        let facet_id = facet_ids(&folder);
        for entity in folders(&root.join("facets").join(&folder).join("entities")) {
            let listed = shown.entities.contains(&(facet_id.clone(), entity.clone()));
            for facet in [folder.as_str(), facet_id.as_str()] {
                if facet == facet_id && !by_id {
                    continue;
                }
                let name = format!("{entity}@{facet}");
                let found = read(root, "get_entity", &name);
                assert_eq!(
                    found.is_ok(),
                    listed,
                    "{state}: entity {name}, listed {listed}: {found:?}"
                );
                assert!(
                    found.is_ok() || refused(&found),
                    "{state}: {name}: {found:?}"
                );
                tallies[2].count(listed);
            }
        }
    }
}

const ALL: &[&str] = &["transcripts", "entities", "facets", "screen_text", "body"];

/// A kind of connection: what to call it, the categories it holds, its scope.
type Connection = (&'static str, Vec<&'static str>, ReadScope);

fn connections() -> Vec<Connection> {
    let work = || ReadScope::Facets {
        ids: vec![WORK.to_owned()],
    };
    let health = || ReadScope::Facets {
        ids: vec![HEALTH.to_owned()],
    };
    vec![
        ("everything", ALL.to_vec(), ReadScope::WholeJournal),
        ("work only", ALL.to_vec(), work()),
        ("health only", ALL.to_vec(), health()),
        (
            "no body",
            vec!["transcripts", "entities", "facets", "screen_text"],
            ReadScope::WholeJournal,
        ),
        ("facets alone", vec!["facets"], ReadScope::WholeJournal),
        (
            "transcripts alone",
            vec!["transcripts"],
            ReadScope::WholeJournal,
        ),
        ("body alone", vec!["body"], ReadScope::WholeJournal),
        ("entities alone, health", vec!["entities"], health()),
        ("facets and body, health", vec!["facets", "body"], health()),
        (
            "facets and screen_text, work",
            vec!["facets", "screen_text"],
            work(),
        ),
        (
            "screen_text alone",
            vec!["screen_text"],
            ReadScope::WholeJournal,
        ),
    ]
}

fn hide_day(root: &Path) {
    use solstone_core_format::content::body_hidden_days::{hidden_days_bytes, hidden_days_path};
    let path = hidden_days_path(root);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, hidden_days_bytes(&[DAY.to_owned()].into())).unwrap();
}

/// The states an owner's journal passes through, each on a fresh journal.
/// A state of the journal: what to call it, and what makes it so.
type State = (&'static str, fn(&Path));

fn states() -> Vec<State> {
    vec![
        ("as recorded", |_| {}),
        ("the day's body data hidden", hide_day),
        ("hidden days unreadable", |root| {
            let path = solstone_core_format::content::body_hidden_days::hidden_days_path(root);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{ damaged").unwrap();
        }),
        ("a segment deleted", |root| {
            fs::write(
                root.join(format!("chronicle/{DAY}/desk/090000_300/tombstone.json")),
                "{}",
            )
            .unwrap();
        }),
        ("a segment moved to the other facet", |root| {
            fs::write(
                root.join(format!(
                    "chronicle/{DAY}/desk/090000_300/talents/facets.json"
                )),
                json!([{ "facet": "health" }]).to_string(),
            )
            .unwrap();
        }),
        ("an activity hidden after it was listed", |root| {
            let path = root.join(format!("facets/health/activities/{DAY}.jsonl"));
            let text = fs::read_to_string(&path)
                .unwrap()
                .replace(r#""id":"walk_1""#, r#""hidden":true,"id":"walk_1""#);
            fs::write(path, text).unwrap();
        }),
        ("a facet's declaration gone", |root| {
            fs::remove_file(root.join("facets/work/facet.json")).unwrap();
        }),
    ]
}

/// One state of the journal, read by every kind of connection.
fn every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(state: usize) {
    // A facet named by its id is read in the first state alone: it resolves
    // the same way in every one.
    let by_id = state == 0;
    let (state, apply) = states().swap_remove(state);
    // Activities, segments, entities.
    let mut tallies = [Tally::default(), Tally::default(), Tally::default()];
    let journal = journal();
    let root = journal.path();
    apply(root);
    for (connection, kinds, scope) in connections() {
        grant(root, &kinds, scope);
        hold_reads_to_lists(
            root,
            &format!("{state} / {connection}"),
            &kinds,
            by_id,
            &mut tallies,
        );
    }
    // Neither side of the comparison is empty for any kind.
    for (kind, tally) in ["activities", "segments", "entities"].iter().zip(&tallies) {
        assert!(
            tally.read >= 4 && tally.refused >= 4,
            "{state}: {kind}: {tally:?}"
        );
    }
}

#[test]
fn reads_match_lists_as_recorded() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(0);
}

#[test]
fn reads_match_lists_with_the_days_body_data_hidden() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(1);
}

#[test]
fn reads_match_lists_while_hidden_days_cant_be_read() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(2);
}

#[test]
fn reads_match_lists_with_a_segment_deleted() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(3);
}

#[test]
fn reads_match_lists_with_a_segment_moved_to_another_facet() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(4);
}

#[test]
fn reads_match_lists_with_an_activity_hidden() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(5);
}

#[test]
fn reads_match_lists_with_a_facets_declaration_gone() {
    every_read_by_name_succeeds_exactly_when_the_connections_lists_show_it(6);
}

#[test]
fn every_state_has_its_test() {
    assert_eq!(states().len(), 7);
}

/// The gaps the sealed references covered, each named: what a list leaves out
/// reads as not found by address, for a connection that reads everything.
#[test]
fn what_a_list_leaves_out_is_not_found_by_address() {
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    let snapshot = snapshot(root);
    let activity = |facet: &str, id: &str| ActivityAddress {
        facet: facet.to_owned(),
        day: DAY.to_owned(),
        record_identity: id.to_owned(),
        file_digest: None,
        unit_index: None,
        source_binding: None,
    };
    let fetch = |facet: &str, id: &str| {
        crate::dispatch::fetch_activity(root, PRINCIPAL, &snapshot, &activity(facet, id))
    };
    let sources = |facet: &str, id: &str| {
        crate::tools::activities::sources_of(root, PRINCIPAL, &snapshot, &activity(facet, id), None)
    };
    // Shown: read both ways.
    assert!(fetch("work", "meeting_1").is_ok());
    assert!(sources("work", "meeting_1").is_ok());
    for (facet, id, what) in [
        ("work", "meeting_2", "a hidden activity"),
        ("work", "plan_1", "a retired plan"),
        ("health", "exercise_2", "a superseded Strava line"),
        (".merge-scratch", "scratch_1", "a merge's scratch folder"),
        ("work", "walk_1", "another facet's activity"),
        ("work/../health", "walk_1", "a path written as a facet"),
        ("nowhere", "meeting_1", "a facet that isn't there"),
    ] {
        assert!(not_found(&fetch(facet, id)), "fetch: {what}");
        assert!(not_found(&sources(facet, id)), "sources: {what}");
    }
    // A day that is no day, or one the facet holds no file for.
    for day in ["2026101", "../20261010", "20261011"] {
        let mut address = activity("work", "meeting_1");
        address.day = day.to_owned();
        assert!(not_found(&crate::dispatch::fetch_activity(
            root, PRINCIPAL, &snapshot, &address
        )));
    }

    let segment = |stream: &str, name: &str| {
        crate::dispatch::read_segment(
            root,
            PRINCIPAL,
            &snapshot,
            &SegmentAddress {
                day: DAY.to_owned(),
                stream: stream.to_owned(),
                segment: name.to_owned(),
                version: None,
            },
            None,
            None,
            None,
        )
    };
    assert!(segment("desk", "090000_300").is_ok());
    assert!(segment(BODY_STREAM, "063000_300").is_ok());
    for (stream, name, what) in [
        ("import.strava", "070000_300", "a Strava workout tile"),
        (BODY_STREAM, "065000_300", "a window whose rows all moved"),
        ("phone_calendar", "120000_300", "a calendar note"),
        ("desk", "130000_300", "a segment that isn't there"),
        ("desk/..", "090000_300", "a path written as a stream"),
    ] {
        assert!(not_found(&segment(stream, name)), "{what}");
    }

    // A body record reads as its face; a Strava line as its record.
    assert!(fetch("health", "body_run1").is_ok());
    assert!(fetch("health", "exercise_1").is_ok());

    // A span of its own belongs to a body source alone.
    let span = |stream: &str| {
        let reference = codec()
            .mint(
                CONNECTION,
                snapshot.generation,
                ReferenceTarget::SourceSpan(SourceSpanReference {
                    day: DAY.to_owned(),
                    stream: stream.to_owned(),
                    time_from: None,
                    time_to: None,
                    kind: None,
                    position: None,
                }),
            )
            .unwrap();
        run_mcp_probe(
            root,
            CONNECTION,
            "get_transcript",
            &json!({"reference": reference}),
        )
    };
    assert!(span(BODY_STREAM).is_ok());
    assert!(span("desk").is_err());
    assert!(span("import.strava").is_err());
}

/// A sealed reference still refuses what changed since it was listed, and a
/// reference from before the owner hid an activity reads nothing after.
#[test]
fn a_reference_from_before_a_hide_reads_nothing_after_it() {
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    let listed = run_mcp_probe(root, CONNECTION, "list_activities", &json!({"day": DAY})).unwrap();
    let reference = listed["activities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["title"] == "Walk")
        .unwrap_or_else(|| panic!("{listed}"))["reference"]
        .clone();
    let read = |tool: &str| run_mcp_probe(root, CONNECTION, tool, &json!({"reference": reference}));
    assert!(read("fetch").is_ok());
    assert!(read("get_activity_sources").is_ok());
    let path = root.join(format!("facets/health/activities/{DAY}.jsonl"));
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace(r#""id":"walk_1""#, r#""hidden":true,"id":"walk_1""#);
    fs::write(path, text).unwrap();
    assert!(read("fetch").is_err());
    assert!(read("get_activity_sources").is_err());
}

/// Body data read by address follows the body permission and the owner's
/// hidden days, as every list of it does.
#[test]
fn body_data_by_address_needs_the_permission_and_a_day_that_shows() {
    let read = |root: &Path, id: &str| {
        let snapshot = snapshot(root);
        let address = ActivityAddress {
            facet: "health".to_owned(),
            day: DAY.to_owned(),
            record_identity: id.to_owned(),
            file_digest: None,
            unit_index: None,
            source_binding: None,
        };
        (
            crate::dispatch::fetch_activity(root, PRINCIPAL, &snapshot, &address),
            crate::tools::activities::sources_of(root, PRINCIPAL, &snapshot, &address, None),
        )
    };
    let window = |root: &Path| {
        crate::dispatch::read_segment(
            root,
            PRINCIPAL,
            &snapshot(root),
            &SegmentAddress {
                day: DAY.to_owned(),
                stream: BODY_STREAM.to_owned(),
                segment: "063000_300".to_owned(),
                version: None,
            },
            None,
            None,
            None,
        )
    };
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    for id in ["exercise_1", "body_run1"] {
        let (fetched, sources) = read(root, id);
        assert!(fetched.is_ok() && !not_found(&sources), "{id} with body");
    }
    assert!(window(root).is_ok());

    // Without the body permission: a Strava line, a body record and a body
    // window are each not found.
    grant(
        root,
        &["transcripts", "entities", "facets", "screen_text"],
        ReadScope::WholeJournal,
    );
    for id in ["exercise_1", "body_run1"] {
        let (fetched, sources) = read(root, id);
        assert!(
            not_found(&fetched) && not_found(&sources),
            "{id} without body"
        );
    }
    assert!(not_found(&window(root)));
    // An ordinary activity beside them still reads.
    assert!(read(root, "walk_1").0.is_ok());

    // With it again, on a day the owner hid.
    grant(root, ALL, ReadScope::WholeJournal);
    hide_day(root);
    for id in ["exercise_1", "body_run1"] {
        let (fetched, sources) = read(root, id);
        assert!(
            not_found(&fetched) && not_found(&sources),
            "{id} on a hidden day"
        );
    }
    assert!(not_found(&window(root)));
    assert!(read(root, "walk_1").0.is_ok());
}

/// A name stays the same from one answer to the next, through a change of
/// permission, and says nothing of where its segment came from.
#[test]
fn a_name_stays_the_same_and_is_decided_again_at_every_read() {
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    let listed = |root: &Path| {
        let mut found = Vec::new();
        for (tool, arguments) in [
            ("list_activities", json!({"day": DAY})),
            ("list_transcripts", json!({"day": DAY})),
            (
                "list_transcripts",
                json!({"day": DAY, "source": BODY_LABEL}),
            ),
            ("list_entities", json!({})),
            ("get_week", json!({"week": WEEK})),
        ] {
            let mut answer = wire(root, tool, arguments).unwrap();
            // A span and a cursor stay sealed, and differ on every call.
            if let Some(answer) = answer.as_object_mut() {
                answer.remove("span_reference");
                answer.remove("next_cursor");
            }
            references(&answer, &mut found);
        }
        found.retain(|reference| crate::names::is_name(reference));
        found.sort();
        found
    };
    let first = listed(root);
    assert!(first.len() >= 12, "{first:?}");
    assert_eq!(first, listed(root), "the same names on a second call");
    for name in &first {
        assert!(name.len() < 80, "{name}");
        for stream in ["desk", "import", "apple_health", "strava", "phone_calendar"] {
            assert!(!name.contains(stream), "{name} names a stream");
        }
    }
    let walk = format!("{DAY}/health/walk_1");
    let standup = format!("{DAY}/work/meeting_1");
    assert!(
        first.contains(&walk) && first.contains(&standup),
        "{first:?}"
    );
    let spoken = format!(
        "{DAY}/090000_300/{}",
        crate::names::source_code(root, "desk").unwrap()
    );
    assert!(first.contains(&spoken), "{first:?}");

    // Narrowed to one facet: the other facet's names read nothing, at once.
    grant(
        root,
        ALL,
        ReadScope::Facets {
            ids: vec![HEALTH.to_owned()],
        },
    );
    assert!(read(root, "fetch", &walk).is_ok());
    assert!(refused(&read(root, "fetch", &standup)));
    assert!(refused(&read(root, "get_transcript", &spoken)));
    assert!(refused(&read(root, "get_entity", "alice@work")));
    assert!(read(root, "get_entity", "bob@health").is_ok());
    // Widened again: the names kept from before read again, with no new list.
    grant(root, ALL, ReadScope::WholeJournal);
    assert!(read(root, "fetch", &standup).is_ok());
    assert!(read(root, "get_activity_sources", &standup).is_ok());
    assert!(read(root, "get_transcript", &spoken).is_ok());
    assert!(read(root, "get_entity", "alice@work").is_ok());
    // A person's name narrows a list of activities, as a sealed one did.
    let by_name = wire(
        root,
        "list_activities",
        json!({"day": DAY, "entity": "alice@work"}),
    )
    .unwrap();
    assert!(
        by_name["activities"].as_array().unwrap().is_empty(),
        "{by_name}"
    );
    // A name for nobody in a facet this connection reaches is not found, and
    // so is anybody's without the entities permission.
    let ghost = wire(
        root,
        "list_activities",
        json!({"day": DAY, "entity": "ghost@work"}),
    );
    assert!(refused(&ghost), "{ghost:?}");
    grant(root, &["facets", "transcripts"], ReadScope::WholeJournal);
    for entity in ["alice@work", "ghost@work"] {
        let filtered = wire(
            root,
            "list_activities",
            json!({"day": DAY, "entity": entity}),
        );
        assert!(refused(&filtered), "{entity}: {filtered:?}");
    }
}

/// What an agent writes for itself resolves only to what a list could have
/// named. Nothing in it is joined into a path.
#[test]
fn a_name_an_agent_makes_up_reads_nothing_a_list_wouldnt_show() {
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    let code = crate::names::source_code(root, "desk").unwrap();
    let strava = crate::names::source_code(root, "import.strava").unwrap();
    let calendar = crate::names::source_code(root, "phone_calendar").unwrap();
    let body = crate::names::source_code(root, BODY_STREAM).unwrap();
    for (tool, name, what) in [
        (
            "fetch",
            format!("{DAY}/.merge-scratch/scratch_1"),
            "a merge's scratch folder",
        ),
        (
            "fetch",
            format!("{DAY}/work/../health/walk_1"),
            "a path through a facet",
        ),
        (
            "fetch",
            format!("{DAY}/../facets/work/meeting_1"),
            "a path out of the facets",
        ),
        (
            "fetch",
            format!("{DAY}/work/meeting_2"),
            "a hidden activity",
        ),
        ("fetch", format!("{DAY}/work/plan_1"), "a retired plan"),
        (
            "fetch",
            format!("{DAY}/health/exercise_2"),
            "a superseded Strava line",
        ),
        (
            "fetch",
            "20261011/work/meeting_1".to_owned(),
            "a day the facet has no file for",
        ),
        (
            "fetch",
            format!("{DAY}/work/meeting_9"),
            "an id the file doesn't hold",
        ),
        (
            "get_activity_sources",
            format!("{DAY}/work/meeting_2"),
            "a hidden activity",
        ),
        (
            "get_activity_sources",
            format!("{DAY}/health/exercise_2"),
            "a superseded line",
        ),
        (
            "get_activity_sources",
            format!("{DAY}/.merge-scratch/scratch_1"),
            "scratch",
        ),
        (
            "get_transcript",
            format!("{DAY}/070000_300/{strava}"),
            "a Strava workout tile",
        ),
        (
            "get_transcript",
            format!("{DAY}/065000_300/{body}"),
            "a window whose rows moved",
        ),
        (
            "get_transcript",
            format!("{DAY}/120000_300/{calendar}"),
            "a calendar note",
        ),
        (
            "get_transcript",
            format!("{DAY}/090000_300/desk"),
            "a stream's own name",
        ),
        (
            "get_transcript",
            format!("{DAY}/desk/090000_300"),
            "a path to a segment",
        ),
        (
            "get_transcript",
            format!("{DAY}/090000_300/{code}/audio.jsonl"),
            "a file in a segment",
        ),
        (
            "get_transcript",
            format!("{DAY}/work/meeting_1"),
            "an activity's name",
        ),
        ("get_entity", "alice@.merge-scratch".to_owned(), "scratch"),
        (
            "get_entity",
            "alice@health".to_owned(),
            "another facet's person",
        ),
        (
            "get_entity",
            "../alice@work".to_owned(),
            "a path to a person",
        ),
        ("get_entity", "carol@work".to_owned(), "nobody"),
    ] {
        let result = read(root, tool, &name);
        assert!(
            matches!(
                result,
                Err(DispatchError::Tool(ToolError::ReferenceNotFound))
            ),
            "{tool} of {what} ({name}): {result:?}"
        );
    }
    // A segment-shaped name passed to fetch directs to get_transcript without
    // checking whether the segment exists.
    for name in [
        format!("{DAY}/090000_300/{code}"),
        format!("{DAY}/090000_300/aaaaaa"),
    ] {
        let result = read(root, "fetch", &name);
        assert!(
            matches!(
                result,
                Err(DispatchError::Tool(ToolError::UseGetTranscript))
            ),
            "fetch of segment name ({name}): {result:?}"
        );
    }
    // The same activity with facets taken away is refused for the permission,
    // whether or not it is there.
    grant(root, &["transcripts"], ReadScope::WholeJournal);
    for name in [
        format!("{DAY}/work/meeting_1"),
        format!("{DAY}/work/meeting_9"),
    ] {
        assert!(matches!(
            read(root, "fetch", &name),
            Err(DispatchError::KindDenied(
                solstone_core_indexer_query::AdmittedCategory::Facets
            ))
        ));
    }
}

/// A sealed reference from before this release still reads, for one release.
#[test]
fn a_sealed_reference_still_reads() {
    let journal = journal();
    let root = journal.path();
    grant(root, ALL, ReadScope::WholeJournal);
    let generation = snapshot(root).generation;
    let text = fs::read(root.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap();
    let digest = {
        use sha2::{Digest, Sha256};
        crate::activity_admit::hex_encode(&Sha256::digest(&text))
    };
    let sealed = |target| codec().mint(CONNECTION, generation, target).unwrap();
    let activity = sealed(ReferenceTarget::Activity(
        crate::references::ActivityReference {
            facet_id: WORK.to_owned(),
            facet_dir: "work".to_owned(),
            day: DAY.to_owned(),
            record_identity: "meeting_1".to_owned(),
            file_digest: digest,
            unit_index: None,
            source_binding: None,
        },
    ));
    assert!(read(root, "fetch", &activity).is_ok());
    assert!(read(root, "get_activity_sources", &activity).is_ok());
    let entity = sealed(ReferenceTarget::Entity(
        crate::references::EntityReference {
            facet_id: WORK.to_owned(),
            entity_id: "alice".to_owned(),
        },
    ));
    assert!(read(root, "get_entity", &entity).is_ok());
    // A sealed reference keeps its pin: a day file that changed since refuses.
    let mut changed = text;
    changed.extend_from_slice(b"\n");
    fs::write(
        root.join(format!("facets/work/activities/{DAY}.jsonl")),
        changed,
    )
    .unwrap();
    assert!(refused(&read(root, "fetch", &activity)));
    assert!(read(root, "fetch", &format!("{DAY}/work/meeting_1")).is_ok());
}

/// Every answer about a day while one of its folders can't be opened.
#[cfg(unix)]
mod unreadable {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    const KEYS: [&str; 2] = ["090000_300", "100000_300"];

    /// The desk's morning, and the phone's an hour later.
    fn two_streams() -> tempfile::TempDir {
        let journal = journal();
        let day = journal.path().join("chronicle").join(DAY);
        for entry in fs::read_dir(&day).unwrap() {
            fs::remove_dir_all(entry.unwrap().path()).unwrap();
        }
        for (key, words) in KEYS.into_iter().zip(["desk words", "phone words"]) {
            spoken(journal.path(), key, Some("work"), words);
        }
        fs::create_dir_all(day.join("phone")).unwrap();
        fs::rename(
            day.join("desk").join(KEYS[1]),
            day.join("phone").join(KEYS[1]),
        )
        .unwrap();
        journal
    }

    fn shut<T>(root: &Path, folder: &str, read: impl FnOnce() -> T) -> T {
        let path = root.join("chronicle").join(DAY).join(folder);
        let mode = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        assert!(fs::read_dir(&path).is_err(), "run without root");
        let answer = read();
        fs::set_permissions(&path, mode).unwrap();
        answer
    }

    /// Everything that lists or counts a day's recordings, without the span's
    /// reference, which is sealed anew each time.
    fn answers(root: &Path) -> Vec<(&'static str, Value)> {
        let day = json!({ "day": DAY });
        [
            ("list", "list_transcripts", day.clone()),
            (
                "summary",
                "list_transcripts",
                json!({"day_from": DAY, "day_to": DAY, "summary": true}),
            ),
            (
                "speakers",
                "list_transcripts",
                json!({"day": DAY, "group_by": "speaker"}),
            ),
        ]
        .map(|(what, tool, arguments)| {
            let mut answer = run_mcp_probe(root, CONNECTION, tool, &arguments).unwrap();
            answer.as_object_mut().unwrap().remove("span_reference");
            (what, answer)
        })
        .into()
    }

    fn unread(answer: &Value) -> u64 {
        ["unreadable", "unreadable_segments"]
            .iter()
            .find_map(|key| answer.get(*key)?.as_u64())
            .unwrap_or(0)
    }

    /// The reference a search gives for the entry holding `words`.
    fn hit(root: &Path, words: &str) -> String {
        let found = wire(root, "search", json!({ "query": words })).unwrap();
        let hits = found["results"].as_array().unwrap();
        let hit = hits.iter().find(|hit| hit.to_string().contains(words));
        let reference = hit.and_then(|hit| hit["reference"].as_str());
        reference.unwrap_or_else(|| panic!("{found}")).to_owned()
    }

    fn name(root: &Path, stream: &str, key: &str) -> String {
        crate::names::segment_name(root, DAY, stream, key).unwrap()
    }

    #[test]
    fn a_connection_to_the_whole_journal_is_told_a_folder_couldnt_be_read() {
        let journal = two_streams();
        let root = journal.path();
        grant(root, ALL, ReadScope::WholeJournal);
        let before = answers(root);
        for (what, answer) in &before {
            assert_eq!(unread(answer), 0, "{what}: {answer}");
        }
        let list = run_mcp_probe(root, CONNECTION, "list_transcripts", &json!({ "day": DAY }));
        let span = list.unwrap()["span_reference"].as_str().unwrap().to_owned();
        let (desk, phone) = (name(root, "desk", KEYS[0]), name(root, "phone", KEYS[1]));
        let sources = |answer: &Value| answer["transcripts"].as_array().map_or(0, Vec::len);
        assert_eq!(sources(&before[0].1), 2);

        let (now, span_read, whole_phone, desk_read) = shut(root, "phone", || {
            (
                answers(root),
                read(root, "get_transcript", &span).unwrap(),
                read(root, "get_transcript", &phone),
                read(root, "get_transcript", &desk),
            )
        });
        for (what, answer) in &now {
            assert_eq!(unread(answer), 1, "{what}: {answer}");
        }
        assert_eq!(sources(&now[0].1), 1);
        assert_eq!(unread(&span_read), 1, "{span_read}");
        assert!(span_read.to_string().contains("desk words"), "{span_read}");
        // The one that reads still opens by name, and the other says why not.
        assert!(desk_read.unwrap().to_string().contains("desk words"));
        assert!(
            matches!(
                whole_phone,
                Err(DispatchError::Tool(ToolError::FileUnreadable))
            ),
            "{whole_phone:?}"
        );
        assert_eq!(answers(root), before);
        assert!(read(root, "get_transcript", &phone).is_ok());
    }

    /// A page counts the days it reads: the one the page before stopped in, and
    /// none before that.
    #[test]
    fn each_page_counts_only_the_days_it_lists() {
        let journal = two_streams();
        let root = journal.path();
        grant(root, ALL, ReadScope::WholeJournal);
        let today = root.join("chronicle").join(DAY).join("desk").join(KEYS[0]);
        for key in KEYS {
            let earlier = root.join("chronicle/20261009/desk").join(key);
            fs::create_dir_all(&earlier).unwrap();
            fs::copy(today.join("audio.jsonl"), earlier.join("audio.jsonl")).unwrap();
        }
        let range = json!({"day_from": "20261009", "day_to": DAY, "limit": 1});
        let counts = shut(root, "phone", || {
            let pages = pages(root, "list_transcripts", range);
            pages.iter().map(unread).collect::<Vec<_>>()
        });
        assert_eq!(counts, [1, 1, 0]);
    }

    /// Body data asked for by its source: the same rule.
    #[test]
    fn a_body_source_that_cant_be_read_is_said_only_to_the_whole_journal() {
        let journal = journal();
        let root = journal.path();
        let body = || {
            wire(
                root,
                "list_transcripts",
                json!({"day": DAY, "source": BODY_LABEL}),
            )
        };
        grant(root, ALL, ReadScope::WholeJournal);
        assert!(body().is_ok());
        let whole = shut(root, BODY_STREAM, body);
        assert!(
            matches!(whole, Err(DispatchError::Tool(ToolError::FileUnreadable))),
            "{whole:?}"
        );
        // One window that can't be opened leaves the rest, and is counted.
        let one = format!("{BODY_STREAM}/063000_300");
        let part = shut(root, &one, || {
            let list = body().unwrap();
            let span = list["span_reference"].as_str().unwrap().to_owned();
            [list, read(root, "get_transcript", &span).unwrap()]
        });
        assert_eq!(part[0]["transcripts"].as_array().unwrap().len(), 1);
        assert_eq!(part[1]["entries"].as_array().unwrap().len(), 1);
        assert_eq!(part.each_ref().map(unread), [1, 1], "{part:?}");
        // In its own hour nothing reads, and neither answer calls that complete.
        // Hours it can't reach leave it out.
        let between = |from: &str, to: &str| {
            let hours = json!({"day": DAY, "source": BODY_LABEL, "time_from": from, "time_to": to});
            let list = run_mcp_probe(root, CONNECTION, "list_transcripts", &hours).unwrap();
            let span = json!({"reference": list["span_reference"]});
            let span = run_mcp_probe(root, CONNECTION, "get_transcript", &span).unwrap();
            [list, span]
        };
        let own = shut(root, &one, || between("06:30", "06:35"));
        for answer in &own {
            assert_eq!(unread(answer), 1, "{answer}");
            assert_eq!(answer["note"], crate::dispatch::EMPTY_BUT_UNREADABLE);
        }
        let later = shut(root, &one, || between("12:00", "13:00"));
        assert_eq!(later.each_ref().map(unread), [0, 0], "{later:?}");
        // With nothing else that day, no hours of it read as a source with nothing.
        let other = root.join("chronicle").join(DAY).join(BODY_STREAM);
        let (other, away) = (other.join("064000_300"), root.join("away"));
        fs::rename(&other, &away).unwrap();
        let noon = json!({"day": DAY, "source": BODY_LABEL, "time_from": "12:00"});
        let noon = shut(root, &one, || wire(root, "list_transcripts", noon));
        fs::rename(&away, &other).unwrap();
        assert!(
            matches!(noon, Err(DispatchError::Tool(ToolError::FileUnreadable))),
            "{noon:?}"
        );
        let ids = vec![HEALTH.to_owned()];
        grant(root, ALL, ReadScope::Facets { ids });
        assert_eq!(unread(&shut(root, &one, body).unwrap()), 0);
        let limited = shut(root, BODY_STREAM, body);
        fs::remove_dir_all(root.join("chronicle").join(DAY).join(BODY_STREAM)).unwrap();
        assert_eq!(format!("{limited:?}"), format!("{:?}", body()));
        // Without the body permission it is told nothing either.
        fs::create_dir_all(root.join("chronicle").join(DAY).join(BODY_STREAM)).unwrap();
        grant(root, &["transcripts"], ReadScope::WholeJournal);
        let unheld = shut(root, BODY_STREAM, body);
        assert_eq!(format!("{unheld:?}"), format!("{:?}", body()));
    }

    /// A suggestion says the same of a folder that can't be read as of one that
    /// isn't there, unless this connection may be told of it.
    #[test]
    fn a_suggestion_tells_no_more_than_a_list_does() {
        let journal = two_streams();
        let root = journal.path();
        let day = root.join("chronicle").join(DAY);
        const CALENDAR: &str = "phone_calendar";
        fs::create_dir_all(day.join(CALENDAR).join(KEYS[1])).unwrap();
        crate::suggestions::set_test_suggestions_ready(true);
        let suggest = |reference: &str, id: &str| {
            let lines = json!([{"time": "10:00:00", "starts_with": "phone words"}]);
            let mut said = wire(
                root,
                "suggest_correction",
                json!({
                    "kind": "who_said_it",
                    "target": {"reference": reference, "lines": lines},
                    "value": {"speaker": "owner"},
                    "basis": "owner_said",
                    "reason": "the owner said so",
                    "operation_id": id,
                }),
            )?;
            said.as_object_mut().unwrap().remove("operation_id");
            Ok::<_, DispatchError>(said)
        };
        let some = ReadScope::Facets {
            ids: vec![WORK.to_owned()],
        };
        let whole = ReadScope::WholeJournal;
        let one = format!("phone/{}", KEYS[1]);
        for (at, (folder, kinds, scope, told)) in [
            ("phone", ALL, whole.clone(), true),
            (&one, ALL, whole.clone(), true),
            ("phone", ALL, some.clone(), false),
            (&one, ALL, some, false),
            ("phone", &["entities"][..], whole.clone(), false),
            (&one, &["entities"][..], whole.clone(), false),
            (CALENDAR, ALL, whole, false),
        ]
        .into_iter()
        .enumerate()
        {
            grant(root, kinds, scope);
            let name = name(root, folder.split('/').next().unwrap(), KEYS[1]);
            let locked = shut(root, folder, || suggest(&name, &format!("shut-{at}")));
            let away = root.join("away");
            fs::rename(day.join(folder), &away).unwrap();
            let absent = suggest(&name, &format!("absent-{at}"));
            fs::rename(&away, day.join(folder)).unwrap();
            if told {
                let unreadable =
                    matches!(locked, Err(DispatchError::Tool(ToolError::FileUnreadable)));
                assert!(unreadable, "{locked:?}");
            } else {
                assert_eq!(format!("{locked:?}"), format!("{absent:?}"), "{at}");
            }
            if kinds == ALL {
                assert_eq!(absent.unwrap()["status"], "refused");
            }
        }
    }

    /// One recording that can't be looked at doesn't hide the rest of its source.
    #[test]
    fn a_recording_opens_beside_one_that_cant_be_read() {
        let journal = two_streams();
        let root = journal.path();
        let day = root.join("chronicle").join(DAY);
        fs::create_dir_all(day.join("aside/inside")).unwrap();
        for link in ["phone/110000_300", "110000_300"] {
            std::os::unix::fs::symlink(day.join("aside/inside"), day.join(link)).unwrap();
        }
        for scope in [
            ReadScope::WholeJournal,
            ReadScope::Facets {
                ids: vec![WORK.to_owned()],
            },
        ] {
            grant(root, ALL, scope);
            let phone = name(root, "phone", KEYS[1]);
            let read = shut(root, "aside", || read(root, "get_transcript", &phone));
            assert!(read.unwrap().to_string().contains("phone words"));
        }
        grant(root, ALL, ReadScope::WholeJournal);
        for stream in ["phone", solstone_core_journal_io::paths::DEFAULT_STREAM] {
            let linked = name(root, stream, "110000_300");
            let linked = shut(root, "aside", || read(root, "get_transcript", &linked));
            assert!(
                matches!(linked, Err(DispatchError::Tool(ToolError::FileUnreadable))),
                "{stream}: {linked:?}"
            );
        }
    }

    /// One recording that can't be opened, by each way to ask for it: in the
    /// list, by name, by an earlier search, and as an activity's source.
    #[test]
    fn one_recording_that_cant_be_read_is_said_to_the_whole_journal_alone() {
        let journal = two_streams();
        let root = journal.path();
        let one = format!("phone/{}", KEYS[1]);
        let away = root.join("away");
        let place = root.join("chronicle").join(DAY).join(&one);
        activities(
            root,
            "work",
            &[
                json!({"id": "call_1", "activity": "meeting", "title": "Call",
                "stream": "phone", "segments": [KEYS[1]], "created_at": 2}),
                json!({"id": "walk_1", "activity": "walking", "title": "Walk",
                "segments": ["110000_300", KEYS[1]], "created_at": 1}),
            ],
        );
        spoken(root, "110000_300", Some("health"), "walk words");
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        for whole in [true, false] {
            let ids = vec![WORK.to_owned()];
            let scope = match whole {
                true => ReadScope::WholeJournal,
                false => ReadScope::Facets { ids },
            };
            grant(root, ALL, scope);
            let listed = wire(root, "list_activities", json!({"day": DAY})).unwrap();
            let call = (listed["activities"].as_array().unwrap().iter())
                .find(|row| row["title"] == "Call")
                .unwrap()["reference"]
                .as_str()
                .unwrap();
            // Whether each activity's row says its sources are out of reach.
            let marks = || {
                let listed = wire(root, "list_activities", json!({"day": DAY})).unwrap();
                (listed["activities"].as_array().unwrap().iter())
                    .map(|row| (row["title"].clone(), row["sources_unreadable"].clone()))
                    .collect::<Vec<_>>()
            };
            let found = hit(root, "phone words");
            let phone = name(root, "phone", KEYS[1]);
            let ask = || {
                [
                    read(root, "get_transcript", &phone),
                    read(root, "fetch", &found),
                    read(root, "get_activity_sources", call),
                ]
            };
            for open in ask() {
                let open = open.unwrap().to_string();
                assert!(open.contains("phone words"), "{open}");
            }
            let (lists, locked) = shut(root, &one, || ((answers(root), marks()), ask()));
            let morning = json!({"day": DAY, "time_from": "09:00", "time_to": "09:30"});
            let morning = shut(root, &one, || wire(root, "list_transcripts", morning));
            assert_eq!(unread(&morning.unwrap()), 0, "outside the hours asked for");
            for (what, answer) in &lists.0 {
                assert_eq!(unread(answer), u64::from(whole), "{what}: {answer}");
            }
            let absent = |name: &str| {
                let snapshot = snapshot(root);
                crate::may_see::segment_at(root, &snapshot, DAY, "phone", name).unwrap_err()
            };
            let other = shut(root, &one, || absent("120000_300"));
            assert!(matches!(other, ToolError::ReferenceNotFound), "{other:?}");
            // One whose words alone can't be opened. Its facets read, so both
            // connections may be told by its name.
            let words = format!("{one}/audio.jsonl");
            for (tool, reference, told) in
                [("get_transcript", &phone, true), ("fetch", &found, whole)]
            {
                let words = shut(root, &words, || read(root, tool, reference));
                let unreadable =
                    matches!(words, Err(DispatchError::Tool(ToolError::FileUnreadable)));
                assert!(
                    unreadable == told && (told || not_found(&words)),
                    "{tool}: {words:?}"
                );
            }
            fs::rename(&place, &away).unwrap();
            let gone = ((answers(root), marks()), ask());
            fs::rename(&away, &place).unwrap();
            if whole {
                for answer in &locked {
                    let unreadable =
                        matches!(answer, Err(DispatchError::Tool(ToolError::FileUnreadable)));
                    assert!(unreadable, "{answer:?}");
                }
            } else {
                assert_eq!(lists, gone.0);
                assert_eq!(format!("{locked:?}"), format!("{:?}", gone.1));
            }
        }
    }

    /// A day that can't be opened is said to every connection, by name as in a
    /// list: nothing of what is in it is told.
    #[test]
    fn a_day_that_cant_be_opened_is_never_a_quiet_one() {
        let journal = two_streams();
        let root = journal.path();
        let ids = vec![WORK.to_owned()];
        for scope in [ReadScope::WholeJournal, ReadScope::Facets { ids }] {
            grant(root, ALL, scope);
            let phone = name(root, "phone", KEYS[1]);
            let asked = shut(root, "", || {
                [
                    wire(root, "list_transcripts", json!({"day": DAY})),
                    read(root, "get_transcript", &phone),
                ]
            });
            for answer in asked {
                assert!(
                    matches!(answer, Err(DispatchError::Tool(ToolError::FileUnreadable))),
                    "{answer:?}"
                );
            }
        }
    }

    #[test]
    fn a_connection_limited_to_some_facets_hears_nothing_of_it() {
        let journal = two_streams();
        let root = journal.path();
        grant(
            root,
            ALL,
            ReadScope::Facets {
                ids: vec![WORK.to_owned()],
            },
        );
        let phone = name(root, "phone", KEYS[1]);
        assert!(read(root, "get_transcript", &phone).is_ok());
        let (now, named) = shut(root, "phone", || {
            (answers(root), read(root, "get_transcript", &phone))
        });
        for (what, answer) in &now {
            assert_eq!(unread(answer), 0, "{what}: {answer}");
        }
        assert!(not_found(&named), "{named:?}");
        // A folder that is gone looks the same.
        fs::remove_dir_all(root.join("chronicle").join(DAY).join("phone")).unwrap();
        assert_eq!(answers(root), now);
    }

    #[test]
    fn only_what_a_list_would_show_is_counted() {
        let journal = two_streams();
        let root = journal.path();
        let day = root.join("chronicle").join(DAY);
        let notes = "agent-memory-0123";
        let (home, glow) = ("import.home-assistant.abc", "phone_glow");
        for stream in [notes, BODY_STREAM, home, glow] {
            fs::create_dir_all(day.join(stream).join("110000_300")).unwrap();
        }
        let bound = fs::read_to_string(root.join("streams/phone_calendar.json")).unwrap();
        let bound = (bound.replace("phone_calendar", glow))
            .replace(r#""source":"calendar""#, r#""source":"glow""#);
        assert!(bound.contains(r#""glow""#), "{bound}");
        let watch = bound.replace(r#""source":"glow""#, r#""source":"watch-glow""#);
        fs::write(root.join("streams").join(format!("{glow}.json")), bound).unwrap();
        let counted = |folder: &str| {
            let list = shut(root, folder, || answers(root).swap_remove(0).1);
            unread(&list)
        };
        grant(root, ALL, ReadScope::WholeJournal);
        assert_eq!((counted("phone"), counted(notes)), (1, 0));
        assert_eq!((counted(home), counted(glow)), (0, 0), "kinds not held");
        assert_eq!(counted("phone/100000_300"), 1, "one recording");
        for shut in [&format!("{home}/110000_300"), &format!("{glow}/110000_300")] {
            assert_eq!(counted(shut), 0, "{shut}");
        }
        fs::write(root.join("streams").join(format!("{glow}.json")), watch).unwrap();
        assert_eq!(counted(glow), 0, "from a watch");
        assert_eq!(counted(BODY_STREAM), 1);
        // Naming one source asks nothing of another.
        let label = answers(root)[0].1["transcripts"][0]["source"].clone();
        let one = shut(root, BODY_STREAM, || {
            run_mcp_probe(
                root,
                CONNECTION,
                "list_transcripts",
                &json!({"day": DAY, "source": label}),
            )
        });
        assert_eq!(unread(&one.unwrap()), 0);
        hide_day(root);
        assert_eq!(counted(BODY_STREAM), 0, "body data hidden that day");
        grant(root, &["transcripts"], ReadScope::WholeJournal);
        assert_eq!((counted("phone"), counted(BODY_STREAM)), (1, 0));
        grant(root, &["transcripts", "home"], ReadScope::WholeJournal);
        assert_eq!(counted(home), 1);
    }

    /// An answer that is empty because nothing else was there to read is never
    /// called complete.
    #[test]
    fn an_empty_answer_says_when_it_couldnt_open_everything() {
        let journal = two_streams();
        let root = journal.path();
        grant(root, ALL, ReadScope::WholeJournal);
        fs::remove_dir_all(root.join("chronicle").join(DAY).join("desk")).unwrap();
        let list = json!({"day": DAY});
        let summary = json!({"day_from": DAY, "day_to": DAY, "summary": true});
        for arguments in [list, summary] {
            let answer = shut(root, "phone", || {
                run_mcp_probe(root, CONNECTION, "list_transcripts", &arguments).unwrap()
            });
            assert_eq!(answer["note"], crate::dispatch::EMPTY_BUT_UNREADABLE);
        }
    }

    /// Named by an agent, a folder it couldn't have been shown reads as not
    /// there, shut or open.
    #[test]
    fn what_a_connection_may_not_see_is_not_found_though_it_cant_be_read() {
        let journal = two_streams();
        let root = journal.path();
        let day = root.join("chronicle").join(DAY);
        let named = |folder: &str| {
            let name = name(root, folder, KEYS[1]);
            shut(root, folder, || read(root, "get_transcript", &name))
        };
        const CALENDAR: &str = "phone_calendar";
        for stream in [BODY_STREAM, CALENDAR] {
            fs::create_dir_all(day.join(stream).join(KEYS[1])).unwrap();
        }
        let told = |result: Result<Value, DispatchError>| {
            let unreadable = matches!(result, Err(DispatchError::Tool(ToolError::FileUnreadable)));
            assert!(unreadable || not_found(&result), "{result:?}");
            unreadable
        };
        grant(root, ALL, ReadScope::WholeJournal);
        assert!(told(named("phone")) && told(named(BODY_STREAM)));
        assert!(!told(named(CALENDAR)), "calendar notes");
        grant(root, &["transcripts"], ReadScope::WholeJournal);
        assert!(told(named("phone")) && !told(named(BODY_STREAM)));
        grant(root, ALL, ReadScope::WholeJournal);
        hide_day(root);
        assert!(!told(named(BODY_STREAM)), "body data hidden that day");
    }

    /// A reference from before the owner hid the day's body data says the same
    /// of a workout that can't be opened as of one that isn't there.
    #[test]
    fn a_hidden_workout_reads_as_not_there_though_it_cant_be_opened() {
        let journal = journal();
        let root = journal.path();
        const TILE: &str = "import.strava/070000_300";
        grant(root, ALL, ReadScope::WholeJournal);
        let found = hit(root, "Morning Run");
        let fetch = || read(root, "fetch", &found);
        assert!(fetch().is_ok());
        let locked = shut(root, TILE, fetch);
        assert!(
            matches!(locked, Err(DispatchError::Tool(ToolError::FileUnreadable))),
            "{locked:?}"
        );
        hide_day(root);
        let hidden = shut(root, TILE, fetch);
        assert!(not_found(&hidden), "{hidden:?}");
    }

    /// Totals over days and sources keep the ones that read.
    #[test]
    fn body_totals_keep_what_reads_and_say_what_didnt() {
        let journal = journal();
        let root = journal.path();
        grant(root, ALL, ReadScope::WholeJournal);
        let other = root.join("chronicle").join(DAY).join("import.garmin");
        fs::create_dir_all(other.join("000000_300")).unwrap();
        let range = json!({"day_from": DAY, "day_to": DAY, "include": ["body"]});
        let week = || wire(root, "get_week", range.clone()).unwrap();
        let before = week();
        let day = |answer: &Value| answer["days"][0]["summary"]["body"].clone();
        assert!(day(&before)["readings"].is_array(), "{before}");
        assert!(before.get("body_totals_note").is_none(), "{before}");
        let mut now = shut(root, "import.garmin", week);
        let note = now.as_object_mut().unwrap().remove("body_totals_note");
        assert_eq!(note, Some(json!(ToolError::FileUnreadable.agent_message())));
        assert_eq!(now["body_totals"], before["body_totals"]);
        assert_eq!(day(&now)["readings"], day(&before)["readings"]);
        assert!(day(&now)["note"].is_string(), "{now}");
        // One window, or the file in it, leaves the day's others.
        for part in ["063000_300", "063000_300/body.jsonl"] {
            let part = shut(root, &format!("{BODY_STREAM}/{part}"), week);
            assert!(part["body_totals_note"].is_string(), "{part}");
            assert!(day(&part)["readings"].is_array(), "{part}");
        }
    }
}

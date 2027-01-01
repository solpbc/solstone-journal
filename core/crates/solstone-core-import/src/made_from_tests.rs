// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::NoIndex;
use solstone_core_retention::made_from::MadeFrom;
use solstone_core_trash::Change;
use tempfile::TempDir;

use super::MadeFromIt;
use crate::email_delete::EmailDeleteError;

const DAY: &str = "20261110";
const FACET_ID: &str = "11111111-1111-4111-8111-111111111111";
const A: &str = "090000_300";
const B: &str = "090500_300";
const C: &str = "091000_300";
const D: &str = "100000_300";

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn sense(said: &str, who: &str) -> Value {
    json!({"density": "active", "content_type": "meeting", "activity_summary": said,
        "facets": [{"facet": "work", "level": "high", "activity": said}],
        "entities": [{"name": who}]})
}

fn activity(id: &str, segments: &[&str], words: &str) -> Value {
    json!({"id": id, "facet": "work", "activity": "meeting", "stream": "laptop",
        "segments": segments, "title": words, "description": words,
        "story": {"body": words}, "level_avg": 1.0, "active_entities": [],
        "destination_id": FACET_ID, "created_at": 1})
}

/// A day of `laptop` recordings: a meeting over A B C and one over D alone.
/// B and D said the secret.
fn journal() -> TempDir {
    let root = TempDir::new().unwrap();
    let root_path = root.path();
    write(
        root_path,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        root_path,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    for (key, said, who) in [
        (A, "planning the launch", "Ann"),
        (B, "the kestrel secret", "Bob"),
        (C, "reviewing the launch", "Cat"),
        (D, "the kestrel secret again", "Dee"),
    ] {
        let dir = format!("chronicle/{DAY}/laptop/{key}");
        write(root_path, &format!("{dir}/audio.flac"), b"sound");
        write(
            root_path,
            &format!("{dir}/talents/sense.json"),
            sense(said, who).to_string().as_bytes(),
        );
    }
    let rows = [
        activity("meeting_090000_300", &[A, B, C], "the kestrel secret"),
        activity("meeting_100000_300", &[D], "the kestrel secret again"),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root_path,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    write(
        root_path,
        &format!("facets/work/activities/{DAY}/meeting_090000_300/story.md"),
        b"the kestrel secret",
    );
    root
}

fn records(root: &Path) -> Vec<Map<String, Value>> {
    solstone_core_facets::read_activity_records_strict(root, "work", DAY).unwrap()
}

fn surface() -> Surface {
    Surface::Web {
        page: Page::Transcripts,
    }
}

fn delete(root: &Path, key: &str, made: &MadeFromIt) -> solstone_core_trash::Item {
    delete_in(root, "laptop", key, made)
}

#[test]
fn overlapping_week_paths_are_refreshed_on_delete_and_recovery_even_when_missing() {
    let root = journal();
    let made = MadeFromIt::new();
    let weeks = || {
        fs::read_dir(root.path().join("indexer/todo"))
            .unwrap()
            .filter_map(|file| {
                let path = file.unwrap().path();
                let hint: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                let week = hint["key"].as_str()?.strip_prefix("reflections/weekly/")?;
                fs::remove_file(path).unwrap();
                Some(week.to_owned())
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let expected = (4..=10).map(|d| format!("202611{d:02}.md")).collect();
    let item = delete(root.path(), B, &made);
    assert_eq!(weeks(), expected);
    recover(root.path(), &item);
    assert_eq!(weeks(), expected);
}

#[test]
fn a_deleted_recordings_activities_are_made_again_from_what_remains_and_asked_for() {
    let root = journal();
    let made = MadeFromIt::new();
    let b = delete(root.path(), B, &made);
    let d = delete(root.path(), D, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());

    let rows = records(root.path());
    assert_eq!(rows.len(), 1, "the meeting over D alone goes");
    let meeting = &rows[0];
    assert_eq!(meeting["segments"], json!([A, C]));
    assert_eq!(meeting["description"], json!("reviewing the launch"));
    assert_eq!(meeting["active_entities"], json!(["Ann", "Cat"]));
    // The store titles a record from its description when it has no title.
    assert_eq!(meeting["title"], json!("reviewing the launch"));
    assert!(!meeting.contains_key("story"));
    let file = fs::read_to_string(
        root.path()
            .join(format!("facets/work/activities/{DAY}.jsonl")),
    )
    .unwrap();
    assert!(!file.contains("kestrel"), "{file}");
    assert!(
        !root
            .path()
            .join(format!("facets/work/activities/{DAY}/meeting_090000_300"))
            .exists(),
        "what its talents wrote goes with it"
    );

    // One ask for the day per delete, thawing the briefing, naming the
    // activity still there.
    let asks = solstone_core_system::owner_ask::read(root.path()).unwrap();
    assert_eq!(asks.len(), 2);
    assert!(
        asks.values()
            .all(|ask| ask.day == DAY && ask.thaw && ask.from_trash())
    );
    assert!(asks.values().any(|ask| {
        ask.to_seed
            .iter()
            .any(|asked| asked.activity == "meeting_090000_300")
    }));

    // A stop part way: the sweep runs the step again for the same item. The
    // copy kept for recover is the first one, and nothing is asked twice.
    let kept = solstone_core_trash::kept(root.path(), &b.id, "made-from.json")
        .unwrap()
        .unwrap();
    made.recordings_changed(
        root.path(),
        &b,
        Change::Detached,
        &[solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "laptop".into(),
            dir: B.into(),
        }],
    )
    .unwrap();
    assert_eq!(
        solstone_core_trash::kept(root.path(), &b.id, "made-from.json")
            .unwrap()
            .unwrap(),
        kept
    );
    assert_eq!(
        solstone_core_system::owner_ask::read(root.path())
            .unwrap()
            .len(),
        2
    );
    assert!(String::from_utf8(kept).unwrap().contains("kestrel"));

    // Recover puts each back with its recording, made again from all of it.
    for item in [&d, &b] {
        crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::attach(root.path(), kinds, &item.id, Action::Recover, surface())
        })
        .unwrap();
    }
    let rows = records(root.path());
    assert_eq!(rows.len(), 2);
    let by_id = |id: &str| rows.iter().find(|row| row["id"] == json!(id)).unwrap();
    assert_eq!(by_id("meeting_090000_300")["segments"], json!([A, B, C]));
    assert_eq!(
        by_id("meeting_090000_300")["active_entities"],
        json!(["Ann", "Bob", "Cat"])
    );
    assert_eq!(by_id("meeting_100000_300")["segments"], json!([D]));
    let asks = solstone_core_system::owner_ask::read(root.path()).unwrap();
    assert!(asks.values().filter(|ask| ask.from_trash()).count() >= 3);
}

#[test]
fn a_memory_or_body_data_asks_for_nothing() {
    let root = journal();
    let made = MadeFromIt::new();
    write(
        root.path(),
        "chronicle/20261110/import.apple_health/090000_3600/body.json",
        b"{}",
    );
    let item = solstone_core_trash::Item {
        schema: 1,
        id: "x".into(),
        state: solstone_core_trash::State::Trashed,
        unit: Unit::Segment {
            day: DAY.into(),
            stream: "import.apple_health".into(),
            segment: "090000_3600".into(),
        },
        action: Action::SegmentDelete,
        surface: surface(),
        trashed_at: String::new(),
        settled_at: None,
        erase_at: String::new(),
        paths: Vec::new(),
        bytes: 0,
        pending: None,
        label: None,
        refs: Vec::new(),
        needs: Vec::new(),
        operation: None,
        linked: false,
        stretch: None,
    };
    made.recordings_changed(
        root.path(),
        &item,
        Change::Detached,
        &[solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "import.apple_health".into(),
            dir: "090000_3600".into(),
        }],
    )
    .unwrap();
    assert!(
        solstone_core_system::owner_ask::read(root.path())
            .unwrap()
            .is_empty()
    );
    assert_eq!(records(root.path()).len(), 2);
}

fn detections(root: &Path) -> Vec<Value> {
    solstone_core_facets::read_detected_entities(root, "work", DAY).unwrap()
}

fn origin(key: &str) -> String {
    format!("{DAY}/laptop/{key}")
}

fn voice(key: &str, sentence: u64) -> solstone_core_entity::VoiceprintItem {
    solstone_core_entity::VoiceprintItem {
        embedding: vec![0.0625; 256],
        metadata: json!({"schema_version": 1, "stream_layout": "named", "day": DAY,
            "segment_key": key, "source": "audio", "stream": "laptop",
            "sentence_id": sentence, "added_at": 1, "last_seen_ts": 1}),
    }
}

fn voice_keys(root: &Path, entity: &str) -> Vec<String> {
    let Some(archive) = solstone_core_entity::load_entity_voiceprints_file(root, entity) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = archive
        .metadata
        .iter()
        .map(|row| {
            serde_json::from_str::<Value>(row).unwrap()["segment_key"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    keys.sort();
    keys
}

#[test]
fn what_a_recording_found_and_the_voices_drawn_from_it_leave_with_it_and_come_back() {
    let root = journal();
    let rows = [
        json!({"id": "bob", "type": "Person", "name": "Bob", "description": "said the kestrel secret",
            "described_by": origin(B), "segments": [origin(B)], "updated_at": 1}),
        json!({"id": "ann", "type": "Person", "name": "Ann", "description": "heard the kestrel secret",
            "described_by": origin(B), "segments": [origin(A), origin(B)], "updated_at": 1}),
        json!({"id": "cat", "type": "Person", "name": "Cat", "description": "reviewed it",
            "described_by": origin(C), "segments": [origin(B), origin(C)], "updated_at": 1}),
        json!({"id": "eve", "type": "Person", "name": "Eve", "description": "added by the owner",
            "updated_at": 1}),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root.path(),
        &format!("facets/work/entities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    let encoder = solstone_core_entity::EncoderIdentity {
        id: "unresolved".into(),
        sha256: "0".repeat(64),
        width: 256,
    };
    for id in ["bob", "ann"] {
        solstone_core_entity::save_entity_identity(
            root.path(),
            id,
            &json!({"id": id, "name": id, "type": "Person"}),
            None,
        )
        .unwrap();
    }
    solstone_core_entity::save_voiceprints_batch(
        root.path(),
        "bob",
        &[voice(A, 1), voice(B, 2)],
        &encoder,
    )
    .unwrap();
    solstone_core_entity::save_voiceprints_batch(root.path(), "ann", &[voice(B, 3)], &encoder)
        .unwrap();

    let made = MadeFromIt::new();
    let b = delete(root.path(), B, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());

    let after = detections(root.path());
    let by_name =
        |rows: &[Value], name: &str| rows.iter().find(|row| row["name"] == json!(name)).cloned();
    assert!(
        by_name(&after, "Bob").is_none(),
        "found only in it: gone with it"
    );
    let ann = by_name(&after, "Ann").unwrap();
    assert_eq!(ann["segments"], json!([origin(A)]));
    assert_eq!(ann["description"], "", "it may quote what left");
    let cat = by_name(&after, "Cat").unwrap();
    assert_eq!(cat["segments"], json!([origin(C)]));
    assert_eq!(
        cat["description"], "reviewed it",
        "a remaining recording wrote it"
    );
    assert_eq!(
        by_name(&after, "Eve").unwrap()["description"],
        "added by the owner"
    );
    assert_eq!(voice_keys(root.path(), "bob"), vec![A.to_owned()]);
    assert!(voice_keys(root.path(), "ann").is_empty());

    // A detection still running for it when it left writes nothing.
    solstone_core_facets::upsert_detection_segment(
        root.path(),
        "work",
        DAY,
        &origin(B),
        &[solstone_core_facets::DetectedEntityInput {
            entity_type: "Person".into(),
            name: "Bob".into(),
            description: "the kestrel secret".into(),
        }],
    )
    .unwrap();
    assert!(by_name(&detections(root.path()), "Bob").is_none());

    crate::trash_kinds::with_kinds(root.path(), |kinds| {
        solstone_core_trash::attach(root.path(), kinds, &b.id, Action::Recover, surface())
    })
    .unwrap();
    let back = detections(root.path());
    assert_eq!(
        by_name(&back, "Bob").unwrap()["segments"],
        json!([origin(B)])
    );
    let ann = by_name(&back, "Ann").unwrap();
    assert_eq!(ann["segments"], json!([origin(A), origin(B)]));
    assert_eq!(ann["description"], "heard the kestrel secret");
    assert_eq!(
        by_name(&back, "Cat").unwrap()["segments"],
        json!([origin(B), origin(C)])
    );
    assert_eq!(
        voice_keys(root.path(), "bob"),
        vec![A.to_owned(), B.to_owned()]
    );
    assert_eq!(voice_keys(root.path(), "ann"), vec![B.to_owned()]);
}

const MEMORY: &str = "091500_1";

fn memory_stream() -> String {
    format!("agent-memory-{}", "ab".repeat(32))
}

/// The day's journal plus one agent memory: `word` found only in it, and
/// Ann found in it and in A.
fn memory_journal() -> (TempDir, String) {
    let root = journal();
    let stream = memory_stream();
    write(
        root.path(),
        &format!("chronicle/{DAY}/{stream}/{MEMORY}/memory.md"),
        b"saved a test note on the owner's word",
    );
    let noted = format!("{DAY}/{stream}/{MEMORY}");
    let rows = [
        json!({"id": "word", "type": "Tool", "name": "word", "description": "used to save the test note",
            "described_by": noted, "segments": [noted], "updated_at": 1}),
        json!({"id": "ann", "type": "Person", "name": "Ann", "description": "planned the launch",
            "described_by": origin(A), "segments": [noted, origin(A)], "updated_at": 1}),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root.path(),
        &format!("facets/work/entities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    (root, noted)
}

fn delete_memory(root: &Path, made: &dyn MadeFrom) -> solstone_core_trash::Item {
    solstone_core_retention::recording_trash::Recordings::new(&NoIndex, made)
        .trash(
            root,
            &solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: memory_stream(),
                dir: MEMORY.into(),
            },
            Unit::Memory {
                day: DAY.into(),
                segment: MEMORY.into(),
            },
            Action::MemoryDelete,
            surface(),
        )
        .unwrap()
}

fn recover(root: &Path, item: &solstone_core_trash::Item) {
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::attach(root, kinds, &item.id, Action::Recover, surface())
    })
    .unwrap();
}

fn by_name(rows: &[Value], name: &str) -> Option<Value> {
    rows.iter().find(|row| row["name"] == json!(name)).cloned()
}

#[test]
fn what_an_agents_memory_found_leaves_with_it_and_comes_back() {
    let (root, noted) = memory_journal();
    let made = MadeFromIt::new();
    let item = delete_memory(root.path(), &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());

    let after = detections(root.path());
    assert!(by_name(&after, "word").is_none(), "found only in it: gone");
    assert_eq!(
        by_name(&after, "Ann").unwrap()["segments"],
        json!([origin(A)])
    );
    // Nothing else is re-made from a memory, and nothing is asked for.
    assert_eq!(records(root.path()).len(), 2);
    assert!(
        solstone_core_system::owner_ask::read(root.path())
            .unwrap()
            .is_empty()
    );

    recover(root.path(), &item);
    let back = detections(root.path());
    assert_eq!(by_name(&back, "word").unwrap()["segments"], json!([noted]));
    assert_eq!(
        by_name(&back, "Ann").unwrap()["segments"],
        json!([noted, origin(A)])
    );
}

#[test]
fn a_memory_trashed_before_this_drops_what_it_found_when_recovered_and_deleted_again() {
    let (root, noted) = memory_journal();
    // As before: the memory left and what it found stayed.
    let earlier = delete_memory(
        root.path(),
        &solstone_core_retention::made_from::NothingMade,
    );
    assert_eq!(
        by_name(&detections(root.path()), "word").unwrap()["segments"],
        json!([noted])
    );

    recover(root.path(), &earlier);
    let made = MadeFromIt::new();
    delete_memory(root.path(), &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());
    let after = detections(root.path());
    assert!(by_name(&after, "word").is_none());
    assert_eq!(
        by_name(&after, "Ann").unwrap()["segments"],
        json!([origin(A)])
    );
}

#[test]
fn erasing_a_recording_takes_a_late_runs_outputs_and_the_old_words_of_a_correction() {
    let root = journal();
    // The owner corrected the title of the meeting over A B C, before B went.
    let mut rows = records(root.path());
    let meeting = rows
        .iter_mut()
        .find(|row| row["id"] == json!("meeting_090000_300"))
        .unwrap();
    meeting.insert("title".into(), json!("my own title"));
    meeting.insert(
        "edits".into(),
        json!([{"timestamp": "2026-11-01T00:00:00Z", "actor": "owner:update",
            "fields": ["title"], "note": "", "set": {"title": "my own title"},
            "before": {"title": "the kestrel secret"}}]),
    );
    let text: String = rows
        .iter()
        .map(|row| format!("{}\n", Value::Object(row.clone())))
        .collect();
    write(
        root.path(),
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );

    let made = MadeFromIt::new();
    let b = delete(root.path(), B, &made);
    // A run going at the delete wrote into its place afterwards.
    let place = root.path().join(format!("chronicle/{DAY}/laptop/{B}"));
    write(
        root.path(),
        &format!("chronicle/{DAY}/laptop/{B}/talents/sense.json"),
        b"the kestrel secret",
    );
    assert!(place.join("talents").exists());

    crate::trash_kinds::with_kinds(root.path(), |kinds| {
        solstone_core_trash::erase(root.path(), kinds, &b.id, Action::Erase, surface())
    })
    .unwrap();
    let left: Vec<String> = fs::read_dir(&place)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| !name.ends_with(".lock"))
        .collect();
    assert_eq!(left, vec!["tombstone.json".to_owned()]);

    let meeting = records(root.path())
        .into_iter()
        .find(|row| row["id"] == json!("meeting_090000_300"))
        .unwrap();
    assert_eq!(meeting["title"], "my own title", "the correction stays");
    assert!(meeting["edits"][0].get("before").is_none());
    assert!(
        !fs::read_to_string(
            root.path()
                .join(format!("facets/work/activities/{DAY}.jsonl"))
        )
        .unwrap()
        .contains("\"the kestrel secret\"")
    );
    let refused = solstone_core_facets::remove_activity_edit(
        root.path(),
        "work",
        DAY,
        "meeting_090000_300",
        0,
        "2026-11-01T00:00:00Z",
        "owner:update",
        "2026-11-20T00:00:00Z",
    );
    assert!(
        matches!(
            refused,
            Err(solstone_core_facets::ActivityRecordStoreError::EditRefused(
                solstone_core_facets::EditRefusal::NotRecorded
            ))
        ),
        "{refused:?}"
    );
}

#[test]
fn a_recover_brings_back_only_its_own_and_the_owners_words_stay() {
    let root = journal();
    let rows = [
        json!({"id": "dee", "type": "Person", "name": "Dee", "description": "my own note",
            "described_by": "owner", "segments": [origin(A), origin(B)], "updated_at": 1}),
        json!({"id": "fay", "type": "Person", "name": "Fay", "description": "said it last",
            "described_by": origin(D), "segments": [origin(A), origin(B), origin(D)], "updated_at": 1}),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root.path(),
        &format!("facets/work/entities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    solstone_core_entity::save_entity_identity(
        root.path(),
        "bob",
        &json!({"id": "bob", "name": "bob", "type": "Person"}),
        None,
    )
    .unwrap();
    let encoder = solstone_core_entity::EncoderIdentity {
        id: "unresolved".into(),
        sha256: "0".repeat(64),
        width: 256,
    };

    let made = MadeFromIt::new();
    let b = delete(root.path(), B, &made);
    let by_name = |name: &str| {
        detections(root.path())
            .into_iter()
            .find(|row| row["name"] == json!(name))
            .unwrap()
    };
    assert_eq!(by_name("Dee")["description"], "my own note");
    assert_eq!(by_name("Dee")["segments"], json!([origin(A)]));

    // A voice heard in it, saved by a run that read it before it left, isn't.
    let saved =
        solstone_core_entity::save_voiceprints_batch(root.path(), "bob", &[voice(B, 9)], &encoder)
            .unwrap();
    assert_eq!(saved, 0);
    assert!(voice_keys(root.path(), "bob").is_empty());

    let _d = delete(root.path(), D, &made);
    assert_eq!(by_name("Fay")["segments"], json!([origin(A)]));
    crate::trash_kinds::with_kinds(root.path(), |kinds| {
        solstone_core_trash::attach(root.path(), kinds, &b.id, Action::Recover, surface())
    })
    .unwrap();
    let fay = by_name("Fay");
    assert_eq!(
        fay["segments"],
        json!([origin(A), origin(B)]),
        "D is still in the trash"
    );
    assert_eq!(
        fay["description"], "",
        "D wrote it, and D is still in the trash"
    );
    assert_eq!(by_name("Dee")["description"], "my own note");
}

#[test]
fn default_stream_suffixed_activities_and_anchored_user_rows_trash_and_recover() {
    let root = TempDir::new().unwrap();
    let root_path = root.path();
    write(
        root_path,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        root_path,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    for (dir_name, said, who) in [
        (A, "planning the launch", "Ann"),
        (B, "the kestrel secret", "Bob"),
        ("091000_300_summary", "reviewing the launch", "Cat"),
        (D, "the kestrel secret again", "Dee"),
    ] {
        let dir = format!("chronicle/{DAY}/{dir_name}");
        write(root_path, &format!("{dir}/audio.flac"), b"sound");
        write(
            root_path,
            &format!("{dir}/talents/sense.json"),
            sense(said, who).to_string().as_bytes(),
        );
    }
    let default_activity = |id: &str, segments: &[&str], words: &str| {
        json!({
            "id": id, "facet": "work", "activity": "meeting",
            "segments": segments, "title": words, "description": words,
            "story": {"body": words},
            "participation_said": [{"name": "Bob", "quote": words}],
            "level_avg": 1.0, "active_entities": [],
            "destination_id": FACET_ID, "created_at": 1
        })
    };
    let user_anchored = json!({
        "id": "meeting_user_anchor", "facet": "work", "activity": "meeting",
        "source": "user", "segments": [D],
        "title": "Owner manual title", "description": "Owner manual words",
        "details": "Keep this note", "active_entities": [], "created_at": 2
    });
    let rows = [
        default_activity("meeting_090000_300", &[A, B, C], "the kestrel secret"),
        default_activity("meeting_100000_300", &[D], "the kestrel secret again"),
        user_anchored,
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root_path,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );

    let trash_default = |key: &str, made: &MadeFromIt| {
        let path = format!("chronicle/{DAY}/{key}");
        let (item, _) = crate::segment_trash::trash_segment(
            root_path,
            &NoIndex,
            made,
            Unit::Segment {
                day: DAY.into(),
                stream: solstone_core_journal_io::DEFAULT_STREAM.into(),
                segment: key.into(),
            },
            path,
            Action::SegmentDelete,
            surface(),
        )
        .unwrap();
        item
    };

    let made = MadeFromIt::new();
    let b_item = trash_default(B, &made);
    let d_item = trash_default(D, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());

    // Search hiding detects gone _default segments on streamless records.
    let stale_default = default_activity("stale", &[B], "kestrel")
        .as_object()
        .unwrap()
        .clone();
    assert!(solstone_core_segment::record_names_gone_segment(
        root_path,
        DAY,
        &stale_default
    ));

    let rows = records(root_path);
    assert_eq!(
        rows.len(),
        2,
        "single-segment _default row goes, user row stays"
    );
    fn by_id<'a>(rows: &'a [Map<String, Value>], id: &str) -> &'a Map<String, Value> {
        rows.iter().find(|row| row["id"] == json!(id)).unwrap()
    }
    let meeting = by_id(&rows, "meeting_090000_300");
    assert_eq!(meeting["segments"], json!([A, C]));
    assert_eq!(meeting["description"], json!("reviewing the launch"));
    assert_eq!(meeting["active_entities"], json!(["Ann", "Cat"]));
    assert!(!meeting.contains_key("participation_said"));
    assert!(!meeting.contains_key("story"));

    let manual = by_id(&rows, "meeting_user_anchor");
    assert_eq!(manual["segments"], json!([]));
    assert_eq!(manual["title"], json!("Owner manual title"));
    assert_eq!(manual["description"], json!("Owner manual words"));
    assert_eq!(manual["details"], json!("Keep this note"));

    let file =
        fs::read_to_string(root_path.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap();
    assert!(!file.contains("kestrel"), "{file}");

    // Recover both B and D: multi-segment row restores B, single-segment row returns,
    // and segment-anchored source: "user" row regains its restored segment link [D].
    for item in [&b_item, &d_item] {
        crate::trash_kinds::with_kinds(root_path, |kinds| {
            solstone_core_trash::attach(root_path, kinds, &item.id, Action::Recover, surface())
        })
        .unwrap();
    }
    let restored = records(root_path);
    assert_eq!(restored.len(), 3);
    assert_eq!(
        by_id(&restored, "meeting_090000_300")["segments"],
        json!([A, B, C])
    );
    assert_eq!(
        by_id(&restored, "meeting_090000_300")["active_entities"],
        json!(["Ann", "Bob", "Cat"])
    );
    assert_eq!(
        by_id(&restored, "meeting_100000_300")["segments"],
        json!([D])
    );
    let restored_manual = by_id(&restored, "meeting_user_anchor");
    assert_eq!(restored_manual["segments"], json!([D]));
    assert_eq!(restored_manual["title"], json!("Owner manual title"));
    assert_eq!(restored_manual["description"], json!("Owner manual words"));
}

#[test]
fn experience_cascades_on_trash_recovers_on_untrash_and_scrubs_on_erase() {
    use solstone_core_facets::{
        ActivityRef, ComposedExperienceUpdate, ExperienceActivitiesMutation, ExperienceDirectPatch,
        ExperienceMoment, apply_composed_experience, create_owner_experience, load_experiences,
        mutate_experience_activities, update_experience_direct,
    };

    let root = journal();
    let root_path = root.path();

    // Experience 1 spans two activities: A/B/C and D, with owner-held title and two moments.
    let exp_two = create_owner_experience(
        root_path,
        "work",
        vec![
            ActivityRef {
                day: DAY.to_owned(),
                stream: "laptop".to_owned(),
                id: "meeting_090000_300".to_owned(),
                facet: None,
            },
            ActivityRef {
                day: DAY.to_owned(),
                stream: "laptop".to_owned(),
                id: "meeting_100000_300".to_owned(),
                facet: None,
            },
        ],
        Some("Launch day".to_owned()),
        Some("Original summary".to_owned()),
        "owner",
        "2026-11-10T12:00:00Z",
    )
    .unwrap();
    apply_composed_experience(
        root_path,
        &experience(root_path, &exp_two.id).unwrap(),
        ComposedExperienceUpdate {
            title: "Launch day".to_owned(),
            summary: "Planning and follow-up.".to_owned(),
            locations: vec![],
            entity_refs: vec![],
            moments: vec![
                ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: "2026-11-10 09:00".to_owned(),
                    ended_at: "2026-11-10 09:15".to_owned(),
                    summary: "Planning session.".to_owned(),
                    activity_refs: vec![ActivityRef {
                        day: DAY.to_owned(),
                        stream: "laptop".to_owned(),
                        id: "meeting_090000_300".to_owned(),
                        facet: None,
                    }],
                    segment_refs: vec![format!("{DAY}/laptop/{A}")],
                    media_refs: vec![],
                },
                ExperienceMoment {
                    id: "m2".to_owned(),
                    started_at: "2026-11-10 10:00".to_owned(),
                    ended_at: "2026-11-10 10:05".to_owned(),
                    summary: "Follow-up containing kestrel secret.".to_owned(),
                    activity_refs: vec![ActivityRef {
                        day: DAY.to_owned(),
                        stream: "laptop".to_owned(),
                        id: "meeting_100000_300".to_owned(),
                        facet: None,
                    }],
                    segment_refs: vec![format!("{DAY}/laptop/{D}")],
                    media_refs: vec![],
                },
            ],
            started_at: None,
            ended_at: None,
        },
        "2026-11-10T12:05:00Z",
    )
    .unwrap()
    .unwrap();
    // Stamp an owner edit so `edits[].before` carries previous summary text (exercising erase scrub).
    update_experience_direct(
        root_path,
        "work",
        DAY,
        &exp_two.id,
        ExperienceDirectPatch {
            title: Some("Owner held launch day".to_owned()),
            summary: Some("Edited summary".to_owned()),
            ..Default::default()
        },
        "owner",
        "2026-11-10T12:10:00Z",
    )
    .unwrap();

    // Experience 2 depends solely on segment D -> must retire when D is trashed.
    let exp_one = create_owner_experience(
        root_path,
        "work",
        vec![ActivityRef {
            day: DAY.to_owned(),
            stream: "laptop".to_owned(),
            id: "meeting_100000_300".to_owned(),
            facet: None,
        }],
        Some("Solo D meeting".to_owned()),
        Some("Only segment D.".to_owned()),
        "owner",
        "2026-11-10T12:01:00Z",
    )
    .unwrap();

    // With nothing changed in between, both come back exactly as they were.
    let made = MadeFromIt::new();
    let rows = || {
        let mut rows = load_experiences(root_path, "work", DAY, false).unwrap();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    };
    let recover = |item: &solstone_core_trash::Item| {
        crate::trash_kinds::with_kinds(root_path, |kinds| {
            solstone_core_trash::attach(root_path, kinds, &item.id, Action::Recover, surface())
        })
        .unwrap();
    };
    let before = rows();
    recover(&delete(root_path, D, &made));
    // The one still showing changed in between, and its number never goes back.
    let mut after = rows();
    for (row, was) in after.iter_mut().zip(&before) {
        assert!(row.revision >= was.revision);
        row.revision = was.revision;
    }
    assert_eq!(after, before);

    let d_item = delete(root_path, D, &made);

    // After trashing D: exp_one is retired, exp_two keeps meeting_090000_300 + m1 + owner-held title,
    // drops m2, and enqueues an OwnerAsk experience_compose!
    let after_trash = load_experiences(root_path, "work", DAY, false).unwrap();
    assert_eq!(after_trash.len(), 1);
    assert_eq!(after_trash[0].id, exp_two.id);
    assert_eq!(after_trash[0].title, "Owner held launch day");
    assert_eq!(after_trash[0].activities.len(), 1);
    assert_eq!(after_trash[0].activities[0].id, "meeting_090000_300");
    assert_eq!(after_trash[0].moments.len(), 1);
    assert_eq!(after_trash[0].moments[0].id, "m1");
    let asks = solstone_core_system::owner_ask::read(root_path).unwrap();
    assert!(
        asks.values().any(|ask| {
            ask.day == DAY
                && ask.experiences.iter().any(|e| {
                    e.facet == "work" && e.anchor_day == DAY && e.experience_id == exp_two.id
                })
        }),
        "expected OwnerAsk for surviving experience after trash cascade, got {asks:?}"
    );

    // The owner renames the one still showing, and adds an activity and a moment to it.
    let walk = ActivityRef {
        day: DAY.to_owned(),
        stream: "laptop".to_owned(),
        id: "walk_140000_300".to_owned(),
        facet: None,
    };
    mutate_experience_activities(
        root_path,
        "work",
        DAY,
        &exp_two.id,
        ExperienceActivitiesMutation {
            add: vec![walk.clone()],
            remove: vec![],
            note: None,
        },
        "owner",
        "2026-11-10T12:55:00Z",
    )
    .unwrap();
    let mut moments = load_experiences(root_path, "work", DAY, false)
        .unwrap()
        .into_iter()
        .find(|e| e.id == exp_two.id)
        .unwrap()
        .moments;
    let mut mine = moments[0].clone();
    mine.id = "mine".to_owned();
    mine.summary = "Coffee after.".to_owned();
    moments.push(mine.clone());
    let edited = update_experience_direct(
        root_path,
        "work",
        DAY,
        &exp_two.id,
        ExperienceDirectPatch {
            title: Some("Renamed since".to_owned()),
            moments: Some(moments),
            ..Default::default()
        },
        "owner",
        "2026-11-10T13:00:00Z",
    )
    .unwrap();

    // Recover D -> both experiences return, with what the owner changed since.
    recover(&d_item);
    let restored = load_experiences(root_path, "work", DAY, false).unwrap();
    assert_eq!(restored.len(), 2);
    assert!(restored.iter().any(|e| e.id == exp_one.id));
    let restored_two = restored.iter().find(|e| e.id == exp_two.id).unwrap();
    assert_eq!(restored_two.activities.len(), 3);
    assert!(restored_two.activities.contains(&walk));
    assert_eq!(restored_two.moments.len(), 3);
    assert!(restored_two.moments.contains(&mine));
    assert_eq!(restored_two.title, "Renamed since");
    assert_eq!(restored_two.summary, "Edited summary");
    assert!(restored_two.owner_holds.title && restored_two.owner_holds.summary);
    assert_eq!(restored_two.edits.last(), edited.edits.last());
    assert!(restored_two.revision > edited.revision);

    // Trash D again and erase it -> edit `before` history scrubbed on disk.
    let d_item_2 = delete(root_path, D, &made);
    crate::trash_kinds::with_kinds(root_path, |kinds| {
        solstone_core_trash::erase(root_path, kinds, &d_item_2.id, Action::Erase, surface())
    })
    .unwrap();
    let raw_after_erase =
        fs::read_to_string(root_path.join(format!("facets/work/experiences/{DAY}.jsonl"))).unwrap();
    assert!(
        !raw_after_erase.contains("Original summary"),
        "expected erased before-values scrubbed: {raw_after_erase}"
    );
}

fn delete_in(root: &Path, stream: &str, dir: &str, made: &MadeFromIt) -> solstone_core_trash::Item {
    let path = format!("chronicle/{DAY}/{stream}/{dir}");
    let (item, _) = crate::segment_trash::trash_segment(
        root,
        &NoIndex,
        made,
        Unit::Segment {
            day: DAY.into(),
            stream: stream.into(),
            segment: dir.into(),
        },
        path,
        Action::SegmentDelete,
        surface(),
    )
    .unwrap();
    item
}

#[test]
fn streamless_named_stream_trash_recover_erase_lifecycle() {
    use solstone_core_facets::{ActivityRef, create_owner_experience, load_experiences};

    let root = TempDir::new().unwrap();
    let root_path = root.path();
    write(
        root_path,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        root_path,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    let seed_seg = |stream: &str, dir: &str, said: &str, who: &str| {
        write(
            root_path,
            &format!("chronicle/{DAY}/{stream}/{dir}/audio.flac"),
            b"sound",
        );
        write(
            root_path,
            &format!("chronicle/{DAY}/{stream}/{dir}/talents/sense.json"),
            sense(said, who).to_string().as_bytes(),
        );
    };
    seed_seg("phone", A, "phone secret talk", "Bob");
    seed_seg("watch", B, "watch surviving talk", "Cat");
    seed_seg("laptop", A, "laptop colliding talk", "Dan");
    seed_seg("import.audio", C, "imported audio secret", "Eve");

    // 1. Disjoint multi-stream row omitting BOTH "stream" and "facet", with edit history.
    let multi = json!({
        "id": "meeting_multi",
        "activity": "meeting",
        "segments": [A, B],
        "title": "Owner held title",
        "description": "phone secret talk",
        "story": {"body": "phone secret story"},
        "level_avg": 3.0,
        "active_entities": ["Bob"],
        "edits": [{
            "actor": "owner:web",
            "fields": ["title"],
            "timestamp": "2026-11-10T09:00:00Z",
            "before": {"title": "phone secret before"}
        }],
        "destination_id": FACET_ID,
        "created_at": 1
    });
    // 2. Single-segment row omitting BOTH "stream" and "facet".
    let single = json!({
        "id": "meeting_single",
        "activity": "meeting",
        "segments": [A],
        "title": "phone secret single",
        "description": "phone secret talk",
        "level_avg": 3.0,
        "active_entities": ["Bob"],
        "destination_id": FACET_ID,
        "created_at": 2
    });
    // 3. Streamless source: "user" row pointing at A.
    let user_row = json!({
        "id": "user_note_a",
        "source": "user",
        "activity": "note",
        "segments": [A],
        "title": "Owner manual note",
        "destination_id": FACET_ID,
        "created_at": 3
    });
    // 4. Streamless row backed by import.audio/C.
    let import_row = json!({
        "id": "meeting_import",
        "activity": "meeting",
        "segments": [C],
        "title": "imported audio secret",
        "description": "imported audio secret",
        "level_avg": 3.0,
        "active_entities": ["Eve"],
        "destination_id": FACET_ID,
        "created_at": 4
    });
    let text: String = [&multi, &single, &user_row, &import_row]
        .iter()
        .map(|row| format!("{row}\n"))
        .collect();
    write(
        root_path,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    let multi_story = root_path.join(format!(
        "facets/work/activities/{DAY}/meeting_multi/story.md"
    ));
    write(
        root_path,
        &format!("facets/work/activities/{DAY}/meeting_multi/story.md"),
        b"phone secret story",
    );

    // Experience referencing single-segment streamless activity with explicit empty stream "".
    let exp = create_owner_experience(
        root_path,
        "work",
        vec![ActivityRef {
            day: DAY.to_owned(),
            stream: String::new(),
            id: "meeting_single".to_owned(),
            facet: None,
        }],
        Some("Streamless solo exp".to_owned()),
        Some("Summary".to_owned()),
        "owner",
        "2026-11-10T12:00:00Z",
    )
    .unwrap();
    assert_eq!(
        load_experiences(root_path, "work", DAY, false)
            .unwrap()
            .len(),
        1
    );

    let made = MadeFromIt::new();
    let item = delete_in(root_path, "phone", A, &made);

    let after = records(root_path);
    let narrowed = after
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("meeting_multi"))
        .expect("disjoint omitted-facet row survives narrowing");
    assert_eq!(narrowed["segments"], json!([B]));
    assert!(!narrowed.contains_key("facet"));
    assert_eq!(narrowed["description"], json!("watch surviving talk"));
    assert_eq!(narrowed["active_entities"], json!(["Cat"]));
    assert!(!narrowed.contains_key("story"));
    assert!(!multi_story.exists(), "story.md must be removed");
    assert!(
        !solstone_core_segment::record_names_gone_segment(root_path, DAY, narrowed),
        "narrowed row must remain visible while tombstone stands"
    );
    assert!(
        after
            .iter()
            .all(|r| r.get("id").and_then(Value::as_str) != Some("meeting_single")),
        "single-segment colliding-key row must be removed on union rule"
    );
    let user_after = after
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("user_note_a"))
        .unwrap();
    assert_eq!(user_after["segments"], json!([]));
    assert_eq!(user_after["title"], json!("Owner manual note"));
    assert!(
        load_experiences(root_path, "work", DAY, false)
            .unwrap()
            .is_empty(),
        "experience over deleted streamless activity must retire"
    );

    let asks_before = solstone_core_system::owner_ask::read(root_path).unwrap();
    assert!(asks_before.values().any(|ask| {
        ask.day == DAY
            && ask
                .to_seed
                .iter()
                .any(|asked| asked.activity == "meeting_multi")
    }));

    // Idempotent retry of recordings_changed(Detached) keeps initial snapshot verbatim and no duplicate ask.
    let kept_first = solstone_core_trash::kept(root_path, &item.id, "made-from.json")
        .unwrap()
        .unwrap();
    made.recordings_changed(
        root_path,
        &item,
        Change::Detached,
        &[solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "phone".into(),
            dir: A.into(),
        }],
    )
    .unwrap();
    assert_eq!(
        solstone_core_trash::kept(root_path, &item.id, "made-from.json")
            .unwrap()
            .unwrap(),
        kept_first
    );
    assert_eq!(
        solstone_core_system::owner_ask::read(root_path)
            .unwrap()
            .len(),
        asks_before.len()
    );

    // Recover phone/A -> restores multi-segment, single-segment omitted-facet, user link, and experience.
    crate::trash_kinds::with_kinds(root_path, |kinds| {
        solstone_core_trash::attach(root_path, kinds, &item.id, Action::Recover, surface())
    })
    .unwrap();
    let recovered = records(root_path);
    let rec_multi = recovered
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("meeting_multi"))
        .unwrap();
    assert_eq!(rec_multi["segments"], json!([A, B]));
    let rec_single = recovered
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("meeting_single"))
        .expect("single-segment omitted-facet row must recover");
    assert_eq!(rec_single["segments"], json!([A]));
    assert!(!rec_single.contains_key("facet"));
    let rec_user = recovered
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("user_note_a"))
        .unwrap();
    assert_eq!(rec_user["segments"], json!([A]));
    assert!(
        load_experiences(root_path, "work", DAY, false)
            .unwrap()
            .iter()
            .any(|e| e.id == exp.id)
    );

    // Trash again and erase -> pre-delete edits[].before scrubbed, narrowed row stays visible.
    let item2 = delete_in(root_path, "phone", A, &made);
    crate::trash_kinds::with_kinds(root_path, |kinds| {
        solstone_core_trash::erase(root_path, kinds, &item2.id, Action::Erase, surface())
    })
    .unwrap();
    let raw =
        fs::read_to_string(root_path.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap();
    assert!(
        !raw.contains("phone secret before"),
        "before history must scrub: {raw}"
    );
    let after_erase = records(root_path);
    let post_erase_multi = after_erase
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some("meeting_multi"))
        .unwrap();
    assert!(!solstone_core_segment::record_names_gone_segment(
        root_path,
        DAY,
        post_erase_multi
    ));

    // Trash import.audio/C -> streamless import activity is removed.
    let _imp_item = delete_in(root_path, "import.audio", C, &made);
    assert!(
        records(root_path)
            .iter()
            .all(|r| r.get("id").and_then(Value::as_str) != Some("meeting_import"))
    );
}

#[test]
fn streamless_named_stream_exclusions_and_rearrival() {
    use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
    use solstone_core_format::folder::FOLDER_ACTIVITY_FILE;
    use solstone_core_segment::{NamedSegmentState, classify_named_segment_state};

    let setup_with_row = |extra_source: Option<&str>| {
        let root = TempDir::new().unwrap();
        let rp = root.path();
        write(
            rp,
            "config/journal.json",
            br#"{"setup":{"completed_at":1700000000000}}"#,
        );
        write(
            rp,
            "facets/work/facet.json",
            json!({"id": FACET_ID, "title": "work"})
                .to_string()
                .as_bytes(),
        );
        write(
            rp,
            &format!("chronicle/{DAY}/phone/{A}/audio.flac"),
            b"live",
        );
        write(
            rp,
            &format!("chronicle/{DAY}/phone/{A}/talents/sense.json"),
            sense("kept phone talk", "Ann").to_string().as_bytes(),
        );
        let mut row = json!({
            "id": "meeting_keep",
            "activity": "meeting",
            "segments": [A],
            "title": "Held title",
            "description": "kept phone talk",
            "edits": [{
                "actor": "owner:web",
                "fields": ["title"],
                "timestamp": "2026-11-10T09:00:00Z",
                "before": {"title": "original before value"}
            }],
            "destination_id": FACET_ID,
            "created_at": 1
        });
        if let Some(src) = extra_source {
            row["source"] = json!(src);
        }
        write(
            rp,
            &format!("facets/work/activities/{DAY}.jsonl"),
            format!("{row}\n").as_bytes(),
        );
        write(
            rp,
            &format!("facets/work/activities/{DAY}/meeting_keep/story.md"),
            b"kept story body",
        );
        (root, row)
    };

    let assert_all_five_intact =
        |rp: &Path, expected_row: &Value, item_id: Option<&str>, label: &str| {
            let raw =
                fs::read_to_string(rp.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap();
            assert_eq!(
                raw,
                format!("{expected_row}\n"),
                "{label}: jsonl file mutated"
            );
            assert!(
                rp.join(format!(
                    "facets/work/activities/{DAY}/meeting_keep/story.md"
                ))
                .is_file(),
                "{label}: story.md deleted"
            );
            if let Some(id) = item_id
                && let Some(bytes) = solstone_core_trash::kept(rp, id, "made-from.json").unwrap()
            {
                let text = String::from_utf8_lossy(&bytes);
                assert!(
                    !text.contains("meeting_keep"),
                    "{label}: row snapshotted in made-from.json: {text}"
                );
            }
            let asks = solstone_core_system::owner_ask::read(rp).unwrap();
            assert!(
                !asks.values().any(|ask| {
                    ask.to_seed
                        .iter()
                        .any(|asked| asked.activity == "meeting_keep")
                }),
                "{label}: unexpected AskedActivity"
            );
            assert!(
                raw.contains("original before value"),
                "{label}: edits[].before scrubbed"
            );
        };

    // Excluded streams & non-activity dirs via real trash_segment (real tree_files manifests) + erase.
    let agent_mem = format!("agent-memory-{}", "b".repeat(64));
    let excluded_cases: &[(&str, &str, &[u8], Option<&str>)] = &[
        (&agent_mem, "note.txt", b"mem", None),
        ("my_cal", "events.jsonl", b"{}", Some("calendar")),
        ("import.apple_health", "body.jsonl", b"{}", None),
        ("bank", "transaction_transcript.md", b"tx", None),
        (
            "photos",
            LIBRARY_PHOTO_RESULT,
            br#"{"status":"left_out"}"#,
            None,
        ),
        (
            "folder_x",
            &format!("talents/{FOLDER_ACTIVITY_FILE}"),
            br#"{"v":1,"folder_id":"f1","folder_name":"docs","events":[]}"#,
            None,
        ),
    ];
    for (stream, file_rel, bytes, source) in excluded_cases {
        let (root, expected) = setup_with_row(None);
        let rp = root.path();
        if let Some(src) = source {
            write(
                rp,
                &format!("streams/{stream}.json"),
                json!({
                    "name": stream, "kind": "observer", "source": src,
                    "host": null, "platform": null, "created_at": 1,
                    "last_day": null, "last_segment": null, "seq": 1
                })
                .to_string()
                .as_bytes(),
            );
        }
        write(
            rp,
            &format!("chronicle/{DAY}/{stream}/{A}/{file_rel}"),
            bytes,
        );
        let made = MadeFromIt::new();
        let item = delete_in(rp, stream, A, &made);
        assert_all_five_intact(rp, &expected, Some(&item.id), stream);
        crate::trash_kinds::with_kinds(rp, |kinds| {
            solstone_core_trash::erase(rp, kinds, &item.id, Action::Erase, surface())
        })
        .unwrap();
        assert_all_five_intact(rp, &expected, None, stream);
    }

    // Direct staged-only .removing_<seg> holding live non-activity dir -> all five intact.
    {
        let (root, expected) = setup_with_row(None);
        let rp = root.path();
        write(
            rp,
            &format!("chronicle/{DAY}/bank/.removing_{A}/transaction_transcript.md"),
            b"tx",
        );
        let item = solstone_core_trash::Item {
            id: "staged-tx".into(),
            schema: 1,
            state: solstone_core_trash::State::Trashed,
            unit: Unit::Segment {
                day: DAY.into(),
                stream: "bank".into(),
                segment: A.into(),
            },
            action: Action::SegmentDelete,
            surface: surface(),
            trashed_at: "2026-11-10T10:00:00Z".into(),
            settled_at: None,
            erase_at: String::new(),
            paths: vec![format!("chronicle/{DAY}/bank/{A}")],
            bytes: 0,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        let made = MadeFromIt::new();
        made.recordings_changed(
            rp,
            &item,
            Change::Detached,
            &[solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: "bank".into(),
                dir: A.into(),
            }],
        )
        .unwrap();
        assert_all_five_intact(rp, &expected, Some(&item.id), "staged_tx");
    }

    // File-level import_trash own_files detach (no calendar stream record; segment is Live) -> all five intact.
    {
        let (root, expected) = setup_with_row(None);
        let rp = root.path();
        write(
            rp,
            &format!("chronicle/{DAY}/import.ics/{A}/other.jsonl"),
            b"{}",
        );
        assert_eq!(
            classify_named_segment_state(rp, DAY, "import.ics", A).unwrap(),
            NamedSegmentState::Live
        );
        let item = solstone_core_trash::Item {
            id: "ics-own-file".into(),
            schema: 1,
            state: solstone_core_trash::State::Trashed,
            unit: Unit::Import {
                source: "ics".into(),
                id: "imp1".into(),
            },
            action: Action::ImportDelete,
            surface: surface(),
            trashed_at: "2026-11-10T10:00:00Z".into(),
            settled_at: None,
            erase_at: String::new(),
            paths: vec![format!("chronicle/{DAY}/import.ics/{A}/calendar_1.jsonl")],
            bytes: 0,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        let made = MadeFromIt::new();
        let target = solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "import.ics".into(),
            dir: A.into(),
        };
        made.recordings_changed(rp, &item, Change::Detached, std::slice::from_ref(&target))
            .unwrap();
        made.recordings_erased(rp, &item, std::slice::from_ref(&target))
            .unwrap();
        assert_all_five_intact(rp, &expected, Some(&item.id), "own_files");
    }

    // Streamless body record colliding with trashed named-stream recording -> all five intact.
    {
        let (root, expected) =
            setup_with_row(Some(solstone_core_format::content::BODY_RECORD_SOURCE));
        let rp = root.path();
        let made = MadeFromIt::new();
        let item = delete_in(rp, "phone", A, &made);
        assert_all_five_intact(rp, &expected, Some(&item.id), "streamless_body");
    }

    // purge_email_segments removing import.email without tombstone -> all five intact.
    {
        let (root, expected) = setup_with_row(None);
        let rp = root.path();
        let made = MadeFromIt::new();
        made.purge_email_segments(
            rp,
            "email_sync_1",
            &[solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: "import.email".into(),
                dir: A.into(),
            }],
            &[],
            &[],
        )
        .unwrap();
        assert_all_five_intact(rp, &expected, None, "purge_email");
    }

    // Whole-segment detach with concurrent re-arrival across all 4 replacement shapes:
    // (a) live activity, (b) live non-activity discarded photo, (c) non-activity tombstone with
    // cid != item.id, (d) absent -> all clear story.md, snapshot, queue OwnerAsk, scrub before.
    for shape in [
        "live-activity",
        "live-discarded-photo",
        "other-cid-tombstone",
        "absent",
    ] {
        let (root, _) = setup_with_row(None);
        let rp = root.path();
        match shape {
            "live-activity" => {
                write(
                    rp,
                    &format!("chronicle/{DAY}/photos/{A}/original.jpg"),
                    b"new",
                );
            }
            "live-discarded-photo" => {
                write(
                    rp,
                    &format!("chronicle/{DAY}/photos/{A}/{LIBRARY_PHOTO_RESULT}"),
                    br#"{"status":"left_out"}"#,
                );
            }
            "other-cid-tombstone" => {
                write(
                    rp,
                    &format!("chronicle/{DAY}/photos/{A}/tombstone.json"),
                    json!({
                        "cid": "different-item-id",
                        "manifest": [format!("chronicle/{DAY}/photos/{A}/{LIBRARY_PHOTO_RESULT}")]
                    })
                    .to_string()
                    .as_bytes(),
                );
            }
            "absent" => {}
            _ => unreachable!(),
        }
        let item = solstone_core_trash::Item {
            id: format!("rearrival-{shape}"),
            schema: 1,
            state: solstone_core_trash::State::Trashed,
            unit: Unit::Segment {
                day: DAY.into(),
                stream: "photos".into(),
                segment: A.into(),
            },
            action: Action::SegmentDelete,
            surface: surface(),
            trashed_at: "2026-11-10T10:00:00Z".into(),
            settled_at: None,
            erase_at: String::new(),
            paths: vec![format!("chronicle/{DAY}/photos/{A}")],
            bytes: 0,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        let made = MadeFromIt::new();
        let target = solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "photos".into(),
            dir: A.into(),
        };
        made.recordings_changed(rp, &item, Change::Detached, std::slice::from_ref(&target))
            .unwrap();
        assert!(
            !rp.join(format!(
                "facets/work/activities/{DAY}/meeting_keep/story.md"
            ))
            .exists(),
            "{shape}: stale story.md must be cleared"
        );
        let kept = solstone_core_trash::kept(rp, &item.id, "made-from.json")
            .unwrap()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&kept).contains("meeting_keep"),
            "{shape}: must snapshot row"
        );
        assert!(
            solstone_core_system::owner_ask::read(rp)
                .unwrap()
                .values()
                .any(|ask| ask
                    .to_seed
                    .iter()
                    .any(|asked| asked.activity == "meeting_keep")),
            "{shape}: must queue OwnerAsk"
        );
        made.forget_recordings(rp, &item).unwrap();
        made.recordings_erased(rp, &item, std::slice::from_ref(&target))
            .unwrap();
        let raw =
            fs::read_to_string(rp.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap();
        assert!(
            !raw.contains("original before value"),
            "{shape}: must scrub edits[].before"
        );
    }
}

#[cfg(unix)]
#[test]
fn streamless_named_stream_multi_target_error_and_fifo() {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
    use solstone_core_segment::{NamedSegmentState, classify_named_segment_state};

    struct RestoreMode(std::path::PathBuf, u32);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(self.1));
        }
    }

    // 1. FIFO tombstone.json and FIFO library_photo_result.json return without blocking.
    let fifo_root = TempDir::new().unwrap();
    let tomb_dir = fifo_root.path().join(format!("chronicle/{DAY}/phone/{A}"));
    fs::create_dir_all(&tomb_dir).unwrap();
    nix::unistd::mkfifo(
        &tomb_dir.join("tombstone.json"),
        nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
    )
    .unwrap();
    assert_eq!(
        classify_named_segment_state(fifo_root.path(), DAY, "phone", A).unwrap(),
        NamedSegmentState::Removed
    );
    let photo_dir = fifo_root.path().join(format!("chronicle/{DAY}/photos/{B}"));
    fs::create_dir_all(&photo_dir).unwrap();
    nix::unistd::mkfifo(
        &photo_dir.join(LIBRARY_PHOTO_RESULT),
        nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
    )
    .unwrap();
    assert_eq!(
        classify_named_segment_state(fifo_root.path(), DAY, "photos", B).unwrap(),
        NamedSegmentState::Live
    );

    // 2. Multi-target detach [T1_removed, T2_unreadable] fails before committing made-from.json.
    let probe = fifo_root.path().join("uid_probe");
    fs::write(&probe, b"").unwrap();
    if fs::metadata(&probe).unwrap().uid() == 0 {
        let _ = writeln!(
            std::io::stderr(),
            "skipping chmod 000 assertions in streamless_named_stream_multi_target_error_and_fifo: running as uid 0"
        );
        return;
    }

    let root = TempDir::new().unwrap();
    let rp = root.path();
    write(
        rp,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    write(
        rp,
        &format!("chronicle/{DAY}/phone/{A}/tombstone.json"),
        b"{}",
    );
    let locked_stream = rp.join(format!("chronicle/{DAY}/tablet"));
    fs::create_dir_all(locked_stream.join(B)).unwrap();
    let row = json!({
        "id": "meeting_a",
        "activity": "meeting",
        "segments": [A],
        "destination_id": FACET_ID,
        "created_at": 1
    });
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{row}\n").as_bytes(),
    );
    fs::set_permissions(&locked_stream, fs::Permissions::from_mode(0o000)).unwrap();
    let _guard = RestoreMode(locked_stream, 0o755);

    let item = solstone_core_trash::Item {
        id: "multi-err-item".into(),
        schema: 1,
        state: solstone_core_trash::State::Trashed,
        unit: Unit::Import {
            source: "audio".into(),
            id: "imp_err".into(),
        },
        action: Action::ImportDelete,
        surface: surface(),
        trashed_at: "2026-11-10T10:00:00Z".into(),
        settled_at: None,
        erase_at: String::new(),
        paths: vec![
            format!("chronicle/{DAY}/phone/{A}"),
            format!("chronicle/{DAY}/tablet/{B}"),
        ],
        bytes: 0,
        pending: None,
        label: None,
        refs: Vec::new(),
        needs: Vec::new(),
        operation: None,
        linked: false,
        stretch: None,
    };
    let made = MadeFromIt::new();
    let err = made
        .recordings_changed(
            rp,
            &item,
            Change::Detached,
            &[
                solstone_core_retention::receipt::Target {
                    day: DAY.into(),
                    stream: "phone".into(),
                    dir: A.into(),
                },
                solstone_core_retention::receipt::Target {
                    day: DAY.into(),
                    stream: "tablet".into(),
                    dir: B.into(),
                },
            ],
        )
        .unwrap_err();
    assert!(err.contains("tablet"), "unexpected error: {err}");
    assert!(
        solstone_core_trash::kept(rp, &item.id, "made-from.json")
            .unwrap()
            .is_none(),
        "must not freeze partial made-from.json when any target fails inspection"
    );
}

fn exp_ref(stream: &str, id: &str) -> solstone_core_facets::ActivityRef {
    solstone_core_facets::ActivityRef {
        day: DAY.to_owned(),
        stream: stream.to_owned(),
        id: id.to_owned(),
        facet: None,
    }
}

fn exp_moment(
    id: &str,
    summary: &str,
    activity_refs: Vec<solstone_core_facets::ActivityRef>,
    segment_refs: &[String],
) -> solstone_core_facets::ExperienceMoment {
    solstone_core_facets::ExperienceMoment {
        id: id.to_owned(),
        started_at: "2026-11-10 09:00".to_owned(),
        ended_at: "2026-11-10 09:10".to_owned(),
        summary: summary.to_owned(),
        activity_refs,
        segment_refs: segment_refs.to_vec(),
        media_refs: vec![],
    }
}

/// An owner-made Experience over `activities`, rewritten so its summary is
/// unheld (composed words) and it carries `moments`, holding `held` moments.
fn seed_experience(
    root: &Path,
    activities: Vec<solstone_core_facets::ActivityRef>,
    summary: &str,
    moments: Vec<solstone_core_facets::ExperienceMoment>,
    held: &[&str],
    shape: impl FnOnce(&mut solstone_core_facets::ExperienceRecord),
) -> solstone_core_facets::ExperienceRecord {
    let created = solstone_core_facets::create_owner_experience(
        root,
        "work",
        activities,
        Some("Seeded".to_owned()),
        None,
        "owner",
        "2026-11-10T12:00:00Z",
    )
    .unwrap();
    let mut rows = solstone_core_facets::load_experiences(root, "work", DAY, true).unwrap();
    let row = rows.iter_mut().find(|row| row.id == created.id).unwrap();
    row.summary = summary.to_owned();
    row.owner_holds.summary = false;
    row.owner_holds.moment_ids = held.iter().map(|id| (*id).to_owned()).collect();
    row.moments = moments;
    shape(row);
    let text: String = rows
        .iter()
        .map(|row| format!("{}\n", serde_json::to_string(row).unwrap()))
        .collect();
    write(
        root,
        &format!("facets/work/experiences/{DAY}.jsonl"),
        text.as_bytes(),
    );
    solstone_core_facets::load_experiences(root, "work", DAY, true)
        .unwrap()
        .into_iter()
        .find(|row| row.id == created.id)
        .unwrap()
}

fn experience(root: &Path, id: &str) -> Option<solstone_core_facets::ExperienceRecord> {
    solstone_core_facets::load_experiences(root, "work", DAY, true)
        .unwrap()
        .into_iter()
        .find(|row| row.id == id)
}

fn kept_experience_ids(root: &Path, item: &solstone_core_trash::Item) -> Vec<String> {
    solstone_core_trash::kept(root, &item.id, super::KEPT_EXPERIENCES)
        .unwrap()
        .map(|bytes| {
            serde_json::from_slice::<super::KeptExperiences>(&bytes)
                .unwrap()
                .records
                .into_iter()
                .map(|row| row.id)
                .collect()
        })
        .unwrap_or_default()
}

fn asked_to_compose(root: &Path, id: &str) -> bool {
    solstone_core_system::owner_ask::read(root)
        .unwrap()
        .values()
        .any(|ask| ask.experiences.iter().any(|e| e.experience_id == id))
}

/// Every file under `root`, the trash included, that holds `marker`. The
/// search index is left out: it is rebuilt from the touched files, which this
/// test does not run.
fn files_holding(root: &Path, marker: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path == root.join("indexer") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else if fs::read(&path)
                .is_ok_and(|bytes| String::from_utf8_lossy(&bytes).contains(marker))
            {
                found.push(path.display().to_string());
            }
        }
    }
    found
}

/// A legacy row naming no stream over `phone/A` and `watch/B`, a single-segment
/// one over `phone/A`, and a `laptop` row over D. "osprey" marks words only the
/// Experience holds.
fn streamless_journal() -> TempDir {
    let root = TempDir::new().unwrap();
    let rp = root.path();
    write(
        rp,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        rp,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    for (stream, key, said, who) in [
        ("phone", A, "phone talk", "Bob"),
        ("watch", B, "watch surviving talk", "Cat"),
        ("laptop", D, "laptop planning", "Dee"),
    ] {
        write(
            rp,
            &format!("chronicle/{DAY}/{stream}/{key}/audio.flac"),
            b"sound",
        );
        write(
            rp,
            &format!("chronicle/{DAY}/{stream}/{key}/talents/sense.json"),
            sense(said, who).to_string().as_bytes(),
        );
    }
    let streamless = json!({"id": "meeting_multi", "activity": "meeting", "segments": [A, B],
        "title": "phone talk", "description": "phone talk",
        "level_avg": 3.0, "active_entities": ["Bob"], "destination_id": FACET_ID, "created_at": 1});
    let single = json!({"id": "meeting_single", "activity": "meeting", "segments": [A],
        "title": "phone talk", "description": "phone talk",
        "level_avg": 3.0, "active_entities": ["Bob"], "destination_id": FACET_ID, "created_at": 2});
    let laptop = activity("meeting_laptop", &[D], "laptop planning");
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{streamless}\n{single}\n{laptop}\n").as_bytes(),
    );
    root
}

/// An Experience over the three rows of `streamless_journal`. m1 cites the
/// trashed recording by placeholder; m2 cites only watch/B and D, so only the
/// narrowed row it names can drop it; m5 is backed by the removed single row
/// and the live laptop row; m3 is held; m4 touches nothing removed.
fn seed_streamless_experience(rp: &Path) -> solstone_core_facets::ExperienceRecord {
    let multi = || exp_ref("", "meeting_multi");
    let single = || exp_ref("", "meeting_single");
    let other = || exp_ref("laptop", "meeting_laptop");
    let audio_a = format!("{DAY}/audio/{A}");
    let audio_b = format!("{DAY}/audio/{B}");
    let laptop_d = format!("{DAY}/laptop/{D}");
    seed_experience(
        rp,
        vec![multi(), single(), other()],
        "osprey summary",
        vec![
            exp_moment(
                "m1",
                "osprey moment",
                vec![multi()],
                std::slice::from_ref(&audio_a),
            ),
            exp_moment(
                "m2",
                "osprey shared",
                vec![multi(), other()],
                &[audio_b.clone(), laptop_d.clone()],
            ),
            exp_moment(
                "m3",
                "Owner held moment",
                vec![other()],
                &[audio_a.clone(), laptop_d.clone()],
            ),
            exp_moment(
                "m4",
                "laptop only moment",
                vec![other()],
                std::slice::from_ref(&laptop_d),
            ),
            exp_moment(
                "m5",
                "osprey single",
                vec![single(), other()],
                std::slice::from_ref(&laptop_d),
            ),
        ],
        &["m3"],
        |row| {
            row.edits
                .push(json!({"actor": "owner:web", "fields": ["title"],
                "timestamp": "2026-11-10T11:30:00Z", "before": {"title": "osprey before"}}));
            let mut prior = solstone_core_facets::ExperienceWordsSnapshot::from_record(row);
            prior.summary = "osprey prior".to_owned();
            row.journal_additions
                .push(solstone_core_facets::JournalAddition {
                    revision: 1,
                    timestamp: "2026-11-10T11:00:00Z".to_owned(),
                    activities: vec![multi()],
                    moment_ids: vec!["m1".to_owned()],
                    media_refs: vec![],
                    rewrote_words: true,
                    owner_started: false,
                    prior: Some(prior),
                });
        },
    )
}

fn assert_streamless_experience_cleared(rp: &Path, id: &str) {
    let after = experience(rp, id).expect("the laptop row keeps the experience");
    assert_eq!(after.summary, "", "unheld summary clears");
    let ids: Vec<&str> = after.moments.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        ["m3", "m4"],
        "moments over the narrowed or removed rows go"
    );
    assert_eq!(
        after.moments[0].segment_refs,
        vec![format!("{DAY}/laptop/{D}")],
        "the held moment loses its placeholder ref to the trashed recording"
    );
    let prior = after.journal_additions[0].prior.as_ref().unwrap();
    assert_eq!(prior.summary, "");
    let prior_ids: Vec<&str> = prior.moments.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(prior_ids, ["m3", "m4"]);
    assert!(asked_to_compose(rp, id));
}

#[test]
fn a_narrowed_streamless_activity_clears_its_experience_words_and_recovers_exactly() {
    let root = streamless_journal();
    let rp = root.path();
    let seeded = seed_streamless_experience(rp);
    let untouched_m4 = seeded.moments[3].clone();

    let made = MadeFromIt::new();
    let item = delete_in(rp, "phone", A, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());
    assert_streamless_experience_cleared(rp, &seeded.id);
    assert_eq!(experience(rp, &seeded.id).unwrap().moments[1], untouched_m4);
    assert_eq!(kept_experience_ids(rp, &item), vec![seeded.id.clone()]);

    crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::attach(rp, kinds, &item.id, Action::Recover, surface())
    })
    .unwrap();
    assert_as_it_was(rp, &seeded, "recover restores it exactly");

    let again = delete_in(rp, "phone", A, &made);
    crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::erase(rp, kinds, &again.id, Action::Erase, surface())
    })
    .unwrap();
    assert_eq!(files_holding(rp, "osprey"), Vec::<String>::new());
}

#[test]
fn a_detach_run_again_after_a_stop_still_clears_the_experience() {
    let root = streamless_journal();
    let rp = root.path();
    let seeded = seed_streamless_experience(rp);
    let made = MadeFromIt::new();
    let item = delete_in(rp, "phone", A, &made);
    // A stop after the activity re-make, before the Experience cascade: the
    // rows are already narrowed and the Experience still holds its words.
    let pre = format!("{}\n", serde_json::to_string(&seeded).unwrap());
    write(
        rp,
        &format!("facets/work/experiences/{DAY}.jsonl"),
        pre.as_bytes(),
    );
    made.recordings_changed(
        rp,
        &item,
        Change::Detached,
        &[solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: "phone".into(),
            dir: A.into(),
        }],
    )
    .unwrap();
    assert_streamless_experience_cleared(rp, &seeded.id);
}

#[test]
fn a_narrowed_activity_clears_moments_that_cite_only_its_surviving_recordings() {
    let root = journal();
    let rp = root.path();
    let meeting = || exp_ref("laptop", "meeting_090000_300");
    let solo = || exp_ref("laptop", "meeting_100000_300");
    // The composer sampled C for the moment; B, which said the secret, is not cited.
    let seeded = seed_experience(
        rp,
        vec![meeting()],
        "the kestrel secret summary",
        vec![exp_moment(
            "m1",
            "the kestrel secret moment",
            vec![meeting()],
            &[format!("{DAY}/laptop/{C}")],
        )],
        &[],
        |_| {},
    );
    let untouched = seed_experience(
        rp,
        vec![solo()],
        "the D summary",
        vec![exp_moment(
            "m1",
            "the D moment",
            vec![solo()],
            &[format!("{DAY}/laptop/{D}")],
        )],
        &[],
        |_| {},
    );

    let made = MadeFromIt::new();
    let item = delete(rp, B, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());

    let after = experience(rp, &seeded.id).unwrap();
    assert_eq!(after.summary, "");
    assert!(after.moments.is_empty(), "{:?}", after.moments);
    assert!(asked_to_compose(rp, &seeded.id));
    assert_eq!(
        experience(rp, &untouched.id).unwrap(),
        untouched,
        "an experience over no trashed recording is left alone"
    );
    assert!(!asked_to_compose(rp, &untouched.id));
    assert_eq!(kept_experience_ids(rp, &item), vec![seeded.id.clone()]);

    crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::attach(rp, kinds, &item.id, Action::Recover, surface())
    })
    .unwrap();
    assert_as_it_was(rp, &seeded, "recover restores it exactly");
}

#[test]
fn a_real_audio_stream_ref_survives_trashing_the_same_key_elsewhere() {
    let root = TempDir::new().unwrap();
    let rp = root.path();
    write(
        rp,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        rp,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    // The live `audio` segment's folder carries more than its key.
    for (stream, key) in [
        ("phone", A),
        ("phone", B),
        ("audio", &*format!("{A}_summary")),
    ] {
        write(
            rp,
            &format!("chronicle/{DAY}/{stream}/{key}/audio.flac"),
            b"sound",
        );
        write(
            rp,
            &format!("chronicle/{DAY}/{stream}/{key}/talents/sense.json"),
            sense("talk", "Ann").to_string().as_bytes(),
        );
    }
    let mut phone = activity("meeting_phone", &[A, B], "phone talk");
    phone["stream"] = json!("phone");
    let mut audio = activity("meeting_audio", &[A], "audio talk");
    audio["stream"] = json!("audio");
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{phone}\n{audio}\n").as_bytes(),
    );
    let audio_a = format!("{DAY}/audio/{A}");
    let seeded = seed_experience(
        rp,
        vec![
            exp_ref("phone", "meeting_phone"),
            exp_ref("audio", "meeting_audio"),
        ],
        "summary",
        vec![exp_moment(
            "m1",
            "Owner held moment",
            vec![exp_ref("audio", "meeting_audio")],
            std::slice::from_ref(&audio_a),
        )],
        &["m1"],
        |_| {},
    );

    let made = MadeFromIt::new();
    let _item = delete_in(rp, "phone", A, &made);

    let after = experience(rp, &seeded.id).unwrap();
    assert_eq!(after.summary, "", "the narrowed phone row touched it");
    assert_eq!(after.moments.len(), 1);
    assert_eq!(after.moments[0].segment_refs, vec![audio_a]);
}

#[test]
fn purging_an_email_narrows_its_activity_and_clears_the_experience_over_it() {
    let root = TempDir::new().unwrap();
    let rp = root.path();
    write(
        rp,
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    write(
        rp,
        "facets/work/facet.json",
        json!({"id": FACET_ID, "title": "work"})
            .to_string()
            .as_bytes(),
    );
    for key in [A, B] {
        write(
            rp,
            &format!("chronicle/{DAY}/import.email/{key}/email.md"),
            b"mail",
        );
        write(
            rp,
            &format!("chronicle/{DAY}/import.email/{key}/talents/sense.json"),
            sense("mail talk", "Ann").to_string().as_bytes(),
        );
    }
    let mut thread = activity("email_thread", &[A, B], "mail talk");
    thread["stream"] = json!("import.email");
    // The owner can edit it while the delete is on its way.
    thread["edits"] = json!([{"actor": "owner:web", "fields": ["title"],
        "timestamp": "2126-11-10T09:00:00Z", "before": {"title": "osprey mail"}}]);
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{thread}\n{{\"id\": \"cut sho").as_bytes(),
    );
    let mail = || exp_ref("import.email", "email_thread");
    // The moment cites only B; the purged A is not among its refs.
    let seeded = seed_experience(
        rp,
        vec![mail()],
        "osprey summary",
        vec![exp_moment(
            "m1",
            "osprey moment",
            vec![mail()],
            &[format!("{DAY}/import.email/{B}")],
        )],
        &[],
        |_| {},
    );
    fs::remove_dir_all(rp.join(format!("chronicle/{DAY}/import.email/{A}"))).unwrap();
    MadeFromIt::new()
        .purge_email_segments(
            rp,
            "email_sync_1",
            &[solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: "import.email".into(),
                dir: A.into(),
            }],
            &[],
            &[],
        )
        .unwrap();
    let after = experience(rp, &seeded.id).expect("B keeps the thread live");
    assert_eq!(after.summary, "");
    assert!(after.moments.is_empty(), "{:?}", after.moments);
    assert!(asked_to_compose(rp, &seeded.id));
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    assert!(!rows.contains(A), "{rows}");
    assert!(!rows.contains("osprey"), "{rows}");
}

/// Three activities over their own recordings: `alpha` over A, `bravo` over D and
/// `charlie` over C. Every word marked "heron" could only have come from `bravo`.
fn separate_activities() -> TempDir {
    let root = journal();
    let rows = [
        activity("alpha", &[A], "planning the launch"),
        activity("bravo", &[D], "heron talk"),
        activity("charlie", &[C], "reviewing the launch"),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        root.path(),
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    root
}

fn at(key: &str) -> String {
    format!("{DAY}/laptop/{key}")
}

/// An Experience over `alpha` and `bravo`: a moment of each, `m3` drawn from both,
/// and a name, places, people and old values that `bravo` had a part in.
fn seed_over_two(rp: &Path) -> solstone_core_facets::ExperienceRecord {
    seed_over(rp, &["alpha", "bravo"], |_| {})
}

fn seed_over(
    rp: &Path,
    over: &[&str],
    shape: impl FnOnce(&mut solstone_core_facets::ExperienceRecord),
) -> solstone_core_facets::ExperienceRecord {
    let alpha = || exp_ref("laptop", "alpha");
    let bravo = || exp_ref("laptop", "bravo");
    seed_experience(
        rp,
        over.iter().map(|id| exp_ref("laptop", id)).collect(),
        "Planning, then heron-summary.",
        vec![
            exp_moment("m1", "Planning.", vec![alpha()], &[at(A)]),
            exp_moment("m2", "heron-moment", vec![bravo()], &[at(D)]),
            exp_moment(
                "m3",
                "heron-shared",
                vec![alpha(), bravo()],
                &[at(A), at(D)],
            ),
        ],
        &[],
        |row| {
            row.title = "Planning and heron-title".to_owned();
            row.owner_holds.title = false;
            row.locations = vec!["heron-place".to_owned()];
            row.entity_refs = vec!["heron-person".to_owned()];
            row.revision = 5;
            row.composed_at = Some("2026-11-10T12:00:00Z".to_owned());
            row.edits
                .push(json!({"actor": "owner:web", "fields": ["summary"],
                "timestamp": "2026-11-10T11:30:00Z", "before": {"summary": "heron-before"}}));
            row.edits.push(
                json!({"actor": "experience_compose", "timestamp": "2026-11-10T12:00:00Z",
                "fields": ["title", "summary", "locations", "entity_refs", "moments"]}),
            );
            let mut prior = solstone_core_facets::ExperienceWordsSnapshot::from_record(row);
            prior.title = "heron-prior-title".to_owned();
            prior.summary = "heron-prior-summary".to_owned();
            row.journal_additions
                .push(solstone_core_facets::JournalAddition {
                    revision: 4,
                    timestamp: "2026-11-10T11:00:00Z".to_owned(),
                    activities: vec![bravo()],
                    moment_ids: vec!["m2".to_owned()],
                    media_refs: vec![],
                    rewrote_words: true,
                    owner_started: false,
                    prior: Some(prior),
                });
            shape(row);
        },
    )
}

fn erase(root: &Path, item: &solstone_core_trash::Item) {
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(root, kinds, &item.id, Action::Erase, surface())
    })
    .unwrap();
}

/// Which of `bravo`'s words the stored Experiences hold.
fn heron_words(rp: &Path) -> Vec<String> {
    let stored = fs::read_to_string(rp.join(format!("facets/work/experiences/{DAY}.jsonl")))
        .unwrap_or_default();
    heron_words_in(&stored)
}

fn heron_words_in(stored: &str) -> Vec<String> {
    let mut found: Vec<String> = stored
        .match_indices("heron-")
        .map(|(at, _)| {
            stored[at..]
                .chars()
                .take_while(|c| c.is_ascii_alphabetic() || *c == '-')
                .collect()
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

fn links(row: &solstone_core_facets::ExperienceRecord) -> Vec<&str> {
    row.activities.iter().map(|act| act.id.as_str()).collect()
}

fn moment_ids(row: &solstone_core_facets::ExperienceRecord) -> Vec<&str> {
    let mut ids: Vec<&str> = row.moments.iter().map(|m| m.id.as_str()).collect();
    ids.sort_unstable();
    ids
}

/// The Experience holds what `alpha` gave it, and nothing `bravo` had a part in.
fn assert_only_alpha(rp: &Path, id: &str) {
    assert_eq!(heron_words(rp), Vec::<String>::new());
    let row = experience(rp, id).expect("alpha keeps the experience");
    assert_eq!(links(&row), ["alpha"]);
    assert_eq!(moment_ids(&row), ["m1"]);
    assert_eq!(row.ended_at, "2026-11-10T09:05:00");
    assert!(asked_to_compose(rp, id));
}

/// Both recordings in the trash, `first` deleted first.
fn both_deleted(
    first: &str,
    second: &str,
) -> (
    TempDir,
    solstone_core_facets::ExperienceRecord,
    solstone_core_trash::Item,
    solstone_core_trash::Item,
) {
    let root = separate_activities();
    let seeded = seed_over_two(root.path());
    let made = MadeFromIt::new();
    let one = delete(root.path(), first, &made);
    let two = delete(root.path(), second, &made);
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());
    assert!(experience(root.path(), &seeded.id).is_none());
    (root, seeded, one, two)
}

/// The Experience is as `was`, under whatever number its changes have reached.
fn assert_as_it_was(rp: &Path, was: &solstone_core_facets::ExperienceRecord, case: &str) {
    let mut now = experience(rp, &was.id).expect(case);
    now.revision = was.revision;
    assert_eq!(now, *was, "{case}");
}

/// As [`assert_as_it_was`], but nothing says its words are up to date.
fn assert_as_it_was_and_owed(rp: &Path, was: &solstone_core_facets::ExperienceRecord, case: &str) {
    let mut was = was.clone();
    was.composed_at = None;
    assert_as_it_was(rp, &was, case);
    assert!(asked_to_compose(rp, &was.id), "{case}");
}

fn recover_with(rp: &Path, item: &solstone_core_trash::Item, made: &MadeFromIt) {
    let kind = solstone_core_retention::recording_trash::Recordings::new(&NoIndex, made);
    solstone_core_trash::attach(rp, &[&kind], &item.id, Action::Recover, surface()).unwrap();
}

/// What an item keeps of the Experiences its delete cut, changed on disk.
fn change_kept(
    rp: &Path,
    item: &solstone_core_trash::Item,
    change: impl FnOnce(&mut Map<String, Value>),
) {
    let kept = rp.join(format!(".trash/{}/kept/experiences.json", item.id));
    let mut copy: Value = serde_json::from_slice(&fs::read(&kept).unwrap()).unwrap();
    change(copy.as_object_mut().unwrap());
    fs::write(&kept, copy.to_string()).unwrap();
}

fn owner_edits(
    rp: &Path,
    id: &str,
    patch: solstone_core_facets::ExperienceDirectPatch,
) -> solstone_core_facets::ExperienceRecord {
    solstone_core_facets::update_experience_direct(
        rp,
        "work",
        DAY,
        id,
        patch,
        "owner:web",
        "2026-11-10T13:00:00Z",
    )
    .unwrap()
}

fn titled(title: &str) -> solstone_core_facets::ExperienceDirectPatch {
    solstone_core_facets::ExperienceDirectPatch {
        title: Some(title.to_owned()),
        ..Default::default()
    }
}

// What a recover leaves out.

#[test]
fn an_experience_that_comes_back_leaves_out_a_recording_erased_since() {
    let (root, seeded, a, b) = both_deleted(A, D);
    erase(root.path(), &b);
    recover(root.path(), &a);
    // Nothing has composed it again: this is what is stored and shown.
    assert_only_alpha(root.path(), &seeded.id);
}

#[test]
fn an_experience_that_comes_back_leaves_out_a_recording_erased_since_and_deleted_first() {
    // A's copy no longer links `bravo`, and still has its words.
    let (root, seeded, b, a) = both_deleted(D, A);
    erase(root.path(), &b);
    recover(root.path(), &a);
    assert_only_alpha(root.path(), &seeded.id);
}

#[test]
fn an_experience_that_comes_back_leaves_out_a_recording_still_in_the_trash() {
    for (first, second) in [(A, D), (D, A)] {
        let (root, seeded, one, two) = both_deleted(first, second);
        let (a, b) = if first == A { (one, two) } else { (two, one) };
        let rp = root.path();
        recover(rp, &a);
        assert_only_alpha(rp, &seeded.id);
        erase(rp, &b);
        assert_only_alpha(rp, &seeded.id);
        assert_eq!(files_holding(rp, "heron-moment"), Vec::<String>::new());
    }
}

#[test]
fn an_erased_recording_stays_out_when_the_erase_could_not_clean_up() {
    let (root, seeded, a, b) = both_deleted(A, D);
    let rp = root.path();
    // The erase reads this to find old words, and goes on when it can't.
    write(
        rp,
        &format!(".trash/{}/kept/made-from.json", b.id),
        b"{not json",
    );
    erase(rp, &b);
    recover(rp, &a);
    assert_only_alpha(rp, &seeded.id);
}

#[test]
fn a_copy_that_does_not_say_what_its_activities_came_from_still_drops_what_its_moments_cite() {
    let (root, seeded, a, b) = both_deleted(A, D);
    let rp = root.path();
    change_kept(rp, &a, |kept| {
        assert!(kept.remove("sources").is_some());
    });
    erase(rp, &b);
    recover(rp, &a);
    assert_eq!(heron_words(rp), Vec::<String>::new());
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(moment_ids(&row), ["m1"]);
    // Nothing says `bravo` was the erased recording's alone.
    assert_eq!(links(&row), ["alpha", "bravo"]);
}

/// One activity over A and D, the moment citing only A, and an old value of the
/// activity's own title.
fn one_activity_over_both() -> (TempDir, solstone_core_facets::ExperienceRecord) {
    let root = journal();
    let rp = root.path();
    let mut mixed = activity("mixed", &[A, D], "heron talk");
    mixed["edits"] = json!([{"timestamp": "2026-11-01T00:00:00Z", "actor": "owner:update",
        "fields": ["title"], "note": "", "set": {"title": "my own title"},
        "before": {"title": "heron-activity-before"}}]);
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{mixed}\n").as_bytes(),
    );
    let mixed = || exp_ref("laptop", "mixed");
    let seeded = seed_experience(
        rp,
        vec![mixed()],
        "heron-summary",
        vec![exp_moment("m1", "heron-moment", vec![mixed()], &[at(A)])],
        &[],
        |_| {},
    );
    (root, seeded)
}

fn activity_words(rp: &Path) -> String {
    fs::read_to_string(rp.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap()
}

#[test]
fn an_activity_over_both_recordings_comes_back_without_the_erased_ones_words() {
    let (root, seeded) = one_activity_over_both();
    let rp = root.path();
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    let b = delete(rp, D, &made);
    erase(rp, &b);
    recover(rp, &a);
    assert_eq!(records(rp)[0]["segments"], json!([A]));
    let row = experience(rp, &seeded.id).expect("mixed is back over A");
    assert_eq!(links(&row), ["mixed"]);
    assert_eq!(heron_words(rp), Vec::<String>::new());
    assert!(!activity_words(rp).contains("heron-activity-before"));
}

#[test]
fn an_experience_over_one_activity_lasts_as_long_as_it_did() {
    for (first, second) in [(A, D), (D, A)] {
        for first_back_first in [true, false] {
            let (root, seeded) = one_activity_over_both();
            let rp = root.path();
            let made = MadeFromIt::new();
            let one = delete(rp, first, &made);
            let two = delete(rp, second, &made);
            let order = if first_back_first {
                [&one, &two]
            } else {
                [&two, &one]
            };
            for item in order {
                recover(rp, item);
            }
            let back = experience(rp, &seeded.id).unwrap();
            let case = format!("{first} deleted first, back first: {first_back_first}");
            assert_eq!(back.started_at, seeded.started_at, "{case}");
            assert_eq!(back.ended_at, seeded.ended_at, "{case}");
        }
    }
}

#[test]
fn an_activity_keeps_its_link_while_any_of_its_recordings_is_back() {
    // `shared` is over D, which is erased, and C, which comes back.
    for c_first in [false, true] {
        let root = journal();
        let rp = root.path();
        let rows = [
            activity("alpha", &[A], "planning the launch"),
            activity("shared", &[C, D], "heron talk"),
        ];
        let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
        write(
            rp,
            &format!("facets/work/activities/{DAY}.jsonl"),
            text.as_bytes(),
        );
        let seeded = seed_experience(
            rp,
            vec![exp_ref("laptop", "alpha"), exp_ref("laptop", "shared")],
            "heron-summary",
            vec![exp_moment(
                "m1",
                "heron-moment",
                vec![exp_ref("laptop", "shared")],
                &[at(C), at(D)],
            )],
            &[],
            |_| {},
        );
        let made = MadeFromIt::new();
        let a = delete(rp, A, &made);
        let d = delete(rp, D, &made);
        let c = delete(rp, C, &made);
        erase(rp, &d);
        let order = if c_first { [&c, &a] } else { [&a, &c] };
        for item in order {
            recover(rp, item);
        }
        let row = experience(rp, &seeded.id).unwrap();
        assert!(links(&row).contains(&"shared"), "c first: {c_first}");
        assert_eq!(heron_words(rp), Vec::<String>::new(), "c first: {c_first}");
    }
}

#[test]
fn a_damaged_day_of_activities_does_not_keep_an_erased_recordings_link() {
    let (root, seeded, a, b) = both_deleted(A, D);
    let rp = root.path();
    erase(rp, &b);
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        b"{not a record\n",
    );
    recover(rp, &a);
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&row), ["alpha"]);
    assert_eq!(heron_words(rp), Vec::<String>::new());
}

#[test]
fn what_the_owner_wrote_stays_when_an_erased_recording_is_left_out() {
    for typed_before in [true, false] {
        let root = separate_activities();
        let rp = root.path();
        // `charlie` keeps the Experience live throughout.
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
            row.moments[1].summary = "My own words for it.".to_owned();
            row.owner_holds.moment_ids.insert("m2".to_owned());
        });
        let made = MadeFromIt::new();
        let mine = || solstone_core_facets::ExperienceDirectPatch {
            title: Some("My own name for it".to_owned()),
            locations: Some(vec!["My own place".to_owned()]),
            ..Default::default()
        };
        if typed_before {
            owner_edits(rp, &seeded.id, mine());
        }
        let a = delete(rp, A, &made);
        if !typed_before {
            owner_edits(rp, &seeded.id, mine());
        }
        let b = delete(rp, D, &made);
        erase(rp, &b);
        recover(rp, &a);
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(row.title, "My own name for it", "before: {typed_before}");
        assert!(row.owner_holds.title);
        assert_eq!(row.locations, ["My own place"], "before: {typed_before}");
        let held = row.moments.iter().find(|m| m.id == "m2").unwrap();
        assert_eq!(held.summary, "My own words for it.");
        assert_eq!(held.segment_refs, Vec::<String>::new());
        assert_eq!(links(&row), ["alpha", "charlie"], "before: {typed_before}");
        assert_eq!(
            heron_words(rp),
            Vec::<String>::new(),
            "before: {typed_before}"
        );
    }
}

#[test]
fn an_erased_recordings_words_leave_the_history_of_an_owners_edits() {
    // Rewording one moment records every moment as it was, and as it is.
    for d_first in [false, true] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let made = MadeFromIt::new();
        let mut moments = seeded.moments.clone();
        moments[0].summary = "My planning.".to_owned();
        let first = d_first.then(|| delete(rp, D, &made));
        if d_first {
            moments = experience(rp, &seeded.id).unwrap().moments;
            moments[0].summary = "My planning.".to_owned();
        }
        owner_edits(
            rp,
            &seeded.id,
            solstone_core_facets::ExperienceDirectPatch {
                title: Some("My own name for it".to_owned()),
                moments: Some(moments),
                ..Default::default()
            },
        );
        let a = delete(rp, A, &made);
        let b = first.unwrap_or_else(|| delete(rp, D, &made));
        erase(rp, &b);
        recover(rp, &a);
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(heron_words(rp), Vec::<String>::new(), "d first: {d_first}");
        assert_eq!(row.title, "My own name for it");
        assert_eq!(row.moments.len(), 1);
        assert_eq!(row.moments[0].summary, "My planning.");
        // What the owner wrote is still in it.
        let set = &row.edits.last().unwrap()["set"];
        assert_eq!(set["title"], "My own name for it");
        assert_eq!(set["moments"][0]["summary"], "My planning.");
    }
}

#[test]
fn an_owners_earlier_words_for_an_erased_recordings_moment_leave_with_it() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    reworded(
        rp,
        &seeded.id,
        "m2",
        "heron-reworded",
        "2026-11-10T12:30:00Z",
    );
    reworded(rp, &seeded.id, "m2", "My second.", "2026-11-10T12:40:00Z");
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    let b = delete(rp, D, &made);
    erase(rp, &b);
    recover(rp, &a);
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(words_of(&row, "m2"), ["My second."]);
    assert_eq!(heron_words(rp), Vec::<String>::new());
}

#[test]
fn words_composed_before_a_delete_are_not_written_after_it() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let loaded = experience(rp, &seeded.id).unwrap();
    let made = MadeFromIt::new();
    let b = delete(rp, D, &made);
    let after_delete = experience(rp, &seeded.id).unwrap();
    let mut composed = composed_from(&[("alpha", A), ("bravo", D)]);
    composed.title = "heron-composed".to_owned();
    composed.summary = "heron-composed".to_owned();
    let written =
        solstone_core_facets::apply_composed_experience(rp, &loaded, composed, &after_the_delete())
            .unwrap();
    assert!(written.is_none());
    assert_eq!(experience(rp, &seeded.id).unwrap(), after_delete);
    assert!(asked_to_compose(rp, &seeded.id));
    // Nor is what is there taken for words composed since the delete.
    let a = delete(rp, A, &made);
    erase(rp, &b);
    recover(rp, &a);
    assert_only_alpha(rp, &seeded.id);
}

#[test]
fn a_name_the_composer_did_not_write_is_not_taken_for_a_new_one() {
    for named in [true, false] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let made = MadeFromIt::new();
        let b = delete(rp, D, &made);
        let mut composed = composed_from(&[("alpha", A)]);
        if !named {
            composed.title.clear();
        }
        let loaded = experience(rp, &seeded.id).unwrap();
        solstone_core_facets::apply_composed_experience(rp, &loaded, composed, &after_the_delete())
            .unwrap()
            .unwrap();
        let a = delete(rp, A, &made);
        erase(rp, &b);
        recover(rp, &a);
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(row.title, if named { "Composed again" } else { "" });
        assert_eq!(row.summary, "Composed again from what was left.");
        assert_eq!(heron_words(rp), Vec::<String>::new(), "named: {named}");
    }
}

#[test]
fn a_recording_back_before_the_next_delete_is_not_counted_as_out() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
    let made = MadeFromIt::new();
    let c = delete(rp, C, &made);
    let _waiting = delete(rp, D, &made);
    recover(rp, &c);
    let mut composed = composed_from(&[("alpha", A), ("charlie", C)]);
    composed.moments.push(exp_moment(
        "m3",
        "Planning, then reviewing.",
        vec![exp_ref("laptop", "alpha"), exp_ref("laptop", "charlie")],
        &[at(A), at(C)],
    ));
    let loaded = experience(rp, &seeded.id).unwrap();
    let composed =
        solstone_core_facets::apply_composed_experience(rp, &loaded, composed, &after_the_delete())
            .unwrap()
            .unwrap();
    let a = delete(rp, A, &made);
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "charlie"]);
    assert_eq!(back.title, composed.title);
    assert_eq!(back.summary, composed.summary);
    assert_eq!(back.moments, composed.moments);
    assert_eq!(heron_words(rp), Vec::<String>::new());
}

#[test]
fn a_recording_deleted_once_is_not_counted_as_out_once_its_activity_is_taken_out() {
    // It is still here, or it is the one deleted now.
    for (once, activity) in [(C, "charlie"), (A, "alpha")] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
        let made = MadeFromIt::new();
        let there_and_back = delete(rp, once, &made);
        recover(rp, &there_and_back);
        members(rp, &seeded.id, &[], &[activity], "2026-11-10T13:00:00Z");
        // A moment can cite a recording none of its activities is over.
        let from = [("bravo", D), ("bravo", A)];
        compose(rp, &seeded.id, &from, &after_the_delete());
        let composed = experience(rp, &seeded.id).unwrap();
        assert!(composed.composed_at.is_some());
        let a = delete(rp, A, &made);
        assert_ne!(experience(rp, &seeded.id).unwrap(), composed);
        recover(rp, &a);
        assert_as_it_was(rp, &composed, activity);
    }
}

const IMPORT: &str = "20261111_120000";

/// These recordings came with one import.
fn came_with_an_import(rp: &Path, recordings: &[&str]) {
    let segments: Vec<Value> = recordings
        .iter()
        .map(|key| {
            json!({"day": DAY, "segment": key, "stream": "laptop",
                "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}})
        })
        .collect();
    for (name, body) in [
        (
            "imported.json",
            json!({"schema": "solstone.import.publication.v2", "status": "success",
                "segments": segments, "indexing": {"queued": [], "declined": [], "errored": []},
                "day_markers": []}),
        ),
        (
            "import.json",
            json!({"import_id": IMPORT, "original_filename": "talk.m4a"}),
        ),
        ("manifest.json", json!({"source_type": "audio"})),
    ] {
        write(
            rp,
            &format!("imports/{IMPORT}/{name}"),
            body.to_string().as_bytes(),
        );
    }
}

fn delete_the_import(rp: &Path, made: &MadeFromIt) -> solstone_core_trash::Item {
    crate::import_trash::Imports::new(&NoIndex, made)
        .trash(rp, IMPORT, Action::ImportDelete, surface())
        .unwrap()
}

#[test]
fn an_import_of_two_recordings_that_was_erased_leaves_both_out() {
    let root = separate_activities();
    let rp = root.path();
    came_with_an_import(rp, &[C, D]);
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
        row.moments[0].summary = "Planning.".to_owned();
        row.moments.push(exp_moment(
            "m4",
            "heron-review",
            vec![exp_ref("laptop", "charlie")],
            &[at(C)],
        ));
    });
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    let both = delete_the_import(rp, &made);
    assert!(experience(rp, &seeded.id).is_none(), "both were in it");
    erase(rp, &both);
    recover(rp, &a);
    assert_only_alpha(rp, &seeded.id);
}

#[test]
fn a_recording_is_known_by_its_whole_folder_name() {
    // D's folder carries more than its time, as one an import had to rename does.
    const LONG: &str = "100000_300_talk";
    for live_beside in [false, true] {
        let root = separate_activities();
        let rp = root.path();
        let day = rp.join(format!("chronicle/{DAY}/laptop"));
        fs::rename(day.join(D), day.join(LONG)).unwrap();
        let seeded = seed_over_two(rp);
        let made = MadeFromIt::new();
        let a = delete(rp, A, &made);
        let b = delete_in(rp, "laptop", LONG, &made);
        erase(rp, &b);
        assert!(day.join(LONG).join("tombstone.json").is_file());
        if live_beside {
            // Another recording of that time, which could be the one meant.
            write(
                rp,
                &format!("chronicle/{DAY}/laptop/{D}/audio.flac"),
                b"sound",
            );
        }
        recover(rp, &a);
        if live_beside {
            assert_as_it_was(rp, &seeded, "one still here");
        } else {
            assert_only_alpha(rp, &seeded.id);
        }
    }
}

#[test]
fn damage_in_what_an_experience_was_made_from_never_costs_the_experience() {
    for (damage, told) in [
        (json!("not a list"), true),
        (json!([{"facet": 3}]), true),
        (
            json!([{"facet": "work", "anchor_day": DAY, "id": "x", "over": [], "left": 4}]),
            true,
        ),
        (Value::Null, false),
    ] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let a = delete(rp, A, &MadeFromIt::new());
        change_kept(rp, &a, |kept| {
            assert!(kept.insert("sources".to_owned(), damage.clone()).is_some());
        });
        let made = MadeFromIt::new();
        recover_with(rp, &a, &made);
        assert_as_it_was_and_owed(rp, &seeded, &damage.to_string());
        assert_eq!(
            made.skipped().contains(&"experiences".to_owned()),
            told,
            "{damage}"
        );
    }
}

// What is not evidence that a recording is gone.

#[test]
fn an_activity_that_is_only_missing_stays_in_an_experience_that_comes_back() {
    for damaged in [None, Some("{not a record\n")] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let a = delete(rp, A, &MadeFromIt::new());
        // `bravo`'s row goes without its recording being deleted.
        write(
            rp,
            &format!("facets/work/activities/{DAY}.jsonl"),
            damaged.unwrap_or_default().as_bytes(),
        );
        recover(rp, &a);
        assert_as_it_was(rp, &seeded, "damaged or missing");
    }
}

/// An activity that names no stream is cited under `audio`, wherever its
/// recording is: here, in the day's own folder.
#[test]
fn a_recording_in_the_days_own_folder_takes_its_words_with_it() {
    let root = separate_activities();
    let rp = root.path();
    let named = rp.join(format!("chronicle/{DAY}/laptop/{D}"));
    fs::rename(named, rp.join(format!("chronicle/{DAY}/{D}"))).unwrap();
    let mut bravo = activity("bravo", &[D], "heron talk");
    bravo.as_object_mut().unwrap().remove("stream");
    let rows = [activity("alpha", &[A], "planning the launch"), bravo];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    let bravo = || exp_ref("", "bravo");
    let cited = format!("{DAY}/{}/{D}", solstone_core_facets::STREAMLESS_REF_STREAM);
    let seeded = seed_experience(
        rp,
        vec![exp_ref("laptop", "alpha"), bravo()],
        "Planning, then heron-summary.",
        vec![
            exp_moment(
                "m1",
                "Planning.",
                vec![exp_ref("laptop", "alpha")],
                &[at(A)],
            ),
            exp_moment(
                "m3",
                "heron-shared",
                vec![exp_ref("laptop", "alpha"), bravo()],
                &[at(A), cited],
            ),
        ],
        &[],
        |_| {},
    );
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    let (d, _) = crate::segment_trash::trash_segment(
        rp,
        &NoIndex,
        &made,
        Unit::Segment {
            day: DAY.into(),
            stream: solstone_core_journal_io::DEFAULT_STREAM.into(),
            segment: D.into(),
        },
        format!("chronicle/{DAY}/{D}"),
        Action::SegmentDelete,
        surface(),
    )
    .unwrap();
    erase(rp, &d);
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha"]);
    assert_eq!(moment_ids(&back), ["m1"]);
    assert_eq!(heron_words(rp), Vec::<String>::new());
}

#[test]
fn a_place_that_is_empty_unreadable_or_filled_again_is_not_a_removal() {
    for case in [
        "empty",
        "unreadable marker",
        "marker says no time",
        "marker is a folder",
        "back",
    ] {
        let (root, seeded, a, b) = both_deleted(A, D);
        let rp = root.path();
        erase(rp, &b);
        let place = rp.join(format!("chronicle/{DAY}/laptop/{D}"));
        let marker = place.join("tombstone.json");
        assert!(marker.is_file(), "the marker outlives the erase");
        fs::remove_file(&marker).unwrap();
        match case {
            "empty" => fs::remove_dir(&place).unwrap(),
            "unreadable marker" => fs::write(&marker, b"{not json").unwrap(),
            "marker says no time" => fs::write(&marker, b"{\"reason\": \"owner\"}").unwrap(),
            "marker is a folder" => fs::create_dir(&marker).unwrap(),
            _ => fs::write(place.join("audio.flac"), b"sound").unwrap(),
        }
        let made = MadeFromIt::new();
        recover_with(rp, &a, &made);
        if case == "back" {
            assert_as_it_was(rp, &seeded, case);
        } else {
            assert_as_it_was_and_owed(rp, &seeded, case);
        }
        let told = made.skipped().contains(&format!("{DAY}/laptop/{D}"));
        assert_eq!(
            told,
            case.starts_with("marker") || case.starts_with("unreadable"),
            "{case}"
        );
    }
}

#[test]
fn a_streamless_activity_whose_time_two_streams_share_stays() {
    let root = streamless_journal();
    let rp = root.path();
    // `watch` recorded at the same time as `phone`, so the time alone names either.
    write(
        rp,
        &format!("chronicle/{DAY}/watch/{A}/audio.flac"),
        b"sound",
    );
    write(
        rp,
        &format!("chronicle/{DAY}/watch/{A}/talents/sense.json"),
        sense("watch talk", "Cat").to_string().as_bytes(),
    );
    let single = || exp_ref("", "meeting_single");
    let seeded = seed_experience(
        rp,
        vec![single(), exp_ref("laptop", "meeting_laptop")],
        "Talking, then planning.",
        vec![exp_moment(
            "m1",
            "Talking.",
            vec![single()],
            &[format!("{DAY}/audio/{A}")],
        )],
        &[],
        |_| {},
    );
    let made = MadeFromIt::new();
    let laptop = delete(rp, D, &made);
    let phone = delete_in(rp, "phone", A, &made);
    erase(rp, &phone);
    recover(rp, &laptop);
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&row), ["meeting_single", "meeting_laptop"]);
    assert_eq!(moment_ids(&row), ["m1"]);
}

fn composed_from(ids: &[(&str, &str)]) -> solstone_core_facets::ComposedExperienceUpdate {
    solstone_core_facets::ComposedExperienceUpdate {
        title: "Composed again".to_owned(),
        summary: "Composed again from what was left.".to_owned(),
        locations: vec![],
        entity_refs: vec![],
        moments: ids
            .iter()
            .enumerate()
            .map(|(at_index, (id, key))| {
                exp_moment(
                    &format!("m{}", at_index + 1),
                    &format!("Composed again from {id}."),
                    vec![exp_ref("laptop", id)],
                    &[at(key)],
                )
            })
            .collect(),
        started_at: None,
        ended_at: None,
    }
}

fn compose(rp: &Path, id: &str, from: &[(&str, &str)], now: &str) {
    let loaded = experience(rp, id).unwrap();
    solstone_core_facets::apply_composed_experience(rp, &loaded, composed_from(from), now)
        .unwrap()
        .expect("nothing changed it meanwhile");
}

/// Later than any delete the test has made.
fn after_the_delete() -> String {
    solstone_core_time::utc_z(
        jiff::Timestamp::now() + jiff::SignedDuration::from_secs(5),
        solstone_core_time::Precision::Secs,
    )
}

#[test]
fn words_composed_after_an_earlier_delete_come_back_as_they_were() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
        row.edits.clear();
        row.journal_additions.clear();
    });
    let made = MadeFromIt::new();
    let _waiting = delete(rp, D, &made);
    compose(rp, &seeded.id, &[("alpha", A)], &after_the_delete());
    let composed = experience(rp, &seeded.id).unwrap();
    let a = delete(rp, A, &made);
    recover(rp, &a);
    assert_as_it_was(rp, &composed, "composed since");
}

#[test]
fn one_recording_deleted_and_recovered_brings_its_experience_back_as_it_was() {
    for composed_meanwhile in [false, true] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let a = delete(rp, A, &MadeFromIt::new());
        if composed_meanwhile {
            compose(rp, &seeded.id, &[("bravo", D)], &after_the_delete());
        }
        recover(rp, &a);
        assert_as_it_was(rp, &seeded, "one recording");
    }
}

// Every recording back: nothing is lost, whatever the order.

#[test]
fn an_experience_is_exactly_as_it_was_when_the_first_deleted_comes_back_last() {
    for (first, second) in [(A, D), (D, A)] {
        let (root, seeded, one, two) = both_deleted(first, second);
        recover(root.path(), &two);
        recover(root.path(), &one);
        assert_as_it_was(root.path(), &seeded, first);
    }
}

/// What an earlier release kept, written by it: it doesn't say which recordings
/// an Experience was made from.
macro_rules! kept_by_an_earlier_release {
    ($name:literal) => {
        include_str!(concat!(
            "../tests/fixtures/kept-experiences/",
            $name,
            ".json"
        ))
    };
}

fn keep_instead(rp: &Path, item: &solstone_core_trash::Item, kept: &str) {
    write(
        rp,
        &format!(".trash/{}/kept/experiences.json", item.id),
        kept.as_bytes(),
    );
}

#[test]
fn what_an_earlier_release_kept_comes_back_as_it_was() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let a = delete(rp, A, &MadeFromIt::new());
    keep_instead(rp, &a, kept_by_an_earlier_release!("apart-first"));
    let made = MadeFromIt::new();
    recover_with(rp, &a, &made);
    assert_as_it_was_and_owed(rp, &seeded, "kept by an earlier release");
    assert!(made.skipped().is_empty(), "{:?}", made.skipped());
}

/// A stretch of A and D, deleted, with every item marked as on its way back: what
/// a recover leaves when it stops before it moves one.
fn stretch_marked_recovering(rp: &Path) -> Vec<solstone_core_trash::Item> {
    let gone = delete_stretch(rp);
    let mut members = solstone_core_trash::stretch_members(rp, &gone).unwrap();
    members.sort_by(|a, b| a.paths.cmp(&b.paths));
    for item in &mut members {
        item.state = solstone_core_trash::State::Attaching;
        item.pending = Some(solstone_core_trash::Pending {
            action: Action::Recover,
            surface: surface(),
            at: after_the_delete(),
            operation: None,
            backups: false,
            rest: Vec::new(),
        });
        write(
            rp,
            &format!(".trash/{}/item.json", item.id),
            &serde_json::to_vec(item).unwrap(),
        );
    }
    members
}

fn delete_stretch(rp: &Path) -> String {
    let wall = |at: &str| crate::stretch_trash::parse_wall(at).unwrap();
    crate::stretch_trash::trash(
        rp,
        wall("2026-11-10T08:00"),
        wall("2026-11-10T11:00"),
        surface(),
        false,
    )
    .unwrap()
    .unwrap()
    .stretch
    .id
}

#[test]
fn a_stretch_that_stops_part_way_back_keeps_its_words_and_calls_none_of_them_new() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let members = stretch_marked_recovering(rp);
    let [a, b] = [A, D].map(|key| {
        members
            .iter()
            .find(|item| item.paths.iter().any(|path| path.ends_with(key)))
            .unwrap()
            .clone()
    });
    recover(rp, &a);
    // D is still to come: nothing it gave is left out, and nothing vouches for it.
    assert_as_it_was_and_owed(rp, &seeded, "stopped after the first");
    assert!(solstone_core_trash::item(rp, &b.id).unwrap().is_some());
    assert!(
        rp.join(format!("chronicle/{DAY}/laptop/{D}/tombstone.json"))
            .is_file()
    );
    crate::trash_kinds::sweep(rp, jiff::Timestamp::now());
    assert!(solstone_core_trash::ids(rp).unwrap().is_empty());
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "bravo"]);
    assert_eq!(back.moments, seeded.moments);
    assert_eq!(back.title, seeded.title);
}

// Every activity comes back, whichever recording does first.

#[test]
fn an_experience_keeps_every_activity_when_the_first_deleted_comes_back_first() {
    for (first, second) in [(A, D), (D, A)] {
        let (root, seeded, one, two) = both_deleted(first, second);
        recover(root.path(), &one);
        recover(root.path(), &two);
        let back = experience(root.path(), &seeded.id).unwrap();
        assert_eq!(links(&back), ["alpha", "bravo"], "{first} deleted first");
        assert_eq!(back.title, seeded.title);
        assert_eq!(back.locations, seeded.locations);
        assert_eq!(back.entity_refs, seeded.entity_refs);
        assert_eq!(back.started_at, seeded.started_at);
        assert_eq!(back.ended_at, seeded.ended_at);
        // `m3` and the overview drew on both, so they wait to be composed again.
        assert_eq!(moment_ids(&back), ["m1", "m2"], "{first} deleted first");
        assert_eq!(back.moments[0], seeded.moments[0]);
        assert_eq!(back.moments[1], seeded.moments[1]);
        assert_eq!(back.summary, "");
        assert!(asked_to_compose(root.path(), &seeded.id));
    }
}

#[test]
fn a_recover_that_stopped_and_ran_again_gives_the_same_experience() {
    for newest_first in [true, false] {
        let (root, seeded, one, two) = both_deleted(A, D);
        let rp = root.path();
        let order = if newest_first {
            [&two, &one]
        } else {
            [&one, &two]
        };
        for item in order {
            let folder = rp.join(format!(".trash/{}", item.id));
            let held: Vec<(std::path::PathBuf, Vec<u8>)> = ["item.json", "kept/experiences.json"]
                .into_iter()
                .chain(["kept/made-from.json"])
                .map(|name| (folder.join(name), fs::read(folder.join(name)).unwrap()))
                .collect();
            recover(rp, item);
            let once = experience(rp, &seeded.id).unwrap();
            // As a stop between the last write and the item going leaves it.
            for (path, bytes) in held {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, bytes).unwrap();
            }
            recover(rp, item);
            let mut again = experience(rp, &seeded.id).unwrap();
            again.updated_at.clone_from(&once.updated_at);
            assert_eq!(again, once, "newest first: {newest_first}");
        }
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(
            links(&back),
            ["alpha", "bravo"],
            "newest first: {newest_first}"
        );
    }
}

fn stretch_there_and_back(rp: &Path, id: &str) {
    let gone = delete_stretch(rp);
    assert!(experience(rp, id).is_none());
    recover_stretch(rp, &gone);
}

fn recover_stretch(rp: &Path, gone: &str) {
    crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::recover_stretch(
            rp,
            kinds,
            gone,
            Action::Recover,
            surface(),
            &solstone_core_removals::OperationId::fresh(jiff::Timestamp::now()),
        )
    })
    .unwrap();
}

#[test]
fn a_stretch_that_comes_back_brings_its_experience_back_whole() {
    let root = separate_activities();
    let seeded = seed_over_two(root.path());
    stretch_there_and_back(root.path(), &seeded.id);
    assert_as_it_was_and_owed(root.path(), &seeded, "stretch");
}

const LETTER: &str = "120000_300";

/// An Experience over `alpha`, `bravo` and a letter by email. No moment cites the letter's
/// recording, as they needn't.
fn with_a_letter() -> (TempDir, solstone_core_facets::ExperienceRecord) {
    let root = separate_activities();
    let rp = root.path();
    let day = rp.join(format!("facets/work/activities/{DAY}.jsonl"));
    let mut mail = activity("mail", &[LETTER], "a letter");
    mail["stream"] = json!("import.email");
    let rows = fs::read_to_string(&day).unwrap();
    fs::write(&day, format!("{rows}{mail}\n")).unwrap();
    fs::create_dir_all(rp.join(format!("chronicle/{DAY}/import.email/{LETTER}"))).unwrap();
    let (alpha, bravo) = (exp_ref("laptop", "alpha"), exp_ref("laptop", "bravo"));
    let mail = exp_ref("import.email", "mail");
    let was = seed_experience(
        rp,
        vec![alpha.clone(), bravo.clone(), mail.clone()],
        "Planning, a talk and a letter.",
        vec![
            exp_moment("m1", "Planning.", vec![alpha], &[at(A)]),
            exp_moment("m2", "A talk.", vec![bravo], &[at(D)]),
            exp_moment("m3", "A letter.", vec![mail], &[]),
        ],
        &[],
        |row| {
            row.title = "Planning and a letter".to_owned();
            row.owner_holds.title = false;
            row.revision = 5;
            row.composed_at = Some("2026-11-10T12:00:00Z".to_owned());
        },
    );
    (root, was)
}

/// The mailbox no longer has the letter, and its recording is gone from the journal.
fn purge_the_letter(rp: &Path) -> Result<(), EmailDeleteError> {
    let letter = solstone_core_retention::receipt::Target {
        day: DAY.to_owned(),
        stream: "import.email".to_owned(),
        dir: LETTER.to_owned(),
    };
    let _ = fs::remove_dir_all(rp.join(format!("chronicle/{DAY}/import.email/{LETTER}")));
    MadeFromIt::new()
        .purge_email_segments(rp, "op", &[letter], &[], &[])
        .map(|_| ())
}

fn no_letter_in(rp: &Path, id: &str) {
    let row = experience(rp, id).unwrap();
    assert!(!format!("{row:?}").contains("letter"), "{row:?}");
    assert!(
        row.moments.iter().any(|moment| moment.id == "m1"),
        "{row:?}"
    );
}

/// What tells a copy of it is written before anything else is changed, so a sync that is
/// tried again still finds what the letter was in.
#[cfg(unix)]
#[test]
fn an_email_delete_that_could_not_tell_the_trash_is_done_again() {
    use std::os::unix::fs::PermissionsExt;
    let (root, was) = with_a_letter();
    let rp = root.path();
    let alpha = delete(rp, A, &MadeFromIt::new());
    let kept = rp.join(format!(".trash/{}/kept", alpha.id));
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o500)).unwrap();
    if fs::write(kept.join("probe"), "").is_ok() {
        eprintln!("skipping: the folder can still be written to, as by root");
        return;
    }
    let done = purge_the_letter(rp);
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(matches!(done, Err(EmailDeleteError::Failed(_))), "{done:?}");
    purge_the_letter(rp).unwrap();
    recover(rp, &alpha);
    no_letter_in(rp, &was.id);
}

/// A lock that can't be had leaves the activities and the Experience as they were, since
/// once the thread is made again nothing says the letter was in it. No moment cites the
/// letter, so a second try has only the thread to go by.
#[test]
fn an_email_delete_that_finds_the_journal_busy_changes_nothing_until_it_can_do_it_all() {
    for busy in [".trash/trash.lock", "health/locks/facet-trust.lock"] {
        let (root, was) = with_a_letter();
        let rp = root.path();
        let bravo = delete(rp, D, &MadeFromIt::new());
        // The letter is one of two emails in the thread, which stays for the other.
        let other = "123000_300";
        let folder = format!("chronicle/{DAY}/import.email/{other}");
        let heard = sense("a letter", "Ann").to_string();
        write(
            rp,
            &format!("{folder}/talents/sense.json"),
            heard.as_bytes(),
        );
        let day = day_file(rp);
        let one = format!("[\"{LETTER}\"]");
        let rows = fs::read_to_string(&day).unwrap();
        assert!(rows.contains(&one), "{rows}");
        let two = format!("[\"{LETTER}\",\"{other}\"]");
        fs::write(&day, rows.replace(&one, &two)).unwrap();
        let before = (fs::read(&day).unwrap(), experiences_on_disk(rp));

        // A folder where the lock's file goes can't be locked, and nobody waits for it.
        let lock = rp.join(busy);
        let _ = fs::remove_file(&lock);
        fs::create_dir_all(&lock).unwrap();
        let done = purge_the_letter(rp);
        assert!(
            matches!(done, Err(EmailDeleteError::Busy(_))),
            "{busy}: {done:?}"
        );
        let after = (fs::read(&day).unwrap(), experiences_on_disk(rp));
        assert!(after == before, "{busy}");

        fs::remove_dir(&lock).unwrap();
        purge_the_letter(rp).unwrap();
        assert!(
            !fs::read_to_string(&day).unwrap().contains(LETTER),
            "{busy}"
        );
        // Its title waits for the rewrite, which this marks.
        let row = experience(rp, &was.id).unwrap();
        assert_eq!(row.summary, "", "{busy}");
        assert!(row.cut_revision.is_some(), "{busy}");
        let moments: Vec<_> = row.moments.iter().map(|had| had.id.as_str()).collect();
        assert_eq!(moments, ["m1"], "{busy}");
        recover(rp, &bravo);
        no_letter_in(rp, &was.id);
    }
}

/// Whoever waits for the facets while a letter leaves its activity finds the Experience cut
/// too. A sync that stopped between the two would have nothing left to cut it by.
#[test]
fn nobody_finds_a_letter_gone_from_its_activity_and_still_in_the_experience() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let day = day_file(rp);
    let before = fs::read(&day).unwrap();
    let (ready, go) = std::sync::mpsc::channel();
    std::thread::scope(|threads| {
        let waits = threads.spawn(|| {
            ready.send(()).unwrap();
            let start = std::time::Instant::now();
            while fs::read(&day).unwrap() == before {
                assert!(start.elapsed().as_secs() < 60, "the letter is still there");
            }
            let _hold = solstone_core_facets::hold_facet_trust_lock(rp).unwrap();
            experience(rp, &was.id).unwrap()
        });
        go.recv().unwrap();
        purge_the_letter(rp).unwrap();
        let found = waits.join().unwrap();
        assert_eq!(found.summary, "", "{found:?}");
        assert!(found.cut_revision.is_some(), "{found:?}");
    });
}

/// Each day is done by itself, and one Experience can be over both.
#[test]
fn an_experience_over_two_days_loses_the_emails_of_both() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let next = "20261111";
    let mut note = activity("note", &[LETTER], "a postcard");
    note["stream"] = json!("import.email");
    let rows = format!("facets/work/activities/{next}.jsonl");
    write(rp, &rows, format!("{note}\n").as_bytes());
    let mut card = exp_ref("import.email", "note");
    card.day = next.to_owned();
    let path = format!("facets/work/experiences/{DAY}.jsonl");
    let mut row = experience(rp, &was.id).unwrap();
    row.activities.push(card.clone());
    row.moments
        .push(exp_moment("m4", "A postcard.", vec![card], &[]));
    write(rp, &path, format!("{}\n", json!(row)).as_bytes());

    let letters: Vec<_> = [DAY, next]
        .map(|day| solstone_core_retention::receipt::Target {
            day: day.to_owned(),
            stream: "import.email".to_owned(),
            dir: LETTER.to_owned(),
        })
        .into();
    fs::remove_dir_all(rp.join(format!("chronicle/{DAY}/import.email/{LETTER}"))).unwrap();
    MadeFromIt::new()
        .purge_email_segments(rp, "op", &letters, &[], &[])
        .unwrap();
    let row = experience(rp, &was.id).unwrap();
    let moments: Vec<_> = row.moments.iter().map(|had| had.id.as_str()).collect();
    assert_eq!(moments, ["m1", "m2"]);
    assert_eq!(row.summary, "");
    // It was one delete, as of the second day.
    assert_eq!(row.cuts_out.len(), 1, "{:?}", row.cuts_out);
    assert_eq!(Some(row.cuts_out[0].revision), row.cut_revision);
    assert_eq!(row.revision, was.revision + 2);
}

#[test]
fn a_copy_that_cannot_be_read_does_not_keep_the_others_from_being_told() {
    for unreadable in [0, 1] {
        let (root, was) = with_a_letter();
        let rp = root.path();
        let made = MadeFromIt::new();
        let items = [delete(rp, A, &made), delete(rp, D, &made)];
        let kept = |at: usize| rp.join(format!(".trash/{}/kept/experiences.json", items[at].id));
        fs::remove_file(kept(unreadable)).unwrap();
        fs::create_dir(kept(unreadable)).unwrap();
        purge_the_letter(rp).unwrap();
        let other = 1 - unreadable;
        recover(rp, &items[other]);
        let row = experience(rp, &was.id).unwrap();
        assert!(!format!("{row:?}").contains("letter"), "{row:?}");
        // Asked for again, it finds nothing more to say.
        purge_the_letter(rp).unwrap();
    }
}

/// A note that can't be read can be of any email in it. What is being erased takes none.
#[test]
fn a_note_that_cannot_be_read_leaves_the_emails_out() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let alpha = delete(rp, A, &MadeFromIt::new());
    purge_the_letter(rp).unwrap();
    change_kept(rp, &alpha, |copy| {
        copy.insert("lost_since".to_owned(), json!("?"));
    });
    recover(rp, &alpha);
    no_letter_in(rp, &was.id);

    let (root, _) = with_a_letter();
    let rp = root.path();
    let mut alpha = delete(rp, A, &MadeFromIt::new());
    alpha.state = solstone_core_trash::State::Erasing;
    let record = format!(".trash/{}/item.json", alpha.id);
    write(rp, &record, &serde_json::to_vec(&alpha).unwrap());
    let kept = rp.join(format!(".trash/{}/kept/experiences.json", alpha.id));
    let was = fs::read(&kept).unwrap();
    purge_the_letter(rp).unwrap();
    assert_eq!(fs::read(&kept).unwrap(), was);
}

/// No email was deleted, so all of it comes back, the email's part too.
#[test]
fn a_stretch_brings_back_an_experience_that_has_an_email_in_it() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let gone = delete_stretch(rp);
    assert_eq!(links(&experience(rp, &was.id).unwrap()), ["mail"]);
    recover_stretch(rp, &gone);
    let mut now = experience(rp, &was.id).unwrap();
    assert!(now.cut_revision.is_none() && now.cuts_out.is_empty());
    now.revision = was.revision;
    now.composed_at.clone_from(&was.composed_at);
    now.updated_at.clone_from(&was.updated_at);
    assert_eq!(now, was);
}

/// A delete that stopped once it had cut the Experience, and ran again, is one delete.
#[test]
fn a_delete_that_ran_twice_is_undone_by_one_recover() {
    let (root, seeded) = one_activity_over_both();
    let rp = root.path();
    let made = MadeFromIt::new();
    let item = delete(rp, D, &made);
    assert_eq!(experience(rp, &seeded.id).unwrap().cuts_out.len(), 1);
    let taken = [solstone_core_retention::receipt::Target {
        day: DAY.to_owned(),
        stream: "laptop".to_owned(),
        dir: D.to_owned(),
    }];
    MadeFromIt::new()
        .recordings_changed(rp, &item, Change::Detached, &taken)
        .unwrap();
    assert_eq!(experience(rp, &seeded.id).unwrap().cuts_out.len(), 1);
    recover(rp, &item);
    let row = experience(rp, &seeded.id).unwrap();
    assert!(row.cut_revision.is_none() && row.cuts_out.is_empty());
}

#[test]
fn a_stretch_inside_one_activity_brings_its_experience_back_whole() {
    let (root, seeded) = one_activity_over_both();
    stretch_there_and_back(root.path(), &seeded.id);
    assert_as_it_was_and_owed(root.path(), &seeded, "stretch");
}

#[test]
fn what_the_owner_wrote_between_two_recovers_stays() {
    let (root, seeded, one, two) = both_deleted(A, D);
    let rp = root.path();
    recover(rp, &one);
    owner_edits(rp, &seeded.id, titled("My own name for it"));
    recover(rp, &two);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(back.title, "My own name for it");
    assert!(back.owner_holds.title);
    assert_eq!(links(&back), ["alpha", "bravo"]);
}

#[test]
fn what_the_owner_wrote_between_two_deletes_comes_back_with_the_second() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let made = MadeFromIt::new();
    let one = delete(rp, A, &made);
    owner_edits(rp, &seeded.id, titled("My own name for it"));
    let two = delete(rp, D, &made);
    recover(rp, &one);
    recover(rp, &two);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(back.title, "My own name for it");
    assert!(back.owner_holds.title);
    assert_eq!(links(&back), ["alpha", "bravo"]);
}

#[test]
fn an_activity_the_owner_took_out_while_a_recording_waited_stays_out() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
    let a = delete(rp, A, &MadeFromIt::new());
    solstone_core_facets::mutate_experience_activities(
        rp,
        "work",
        DAY,
        &seeded.id,
        solstone_core_facets::ExperienceActivitiesMutation {
            add: vec![],
            remove: vec![exp_ref("laptop", "charlie")],
            note: None,
        },
        "owner:web",
        "2026-11-10T13:00:00Z",
    )
    .unwrap();
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "bravo"]);
    assert_eq!(
        back.owner_holds.excluded_activities,
        [exp_ref("laptop", "charlie")]
    );
}

#[test]
fn a_moment_that_cites_one_of_its_activitys_recordings_comes_back_once() {
    let root = journal();
    let rp = root.path();
    let rows = [
        activity("alpha", &[A], "planning the launch"),
        activity("bravo", &[C, D], "heron talk"),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    let seeded = seed_over_two(rp);
    stretch_there_and_back(rp, &seeded.id);
    assert_as_it_was_and_owed(rp, &seeded, "stretch");
}

fn edited_at(
    rp: &Path,
    id: &str,
    patch: solstone_core_facets::ExperienceDirectPatch,
    at: &str,
) -> solstone_core_facets::ExperienceRecord {
    solstone_core_facets::update_experience_direct(rp, "work", DAY, id, patch, "owner:web", at)
        .unwrap()
}

/// The live row's moments as the page sends them back, with one changed.
fn moments_with(
    rp: &Path,
    id: &str,
    change: impl FnOnce(&mut Vec<solstone_core_facets::ExperienceMoment>),
) -> solstone_core_facets::ExperienceDirectPatch {
    let mut moments = experience(rp, id).unwrap().moments;
    change(&mut moments);
    solstone_core_facets::ExperienceDirectPatch {
        moments: Some(moments),
        ..Default::default()
    }
}

fn reworded(rp: &Path, id: &str, moment: &str, words: &str, at: &str) {
    let patch = moments_with(rp, id, |moments| {
        let one = moments.iter_mut().find(|m| m.id == moment).unwrap();
        one.summary = words.to_owned();
    });
    edited_at(rp, id, patch, at);
}

fn without_moment(rp: &Path, id: &str, moment: &str, at: &str) {
    let patch = moments_with(rp, id, |moments| moments.retain(|m| m.id != moment));
    edited_at(rp, id, patch, at);
}

fn words_of(row: &solstone_core_facets::ExperienceRecord, id: &str) -> Vec<String> {
    row.moments
        .iter()
        .filter(|m| m.id == id)
        .map(|m| m.summary.clone())
        .collect()
}

fn members(
    rp: &Path,
    id: &str,
    add: &[&str],
    remove: &[&str],
    at: &str,
) -> solstone_core_facets::ExperienceRecord {
    let refs = |ids: &[&str]| ids.iter().map(|id| exp_ref("laptop", id)).collect();
    solstone_core_facets::mutate_experience_activities(
        rp,
        "work",
        DAY,
        id,
        solstone_core_facets::ExperienceActivitiesMutation {
            add: refs(add),
            remove: refs(remove),
            note: None,
        },
        "owner:web",
        at,
    )
    .unwrap()
}

#[test]
fn a_moment_the_owner_took_out_between_two_deletes_stays_out() {
    // `m3` is drawn from both, so each copy has it with its own links.
    for (gone, held) in [("m2", true), ("m2", false), ("m3", true)] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
            if held {
                row.owner_holds.moment_ids.insert(gone.to_owned());
            }
        });
        let made = MadeFromIt::new();
        let one = delete(rp, A, &made);
        without_moment(rp, &seeded.id, gone, "2026-11-10T13:00:00Z");
        let two = delete(rp, D, &made);
        recover(rp, &one);
        recover(rp, &two);
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(links(&back), ["alpha", "bravo"]);
        assert!(!moment_ids(&back).contains(&gone), "{gone} held: {held}");
        assert!(moment_ids(&back).contains(&"m1"), "{gone} held: {held}");
    }
}

#[test]
fn a_moment_written_again_after_the_owner_took_it_out_stays() {
    let root = separate_activities();
    let rp = root.path();
    let words = "Composed again from bravo.";
    let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
        row.moments[1] = exp_moment("m2", words, vec![], &[]);
        row.owner_holds.moment_ids.insert("m2".to_owned());
    });
    let made = MadeFromIt::new();
    let one = delete(rp, A, &made);
    without_moment(rp, &seeded.id, "m2", "2026-11-10T13:00:00Z");
    compose(rp, &seeded.id, &[("bravo", D)], &after_the_delete());
    let two = delete(rp, D, &made);
    recover(rp, &one);
    recover(rp, &two);
    let back = experience(rp, &seeded.id).unwrap();
    let written = back.moments.iter().filter(|m| m.summary == words).count();
    assert_eq!(written, 1);
}

#[test]
fn a_moment_the_owner_took_out_while_a_recording_waited_stays_out() {
    for (held, added) in [(true, false), (false, false), (true, true), (false, true)] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
            if held {
                row.owner_holds.moment_ids.insert("m3".to_owned());
            }
            row.moments[2].activity_refs = vec![exp_ref("laptop", "bravo")];
            row.moments[2].segment_refs = vec![at(D)];
        });
        let a = delete(rp, A, &MadeFromIt::new());
        without_moment(rp, &seeded.id, "m3", "2026-11-10T13:00:00Z");
        if added {
            // A copy that doesn't say what left before it, and an activity it lacks.
            change_kept(rp, &a, |kept| drop(kept.remove("sources")));
            members(rp, &seeded.id, &["charlie"], &[], "2026-11-10T13:10:00Z");
        }
        recover(rp, &a);
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(moment_ids(&back), ["m1", "m2"], "{held} {added}");
    }
}

#[test]
fn what_the_owner_wrote_in_two_moments_at_two_times_all_stays() {
    for linked in ["to its activity", "to its recording", "to nothing"] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
            if linked != "to its activity" {
                row.moments[1].activity_refs.clear();
            }
            if linked == "to nothing" {
                row.moments[1].segment_refs.clear();
                row.owner_holds.moment_ids.insert("m2".to_owned());
            }
        });
        let made = MadeFromIt::new();
        let one = delete(rp, A, &made);
        reworded(rp, &seeded.id, "m2", "My second.", "2026-11-10T13:00:00Z");
        let two = delete(rp, D, &made);
        recover(rp, &one);
        reworded(rp, &seeded.id, "m1", "My first.", "2026-11-10T14:00:00Z");
        recover(rp, &two);
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(words_of(&back, "m1"), ["My first."], "linked: {linked}");
        assert_eq!(words_of(&back, "m2"), ["My second."], "linked: {linked}");
        for id in ["m1", "m2"] {
            assert!(back.owner_holds.moment_ids.contains(id));
            assert!(back.owner_edit_revisions.moment_ids.contains_key(id));
        }
        // Each edit is told once, in the order they were made.
        let times: Vec<&str> = back
            .edits
            .iter()
            .filter(|edit| edit["fields"] == json!(["moments"]))
            .map(|edit| edit["timestamp"].as_str().unwrap())
            .collect();
        assert_eq!(times, ["2026-11-10T13:00:00Z", "2026-11-10T14:00:00Z"]);
    }
}

/// What an edit replaced goes when a recording that may have given it is out. The
/// others it listed weren't changed by it, and an earlier edit of one still counts.
#[test]
fn an_edit_that_lost_what_it_replaced_counts_only_for_the_moment_it_changed() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
        row.owner_holds.moment_ids.insert("m2".to_owned());
    });
    let made = MadeFromIt::new();
    let c = delete(rp, C, &made);
    let a = delete(rp, A, &made);
    reworded(rp, &seeded.id, "m2", "My second.", "2026-11-10T13:00:00Z");
    let d = delete(rp, D, &made);
    recover(rp, &a);
    reworded(rp, &seeded.id, "m1", "My first.", "2026-11-10T14:00:00Z");
    recover(rp, &c);
    let last = |rp: &Path| experience(rp, &seeded.id).unwrap().edits.pop().unwrap();
    assert_eq!(last(rp)["timestamp"], "2026-11-10T14:00:00Z");
    assert!(last(rp).get("before").is_none(), "{}", last(rp));
    recover(rp, &d);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "bravo", "charlie"]);
    assert_eq!(words_of(&back, "m1"), ["My first."]);
    assert_eq!(words_of(&back, "m2"), ["My second."]);
}

#[test]
fn a_moment_the_owner_reworded_after_taking_it_out_elsewhere_stays() {
    // It came back with the first recording. The later of the two edits counts.
    for (reworded_at, stays) in [
        ("2026-11-10T14:00:00Z", true),
        ("2026-11-10T12:30:00Z", false),
    ] {
        for linked in [true, false] {
            let root = separate_activities();
            let rp = root.path();
            let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
                if !linked {
                    row.moments[1].activity_refs.clear();
                    row.moments[1].segment_refs.clear();
                }
                row.owner_holds.moment_ids.insert("m2".to_owned());
            });
            let made = MadeFromIt::new();
            let one = delete(rp, A, &made);
            without_moment(rp, &seeded.id, "m2", "2026-11-10T13:00:00Z");
            let two = delete(rp, D, &made);
            recover(rp, &one);
            reworded(rp, &seeded.id, "m2", "My second.", reworded_at);
            recover(rp, &two);
            let back = experience(rp, &seeded.id).unwrap();
            let wanted: &[&str] = if stays { &["My second."] } else { &[] };
            assert_eq!(words_of(&back, "m2"), wanted, "{reworded_at} {linked}");
            assert_eq!(
                back.owner_holds.moment_ids.contains("m2"),
                stays,
                "{reworded_at} {linked}"
            );
        }
    }
}

#[test]
fn a_moment_that_took_anothers_number_is_not_taken_for_it() {
    // Until 2.0.122 a compose numbered its moments from the start again.
    for number in ["m1", "m2"] {
        moments_stay_apart_when_the_live_one_is(number);
    }
}

fn moments_stay_apart_when_the_live_one_is(number: &str) {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let a = delete(rp, A, &MadeFromIt::new());
    compose(rp, &seeded.id, &[("bravo", D)], &after_the_delete());
    let mut row = experience(rp, &seeded.id).unwrap();
    assert_eq!(moment_ids(&row), ["m2"]);
    row.moments[0].id = number.to_owned();
    write(
        rp,
        &format!("facets/work/experiences/{DAY}.jsonl"),
        format!("{}\n", serde_json::to_string(&row).unwrap()).as_bytes(),
    );
    reworded(rp, &seeded.id, number, "My talk.", &after_the_delete());
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    let find = |words: &str| {
        let mut found = back.moments.iter().filter(|m| m.summary == words);
        let one = found.next().expect(words);
        assert!(found.next().is_none(), "{words}");
        one
    };
    let mine = find("My talk.");
    assert_eq!(mine.id, number);
    assert_eq!(mine.activity_refs, [exp_ref("laptop", "bravo")]);
    assert_eq!(mine.segment_refs, [at(D)]);
    assert!(back.owner_holds.moment_ids.contains(number));
    let planning = find("Planning.");
    assert_eq!(planning.activity_refs, [exp_ref("laptop", "alpha")]);
    assert_eq!(planning.segment_refs, [at(A)]);
    assert!(!back.owner_holds.moment_ids.contains(&planning.id));
    let ids: std::collections::BTreeSet<&str> = moment_ids(&back).into_iter().collect();
    assert_eq!(ids.len(), back.moments.len(), "no number twice");
    // The compose wrote `bravo`'s own moment again, so its older words stay out.
    let older = |m: &solstone_core_facets::ExperienceMoment| m.summary == "heron-moment";
    assert!(!back.moments.iter().any(older));
}

#[test]
fn an_older_copy_brings_back_what_rests_on_an_activity_that_was_only_narrowed() {
    let root = journal();
    let rp = root.path();
    let rows = [
        activity("alpha", &[A, C], "planning the launch"),
        activity("delta", &[D], "a walk"),
    ];
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        text.as_bytes(),
    );
    let alpha = || exp_ref("laptop", "alpha");
    let seeded = seed_experience(
        rp,
        vec![alpha()],
        "Planning.",
        vec![
            exp_moment("m1", "Planning.", vec![alpha()], &[at(A)]),
            exp_moment("m2", "Reviewing.", vec![alpha()], &[at(C)]),
        ],
        &[],
        |_| {},
    );
    let a = delete(rp, A, &MadeFromIt::new());
    change_kept(rp, &a, |kept| drop(kept.remove("sources")));
    assert_eq!(moment_ids(&experience(rp, &seeded.id).unwrap()).len(), 0);
    members(rp, &seeded.id, &["delta"], &[], "2026-11-10T13:00:00Z");
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "delta"]);
    assert_eq!(back.moments, seeded.moments);
    assert_eq!(back.summary, "Planning.");
}

#[test]
fn a_copy_does_not_count_its_own_recording_as_taken_out_before_it() {
    let (root, seeded, _a, b) = both_deleted(A, D);
    let rp = root.path();
    let bytes = solstone_core_trash::kept(rp, &b.id, super::KEPT_EXPERIENCES)
        .unwrap()
        .unwrap();
    let kept: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        kept["sources"][0]["left"],
        json!([format!("{DAY}/laptop/{A}")])
    );
    let copy: solstone_core_facets::ExperienceRecord =
        serde_json::from_value(kept["records"][0].clone()).unwrap();
    recover(rp, &b);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(back.moments, copy.moments);
    assert_eq!(back.activities, copy.activities);
    // What the first delete took a part in is all that is left out.
    assert_eq!(back.title, "");
}

#[test]
fn a_moment_drawn_from_both_recordings_that_the_owner_reworded_comes_back_once() {
    for (first, second) in [(A, D), (D, A)] {
        for first_back_first in [true, false] {
            let root = separate_activities();
            let rp = root.path();
            let seeded = seed_over_two(rp);
            reworded(rp, &seeded.id, "m3", "My own.", "2026-11-10T12:30:00Z");
            let made = MadeFromIt::new();
            let one = delete(rp, first, &made);
            let two = delete(rp, second, &made);
            let order = if first_back_first {
                [&one, &two]
            } else {
                [&two, &one]
            };
            for item in order {
                recover(rp, item);
            }
            let case = format!("{first} deleted first, back first: {first_back_first}");
            let back = experience(rp, &seeded.id).unwrap();
            assert_eq!(moment_ids(&back), ["m1", "m2", "m3"], "{case}");
            let one = the_shared_moment(&back, &case);
            assert_eq!(one.activity_refs, seeded.moments[2].activity_refs, "{case}");
            assert_eq!(one.segment_refs, seeded.moments[2].segment_refs, "{case}");
        }
    }
}

/// The one of `m3` there is, with its links in order.
fn the_shared_moment(
    row: &solstone_core_facets::ExperienceRecord,
    case: &str,
) -> solstone_core_facets::ExperienceMoment {
    let all: Vec<_> = row
        .moments
        .iter()
        .filter(|m| m.summary == "My own.")
        .collect();
    assert_eq!(all.len(), 1, "{case}");
    let mut one = all[0].clone();
    assert_eq!(one.id, "m3", "{case}");
    assert!(row.owner_holds.moment_ids.contains("m3"), "{case}");
    one.activity_refs.sort();
    one.segment_refs.sort();
    one
}

#[test]
fn a_moment_drawn_from_both_recordings_has_no_link_to_the_one_that_was_erased() {
    for (first, second) in [(A, D), (D, A)] {
        for erase_first in [true, false] {
            let root = separate_activities();
            let rp = root.path();
            let seeded = seed_over_two(rp);
            reworded(rp, &seeded.id, "m3", "My own.", "2026-11-10T12:30:00Z");
            let made = MadeFromIt::new();
            let one = delete(rp, first, &made);
            let two = delete(rp, second, &made);
            let (gone, back, key) = if erase_first {
                (&one, &two, second)
            } else {
                (&two, &one, first)
            };
            erase(rp, gone);
            recover(rp, back);
            let case = format!("{first} deleted first, erased: {erase_first}");
            let row = experience(rp, &seeded.id).unwrap();
            let shared = the_shared_moment(&row, &case);
            let left = if key == A { "alpha" } else { "bravo" };
            assert_eq!(shared.activity_refs, [exp_ref("laptop", left)], "{case}");
            assert_eq!(shared.segment_refs, [at(key)], "{case}");
        }
    }
}

#[test]
fn a_moment_gets_no_link_to_a_recording_that_may_still_be_out() {
    for case in ["a damaged marker", "another recording of that time"] {
        let root = separate_activities();
        let rp = root.path();
        let all = ["alpha", "bravo", "charlie"];
        let seeded = seed_over(rp, &all, |row| {
            row.moments[2].activity_refs = all.map(|id| exp_ref("laptop", id)).to_vec();
            row.moments[2].segment_refs = vec![at(A), at(D), at(C)];
        });
        reworded(rp, &seeded.id, "m3", "My own.", "2026-11-10T12:30:00Z");
        let made = MadeFromIt::new();
        let [a, d, _c] = [A, D, C].map(|key| delete(rp, key, &made));
        recover(rp, &a);
        let place = format!("chronicle/{DAY}/laptop/{C}");
        if case == "a damaged marker" {
            fs::write(rp.join(&place).join("tombstone.json"), b"{not json").unwrap();
        } else {
            write(rp, &format!("{place}_again/audio.flac"), b"sound");
        }
        recover(rp, &d);
        let shared = the_shared_moment(&experience(rp, &seeded.id).unwrap(), case);
        let both = [exp_ref("laptop", "alpha"), exp_ref("laptop", "bravo")];
        assert_eq!(shared.activity_refs, both, "{case}");
        assert_eq!(shared.segment_refs, [at(A), at(D)], "{case}");
    }
}

#[test]
fn earlier_words_stay_out_while_a_recording_may_still_be_out() {
    let damage = |rp: &Path| {
        let marker = format!("chronicle/{DAY}/laptop/{C}/tombstone.json");
        fs::write(rp.join(marker), b"{not json").unwrap();
    };
    let edit_at = |row: &solstone_core_facets::ExperienceRecord, at: &str| {
        let made = row.edits.iter().find(|edit| edit["timestamp"] == at);
        made.unwrap().clone()
    };
    let all = ["alpha", "bravo", "charlie"];

    // The row in its place lost them, and the copy that comes back has them.
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &all, |_| {});
    let made = MadeFromIt::new();
    let [a, d, _c] = [A, D, C].map(|key| delete(rp, key, &made));
    recover(rp, &a);
    damage(rp);
    recover(rp, &d);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), all);
    let edit = edit_at(&back, "2026-11-10T11:30:00Z");
    assert!(edit.get("before").is_none(), "{edit}");
    assert_eq!(back.journal_additions[0].prior, None);

    // The copy has them, and the row in its place lost them to an erase. What
    // the edit didn't change goes too.
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &all, |_| {});
    reworded(rp, &seeded.id, "m1", "My first.", "2026-11-10T12:30:00Z");
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    erase(rp, &delete(rp, C, &made));
    damage(rp);
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    let edit = edit_at(&back, "2026-11-10T12:30:00Z");
    assert!(edit.get("before").is_none(), "{edit}");
    let set = edit["set"]["moments"].as_array().unwrap();
    let words: Vec<&Value> = set.iter().map(|moment| &moment["summary"]).collect();
    assert_eq!(words, ["My first."]);
}

#[test]
fn two_moments_in_the_same_words_at_two_times_stay_two() {
    for held in [true, false] {
        for first_back_first in [true, false] {
            let root = separate_activities();
            let rp = root.path();
            let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
                row.moments.truncate(2);
                for moment in &mut row.moments {
                    moment.summary = "Stand-up.".to_owned();
                    if held {
                        row.owner_holds.moment_ids.insert(moment.id.clone());
                    }
                }
                row.moments[1].started_at = "2026-11-10 10:00".to_owned();
                row.moments[1].ended_at = "2026-11-10 10:10".to_owned();
            });
            let made = MadeFromIt::new();
            let one = delete(rp, A, &made);
            let two = delete(rp, D, &made);
            let order = if first_back_first {
                [&one, &two]
            } else {
                [&two, &one]
            };
            for item in order {
                recover(rp, item);
            }
            let back = experience(rp, &seeded.id).unwrap();
            assert_eq!(back.moments, seeded.moments, "{held} {first_back_first}");
        }
    }
}

#[test]
fn an_experience_muted_while_a_recording_waited_stays_muted() {
    let mute = |rp: &Path, id: &str, hidden: bool, at: &str| {
        solstone_core_facets::set_experience_hidden(
            rp,
            "work",
            DAY,
            id,
            hidden,
            "owner:web",
            None,
            at,
        )
        .unwrap();
    };
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let made = MadeFromIt::new();
    let one = delete(rp, A, &made);
    mute(rp, &seeded.id, true, "2026-11-10T13:00:00Z");
    recover(rp, &one);
    assert!(experience(rp, &seeded.id).unwrap().hidden);

    // Muted between two deletes, and the first deleted comes back first.
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let one = delete(rp, A, &made);
    mute(rp, &seeded.id, true, "2026-11-10T13:00:00Z");
    let two = delete(rp, D, &made);
    recover(rp, &one);
    recover(rp, &two);
    assert!(experience(rp, &seeded.id).unwrap().hidden);

    // Unless the owner has shown it again since.
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let one = delete(rp, A, &made);
    mute(rp, &seeded.id, true, "2026-11-10T13:00:00Z");
    let two = delete(rp, D, &made);
    recover(rp, &one);
    mute(rp, &seeded.id, true, "2026-11-10T14:00:00Z");
    mute(rp, &seeded.id, false, "2026-11-10T14:10:00Z");
    recover(rp, &two);
    assert!(!experience(rp, &seeded.id).unwrap().hidden);
}

#[test]
fn an_activity_the_owner_added_while_a_recording_waited_joins_what_comes_back() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let a = delete(rp, A, &MadeFromIt::new());
    members(rp, &seeded.id, &["charlie"], &[], "2026-11-10T13:00:00Z");
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "bravo", "charlie"]);
    assert_eq!(back.moments, seeded.moments);
    assert_eq!(back.title, seeded.title);
    assert_eq!(back.summary, seeded.summary);
    assert!(back.owner_holds.activities);
    assert_eq!(back.composed_at, None, "none of it is from `charlie`");
    assert!(asked_to_compose(rp, &seeded.id));
}

#[test]
fn an_activity_taken_out_on_one_side_and_put_back_on_the_other_follows_the_later() {
    let taken_out = "2026-11-10T13:00:00Z";
    for (then, listed) in [
        // Put back after it was taken out, or before; or only listed by an edit
        // of another activity.
        (Some(("charlie", "2026-11-10T14:00:00Z")), true),
        (Some(("charlie", "2026-11-10T12:30:00Z")), false),
        (Some(("golf", "2026-11-10T14:00:00Z")), false),
        (None, false),
    ] {
        let root = separate_activities();
        let rp = root.path();
        with_golf(rp);
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
        let made = MadeFromIt::new();
        let one = delete(rp, A, &made);
        members(rp, &seeded.id, &[], &["charlie"], taken_out);
        let two = delete(rp, D, &made);
        recover(rp, &one);
        if let Some((activity, at)) = then {
            if activity == "charlie" {
                members(rp, &seeded.id, &[], &["charlie"], "2026-11-10T12:20:00Z");
            }
            members(rp, &seeded.id, &[activity], &[], at);
        }
        recover(rp, &two);
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(links(&back).contains(&"charlie"), listed, "{then:?}");
        assert_eq!(
            back.owner_holds.excluded_activities.is_empty(),
            listed,
            "{then:?}"
        );
        assert!(links(&back).starts_with(&["alpha", "bravo"]), "{then:?}");
    }
}

/// A journal where `golf` is over one more recording.
fn with_golf(rp: &Path) {
    let day = format!("facets/work/activities/{DAY}.jsonl");
    let mut rows = fs::read_to_string(rp.join(&day)).unwrap();
    rows.push_str(&format!("{}\n", activity("golf", &[B], "a walk")));
    write(rp, &day, rows.as_bytes());
}

/// An erase drops what earlier edits replaced. One that added `golf` still lists
/// `charlie`, and that doesn't put it back. One that did put it back still does.
/// The one that took it out can have lost what it replaced too.
#[test]
fn an_activity_only_listed_by_an_edit_that_lost_what_it_replaced_stays_out() {
    for (out_at_first, both_lost) in [(false, false), (false, true), (true, false)] {
        let root = separate_activities();
        let rp = root.path();
        with_golf(rp);
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
        let made = MadeFromIt::new();
        let charlie: &[&str] = &["charlie"];
        if out_at_first {
            members(rp, &seeded.id, &[], charlie, "2026-11-10T12:30:00Z");
        }
        let one = delete(rp, A, &made);
        if !out_at_first {
            members(rp, &seeded.id, &[], charlie, "2026-11-10T13:00:00Z");
        }
        let two = delete(rp, D, &made);
        if both_lost {
            change_kept(rp, &two, |kept| {
                let edits = kept["records"][0]["edits"].as_array_mut().unwrap();
                let took_out = edits.last_mut().unwrap().as_object_mut().unwrap();
                assert_eq!(took_out["timestamp"], "2026-11-10T13:00:00Z");
                took_out.remove("before").unwrap();
            });
        }
        recover(rp, &one);
        let add: &[&str] = if out_at_first {
            &["charlie", "golf"]
        } else {
            &["golf"]
        };
        members(rp, &seeded.id, add, &[], "2026-11-10T14:00:00Z");
        let walk = delete(rp, B, &made);
        erase(rp, &walk);
        let last = experience(rp, &seeded.id).unwrap().edits.pop().unwrap();
        assert_eq!(last["timestamp"], "2026-11-10T14:00:00Z");
        assert!(last.get("before").is_none(), "{last}");
        recover(rp, &two);
        let back = experience(rp, &seeded.id).unwrap();
        let wanted: &[&str] = if out_at_first {
            &["alpha", "bravo", "charlie"]
        } else {
            &["alpha", "bravo"]
        };
        assert_eq!(links(&back), wanted);
        let excluded = &back.owner_holds.excluded_activities;
        assert_eq!(
            excluded.contains(&exp_ref("laptop", "charlie")),
            !out_at_first
        );
    }
}

#[test]
fn the_later_of_two_edits_of_one_thing_wins() {
    for (between_deletes, between_recovers, wins) in [
        ("2026-11-10T13:00:00Z", "2026-11-10T14:00:00Z", "Second"),
        ("2026-11-10T14:00:00+00:00", "2026-11-10T13:59:00Z", "First"),
        // Two offsets of one instant, and a time that says nothing.
        (
            "2026-11-10T14:00:00Z",
            "2026-11-10T07:00:00-07:00",
            "Second",
        ),
        ("2026-11-10T14:00:00Z", "yesterday", "Second"),
        ("yesterday", "2026-11-10T14:00:00Z", "Second"),
    ] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let patch = |words: &str| solstone_core_facets::ExperienceDirectPatch {
            title: Some(words.to_owned()),
            summary: Some(words.to_owned()),
            locations: Some(vec![words.to_owned()]),
            ..Default::default()
        };
        let made = MadeFromIt::new();
        let one = delete(rp, A, &made);
        edited_at(rp, &seeded.id, patch("First"), between_deletes);
        let two = delete(rp, D, &made);
        recover(rp, &one);
        edited_at(rp, &seeded.id, patch("Second"), between_recovers);
        recover(rp, &two);
        let back = experience(rp, &seeded.id).unwrap();
        let case = format!("{between_deletes} {between_recovers}");
        assert_eq!(back.title, wins, "{case}");
        assert_eq!(back.summary, wins, "{case}");
        assert_eq!(back.locations, [wins], "{case}");
        assert!(back.owner_holds.title && back.owner_holds.summary);
    }
}

#[test]
fn three_recordings_come_back_in_any_order() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
            row.moments.push(exp_moment(
                "m4",
                "Reviewing.",
                vec![exp_ref("laptop", "charlie")],
                &[at(C)],
            ));
        });
        edited_at(
            rp,
            &seeded.id,
            titled("My own name for it"),
            "2026-11-10T12:30:00Z",
        );
        reworded(rp, &seeded.id, "m4", "My review.", "2026-11-10T12:40:00Z");
        let made = MadeFromIt::new();
        let items = [A, D, C].map(|key| delete(rp, key, &made));
        assert!(experience(rp, &seeded.id).is_none());
        let mut number = 0;
        for at in order {
            recover(rp, &items[at]);
            let now = experience(rp, &seeded.id).unwrap().revision;
            assert!(now >= number, "{order:?}");
            number = now;
        }
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(links(&back), ["alpha", "bravo", "charlie"], "{order:?}");
        assert_eq!(back.title, "My own name for it", "{order:?}");
        assert_eq!(back.started_at, seeded.started_at, "{order:?}");
        assert_eq!(back.ended_at, seeded.ended_at, "{order:?}");
        let ids = moment_ids(&back);
        assert_eq!(words_of(&back, "m4"), ["My review."], "{order:?}");
        for id in ["m1", "m2", "m4"] {
            assert!(ids.contains(&id), "{order:?} {ids:?}");
        }
        assert_eq!(back.edits.len(), seeded.edits.len() + 2, "{order:?}");
    }
}

/// The owner edits it between the deletes, and again after each recording that
/// comes back. The last edit of each thing is what it says in the end.
#[test]
fn edits_between_three_deletes_and_recovers_all_stay_in_any_order() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
            row.moments.push(exp_moment(
                "m4",
                "Reviewing.",
                vec![exp_ref("laptop", "charlie")],
                &[at(C)],
            ));
        });
        let id = &seeded.id;
        let made = MadeFromIt::new();
        let mut says = BTreeMap::from([
            ("m1", "Planning.".to_owned()),
            ("m2", "heron-moment".to_owned()),
            ("m4", "Reviewing.".to_owned()),
        ]);
        let moments = ["m1", "m2", "m4"];
        let mut items = vec![delete(rp, A, &made)];
        for (key, moment, time) in [(D, "m2", "13:00"), (C, "m4", "13:10")] {
            let words = format!("{moment} at {time}");
            reworded(rp, id, moment, &words, &format!("2026-11-10T{time}:00Z"));
            says.insert(moment, words);
            items.push(delete(rp, key, &made));
        }
        for (at, time) in order.into_iter().zip(["14:00", "14:10", "14:20"]) {
            recover(rp, &items[at]);
            let words = format!("{} at {time}", moments[at]);
            let when = format!("2026-11-10T{time}:00Z");
            reworded(rp, id, moments[at], &words, &when);
            says.insert(moments[at], words);
            edited_at(rp, id, titled(&format!("Named at {time}")), &when);
        }
        let back = experience(rp, id).unwrap();
        assert_eq!(links(&back), ["alpha", "bravo", "charlie"], "{order:?}");
        assert_eq!(back.title, "Named at 14:20", "{order:?}");
        for (moment, words) in says {
            assert_eq!(words_of(&back, moment), [words], "{order:?} {moment}");
            assert!(back.owner_holds.moment_ids.contains(moment), "{order:?}");
        }
    }
}

#[test]
fn an_experiences_number_goes_up_with_what_it_says_and_never_down() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    let made = MadeFromIt::new();
    let number = || experience(rp, &seeded.id).unwrap().revision;
    let a = delete(rp, A, &made);
    let cut = number();
    assert!(cut > seeded.revision);
    let held: Vec<(std::path::PathBuf, Vec<u8>)> =
        ["item.json", "kept/experiences.json", "kept/made-from.json"]
            .into_iter()
            .map(|name| {
                let path = rp.join(format!(".trash/{}/{name}", a.id));
                let bytes = fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect();
    recover(rp, &a);
    let back = number();
    assert!(back > cut);
    // Run again after a stop, it says nothing new.
    for (path, bytes) in held {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    recover(rp, &a);
    assert_eq!(number(), back);
}

#[test]
fn what_a_share_waits_for_still_waits_when_a_recording_comes_back() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
        row.journal_additions[0].activities =
            vec![exp_ref("laptop", "alpha"), exp_ref("laptop", "bravo")];
        row.journal_additions[0].media_refs = vec![at(A), at(D)];
    });
    for first_back_first in [true, false] {
        let made = MadeFromIt::new();
        let one = delete(rp, A, &made);
        let two = delete(rp, D, &made);
        let order = if first_back_first {
            [&one, &two]
        } else {
            [&two, &one]
        };
        for item in order {
            recover(rp, item);
        }
        let back = experience(rp, &seeded.id).unwrap();
        assert_eq!(back.journal_additions.len(), 1);
        let mut waits = back.journal_additions[0].clone();
        waits.activities.sort();
        waits.media_refs.sort();
        assert_eq!(waits.revision, seeded.journal_additions[0].revision);
        assert_eq!(waits.activities, seeded.journal_additions[0].activities);
        assert_eq!(waits.media_refs, seeded.journal_additions[0].media_refs);
    }
}

#[test]
fn words_composed_from_what_is_left_fill_what_an_erased_recording_took() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
    let made = MadeFromIt::new();
    let a = delete(rp, A, &made);
    let b = delete(rp, D, &made);
    erase(rp, &b);
    compose(rp, &seeded.id, &[("charlie", C)], &after_the_delete());
    recover(rp, &a);
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), ["alpha", "charlie"]);
    assert_eq!(back.title, "Composed again");
    assert_eq!(back.summary, "Composed again from what was left.");
    assert_eq!(heron_words(rp), Vec::<String>::new());
    assert_eq!(back.composed_at, None, "none of it is from `alpha`");
}

#[test]
fn places_the_owner_wrote_outlast_two_recovers_and_a_compose_between() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
    let made = MadeFromIt::new();
    let mine = solstone_core_facets::ExperienceDirectPatch {
        locations: Some(vec!["My own place".to_owned()]),
        ..Default::default()
    };
    edited_at(rp, &seeded.id, mine, "2026-11-10T12:30:00Z");
    let a = delete(rp, A, &made);
    compose(rp, &seeded.id, &[("bravo", D)], &after_the_delete());
    recover(rp, &a);
    assert_eq!(
        experience(rp, &seeded.id).unwrap().locations,
        ["My own place"]
    );
    let a = delete(rp, A, &made);
    let b = delete(rp, D, &made);
    erase(rp, &b);
    recover(rp, &a);
    assert_eq!(
        experience(rp, &seeded.id).unwrap().locations,
        ["My own place"]
    );
}

/// A stretch of A and D whose items hold what an earlier release kept, back.
fn earlier_stretch_there_and_back(rp: &Path, first: &str, last: &str) {
    let gone = delete_stretch(rp);
    for item in solstone_core_trash::stretch_members(rp, &gone).unwrap() {
        let holds = |key: &str| item.paths.iter().any(|path| path.ends_with(key));
        if holds(A) {
            keep_instead(rp, &item, first);
        } else if holds(D) {
            keep_instead(rp, &item, last);
        }
    }
    recover_stretch(rp, &gone);
}

#[test]
fn a_stretch_an_earlier_release_kept_comes_back_with_what_it_can() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    earlier_stretch_there_and_back(
        rp,
        kept_by_an_earlier_release!("apart-first"),
        kept_by_an_earlier_release!("apart-last"),
    );
    assert_as_it_was_and_owed(rp, &seeded, "two activities");

    // Nothing in the last copy says that it lacks what the first delete took, so
    // the moments wait to be composed again.
    let (root, seeded) = one_activity_over_both();
    let rp = root.path();
    earlier_stretch_there_and_back(
        rp,
        kept_by_an_earlier_release!("within-first"),
        kept_by_an_earlier_release!("within-last"),
    );
    let back = experience(rp, &seeded.id).unwrap();
    assert_eq!(links(&back), links(&seeded));
    assert_eq!(back.title, seeded.title);
    assert_eq!(back.summary, seeded.summary);
    assert!(asked_to_compose(rp, &seeded.id));
}

const STRAVA: &str = "import.strava";
const RIDE: &str = "080000_300";

fn day_file(rp: &Path) -> std::path::PathBuf {
    rp.join(format!("facets/work/activities/{DAY}.jsonl"))
}

fn set_hidden(rp: &Path, id: &str, hidden: bool) {
    solstone_core_facets::set_activity_hidden(
        rp,
        "work",
        DAY,
        id,
        hidden,
        "owner",
        None,
        "2026-11-10T12:10:00Z",
    )
    .unwrap()
    .unwrap();
}

/// The day of [`separate_activities`], and a ride an earlier release filed.
fn with_a_ride() -> TempDir {
    let root = separate_activities();
    let rp = root.path();
    write(
        rp,
        &format!("chronicle/{DAY}/{STRAVA}/{RIDE}/imported.md"),
        b"a ride",
    );
    let mut ride = activity("ride", &[RIDE], "a ride");
    ride["stream"] = json!(STRAVA);
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    fs::write(day_file(rp), format!("{rows}{ride}\n")).unwrap();
    root
}

/// The workout record that stands for the ride from now on.
fn fold_the_ride(rp: &Path) {
    let key = format!("{DAY}|work|ride");
    let workout = json!({"id": "workout", "source": "body", "activity": "workout",
        "account": {"key": "strava:1", "start": "2026-11-10T08:00:00+00:00",
            "end": "2026-11-10T08:05:00+00:00", "recorder": "watch"},
        "converted": {"primary": key, "decided_at": "t",
            "lines": {key.clone(): {"sha256": "x", "hidden": false, "fields": {}}}}});
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    fs::write(day_file(rp), format!("{rows}{workout}\n")).unwrap();
    let shown = solstone_core_facets::load_activity_records(rp, "work", DAY, true).unwrap();
    assert!(shown.iter().all(|row| row["id"] != "ride"), "{shown:?}");
}

/// An owner's Experience over `alpha` alone, with its own words.
fn seed_over_alpha(rp: &Path) -> solstone_core_facets::ExperienceRecord {
    seed_over(rp, &["alpha"], |row| {
        row.moments.truncate(1);
        row.journal_additions.clear();
    })
}

#[test]
fn an_activity_the_owner_hid_is_not_taken_for_a_deleted_one() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_alpha(rp);
    set_hidden(rp, "alpha", true);
    let before = experiences_on_disk(rp);
    delete(rp, D, &MadeFromIt::new());
    assert_eq!(experiences_on_disk(rp), before);
    assert!(!asked_to_compose(rp, &seeded.id), "nothing of it changed");
    set_hidden(rp, "alpha", false);
    assert_eq!(experience(rp, &seeded.id).unwrap(), seeded);
}

#[test]
fn a_ride_another_record_stands_for_is_not_taken_for_a_deleted_one() {
    let root = with_a_ride();
    let rp = root.path();
    let ride = exp_ref(STRAVA, "ride");
    let seeded = seed_experience(rp, vec![ride], "A ride.", vec![], &[], |_| {});
    fold_the_ride(rp);
    let before = experiences_on_disk(rp);
    delete(rp, D, &MadeFromIt::new());
    assert_eq!(experiences_on_disk(rp), before);
    assert!(!asked_to_compose(rp, &seeded.id), "nothing of it changed");
}

#[test]
fn a_hidden_activity_whose_own_recording_is_deleted_goes_and_comes_back() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_alpha(rp);
    set_hidden(rp, "alpha", true);
    let gone = delete(rp, A, &MadeFromIt::new());
    assert!(experience(rp, &seeded.id).is_none());
    recover(rp, &gone);
    assert_as_it_was(rp, &seeded, "recovered");
}

#[test]
fn a_hidden_activity_keeps_what_is_left_of_its_experience() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    set_hidden(rp, "alpha", true);
    delete(rp, D, &MadeFromIt::new());
    let row = experience(rp, &seeded.id).expect("the hidden activity keeps it");
    assert_eq!(links(&row), ["alpha"]);
    assert_eq!(moment_ids(&row), ["m1"]);
    assert_eq!(row.summary, "");
    assert_eq!(row.started_at, "2026-11-10T09:00:00");
    assert_eq!(row.ended_at, "2026-11-10T09:05:00");
    assert!(asked_to_compose(rp, &seeded.id));
}

/// Cut short the line of `id` in the day file, and return it as it was.
fn cut_short(rp: &Path, id: &str) -> String {
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    let starts = format!("\"id\":\"{id}\"");
    let line = rows.lines().find(|line| line.contains(&starts)).unwrap();
    fs::write(day_file(rp), rows.replace(line, &line[..20])).unwrap();
    line.to_owned()
}

/// Put back the only line that was cut short.
fn mend(rp: &Path, line: &str) {
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    fs::write(day_file(rp), rows.replace(&line[..20], line)).unwrap();
}

/// Nothing shows that an activity whose line can't be read is gone, so its Experience
/// stays. What it gave stays too, unless a recording of its stream was deleted.
#[test]
fn an_experience_stays_when_its_day_cannot_be_read() {
    for case in ["its own row", "not text", "folder"] {
        if case == "folder" && !cfg!(unix) {
            continue;
        }
        for same_stream in [false, true] {
            let root = separate_activities();
            let rp = root.path();
            write(rp, &format!("chronicle/{DAY}/phone/{D}/audio.flac"), b"x");
            let seeded = seed_over_alpha(rp);
            let folder = day_file(rp).parent().unwrap().to_path_buf();
            match case {
                "its own row" => {
                    cut_short(rp, "alpha");
                }
                "not text" => fs::write(day_file(rp), b"\xff\xfe\n").unwrap(),
                // A name that can't be followed fails for every account, root included.
                _ => {
                    fs::remove_dir_all(&folder).unwrap();
                    #[cfg(unix)]
                    std::os::unix::fs::symlink(&folder, &folder).unwrap();
                }
            }
            let before = experiences_on_disk(rp);
            let made = MadeFromIt::new();
            if same_stream {
                delete(rp, D, &made);
                let row = experience(rp, &seeded.id).expect(case);
                assert_eq!(links(&row), ["alpha"], "{case}");
                assert_eq!((row.summary.as_str(), row.moments.len()), ("", 0), "{case}");
            } else {
                delete_in(rp, "phone", D, &made);
                assert_eq!(experiences_on_disk(rp), before, "{case}");
            }
            assert_eq!(made.skipped(), [format!("{DAY}/work")], "{case}");
        }
    }
}

/// A line that can't be read costs a delete only itself: whatever the deleted recording
/// gave goes, whether the line is its own activity's, another's, or the whole file.
#[test]
fn a_delete_on_a_damaged_day_takes_what_its_recording_gave() {
    for case in ["another's line", "its own line", "not text"] {
        for names_it in [true, false] {
            let what = format!("{case}, a moment names it: {names_it}");
            let root = separate_activities();
            let rp = root.path();
            let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
                // It came back under another number in what was said before.
                let prior = row.journal_additions[0].prior.as_mut().unwrap();
                let was = prior.moments.iter_mut().find(|m| m.id == "m2").unwrap();
                was.id = "m2_1".to_owned();
                if !names_it {
                    let all = row.moments.iter_mut().chain(&mut prior.moments);
                    all.for_each(|moment| moment.segment_refs.clear());
                }
            });
            let whole = fs::read(day_file(rp)).unwrap();
            let line = match case {
                "another's line" => cut_short(rp, "charlie"),
                "its own line" => cut_short(rp, "bravo"),
                _ => {
                    fs::write(day_file(rp), b"\xff\xfe\n").unwrap();
                    String::new()
                }
            };
            let before_the_delete = experience(rp, &seeded.id).unwrap();
            let made = MadeFromIt::new();
            let gone = delete(rp, D, &made);
            assert_eq!(made.skipped(), [format!("{DAY}/work")], "{what}");

            // The row keeps its title, places and people until it's written again.
            let on_the_row = ["heron-before", "heron-person", "heron-place", "heron-title"];
            assert_eq!(heron_words(rp), on_the_row, "{what}");
            let row = experience(rp, &seeded.id).unwrap();
            let left: &[&str] = if case == "not text" { &[] } else { &["m1"] };
            assert_eq!(moment_ids(&row), left, "{what}: alpha can be read");
            let linked: &[&str] = match case {
                "another's line" => &["alpha"],
                _ => &["alpha", "bravo"],
            };
            assert_eq!(links(&row), linked, "{what}");
            assert!(asked_to_compose(rp, &seeded.id), "{what}");
            let on_disk = fs::read(day_file(rp)).unwrap();
            let talk = String::from_utf8_lossy(&on_disk).contains("heron talk");
            assert!(!talk, "{what}");
            // The composer was at work since before the delete.
            let late = solstone_core_facets::apply_composed_experience(
                rp,
                &before_the_delete,
                composed_from(&[("alpha", A), ("bravo", D)]),
                &after_the_delete(),
            );
            assert_eq!(late.unwrap(), None, "{what}");

            // Mended, bravo still says what it did. The composer isn't given it.
            if case == "not text" {
                fs::write(day_file(rp), whole).unwrap();
            } else {
                mend(rp, &line);
            }
            let given = solstone_core_facets::experience_composition_inputs(
                rp,
                &experience(rp, &seeded.id).unwrap(),
            )
            .unwrap();
            // The writer remembers removed IDs so it can clean up waiting
            // shares. Only the activity rows go to the composer.
            let ids: Vec<_> = given
                .rows
                .values()
                .flatten()
                .map(|row| row["id"].as_str())
                .collect();
            assert_eq!(ids, [Some("alpha")], "{what}: {given:?}");
            assert!(!format!("{:?}", given.rows).contains("bravo"), "{what}");

            recover(rp, &gone);
            assert_as_it_was(rp, &seeded, &what);
        }
    }
}

/// The times of an Experience are worked out again without an activity that can't be
/// read, so they don't say which recordings it was over.
#[test]
fn a_second_delete_reaches_an_activity_the_times_no_longer_hold() {
    for first in ["a delete", "the owner"] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
            row.moments.iter_mut().for_each(|m| m.segment_refs.clear());
        });
        cut_short(rp, "bravo");
        if first == "a delete" {
            delete(rp, C, &MadeFromIt::new());
        } else {
            let change = solstone_core_facets::ExperienceActivitiesMutation {
                add: vec![],
                remove: vec![exp_ref("laptop", "charlie")],
                note: None,
            };
            solstone_core_facets::mutate_experience_activities(
                rp,
                "work",
                DAY,
                &seeded.id,
                change,
                "owner",
                "2026-11-10T12:30:00Z",
            )
            .unwrap();
        }
        delete(rp, D, &MadeFromIt::new());
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(moment_ids(&row), ["m1"], "{first}");
        assert_eq!(row.summary, "", "{first}");
    }
}

/// A damaged line elsewhere doesn't keep an Experience its only activity has left.
#[test]
fn an_experience_goes_with_its_only_activity_on_a_damaged_day() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_alpha(rp);
    cut_short(rp, "charlie");
    let gone = delete(rp, A, &MadeFromIt::new());
    assert!(experience(rp, &seeded.id).is_none());
    recover(rp, &gone);
    assert_as_it_was(rp, &seeded, "recovered");
}

/// Older links name no stream, so any recording that day can be theirs.
#[test]
fn a_link_that_names_no_stream_is_of_any_on_a_damaged_day() {
    let root = separate_activities();
    let rp = root.path();
    let links = vec![exp_ref("laptop", "alpha"), exp_ref("", "bravo")];
    let moments = vec![
        exp_moment("m1", "Planning.", vec![exp_ref("laptop", "alpha")], &[]),
        exp_moment("m2", "heron-moment", vec![exp_ref("", "bravo")], &[]),
    ];
    let seeded = seed_experience(rp, links, "heron-summary", moments, &[], |_| {});
    cut_short(rp, "bravo");
    delete(rp, D, &MadeFromIt::new());
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(moment_ids(&row), ["m1"]);
    assert_eq!(heron_words(rp), Vec::<String>::new());
}

/// Two recordings of an activity that can't be read. The copy kept with one says it may
/// have been over the other, so they come back as they do on a day that can be read: all
/// of it when the last one deleted comes back first. The other way round, neither copy
/// has the moments of both, on any day, until the journal writes them again.
#[test]
fn two_recordings_of_a_damaged_activity_come_back_as_on_any_day() {
    let left_after = |damaged: bool, first_back: usize| {
        let root = separate_activities();
        let rp = root.path();
        let rows = fs::read_to_string(day_file(rp)).unwrap();
        let both = format!("\"segments\":[\"{B}\",\"{D}\"]");
        let rows = rows.replace(&format!("\"segments\":[\"{D}\"]"), &both);
        assert!(rows.contains(&both));
        fs::write(day_file(rp), rows).unwrap();
        let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
            row.moments.iter_mut().for_each(|m| m.segment_refs.clear());
        });
        if damaged {
            cut_short(rp, "bravo");
        }
        let made = MadeFromIt::new();
        let gone = [B, D].map(|key| delete(rp, key, &made));
        recover(rp, &gone[first_back]);
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(moment_ids(&row), ["m1"], "{damaged} {first_back}");
        for words in ["heron-moment", "heron-shared", "heron-summary"] {
            assert!(!heron_words(rp).contains(&words.to_owned()), "{words}");
        }
        recover(rp, &gone[1 - first_back]);
        let row = experience(rp, &seeded.id).unwrap();
        let ids: Vec<String> = moment_ids(&row).into_iter().map(str::to_owned).collect();
        (ids, row.title, row.summary)
    };
    for (first_back, moments) in [(0, &["m1"][..]), (1, &["m1", "m2", "m3"])] {
        let after = left_after(true, first_back);
        assert_eq!(after, left_after(false, first_back), "{first_back}");
        assert_eq!(after.0, moments, "{first_back}");
    }
}

/// The copy kept with one recording was made while the other was still there.
#[test]
fn what_an_erased_recording_gave_does_not_come_back_with_another() {
    for damaged in ["bravo", "alpha"] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |row| {
            row.moments.iter_mut().for_each(|m| m.segment_refs.clear());
        });
        cut_short(rp, damaged);
        let kept = delete(rp, C, &MadeFromIt::new());
        let erased = delete(rp, D, &MadeFromIt::new());
        erase(rp, &erased);
        recover(rp, &kept);
        let row = experience(rp, &seeded.id).unwrap();
        assert!(links(&row).contains(&"charlie"), "{damaged}");
        assert_eq!(heron_words(rp), Vec::<String>::new(), "{damaged}");
    }
}

#[test]
fn what_the_owner_wrote_stays_on_a_damaged_day() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo"], |row| {
        row.owner_holds.title = true;
        row.owner_holds.summary = true;
        row.owner_holds.moment_ids.insert("m2".to_owned());
    });
    cut_short(rp, "bravo");
    delete(rp, D, &MadeFromIt::new());
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(moment_ids(&row), ["m1", "m2"]);
    assert_eq!((&row.title, &row.summary), (&seeded.title, &seeded.summary));
}

#[test]
fn a_day_a_delete_could_not_read_is_reported_and_its_times_stay() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    fs::write(day_file(rp), b"\xff\xfe\n").unwrap();
    let made = MadeFromIt::new();
    delete(rp, A, &made);
    assert!(
        made.skipped().contains(&format!("{DAY}/work")),
        "{:?}",
        made.skipped()
    );
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(moment_ids(&row), Vec::<&str>::new());
    assert_eq!(row.started_at, seeded.started_at);
    assert_eq!(row.ended_at, seeded.ended_at);
}

#[test]
fn an_experience_nothing_could_write_again_goes_with_its_recording() {
    let root = with_a_ride();
    let rp = root.path();
    let refs = vec![exp_ref("laptop", "alpha"), exp_ref(STRAVA, "ride")];
    let cites = vec![exp_ref("laptop", "alpha")];
    let at = format!("{DAY}/laptop/{A}");
    let moments = vec![exp_moment("m1", "heron-moment", cites, &[at])];
    let seeded = seed_experience(rp, refs, "heron-summary", moments, &[], |row| {
        row.title = "heron-title".to_owned();
        row.owner_holds.title = false;
    });
    fold_the_ride(rp);
    // The ride is still on disk, but the composer reads the workout instead.
    let gone = delete(rp, A, &MadeFromIt::new());
    assert!(experience(rp, &seeded.id).is_none());
    assert_eq!(heron_words(rp), Vec::<String>::new());
    recover(rp, &gone);
    let back = experience(rp, &seeded.id).expect("recover brings it back");
    assert_eq!(links(&back), links(&seeded));
    assert_eq!(back.title, "heron-title");
}

/// What the journal writes over a hidden activity can tell what it was, so it is
/// marked as words a share waits with. One it doesn't read, because another record
/// stands for it, tells nothing.
#[test]
fn only_words_from_a_hidden_activity_are_marked_to_wait() {
    for (case, marked) in [
        ("both shown", false),
        ("one hidden", true),
        ("one hidden, linked by another stream", true),
        ("its day can't be read", true),
        ("a folded one hidden", false),
    ] {
        let root = with_a_ride();
        let rp = root.path();
        let by_another = case == "one hidden, linked by another stream";
        let stream = if by_another { "phone" } else { "laptop" };
        let acts = vec![exp_ref(stream, "alpha"), exp_ref(STRAVA, "ride")];
        let seeded = seed_experience(rp, acts, "Two things.", vec![], &[], |row| {
            row.composed_at = Some("2026-11-10T12:05:00Z".to_owned());
        });
        match case {
            "one hidden" | "one hidden, linked by another stream" => {
                set_hidden(rp, "alpha", true);
            }
            "its day can't be read" => fs::write(day_file(rp), b"\xff\xfe\n").unwrap(),
            "a folded one hidden" => {
                set_hidden(rp, "ride", true);
                fold_the_ride(rp);
            }
            _ => {}
        }
        compose(rp, &seeded.id, &[("alpha", A)], &after_the_delete());
        let row = experience(rp, &seeded.id).unwrap();
        let wrote = row.journal_additions.last().expect("it was written again");
        assert_eq!(!wrote.owner_started, marked, "{case}");
    }
}

/// A share may still be sending the version from before a rewrite, so what a delete
/// takes out of that includes when it was.
#[test]
fn a_deleted_recordings_time_leaves_the_earlier_versions_too() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
    let all = [("alpha", A), ("bravo", D), ("charlie", C)];
    compose(rp, &seeded.id, &all, &after_the_delete());
    let earlier = || -> Vec<String> {
        let row = experience(rp, &seeded.id).unwrap();
        let priors = row
            .journal_additions
            .iter()
            .filter_map(|add| add.prior.as_ref());
        priors.map(|prior| prior.started_at.clone()).collect()
    };
    let at_nine = |starts: &[String]| starts.iter().any(|start| start.contains("T09:00"));
    assert!(at_nine(&earlier()), "alpha was the first");
    delete(rp, A, &MadeFromIt::new());
    assert!(!earlier().is_empty(), "a share still has something to send");
    assert!(!at_nine(&earlier()), "{:?}", earlier());
}

fn places(names: &[&str]) -> solstone_core_facets::ExperienceDirectPatch {
    solstone_core_facets::ExperienceDirectPatch {
        locations: Some(names.iter().map(|name| (*name).to_owned()).collect()),
        ..Default::default()
    }
}

/// Write it again from `from`, with a place of the composer's own.
fn compose_elsewhere(rp: &Path, id: &str, from: &[(&str, &str)]) {
    let loaded = experience(rp, id).unwrap();
    let mut words = composed_from(from);
    words.locations = vec!["Composer's place".to_owned()];
    // Later than anything `after_the_delete` stamped.
    let now = solstone_core_time::utc_z(
        jiff::Timestamp::now() + jiff::SignedDuration::from_secs(60),
        solstone_core_time::Precision::Secs,
    );
    solstone_core_facets::apply_composed_experience(rp, &loaded, words, &now)
        .unwrap()
        .expect("nothing changed it meanwhile");
}

#[test]
fn the_owners_places_outlast_a_rewrite_and_others_do_not() {
    let both = [("alpha", A), ("bravo", D)];
    for mine in [&["My own place"][..], &[]] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        edited_at(rp, &seeded.id, places(mine), "2026-11-10T12:30:00Z");
        for _ in 0..2 {
            compose_elsewhere(rp, &seeded.id, &both);
            let row = experience(rp, &seeded.id).unwrap();
            assert_eq!(row.locations, mine);
            let wrote = row.edits.last().unwrap()["fields"].to_string();
            assert!(!wrote.contains("locations"), "{wrote}");
            assert!(wrote.contains("moments"), "{wrote}");
        }
    }

    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    compose_elsewhere(rp, &seeded.id, &both);
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(row.locations, ["Composer's place"]);

    // As an earlier release left it: the owner's edit, then a rewrite over it.
    let root = separate_activities();
    let rp = root.path();
    let over = |row: &mut solstone_core_facets::ExperienceRecord| {
        let edit = json!({"actor": "owner:web", "fields": ["locations"],
            "timestamp": "2026-11-10T11:40:00Z", "before": {"locations": []},
            "set": {"locations": ["My own place"]}});
        row.edits.insert(row.edits.len() - 1, edit);
    };
    let seeded = seed_over(rp, &["alpha", "bravo"], over);
    compose_elsewhere(rp, &seeded.id, &both);
    let row = experience(rp, &seeded.id).unwrap();
    assert_eq!(row.locations, ["Composer's place"]);
}

#[test]
fn the_owners_places_stay_through_a_delete_a_rewrite_and_a_recover() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over_two(rp);
    edited_at(
        rp,
        &seeded.id,
        places(&["My own place"]),
        "2026-11-10T12:30:00Z",
    );
    let still_there = |step: &str| {
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(row.locations, ["My own place"], "{step}");
    };
    let gone = delete(rp, D, &MadeFromIt::new());
    still_there("deleted");
    compose_elsewhere(rp, &seeded.id, &[("alpha", A)]);
    still_there("written again");
    recover(rp, &gone);
    still_there("recovered");
    compose_elsewhere(rp, &seeded.id, &[("alpha", A), ("bravo", D)]);
    still_there("written again with it back");
}

/// The recordings go one by one, the last after the owner set the places, and come
/// back one by one with a rewrite between. That rewrite was from a copy without
/// the owner's edit, so its places are logged after theirs.
#[test]
fn places_set_between_two_deletes_stay_however_they_are_recovered() {
    for (mine, oldest_too) in [
        (&["My own place"][..], true),
        (&["My own place"], false),
        (&[], true),
        (&[], false),
    ] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over(rp, &["alpha", "bravo", "charlie"], |_| {});
        let still_there = |step: &str| {
            let row = experience(rp, &seeded.id).unwrap();
            assert_eq!(row.locations, mine, "{step}, the oldest too: {oldest_too}");
        };
        let made = MadeFromIt::new();
        let first = delete(rp, A, &made);
        let second = delete(rp, C, &made);
        edited_at(rp, &seeded.id, places(mine), &after_the_delete());
        let third = delete(rp, D, &made);
        assert!(experience(rp, &seeded.id).is_none());

        recover(rp, &second);
        compose_elsewhere(rp, &seeded.id, &[("charlie", C)]);
        let row = experience(rp, &seeded.id).unwrap();
        assert_eq!(row.locations, ["Composer's place"]);
        recover(rp, &third);
        still_there("their own is back");
        let mut back = vec![("bravo", D), ("charlie", C)];
        if oldest_too {
            recover(rp, &first);
            still_there("an older copy is back");
            back.insert(0, ("alpha", A));
        }
        compose_elsewhere(rp, &seeded.id, &back);
        still_there("written again");

        if oldest_too {
            delete(rp, A, &made);
        }
        let one = delete(rp, C, &made);
        delete(rp, D, &made);
        recover(rp, &one);
        still_there("only one is back");
    }
}

fn experiences_on_disk(rp: &Path) -> Vec<u8> {
    fs::read(rp.join(format!("facets/work/experiences/{DAY}.jsonl"))).unwrap()
}

/// What the owner had open is saved over the version it was read from only: what
/// a delete, a rewrite or another editor did since stays.
#[test]
fn old_words_are_not_saved_over_a_newer_version() {
    for case in ["deleted", "written again", "edited elsewhere"] {
        let root = separate_activities();
        let rp = root.path();
        let seeded = seed_over_two(rp);
        let old = |expected_revision| solstone_core_facets::ExperienceDirectPatch {
            expected_revision,
            ..moments_with(rp, &seeded.id, |moments| {
                moments[0].summary = "My own words.".to_owned();
            })
        };
        let (first, unchecked) = (old(Some(seeded.revision)), old(None));
        match case {
            "deleted" => {
                delete(rp, D, &MadeFromIt::new());
            }
            "written again" => {
                let both = [("alpha", A), ("bravo", D)];
                compose(rp, &seeded.id, &both, &after_the_delete());
            }
            _ => reworded(rp, &seeded.id, "m1", "Theirs.", &after_the_delete()),
        }
        let before = experiences_on_disk(rp);
        let save = |patch| {
            solstone_core_facets::update_experience_direct(
                rp,
                "work",
                DAY,
                &seeded.id,
                patch,
                "owner:web",
                &after_the_delete(),
            )
        };
        let refused = save(first);
        assert!(
            matches!(
                refused,
                Err(solstone_core_facets::ExperienceStoreError::Changed { .. })
            ),
            "{case}: {refused:?}"
        );
        assert_eq!(experiences_on_disk(rp), before, "{case}");

        // Without a number it is written as it was before there was one.
        let written = save(unchecked).unwrap();
        assert_eq!(words_of(&written, "m1"), ["My own words."], "{case}");
        assert_eq!(words_of(&written, "m2"), ["heron-moment"], "{case}");
    }
}

#[test]
fn words_are_saved_over_the_version_they_were_read_from() {
    let root = separate_activities();
    let rp = root.path();
    let seeded = seed_over(rp, &["alpha", "bravo"], |row| row.revision = 0);
    for over in 0..2 {
        let patch = solstone_core_facets::ExperienceDirectPatch {
            title: Some(format!("Mine {over}")),
            expected_revision: Some(over),
            ..Default::default()
        };
        let saved = edited_at(rp, &seeded.id, patch, &after_the_delete());
        assert_eq!(saved.title, format!("Mine {over}"));
        assert_eq!(saved.revision, over + 1);
    }
}

/// Files the only Experience under `day` instead, over an activity of that day and one
/// that is no longer there too.
fn filed_under(
    rp: &Path,
    was: &solstone_core_facets::ExperienceRecord,
    day: &str,
) -> solstone_core_facets::ExperienceRecord {
    let walk = activity("walk", &["080000_300"], "a walk");
    let rows = format!("facets/work/activities/{day}.jsonl");
    write(rp, &rows, format!("{walk}\n").as_bytes());
    let mut row = was.clone();
    row.anchor_day = day.to_owned();
    for id in ["gone", "walk"] {
        let mut act = exp_ref("laptop", id);
        act.day = day.to_owned();
        row.activities.insert(0, act);
    }
    fs::remove_file(rp.join(format!("facets/work/experiences/{DAY}.jsonl"))).unwrap();
    let path = format!("facets/work/experiences/{day}.jsonl");
    write(rp, &path, format!("{}\n", json!(row)).as_bytes());
    filed(rp, day)
}

fn filed(rp: &Path, day: &str) -> solstone_core_facets::ExperienceRecord {
    let mut rows = solstone_core_facets::load_experiences(rp, "work", day, true).unwrap();
    assert_eq!(rows.len(), 1);
    rows.remove(0)
}

fn filed_bytes(rp: &Path, day: &str) -> String {
    let path = rp.join(format!("facets/work/experiences/{day}.jsonl"));
    String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned()
}

/// What a cut leaves on the row until it is composed again, which it is asked for.
const UNTIL_COMPOSED: [&str; 3] = ["heron-person", "heron-place", "heron-title"];
/// The same in the trash, with what the owner's edits say it was before.
const IN_THE_TRASH: [&str; 4] = ["heron-before", "heron-person", "heron-place", "heron-title"];

/// Nothing says what the Experience was before the recording was erased.
fn assert_forgotten(rp: &Path) {
    for words in ["before", "prior", "summary", "moment", "shared"] {
        let found = files_holding(rp, &format!("heron-{words}"));
        assert_eq!(found, Vec::<String>::new(), "{words}");
    }
}

/// It can begin on any day, and an activity of an earlier one can be added to it.
#[test]
fn a_deleted_recording_leaves_an_experience_filed_under_any_day() {
    for day in ["20261101", "20261109", "20261120"] {
        let root = separate_activities();
        let rp = root.path();
        let was = filed_under(rp, &seed_over_two(rp), day);
        let made = MadeFromIt::new();
        let item = delete(rp, D, &made);
        assert!(made.skipped().is_empty(), "{day}: {:?}", made.skipped());

        let row = filed(rp, day);
        assert_eq!(heron_words_in(&filed_bytes(rp, day)), IN_THE_TRASH, "{day}");
        assert_eq!(links(&row), ["walk", "gone", "alpha"], "{day}");
        assert_eq!(moment_ids(&row), ["m1"], "{day}");
        assert_eq!(row.cut_revision, Some(row.revision), "{day}");
        assert_eq!(row.cuts_out.len(), 1, "{day}");
        assert!(asked_to_compose(rp, &was.id), "{day}");
        assert_eq!(
            kept_experience_ids(rp, &item),
            std::slice::from_ref(&was.id),
            "{day}"
        );

        recover_with(rp, &item, &MadeFromIt::new());
        // One of its activities is gone, so nothing says its words are up to date.
        let mut owed = was.clone();
        (owed.revision, owed.composed_at) = (filed(rp, day).revision, None);
        assert_eq!(filed(rp, day), owed, "{day}");
        assert!(asked_to_compose(rp, &was.id), "{day}");

        erase(rp, &delete(rp, D, &MadeFromIt::new()));
        assert_eq!(
            heron_words_in(&filed_bytes(rp, day)),
            UNTIL_COMPOSED,
            "{day}"
        );
        assert_forgotten(rp);
    }
}

#[test]
fn an_experience_the_deleted_recording_wasnt_in_stays_byte_for_byte() {
    for day in ["20261101", "20261109"] {
        let root = separate_activities();
        let rp = root.path();
        let alpha = exp_ref("laptop", "alpha");
        let was = seed_experience(
            rp,
            vec![alpha.clone()],
            "Planning for 20261110.",
            vec![exp_moment("m1", "Planning.", vec![alpha], &[at(A)])],
            &[],
            |_| {},
        );
        filed_under(rp, &was, day);
        let before = filed_bytes(rp, day);
        delete(rp, D, &MadeFromIt::new());
        assert_eq!(filed_bytes(rp, day), before, "{day}");
    }
}

/// One that can't all be read is told of when it names the day, and stays as it is.
#[test]
fn an_unreadable_experience_file_keeps_no_other_from_being_cut() {
    let names_it = format!("{{\"activities\": [{{\"day\": \"{DAY}\"").into_bytes();
    let another = b"{\"activities\": [{\"day\": \"20261102\"".to_vec();
    let not_text = [&[0xff, b'"'], DAY.as_bytes(), b"\""].concat();
    for (day, bytes, told) in [
        ("20261102", names_it, true),
        ("20261102", another.clone(), false),
        ("20261102", not_text, true),
        // The day before is always read.
        ("20261109", another, false),
    ] {
        let root = separate_activities();
        let rp = root.path();
        filed_under(rp, &seed_over_two(rp), "20261103");
        let damaged = &format!("facets/work/experiences/{day}.jsonl");
        write(rp, damaged, &bytes);
        let made = MadeFromIt::new();
        delete(rp, D, &made);
        let case = format!("{day}: {}", String::from_utf8_lossy(&bytes));
        let skipped = made.skipped().contains(&"experiences".to_owned());
        assert_eq!(skipped, told, "{case}");
        let left = heron_words_in(&filed_bytes(rp, "20261103"));
        assert_eq!(left, IN_THE_TRASH, "{case}");
        assert_eq!(fs::read(rp.join(damaged)).unwrap(), bytes, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn an_experience_file_that_cannot_be_opened_keeps_no_other_from_being_cut() {
    use std::os::unix::fs::PermissionsExt;
    let root = separate_activities();
    let rp = root.path();
    filed_under(rp, &seed_over_two(rp), "20261103");
    let shut = rp.join("facets/work/experiences/20261102.jsonl");
    fs::write(&shut, "{}\n").unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&shut).is_ok() {
        eprintln!("skipping: the file can still be read, as by root");
        return;
    }
    let made = MadeFromIt::new();
    delete(rp, D, &made);
    assert!(made.skipped().contains(&"experiences".to_owned()));
    let left = heron_words_in(&filed_bytes(rp, "20261103"));
    assert_eq!(left, IN_THE_TRASH);
}

/// Others wait for what a delete holds, so it has read the days of Experiences before the
/// first thing it can be refused.
#[test]
fn a_delete_reads_the_experiences_before_it_holds_anything() {
    let root = separate_activities();
    let rp = root.path();
    filed_under(rp, &seed_over_two(rp), "20261103");
    // One just written isn't kept, as it can change again.
    let path = rp.join("facets/work/experiences/20261103.jsonl");
    let file = fs::File::options().append(true).open(path).unwrap();
    let minute = std::time::Duration::from_secs(60);
    file.set_modified(std::time::SystemTime::now() - minute)
        .unwrap();
    let mut item = delete(rp, C, &MadeFromIt::new());
    item.unit = Unit::Faces;
    item.paths = Vec::new();
    for (state, reads) in [
        (solstone_core_trash::State::Detaching, true),
        (solstone_core_trash::State::Trashed, false),
    ] {
        item.state = state;
        for import in [false, true] {
            let made = MadeFromIt::new();
            let (recordings, imports) = (
                solstone_core_retention::recording_trash::Recordings::new(&NoIndex, &made),
                crate::import_trash::Imports::new(&NoIndex, &made),
            );
            let kind: &dyn solstone_core_trash::Kind = if import { &imports } else { &recordings };
            assert!(kind.hold(rp, &item).is_err());
            let read = format!("{:?}", made.experience_days).contains("20261103.jsonl");
            assert_eq!(read, reads, "{state:?}, import: {import}");
        }
    }
}

/// Its summary is the owner's, so what it said before stays until the recording is erased.
fn with_an_old_summary(rp: &Path) -> solstone_core_facets::ExperienceRecord {
    seed_over(rp, &["alpha", "bravo"], |row| {
        row.summary = "Mine.".to_owned();
        row.owner_holds.summary = true;
        row.edits = vec![json!({"actor": "owner:web", "fields": ["summary"],
            "timestamp": "2026-11-10T12:10:00Z", "before": {"summary": "heron-before"}})];
    })
}

/// An erase that can't take the old words out yet keeps the copies that say where they
/// are, and the next sweep takes them out. `said` is what the erase answers.
#[cfg(any(unix, feature = "full-tests"))]
fn an_erase_waits_for(in_the_way: impl FnOnce(&Path) -> Box<dyn FnOnce()>, said: &str) {
    let root = separate_activities();
    let rp = root.path();
    let was = with_an_old_summary(rp);
    let item = delete(rp, D, &MadeFromIt::new());
    let in_the_trash = heron_words(rp);
    for words in ["heron-before", "heron-prior-summary"] {
        assert!(in_the_trash.contains(&words.to_owned()), "{in_the_trash:?}");
    }
    let copies = || {
        [super::KEPT, super::KEPT_EXPERIENCES]
            .map(|name| solstone_core_trash::kept(rp, &item.id, name).unwrap())
    };
    let kept = copies();
    assert!(kept.iter().all(Option::is_some));

    let out_of_the_way = in_the_way(rp);
    let answer = crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::erase(rp, kinds, &item.id, Action::Erase, surface())
    });
    out_of_the_way();
    assert!(
        matches!(&answer, Err(solstone_core_trash::TrashError::Io(why)) if why.starts_with(said)),
        "{answer:?}"
    );
    // The next sweep finishes one that only waits, so it's told as erased.
    let told = crate::trash_kinds::erased(rp, &item.id, answer);
    assert_eq!(told.is_ok(), said == BUSY, "{told:?}");
    assert_eq!(kept_experience_ids(rp, &item), [was.id]);
    assert_eq!(copies(), kept);
    assert_eq!(heron_words(rp), in_the_trash);

    crate::trash_kinds::sweep(rp, jiff::Timestamp::now());
    assert!(solstone_core_trash::item(rp, &item.id).unwrap().is_none());
    assert_eq!(heron_words(rp), UNTIL_COMPOSED);
    assert_forgotten(rp);
}

#[cfg(any(unix, feature = "full-tests"))]
const BUSY: &str = solstone_core_retention::let_go::RECORDING_BUSY;

#[cfg(feature = "full-tests")]
#[test]
fn an_erase_waits_for_the_facets() {
    an_erase_waits_for(
        |rp| {
            let held = solstone_core_facets::hold_facet_trust_lock_raw_for_test(rp).unwrap();
            Box::new(move || drop(held))
        },
        BUSY,
    );
}

#[test]
fn erasing_an_import_takes_the_old_words_of_what_it_made() {
    let root = separate_activities();
    let rp = root.path();
    came_with_an_import(rp, &[D]);
    with_an_old_summary(rp);
    let item = delete_the_import(rp, &MadeFromIt::new());
    assert!(heron_words(rp).contains(&"heron-before".to_owned()));
    erase(rp, &item);
    assert_eq!(heron_words(rp), UNTIL_COMPOSED);
    assert_forgotten(rp);
}

/// The facets are free, and one file they hold is not. What waits for it waits out the
/// whole lock, 10 seconds, so those tests run in `make ci-full`.
#[cfg(feature = "full-tests")]
fn hold_the_file(rp: &Path, kind: &str) -> Box<dyn FnOnce()> {
    let held = solstone_core_journal_io::hold_lock(
        rp.join(format!("facets/work/{kind}/{DAY}.jsonl")),
        solstone_core_journal_io::LockOptions::default(),
    )
    .unwrap();
    Box::new(move || drop(held))
}

#[cfg(feature = "full-tests")]
#[test]
fn an_erase_waits_for_a_day_of_experiences() {
    an_erase_waits_for(|rp| hold_the_file(rp, "experiences"), BUSY);
}

#[cfg(feature = "full-tests")]
#[test]
fn an_erase_waits_for_a_day_of_activities() {
    an_erase_waits_for(|rp| hold_the_file(rp, "activities"), BUSY);
}

#[cfg(unix)]
#[test]
fn an_erase_waits_until_the_history_can_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let probe = TempDir::new().unwrap();
    fs::set_permissions(probe.path(), fs::Permissions::from_mode(0o500)).unwrap();
    if fs::write(probe.path().join("probe"), "").is_ok() {
        eprintln!("skipping: the folder can still be written to, as by root");
        return;
    }
    an_erase_waits_for(
        |rp| {
            let folder = rp.join("facets/work/experiences");
            fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
            Box::new(move || {
                fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
            })
        },
        "its history can't be changed yet: work/",
    );
}

/// The day of activities can't be written, and the Experience can.
#[cfg(unix)]
#[test]
fn an_erase_does_what_it_can_before_it_waits() {
    use std::os::unix::fs::PermissionsExt;
    let root = separate_activities();
    let rp = root.path();
    with_an_old_summary(rp);
    // It goes on without the recording, and an edit says what it was before.
    let mut both = activity("both", &[C, D], "reviewing the launch");
    both["edits"] = json!([{"actor": "owner:web", "fields": ["title"],
        "timestamp": "2026-11-10T09:00:00Z", "before": {"title": "heron-before"}}]);
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    fs::write(day_file(rp), format!("{rows}{both}\n")).unwrap();
    let item = delete(rp, D, &MadeFromIt::new());
    let folder = rp.join("facets/work/activities");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
    if fs::write(folder.join("probe"), "").is_ok() {
        eprintln!("skipping: the folder can still be written to, as by root");
        return;
    }
    let answer = crate::trash_kinds::with_kinds(rp, |kinds| {
        solstone_core_trash::erase(rp, kinds, &item.id, Action::Erase, surface())
    });
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    let said = format!("its history can't be changed yet: {DAY}/work: ");
    assert!(
        matches!(&answer, Err(solstone_core_trash::TrashError::Io(why)) if why.starts_with(&said)),
        "{answer:?}"
    );
    assert_eq!(heron_words(rp), UNTIL_COMPOSED);
    let activities = fs::read_to_string(day_file(rp)).unwrap();
    assert!(activities.contains("heron-before"), "{activities}");
    for name in [super::KEPT, super::KEPT_EXPERIENCES] {
        let kept = solstone_core_trash::kept(rp, &item.id, name).unwrap();
        assert!(kept.is_some(), "{name}");
    }

    crate::trash_kinds::sweep(rp, jiff::Timestamp::now());
    assert!(solstone_core_trash::item(rp, &item.id).unwrap().is_none());
    assert_forgotten(rp);
}

/// Waiting mends no damage. What the owner wants gone goes, and the other copy is still used.
#[test]
fn an_erase_goes_on_past_a_damaged_copy() {
    for name in [super::KEPT, super::KEPT_EXPERIENCES] {
        let root = separate_activities();
        let rp = root.path();
        with_an_old_summary(rp);
        let item = delete(rp, D, &MadeFromIt::new());
        write(rp, &format!(".trash/{}/kept/{name}", item.id), b"{");
        erase(rp, &item);
        assert!(solstone_core_trash::item(rp, &item.id).unwrap().is_none());
        let stays = name == super::KEPT_EXPERIENCES;
        let before = "heron-before".to_owned();
        assert_eq!(heron_words(rp).contains(&before), stays, "{name}");
    }

    // Nor is a file that can't be read waited for, or a facet nothing can be saved in.
    for (damaged, bytes) in [
        (format!("experiences/{DAY}.jsonl"), &[0xff][..]),
        ("facet.json".to_owned(), br#"{"id": "not an id"}"#),
    ] {
        let root = separate_activities();
        let rp = root.path();
        with_an_old_summary(rp);
        let item = delete(rp, D, &MadeFromIt::new());
        write(rp, &format!("facets/work/{damaged}"), bytes);
        erase(rp, &item);
        let left = solstone_core_trash::item(rp, &item.id).unwrap();
        assert!(left.is_none(), "{damaged}");
    }
}

/// What an Experience said before goes with the email in one write. When that can't be
/// done, the activities go back, as they are all that says the email was in it.
#[cfg(unix)]
#[test]
fn an_email_delete_that_could_not_write_an_experience_is_done_again() {
    use std::os::unix::fs::PermissionsExt;
    let (root, mut was) = with_a_letter();
    let rp = root.path();
    was.title = "Planning".to_owned();
    was.summary = "Mine.".to_owned();
    was.owner_holds.summary = true;
    // One can be made while the delete is on its way, and one can say no time.
    was.edits = ["2026-11-10T12:10:00Z", "2126-11-10T12:10:00Z", ""]
        .map(|at| {
            json!({"actor": "owner:web", "fields": ["summary"], "timestamp": at,
                "before": {"summary": "an old letter"}})
        })
        .to_vec();
    was.moments.retain(|moment| moment.id != "m3");
    let day = "20261101";
    let was = filed_under(rp, &was, day);

    let folder = rp.join("facets/work/experiences");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
    if fs::write(folder.join("probe"), "").is_ok() {
        eprintln!("skipping: the folder can still be written to, as by root");
        return;
    }
    let done = purge_the_letter(rp);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(matches!(done, Err(EmailDeleteError::Failed(_))), "{done:?}");
    assert_eq!(filed(rp, day), was);
    let activities = fs::read_to_string(day_file(rp)).unwrap();
    assert!(activities.contains(LETTER), "{activities}");

    purge_the_letter(rp).unwrap();
    let row = filed(rp, day);
    assert_eq!(links(&row), ["walk", "gone", "alpha", "bravo"]);
    assert!(!filed_bytes(rp, day).contains("letter"), "{row:?}");
    let activities = fs::read_to_string(day_file(rp)).unwrap();
    assert!(!activities.contains(LETTER), "{activities}");
}

/// A facet whose own id is damaged can't be written to, now or on another try. It would
/// hold up every sync after this one.
#[test]
fn an_email_delete_isnt_held_up_by_a_damaged_facet() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    filed_under(rp, &was, "20261101");
    let damaged = json!({"id": "not an id", "title": "work"}).to_string();
    write(rp, "facets/work/facet.json", damaged.as_bytes());
    let done = purge_the_letter(rp);
    assert!(done.is_ok(), "{done:?}");
}

/// Nor is one that another job is only using now a failure, which would stop the mailbox.
/// Another job has the day's activities, so nothing of the day is done until the next sync.
#[cfg(feature = "full-tests")]
#[test]
fn an_email_delete_waits_for_a_day_of_activities() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let rows = fs::read(day_file(rp)).unwrap();
    let held = hold_the_file(rp, "activities");
    let done = purge_the_letter(rp);
    held();
    assert!(matches!(done, Err(EmailDeleteError::Busy(_))), "{done:?}");
    assert_eq!(fs::read(day_file(rp)).unwrap(), rows);
    assert_eq!(experience(rp, &was.id).unwrap(), was);

    purge_the_letter(rp).unwrap();
    let rows = fs::read_to_string(day_file(rp)).unwrap();
    assert!(!rows.contains("a letter"), "{rows}");
    assert_eq!(links(&experience(rp, &was.id).unwrap()), ["alpha", "bravo"]);
}

#[cfg(feature = "full-tests")]
#[test]
fn an_email_delete_waits_for_a_day_of_experiences() {
    let (root, was) = with_a_letter();
    let rp = root.path();
    let held = hold_the_file(rp, "experiences");
    let done = purge_the_letter(rp);
    held();
    assert!(matches!(done, Err(EmailDeleteError::Busy(_))), "{done:?}");
    assert_eq!(experience(rp, &was.id).unwrap(), was);

    purge_the_letter(rp).unwrap();
    assert_eq!(links(&experience(rp, &was.id).unwrap()), ["alpha", "bravo"]);
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::NoIndex;
use solstone_core_retention::made_from::MadeFrom;
use solstone_core_trash::Change;
use tempfile::TempDir;

use super::MadeFromIt;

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
    let path = format!("chronicle/{DAY}/laptop/{key}");
    let (item, _) = crate::segment_trash::trash_segment(
        root,
        &NoIndex,
        made,
        Unit::Segment {
            day: DAY.into(),
            stream: "laptop".into(),
            segment: key.into(),
        },
        path,
        Action::SegmentDelete,
        surface(),
    )
    .unwrap();
    item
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
    assert_eq!(rows(), before);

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
    assert_eq!(
        experience(rp, &seeded.id).unwrap(),
        seeded,
        "recover restores it exactly"
    );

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
    assert_eq!(experience(rp, &seeded.id).unwrap(), seeded);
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
    write(
        rp,
        &format!("facets/work/activities/{DAY}.jsonl"),
        format!("{thread}\n").as_bytes(),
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
fn an_import_of_two_recordings_that_was_erased_leaves_both_out() {
    const ID: &str = "20261111_120000";
    let root = separate_activities();
    let rp = root.path();
    let segments: Vec<Value> = [C, D]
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
            json!({"import_id": ID, "original_filename": "talk.m4a"}),
        ),
        ("manifest.json", json!({"source_type": "audio"})),
    ] {
        write(
            rp,
            &format!("imports/{ID}/{name}"),
            body.to_string().as_bytes(),
        );
    }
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
    let imports = crate::import_trash::Imports::new(&NoIndex, &made);
    let both = imports
        .trash(rp, ID, Action::ImportDelete, surface())
        .unwrap();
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
    assert!(experience(rp, &seeded.id).is_some());
}

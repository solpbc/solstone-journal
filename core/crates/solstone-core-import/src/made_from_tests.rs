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
        ActivityRef, ComposedExperienceUpdate, ExperienceDirectPatch, ExperienceMoment,
        apply_composed_experience, create_owner_experience, load_experiences,
        update_experience_direct,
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
        "work",
        DAY,
        &exp_two.id,
        ComposedExperienceUpdate {
            speech_generation: None,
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

    let made = MadeFromIt::new();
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

    // Recover D -> both experiences return intact!
    crate::trash_kinds::with_kinds(root_path, |kinds| {
        solstone_core_trash::attach(root_path, kinds, &d_item.id, Action::Recover, surface())
    })
    .unwrap();
    let restored = load_experiences(root_path, "work", DAY, false).unwrap();
    assert_eq!(restored.len(), 2);
    assert!(restored.iter().any(|e| e.id == exp_one.id));
    let restored_two = restored.iter().find(|e| e.id == exp_two.id).unwrap();
    assert_eq!(restored_two.activities.len(), 2);
    assert_eq!(restored_two.moments.len(), 2);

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

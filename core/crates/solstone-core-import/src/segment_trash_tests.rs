// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::*;
use serde_json::{Value, json};
use solstone_core_removals::Page;
use solstone_core_retention::NoIndex;
use std::fs;
use tempfile::TempDir;

#[path = "set_aside_copies_tests.rs"]
mod set_aside_copies;

#[path = "removal_steps_tests.rs"]
mod removal_steps;

const ID: &str = "20260801_090000";
const OTHER: &str = "20260801_100000";
const FIRST: &str = "chronicle/20260801/import.audio/090000_300";
const LAST: &str = "chronicle/20260801/import.audio/090500_300";
const UPLOAD: &str = "imports/20260801_090000/talk.m4a";

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// An import of `source` that kept its upload and lists `segments`.
fn import(root: &Path, id: &str, source: &str, segments: &[&str]) {
    let listed: Vec<Value> = segments
        .iter()
        .map(|path| {
            let parts: Vec<&str> = path.split('/').collect();
            json!({"day": parts[1], "stream": parts[2], "segment": parts[3],
                "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}})
        })
        .collect();
    write(
        root,
        &format!("imports/{id}/imported.json"),
        json!({"schema": "solstone.import.publication.v2", "status": "success",
            "source_type": source, "segments": listed,
            "indexing": {"queued": [], "declined": [], "errored": []}, "day_markers": []})
        .to_string()
        .as_bytes(),
    );
    write(
        root,
        &format!("imports/{id}/import.json"),
        json!({"import_id": id, "original_filename": "talk.m4a",
            "file_path": format!("imports/{id}/talk.m4a")})
        .to_string()
        .as_bytes(),
    );
    write(root, &format!("imports/{id}/talk.m4a"), b"the upload");
    for path in segments {
        write(root, &format!("{path}/audio.flac"), b"sound");
    }
}

fn journal(segments: &[&str]) -> TempDir {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    import(root.path(), ID, "audio", segments);
    root
}

fn surface() -> Surface {
    Surface::Web {
        page: Page::Transcripts,
    }
}

fn unit(path: &str) -> Unit {
    let parts: Vec<&str> = path.split('/').collect();
    Unit::Segment {
        day: parts[1].into(),
        stream: parts[2].into(),
        segment: parts[3].into(),
    }
}

fn delete(root: &Path, path: &str) -> (Item, Option<String>) {
    try_delete(root, path).unwrap()
}

fn try_delete(root: &Path, path: &str) -> Result<(Item, Option<String>), TrashError> {
    trash_segment(
        root,
        &NoIndex,
        &solstone_core_retention::made_from::NothingMade,
        unit(path),
        path.to_owned(),
        Action::SegmentDelete,
        surface(),
    )
}

fn delete_import(root: &Path) -> Result<Item, TrashError> {
    crate::import_trash::Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
        .trash(root, ID, Action::ImportDelete, surface())
}

fn recover(root: &Path, id: &str) -> Result<Item, TrashError> {
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::attach(root, kinds, id, Action::Recover, surface())
    })
}

fn erase(root: &Path, id: &str) {
    crate::trash_kinds::with_kinds(root, |kinds| {
        solstone_core_trash::erase(root, kinds, id, Action::Erase, surface())
    })
    .unwrap();
}

fn code(error: &TrashError) -> String {
    let TrashError::Held(text) = error else {
        panic!("not a refusal: {error}");
    };
    serde_json::from_str::<Value>(text).unwrap()["code"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn deleting_an_imports_only_segment_takes_the_import_whole() {
    let root = journal(&[FIRST]);
    let found = preview(root.path(), &[FIRST.to_owned()]).remove(0);
    assert!(found.takes);
    assert_eq!(found.originals, 1);
    assert_eq!(found.kept, 1);
    assert_eq!(found.label.as_deref(), Some("talk.m4a"));
    let (item, took) = delete(root.path(), FIRST);
    assert_eq!(took.as_deref(), Some(ID));
    assert!(matches!(&item.unit, Unit::Import { id, .. } if id == ID));
    assert_eq!(item.action, Action::SegmentDelete);
    assert!(!root.path().join(UPLOAD).exists());
    assert!(!root.path().join(FIRST).join("audio.flac").exists());
    recover(root.path(), &item.id).unwrap();
    assert_eq!(fs::read(root.path().join(UPLOAD)).unwrap(), b"the upload");
    assert!(root.path().join(FIRST).join("audio.flac").is_file());
    let (item, _) = delete(root.path(), FIRST);
    erase(root.path(), &item.id);
    assert!(!root.path().join(UPLOAD).exists());
    assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
}

#[test]
fn a_segment_that_isnt_the_last_leaves_the_upload_and_names_it() {
    let root = journal(&[FIRST, LAST]);
    assert!(!preview(root.path(), &[FIRST.to_owned()])[0].takes);
    let (item, took) = delete(root.path(), FIRST);
    assert_eq!(took, None);
    assert!(matches!(item.unit, Unit::Segment { .. }));
    assert_eq!(item.needs, vec![format!("imports/{ID}")]);
    assert!(root.path().join(UPLOAD).is_file());
    let last = preview(root.path(), &[LAST.to_owned()]).remove(0);
    assert!(last.takes);
    assert_eq!(last.waiting, 1);
}

/// Every source that keeps a private record of each note or entry, and the folder they're in.
const RECORDS: [(&str, &str); 5] = [
    ("evernote", "config/evernote-imports/notebook/notes"),
    ("apple_notes", "config/apple-notes-imports/notes"),
    ("apple_journal", "config/apple-journal-imports/entries"),
    ("day_one", "config/day-one-imports/entries"),
    ("daylio", "config/daylio-imports/entries"),
];

/// An import of `source` with two segments, a record of each in `folder`, and files beside them
/// that are no record.
struct Recorded {
    root: TempDir,
    first: String,
    last: String,
    records: [(String, Vec<u8>); 2],
    beside: Vec<String>,
}

impl Recorded {
    fn new(source: &str, folder: &str) -> Self {
        let first = format!("chronicle/20260801/import.{source}/090000_300");
        let last = format!("chronicle/20260801/import.{source}/090500_300");
        let written = |segment: &str| {
            json!({"day": "20260801", "segment": segment, "import_id": ID})
                .to_string()
                .into_bytes()
        };
        // Evernote's are in two notebooks, among some with no notes.
        let another = folder.replace("/notebook/", "/another/");
        let records = [
            (format!("{folder}/one.json"), written("090000_300")),
            (format!("{another}/two.json"), written("090500_300")),
        ];
        let mut beside = vec![format!("{folder}/unrelated.txt")];
        let root = journal(&[]);
        let empty = |name: &str| {
            if source == "evernote" {
                let notebook = format!("config/evernote-imports/{name}");
                fs::create_dir_all(root.path().join(notebook)).unwrap();
            }
        };
        empty("a");
        empty("m");
        import(root.path(), ID, source, &[&first, &last]);
        for (record, bytes) in &records {
            write(root.path(), record, bytes);
        }
        empty("b");
        empty("z");
        if source == "evernote" {
            beside.push("config/evernote-imports/unrelated.json".to_owned());
        }
        for path in &beside {
            write(root.path(), path, b"{");
        }
        Self {
            root,
            first,
            last,
            records,
            beside,
        }
    }

    /// Whether each record is in the journal. One that is must read as it was written.
    fn there(&self) -> [bool; 2] {
        for path in &self.beside {
            assert_eq!(fs::read(self.root.path().join(path)).unwrap(), b"{");
        }
        self.records.each_ref().map(|(record, written)| {
            fs::read(self.root.path().join(record)).is_ok_and(|bytes| {
                assert_eq!(&bytes, written, "{record}");
                true
            })
        })
    }

    fn sound(&self) -> [bool; 2] {
        [&self.first, &self.last]
            .map(|path| self.root.path().join(path).join("audio.flac").is_file())
    }
}

#[test]
fn a_notes_or_entrys_record_goes_and_comes_back_with_its_segment() {
    for (source, folder) in RECORDS {
        let recorded = Recorded::new(source, folder);
        let root = recorded.root.path();
        let (item, took) = delete(root, &recorded.first);
        assert_eq!(took, None, "{source}");
        assert_eq!(recorded.there(), [false, true], "{source}");
        recover(root, &item.id).unwrap();
        assert_eq!(recorded.there(), [true, true], "{source}");
        assert_eq!(recorded.sound(), [true, true], "{source}");
        let (item, _) = delete(root, &recorded.first);
        erase(root, &item.id);
        assert_eq!(recorded.there(), [false, true], "{source}");
        assert!(solstone_core_trash::list(root).unwrap().is_empty());

        // The last one takes the import whole, and its record too.
        let (mut item, took) = delete(root, &recorded.last);
        assert_eq!(took.as_deref(), Some(ID), "{source}");
        assert_eq!(recorded.there(), [false, false], "{source}");
        // A whole Daylio import comes back through a hook its importer registers.
        if source != "daylio" {
            recover(root, &item.id).unwrap();
            assert_eq!(recorded.there(), [false, true], "{source}");
            assert_eq!(recorded.sound(), [false, true], "{source}");
            item = delete(root, &recorded.last).0;
        }
        erase(root, &item.id);
        assert_eq!(recorded.there(), [false, false], "{source}");
        assert!(solstone_core_trash::list(root).unwrap().is_empty());
    }
}

#[test]
fn a_whole_import_takes_the_record_of_every_note_or_entry() {
    for (source, folder) in RECORDS {
        let recorded = Recorded::new(source, folder);
        let root = recorded.root.path();
        let mut item = delete_import(root).unwrap();
        assert_eq!(recorded.there(), [false, false], "{source}");
        if source != "daylio" {
            recover(root, &item.id).unwrap();
            assert_eq!(recorded.there(), [true, true], "{source}");
            assert_eq!(recorded.sound(), [true, true], "{source}");
            item = delete_import(root).unwrap();
        }
        erase(root, &item.id);
        assert_eq!(recorded.there(), [false, false], "{source}");
        assert!(solstone_core_trash::list(root).unwrap().is_empty());
    }
}

#[test]
fn a_damaged_record_refuses_a_delete_from_its_own_source_and_no_other() {
    for (source, folder) in RECORDS {
        for damage in ["{", r#"{"segment":"090000_300"}"#, r#"{"day":"20260801"}"#] {
            let recorded = Recorded::new(source, folder);
            let root = recorded.root.path();
            write(root, &format!("{folder}/damaged.json"), damage.as_bytes());
            assert!(try_delete(root, &recorded.first).is_err(), "{source}");
            assert!(delete_import(root).is_err(), "{source}");
            assert_eq!(recorded.there(), [true, true], "{source}");
            assert_eq!(recorded.sound(), [true, true], "{source}");
            assert!(solstone_core_trash::list(root).unwrap().is_empty());
        }
        let recorded = Recorded::new(source, folder);
        let root = recorded.root.path();
        for (_, other) in RECORDS.iter().filter(|(other, _)| *other != source) {
            write(root, &format!("{other}/damaged.json"), b"{");
        }
        delete(root, &recorded.first);
        assert_eq!(recorded.there(), [false, true], "{source}");
        delete_import(root).unwrap();
        assert_eq!(recorded.there(), [false, false], "{source}");
    }
}

#[test]
fn the_last_segment_takes_the_upload_after_the_first_was_erased() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    erase(root.path(), &first.id);
    assert!(root.path().join(UPLOAD).is_file());
    let (item, took) = delete(root.path(), LAST);
    assert_eq!(took.as_deref(), Some(ID));
    assert!(!root.path().join(UPLOAD).exists());
    erase(root.path(), &item.id);
    assert!(!root.path().join(format!("imports/{ID}")).exists());
}

#[test]
fn the_first_segments_erase_leaves_the_upload_and_the_second_finds_it() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    let (import, _) = delete(root.path(), LAST);
    assert!(import.erase_at().unwrap() >= first.erase_at().unwrap());
    erase(root.path(), &first.id);
    recover(root.path(), &import.id).unwrap();
    assert_eq!(fs::read(root.path().join(UPLOAD)).unwrap(), b"the upload");
    assert!(root.path().join(LAST).join("audio.flac").is_file());
}

#[test]
fn an_earlier_segment_waits_for_its_import_to_come_back_first() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    let (import, _) = delete(root.path(), LAST);
    let refused = recover(root.path(), &first.id).unwrap_err();
    assert_eq!(code(&refused), IMPORT_IN_TRASH);
    assert!(!root.path().join(FIRST).join("audio.flac").exists());
    recover(root.path(), &import.id).unwrap();
    recover(root.path(), &first.id).unwrap();
    assert!(root.path().join(FIRST).join("audio.flac").is_file());
    assert!(root.path().join(UPLOAD).is_file());
}

#[test]
fn erasing_the_import_erases_its_earlier_segment_too() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    let (import, _) = delete(root.path(), LAST);
    erase(root.path(), &import.id);
    assert!(
        solstone_core_trash::item(root.path(), &first.id)
            .unwrap()
            .is_none()
    );
    assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
}

#[test]
fn a_segment_whose_import_was_erased_without_it_refuses_to_come_back() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    // A stop between the import's erase and its segments': the record is gone.
    fs::remove_dir_all(root.path().join(format!("imports/{ID}"))).unwrap();
    let refused = recover(root.path(), &first.id).unwrap_err();
    assert_eq!(code(&refused), IMPORT_GONE);
}

#[test]
fn choosing_every_remaining_segment_takes_the_import_as_one() {
    let root = journal(&[FIRST, LAST]);
    let chosen = |path: &str| Chosen {
        unit: unit(path),
        paths: vec![path.to_owned()],
        label: None,
    };
    let choices = choose(root.path(), vec![chosen(FIRST), chosen(LAST)]);
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].covers, vec![0, 1]);
    assert_eq!(choices[0].import.as_deref(), Some(ID));
    let choices = choose(root.path(), vec![chosen(FIRST)]);
    assert_eq!(choices[0].import, None);
}

#[test]
fn a_segment_two_imports_list_never_takes_either() {
    let root = journal(&[FIRST]);
    import(root.path(), OTHER, "audio", &[FIRST]);
    assert!(preview(root.path(), &[FIRST.to_owned()]).is_empty());
    let (item, took) = delete(root.path(), FIRST);
    assert_eq!(took, None);
    assert!(item.needs.is_empty());
    assert!(root.path().join(UPLOAD).is_file());
}

#[test]
fn an_archive_merges_segments_delete_as_segments() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "config/journal.json",
        br#"{"setup":{"completed_at":1700000000000}}"#,
    );
    import(root.path(), ID, "journal_archive", &[FIRST]);
    assert!(preview(root.path(), &[FIRST.to_owned()]).is_empty());
    let (item, took) = delete(root.path(), FIRST);
    assert_eq!(took, None);
    assert!(item.needs.is_empty());
}

#[test]
fn a_segment_no_import_made_is_unchanged() {
    let root = journal(&[FIRST]);
    let lone = "chronicle/20260801/phone/120000_300";
    write(root.path(), &format!("{lone}/audio.flac"), b"sound");
    let (item, took) = delete(root.path(), lone);
    assert_eq!(took, None);
    assert!(item.needs.is_empty());
    recover(root.path(), &item.id).unwrap();
}

/// Leave `item` as a recover that stopped does.
fn mark_recovering(root: &Path, item: &Item) {
    let mut stopped = item.clone();
    stopped.state = solstone_core_trash::State::Attaching;
    stopped.pending = Some(solstone_core_trash::Pending {
        action: Action::Recover,
        surface: surface(),
        at: solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
        operation: None,
        backups: false,
        rest: Vec::new(),
    });
    write(
        root,
        &format!("{}/{}/item.json", solstone_core_trash::TRASH_DIR, item.id),
        &serde_json::to_vec(&stopped).unwrap(),
    );
}

/// Make `folder` the last of its stream, with a marker older than the stream's record says, as
/// after a merge. Returns the marker.
fn end_a_stream_out_of_step(root: &Path, folder: &str) -> Vec<u8> {
    let parts: Vec<&str> = folder.split('/').collect();
    let place = |seq: u64| json!({"prev_day": parts[1], "prev_segment": "080000_300", "seq": seq});
    let mut marker = place(2);
    marker["stream"] = parts[2].into();
    let marker = marker.to_string().into_bytes();
    write(root, &format!("{folder}/stream.json"), &marker);
    let record = json!({"name": parts[2], "type": "import", "host": null, "platform": null,
        "created_at": 1, "last_day": parts[1], "last_segment": parts[3], "seq": 4,
        "last_marker": place(4)});
    let record = record.to_string();
    write(
        root,
        &format!("streams/{}.json", parts[2]),
        record.as_bytes(),
    );
    marker
}

/// What a recover set aside is the only sign of whether it replaced the stream's last. The item's
/// cleanup can stop with that partly gone, and the next try must not read it as something else.
#[test]
fn a_recover_whose_cleanup_stopped_takes_nothing_from_what_is_left() {
    let lone = "chronicle/20260801/phone/120000_300";
    for cleaning in [true, false] {
        let journal = journal(&[FIRST]);
        let root = journal.path();
        write(root, &format!("{lone}/audio.flac"), b"sound");
        let marker = end_a_stream_out_of_step(root, lone);
        let read = || fs::read(root.join(lone).join("stream.json")).unwrap();
        let (item, _) = delete(root, lone);
        recover(root, &item.id).unwrap();
        // Only its own deletion marker was there.
        assert_eq!(read(), marker);

        mark_recovering(root, &item);
        let dir = root.join(solstone_core_trash::TRASH_DIR).join(&item.id);
        fs::create_dir_all(dir.join("displaced").join(lone)).unwrap();
        if !cleaning {
            fs::create_dir_all(dir.join("files")).unwrap();
        }
        let swept = crate::trash_kinds::sweep(root, jiff::Timestamp::now());
        assert_eq!(swept.failed, Vec::<String>::new());
        assert!(!dir.exists());
        // Before the cleanup, a folder set aside with no marker is one that had none.
        assert_eq!(read() == marker, cleaning);
    }
}

/// An import can have one file of its own in an hour it shares. Only that file comes back, so the
/// hour's place in its stream isn't the recover's to change.
#[test]
fn a_file_that_comes_back_leaves_the_marker_of_its_hour() {
    let journal = journal(&[FIRST]);
    let root = journal.path();
    let hour = "chronicle/20260801/import.ics/110000_300";
    let own = format!("{hour}/calendar_{OTHER}.jsonl");
    write(root, &own, b"newer\n");
    let marker = end_a_stream_out_of_step(root, hour);
    let trash = format!("{}/item", solstone_core_trash::TRASH_DIR);
    write(
        root,
        &format!("{trash}/item.json"),
        json!({"schema": 1, "id": "item", "state": "trashed",
            "unit": Unit::Import { source: "ics".into(), id: OTHER.into() },
            "action": "import_delete", "surface": "web", "page": "import",
            "trashed_at": jiff::Timestamp::now().to_string(),
            "erase_at": "2126-11-09T00:00:00.000Z", "paths": [own], "bytes": 1})
        .to_string()
        .as_bytes(),
    );
    write(root, &format!("{trash}/files/{own}"), b"{}\n");
    recover(root, "item").unwrap();
    assert_eq!(fs::read(root.join(&own)).unwrap(), b"{}\n");
    assert_eq!(
        fs::read(root.join(hour).join("stream.json")).unwrap(),
        marker
    );
}

#[test]
fn a_recover_a_stop_left_part_way_is_finished_even_with_its_import_in_the_trash() {
    let root = journal(&[FIRST, LAST]);
    let (first, _) = delete(root.path(), FIRST);
    delete(root.path(), LAST);
    // A recover of the first stopped after it was marked, before anything moved.
    mark_recovering(root.path(), &first);
    let swept = crate::trash_kinds::sweep(root.path(), jiff::Timestamp::now());
    assert_eq!(swept.failed, Vec::<String>::new());
    assert!(
        solstone_core_trash::item(root.path(), &first.id)
            .unwrap()
            .is_none()
    );
    assert!(root.path().join(FIRST).join("audio.flac").is_file());
}

#[test]
fn folder_recovery_displaces_only_the_matching_live_baseline_and_blocks_its_version() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let path = "chronicle/20260801/desk/090000_300";
    let baseline = crate::folder_erasure::note_relative_path("desk", "note.md");
    let install = |hash: &str| {
        write(root, &format!("{path}/note_transcript.md"), hash.as_bytes());
        write(root,&format!("{path}/talents/folder_activity.json"), json!({"v":1,"folder_id":"desk","folder_name":"desk",
            "events":[{"key":hash,"event":"changed","path":"note.md","at":"2026-08-01T09:00:00Z","at_ms":0,
              "offset_ms":0,"kind":"notes","content_hash":hash}]}).to_string().as_bytes());
        write(
            root,
            &baseline,
            json!({"content_hash":hash,"text":hash})
                .to_string()
                .as_bytes(),
        );
    };
    install("original");
    let (item, _) = delete(root, path);
    assert!(!root.join(&baseline).exists());
    install("displaced");
    recover(root, &item.id).unwrap();
    let restored: Value = serde_json::from_slice(&fs::read(root.join(baseline)).unwrap()).unwrap();
    assert_eq!(restored["text"], "original");
    let erased = crate::folder_erasure::ErasedVersions::open(root).unwrap();
    assert!(erased.contains("displaced").unwrap());
    assert!(!erased.contains("original").unwrap());
}

#[test]
fn a_moved_folder_note_follows_its_original_recording_even_after_path_reuse() {
    use crate::folder_erasure::{note_positions_path, note_relative_path, note_source};
    for removed in [false, true] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let path = "chronicle/20260801/desk/090000_300";
        let a = note_relative_path("desk", "a.md");
        let c = note_relative_path("desk", "c.md");
        write(root, &format!("{path}/note_transcript.md"), b"seed");
        write(root,&format!("{path}/talents/folder_activity.json"), json!({"v":1,"folder_id":"desk","folder_name":"desk",
            "events":[{"key":"seed","event":"changed","path":"a.md","at":"2026-08-01T09:00:00Z","at_ms":1,
              "offset_ms":0,"kind":"notes","content_hash":"same"}]}).to_string().as_bytes());
        let dest = Path::new(&c).file_stem().unwrap().to_str().unwrap();
        let position = |at: i64, source: Option<String>| {
            write(
                root,
                &note_positions_path("desk"),
                json!({(dest):{"at_ms":at, "source":source}})
                    .to_string()
                    .as_bytes(),
            )
        };
        position(2, Some(note_source("a.md", 1)));
        for (place, time) in [(&c, 2), (&a, 3)] {
            write(
                root,
                place,
                json!({"text":"seed","content_hash":"same","changed_at_ms":time})
                    .to_string()
                    .as_bytes(),
            );
        }
        let (item, _) = delete(root, path);
        assert!(!root.join(&c).exists());
        assert!(root.join(&a).is_file());
        if removed {
            position(4, None);
        } else {
            write(root, &note_positions_path("desk"), b"{");
            assert!(recover(root, &item.id).is_err());
            position(2, Some(note_source("a.md", 1)));
        }
        recover(root, &item.id).unwrap();
        assert_eq!(root.join(&c).exists(), !removed);
        let (item, _) = delete(root, path);
        erase(root, &item.id);
        assert!(!root.join(&c).exists());
        assert!(root.join(&a).is_file());
        assert!(
            crate::folder_erasure::ErasedVersions::open(root)
                .unwrap()
                .contains("same")
                .unwrap()
        );
    }
}

#[test]
fn folder_permanent_erase_retains_held_activity_until_it_can_record_versions() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let path = "chronicle/20260801/desk/090000_300";
    write(root, &format!("{path}/note_transcript.md"), b"old note");
    write(root,&format!("{path}/talents/folder_activity.json"),json!({"v":1,"folder_id":"desk","folder_name":"desk",
        "events":[{"key":"one","event":"added","path":"note.md","at":"2026-08-01T09:00:00Z","at_ms":0,"offset_ms":0,"kind":"notes","content_hash":"old-hash"}]}).to_string().as_bytes());
    // This fixture uses NothingMade on detach, as with an item held before
    // the journal kept cross-folder erasure identities.
    let (item, _) = delete(root, path);
    let baseline = crate::folder_erasure::note_relative_path("desk", "note.md");
    write(
        root,
        &baseline,
        br#"{"content_hash":"old-hash","text":"old note"}"#,
    );
    let db = root.join("config/folder-erasure/versions.sqlite3");
    fs::create_dir_all(&db).unwrap();
    let erase = || {
        crate::trash_kinds::with_kinds(root, |kinds| {
            solstone_core_trash::erase(root, kinds, &item.id, Action::Erase, surface())
        })
    };
    assert!(erase().is_err());
    let held = solstone_core_trash::held_file(root, &item.id, path).unwrap();
    assert!(held.join("talents/folder_activity.json").is_file());
    fs::remove_dir(db).unwrap();
    erase().unwrap();
    assert!(!held.exists());
    assert!(!root.join(baseline).exists());
    assert!(
        crate::folder_erasure::ErasedVersions::open(root)
            .unwrap()
            .contains("old-hash")
            .unwrap()
    );
}

#[test]
fn a_journals_entries_wait_while_that_journal_is_importing_and_other_deletes_do_not() {
    use solstone_core_retention::recording_trash::{
        APPLE_JOURNAL_IMPORT_LOCK, DAY_ONE_IMPORT_LOCK,
    };
    for (source, lock, other) in [
        ("apple_journal", APPLE_JOURNAL_IMPORT_LOCK, "day_one"),
        ("day_one", DAY_ONE_IMPORT_LOCK, "apple_journal"),
    ] {
        let entries = |source: &str| {
            [90_000, 100_000].map(|at| format!("chronicle/20260801/import.{source}/{at:06}_300"))
        };
        let (ours, theirs) = (entries(source), entries(other));
        let root = journal(&[FIRST]);
        import(root.path(), OTHER, source, &[&ours[0], &ours[1]]);
        import(
            root.path(),
            "20260801_110000",
            other,
            &[&theirs[0], &theirs[1]],
        );
        let running = solstone_core_journal_io::hold_lock(
            root.path().join(lock),
            solstone_core_journal_io::LockOptions::default(),
        )
        .unwrap();
        let try_one = || {
            trash_segment(
                root.path(),
                &NoIndex,
                &solstone_core_retention::made_from::NothingMade,
                unit(&ours[0]),
                ours[0].clone(),
                Action::SegmentDelete,
                surface(),
            )
        };
        let try_all = || {
            import_trash::Imports::new(&NoIndex, &solstone_core_retention::made_from::NothingMade)
                .trash(root.path(), OTHER, Action::ImportDelete, surface())
        };
        // One entry, and the whole import: neither moves, and each says to wait.
        for refused in [try_one().err(), try_all().err()] {
            let refused = refused.expect("the delete waits");
            assert_eq!(import_trash::failure_key(&refused), "source_importing");
        }
        assert!(
            ours.iter()
                .all(|path| root.path().join(path).join("audio.flac").is_file())
        );
        assert!(
            root.path()
                .join(format!("imports/{OTHER}/talk.m4a"))
                .is_file()
        );
        assert!(solstone_core_trash::list(root.path()).unwrap().is_empty());
        // Another app's entry, and an audio import, don't wait.
        delete(root.path(), &theirs[0]);
        delete(root.path(), FIRST);
        assert!(!root.path().join(&theirs[0]).join("audio.flac").exists());
        drop(running);
        let (item, _) = try_one().unwrap();
        assert!(!root.path().join(&ours[0]).join("audio.flac").exists());
        // What's in the trash can come back while an import runs, as before.
        let running = solstone_core_journal_io::hold_lock(
            root.path().join(lock),
            solstone_core_journal_io::LockOptions::default(),
        )
        .unwrap();
        crate::trash_kinds::with_kinds(root.path(), |kinds| {
            solstone_core_trash::attach(root.path(), kinds, &item.id, Action::Recover, surface())
        })
        .unwrap();
        assert!(root.path().join(&ours[0]).join("audio.flac").is_file());
        drop(running);
        try_all().unwrap();
        assert!(!root.path().join(&ours[1]).join("audio.flac").exists());
    }
}

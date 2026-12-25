// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the second look does about each place that still uses an erased
//! recording's pieces, against a stand-in for restic and its erase helper.

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::{Value, json};
use solstone_core_backup::archive_admission::ArchiveCancellation;
use solstone_core_backup::{
    Destination as Storage, destination_identity, generate_and_store_keys, set_destination,
    set_enabled,
};
use solstone_core_backup_runtime::hosted_runtime::{
    HttpError, HttpRequest, HttpResponse, HttpTransport,
};
use solstone_core_backup_runtime::runner::{ToolOutput, ToolRequest, ToolRunner};
use solstone_core_backup_runtime::{BackupServices, Clock, NativeJournalMaintenance};

use super::*;

const PATH: &str = "chronicle/20261101/macbook/090000_300";
const OLD: &str = "2026-11-02T10:00:00Z";
/// The erased recording's audio.
const PIECES: [&str; 2] = ["p1", "p2"];
/// A small file of its own that many recordings have the same.
const SMALL: &str = "p3";

struct Fixed;
impl Clock for Fixed {
    fn now_unix(&self) -> i64 {
        1_700_000_000
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

/// A bucket that keeps nothing it is told to delete.
struct KeepsNothing;
impl HttpTransport for KeepsNothing {
    fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
        let (status, body) = if request.url.ends_with("?versioning=") {
            (200, "<VersioningConfiguration/>")
        } else {
            (
                404,
                "<Error><Code>ObjectLockConfigurationNotFoundError</Code></Error>",
            )
        };
        Ok(HttpResponse {
            status,
            headers: vec![],
            body: body.into(),
        })
    }
    fn execute_cancellable(
        &self,
        request: &HttpRequest,
        _: &ArchiveCancellation,
    ) -> Result<HttpResponse, HttpError> {
        self.execute(request)
    }
}

fn id(letter: char) -> String {
    letter.to_string().repeat(64)
}

/// What the storage holds, and what the helper was asked.
#[derive(Default)]
struct StandIn {
    snapshots: Vec<Value>,
    /// Snapshot files the listing leaves out, as restic's own does.
    unlisted: Vec<String>,
    /// `(snapshot, path, pieces)` of every file that uses an erased piece.
    uses: Vec<(char, String, Vec<&'static str>)>,
    /// `(snapshot, path, text)` of offload records inside backups.
    records: Vec<(char, String, String)>,
    zips: Vec<(char, String)>,
    /// What `find` says on the side.
    aside: &'static str,
    /// A command that fails outright.
    broken: &'static str,
    in_use_after: u64,
    /// No backup of the journal holds the recording.
    in_no_backup: bool,
    elsewhere: u64,
    requests: RefCell<Vec<Value>>,
}

impl StandIn {
    fn rows(files: impl Iterator<Item = (char, String)>) -> Value {
        files
            .map(|(snapshot, path)| {
                json!({"snapshot": id(snapshot), "hits": 1,
                       "matches": [{"path": path, "size": 9, "mtime": OLD}]})
            })
            .collect()
    }
}

impl ToolRunner for StandIn {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let words: Vec<String> = request
            .argv
            .iter()
            .map(|word| word.to_str().unwrap().to_owned())
            .collect();
        let length: usize = words.iter().map(|word| word.len() + 1).sum();
        assert!(length < 32_000, "Windows starts nothing longer: {length}");
        let has = |word: &str| words.iter().any(|have| have == word);
        let after =
            |word: &str| words[words.iter().position(|have| have == word).unwrap() + 1].clone();
        let mut stderr = "";
        let stdout = if has("erase-paths") {
            let asked = fs::read(after("--request")).unwrap();
            self.requests
                .borrow_mut()
                .push(serde_json::from_slice(&asked).unwrap());
            let pieces: Vec<String> = PIECES
                .iter()
                .chain([&SMALL])
                .map(|piece| format!("data:{piece}"))
                .collect();
            fs::write(
                after("--state"),
                json!({"schema": 1, "targets": pieces, "entries": {"t1": pieces}}).to_string(),
            )
            .unwrap();
            let request = self.requests.borrow().last().unwrap().clone();
            let (in_trash, elsewhere): (Vec<_>, Vec<_>) = self
                .uses
                .iter()
                .partition(|(_, path, _)| still_in_trash(&request, path));
            // One that was rewritten answers to its first id too.
            let first = |snapshot: char| {
                let mut rows = self.snapshots.iter();
                let row = rows.find(|row| row["id"] == json!(id(snapshot)));
                row.and_then(|row| row["original"].as_str()?.chars().next())
            };
            let all_taken = !self.uses.is_empty()
                && elsewhere.iter().all(|(snapshot, path, _)| {
                    let requests = self.requests.borrow();
                    let mut names = [Some(*snapshot), first(*snapshot)].into_iter().flatten();
                    names.any(|name| requests.iter().any(|request| takes(request, name, path)))
                });
            let in_use = if self.in_no_backup || all_taken {
                0
            } else if self.requests.borrow().len() == 1 {
                2
            } else {
                self.in_use_after
            };
            json!({"ok": true, "snapshots_rewritten": [], "unmatched_keys": [],
                   "entries": {"t1": {"snapshots": u8::from(!self.in_no_backup), "files": 1, "in_use_kept": in_use,
                                      "in_use_trash": in_trash.len(), "elsewhere": self.elsewhere}}})
            .to_string()
        } else if !self.broken.is_empty() && has(self.broken) {
            return Ok(ToolOutput {
                returncode: 1,
                stdout: vec![],
                stderr: vec![],
            });
        } else if has("list") {
            self.snapshots
                .iter()
                .map(|row| row["id"].as_str().unwrap().to_owned())
                .chain(self.unlisted.iter().cloned())
                .collect::<Vec<_>>()
                .join("\n")
        } else if has("snapshots") {
            Value::Array(self.snapshots.clone()).to_string()
        } else if has("--blob") {
            stderr = self.aside;
            let rows: Vec<Value> = self
                .uses
                .iter()
                .flat_map(|(snapshot, path, pieces)| {
                    pieces.iter().filter(|piece| has(piece)).map(move |piece| {
                        json!({"object_type": "blob", "id": piece, "path": path,
                               "snapshot": id(*snapshot)})
                    })
                })
                .collect();
            Value::Array(rows).to_string()
        } else if has("find") {
            stderr = self.aside;
            if words.iter().any(|word| word.contains("health/offload")) {
                // Only what was asked for: the record, or the lines cut from it.
                let asked = |path: &str| {
                    let ending = path.rsplit_once(['.', '-']).unwrap().1;
                    words.iter().any(|word| word.ends_with(ending))
                };
                let asked_for = self.records.iter().filter(|(_, path, _)| asked(path));
                Self::rows(asked_for.map(|(s, path, _)| (*s, path.clone())))
            } else if words.iter().any(|word| word.contains("/.trash/")) {
                // A folder or file that matches, and everything below it.
                let asked = |path: &str| {
                    words.iter().any(|word| {
                        path.starts_with('/')
                            && word.split('/').count() <= path.split('/').count()
                            && word.split('/').zip(path.split('/')).all(|(word, name)| {
                                word.chars().count() == name.chars().count()
                                    && word
                                        .chars()
                                        .zip(name.chars())
                                        .all(|(a, b)| a == '?' || (a == b && a != '['))
                            })
                    })
                };
                let places = self.uses.iter().flat_map(|(snapshot, path, _)| {
                    let ends = path.match_indices('/').map(|(at, _)| at);
                    ends.chain([path.len()])
                        .map(move |end| (*snapshot, path[..end].to_owned()))
                });
                Self::rows(places.filter(|(_, path)| asked(path)))
            } else {
                // Only what was asked for: a file in the import's own folder, or
                // one folder further in.
                let asked = |path: &str| {
                    let (folder, _) = path.rsplit_once('/').unwrap();
                    let within = folder.rsplit_once('/').unwrap().1;
                    let ending = if within.starts_with("preview-") {
                        "/preview-*/*"
                    } else {
                        "/*.zip"
                    };
                    words.iter().any(|word| word.ends_with(ending))
                };
                Self::rows(self.zips.iter().filter(|(_, path)| asked(path)).cloned())
            }
            .to_string()
        } else if has("cat") {
            let place = after("tree");
            let nodes: Vec<Value> = self
                .uses
                .iter()
                .filter_map(|(snapshot, path, pieces)| {
                    let (folder, name) = path.rsplit_once('/').unwrap();
                    (place == format!("{}:{folder}", id(*snapshot)))
                        .then(|| json!({"name": name, "type": "file", "content": pieces}))
                })
                .collect();
            json!({ "nodes": nodes }).to_string()
        } else if has("dump") {
            let snapshot = after("tar");
            self.records
                .iter()
                .filter(|(s, path, _)| id(*s) == snapshot && path.starts_with(&after(&snapshot)))
                .map(|(_, _, text)| text.as_str())
                .collect()
        } else {
            panic!("not expected: {words:?}")
        };
        Ok(ToolOutput {
            returncode: 0,
            stdout: stdout.into_bytes(),
            stderr: stderr.as_bytes().to_vec(),
        })
    }
}

/// Whether a request asks for this file of a snapshot, or a folder it is in.
fn takes(request: &Value, snapshot: char, path: &str) -> bool {
    let rows = |rows: &Value| rows.as_array().cloned().unwrap_or_default();
    let within = |path: &str, place: &str| {
        path.strip_prefix(place)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    rows(&request["snapshot_paths"][id(snapshot)])
        .iter()
        .any(|target| target["path"] == json!(path))
        || rows(&request["roots"]).iter().any(|root| {
            if still_in_trash(request, path) {
                return false;
            }
            let Some(path) = path.strip_prefix(&format!("{}/", root.as_str().unwrap())) else {
                return false;
            };
            // An earlier copy, at the same path inside an item's own files.
            let path = path
                .strip_prefix(".trash/")
                .and_then(|path| path.split_once("/files/"))
                .map_or(path, |(_, path)| path);
            rows(&request["targets"])
                .iter()
                .any(|target| within(path, target["path"].as_str().unwrap()))
        })
}

/// Whether the helper was told that the item this copy is in is still there.
fn still_in_trash(request: &Value, path: &str) -> bool {
    path.split_once("/.trash/").is_some_and(|(_, path)| {
        let live = request["trash"]["live"].as_array().unwrap();
        live.contains(&json!(path.split('/').next()))
    })
}

struct Case {
    temp: tempfile::TempDir,
    storage: StandIn,
}

impl Case {
    /// A journal with one erased recording to remove from a backup `b`, whose
    /// pieces something in the storage still uses.
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path().join("journal");
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(temp.path().join(erase_paths::HELPER), b"").unwrap();
        let destination = Storage {
            repository: "s3:https://storage.example.invalid/made-up".into(),
            backend: "s3".into(),
            credentials: json!({"access_key_id": "made-up", "secret_access_key": "made-up"})
                .as_object()
                .unwrap()
                .clone(),
        };
        set_destination(&journal, &destination).unwrap();
        generate_and_store_keys(&journal).unwrap();
        set_enabled(&journal, true).unwrap();
        let entry = json!({
            "schema": 1, "id": "t1", "surface": "cli", "paths": [PATH], "trash_path": ".trash/t1",
            "unit": {"kind": "segment", "day": "20261101", "stream": "macbook", "segment": "090000_300"},
            "trashed_at": "2026-11-15T10:00:00Z", "erased_at": "2026-11-15T11:00:00Z",
            "destination": destination_identity(&journal).unwrap(),
        });
        fs::create_dir_all(journal.join(backup_erase::DIR)).unwrap();
        fs::write(
            journal.join(backup_erase::DIR).join("t1.json"),
            entry.to_string(),
        )
        .unwrap();
        let mut case = Self {
            temp,
            storage: StandIn::default(),
        };
        let root = case.root();
        case.snapshot('b', &root, "solstone-archive", OLD);
        case
    }

    fn journal(&self) -> PathBuf {
        self.temp.path().join("journal")
    }

    fn root(&self) -> String {
        erase_paths::journal_root(&self.journal()).unwrap()
    }

    fn snapshot(&mut self, letter: char, path: &str, tag: &str, time: &str) {
        self.storage.snapshots.push(
            json!({"id": id(letter), "time": time, "paths": [path], "tags": [tag],
                         "hostname": erase_paths::this_computer().expect("a named computer")}),
        );
    }

    /// An archive nothing here names, holding a file made of `pieces`.
    fn unnamed_archive(&mut self, letter: char, time: &str, pieces: &[&'static str]) -> String {
        let path = format!("/proc/self/fd/{}/audio.m4a", letter as u32);
        self.snapshot(letter, &path, OFFLOAD_TAG, time);
        self.storage
            .uses
            .push((letter, path.clone(), pieces.to_vec()));
        path
    }

    /// Erase this path in place of the whole recording.
    fn erased(&self, path: &str) {
        let file = self.journal().join(backup_erase::DIR).join("t1.json");
        let mut entry: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        entry["paths"] = json!([path]);
        fs::write(file, entry.to_string()).unwrap();
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.journal().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self) -> Report {
        let restic = self.temp.path().join("restic");
        let services = BackupServices {
            runner: &self.storage,
            http: &KeepsNothing,
            clock: &Fixed,
            restic: Some(restic.as_path().into()),
            rclone_path: None,
            version: "fixture",
            journal_maintenance: &NativeJournalMaintenance,
        };
        run(&self.journal(), &services)
    }

    /// How the entry ended, by the engine's own record of it.
    fn outcome(&self) -> Option<String> {
        let results = fs::read_to_string(self.journal().join(backup_erase::DIR).join(RESULTS_FILE));
        results
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .rfind(|line| line["id"] == "t1")
            .map(|line| line["outcome"].as_str().unwrap().to_owned())
    }

    fn waits(&self) -> Option<String> {
        let held = status(&self.journal()).held;
        assert_eq!(
            held.contains_key("t1"),
            !backup_erase::pending(&self.journal()).0.is_empty()
        );
        held.get("t1").map(|held| held.reason.clone())
    }

    fn requests(&self) -> Vec<Value> {
        self.storage.requests.borrow().clone()
    }

    /// The archives' files the last request names.
    fn asked_of_archives(&self) -> Value {
        self.requests().last().unwrap()["snapshot_paths"].clone()
    }
}

#[test]
fn a_file_in_an_archive_no_record_names_goes_and_nothing_else_of_it() {
    let mut case = Case::new();
    let path = case.unnamed_archive('c', OLD, &PIECES);
    let second = case.unnamed_archive('d', OLD, &["p2"]);
    case.run();
    assert_eq!(
        case.asked_of_archives(),
        json!({id('c'): [{"entry": "t1", "path": path}], id('d'): [{"entry": "t1", "path": second}]})
    );
    assert_eq!(case.outcome().as_deref(), Some("BackupErase"));
}

#[test]
fn an_archive_another_computer_made_is_left_alone_and_the_owner_is_told() {
    // Its own record of it can be in no backup: pruning drops those sooner.
    for name in [json!("another-computer"), json!("localhost"), Value::Null] {
        let mut case = Case::new();
        case.unnamed_archive('c', OLD, &PIECES);
        case.storage.snapshots[1]["hostname"] = name;
        case.run();
        assert_eq!(case.requests().len(), 1);
        assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
    }
}

#[test]
fn the_list_of_rewritten_archives_is_no_record_of_them() {
    let mut case = Case::new();
    let path = case.unnamed_archive('c', OLD, &PIECES);
    case.storage.snapshots[1]["original"] = json!(id('f'));
    let moves = format!(
        "{{\n  \"moves\": {{\n    \"{}\": \"{}\"\n  }}\n}}",
        id('f'),
        id('c')
    );
    case.write("health/offload/archive-moves.json", &moves);
    let root = case.root();
    case.storage.records.push((
        'b',
        format!("{root}/health/offload/20261009.jsonl"),
        format!("{{\"snapshot_id\":\"{}\"}}\n{moves}", id('7')),
    ));
    case.run();
    assert_eq!(
        case.asked_of_archives(),
        json!({id('c'): [{"entry": "t1", "path": path}]})
    );
    assert_eq!(case.outcome().as_deref(), Some("BackupErase"));
}

#[test]
fn an_archive_any_record_names_is_left_alone_and_the_owner_is_told() {
    // Named inside a backup of a copy of this journal on another computer.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &PIECES);
    case.snapshot('e', "C:\\Users\\someone\\journal", "solstone-archive", OLD);
    case.storage.records.push((
        'e',
        "/C/Users/someone/journal/health/offload/20261101.jsonl".into(),
        format!("{{\"snapshot_id\":\"{}\"}}\n", id('c')),
    ));
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(
        case.outcome().as_deref(),
        Some("BackupErasePartly"),
        "{:?}",
        case.waits()
    );

    // Rewritten since: the record names the id it had before.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &PIECES);
    case.storage.snapshots[1]["original"] = json!(id('f'));
    let root = case.root();
    case.storage.records.push((
        'b',
        format!("{root}/health/offload/20261101.jsonl"),
        format!("{{\"snapshot_id\":\"{}\"}}\n", &id('f')[..8]),
    ));
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));

    // Named here, by a short id, for something kept. A row cut short on
    // another day holds nothing up.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &PIECES);
    case.write(
        "health/offload/20261009.jsonl",
        &format!("{{\"snapshot_id\":\"{}\"}}\n", &id('c')[..8]),
    );
    case.write("health/offload/20261010.jsonl", "{\"snapshot_id\":\"");
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.outcome().as_deref(), Some("BackupEraseShared"));
}

#[test]
fn an_archive_a_cut_line_names_is_left_alone_and_the_owner_is_told() {
    let line = format!("{{\"snapshot_id\":\"{}", &id('c')[..12]);
    for here in [true, false] {
        let mut case = Case::new();
        case.unnamed_archive('c', OLD, &PIECES);
        let copy = "health/offload/20261101.wedged-1-cut.txt";
        if here {
            case.write(copy, &line);
        } else {
            let path = format!("{}/{copy}", case.root());
            case.storage.records.push(('b', path, line.clone()));
        }
        case.run();
        assert_eq!(case.requests().len(), 1, "here: {here}");
        assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
    }
}

#[test]
fn an_archive_is_left_alone_when_it_could_be_a_kept_recordings_only_copy() {
    // Something kept in a backup uses a piece too.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &PIECES);
    let root = case.root();
    case.storage.uses.push((
        'b',
        format!("{root}/chronicle/20261101/macbook/091000_300/audio.m4a"),
        PIECES.to_vec(),
    ));
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));

    // A journal at another place holds the recording.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &PIECES);
    case.storage.elsewhere = 1;
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));

    // A different file that shares one piece.
    let mut case = Case::new();
    case.unnamed_archive('c', OLD, &["p1", "p9"]);
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
}

#[test]
fn a_small_file_a_kept_recording_has_too_holds_nothing_up_and_takes_nothing() {
    let mut case = Case::new();
    let path = case.unnamed_archive('c', OLD, &PIECES);
    let root = case.root();
    let kept = "chronicle/20261101/macbook/091000_300/talents/speaker_labels.json";
    for place in [
        kept.to_owned(),
        format!("imports/archive-merge-work/runs/0a1b/staged-publish/{kept}"),
    ] {
        case.storage
            .uses
            .push(('b', format!("{root}/{place}"), vec![SMALL]));
    }
    case.storage.in_use_after = 1;
    case.run();
    assert_eq!(
        case.asked_of_archives(),
        json!({id('c'): [{"entry": "t1", "path": path}]})
    );
    let targets = case.requests()[1]["targets"].to_string();
    assert!(!targets.contains("091000_300"), "{targets}");
    assert_eq!(case.outcome().as_deref(), Some("BackupEraseShared"));
}

#[test]
fn a_recording_no_backup_held_may_still_be_in_an_archive() {
    for (made, tag, may_hold) in [
        ("2026-11-01T09:30:00Z", OFFLOAD_TAG, true),
        // Before the recording, after its erase, and not an archive at all.
        ("2026-10-20T10:00:00Z", OFFLOAD_TAG, false),
        ("2026-11-16T10:00:00Z", OFFLOAD_TAG, false),
        ("2026-11-02T10:00:00Z", "solstone-archive", false),
    ] {
        let mut case = Case::new();
        case.storage.in_no_backup = true;
        case.snapshot('c', "/proc/self/fd/9/audio.m4a", tag, made);
        case.run();
        let wanted = if may_hold {
            "BackupErasePartly"
        } else {
            "BackupErase"
        };
        assert_eq!(case.outcome().as_deref(), Some(wanted), "{made} {tag}");
    }
    // The record names it, so it held something else.
    let mut case = Case::new();
    case.storage.in_no_backup = true;
    case.snapshot('c', "/proc/self/fd/9/audio.m4a", OFFLOAD_TAG, OLD);
    case.write(
        "health/offload/20261009.jsonl",
        &format!("{{\"snapshot_id\":\"{}\"}}\n", id('c')),
    );
    case.run();
    assert_eq!(case.outcome().as_deref(), Some("BackupErase"));

    // A line cut from the record names it, and that may be the recording's own.
    let mut case = Case::new();
    case.storage.in_no_backup = true;
    case.snapshot('c', "/proc/self/fd/9/audio.m4a", OFFLOAD_TAG, OLD);
    case.write(
        "health/offload/20261101.wedged-1-cut.txt",
        &format!("{{\"snapshot_id\":\"{}", id('c')),
    );
    case.run();
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
}

#[test]
fn an_archive_an_offload_may_still_be_recording_waits() {
    let mut case = Case::new();
    let now = solstone_core_time::utc_z(Timestamp::now(), Precision::Millis);
    case.unnamed_archive('c', &now, &PIECES);
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.waits().as_deref(), Some("busy"));

    // Made after the listing was read.
    let mut case = Case::new();
    case.storage
        .uses
        .push(('c', "/proc/self/fd/9/audio.m4a".into(), PIECES.to_vec()));
    case.run();
    assert_eq!(case.requests().len(), 1);
    assert_eq!(case.waits().as_deref(), Some("busy"));
}

#[test]
fn a_recordings_media_in_a_merges_own_copy_takes_its_folder_and_nothing_else_does() {
    let work = "imports/archive-merge-work";
    let copies = [
        format!("{work}/extract-0a1b/journal/{PATH}"),
        format!("{work}/runs/0a1b/staged-publish/{PATH}_full"),
    ];
    let original = format!("{PATH}/audio.m4a");
    for (erased, file, takes_folder) in [
        (PATH, "audio.m4a", true),
        // Other recordings can have the same words, or the same small file.
        (PATH, "talents/words.json", false),
        // The rest of the recording stays.
        (original.as_str(), "audio.m4a", false),
    ] {
        let mut case = Case::new();
        case.erased(erased);
        let root = case.root();
        for copy in &copies {
            case.storage
                .uses
                .push(('b', format!("{root}/{copy}/{file}"), PIECES.to_vec()));
        }
        case.run();
        let requests = case.requests();
        assert_eq!(requests.len(), 2);
        let targets = requests[1]["targets"].as_array().unwrap();
        for copy in &copies {
            for (path, asked) in [
                (copy.clone(), takes_folder),
                (format!("{copy}/{file}"), !takes_folder),
            ] {
                assert_eq!(
                    targets.contains(&json!({"entry": "t1", "path": path})),
                    asked,
                    "{erased} {file} {path}"
                );
            }
        }
        assert_eq!(case.outcome().as_deref(), Some("BackupErase"));
    }
}

#[test]
fn the_recordings_own_archive_is_never_called_something_kept() {
    for (row, wanted) in [
        // Its files aren't where the record says.
        (
            json!({"stream": "macbook", "segment": "090000_300"}),
            "BackupErasePartly",
        ),
        (
            json!({"stream": "macbook", "segment": "091000_300"}),
            "BackupEraseShared",
        ),
        (
            json!({"stream": "phone", "segment": "090000_300"}),
            "BackupEraseShared",
        ),
        (
            json!({"stream": "macbook", "segment": "090000_300", "segment_dir": "090000_300_full"}),
            "BackupEraseShared",
        ),
    ] {
        let mut case = Case::new();
        case.unnamed_archive('c', OLD, &PIECES);
        let mut row = row;
        row["day"] = json!("20261101");
        row["snapshot_id"] = json!(id('c'));
        // Beside the record of its day, which has nothing wrong with it.
        case.write("health/offload/20261009.jsonl", &format!("{row}\n"));
        case.run();
        assert_eq!(case.requests().len(), 1);
        assert_eq!(case.outcome().as_deref(), Some(wanted), "{row}");
    }
}

#[test]
fn every_run_still_in_the_journal_is_asked_for_its_staged_copy_at_once() {
    let case = Case::new();
    case.write(
        "imports/archive-merge-work/runs/0a1b/decision-log.jsonl",
        "",
    );
    case.run();
    for copy in ["runs/0a1b/staged-publish", "extract-0a1b"] {
        let path = format!("imports/archive-merge-work/{copy}/{PATH}");
        assert!(
            case.requests()[0]["targets"]
                .as_array()
                .unwrap()
                .contains(&json!({"entry": "t1", "path": path}))
        );
    }
}

#[test]
fn what_nothing_explains_is_never_called_shared() {
    let case = Case::new();
    case.run();
    assert_eq!(case.outcome().as_deref(), Some("missed"));
    assert_eq!(case.waits().as_deref(), Some("missed"));
}

#[test]
fn a_read_that_failed_or_skipped_something_claims_nothing() {
    let broken = |change: &dyn Fn(&mut StandIn)| {
        let mut case = Case::new();
        case.unnamed_archive('c', OLD, &PIECES);
        let root = case.root();
        case.storage.records.push((
            'b',
            format!("{root}/health/offload/20261009.jsonl"),
            "{}\n".into(),
        ));
        change(&mut case.storage);
        case.run();
        assert_eq!(case.requests().len(), 1, "no second request");
        assert_eq!(case.outcome(), None);
        assert_eq!(case.waits().as_deref(), Some("offline"));
    };
    for command in ["list", "snapshots", "find", "cat", "dump"] {
        broken(&|storage| storage.broken = command);
    }
    broken(&|storage| storage.aside = "Ignoring \"0a1b2c3d\": no such file");
    broken(&|storage| storage.unlisted = vec![id('9')]);
}

/// A journal merge of an uploaded ZIP, and what its run recorded.
fn merged(case: &Case, import: &str, uploaded: &str, log: Option<&str>, skipped: u64) {
    let uploaded: Timestamp = uploaded.parse().unwrap();
    case.write(
        &format!("imports/{import}/import.json"),
        &json!({
            "source_hint": "journal_archive",
            "upload_timestamp": uploaded.as_millisecond() as f64,
            "file_path": format!("/somewhere/before/imports/{import}/Made-up.ZIP"),
            "merge_log_path": "/somewhere/before/imports/archive-merge-work/runs/0a1b/decision-log.jsonl",
            "merge_summary": {"segments_skipped": skipped},
        })
        .to_string(),
    );
    if let Some(log) = log {
        case.write(
            "imports/archive-merge-work/runs/0a1b/decision-log.jsonl",
            log,
        );
    }
}

#[test]
fn a_zip_still_holds_what_was_erased_from_a_recording_that_stays() {
    let names_it = format!("{{\"detail\":{{\"destination\":\"{PATH}\"}}}}\n");
    let import = "20261103_120000";
    for in_the_journal in [true, false] {
        let mut case = Case::new();
        case.erased(&format!("{PATH}/audio.m4a"));
        case.unnamed_archive('c', OLD, &PIECES);
        merged(&case, import, "2026-11-03T12:00:00Z", Some(&names_it), 0);
        if in_the_journal {
            case.write(&format!("imports/{import}/Made-up.ZIP"), "made up");
        } else {
            let root = case.root();
            case.storage
                .zips
                .push(('b', format!("{root}/imports/{import}/Made-up.ZIP")));
        }
        case.run();
        assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
    }
}

#[test]
fn a_copy_the_page_made_to_preview_a_zip_counts_as_the_zip() {
    let import = "20261103_120000";
    // Chosen from this computer, so only the page's copy was in the journal.
    let record = json!({
        "source_hint": "journal_archive", "file_path": "/home/made-up/Downloads/export.zip",
    });
    for record in [record.to_string(), "{\"source_hint\": \"journ".to_owned()] {
        for (copy, wanted) in [
            (Some(true), "BackupErasePartly"),
            (Some(false), "BackupErasePartly"),
            (None, "BackupErase"),
        ] {
            let mut case = Case::new();
            case.unnamed_archive('c', OLD, &PIECES);
            case.write(&format!("imports/{import}/import.json"), &record);
            let place = format!("imports/{import}/preview-a1b2c3/export.zip");
            match copy {
                Some(true) => case.write(&place, "made up"),
                Some(false) => {
                    let root = case.root();
                    case.storage.zips.push(('b', format!("{root}/{place}")));
                }
                None => {}
            }
            case.run();
            assert_eq!(case.outcome().as_deref(), Some(wanted), "{record} {copy:?}");
        }
    }
}

#[test]
fn a_zip_waiting_in_the_trash_still_holds_what_was_erased() {
    let names_it = format!("{{\"detail\":{{\"destination\":\"{PATH}\"}}}}\n");
    let import = "20261103_120000";
    let item = "20261104T120000000Z-0a1b2c3d";
    // In the trash with the upload, or with only the page's copy of it.
    for held in ["Made-up.ZIP", "preview-a1b2c3"] {
        for (state, wanted) in [
            ("trashed", "BackupErasePartly"),
            // Gone for good, and in no backup.
            ("erasing", "BackupErase"),
        ] {
            let mut case = Case::new();
            case.unnamed_archive('c', OLD, &PIECES);
            merged(&case, import, "2026-11-03T12:00:00Z", Some(&names_it), 0);
            case.write(
                &format!(".trash/{item}/item.json"),
                &json!({
                    "schema": 1, "id": item, "state": state,
                    "unit": {"kind": "import", "source": "journal_archive_zip", "id": import},
                    "action": "import_delete", "surface": "policy", "policy": "trash",
                    "trashed_at": "2026-11-04T12:00:00.000Z",
                    "erase_at": "2099-11-11T12:00:00.000Z",
                    "paths": [format!("imports/{import}/{held}")], "bytes": 7,
                })
                .to_string(),
            );
            case.run();
            assert_eq!(case.outcome().as_deref(), Some(wanted), "{held} {state}");
        }
    }
}

#[test]
fn an_uploaded_zip_that_may_hold_it_is_said_to() {
    let names_it = format!("{{\"detail\":{{\"destination\":\"{PATH}\"}}}}\n");
    let other = "{\"detail\":{\"destination\":\"chronicle/20261101/macbook/091000_300\"}}\n";
    let (after, before) = ("2026-11-03T12:00:00Z", "2026-10-01T12:00:00Z");
    let import = "20261103_120000";
    for (import, uploaded, log, skipped, may_hold) in [
        (import, after, Some(names_it.as_str()), 0, true),
        (import, after, Some(other), 0, false),
        (import, after, Some(other), 1, true),
        (import, after, None, 0, true),
        // The import is named for a date in the ZIP's own name.
        ("20190501_120000", after, None, 0, true),
        // The recording was made after the ZIP was merged.
        (import, before, Some(other), 1, false),
        (import, before, None, 0, false),
    ] {
        for in_the_journal in [true, false] {
            let mut case = Case::new();
            // The rest of the erase goes well.
            case.unnamed_archive('c', OLD, &PIECES);
            merged(&case, import, uploaded, log, skipped);
            if in_the_journal {
                case.write(&format!("imports/{import}/Made-up.ZIP"), "made up");
            } else {
                let root = case.root();
                case.storage
                    .zips
                    .push(('b', format!("{root}/imports/{import}/Made-up.ZIP")));
            }
            case.run();
            let wanted = if may_hold {
                "BackupErasePartly"
            } else {
                "BackupErase"
            };
            assert_eq!(
                case.outcome().as_deref(),
                Some(wanted),
                "{import} {uploaded} {log:?} {skipped} {in_the_journal}"
            );
        }
        // No backup holds it either.
        let mut case = Case::new();
        case.unnamed_archive('c', OLD, &PIECES);
        merged(&case, import, uploaded, log, skipped);
        case.run();
        assert_eq!(case.outcome().as_deref(), Some("BackupErase"));
    }
}

const ORIGINAL: &str = "chronicle/20261101/macbook/090000_300/audio.m4a";
/// Its recording's log.
const LOG: &str = "chronicle/20261101/macbook/090000_300/events.jsonl";
const SOUND: &str = "sound";

/// The folder a restore set an original aside in, and where it was before.
fn set_aside(number: u32) -> (String, String) {
    let own = format!("tmp-offload-{number:032x}");
    (
        format!("health/offload/20261101.macbook.{own}.wedged-1792000000"),
        format!("chronicle/20261101/macbook/.{own}"),
    )
}

impl Case {
    fn set_aside(&self, number: u32) -> (String, String) {
        let (folder, before) = set_aside(number);
        let digest = solstone_core_journal_io::media::digest_reader(&mut SOUND.as_bytes()).unwrap();
        let record = json!({"version": 1, "source": "090000_300", "name": "audio.m4a",
                            "digest": digest});
        self.write(&format!("{folder}/removal-record"), &record.to_string());
        self.write(&format!("{folder}/removal-original"), SOUND);
        (folder, before)
    }

    /// Erase the original for good and from the backups, and take the entry the
    /// trash wrote as this case's.
    fn erase_original(&self) {
        use solstone_core_retention::original_trash::{Originals, trash_originals};
        self.write(ORIGINAL, SOUND);
        let item = trash_originals(
            &self.journal(),
            &solstone_core_retention::receipt::Target {
                day: "20261101".into(),
                stream: "macbook".into(),
                dir: "090000_300".into(),
            },
            vec!["audio.m4a".into()],
            Action::OriginalsRelease,
            Surface::Cli,
            &|| Ok(()),
        )
        .unwrap()
        .id;
        solstone_core_trash::erase_with(
            &self.journal(),
            &[&Originals],
            &item,
            Action::Erase,
            Surface::Cli,
            None,
            true,
        )
        .unwrap();
        let entries = self.journal().join(backup_erase::DIR);
        let written = entries.join(format!("{item}.json"));
        let text = fs::read_to_string(&written).unwrap().replace(&item, "t1");
        fs::remove_file(written).unwrap();
        fs::write(entries.join("t1.json"), text).unwrap();
        // The recording's log names the item too.
        let log = fs::read_to_string(self.journal().join(LOG)).unwrap();
        self.write(LOG, &log.replace(&item, "t1"));
    }

    /// Say these are the folders the erase took.
    fn took(&self, names: &[&str]) {
        let file = self.journal().join(backup_erase::DIR).join("t1.json");
        let mut entry: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        entry["set_aside"] = json!(names);
        fs::write(file, entry.to_string()).unwrap();
    }

    /// The backup holds the erased sound here too.
    fn also_at(&mut self, path: &str) {
        let path = format!("{}/{path}", self.root());
        self.storage.uses.push(('b', path, PIECES.to_vec()));
    }

    /// Whether the helper was asked to take this file of the backup.
    fn asked_for(&self, path: &str) -> bool {
        let path = format!("{}/{path}", self.root());
        let requests = self.requests();
        requests.iter().any(|request| takes(request, 'b', &path))
    }
}

/// The copy a restore set aside is what was erased too, so it goes from the
/// backups from both places it had. The same sound anywhere else isn't shown to
/// be it, so that stays, and nobody says that the owner kept it.
#[test]
fn a_copy_that_was_erased_goes_from_the_backups_made_before_and_after_it_moved() {
    let mut wrong = Vec::new();
    for (place, gone) in [
        ("after it moved", true),
        ("before it moved", true),
        ("another one", false),
        ("another one before it moved", false),
        ("its folder's name somewhere else", false),
    ] {
        let mut case = Case::new();
        let (folder, before) = case.set_aside(1);
        case.erase_original();
        assert!(!case.journal().join(&folder).exists());
        let held = match place {
            "after it moved" => folder,
            "before it moved" => before,
            "another one" => set_aside(2).0,
            "another one before it moved" => set_aside(2).1,
            _ => before.replace("chronicle/20261101/macbook/", ""),
        };
        let held = format!("{held}/removal-original");
        case.also_at(&held);
        case.run();
        let outcome = case.outcome().unwrap();
        let wanted = if gone {
            "BackupErase"
        } else {
            "BackupErasePartly"
        };
        if (case.asked_for(&held), outcome.as_str()) != (gone, wanted) {
            wrong.push(format!("{place}: {}, {outcome}", case.asked_for(&held)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Only the exact name a restore gives a folder is ever taken. For any other
/// the rest still goes, and the owner is told a backup may hold more.
#[test]
fn a_damaged_list_of_set_aside_copies_takes_nothing_else() {
    let good = set_aside(1).0;
    let good = good.rsplit('/').next().unwrap();
    for bad in [
        "",
        "..",
        "../20261101.jsonl",
        "20261101.jsonl",
        "20261101.macbook.tmp-offload-0a1b.wedged-1",
        "20261101.wedged-1-cut.txt",
        "20261101/macbook",
    ] {
        let mut case = Case::new();
        case.took(&[bad, good]);
        let held = format!("health/offload/{good}/removal-original");
        case.also_at(&held);
        case.run();
        assert!(case.asked_for(&held), "{bad:?}");
        for request in case.requests() {
            for target in request["targets"].as_array().unwrap() {
                let path = target["path"].as_str().unwrap();
                assert!(
                    [PATH, ".trash/t1"].contains(&path) || path.contains(&format!("{:032x}", 1)),
                    "{bad:?}: {path}"
                );
            }
        }
        assert_eq!(case.outcome().unwrap(), "BackupErasePartly", "{bad:?}");
    }
}

/// A folder that was in the journal's root, in a day's or beside the record has
/// no place in its name. Where it was isn't guessed.
#[test]
fn a_copy_whose_name_has_no_place_goes_only_from_where_it_was_set_aside() {
    let own = format!("tmp-offload-{:032x}", 1);
    let name = format!("{own}.wedged-1792000000");
    for (held, gone) in [
        (format!("health/offload/{name}/audio.m4a"), true),
        (format!(".{own}/audio.m4a"), false),
        (format!("health/offload/.{own}/audio.m4a"), false),
    ] {
        let mut case = Case::new();
        case.took(&[&name]);
        case.also_at(&held);
        case.run();
        let wanted = if gone {
            "BackupErase"
        } else {
            "BackupErasePartly"
        };
        assert_eq!(case.asked_for(&held), gone, "{held}");
        assert_eq!(case.outcome().unwrap(), wanted, "{held}");
    }
}

/// What a restore set aside may be a copy of anything, so an archive nothing
/// names, which has the same in it, may be the only other copy of that.
#[test]
fn a_copy_set_aside_still_guards_the_same_one_in_an_unnamed_archive() {
    let mut case = Case::new();
    case.also_at(&format!("{}/removal-original", set_aside(2).0));
    let archived = case.unnamed_archive('c', OLD, &PIECES);
    case.run();
    let requests = case.requests();
    assert!(!requests.iter().any(|asked| takes(asked, 'c', &archived)));
    assert_eq!(case.outcome().unwrap(), "BackupErasePartly");
}

/// Where an offload had staged the original it uploaded.
const STAGED: &str = "/proc/self/fd/9/audio.m4a";

impl Case {
    /// The record names an upload `c` of the original, made before it went to
    /// the trash. The storage has it as `now` says, or not at all.
    fn uploaded(&mut self, now: Option<(char, &str)>, holds_it: bool, came_back: bool) {
        if let Some((letter, time)) = now {
            self.snapshot(letter, STAGED, OFFLOAD_TAG, time);
            if letter != 'c' {
                self.storage.snapshots.last_mut().unwrap()["original"] = json!(id('c'));
            }
            if holds_it {
                let held = (letter, STAGED.into(), PIECES.to_vec());
                self.storage.uses.push(held);
            }
        }
        let time = OLD.parse::<Timestamp>().unwrap().as_second();
        let row = |kind: &str, time: i64, file: Value| {
            json!({"event_kind": kind, "schema_version": 2, "time": time, "files": [file],
                   "day": "20261101", "stream": "macbook", "segment": "090000_300"})
        };
        let mut upload = row(
            "offload_archive_v2",
            time,
            json!({"witness_id": "witness", "name": "audio.m4a", "bytes": 5,
                   "sha256": "a".repeat(64), "archive_path": STAGED,
                   "processing": {"record": null, "has_analysis_row": true}}),
        );
        upload["segment_dir"] = json!("090000_300");
        upload["layout"] = json!("named");
        upload["journal_id"] = json!("native-root-v1:unix:0000000000000001:0000000000000002");
        upload["manifest_id"] = json!("manifest");
        upload["repository_id"] = json!("f".repeat(64));
        upload["snapshot_id"] = json!(id('c'));
        let mut ledger = format!("{upload}\n");
        if came_back {
            let mut back = row(
                "offload_restore_v2",
                time + 60,
                json!({"witness_id": "witness", "name": "audio.m4a", "disposition": "published"}),
            );
            back["operation_id"] = json!("back");
            ledger.push_str(&format!("{back}\n"));
        }
        self.write("health/offload/20261101.jsonl", &ledger);
    }

    /// Say that a version which notes what an approval removes made the upload,
    /// here and of this very sound. Then the erase can show who let go of it.
    fn noted(&self) {
        let ledger = self.journal().join("health/offload/20261101.jsonl");
        let mut line: Value =
            serde_json::from_str(fs::read_to_string(&ledger).unwrap().trim_end()).unwrap();
        let root = solstone_core_journal_io::JournalRoot::open(&self.journal()).unwrap();
        let sound = solstone_core_journal_io::media::digest_reader(&mut SOUND.as_bytes()).unwrap();
        line["manifest_id"] = json!("noted-manifest");
        line["journal_id"] = json!(root.identity().observation_id());
        line["files"][0]["sha256"] = json!(sound.sha256);
        fs::write(ledger, format!("{line}\n")).unwrap();
        let line = uploaded_here(&self.journal(), "noted-manifest");
        self.write(LOG, &format!("{line}\n"));
    }

    /// One more line at the end of the recording's log.
    fn say(&self, row: &Value) {
        let text = fs::read_to_string(self.journal().join(LOG)).unwrap();
        self.write(LOG, &format!("{text}{row}\n"));
    }

    /// The backup `b` has it where the journal had it.
    fn backed_up(&mut self) {
        let path = format!("{}/{ORIGINAL}", self.root());
        self.storage.uses.push(('b', path, PIECES.to_vec()));
    }
}

/// The line in the recording's log that says an upload is of it.
fn uploaded_here(journal: &Path, manifest_id: &str) -> Value {
    use solstone_core_journal_io::{JournalRoot, media::MediaDirectory};
    let folder = Path::new(LOG).parent().unwrap();
    fs::create_dir_all(journal.join(folder)).unwrap();
    let root = std::sync::Arc::new(JournalRoot::open(journal).unwrap());
    let here = MediaDirectory::open(std::sync::Arc::clone(&root), folder).unwrap();
    json!({"tract": "retention", "event": "original_uploaded", "ts": 1, "manifest_id": manifest_id,
           "journal_id": root.identity().observation_id(), "folder": here.identity(),
           "files": [{"name": "audio.m4a", "witness_id": "witness"}]})
}

/// The record names an upload by its file's name, which another file can have
/// had, and the upload may be the only copy of that one. So it stays, and the
/// owner is told for as long as the storage may have what they erased.
#[test]
fn an_upload_that_may_hold_an_erased_original_stays_and_the_owner_is_told() {
    const LATER: &str = "2099-01-01T00:00:00Z";
    let mut wrong = Vec::new();
    for (name, now, holds_it, came_back, gone, wanted) in [
        (
            "offered",
            Some(('c', OLD)),
            true,
            false,
            false,
            "BackupErasePartly",
        ),
        (
            "brought back",
            Some(('c', OLD)),
            true,
            true,
            true,
            "BackupErase",
        ),
        (
            "rewritten since",
            Some(('d', OLD)),
            true,
            false,
            false,
            "BackupErasePartly",
        ),
        (
            "already taken out of it",
            Some(('d', OLD)),
            false,
            false,
            false,
            "BackupErase",
        ),
        (
            "not in the storage",
            None,
            false,
            false,
            false,
            "BackupErase",
        ),
        // Another file with the same sound, which the owner kept.
        (
            "a later one",
            Some(('c', LATER)),
            true,
            false,
            false,
            "BackupEraseShared",
        ),
    ] {
        for in_a_backup in [true, false] {
            let mut case = Case::new();
            case.erased(ORIGINAL);
            case.uploaded(now, holds_it, came_back);
            if in_a_backup {
                case.backed_up();
            }
            case.storage.in_no_backup = !in_a_backup;
            case.run();
            let wanted = match wanted {
                "BackupEraseShared" if !in_a_backup => "BackupErase",
                wanted => wanted,
            };
            let asked = case
                .requests()
                .iter()
                .any(|asked| takes(asked, 'c', STAGED));
            let outcome = case.outcome();
            if (asked, outcome.as_deref()) != (gone, Some(wanted)) {
                wrong.push(format!("{name}, {in_a_backup}: {asked}, {outcome:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The erase says which uploads nobody depends on any more. Those go with it,
/// also from an archive that another erase has given another id since.
#[test]
fn an_upload_its_owner_let_go_of_leaves_with_the_original() {
    let mut wrong = Vec::new();
    for (letter, noted) in [('c', true), ('d', true), ('c', false), ('d', false)] {
        for in_a_backup in [true, false] {
            let mut case = Case::new();
            case.uploaded(Some((letter, OLD)), true, false);
            if noted {
                case.noted();
            }
            case.erase_original();
            if in_a_backup {
                case.backed_up();
            }
            case.storage.in_no_backup = !in_a_backup;
            case.run();
            let requests = case.requests();
            let asked = requests
                .iter()
                .any(|asked| takes(asked, 'c', STAGED) || takes(asked, 'd', STAGED));
            let wanted = if noted {
                "BackupErase"
            } else {
                "BackupErasePartly"
            };
            let outcome = case.outcome();
            if (asked, outcome.as_deref()) != (noted, Some(wanted)) {
                wrong.push(format!(
                    "{letter}, {noted}, {in_a_backup}: {asked}, {outcome:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A run finds the entry later. Whatever may have come to depend on the upload
/// since, or can't be told, leaves it there, and the owner is told.
#[test]
fn an_upload_let_go_of_stays_once_something_may_depend_on_it() {
    let row = |event: &str, more: Value| {
        let mut row = json!({"tract": "retention", "event": event, "ts": 2, "name": "audio.m4a"});
        let fields = row.as_object_mut().unwrap();
        fields.extend(more.as_object().unwrap().clone());
        row
    };
    type Change<'a> = &'a dyn Fn(&mut Case);
    let since: &[(&str, Change)] = &[
        ("an approval's line", &|case| {
            case.say(&row(
                "original_offloading",
                json!({"manifest_id": "noted-manifest", "witness_id": "witness"}),
            ));
        }),
        ("an older version's offload", &|case| {
            case.say(&row(
                "original_deleted",
                json!({"class": "offload_raw_release"}),
            ));
        }),
        ("another item's erase", &|case| {
            let text = fs::read_to_string(case.journal().join(LOG)).unwrap();
            let mut rows: Vec<Value> = text
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            for row in &mut rows {
                if row["event"] == "original_erased" {
                    row["item"] = json!("another");
                }
            }
            let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
            case.write(LOG, &text);
        }),
        ("a line nobody can read", &|case| {
            case.say(&json!("not a row"))
        }),
    ];
    let mut wrong = Vec::new();
    for (name, change) in since {
        let mut case = Case::new();
        case.uploaded(Some(('c', OLD)), true, false);
        case.noted();
        case.erase_original();
        change(&mut case);
        case.run();
        let requests = case.requests();
        let asked = requests.iter().any(|asked| takes(asked, 'c', STAGED));
        let outcome = case.outcome();
        if (asked, outcome.as_deref()) != (false, Some("BackupErasePartly")) {
            wrong.push(format!("{name}: {asked}, {outcome:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn whether_an_upload_is_still_there_is_never_guessed() {
    // What the storage has can't be listed. Or the upload was rewritten, and
    // what is in it now can't be read.
    for (broken, upload) in [("snapshots", 'c'), ("cat", 'd')] {
        let mut case = Case::new();
        case.erased(ORIGINAL);
        case.uploaded(Some((upload, OLD)), false, false);
        case.backed_up();
        case.storage.broken = broken;
        case.run();
        assert_eq!(case.outcome(), None, "{broken}");
        assert_eq!(case.waits().as_deref(), Some("offline"), "{broken}");
    }
}

#[test]
fn erasing_a_whole_recording_takes_every_upload_of_it() {
    for came_back in [false, true] {
        let mut case = Case::new();
        case.uploaded(Some(('c', OLD)), true, came_back);
        case.backed_up();
        case.run();
        let requests = case.requests();
        assert!(requests.iter().any(|asked| takes(asked, 'c', STAGED)));
        assert_eq!(case.outcome().as_deref(), Some("BackupErase"));
    }
}

/// An item whose record can't be read is still in the trash, and its backup may
/// be all that can bring it back. So an erase of something else leaves its copy
/// there, goes on, and doesn't say that everything went.
#[test]
fn an_unread_item_in_the_trash_keeps_its_copy_and_holds_nothing_up() {
    const ITEM: &str = "20261110T000000000Z-0000abcd";
    const OTHER: &str = "chronicle/20261101/macbook/091000_300/audio.m4a";
    const NAMED: &str = "chronicle/20261101/macbook/090000_300/audio [1].m4a";
    let mut wrong = Vec::new();
    for (name, item, record, files, held, stays, wanted) in [
        (
            "a record cut short",
            ITEM,
            true,
            true,
            Some(ORIGINAL),
            true,
            "BackupErasePartly",
        ),
        (
            "no record",
            ITEM,
            false,
            true,
            Some(ORIGINAL),
            true,
            "BackupErasePartly",
        ),
        (
            "only a record",
            ITEM,
            true,
            false,
            Some(ORIGINAL),
            true,
            "BackupErasePartly",
        ),
        (
            "a name with a pattern in it",
            ITEM,
            true,
            true,
            Some(NAMED),
            true,
            "BackupErasePartly",
        ),
        (
            "of another recording",
            ITEM,
            true,
            true,
            Some(OTHER),
            true,
            "BackupEraseShared",
        ),
        ("in no backup", ITEM, true, true, None, true, "BackupErase"),
        (
            "a folder with nothing in it",
            ITEM,
            false,
            false,
            Some(ORIGINAL),
            false,
            "BackupErase",
        ),
        (
            "the erased item itself",
            "t1",
            true,
            true,
            Some(ORIGINAL),
            false,
            "BackupErase",
        ),
    ] {
        let mut case = Case::new();
        if held == Some(NAMED) {
            case.erased(NAMED);
        }
        let folder = format!(".trash/{item}");
        fs::create_dir_all(case.journal().join(&folder)).unwrap();
        if record {
            case.write(&format!("{folder}/item.json"), "{ cut");
        }
        let copy = format!("{folder}/files/{}", held.unwrap_or(ORIGINAL));
        if files {
            case.write(&copy, SOUND);
        }
        // The backup has it from before it was deleted too, where it was.
        let before = held.filter(|_| held != Some(OTHER)).unwrap_or(ORIGINAL);
        case.also_at(before);
        if held.is_some() {
            case.also_at(&copy);
        }
        case.run();
        let got = (
            case.asked_for(before),
            held.is_some() && !case.asked_for(&copy),
            case.outcome(),
            case.waits(),
        );
        let want = (true, held.is_some() && stays, Some(wanted.to_owned()), None);
        if got != want {
            wrong.push(format!("{name}: {got:?}"));
        }
        let why = (wanted == "BackupErasePartly").then(|| "unnamed_archive".to_owned());
        assert_eq!(status(&case.journal()).reason, why, "{name}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A name can have characters in it that a search gives a meaning. Another file
/// that it finds that way isn't what was erased.
#[test]
fn a_copy_of_another_name_in_an_unread_item_is_not_of_what_was_erased() {
    const ITEM: &str = ".trash/20261110T000000000Z-0000abcd";
    const ERASED: &str = "chronicle/20261101/macbook/090000_300/audio [1].m4a";
    const ALIKE: &str = "chronicle/20261101/macbook/090000_300/audio (1).m4a";
    let mut case = Case::new();
    case.erased(ERASED);
    case.write(&format!("{ITEM}/item.json"), "{ cut");
    case.also_at(ERASED);
    case.also_at(&format!("{ITEM}/files/{ALIKE}"));
    case.run();
    assert_eq!(case.outcome().as_deref(), Some("BackupEraseShared"));
    assert_eq!(status(&case.journal()).reason, None);
}

/// An import can be made of thousands of recordings, and each is looked for.
#[test]
fn an_erase_of_many_paths_is_looked_for_whole() {
    const ITEM: &str = ".trash/20261110T000000000Z-0000abcd";
    let mut case = Case::new();
    let paths: Vec<String> = (0..1_000).map(|n| format!("{PATH}_{n:03}")).collect();
    let file = case.journal().join(backup_erase::DIR).join("t1.json");
    let mut entry: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    entry["paths"] = json!(paths);
    fs::write(file, entry.to_string()).unwrap();
    case.write(&format!("{ITEM}/item.json"), "{ cut");
    case.also_at(&format!("{ITEM}/files/{}/audio.m4a", paths[999]));
    case.run();
    assert_eq!(case.outcome().as_deref(), Some("BackupErasePartly"));
}

/// Whether a backup has the erased thing in an unread item is never guessed,
/// and a trash that can't be listed is never an empty one.
#[test]
fn what_the_trash_and_the_backups_still_have_is_never_guessed() {
    const RECORD: &str = ".trash/20261110T000000000Z-0000abcd/item.json";
    let mut case = Case::new();
    case.write(RECORD, "{ cut");
    case.also_at(ORIGINAL);
    case.storage.broken = "find";
    case.run();
    assert_eq!(case.waits().as_deref(), Some("offline"));

    let case = Case::new();
    case.write(".trash", "");
    case.run();
    assert!(case.requests().is_empty(), "the helper wasn't asked");
    assert_eq!(status(&case.journal()).state, "waiting");
    assert_eq!(backup_erase::pending(&case.journal()).0.len(), 1);
}

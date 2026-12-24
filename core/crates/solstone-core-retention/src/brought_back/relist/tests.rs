// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Value, json};
use solstone_core_format::segment::STAGED_REMOVAL_PREFIX;
use solstone_core_journal_io::media::{digest_reader, with_shared_storage};
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_removals::{Action, Page, RECORD_DIR, SCHEMA, Surface};
use solstone_core_trash::TRASH_DIR;

use super::*;
use crate::archive_catalog::{LegacyRestoreBinding, LegacyRestoreFileBinding};
use crate::archive_proof::{OffloadOffer, OffloadProof};
use crate::marks::{Mark, MarkId, MarkState, Proposal, Register, RemovalClass};
use crate::receipt::Target;

type Reading<'a> = &'a dyn Fn(&Journal);
type Change<'a> = &'a dyn Fn(&mut Journal);

const DAY: &str = "20261009";
const MARKS: &str = "health/retention-marks.json";
const NEXT_DAY: &str = "20261010";
const FOLDER: &str = "chronicle/20261009/camera/120000_60_suffix";
const AUDIO: (&str, &[u8]) = ("a.flac", b"the original recording");
const SCREEN: (&str, &[u8]) = ("screen.webm", b"the screen");
const FACE: (&str, &[u8]) = ("face.webm", b"a face");

/// When the backup began, in Unix seconds, and what happened around it.
const BEGAN: u64 = 1_792_000_000;
const UPLOADED: u64 = BEGAN - 1_000_000;
const BACK: u64 = BEGAN + 60;

/// Whether the record is as releases through 2.0.41 wrote it.
const BOTH: [bool; 2] = [false, true];

fn snapshot(upload: char) -> String {
    upload.to_string().repeat(64)
}

/// An upload's line. `upload` is the digit its snapshot's id is made of.
fn uploaded(older: bool, day: &str, upload: char, files: &[(&str, &[u8])], time: u64) -> Value {
    let files: Vec<Value> = files
        .iter()
        .map(|(name, contents)| {
            let digest = digest_reader(&mut &contents[..]).unwrap();
            let mut file = json!({"name": name, "bytes": digest.size, "sha256": digest.sha256});
            if !older {
                file["witness_id"] = json!(format!("{day}-{upload}-{name}"));
                file["archive_path"] = json!(format!("/stage/{name}"));
                file["processing"] = json!({"record": null, "has_analysis_row": true});
            }
            file
        })
        .collect();
    let mut line = json!({
        "time": time, "day": day, "stream": "camera", "segment": "120000_60", "files": files,
    });
    if older {
        line["event_kind"] = json!("offload");
        line["snapshot_id"] = json!(snapshot(upload)[..8]);
    } else {
        line["event_kind"] = json!("offload_archive_v2");
        line["schema_version"] = json!(2);
        line["segment_dir"] = json!("120000_60_suffix");
        line["layout"] = json!("named");
        line["journal_id"] = json!("native-root-v1:unix:0000000000000001:0000000000000063");
        line["manifest_id"] = json!(format!("{day}-{upload}"));
        line["repository_id"] = json!(snapshot('c'));
        line["snapshot_id"] = json!(snapshot(upload));
    }
    line
}

/// The line that says an upload's files came back. An older one says so of
/// everything the recording had in the backup.
fn back(older: bool, day: &str, upload: char, names: &[&str], time: u64) -> Value {
    let mut line = json!({
        "time": time, "day": day, "stream": "camera", "segment": "120000_60",
    });
    if older {
        line["event_kind"] = json!("restore");
    } else {
        line["event_kind"] = json!("offload_restore_v2");
        line["schema_version"] = json!(2);
        line["operation_id"] = json!(format!("{day}-{upload}-{time}"));
        line["files"] = names
            .iter()
            .map(|name| {
                json!({
                    "witness_id": format!("{day}-{upload}-{name}"), "name": name,
                    "disposition": "published",
                })
            })
            .collect();
    }
    line
}

fn target() -> Target {
    Target {
        day: DAY.into(),
        stream: "camera".into(),
        dir: "120000_60_suffix".into(),
    }
}

struct Journal {
    _temp: tempfile::TempDir,
    root: Arc<JournalRoot>,
    backup: CopiedBackup,
}

impl Journal {
    /// A journal just restored, with one recording that has none of its originals.
    fn new(lines: &[Value]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let journal = Self {
            root: Arc::new(JournalRoot::open(temp.path()).unwrap()),
            _temp: temp,
            backup: CopiedBackup {
                began: seconds(BEGAN),
                listed: ['a', 'b'].map(snapshot).into(),
            },
        };
        journal.write(&format!("{FOLDER}/notes.jsonl"), b"{}\n");
        journal.record(DAY, lines);
        journal
    }

    /// `AUDIO` was uploaded long ago, and came back while the backup ran.
    fn overtaken(older: bool) -> Self {
        Self::new(&[
            uploaded(older, DAY, 'a', &[AUDIO], UPLOADED),
            back(older, DAY, 'a', &[AUDIO.0], BACK),
        ])
    }

    fn path(&self, relative: &str) -> std::path::PathBuf {
        self.root.canonical_path().join(relative)
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn record(&self, day: &str, lines: &[Value]) {
        let lines: String = lines.iter().map(|line| format!("{line}\n")).collect();
        self.write(&format!("{RECORD}/{day}.jsonl"), lines.as_bytes());
    }

    /// An offer to let go of the files here that one upload covers.
    fn offer(&self, upload: char, files: &[(&str, &[u8])]) {
        let line = uploaded(false, DAY, upload, files, UPLOADED);
        let field = |name: &str| line[name].as_str().unwrap().to_owned();
        let proof = OffloadProof {
            journal_id: field("journal_id"),
            manifest_id: field("manifest_id"),
            target: target(),
            layout: SegmentLayout::Named,
            repository_id: field("repository_id"),
            snapshot_id: field("snapshot_id"),
            files: serde_json::from_value(line["files"].clone()).unwrap(),
        };
        let names: Vec<String> = files.iter().map(|(name, _)| (*name).into()).collect();
        let class = RemovalClass::OffloadRawRelease;
        let mark = Mark {
            id: MarkId::derive(class, &target(), &names),
            class,
            target: target(),
            marked_at: "2026-10-09T12:00:00Z".into(),
            proposal: Proposal {
                bytes: proof.bytes().unwrap(),
                reason: format!("restic-snapshot:{}", proof.snapshot_id),
                names,
            },
            state: MarkState::Marked,
            offload: Some(OffloadOffer::new(proof).unwrap()),
        };
        let mut register = Register::empty();
        register.version = 2;
        register.marks.insert(mark.id.clone(), mark);
        self.write(MARKS, &serde_json::to_vec(&register).unwrap());
    }

    /// The names of the files here that are offered to be let go of.
    fn offered(&self) -> Vec<String> {
        let marks: Register = serde_json::from_slice(&fs::read(self.path(MARKS)).unwrap()).unwrap();
        let marks = marks.marks.into_values();
        marks.flat_map(|mark| mark.proposal.names).collect()
    }

    /// When a day's record was last written to.
    fn written(&self, day: &str, at: u64) {
        let file = self.path(&format!("{RECORD}/{day}.jsonl"));
        let file = fs::File::options().write(true).open(file).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(at))
            .unwrap();
    }

    fn recorded(&self, day: &str) -> Vec<u8> {
        fs::read(self.path(&format!("{RECORD}/{day}.jsonl"))).unwrap()
    }

    fn list_again(&self) -> io::Result<usize> {
        self.look_again().map(|found| found.listed)
    }

    fn look_again(&self) -> io::Result<ListedAgain> {
        let activity = ActivityLease::try_acquire(Arc::clone(&self.root)).unwrap();
        list_again(&activity, &self.backup)
    }

    /// The names of what the record lists as in the backup.
    fn listed(&self, day: &str) -> Vec<String> {
        let day = fold_lines(day, &self.recorded(day));
        assert!(!day.degraded());
        let active = day.segments.iter().flat_map(|segment| &segment.active);
        let mut names: Vec<_> = active.map(|copy| copy.file.name.clone()).collect();
        names.sort();
        names
    }

    fn note(&self, event: &str, class: &str, ts: Option<u64>) {
        let mut note =
            json!({"tract": "retention", "event": event, "name": AUDIO.0, "class": class});
        if let Some(ts) = ts {
            note["ts"] = json!(ts);
        }
        self.write(
            &format!("{FOLDER}/events.jsonl"),
            format!("{note}\n").as_bytes(),
        );
    }

    fn removal(&self, event: Removal, action: Action, unit: Unit, at: u64) {
        let at = jiff::Timestamp::from_second(seconds(at)).unwrap();
        let entry = Entry {
            schema: SCHEMA,
            id: "20261009T000000Z-00000001-0000".into(),
            operation: "20261009T000000Z-00000001".into(),
            event,
            at: format!("{at:.3}"),
            action,
            surface: Surface::Web {
                page: Page::Transcripts,
            },
            unit,
            stretch: None,
        };
        self.write(
            &format!("{RECORD_DIR}/{}.json", entry.id),
            &serde_json::to_vec(&entry).unwrap(),
        );
    }

    fn trash(&self, state: &str, path: &str) {
        let item = json!({
            "schema": 1, "id": "item", "state": state, "unit": recording_unit("120000_60_suffix"),
            "action": "segment_delete", "surface": "web", "page": "transcripts",
            "trashed_at": "2026-10-09T00:00:00.000Z", "erase_at": "2026-11-09T00:00:00.000Z",
            "paths": [path], "bytes": 1,
        });
        self.write(
            &format!("{TRASH_DIR}/item/item.json"),
            item.to_string().as_bytes(),
        );
    }
}

fn recording_unit(segment: &str) -> Unit {
    Unit::Segment {
        day: DAY.into(),
        stream: "camera".into(),
        segment: segment.into(),
    }
}

fn elsewhere(day: &str, stream: &str) -> Unit {
    Unit::Segment {
        day: day.into(),
        stream: stream.into(),
        segment: "120000_60_suffix".into(),
    }
}

fn original_unit(file: &str) -> Unit {
    Unit::Original {
        day: DAY.into(),
        stream: "camera".into(),
        segment: "120000_60_suffix".into(),
        file: file.into(),
    }
}

fn import_unit(source: &str) -> Unit {
    Unit::Import {
        source: source.into(),
        id: "20261009_120000".into(),
    }
}

/// After `change`, the file is still listed as in the backup again.
#[track_caller]
fn offered(case: &str, older: bool, change: impl FnOnce(&mut Journal)) {
    let mut journal = Journal::overtaken(older);
    change(&mut journal);
    assert_eq!(journal.list_again().unwrap(), 1, "{case}, older: {older}");
    assert_eq!(journal.listed(DAY), [AUDIO.0], "{case}, older: {older}");
}

/// After `change`, it isn't, and the record is as it was.
#[track_caller]
fn left_out(case: &str, older: bool, change: impl FnOnce(&mut Journal)) {
    let mut journal = Journal::overtaken(older);
    change(&mut journal);
    let before = journal.recorded(DAY);
    assert_eq!(journal.list_again().unwrap(), 0, "{case}, older: {older}");
    assert_eq!(journal.recorded(DAY), before, "{case}, older: {older}");
}

#[test]
fn a_file_that_came_back_while_the_backup_ran_is_in_the_backup_again() {
    for older in BOTH {
        let journal = Journal::overtaken(older);
        let before = journal.recorded(DAY);
        assert!(journal.listed(DAY).is_empty());
        assert!(some_may_be_missing(&journal.root));

        assert_eq!(journal.list_again().unwrap(), 1);
        let after = journal.recorded(DAY);
        assert!(after.starts_with(&before));
        let day = fold_lines(DAY, &after);
        assert!(!day.degraded());
        let segment = &day.segments[0];
        let ([first, second], [now]) = (&segment.history[..], &segment.active[..]) else {
            panic!("{segment:?}");
        };
        assert_eq!(now, &second.files[0]);
        // The same stored copy, under ids of its own.
        let was = &first.files[0];
        assert_ne!(first.manifest_id, second.manifest_id);
        assert_ne!(was.witness_id, now.witness_id);
        let mut same = now.clone();
        same.manifest_id.clone_from(&was.manifest_id);
        same.witness_id.clone_from(&was.witness_id);
        assert_eq!(&same, was);

        assert!(!some_may_be_missing(&journal.root));
        assert_eq!(journal.list_again().unwrap(), 0);
        assert_eq!(journal.recorded(DAY), after);
    }
}

#[test]
fn only_the_files_that_are_missing_are_listed() {
    for older in BOTH {
        let files = [AUDIO, FACE, SCREEN];
        let journal = Journal::new(&[
            uploaded(older, DAY, 'a', &files, UPLOADED),
            back(older, DAY, 'a', &files.map(|file| file.0), BACK),
        ]);
        journal.write(&format!("{FOLDER}/{}", SCREEN.0), SCREEN.1);
        assert_eq!(journal.list_again().unwrap(), 2);
        assert_eq!(journal.listed(DAY), [AUDIO.0, FACE.0]);
        assert_eq!(journal.recorded(DAY).split(|b| *b == b'\n').count(), 4);
    }
}

#[test]
fn a_file_that_is_here_again_is_not_listed() {
    for older in BOTH {
        left_out("the same file", older, |journal| {
            journal.write(&format!("{FOLDER}/{}", AUDIO.0), AUDIO.1);
        });
        // Bringing back never replaces a file.
        left_out("another file with its name", older, |journal| {
            journal.write(&format!("{FOLDER}/{}", AUDIO.0), b"something else");
        });
        left_out("a folder with its name", older, |journal| {
            journal.write(&format!("{FOLDER}/{}/file", AUDIO.0), b"");
        });
        #[cfg(unix)]
        left_out("a link with its name", older, |journal| {
            let link = journal.path(&format!("{FOLDER}/{}", AUDIO.0));
            std::os::unix::fs::symlink("nowhere", link).unwrap();
        });
    }
}

#[test]
fn a_day_that_cant_be_read_whole_stops_only_itself() {
    let next = |journal: &Journal| {
        journal.record(
            NEXT_DAY,
            &[
                uploaded(false, NEXT_DAY, 'b', &[AUDIO], UPLOADED),
                back(false, NEXT_DAY, 'b', &[AUDIO.0], BACK),
            ],
        );
        let folder = FOLDER.replace(DAY, NEXT_DAY);
        journal.write(&format!("{folder}/notes.jsonl"), b"{}\n");
    };
    let cut = |journal: &Journal| {
        journal.write(&format!("{RECORD}/{DAY}.wedged-1792000000-cut.txt"), b"{");
    };
    let unfinished = |journal: &Journal| {
        let mut record = journal.recorded(DAY);
        record.extend(b"{\"event_kind\":");
        journal.write(&format!("{RECORD}/{DAY}.jsonl"), &record);
    };
    let unreadable = |journal: &Journal| {
        let mut record = journal.recorded(DAY);
        record.extend(b"{\"event_kind\":\"offload\"}\n");
        journal.write(&format!("{RECORD}/{DAY}.jsonl"), &record);
    };
    let changes: [(Reading, Option<usize>); 3] =
        [(&cut, Some(1)), (&unfinished, None), (&unreadable, None)];
    for (change, files) in changes {
        let journal = Journal::overtaken(false);
        next(&journal);
        change(&journal);
        let before = journal.recorded(DAY);
        assert!(some_may_be_missing(&journal.root));
        let found = journal.look_again().unwrap();
        assert_eq!(found.listed, 1);
        let [untold] = &found.untold[..] else {
            panic!("{:?}", found.untold);
        };
        assert_eq!((&*untold.day, untold.files), (DAY, files));
        assert_eq!(journal.recorded(DAY), before);
        assert_eq!(journal.listed(NEXT_DAY), [AUDIO.0]);
    }
    // What a restore sets aside goes in the same folder, and says nothing of it.
    offered("a leftover set aside", false, |journal| {
        let kept = format!("{RECORD}/{DAY}.camera.tmp-offload-1.wedged-1792000000");
        journal.write(&format!("{kept}/payload"), b"");
    });
}

#[test]
fn only_what_came_back_after_the_backup_began_is_listed() {
    let days = 5 * 24 * 60 * 60;
    for older in BOTH {
        // The time in the record is when the run began.
        for (began, written_at, listed) in [
            (BACK, 1, true),
            (BACK + days, BACK + days, true),
            (BACK + 1, BACK, false),
        ] {
            let change = |journal: &mut Journal| {
                journal.backup.began = seconds(began);
                journal.written(DAY, written_at);
            };
            let case = format!("began {began}, written {written_at}");
            if listed {
                offered(&case, older, change);
            } else {
                left_out(&case, older, change);
            }
        }
    }
    // Of a day written to since, only the run that wrote last was still going.
    let since = |last: Option<Value>| {
        let mut lines = vec![
            uploaded(false, DAY, 'a', &[AUDIO, FACE], UPLOADED),
            uploaded(false, DAY, 'b', &[SCREEN], UPLOADED),
            back(false, DAY, 'a', &[AUDIO.0], BACK),
            back(false, DAY, 'b', &[SCREEN.0], BACK + 5),
        ];
        lines.extend(last);
        let mut journal = Journal::new(&lines);
        journal.backup.began = seconds(BACK + 7);
        journal.written(DAY, BACK + 9);
        journal
    };
    let journal = since(None);
    assert_eq!(journal.list_again().unwrap(), 1);
    assert_eq!(journal.listed(DAY), [FACE.0, SCREEN.0]);
    // An upload that wrote last says nothing of when a run went on, whether it
    // took a copy's place or not. A run that began after the backup needs no such
    // sign.
    for file in [
        (FACE.0, &b"another face"[..]),
        SCREEN,
        ("more.flac", b"more"),
    ] {
        let mut journal = since(Some(uploaded(false, DAY, 'd', &[file], BACK + 9)));
        assert_eq!(journal.list_again().unwrap(), 0, "{}", file.0);
        journal.backup.began = seconds(BACK + 5);
        let listed = usize::from(file.0 != SCREEN.0);
        assert_eq!(journal.list_again().unwrap(), listed, "{}", file.0);
    }
}

/// The backup can hold an offer that was withdrawn while it ran. Bringing a file
/// back goes by the offer that names it, and that one names the older line.
#[test]
fn a_file_listed_again_is_in_no_offer() {
    let files = [AUDIO, SCREEN];
    let journal = Journal::new(&[
        uploaded(false, DAY, 'a', &files, UPLOADED),
        back(false, DAY, 'a', &[AUDIO.0], BACK),
    ]);
    journal.offer('a', &files);
    assert_eq!(journal.offered(), [AUDIO.0, SCREEN.0]);
    assert_eq!(journal.list_again().unwrap(), 1);
    assert_eq!(journal.listed(DAY), [AUDIO.0, SCREEN.0]);
    assert_eq!(journal.offered(), [SCREEN.0]);
}

#[test]
fn a_file_whose_offer_cant_be_withdrawn_is_left_out() {
    left_out("damaged offers", false, |journal| {
        journal.offer('a', &[AUDIO]);
        journal.write(MARKS, b"{");
    });
    offered("another file's offer", false, |journal| {
        journal.offer('b', &[SCREEN]);
    });
}

/// An older upload that this version brings back leaves two lines, neither of
/// which an older version wrote.
#[test]
fn an_older_upload_a_newer_version_brought_back_is_listed() {
    let upload = uploaded(true, DAY, 'a', &[AUDIO], UPLOADED);
    let record = fold_lines(DAY, format!("{upload}\n").as_bytes());
    let manifest = record.segments[0].history[0].clone();
    let file = &manifest.files[0];
    let mut binding = LegacyRestoreBinding {
        adoption_id: snapshot('e'),
        revision: String::new(),
        files: vec![LegacyRestoreFileBinding {
            witness_id: file.witness_id.clone(),
            name: file.file.name.clone(),
            bytes: file.file.bytes,
            sha256: file.file.sha256.clone(),
            archive_path: format!("/stage/{}", AUDIO.0),
        }],
        legacy_manifest: manifest.clone(),
        target: target(),
        layout: SegmentLayout::Named,
        repository_id: snapshot('c'),
        snapshot_id: snapshot('a'),
    };
    binding.revision = binding.canonical_revision().unwrap();
    let line = |kind: &str| {
        json!({
            "event_kind": kind, "schema_version": 1, "time": BACK,
            "day": DAY, "stream": "camera", "segment": "120000_60",
        })
    };
    let mut adopted = line("offload_restore_binding_v1");
    adopted["binding"] = json!(binding);
    let mut came_back = line("offload_legacy_restore_v1");
    came_back["segment_dir"] = json!(binding.target.dir);
    came_back["layout"] = json!(binding.layout);
    came_back["adoption_id"] = json!(binding.adoption_id);
    came_back["operation_id"] = json!("came-back");
    came_back["files"] = json!([{
        "witness_id": binding.files[0].witness_id, "name": AUDIO.0, "disposition": "published",
    }]);

    // The run began after the backup, and before it.
    for began in [BEGAN, BACK + 5] {
        let mut journal = Journal::new(&[upload.clone(), adopted.clone(), came_back.clone()]);
        journal.backup.began = seconds(began);
        journal.written(DAY, BACK + 9);
        assert!(journal.listed(DAY).is_empty());
        assert_eq!(journal.list_again().unwrap(), 1, "{began}");
        assert_eq!(journal.listed(DAY), [AUDIO.0]);
        assert_eq!(journal.list_again().unwrap(), 0);
    }
}

#[test]
fn only_an_upload_the_storage_still_lists_is_listed() {
    for older in BOTH {
        left_out("forgotten", older, |journal| {
            journal.backup.listed.remove(&snapshot('a'));
        });
        left_out("nothing listed", older, |journal| {
            journal.backup.listed.clear();
        });
    }
    // An older record gives the first characters of an id, which may fit two.
    let twin = format!("{}{}", &snapshot('a')[..8], &snapshot('b')[8..]);
    offered("the whole id", false, |journal| {
        journal.backup.listed.insert(twin.clone());
    });
    left_out("either of two", true, |journal| {
        journal.backup.listed.insert(twin.clone());
    });
}

#[test]
fn a_copy_another_upload_took_over_from_is_not_listed() {
    let newer: (&str, &[u8]) = (AUDIO.0, b"recorded again, and longer");
    let journal = Journal::new(&[
        uploaded(false, DAY, 'a', &[AUDIO], UPLOADED),
        back(false, DAY, 'a', &[AUDIO.0], BACK),
        uploaded(false, DAY, 'b', &[newer], BACK + 1),
    ]);
    let before = journal.recorded(DAY);
    assert_eq!(journal.list_again().unwrap(), 0);
    assert_eq!(journal.recorded(DAY), before);

    // Both came back. The last one uploaded was here last, unless they left the
    // list in the same second.
    for (last, back_at, listed) in [
        (newer, BACK + 1, 1),
        (newer, BACK, 0),
        // The same file again is no other version.
        (AUDIO, BACK, 1),
    ] {
        let journal = Journal::new(&[
            uploaded(false, DAY, 'a', &[AUDIO], UPLOADED),
            uploaded(false, DAY, 'b', &[last], BACK),
            back(false, DAY, 'b', &[AUDIO.0], back_at),
        ]);
        assert_eq!(journal.list_again().unwrap(), listed, "{back_at}");
        if listed == 1 {
            let day = fold_lines(DAY, &journal.recorded(DAY));
            assert_eq!(day.segments[0].active[0].snapshot_id, snapshot('b'));
        }
    }
}

#[test]
fn a_copy_whose_recording_isnt_plainly_here_is_not_listed() {
    for older in BOTH {
        left_out("no recording", older, |journal| {
            fs::remove_dir_all(journal.path(FOLDER)).unwrap();
        });
        left_out("a deleted one", older, |journal| {
            journal.write(&format!("{FOLDER}/tombstone.json"), b"{}");
        });
        left_out("one half deleted", older, |journal| {
            let (day, name) = FOLDER.rsplit_once('/').unwrap();
            fs::create_dir(journal.path(&format!("{day}/{STAGED_REMOVAL_PREFIX}{name}"))).unwrap();
        });
        left_out("a file in its place", older, |journal| {
            fs::remove_dir_all(journal.path(FOLDER)).unwrap();
            journal.write(FOLDER, b"");
        });
    }
    // An older line doesn't say which of a recording's two folders it means.
    let again = |journal: &mut Journal| {
        let folder = FOLDER.replace("suffix", "again");
        journal.write(&format!("{folder}/notes.jsonl"), b"{}\n");
    };
    offered("another folder beside it", false, again);
    left_out("either of two folders", true, again);
}

#[test]
fn what_the_recordings_notes_say_was_removed_is_not_listed() {
    let deleted = "original_deleted";
    for older in BOTH {
        for class in [
            "owner_raw_release",
            "owner_voice_raw_release",
            "policy_raw_release",
            "import_raw_release",
        ] {
            left_out(class, older, |journal| {
                journal.note(deleted, class, Some((BACK + 5) * 1000));
            });
            left_out("in the same second", older, |journal| {
                journal.note(deleted, class, Some(BACK * 1000));
            });
            left_out("without a time", older, |journal| {
                journal.note(deleted, class, None);
            });
            offered("before it came back", older, |journal| {
                journal.note(deleted, class, Some(BACK * 1000 - 1));
            });
        }
        offered("by offload", older, |journal| {
            journal.note(deleted, "offload_raw_release", Some(BACK * 1000));
        });
        left_out("in a way nobody knows", older, |journal| {
            journal.note(deleted, "another_release", Some(1));
        });
        left_out("a line that can't be read", older, |journal| {
            journal.write(&format!("{FOLDER}/events.jsonl"), b"{\"tract\":\n");
        });
        left_out("notes that can't be read", older, |journal| {
            journal.write(&format!("{FOLDER}/events.jsonl/file"), b"");
        });
    }
}

#[test]
fn what_the_trash_claims_is_not_listed() {
    let file = format!("{FOLDER}/{}", AUDIO.0);
    for older in BOTH {
        for state in ["trashed", "detaching", "attaching", "erasing"] {
            left_out(state, older, |journal| journal.trash(state, &file));
            left_out(state, older, |journal| journal.trash(state, FOLDER));
        }
        offered("another file", older, |journal| {
            journal.trash("trashed", &format!("{FOLDER}/{}", SCREEN.0));
        });
        left_out("a trash that can't be read", older, |journal| {
            journal.write(&format!("{TRASH_DIR}/item/item.json"), b"{");
        });
    }
}

#[test]
fn what_the_deletion_record_names_is_not_listed() {
    let segment = "120000_60_suffix";
    for older in BOTH {
        for unit in [
            original_unit(AUDIO.0),
            Unit::Originals {
                day: DAY.into(),
                stream: "camera".into(),
                segment: segment.into(),
                files: vec![SCREEN.0.into(), AUDIO.0.into()],
            },
            recording_unit(segment),
            import_unit("audio"),
        ] {
            for event in [Removal::Trashed, Removal::Erased, Removal::Removed] {
                let after = |at| {
                    let unit = unit.clone();
                    move |journal: &mut Journal| {
                        journal.removal(event, Action::SegmentDelete, unit, at);
                    }
                };
                left_out("after it came back", older, after(BACK + 5));
                left_out("in the same second", older, after(BACK));
                offered("before it came back", older, after(BACK - 1));
            }
        }
        for (case, unit) in [
            ("another file", original_unit(SCREEN.0)),
            ("another recording", recording_unit("130000_60")),
            ("another folder", recording_unit("120000_60")),
            ("another day", elsewhere(NEXT_DAY, "camera")),
            ("another stream", elsewhere(DAY, "microphone")),
            ("a merged ZIP", import_unit(MERGED_ZIP)),
        ] {
            offered(case, older, |journal| {
                journal.removal(Removal::Erased, Action::SegmentDelete, unit, BACK + 5);
            });
        }
        offered("recovered", older, |journal| {
            let unit = original_unit(AUDIO.0);
            journal.removal(Removal::Recovered, Action::Recover, unit, BACK + 5);
        });
        offered("what a recover replaced", older, |journal| {
            let unit = original_unit(AUDIO.0);
            journal.removal(Removal::Erased, Action::Recover, unit, BACK + 5);
        });
        left_out("at a time that can't be read", older, |journal| {
            let unit = original_unit(AUDIO.0);
            journal.removal(Removal::Erased, Action::SegmentDelete, unit, BACK - 1);
            let entry = format!("{RECORD_DIR}/20261009T000000Z-00000001-0000.json");
            let mut read: Value =
                serde_json::from_slice(&fs::read(journal.path(&entry)).unwrap()).unwrap();
            read["at"] = json!("yesterday");
            journal.write(&entry, read.to_string().as_bytes());
        });
        left_out("a record that can't be read", older, |journal| {
            journal.write(
                &format!("{RECORD_DIR}/20261009T000000Z-00000001-0000.json"),
                b"{",
            );
        });
    }
}

/// The entry says when the run did it. A run that comes late takes the file out
/// of an upload made after the erase too.
#[test]
fn what_was_erased_from_the_backups_since_its_upload_is_not_listed() {
    for older in BOTH {
        for action in [
            Action::BackupErase,
            Action::BackupEraseShared,
            Action::BackupEraseStays,
            Action::BackupErasePartly,
        ] {
            let run = |at| {
                move |journal: &mut Journal| {
                    let unit = original_unit(AUDIO.0);
                    journal.removal(Removal::Removed, action, unit, at);
                }
            };
            left_out("since the upload", older, run(UPLOADED + 5));
            left_out("in the same second", older, run(UPLOADED));
            offered("before the upload", older, run(UPLOADED - 1));
        }
        // It doesn't name its recordings, and may be about any since long ago.
        offered("an import's", older, |journal| {
            let (action, unit) = (Action::BackupErase, import_unit("audio"));
            journal.removal(Removal::Removed, action, unit, UPLOADED + 5);
        });
    }
}

#[test]
fn storage_others_can_write_to_is_left_alone() {
    let journal = Journal::overtaken(false);
    let before = journal.recorded(DAY);
    assert!(with_shared_storage(|| journal.list_again()).is_err());
    assert_eq!(journal.recorded(DAY), before);
}

#[cfg(unix)]
#[test]
fn a_record_that_cant_be_written_stays_as_it_was() {
    use std::os::unix::fs::PermissionsExt;

    let journal = Journal::overtaken(false);
    let before = journal.recorded(DAY);
    let folder = journal.path(RECORD);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
    let listed = journal.list_again();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(listed.unwrap(), 0);
    assert_eq!(journal.recorded(DAY), before);
}

/// What nothing decides is counted, by day and without a name. What its owner
/// let go of isn't, whatever else can't be read.
#[test]
fn only_what_cant_be_told_is_said_to_be_untold() {
    let left = |change: &dyn Fn(&mut Journal)| {
        let mut journal = Journal::overtaken(false);
        change(&mut journal);
        let found = journal.look_again().unwrap();
        assert_eq!(found.listed, 0);
        for untold in &found.untold {
            assert_eq!(untold.day, DAY);
            assert!(!untold.why.contains(AUDIO.0));
        }
        found
            .untold
            .iter()
            .map(|untold| untold.files.unwrap())
            .sum::<usize>()
    };
    let file = format!("{FOLDER}/{}", AUDIO.0);
    let forgotten = |journal: &mut Journal| journal.backup.listed.clear();
    let garbled = |journal: &mut Journal| {
        journal.write(
            &format!("{RECORD_DIR}/20261009T000000Z-00000001-0000.json"),
            b"{",
        );
    };
    let untold: [(&str, Change); 8] = [
        ("its notes don't say when", &|journal| {
            journal.note("original_deleted", "owner_raw_release", None);
        }),
        ("the storage forgot its upload", &forgotten),
        ("a line was cut", &|journal| {
            journal.write(&format!("{RECORD}/{DAY}.wedged-1792000000-cut.txt"), b"{");
        }),
        ("another file has its name", &|journal| {
            journal.write(&file, b"another")
        }),
        ("its notes can't be read", &|journal| {
            journal.write(&format!("{FOLDER}/events.jsonl/file"), b"");
        }),
        ("the trash can't be read", &|journal| {
            journal.write(&format!("{TRASH_DIR}/item/item.json"), b"{");
        }),
        ("the deletion record can't be read", &garbled),
        ("an import was removed", &|journal| {
            let import = import_unit("audio");
            journal.removal(Removal::Erased, Action::SegmentDelete, import, BACK + 5);
        }),
    ];
    for (case, change) in untold {
        assert_eq!(left(change), 1, "{case}");
    }
    let known: [(&str, Change); 6] = [
        ("its recording is gone", &|journal| {
            fs::remove_dir_all(journal.path(FOLDER)).unwrap();
        }),
        ("the trash has it", &|journal| {
            journal.trash("trashed", &file)
        }),
        ("its notes say so", &|journal| {
            journal.note(
                "original_deleted",
                "owner_raw_release",
                Some((BACK + 5) * 1000),
            );
        }),
        ("the deletion record says so", &|journal| {
            journal.removal(
                Removal::Erased,
                Action::SegmentDelete,
                original_unit(AUDIO.0),
                BACK + 5,
            );
        }),
        ("it was here before the backup", &|journal| {
            journal.backup.began = seconds(BACK + 1);
            journal.written(DAY, BACK);
        }),
        ("the storage forgot it too", &|journal| {
            forgotten(journal);
            journal.trash("trashed", &file);
        }),
    ];
    for (case, change) in known {
        assert_eq!(left(change), 0, "{case}");
    }
    assert!(
        Journal::overtaken(false)
            .look_again()
            .unwrap()
            .untold
            .is_empty()
    );
}

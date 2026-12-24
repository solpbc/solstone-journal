// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;
use std::time::UNIX_EPOCH;

use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
use solstone_core_journal_io::media::with_shared_storage;
use solstone_core_removals::{Page, RECORD_DIR, Surface};
use solstone_core_trash::TRASH_DIR;

use super::*;
use crate::archive_catalog::codec;
use crate::restore_intent::tests::{fixture, register};
use crate::restore_intent::{RestoreDisposition, RestoreFileV2, proof_file};

const DAY: &str = "20261009";
const STREAM: &str = "camera";
const DIR: &str = "120000_60_suffix";
const KEY: &str = "120000_60";
const NAME: &str = "a.flac";
const ORIGINAL: &[u8] = b"the original recording";
const OTHER: &[u8] = b"something else entirely";
/// When the folder's record was written, in whole milliseconds. Its file time
/// falls later within that millisecond.
const FOLDER_MS: i64 = 1_792_000_000_500;
const REPOSITORY: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const OPERATION: &str = "ffffffffffffffffffffffffffffffff";

thread_local! {
    static STOP_AFTER: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Ends the step after as many leftovers as a test asked for.
pub(super) fn stop_here() {
    STOP_AFTER.with(|left| match left.get() {
        Some(1) => {
            left.set(None);
            panic!("the process ended here");
        }
        Some(more) => left.set(Some(more - 1)),
        None => {}
    });
}

fn digest(bytes: &[u8]) -> MediaDigest {
    digest_reader(&mut &bytes[..]).unwrap()
}

fn segment() -> String {
    format!("chronicle/{DAY}/{STREAM}/{DIR}")
}

fn original() -> String {
    format!("{}/{NAME}", segment())
}

struct Journal {
    _temp: tempfile::TempDir,
    path: PathBuf,
    root: Arc<JournalRoot>,
}

impl Journal {
    /// A journal holding one recording, whose original isn't in it.
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join(segment())).unwrap();
        fs::write(temp.path().join(segment()).join("notes.jsonl"), b"{}\n").unwrap();
        let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
        let path = root.canonical_path().to_owned();
        Self {
            _temp: temp,
            path,
            root,
        }
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.path.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn read(&self, relative: &str) -> Option<Vec<u8>> {
        fs::read(self.path.join(relative)).ok()
    }

    /// The recording left this journal, as a copy that missed it would show.
    fn without_recording(self) -> Self {
        fs::remove_dir_all(self.path.join(segment())).unwrap();
        self
    }

    /// An approval had moved the original into its own folder.
    fn moved_original(&self) -> String {
        self.moved(
            &format!("chronicle/{DAY}/{STREAM}"),
            DIR,
            NAME,
            ORIGINAL,
            ORIGINAL,
        )
    }

    fn moved(
        &self,
        parent: &str,
        source: &str,
        name: &str,
        recorded: &[u8],
        contents: &[u8],
    ) -> String {
        let folder = format!("{parent}/.tmp-offload-{}", "1".repeat(32));
        let record = serde_json::json!({
            "version": 1, "source": source, "name": name, "digest": digest(recorded),
        });
        let path = format!("{folder}/{REMOVAL_RECORD_LEAF}");
        self.write(&path, record.to_string().as_bytes());
        let written = UNIX_EPOCH + Duration::from_micros(FOLDER_MS as u64 * 1000 + 700);
        fs::File::options()
            .write(true)
            .open(self.path.join(&path))
            .unwrap()
            .set_modified(written)
            .unwrap();
        self.write(&format!("{folder}/removal-original"), contents);
        folder
    }

    fn deletion(&self, number: usize, event: Event, action: Action, unit: &Unit, after_ms: i64) {
        let at = jiff::Timestamp::from_millisecond(FOLDER_MS + after_ms).unwrap();
        let entry = Entry {
            schema: solstone_core_removals::SCHEMA,
            id: format!("20261009T000000Z-{number:08}-0000"),
            operation: format!("20261009T000000Z-{number:08}"),
            event,
            at: format!("{at:.3}"),
            action,
            surface: Surface::Web {
                page: Page::Transcripts,
            },
            unit: unit.clone(),
            stretch: None,
        };
        self.write(
            &format!("{RECORD_DIR}/{}.json", entry.id),
            &serde_json::to_vec(&entry).unwrap(),
        );
    }

    fn trash(&self, id: &str, state: &str, unit: &Unit, path: &str, files: &[(&str, &[u8])]) {
        let item = serde_json::json!({
            "schema": 1, "id": id, "state": state, "unit": unit, "action": "segment_delete",
            "surface": "web", "page": "transcripts", "trashed_at": "2026-10-09T00:00:00.000Z",
            "erase_at": "2026-11-09T00:00:00.000Z", "paths": [path], "bytes": 1,
        });
        self.write(
            &format!("{TRASH_DIR}/{id}/item.json"),
            item.to_string().as_bytes(),
        );
        for (file, bytes) in files {
            self.write(&format!("{TRASH_DIR}/{id}/files/{file}"), bytes);
        }
    }

    /// The offload record: one upload of `contents`, then `later`.
    fn uploaded(&self, contents: &[u8], later: &[codec::Event]) {
        let mut witness = fixture(false).witness;
        let recorded = digest(contents);
        witness.file.bytes = recorded.size;
        witness.file.sha256 = recorded.sha256;
        let upload = codec::Event::ArchiveV2 {
            schema_version: 2,
            time: 1,
            day: DAY.into(),
            stream: STREAM.into(),
            segment: KEY.into(),
            segment_dir: DIR.into(),
            layout: witness.layout.unwrap(),
            journal_id: witness.journal_id.clone().unwrap(),
            manifest_id: witness.manifest_id.clone(),
            repository_id: witness.repository_id.clone().unwrap(),
            snapshot_id: witness.snapshot_id.clone(),
            files: vec![proof_file(&witness).unwrap()],
        };
        let lines: String = std::iter::once(&upload)
            .chain(later)
            .map(|event| serde_json::to_string(event).unwrap() + "\n")
            .collect();
        self.write(&format!("health/offload/{DAY}.jsonl"), lines.as_bytes());
    }

    /// The record of a file on its way back, and where it says its download is.
    fn restore_record(&self) -> (String, String) {
        let mut intent = fixture(false);
        let recorded = digest(ORIGINAL);
        intent.witness.file.bytes = recorded.size;
        intent.witness.file.sha256 = recorded.sha256;
        let record = format!("health/offload/restore-intents/{OPERATION}.json");
        self.write(&record, &intent.encode().unwrap());
        let folder = format!("chronicle/{DAY}/{STREAM}/{}", intent.stage.stage_name);
        (record, folder)
    }

    fn settle(&self) -> BTreeMap<String, CarriedOutcome> {
        self.settle_in(&|| Some(REPOSITORY.to_owned()))
    }

    fn settle_in(
        &self,
        repository: &dyn Fn() -> Option<String>,
    ) -> BTreeMap<String, CarriedOutcome> {
        let settled = self.try_settle(repository).unwrap();
        // Whatever happened, the look finds nothing and the restore goes on.
        assert!(
            observe_obligations(&self.root)
                .unwrap()
                .entries()
                .is_empty()
        );
        settled
            .into_iter()
            .map(|left| (slashed(&left.relative).unwrap(), left.outcome))
            .collect()
    }

    fn try_settle(
        &self,
        repository: &dyn Fn() -> Option<String>,
    ) -> io::Result<Vec<CarriedLeftover>> {
        let activity = ActivityLease::try_acquire(Arc::clone(&self.root)).unwrap();
        settle_carried_leftovers(&activity, repository)
    }

    /// Every file holding exactly `bytes`.
    fn copies_of(&self, bytes: &[u8]) -> Vec<String> {
        let mut found = Vec::new();
        let mut folders = vec![self.path.clone()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if fs::read(&path).unwrap() == bytes {
                    found.push(slashed(path.strip_prefix(&self.path).unwrap()).unwrap());
                }
            }
        }
        found.sort();
        found
    }

    /// `leftover` is kept whole under `health/offload`, with `bytes` in it and a
    /// name that says where it was. Returns why.
    fn assert_kept(
        &self,
        outcome: &CarriedOutcome,
        leftover: &str,
        leaf: &str,
        bytes: &[u8],
    ) -> &'static str {
        let CarriedOutcome::SetAside { to, why } = outcome else {
            panic!("{leftover}: {outcome:?}");
        };
        assert!(!why.is_empty());
        let to = slashed(to).unwrap();
        let name = match leftover.strip_prefix("chronicle/") {
            Some(place) => place.replace("/.", ".").replace('/', "."),
            None => leftover.rsplit('/').next().unwrap()[..]
                .trim_start_matches('.')
                .to_owned(),
        };
        assert!(
            to.starts_with(&format!("health/offload/{name}{SET_ASIDE_MARKER}")),
            "{to}"
        );
        assert!(!self.path.join(leftover).exists());
        let kept = if leaf.is_empty() {
            to
        } else {
            format!("{to}/{leaf}")
        };
        assert_eq!(self.read(&kept).as_deref(), Some(bytes), "{kept}");
        why
    }
}

fn recording_unit() -> Unit {
    Unit::Segment {
        day: DAY.into(),
        stream: STREAM.into(),
        segment: DIR.into(),
    }
}

fn original_unit(file: &str) -> Unit {
    Unit::Original {
        day: DAY.into(),
        stream: STREAM.into(),
        segment: DIR.into(),
        file: file.into(),
    }
}

fn originals_unit(files: &[&str]) -> Unit {
    Unit::Originals {
        day: DAY.into(),
        stream: STREAM.into(),
        segment: DIR.into(),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
    }
}

fn brought_back() -> codec::Event {
    codec::Event::RestoreV2 {
        schema_version: 2,
        time: 2,
        day: DAY.into(),
        stream: STREAM.into(),
        segment: KEY.into(),
        operation_id: OPERATION.into(),
        files: vec![RestoreFileV2 {
            witness_id: "witness-a".into(),
            name: NAME.into(),
            disposition: RestoreDisposition::Published,
        }],
    }
}

// --- originals an approval had moved ---------------------------------------

#[test]
fn an_original_goes_back_into_its_recording() {
    let journal = Journal::new();
    let folder = journal.moved_original();
    assert_eq!(journal.settle()[&folder], CarriedOutcome::PutBack);
    assert_eq!(journal.copies_of(ORIGINAL), [original()]);
}

#[test]
fn an_original_already_in_place_loses_only_its_spare_copy() {
    let journal = Journal::new();
    journal.write(&original(), ORIGINAL);
    let folder = journal.moved_original();
    assert_eq!(journal.settle()[&folder], CarriedOutcome::Removed);
    assert_eq!(journal.copies_of(ORIGINAL), [original()]);
}

#[test]
fn an_original_waiting_in_the_trash_loses_only_its_spare_copy() {
    for (unit, path) in [
        (recording_unit(), segment()),
        (originals_unit(&[NAME]), original()),
    ] {
        let journal = Journal::new().without_recording();
        journal.trash("item", "trashed", &unit, &path, &[(&original(), ORIGINAL)]);
        let folder = journal.moved_original();
        assert_eq!(journal.settle()[&folder], CarriedOutcome::Removed);
        assert_eq!(
            journal.copies_of(ORIGINAL),
            [format!("{TRASH_DIR}/item/files/{}", original())]
        );
    }
}

/// A trash item on its way out, back or in isn't somewhere its owner can still
/// get it from.
#[test]
fn a_copy_in_the_trash_counts_only_while_it_waits_there() {
    for state in ["detaching", "attaching", "erasing"] {
        let journal = Journal::new().without_recording();
        journal.trash(
            "item",
            state,
            &recording_unit(),
            &segment(),
            &[(&original(), ORIGINAL)],
        );
        let folder = journal.moved_original();
        journal.assert_kept(
            &journal.settle()[&folder],
            &folder,
            "removal-original",
            ORIGINAL,
        );
    }
}

/// The recording is in the trash without this original: its deletion mark
/// alone, and a trash item that doesn't hold the same contents, remove nothing.
#[test]
fn a_deletion_mark_alone_keeps_the_original() {
    for held in [None, Some(OTHER)] {
        let journal = Journal::new();
        fs::remove_file(journal.path.join(segment()).join("notes.jsonl")).unwrap();
        journal.write(&format!("{}/tombstone.json", segment()), b"{}");
        let file = original();
        let files: Vec<(&str, &[u8])> = held.iter().map(|bytes| (file.as_str(), *bytes)).collect();
        journal.trash("item", "trashed", &recording_unit(), &segment(), &files);
        // Trashed before the folder was even made, and after it.
        journal.deletion(
            1,
            Event::Trashed,
            Action::SegmentDelete,
            &recording_unit(),
            10,
        );
        let folder = journal.moved_original();
        journal.assert_kept(
            &journal.settle()[&folder],
            &folder,
            "removal-original",
            ORIGINAL,
        );
    }
}

#[test]
fn an_original_whose_place_is_taken_or_that_changed_is_kept() {
    let journal = Journal::new();
    journal.write(&original(), OTHER);
    let folder = journal.moved_original();
    let kept = &journal.settle()[&folder];
    let why = journal.assert_kept(kept, &folder, "removal-original", ORIGINAL);
    assert_eq!(why, "its original has no proven place to go");
    // Its record names the recording, and the name says which day and stream.
    let CarriedOutcome::SetAside { to, .. } = kept else {
        panic!("{kept:?}");
    };
    let to = to.file_name().unwrap().to_str().unwrap();
    assert!(
        to.starts_with(&format!("{DAY}.{STREAM}.tmp-offload-")),
        "{to}"
    );
    assert_eq!(journal.read(&original()).unwrap(), OTHER);

    // Not what its record says, so it never takes the recording's name.
    let journal = Journal::new();
    let parent = format!("chronicle/{DAY}/{STREAM}");
    let folder = journal.moved(&parent, DIR, NAME, ORIGINAL, OTHER);
    journal.assert_kept(
        &journal.settle()[&folder],
        &folder,
        "removal-original",
        OTHER,
    );
    assert_eq!(journal.read(&original()), None);
}

struct Case {
    what: &'static str,
    recording: bool,
    deletions: Vec<(Event, Action, Unit, i64)>,
}

impl Case {
    fn settle(&self) -> (Journal, String, CarriedOutcome) {
        let mut journal = Journal::new();
        if !self.recording {
            journal = journal.without_recording();
        }
        for (number, (event, action, unit, after)) in self.deletions.iter().enumerate() {
            journal.deletion(number, *event, *action, unit, *after);
        }
        let folder = journal.moved_original();
        let outcome = journal.settle().remove(&folder).unwrap();
        (journal, folder, outcome)
    }
}

#[test]
fn an_original_erased_since_its_folder_was_made_is_removed() {
    use Action::{EmptyTrash, Erase, OriginalsRelease, RetentionTool, SegmentDelete};
    use Event::{Erased, Removed, Trashed};
    let three = || originals_unit(&["z.flac", NAME, "b.flac"]);
    for case in [
        Case {
            what: "the recording, with no trash",
            recording: false,
            deletions: vec![(Removed, RetentionTool, recording_unit(), 10)],
        },
        Case {
            what: "the recording, through the trash",
            recording: false,
            deletions: vec![
                (Trashed, SegmentDelete, recording_unit(), 10),
                (Erased, Erase, recording_unit(), 20),
            ],
        },
        Case {
            what: "one of several originals, while the recording stays",
            recording: true,
            deletions: vec![(Removed, OriginalsRelease, three(), 10)],
        },
        Case {
            what: "one of several, through the trash",
            recording: true,
            deletions: vec![
                (Trashed, OriginalsRelease, three(), 10),
                (Erased, EmptyTrash, three(), 20),
            ],
        },
        Case {
            what: "in the folder's own millisecond",
            recording: true,
            deletions: vec![(Removed, OriginalsRelease, original_unit(NAME), 0)],
        },
        Case {
            what: "came back once, then erased for good",
            recording: true,
            deletions: vec![
                (Trashed, OriginalsRelease, three(), 10),
                (Event::Recovered, Action::Recover, three(), 20),
                (Trashed, OriginalsRelease, three(), 30),
                (Erased, Erase, three(), 40),
            ],
        },
    ] {
        let (journal, _, outcome) = case.settle();
        assert_eq!(outcome, CarriedOutcome::Removed, "{}", case.what);
        assert!(journal.copies_of(ORIGINAL).is_empty(), "{}", case.what);
    }

    // Erased means erased, whether or not it still matches its record.
    let journal = Journal::new();
    journal.deletion(1, Removed, OriginalsRelease, &original_unit(NAME), 10);
    let parent = format!("chronicle/{DAY}/{STREAM}");
    let folder = journal.moved(&parent, DIR, NAME, ORIGINAL, OTHER);
    assert_eq!(journal.settle()[&folder], CarriedOutcome::Removed);
}

/// Each is one step short of the proof, and the recording is here, so the
/// original goes back.
#[test]
fn nothing_less_than_an_erase_since_then_removes_an_original() {
    use Action::{
        BackupErase, BackupErasePartly, BackupEraseShared, BackupEraseStays, Erase,
        OriginalsRelease, Recover, RetentionTool, SegmentDelete,
    };
    use Event::{Erased, Recovered, Removed, Trashed};
    let ours = || originals_unit(&[NAME]);
    let elsewhere = || Unit::Original {
        day: DAY.into(),
        stream: STREAM.into(),
        segment: "130000_60".into(),
        file: NAME.into(),
    };
    let mut cases = vec![
        Case {
            what: "erased before the folder was made",
            recording: true,
            deletions: vec![(Removed, OriginalsRelease, original_unit(NAME), -1)],
        },
        Case {
            what: "the recording erased, back, then erased from the backup",
            recording: true,
            deletions: vec![
                (Trashed, SegmentDelete, recording_unit(), -50),
                (Erased, Erase, recording_unit(), -40),
                (Removed, BackupErase, recording_unit(), 30),
            ],
        },
        Case {
            what: "the whole recording removed, and it's here again",
            recording: true,
            deletions: vec![(Removed, RetentionTool, recording_unit(), 10)],
        },
        Case {
            what: "an older trash item erased later",
            recording: true,
            deletions: vec![
                (Trashed, OriginalsRelease, ours(), -10),
                (Erased, Erase, ours(), 10),
            ],
        },
        Case {
            what: "recovered, then an older trash item erased",
            recording: true,
            deletions: vec![
                (Trashed, OriginalsRelease, ours(), 10),
                (Recovered, Recover, ours(), 20),
                (Erased, Erase, ours(), 30),
            ],
        },
        Case {
            what: "what a recover replaced",
            recording: true,
            deletions: vec![
                (Trashed, OriginalsRelease, ours(), 10),
                (Erased, Recover, ours(), 20),
            ],
        },
        Case {
            what: "recovered since",
            recording: true,
            deletions: vec![
                (Removed, OriginalsRelease, ours(), 10),
                (Recovered, Recover, ours(), 20),
            ],
        },
        Case {
            what: "another original of this recording",
            recording: true,
            deletions: vec![(Removed, OriginalsRelease, originals_unit(&["b.flac"]), 10)],
        },
        Case {
            what: "the same name in another recording",
            recording: true,
            deletions: vec![(Removed, OriginalsRelease, elsewhere(), 10)],
        },
    ];
    for action in [
        BackupErase,
        BackupEraseShared,
        BackupEraseStays,
        BackupErasePartly,
    ] {
        cases.push(Case {
            what: "the original erased, back, then erased from the backup",
            recording: true,
            deletions: vec![
                (Removed, OriginalsRelease, ours(), -20),
                (Removed, action, ours(), 30),
            ],
        });
    }
    for case in cases {
        let (journal, _, outcome) = case.settle();
        assert_eq!(outcome, CarriedOutcome::PutBack, "{}", case.what);
        assert_eq!(journal.copies_of(ORIGINAL), [original()], "{}", case.what);
    }
}

#[test]
fn an_original_with_no_recording_and_no_proof_is_kept() {
    for case in [
        Case {
            what: "nothing says anything",
            recording: false,
            deletions: vec![],
        },
        Case {
            what: "erased as part of its import, which names no recording",
            recording: false,
            deletions: vec![(
                Event::Removed,
                Action::ImportDelete,
                Unit::Import {
                    source: "audio".into(),
                    id: "20261009_120000".into(),
                },
                10,
            )],
        },
    ] {
        let (journal, folder, outcome) = case.settle();
        journal.assert_kept(&outcome, &folder, "removal-original", ORIGINAL);
    }
}

/// An erase the trash is still part-way through isn't finished.
#[test]
fn an_erase_still_under_way_removes_nothing() {
    let journal = Journal::new().without_recording();
    let unit = recording_unit();
    journal.deletion(1, Event::Trashed, Action::SegmentDelete, &unit, 10);
    journal.deletion(2, Event::Erased, Action::Erase, &unit, 20);
    journal.trash("item", "erasing", &unit, &segment(), &[]);
    let folder = journal.moved_original();
    journal.assert_kept(
        &journal.settle()[&folder],
        &folder,
        "removal-original",
        ORIGINAL,
    );
}

/// An approval also moves a restore record this way when it is done with it.
#[test]
fn a_restore_record_on_its_way_out_is_judged_as_a_restore_record() {
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    let (record, _) = journal.restore_record();
    let bytes = journal.read(&record).unwrap();
    fs::remove_file(journal.path.join(&record)).unwrap();
    let name = format!("{OPERATION}.json");
    let folder = journal.moved("health/offload", "restore-intents", &name, &bytes, &bytes);
    let settled = journal.settle();
    assert_eq!(settled[&folder], CarriedOutcome::PutBack);
    // Its upload still counts, so the record itself is done with.
    assert_eq!(settled[&record], CarriedOutcome::Removed);
}

// --- records of a file on its way back --------------------------------------

#[test]
fn a_finished_restore_leaves_its_offer_and_its_record_goes() {
    let journal = Journal::new();
    journal.write(&original(), ORIGINAL);
    journal.uploaded(ORIGINAL, &[brought_back()]);
    let offered = register(&fixture(true));
    journal.write(
        "health/retention-marks.json",
        &serde_json::to_vec(&offered).unwrap(),
    );
    let (record, _) = journal.restore_record();
    assert_eq!(journal.settle()[&record], CarriedOutcome::Removed);
    let marks = String::from_utf8(journal.read("health/retention-marks.json").unwrap()).unwrap();
    assert!(!marks.contains("witness-a"), "{marks}");
    assert!(marks.contains("witness-b"), "{marks}");
    assert_eq!(journal.copies_of(ORIGINAL), [original()]);
}

#[test]
fn an_upload_that_still_counts_ends_its_restore_and_its_download() {
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    let (record, folder) = journal.restore_record();
    // The name an earlier version gave it, which only the record explains.
    journal.write(&format!("{folder}/payload"), ORIGINAL);
    let settled = journal.settle();
    assert_eq!(settled[&record], CarriedOutcome::Removed);
    assert_eq!(settled[&folder], CarriedOutcome::Removed);
    assert!(journal.copies_of(ORIGINAL).is_empty());
}

/// An upload that went to an earlier destination can't be brought back from this
/// one, so nothing that names it is spare.
#[test]
fn an_upload_in_another_backup_ends_neither() {
    for repository in [Some("d".repeat(64)), None] {
        let journal = Journal::new();
        journal.uploaded(ORIGINAL, &[]);
        let (record, folder) = journal.restore_record();
        let bytes = journal.read(&record).unwrap();
        journal.write(&format!("{folder}/payload"), ORIGINAL);
        let settled = journal.settle_in(&|| repository.clone());
        journal.assert_kept(&settled[&record], &record, "", &bytes);
        journal.assert_kept(&settled[&folder], &folder, "payload", ORIGINAL);
    }
}

/// The offload record says it came back, and it isn't here. The record and the
/// download are its last traces.
#[test]
fn the_last_trace_of_a_file_that_came_back_is_kept() {
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[brought_back()]);
    let (record, folder) = journal.restore_record();
    let bytes = journal.read(&record).unwrap();
    journal.write(&format!("{folder}/payload"), ORIGINAL);
    let settled = journal.settle();
    journal.assert_kept(&settled[&record], &record, "", &bytes);
    journal.assert_kept(&settled[&folder], &folder, "payload", ORIGINAL);
}

#[test]
fn a_whole_download_goes_once_its_file_is_in_a_recording_or_the_trash() {
    for trashed in [false, true] {
        let journal = Journal::new();
        journal.uploaded(ORIGINAL, &[brought_back()]);
        let place = if trashed {
            journal.trash(
                "item",
                "trashed",
                &recording_unit(),
                &segment(),
                &[(&original(), ORIGINAL)],
            );
            format!("{TRASH_DIR}/item/files/{}", original())
        } else {
            journal.write(&original(), ORIGINAL);
            original()
        };
        let folder = format!("chronicle/{DAY}/.tmp-offload-{}", "2".repeat(32));
        journal.write(&format!("{folder}/{RESTORE_DOWNLOAD_LEAF}"), ORIGINAL);
        assert_eq!(journal.settle()[&folder], CarriedOutcome::Removed);
        assert_eq!(journal.copies_of(ORIGINAL), [place]);
    }
}

#[test]
fn partial_downloads_and_empty_folders_go_beside_a_record_nobody_can_read() {
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    let torn = &format!("health/offload/restore-intents/{}.json", "e".repeat(32));
    journal.write(torn, b"{\"version\":1,\"loca");
    let download = format!("chronicle/{DAY}/{STREAM}/.tmp-offload-{}", "2".repeat(32));
    journal.write(&format!("{download}/{RESTORE_DOWNLOAD_LEAF}"), b"the orig");
    let empty = [
        format!(".tmp-offload-{}", "4".repeat(32)),
        format!("chronicle/{DAY}/.tmp-offload-{}", "5".repeat(32)),
        format!("health/offload/.tmp-offload-{}", "6".repeat(32)),
    ];
    for folder in &empty {
        fs::create_dir_all(journal.path.join(folder)).unwrap();
    }
    let settled = journal.settle();
    for folder in empty.iter().chain([&download]) {
        assert_eq!(settled[folder], CarriedOutcome::Removed, "{folder}");
        assert!(!journal.path.join(folder).exists());
    }
    journal.assert_kept(&settled[torn], torn, "", b"{\"version\":1,\"loca");
    assert_eq!(settled.len(), 5);
}

/// A file read back at the journal's root says nothing about where it is from,
/// so it goes only when a file that is still here begins with it.
#[test]
fn a_file_read_back_goes_only_while_its_original_is_here() {
    let readback = format!(".tmp-offload-{}", "3".repeat(32));
    for (contents, recorded, place, spare) in [
        (&ORIGINAL[..9], true, "recording", true),
        (&ORIGINAL[..9], true, "trash", true),
        (&ORIGINAL[..9], true, "nowhere", false),
        (&ORIGINAL[..9], false, "recording", false),
        (b"the orih", true, "recording", false),
        // Whole, and this backup holds it.
        (ORIGINAL, true, "nowhere", true),
        // Whole, and nothing says that anything else holds it.
        (ORIGINAL, false, "nowhere", false),
    ] {
        let journal = Journal::new();
        if recorded {
            journal.uploaded(ORIGINAL, &[]);
        }
        journal.write(&format!("{readback}/{READBACK_DOWNLOAD_LEAF}"), contents);
        match place {
            "recording" => journal.write(&original(), ORIGINAL),
            "trash" => journal.trash(
                "item",
                "trashed",
                &recording_unit(),
                &segment(),
                &[(&original(), ORIGINAL)],
            ),
            _ => {}
        }
        let settled = &journal.settle()[&readback];
        if spare {
            assert_eq!(settled, &CarriedOutcome::Removed, "{place} {contents:?}");
        } else {
            let why = journal.assert_kept(settled, &readback, READBACK_DOWNLOAD_LEAF, contents);
            assert_eq!(
                why,
                "no recording and nothing in the trash holds the same file"
            );
        }
    }
}

/// The line cut off a day's record may have named this very file.
#[test]
fn a_download_is_kept_when_the_record_of_its_day_lost_a_line() {
    let journal = Journal::new();
    journal.uploaded(OTHER, &[]);
    journal.write(
        &format!("health/offload/{DAY}{SET_ASIDE_MARKER}1792000000-cut.txt"),
        b"{\"kind\":\"arch",
    );
    let download = format!("chronicle/{DAY}/{STREAM}/.tmp-offload-{}", "2".repeat(32));
    journal.write(&format!("{download}/{RESTORE_DOWNLOAD_LEAF}"), ORIGINAL);
    let why = journal.assert_kept(
        &journal.settle()[&download],
        &download,
        RESTORE_DOWNLOAD_LEAF,
        ORIGINAL,
    );
    assert_eq!(why, "the offload record of its day lost a line");
}

/// With no offload record of its day, nothing says a download never finished.
#[test]
fn a_download_with_no_offload_record_of_its_day_is_kept() {
    for another_day in [false, true] {
        let journal = Journal::new();
        if another_day {
            journal.uploaded(OTHER, &[]);
            let ledger = format!("health/offload/{DAY}.jsonl");
            let line = String::from_utf8(journal.read(&ledger).unwrap()).unwrap();
            fs::remove_file(journal.path.join(&ledger)).unwrap();
            journal.write(
                "health/offload/20261008.jsonl",
                line.replace(DAY, "20261008")
                    .replace("witness-a", "witness-b")
                    .as_bytes(),
            );
        }
        let (record, folder) = journal.restore_record();
        let bytes = journal.read(&record).unwrap();
        journal.write(&format!("{folder}/payload"), ORIGINAL);
        let unnamed = format!("chronicle/{DAY}/.tmp-offload-{}", "2".repeat(32));
        journal.write(&format!("{unnamed}/{RESTORE_DOWNLOAD_LEAF}"), b"the orig");
        let settled = journal.settle();
        journal.assert_kept(&settled[&record], &record, "", &bytes);
        for (folder, leaf, bytes) in [
            (&folder, "payload", ORIGINAL),
            (&unnamed, RESTORE_DOWNLOAD_LEAF, b"the orig"),
        ] {
            let why = journal.assert_kept(&settled[folder], folder, leaf, bytes);
            assert_eq!(why, "the offload record has nothing for its day");
        }
    }
}

// --- copies made for an upload ----------------------------------------------

#[test]
fn an_upload_copy_goes_when_any_one_place_holds_the_same_file() {
    let copy = format!(".tmp-offload-{}", "7".repeat(32));
    for place in ["recording", "another recording", "trash", "this backup"] {
        let journal = Journal::new();
        journal.write(&format!("{copy}/{NAME}"), ORIGINAL);
        match place {
            "recording" => journal.write(&original(), ORIGINAL),
            "another recording" => {
                journal.write(&format!("chronicle/{DAY}/130000_60/{NAME}"), ORIGINAL);
            }
            "trash" => journal.trash(
                "item",
                "trashed",
                &recording_unit(),
                &segment(),
                &[(&original(), ORIGINAL)],
            ),
            _ => journal.uploaded(ORIGINAL, &[]),
        }
        let before = journal.copies_of(ORIGINAL).len();
        assert_eq!(journal.settle()[&copy], CarriedOutcome::Removed, "{place}");
        assert_eq!(journal.copies_of(ORIGINAL).len(), before - 1, "{place}");
    }
}

/// The backup holds these contents as another recording's file, not as this one.
#[test]
fn an_upload_copy_the_backup_holds_under_another_name_is_kept() {
    let copy = format!(".tmp-offload-{}", "7".repeat(32));
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    journal.write(&format!("{copy}/b.flac"), ORIGINAL);
    journal.assert_kept(&journal.settle()[&copy], &copy, "b.flac", ORIGINAL);
}

#[test]
fn an_upload_copy_found_nowhere_is_kept() {
    let copy = format!(".tmp-offload-{}", "7".repeat(32));
    for place in [
        "nowhere",
        "other contents of the same size",
        "another name",
        "a recording on its way out",
        "another backup",
        "a backup that can't be named",
        "an upload that no longer counts",
    ] {
        let journal = Journal::new();
        journal.write(&format!("{copy}/{NAME}"), ORIGINAL);
        let mut repository = Some(REPOSITORY.to_owned());
        match place {
            "other contents of the same size" => {
                journal.write(&original(), &vec![b'x'; ORIGINAL.len()]);
            }
            "another name" => journal.write(&format!("{}/b.flac", segment()), ORIGINAL),
            "a recording on its way out" => {
                journal.write(&original(), ORIGINAL);
                journal.write(&format!("{}/tombstone.json", segment()), b"{}");
            }
            "another backup" => {
                journal.uploaded(ORIGINAL, &[]);
                repository = Some("d".repeat(64));
            }
            "a backup that can't be named" => {
                journal.uploaded(ORIGINAL, &[]);
                repository = None;
            }
            "an upload that no longer counts" => journal.uploaded(ORIGINAL, &[brought_back()]),
            _ => {}
        }
        let settled = journal.settle_in(&|| repository.clone());
        journal.assert_kept(&settled[&copy], &copy, NAME, ORIGINAL);
    }
}

/// The backup read it while it was being made, so it is only the beginning of a
/// file that is still here.
#[test]
fn an_upload_copy_that_was_half_made_goes_while_its_file_is_here() {
    let copy = format!(".tmp-offload-{}", "7".repeat(32));
    for (place, contents, spare) in [
        ("recording", &ORIGINAL[..9], true),
        ("recording", &ORIGINAL[..0], true),
        ("trash", &ORIGINAL[..9], true),
        ("nowhere", &ORIGINAL[..9], false),
        ("another name", &ORIGINAL[..9], false),
        ("a recording on its way out", &ORIGINAL[..9], false),
        ("trash, on its way out", &ORIGINAL[..9], false),
        ("recording", b"the orih", false),
        ("recording", b"the original recording, and more", false),
    ] {
        let journal = Journal::new();
        journal.write(&format!("{copy}/{NAME}"), contents);
        let trash = |state| {
            journal.trash(
                "item",
                state,
                &recording_unit(),
                &segment(),
                &[(&original(), ORIGINAL)],
            );
        };
        match place {
            "recording" => journal.write(&original(), ORIGINAL),
            "trash" => trash("trashed"),
            "trash, on its way out" => trash("erasing"),
            "another name" => journal.write(&format!("{}/b.flac", segment()), ORIGINAL),
            "a recording on its way out" => {
                journal.write(&original(), ORIGINAL);
                journal.write(&format!("{}/tombstone.json", segment()), b"{}");
            }
            _ => {}
        }
        let settled = &journal.settle()[&copy];
        if spare {
            assert_eq!(settled, &CarriedOutcome::Removed, "{place} {contents:?}");
            assert_eq!(journal.copies_of(ORIGINAL).len(), 1, "{place}");
        } else {
            journal.assert_kept(settled, &copy, NAME, contents);
        }
    }
}

#[test]
fn the_backup_is_asked_its_name_only_when_something_depends_on_it() {
    let asked = std::cell::Cell::new(0);
    let ask = || {
        asked.set(asked.get() + 1);
        Some(REPOSITORY.to_owned())
    };
    let journal = Journal::new();
    journal.moved_original();
    journal.settle_in(&ask);
    assert_eq!(asked.get(), 0);
    for number in ["7", "8"] {
        journal.write(
            &format!(".tmp-offload-{}/{NAME}", number.repeat(32)),
            ORIGINAL,
        );
    }
    journal.uploaded(ORIGINAL, &[]);
    journal.settle_in(&ask);
    assert_eq!(asked.get(), 1);
}

// --- everything else --------------------------------------------------------

#[test]
fn anything_unknown_is_kept_whole_under_a_name_nothing_counts() {
    let journal = Journal::new();
    let several = format!(".tmp-offload-{}", "8".repeat(32));
    journal.write(&format!("{several}/one"), ORIGINAL);
    journal.write(&format!("{several}/deeper/two"), OTHER);
    // Two whose names fall together once they are kept in one place.
    let twins = [
        format!(".tmp-offload-{}", "9".repeat(32)),
        format!("health/offload/.tmp-offload-{}", "9".repeat(32)),
    ];
    journal.write(&format!("{}/unknown", twins[0]), ORIGINAL);
    journal.write(&format!("{}/unknown", twins[1]), OTHER);
    let file = ".tmp-offload-a-file";
    journal.write(file, OTHER);
    let settled = journal.settle();
    assert_eq!(settled.len(), 4);
    journal.assert_kept(&settled[&several], &several, "one", ORIGINAL);
    journal.assert_kept(&settled[&several], &several, "deeper/two", OTHER);
    journal.assert_kept(&settled[&twins[0]], &twins[0], "unknown", ORIGINAL);
    journal.assert_kept(&settled[&twins[1]], &twins[1], "unknown", OTHER);
    journal.assert_kept(&settled[file], file, "", OTHER);
    // The offload record still reads, with all of it beside it.
    assert!(read_complete_catalog(&journal.root).is_ok());
}

/// Whatever can't be read proves nothing, and doesn't end the restore.
#[test]
fn a_source_that_cannot_be_read_removes_nothing() {
    let copy = format!(".tmp-offload-{}", "7".repeat(32));

    // The offload record.
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    let ledger = format!("health/offload/{DAY}.jsonl");
    let mut lines = journal.read(&ledger).unwrap();
    lines.extend_from_slice(b"{\"event_kind\":\"offl");
    journal.write(&ledger, &lines);
    let (record, folder) = journal.restore_record();
    let bytes = journal.read(&record).unwrap();
    journal.write(&format!("{folder}/payload"), ORIGINAL);
    journal.write(&format!("{copy}/{NAME}"), ORIGINAL);
    let settled = journal.settle();
    for (kept, leaf, contents) in [(&record, "", &bytes[..]), (&folder, "payload", ORIGINAL)] {
        let why = journal.assert_kept(&settled[kept], kept, leaf, contents);
        assert_eq!(why, "the offload record can't be read");
    }
    journal.assert_kept(&settled[&copy], &copy, NAME, ORIGINAL);

    // A trash item, and an entry of the deletion record.
    for (path, both) in [
        (format!("{TRASH_DIR}/torn/item.json"), true),
        (format!("{RECORD_DIR}/20261010T000000Z-torn.json"), false),
    ] {
        let journal = Journal::new().without_recording();
        let unit = recording_unit();
        journal.deletion(1, Event::Removed, Action::RetentionTool, &unit, 10);
        journal.write(&path, b"{\"schema\":1,");
        if both {
            journal.trash(
                "item",
                "trashed",
                &unit,
                &segment(),
                &[(&original(), ORIGINAL)],
            );
            journal.write(&format!("{copy}/{NAME}"), ORIGINAL);
        }
        let folder = journal.moved_original();
        let settled = journal.settle();
        journal.assert_kept(&settled[&folder], &folder, "removal-original", ORIGINAL);
        if both {
            journal.assert_kept(&settled[&copy], &copy, NAME, ORIGINAL);
        }
    }
}

/// Another computer can be at work there, so nothing is anyone's leftover.
#[test]
fn shared_storage_is_left_alone() {
    let journal = Journal::new();
    journal.uploaded(ORIGINAL, &[]);
    let folder = journal.moved_original();
    let (record, download) = journal.restore_record();
    journal.write(&format!("{download}/payload"), b"the orig");
    let unknown = format!(".tmp-offload-{}", "8".repeat(32));
    journal.write(&format!("{unknown}/unknown"), OTHER);
    let settled = with_shared_storage(|| journal.try_settle(&|| Some(REPOSITORY.to_owned())));
    assert_eq!(settled.unwrap(), []);
    for left in [&folder, &record, &download, &unknown] {
        assert!(journal.path.join(left).exists(), "{left}");
    }
}

/// Stopped after any one leftover, the next run finishes, and what each file
/// came to is the same as in one go.
#[test]
fn a_step_that_stops_anywhere_can_be_run_again() {
    let carried = || {
        let journal = Journal::new();
        journal.uploaded(ORIGINAL, &[]);
        journal.moved_original();
        let (_, folder) = journal.restore_record();
        journal.write(&format!("{folder}/payload"), b"the orig");
        journal.write(&format!(".tmp-offload-{}/{NAME}", "7".repeat(32)), ORIGINAL);
        for number in ["8", "9"] {
            journal.write(
                &format!(".tmp-offload-{}/unknown", number.repeat(32)),
                OTHER,
            );
        }
        journal
    };
    let whole = carried();
    let steps = whole.settle().len();
    assert_eq!(steps, 6);
    assert_eq!(whole.copies_of(ORIGINAL), [original()]);
    assert_eq!(whole.copies_of(OTHER).len(), 2);
    for stop in 1..=steps {
        let journal = carried();
        STOP_AFTER.set(Some(stop));
        let stopped = catch_unwind(AssertUnwindSafe(|| {
            journal.try_settle(&|| Some(REPOSITORY.to_owned()))
        }));
        assert!(stopped.is_err(), "{stop}");
        journal.settle();
        assert_eq!(journal.copies_of(ORIGINAL), [original()], "{stop}");
        assert_eq!(journal.copies_of(OTHER).len(), 2, "{stop}");
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::disallowed_methods,
    reason = "test code: fixtures remove files to set up states"
)]

use std::path::PathBuf;
use std::sync::Arc;

use jiff::Timestamp;
use serde_json::json;
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_removals::{Action, Surface};
use solstone_core_trash::TrashError;

use super::*;
use crate::archive_proof::{OffloadOffer, OffloadProof};
use crate::content::ContentName;
use crate::eligibility::ProvenRaw;
use crate::marks::{Failure, Mark, MarkId, Proposal, Register, RemovalClass};
use crate::original_trash::{Originals, keep_after, link_before, of_proven, trash_originals};

const DAY: &str = "20261101";
const RECORDING: &str = "chronicle/20261101/macbook/090000_300";
const AUDIO: &str = "audio.flac";
const SOUND: &str = "sound";
const LEDGER: &str = "health/offload/20261101.jsonl";
const MARKS: &str = "health/retention-marks.json";
const UNREAD: &str = ".trash/20261101T090000000Z-00000000/item.json";
const UPLOAD: &str = "noted-upload";
const WITNESS: &str = "witness";
/// 2026-11-01T10:00:00Z, before any run of these.
const UPLOADED: u64 = 1_793_527_200;

/// How an original went to the trash.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Way {
    /// The page moved it there, and its row names the item.
    Moved,
    /// A cleanup released it, and its row names no item.
    Released,
}

/// A recording with one original that was uploaded, offered and then deleted
/// by its owner.
struct Case {
    journal: PathBuf,
    id: String,
    _folder: tempfile::TempDir,
}

fn target() -> Target {
    Target {
        day: DAY.into(),
        stream: "macbook".into(),
        dir: "090000_300".into(),
    }
}

fn digest(bytes: &str) -> String {
    digest_reader(&mut bytes.as_bytes()).unwrap().sha256
}

/// The line of one upload of [`AUDIO`].
fn upload(journal: &Path, manifest_id: &str, witness_id: &str) -> Value {
    json!({
        "event_kind": "offload_archive_v2", "schema_version": 2, "time": UPLOADED,
        "day": DAY, "stream": "macbook", "segment": "090000_300",
        "segment_dir": "090000_300", "layout": "named",
        "journal_id": JournalRoot::open(journal).unwrap().identity().observation_id(),
        "manifest_id": manifest_id, "repository_id": "f".repeat(64),
        "snapshot_id": "a".repeat(64),
        "files": [{"witness_id": witness_id, "name": AUDIO, "bytes": SOUND.len(),
                   "sha256": digest(SOUND), "archive_path": format!("/stage/{AUDIO}"),
                   "processing": {"record": null, "has_analysis_row": true}}],
    })
}

/// The line in a recording's log that says an upload is of it.
fn uploaded_here(journal: &Path, manifest_id: &str, witness_id: &str) -> Value {
    let root = Arc::new(JournalRoot::open(journal).unwrap());
    let here = MediaDirectory::open(Arc::clone(&root), Path::new(RECORDING)).unwrap();
    json!({
        "tract": "retention", "event": ORIGINAL_UPLOADED_EVENT, "ts": 1,
        "manifest_id": manifest_id, "journal_id": root.identity().observation_id(),
        "folder": here.identity(), "files": [{"name": AUDIO, "witness_id": witness_id}],
    })
}

/// The line that says what came of bringing the upload back.
fn back(disposition: &str) -> Value {
    json!({
        "event_kind": "offload_restore_v2", "schema_version": 2, "time": UPLOADED + 60,
        "day": DAY, "stream": "macbook", "segment": "090000_300", "operation_id": "back",
        "files": [{"witness_id": WITNESS, "name": AUDIO, "disposition": disposition}],
    })
}

/// A row about the original in its recording's log.
fn row(event: &str, more: Value) -> Value {
    let mut row = json!({"tract": "retention", "event": event, "ts": 1, "name": AUDIO});
    let fields = row.as_object_mut().unwrap();
    fields.extend(more.as_object().unwrap().clone());
    row
}

fn deleted(class: &str) -> Value {
    row("original_deleted", json!({ "class": class }))
}

fn offloaded() -> Value {
    deleted("offload_raw_release")
}

/// The line an approval leaves before it removes the original.
fn offloading(manifest_id: &str, witness_id: &str) -> Value {
    row(
        ORIGINAL_OFFLOADING_EVENT,
        json!({"manifest_id": manifest_id, "witness_id": witness_id}),
    )
}

impl Case {
    fn new(way: Way) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let journal = folder.path().canonicalize().unwrap();
        fs::create_dir_all(journal.join(RECORDING)).unwrap();
        fs::write(journal.join(RECORDING).join(AUDIO), SOUND).unwrap();
        let line = format!("{}\n", uploaded_here(&journal, UPLOAD, WITNESS));
        fs::write(journal.join(RECORDING).join(EVENTS_FILE), line).unwrap();
        let id = match way {
            Way::Moved => {
                let files = vec![AUDIO.to_owned()];
                let act = Action::OriginalsRelease;
                trash_originals(&journal, &target(), files, act, Surface::Cli, &|| Ok(()))
                    .unwrap()
                    .id
            }
            Way::Released => release(&journal),
        };
        let case = Self {
            journal,
            id,
            _folder: folder,
        };
        case.record(&[upload(&case.journal, UPLOAD, WITNESS)]);
        case
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.journal.join(relative)
    }

    fn log(&self) -> PathBuf {
        self.path(RECORDING).join(EVENTS_FILE)
    }

    fn write(&self, relative: &str, bytes: impl AsRef<[u8]>) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn append(&self, relative: &str, text: &str) {
        let mut before = fs::read_to_string(self.path(relative)).unwrap_or_default();
        before.push_str(text);
        self.write(relative, before);
    }

    fn say(&self, row: &Value) {
        self.append(&format!("{RECORDING}/{EVENTS_FILE}"), &format!("{row}\n"));
    }

    /// Make this the whole record of what was uploaded.
    fn record(&self, lines: &[Value]) {
        let lines: String = lines.iter().map(|line| format!("{line}\n")).collect();
        self.write(LEDGER, lines);
    }

    /// The upload's line with something else in it.
    fn uploaded(&self, change: impl FnOnce(&mut Value)) {
        let mut line = upload(&self.journal, UPLOAD, WITNESS);
        change(&mut line);
        self.record(&[line]);
    }

    /// An approval removed another file of the same upload.
    fn sibling_offloaded(&self) {
        for mut row in [offloading(UPLOAD, "witness-b"), offloaded()] {
            row["name"] = json!("b.flac");
            self.say(&row);
        }
    }

    /// The rows of the log about a deletion, with something else in them.
    fn logged(&self, change: impl Fn(&mut Value)) {
        self.relogged(|row| {
            if row["event"] != ORIGINAL_UPLOADED_EVENT {
                change(row);
            }
        });
    }

    /// The line that says whose upload it is, with something else in it.
    fn logged_upload(&self, change: impl Fn(&mut Value)) {
        self.relogged(|row| {
            if row["event"] == ORIGINAL_UPLOADED_EVENT {
                change(row);
            }
        });
    }

    fn relogged(&self, change: impl Fn(&mut Value)) {
        let text = fs::read_to_string(self.log()).unwrap();
        let rows = text.lines().map(|line| {
            let mut row: Value = serde_json::from_str(line).unwrap();
            change(&mut row);
            format!("{row}\n")
        });
        fs::write(self.log(), rows.collect::<String>()).unwrap();
    }

    /// The log, as the journal reads it now.
    fn read_log(&self) -> RecordingLog {
        let root = Arc::new(JournalRoot::open(&self.journal).unwrap());
        RecordingLog::read(&root, RECORDING)
    }

    /// A copy of the recording is at its place, as an export brings one back.
    fn copied(&self) {
        let (here, first) = (self.path(RECORDING), self.path("first"));
        fs::rename(&here, &first).unwrap();
        fs::create_dir(&here).unwrap();
        for file in fs::read_dir(first).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), here.join(file.file_name())).unwrap();
        }
    }

    /// The recording moves away, another at its place goes to the trash, and
    /// the first is back.
    fn recording_to_the_trash(&self) {
        let (here, first) = (self.path(RECORDING), self.path("first"));
        fs::rename(&here, &first).unwrap();
        fs::create_dir(&here).unwrap();
        fs::write(here.join("another.flac"), "another").unwrap();
        let index = crate::notify::NoIndex;
        let made = crate::made_from::NothingMade;
        let unit = Unit::Segment {
            day: DAY.into(),
            stream: "macbook".into(),
            segment: "090000_300".into(),
        };
        crate::recording_trash::Recordings::new(&index, &made)
            .trash(
                &self.journal,
                &target(),
                unit,
                Action::SegmentDelete,
                Surface::Cli,
            )
            .unwrap();
        assert!(!here.join("another.flac").exists());
        // Its marker, if it left one.
        let _ = fs::remove_dir_all(&here);
        fs::rename(first, here).unwrap();
    }

    /// Something in the trash can't be read.
    fn unread_item(&self) {
        self.write(UNREAD, "{");
    }

    fn item(&self) -> Item {
        solstone_core_trash::item(&self.journal, &self.id)
            .unwrap()
            .unwrap()
    }

    fn change_item(&self, change: impl FnOnce(&mut Value)) {
        let relative = format!(".trash/{}/item.json", self.id);
        let mut item: Value =
            serde_json::from_slice(&fs::read(self.path(&relative)).unwrap()).unwrap();
        change(&mut item);
        self.write(&relative, item.to_string());
    }

    fn held(&self) -> PathBuf {
        let path = format!("{RECORDING}/{AUDIO}");
        solstone_core_trash::held_file(&self.journal, &self.id, &path).unwrap()
    }

    /// An offer of these files, whose first is the upload's own.
    fn mark(&self, names: &[&str], state: MarkState) -> Mark {
        let line = upload(&self.journal, UPLOAD, WITNESS);
        let field = |name: &str| line[name].as_str().unwrap().to_owned();
        let files = names.iter().map(|name| {
            let mut file = line["files"][0].clone();
            if *name != AUDIO {
                file["witness_id"] = json!(format!("witness of {name}"));
                file["name"] = json!(name);
                file["archive_path"] = json!(format!("/stage/{name}"));
            }
            serde_json::from_value(file).unwrap()
        });
        let proof = OffloadProof {
            journal_id: field("journal_id"),
            manifest_id: field("manifest_id"),
            target: target(),
            layout: SegmentLayout::Named,
            repository_id: field("repository_id"),
            snapshot_id: field("snapshot_id"),
            files: files.collect(),
        };
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        let class = RemovalClass::OffloadRawRelease;
        Mark {
            id: MarkId::derive(class, &target(), &names),
            class,
            target: target(),
            marked_at: "2026-11-01T10:00:00Z".into(),
            proposal: Proposal {
                bytes: proof.bytes().unwrap(),
                reason: "archived recording".into(),
                names,
            },
            state,
            offload: Some(OffloadOffer::new(proof).unwrap()),
        }
    }

    fn offers(&self, mark: Mark) {
        let mut register = Register::empty();
        register.version = 2;
        register.marks.insert(mark.id.clone(), mark);
        self.write(MARKS, serde_json::to_vec(&register).unwrap());
        crate::marks::load(&self.journal).unwrap();
    }

    fn proves(&self, manifest_id: &str, witness_id: &str) -> bool {
        let root = Arc::new(JournalRoot::open(&self.journal).unwrap());
        let catalog = catalog_day(&self.journal, DAY).unwrap();
        // Whoever asks refuses such a record before it gets here.
        if catalog.degraded() {
            return false;
        }
        let digests = Digests::default();
        let evidence = Evidence::read(&root, &digests);
        catalog.segments.iter().any(|segment| {
            let mut files = segment.history.iter().flat_map(|upload| &upload.files);
            files.any(|witness| {
                witness.manifest_id == manifest_id
                    && witness.witness_id == witness_id
                    && evidence.let_go(segment, witness)
            })
        })
    }

    fn proved(&self) -> bool {
        self.proves(UPLOAD, WITNESS)
    }

    /// Whether the erase of `item`, which held `path`, let go of the upload.
    fn went_with(&self, item: &str, path: &str) -> bool {
        let root = Arc::new(JournalRoot::open(&self.journal).unwrap());
        let catalog = catalog_day(&self.journal, DAY).unwrap();
        let digests = Digests::default();
        let evidence = Evidence::read(&root, &digests);
        let mut segments = catalog.segments.iter();
        segments.any(|segment| {
            let mut files = segment.history.iter().flat_map(|upload| &upload.files);
            files.any(|witness| evidence.let_go_with(witness, item, path))
        })
    }

    /// The rows an erase left, with the uploads each names.
    fn said(&self) -> Vec<Value> {
        let text = fs::read_to_string(self.log()).unwrap_or_default();
        text.lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|row| row["event"] == ORIGINAL_ERASED_EVENT)
            .collect()
    }

    fn erase(&self) -> Result<(), TrashError> {
        solstone_core_trash::erase_with(
            &self.journal,
            &[&Originals],
            &self.id,
            Action::Erase,
            Surface::Cli,
            None,
            false,
        )
    }

    fn in_the_trash(&self) -> bool {
        solstone_core_trash::item(&self.journal, &self.id)
            .unwrap()
            .is_some()
    }
}

/// As the command and the pages release originals: linked first, then taken.
fn release(journal: &Path) -> String {
    let media = |name: &ContentName| name.extension().as_deref() == Some("flac");
    let size = u64::try_from(SOUND.len()).unwrap();
    let proven = [ProvenRaw::for_test(&media, DAY, "macbook", "090000_300", AUDIO, size).unwrap()];
    let class = RawReleaseClass::Owner;
    let now = Timestamp::now();
    let linking = link_before(
        journal,
        &of_proven(&proven),
        class,
        Action::RetentionTool,
        Surface::Cli,
        false,
        now,
    )
    .unwrap();
    drop(crate::release_raw(journal, &proven, class, now));
    let kept = keep_after(journal, linking.linked);
    let [item] = &kept.items[..] else {
        panic!("{:?}", kept.unsettled);
    };
    item.id.clone()
}

#[test]
fn an_original_deleted_while_its_offer_waited_shows_that_its_upload_was_let_go_of() {
    for way in [Way::Moved, Way::Released] {
        let case = Case::new(way);
        assert!(case.proved(), "{way:?}");
        assert_eq!(case.item().linked, way == Way::Released);
        // The offer still waits, for this one and another.
        case.offers(case.mark(&[AUDIO, "second.flac"], MarkState::Marked));
        assert!(case.proved(), "{way:?}");
        // Its erase began and hasn't finished.
        case.change_item(|item| item["state"] = json!("erasing"));
        assert!(case.proved(), "{way:?}");
    }
}

type Change = fn(&Case);

/// What leaves an upload the owner's, each on its own.
const IN_THE_WAY: &[(&str, Change)] = &[
    ("the record has a line cut short", |case| {
        case.append(LEDGER, "{\"event_kind\":");
    }),
    ("it came back from this upload", |case| {
        case.append(LEDGER, &format!("{}\n", back("published")));
    }),
    ("it was there when this upload was brought back", |case| {
        case.append(LEDGER, &format!("{}\n", back("already_present")));
    }),
    ("the upload is of a recording with the same start", |case| {
        case.uploaded(|line| line["segment_dir"] = json!("090000_300_other"));
    }),
    ("the log is gone", |case| {
        fs::remove_file(case.log()).unwrap()
    }),
    ("the log isn't a file", |case| {
        fs::remove_file(case.log()).unwrap();
        fs::create_dir(case.log()).unwrap();
    }),
    ("the log ends in a line cut short", |case| {
        case.append(
            &format!("{RECORDING}/{EVENTS_FILE}"),
            "{\"tract\":\"retention\"",
        );
    }),
    ("the log's last line may be cut short", |case| {
        let text = fs::read_to_string(case.log()).unwrap();
        fs::write(case.log(), text.trim_end()).unwrap();
    }),
    ("the log has a line that isn't text", |case| {
        let mut bytes = fs::read(case.log()).unwrap();
        bytes.extend(b"\xff\n");
        fs::write(case.log(), bytes).unwrap();
    }),
    ("a deletion of a kind nobody knows", |case| {
        case.say(&row(
            "original_deleted",
            json!({"name": "b.flac", "class": "someday"}),
        ));
    }),
    ("a deletion that doesn't say of what", |case| {
        case.say(&row(
            "original_deleted",
            json!({"name": 7, "class": "owner_raw_release"}),
        ));
    }),
    ("an offload took a file of its name too", |case| {
        case.say(&offloaded());
    }),
    ("another deletion of its name", |case| {
        case.say(&row(
            "original_deleted",
            json!({"class": "owner_raw_release", "item": "another"}),
        ));
    }),
    ("its own deletion was taken back", |case| {
        case.say(&row("original_recovered", json!({"item": case.id})));
        case.logged(|row| {
            if row["event"] == ORIGINAL_DELETED_EVENT {
                row["item"] = json!(case.id);
            }
        });
    }),
    // Only what the offload removed is left to count, and the backup has that.
    ("an offload's deletion is the one left", |case| {
        case.logged(|row| *row = offloaded());
    }),
    ("the deletion is of another item", |case| {
        case.logged(|row| row["item"] = json!("another"));
    }),
    ("the held file has other bytes", |case| {
        fs::write(case.held(), "noise").unwrap();
    }),
    ("the held file has another size", |case| {
        fs::write(case.held(), "a sound").unwrap();
    }),
    ("the held file is gone", |case| {
        fs::remove_file(case.held()).unwrap();
    }),
    ("the upload has other bytes", |case| {
        case.uploaded(|line| line["files"][0]["sha256"] = json!("0".repeat(64)));
    }),
    ("the upload has another size", |case| {
        case.uploaded(|line| line["files"][0]["bytes"] = json!(6));
    }),
    ("the upload is from the same second", |case| {
        let trashed = case.item().trashed_at().unwrap().as_second();
        case.uploaded(|line| line["time"] = json!(trashed));
    }),
    ("the upload is from later", |case| {
        let trashed = case.item().trashed_at().unwrap().as_second();
        case.uploaded(|line| line["time"] = json!(trashed + 60));
    }),
    ("it's on its way back", |case| {
        case.change_item(|item| item["state"] = json!("attaching"));
    }),
    ("a file has its place", |case| {
        fs::write(case.path(RECORDING).join(AUDIO), SOUND).unwrap();
    }),
    ("a folder has its place", |case| {
        fs::create_dir(case.path(RECORDING).join(AUDIO)).unwrap();
    }),
    ("a removal for this upload failed", |case| {
        let failed = MarkState::Failed(Failure {
            at: "2026-11-01T10:01:00Z".into(),
            reason: "not on record".into(),
            staged: None,
        });
        case.offers(case.mark(&[AUDIO], failed));
    }),
    ("the list of removals can't be read", |case| {
        case.write(MARKS, "{");
    }),
    ("an approval was about to depend on it", |case| {
        case.say(&offloading(UPLOAD, WITNESS));
    }),
    ("an approval's line has one of its ids", |case| {
        case.say(&offloading("another", WITNESS));
    }),
    ("an approval's line has the other of its ids", |case| {
        case.say(&offloading(UPLOAD, "another"));
    }),
    // Another recording was here when it was uploaded, and took its log along.
    ("no line says that it's of this recording", |case| {
        case.logged_upload(|row| row["tract"] = json!("another"));
    }),
    ("the line is of another file", |case| {
        case.logged_upload(|row| row["files"][0]["name"] = json!("b.flac"));
    }),
    ("the line is of another upload", |case| {
        case.logged_upload(|row| row["manifest_id"] = json!("noted-another"));
    }),
    ("the line is of another copy", |case| {
        case.logged_upload(|row| row["files"][0]["witness_id"] = json!("another"));
    }),
    ("the line is a copy, in another folder", Case::copied),
    ("the line is of another journal's folder", |case| {
        case.logged_upload(|row| {
            row["journal_id"] = json!("native-root-v1:unix:0000000000000001:0000000000000002");
        });
    }),
    ("the line doesn't say which folder", |case| {
        case.logged_upload(|row| {
            row.as_object_mut().unwrap().remove("folder");
        });
    }),
    ("the line doesn't say of what", |case| {
        case.logged_upload(|row| row["files"] = json!(AUDIO));
    }),
    // It has a log of its own, and it can come back.
    ("a recording from here is in the trash", |case| {
        case.recording_to_the_trash();
    }),
    ("something in the trash can't be read", Case::unread_item),
    ("an approval's line names no upload", |case| {
        case.say(&row(ORIGINAL_OFFLOADING_EVENT, json!({})));
    }),
    ("a version that leaves no such line made it", |case| {
        case.uploaded(|line| line["manifest_id"] = json!("upload"));
    }),
    ("another folder's journal made it", |case| {
        case.uploaded(|line| {
            line["journal_id"] = json!("native-root-v1:unix:0000000000000001:0000000000000002");
        });
    }),
];

/// Each of these alone leaves the upload as it is, before the erase and after:
/// nothing can be shown again once the file is gone, so no row may say it.
#[test]
fn anything_missing_or_unclear_leaves_an_upload_the_owners() {
    let mut wrong = Vec::new();
    for way in [Way::Moved, Way::Released] {
        for (name, change) in IN_THE_WAY {
            let case = Case::new(way);
            assert!(case.proved(), "{way:?}");
            change(&case);
            let marks = fs::read(case.path(MARKS)).ok();
            let manifest_id = if name.starts_with("a version") {
                "upload"
            } else {
                UPLOAD
            };
            let proved = case.proves(manifest_id, WITNESS);
            // Whatever is in the way is there every time, so it stops no erase.
            let noted = note_erased(&case.journal, &case.item());
            let kept = fs::read(case.path(MARKS)).ok() == marks;
            if proved || noted.is_err() || !case.said().is_empty() || !kept {
                let said = case.said();
                wrong.push(format!(
                    "{way:?}, {name}: {proved} {noted:?} {said:?} {kept}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An upload can have several files. One that was approved says nothing of
/// another that its owner deletes, before that or after.
#[test]
fn an_approval_of_another_file_of_the_upload_changes_nothing() {
    for way in [Way::Moved, Way::Released] {
        let case = Case::new(way);
        case.sibling_offloaded();
        assert!(case.proved(), "{way:?}");
        case.erase().unwrap();
        assert!(case.proved() && case.said().len() == 1, "{way:?}");
    }
}

/// Then nobody can say what the trash holds, and an erase can't say anything of
/// the upload either. Nothing shows it later.
#[test]
fn an_erase_beside_an_item_nobody_can_read_leaves_the_upload_for_good() {
    let case = Case::new(Way::Moved);
    case.unread_item();
    assert!(!case.proved());
    case.erase().unwrap();
    assert!(!case.in_the_trash() && case.said().is_empty());
    fs::remove_dir_all(case.path(UNREAD).parent().unwrap()).unwrap();
    assert!(!case.proved());
}

/// What an erase said holds until something came to depend on the upload, or
/// may have. It is asked again each time, and so is what the trash holds.
#[test]
fn what_an_erase_said_of_an_upload_is_asked_again_each_time() {
    let since: &[(&str, Change, bool)] = &[
        ("nothing", |_| {}, true),
        (
            "its owner deleted a later file of its name",
            |case| case.say(&deleted("owner_raw_release")),
            true,
        ),
        (
            "another file was offloaded",
            |case| {
                let mut other = offloaded();
                other["name"] = json!("b.flac");
                case.say(&other);
            },
            true,
        ),
        (
            "another file that was uploaded with it was offloaded",
            |case| case.sibling_offloaded(),
            true,
        ),
        (
            "a later file was offloaded to an upload of its own",
            |case| {
                case.say(&offloading("noted-later", "witness-later"));
                case.say(&offloaded());
            },
            true,
        ),
        (
            "an approval was about to depend on it",
            |case| case.say(&offloading(UPLOAD, WITNESS)),
            false,
        ),
        (
            "an approval was about to depend on that copy",
            |case| case.say(&offloading("noted-later", WITNESS)),
            false,
        ),
        // An older version doesn't say which upload it was for.
        (
            "an older version offloaded a file of its name",
            |case| case.say(&offloaded()),
            false,
        ),
        (
            "an older version did so where a policy asked too",
            |case| case.say(&deleted("policy_raw_release")),
            false,
        ),
        (
            "an older version did so after this one did",
            |case| {
                case.say(&offloading("noted-later", "witness-later"));
                case.say(&offloaded());
                case.say(&offloaded());
            },
            false,
        ),
        (
            "a copy of the recording is here instead",
            Case::copied,
            false,
        ),
        (
            "a recording from here went to the trash",
            |case| case.recording_to_the_trash(),
            false,
        ),
        (
            "something in the trash can't be read",
            Case::unread_item,
            false,
        ),
        (
            "the log has a line cut short",
            |case| case.append(&format!("{RECORDING}/{EVENTS_FILE}"), "{"),
            false,
        ),
        (
            "the log is gone",
            |case| fs::remove_file(case.log()).unwrap(),
            false,
        ),
    ];
    let mut wrong = Vec::new();
    for way in [Way::Moved, Way::Released] {
        for (name, change, wanted) in since {
            let case = Case::new(way);
            case.erase().unwrap();
            change(&case);
            let path = format!("{RECORDING}/{AUDIO}");
            let told = (case.proved(), case.went_with(&case.id, &path));
            if told != (*wanted, *wanted) {
                wrong.push(format!("{way:?}, {name}: {told:?}"));
            }
        }
        // Only for the item it said it of, and the file that one held.
        let case = Case::new(way);
        case.erase().unwrap();
        assert!(!case.went_with("another", &format!("{RECORDING}/{AUDIO}")));
        assert!(!case.went_with(&case.id, &format!("{RECORDING}/b.flac")));
        assert!(!case.went_with(&case.id, &format!("{RECORDING}_other/{AUDIO}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Another recording can come to the place of the one an upload is of, with the
/// same files. It never gets to depend on that upload.
#[test]
fn an_upload_serves_only_the_recording_it_was_made_of() {
    let case = Case::new(Way::Moved);
    let may = |name: &str, manifest_id: &str, witness_id: &str| {
        case.read_log().may_serve(name, manifest_id, witness_id)
    };
    assert!(may(AUDIO, UPLOAD, WITNESS));
    assert!(!may("b.flac", UPLOAD, WITNESS));
    assert!(!may(AUDIO, "noted-another", WITNESS));
    assert!(!may(AUDIO, UPLOAD, "another"));
    // An older version's has no line, and works as it always has.
    assert!(may(AUDIO, "upload", "another"));
    // A line nobody can read takes nothing from the ones that can be read.
    case.append(&format!("{RECORDING}/{EVENTS_FILE}"), "{\n");
    assert!(may(AUDIO, UPLOAD, WITNESS));
    // A recording that moved and came back is still the one. A copy isn't.
    let (here, away) = (case.path(RECORDING), case.path("away"));
    fs::rename(&here, &away).unwrap();
    assert!(!may(AUDIO, UPLOAD, WITNESS));
    fs::rename(&away, &here).unwrap();
    assert!(may(AUDIO, UPLOAD, WITNESS));
    case.copied();
    assert!(!may(AUDIO, UPLOAD, WITNESS));
    assert!(may(AUDIO, "upload", "another"));

    // The erase let go of it, so the same file can't have it when it is back.
    let case = Case::new(Way::Moved);
    case.erase().unwrap();
    let log = case.read_log();
    assert!(!log.may_serve(AUDIO, UPLOAD, WITNESS));

    // When nobody can read that row, it may serve again. An approval reads the
    // file back from the upload before it removes one, and nothing lets go of
    // the upload since: not while the log is like that, and not once it reads.
    let whole = fs::read_to_string(case.log()).unwrap();
    let damaged = whole.lines().map(|line| {
        let erased = line.contains(ORIGINAL_ERASED_EVENT);
        format!("{}\n", if erased { "{" } else { line })
    });
    fs::write(case.log(), damaged.collect::<String>()).unwrap();
    assert!(case.said().is_empty());
    assert!(case.read_log().may_serve(AUDIO, UPLOAD, WITNESS));
    assert!(!case.proved());
    case.say(&offloading(UPLOAD, WITNESS));
    assert!(!case.proved());
    fs::write(case.log(), whole).unwrap();
    assert!(case.proved());
    case.say(&offloading(UPLOAD, WITNESS));
    assert!(!case.proved());
}

/// The line has a place of its own after one that was cut short, and none where
/// the recording is gone.
#[test]
fn an_upload_is_noted_in_the_log_of_its_recording() {
    let case = Case::new(Way::Moved);
    let offer = case.mark(&[AUDIO, "b.flac"], MarkState::Marked).offload;
    let mut proof = offer.unwrap().proof;
    proof.manifest_id = "noted-new".into();
    let root = Arc::new(JournalRoot::open(&case.journal).unwrap());
    case.append(&format!("{RECORDING}/{EVENTS_FILE}"), "{\"tract\":");
    note_uploaded(&root, &proof, 7).unwrap();
    let text = fs::read_to_string(case.log()).unwrap();
    let said: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    // Not kept open: Windows would then not let the folder go.
    let folder = json!(
        MediaDirectory::open(Arc::clone(&root), Path::new(RECORDING))
            .unwrap()
            .identity()
    );
    let files = json!([
        {"name": AUDIO, "witness_id": WITNESS},
        {"name": "b.flac", "witness_id": "witness of b.flac"},
    ]);
    assert_eq!(
        said,
        json!({"tract": "retention", "event": "original_uploaded", "ts": 7,
               "manifest_id": "noted-new", "journal_id": root.identity().observation_id(),
               "folder": folder, "files": files})
    );
    let log = case.read_log();
    assert!(log.may_serve("b.flac", "noted-new", "witness of b.flac"));

    fs::remove_dir_all(case.path(RECORDING)).unwrap();
    assert!(note_uploaded(&root, &proof, 8).is_err());
    assert!(!case.path(RECORDING).exists());
}

/// A cleanup's row names no item. Only the time of the act that linked the file
/// here says that they belong together.
#[test]
fn a_row_without_an_item_counts_only_from_the_act_that_linked_the_file() {
    let shown: [(&str, Change, bool); 4] = [
        (
            "a millisecond later",
            |case| {
                case.logged(|row| row["ts"] = json!(row["ts"].as_i64().unwrap() + 1));
            },
            false,
        ),
        (
            "no time",
            |case| {
                case.logged(|row| {
                    row.as_object_mut().unwrap().remove("ts");
                });
            },
            false,
        ),
        (
            "an item that says no act",
            |case| {
                case.change_item(|item| {
                    item.as_object_mut().unwrap().remove("operation");
                });
            },
            false,
        ),
        ("the same", |_| {}, true),
    ];
    for (name, change, wanted) in shown {
        let case = Case::new(Way::Released);
        change(&case);
        assert_eq!(case.proved(), wanted, "{name}");
    }
    // One that was moved here has a row of its own, which names it.
    let case = Case::new(Way::Moved);
    let began = operation_ms(case.item().operation.as_deref().unwrap_or(&case.id));
    case.logged(|row| {
        row["ts"] = json!(began);
        row.as_object_mut().unwrap().remove("item");
    });
    assert!(!case.proved());
}

#[test]
fn an_erase_says_once_which_uploads_were_let_go_of() {
    for way in [Way::Moved, Way::Released] {
        let case = Case::new(way);
        // The same file was uploaded twice, and a waiting offer names one.
        let another = |manifest_id, witness_id| upload(&case.journal, manifest_id, witness_id);
        case.record(&[
            another("noted-first", "witness-first"),
            another(UPLOAD, WITNESS),
        ]);
        case.say(&uploaded_here(
            &case.journal,
            "noted-first",
            "witness-first",
        ));
        let offer = case.mark(&[AUDIO, "second.flac"], MarkState::Marked);
        case.offers(offer);
        // A stop after the row was saved, and the erase again.
        note_erased(&case.journal, &case.item()).unwrap();
        note_erased(&case.journal, &case.item()).unwrap();
        let [said] = &case.said()[..] else {
            panic!("{way:?}: {:?}", case.said());
        };
        assert_eq!(said["name"], AUDIO);
        assert_eq!(said["item"], case.id.as_str());
        assert_eq!(
            said["uploads"],
            json!([
                {"manifest_id": "noted-first", "witness_id": "witness-first"},
                {"manifest_id": UPLOAD, "witness_id": WITNESS},
            ])
        );
        // The offer is of the other file alone now.
        let offers = crate::marks::load(&case.journal).unwrap().marks;
        let left: Vec<_> = offers
            .into_values()
            .map(|mark| mark.proposal.names)
            .collect();
        assert_eq!(left, [["second.flac"]], "{way:?}");

        case.erase().unwrap();
        assert!(!case.in_the_trash());
        assert_eq!(case.said().len(), 1);
        // Whatever takes its name later.
        fs::write(case.path(RECORDING).join(AUDIO), "another").unwrap();
        assert!(case.proved() && case.proves("noted-first", "witness-first"));
        // One id of an upload isn't that upload.
        let log = case.read_log();
        let erased = |name, manifest_id, witness_id| {
            let upload = Upload::new(name, manifest_id, witness_id);
            log.erased_with(&upload).is_some()
        };
        assert!(erased(AUDIO, UPLOAD, WITNESS));
        assert!(!erased(AUDIO, UPLOAD, "witness-first"));
        assert!(!erased(AUDIO, "noted-first", WITNESS));
        assert!(!erased("b.flac", UPLOAD, WITNESS));
    }
}

/// A restart can give the journal's disk another number. An original in the trash
/// is still shown to be let go of then, and so is what its erase says.
#[cfg(unix)]
#[test]
fn an_original_in_the_trash_is_still_let_go_of_after_a_restart() {
    use solstone_core_journal_io::saved_place::saved_before_a_restart;
    let case = Case::new(Way::Moved);
    let root = JournalRoot::open(&case.journal).unwrap();
    for file in [case.log(), case.path(LEDGER)] {
        let text = fs::read_to_string(&file).unwrap();
        fs::write(file, saved_before_a_restart(&root, &text)).unwrap();
    }
    assert!(case.proved());
    case.erase().unwrap();
    assert_eq!(case.said().len(), 1);
    assert!(case.proved());
}

/// A restart can give the journal's disk another number. What an erase said is
/// still of this folder then, and still not of another one.
#[cfg(unix)]
#[test]
fn what_an_erase_said_outlasts_a_restart() {
    use solstone_core_journal_io::saved_place::saved_before_a_restart;
    for (moved, wanted) in [(false, true), (true, false)] {
        let case = Case::new(Way::Moved);
        case.erase().unwrap();
        let root = JournalRoot::open(&case.journal).unwrap();
        let text = fs::read_to_string(case.log()).unwrap();
        fs::write(case.log(), saved_before_a_restart(&root, &text)).unwrap();
        if moved {
            case.copied();
        }
        assert_eq!(case.proved(), wanted, "{moved}");
    }
}

/// While a turn-off, an offload or another job has the journal, what shows that
/// an upload was let go of has to stay. So the erase waits, and nothing is lost.
#[test]
fn an_erase_waits_for_a_busy_recording_and_the_next_sweep_finishes_it() {
    let case = Case::new(Way::Moved);
    let root = Arc::new(JournalRoot::open(&case.journal).unwrap());
    let busy = ActivityLease::try_acquire(root).unwrap();
    let error = case.erase().unwrap_err();
    assert!(
        matches!(&error, TrashError::Io(reason) if reason == RECORDING_BUSY),
        "{error:?}"
    );
    assert_eq!(case.item().state, State::Erasing);
    assert!(case.held().is_file() && case.said().is_empty());
    assert!(case.proved());
    drop(busy);

    let swept = solstone_core_trash::sweep(&case.journal, &[&Originals], Timestamp::now());
    assert_eq!((swept.resumed, swept.failed), (1, Vec::new()));
    assert!(!case.in_the_trash());
    assert_eq!(case.said().len(), 1);
    assert!(case.proved());
}

/// What is wrong here would be wrong every hour, so it doesn't hold the erase up.
#[test]
fn an_erase_goes_on_without_its_row_when_the_journal_cant_be_held() {
    let case = Case::new(Way::Moved);
    let lock = "health/daily-location-admission.lock";
    let _ = fs::remove_file(case.path(lock));
    fs::create_dir_all(case.path(lock)).unwrap();
    case.erase().unwrap();
    assert!(!case.in_the_trash());
    assert!(case.said().is_empty());
    assert!(!case.proved());
}

/// Every hold looks through the whole journal, and most originals were never
/// uploaded.
#[test]
fn an_original_no_upload_is_shown_to_be_of_waits_for_nothing() {
    let changes: [(&str, Change); 3] = [
        ("never uploaded", |case| {
            fs::remove_file(case.path(LEDGER)).unwrap();
        }),
        ("another file was", |case| {
            case.uploaded(|line| {
                line["files"][0]["name"] = json!("b.flac");
                line["files"][0]["archive_path"] = json!("/stage/b.flac");
            });
        }),
        ("by an earlier version", |case| {
            case.uploaded(|line| line["manifest_id"] = json!("upload"));
        }),
    ];
    for (name, change) in changes {
        let case = Case::new(Way::Moved);
        change(&case);
        let root = Arc::new(JournalRoot::open(&case.journal).unwrap());
        let _busy = ActivityLease::try_acquire(root).unwrap();
        case.erase().unwrap();
        assert!(!case.in_the_trash(), "{name}");
        assert!(case.said().is_empty(), "{name}");
    }
}

/// Nothing comes back into a recording that is itself gone or in the trash, and
/// its own erase takes its uploads.
#[test]
fn an_original_of_a_recording_that_is_gone_leaves_nothing_behind() {
    let case = Case::new(Way::Moved);
    fs::remove_dir_all(case.path(RECORDING)).unwrap();
    // So the erase has nothing to wait for either.
    let root = Arc::new(JournalRoot::open(&case.journal).unwrap());
    let _busy = ActivityLease::try_acquire(root).unwrap();
    case.erase().unwrap();
    assert!(!case.in_the_trash());
    assert!(!case.path(RECORDING).exists());
}

#[test]
fn an_operation_says_when_its_act_began() {
    let at: Timestamp = "2026-11-01T09:08:07.065Z".parse().unwrap();
    let operation = solstone_core_removals::OperationId::fresh(at).to_string();
    assert_eq!(operation_ms(&operation), Some(at.as_millisecond()));
    for other in [
        "",
        "20261101T090807Z-00000000",
        "20261101T09080706Z-00000000",
        "20261101T0908070655Z-00000000",
        "20261131T090807065Z-00000000",
        "20261101T090807065-00000000",
        "20261101T090807065Z",
    ] {
        assert_eq!(operation_ms(other), None, "{other}");
    }
}

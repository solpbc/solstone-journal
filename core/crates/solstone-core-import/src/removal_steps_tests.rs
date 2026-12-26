// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What is left where a recording was, what search is told and which days are queued, in the order
//! it happens, for one recording's delete and for an import's.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use solstone_core_retention::made_from::MadeFrom;
use solstone_core_retention::notify::{NotifyError, PruneCounts};
use solstone_core_retention::receipt::{RemovedPath, Target};
use solstone_core_retention::recording_trash::Recordings;
use solstone_core_trash::{Change, Kind};

use super::*;

const NEXT_DAY: &str = "chronicle/20260802/import.audio/090000_300";
const NOTE: &str = "chronicle/20260801/import.evernote/090000_300";
const PEOPLE: &str = "chronicle/20260801/import.linkedin/090000_300";
const MEMORY: &str = "chronicle/20260801/agent.memory/091500_60";

/// Hears what search and the things made from recordings are told, and how often each day had been
/// queued by then. Search can be told to fail.
struct Heard {
    root: PathBuf,
    said: RefCell<Vec<String>>,
    search_fails: Cell<bool>,
}

impl Heard {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            said: RefCell::default(),
            search_fails: Cell::new(false),
        }
    }

    fn say(&self, what: &str, of: impl IntoIterator<Item = String>) {
        let mut of: Vec<String> = of.into_iter().collect();
        of.sort();
        let days = queued(&self.root);
        self.said
            .borrow_mut()
            .push(format!("{what} {} at {days:?}", of.join(" ")));
    }

    fn search(&self) -> Result<(), NotifyError> {
        if self.search_fails.get() {
            return Err(NotifyError {
                reason: "stopped".to_owned(),
            });
        }
        Ok(())
    }

    fn take(&self) -> Vec<String> {
        self.said.take()
    }

    fn act<T>(&self, act: impl FnOnce(&[&dyn Kind]) -> T) -> T {
        let recordings = Recordings::new(self, self);
        let imports = crate::import_trash::Imports::new(self, self);
        act(&[&recordings, &imports])
    }

    fn delete(&self, unit: Unit, paths: &[&str]) -> Result<Item, TrashError> {
        self.act(|kinds| {
            let kind = kinds.iter().find(|kind| kind.handles(&unit)).unwrap();
            let paths = paths.iter().map(|path| (*path).to_owned()).collect();
            solstone_core_trash::detach(
                &self.root,
                *kind,
                unit.clone(),
                Action::SegmentDelete,
                surface(),
                paths,
            )
        })
    }

    fn delete_import(&self) -> Result<Item, TrashError> {
        crate::import_trash::Imports::new(self, self).trash(
            &self.root,
            ID,
            Action::ImportDelete,
            surface(),
        )
    }

    fn recover(&self, id: &str) -> Result<Item, TrashError> {
        self.act(|kinds| {
            solstone_core_trash::attach(&self.root, kinds, id, Action::Recover, surface())
        })
    }

    fn sweep(&self) -> Vec<String> {
        self.act(|kinds| solstone_core_trash::sweep(&self.root, kinds, jiff::Timestamp::now()))
            .failed
    }
}

impl IndexNotify for Heard {
    fn paths_removed(&self, removed: &[RemovedPath]) -> Result<PruneCounts, NotifyError> {
        self.say("gone", removed.iter().map(|gone| gone.as_str().to_owned()));
        self.search().map(|()| PruneCounts::default())
    }

    fn paths_returned(&self, returned: &[String]) -> Result<(), NotifyError> {
        if returned.is_empty() {
            return Ok(());
        }
        self.say("back", returned.iter().cloned());
        self.search()
    }
}

impl MadeFrom for Heard {
    fn forget_recordings(&self, _: &Path, _: &Item) -> Result<(), String> {
        Ok(())
    }

    fn recordings_changed(
        &self,
        _: &Path,
        _: &Item,
        change: Change,
        segments: &[Target],
    ) -> Result<(), String> {
        let places = segments
            .iter()
            .map(|place| format!("{}/{}/{}", place.day, place.stream, place.dir));
        self.say(&format!("{change:?}"), places);
        Ok(())
    }
}

/// How often 2026-08-01 and 2026-08-02 were queued for follow-up.
fn queued(root: &Path) -> [u64; 2] {
    ["20260801", "20260802"].map(|day| {
        match solstone_core_journal_io::read_health_marker(
            root,
            day,
            solstone_core_journal_io::HealthMarkerKind::Stream,
        )
        .unwrap()
        {
            solstone_core_journal_io::HealthMarkerState::Versioned { marker, .. } => {
                marker.generation
            }
            _ => 0,
        }
    })
}

/// The files a deletion marker names, and the item it is for; none where there is no marker.
fn marker(root: &Path, place: &str) -> Option<(Vec<String>, String)> {
    let bytes = fs::read(root.join(place).join("tombstone.json")).ok()?;
    let marker: Value = serde_json::from_slice(&bytes).unwrap();
    let mut files: Vec<String> = serde_json::from_value(marker["manifest"].clone()).unwrap();
    files.sort();
    Some((files, marker["cid"].as_str().unwrap().to_owned()))
}

#[test]
fn a_recordings_marker_names_every_file_and_its_day_is_queued_after_search_hears() {
    let root = journal(&[FIRST]);
    let root = root.path();
    let record = "config/evernote-imports/notebook/notes/one.json";
    write(root, &format!("{NOTE}/note_transcript.md"), b"words");
    let placed = json!({"day": "20260801", "segment": "090000_300", "import_id": OTHER});
    write(root, record, placed.to_string().as_bytes());
    write(root, &format!("{MEMORY}/memory.md"), b"kept");

    let heard = Heard::new(root);
    // The record of a note leaves with it, and its marker says so.
    let note = heard.delete(unit(NOTE), &[NOTE]).unwrap();
    let files = [format!("{NOTE}/note_transcript.md"), record.to_owned()];
    assert_eq!(marker(root, NOTE), Some((files.to_vec(), note.id.clone())));
    assert_eq!(
        heard.take(),
        [
            format!("gone {} {record} at [0, 0]", files[0]),
            "Detached 20260801/import.evernote/090000_300 at [1, 0]".to_owned(),
        ]
    );
    heard.recover(&note.id).unwrap();
    assert_eq!(marker(root, NOTE), None);
    assert_eq!(
        heard.take(),
        [
            format!("back {} {record} at [1, 0]", files[0]),
            "Attached 20260801/import.evernote/090000_300 at [2, 0]".to_owned(),
        ]
    );

    let memory = Unit::Memory {
        day: "20260801".into(),
        segment: "091500_60".into(),
    };
    let memory = heard.delete(memory, &[MEMORY]).unwrap();
    let file = format!("{MEMORY}/memory.md");
    assert_eq!(marker(root, MEMORY), Some((vec![file.clone()], memory.id)));
    assert_eq!(
        heard.take(),
        [
            format!("gone {file} at [2, 0]"),
            "Detached 20260801/agent.memory/091500_60 at [3, 0]".to_owned(),
        ]
    );
}

#[test]
fn an_imports_markers_each_name_their_own_files_and_a_day_is_queued_once() {
    let root = journal(&[FIRST, LAST, NEXT_DAY]);
    let root = root.path();
    let heard = Heard::new(root);
    let item = heard.delete_import().unwrap();
    for place in [FIRST, LAST, NEXT_DAY] {
        let files = vec![format!("{place}/audio.flac")];
        assert_eq!(marker(root, place), Some((files, item.id.clone())));
    }
    let places = [FIRST, LAST, NEXT_DAY].map(|place| place.replace("chronicle/", ""));
    let said = heard.take();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("gone ") && said[0].ends_with(" at [0, 0]"));
    assert_eq!(said[1], format!("Detached {} at [1, 1]", places.join(" ")));
    heard.recover(&item.id).unwrap();
    let said = heard.take();
    assert!(said[0].starts_with("back ") && said[0].ends_with(" at [1, 1]"));
    assert_eq!(said[1], format!("Attached {} at [2, 2]", places.join(" ")));
}

/// A calendar's file in a window another calendar shares: the window stays, so it gets no marker,
/// and its day is queued all the same.
#[test]
fn an_imports_file_in_a_recording_that_stays_leaves_no_marker_there() {
    let root = journal(&[]);
    let root = root.path();
    let shared = "chronicle/20260802/import.ics/090000_300";
    let own = "chronicle/20260801/import.ics/090000_300";
    import(root, ID, "ics", &[own, shared]);
    import(root, OTHER, "ics", &[shared]);
    for id in [ID, OTHER] {
        write(
            root,
            &format!("imports/{id}/manifest.json"),
            br#"{"source_type": "ics"}"#,
        );
        // Its first line says whose it is.
        let line = format!("{{\"import\":\"{id}\"}}\n");
        write(
            root,
            &format!("{shared}/calendar_{id}.jsonl"),
            line.as_bytes(),
        );
    }
    let heard = Heard::new(root);
    let item = heard.delete_import().unwrap();
    assert_eq!(item.refs, [shared]);
    assert!(!root.join(format!("{shared}/calendar_{ID}.jsonl")).exists());
    assert_eq!(marker(root, shared), None);
    let files = vec![format!("{own}/audio.flac")];
    assert_eq!(marker(root, own), Some((files, item.id.clone())));
    let both = "20260801/import.ics/090000_300 20260802/import.ics/090000_300";
    assert_eq!(heard.take()[1], format!("Detached {both} at [1, 1]"));
    heard.recover(&item.id).unwrap();
    assert_eq!(heard.take()[1], format!("Attached {both} at [2, 2]"));
}

#[test]
fn a_list_of_connections_leaves_its_marker_and_never_queues_its_day() {
    let root = journal(&[]);
    let root = root.path();
    import(root, ID, "linkedin", &[PEOPLE]);
    fs::remove_file(root.join(PEOPLE).join("audio.flac")).unwrap();
    let list = format!("{PEOPLE}/connections.jsonl");
    write(root, &list, b"{}\n");
    let heard = Heard::new(root);
    for whole in [false, true] {
        let item = if whole {
            heard.delete_import().unwrap()
        } else {
            heard.delete(unit(PEOPLE), &[PEOPLE]).unwrap()
        };
        let named = Some((vec![list.clone()], item.id.clone()));
        assert_eq!(marker(root, PEOPLE), named, "{whole}");
        heard.recover(&item.id).unwrap();
        let said = heard.take();
        assert_eq!(said.len(), 4, "{said:?}");
        assert!(
            said.iter().all(|said| said.ends_with(" at [0, 0]")),
            "{said:?}"
        );
    }
}

/// A face archive that can't be read stops the delete before its marker, and search that can't be
/// told stops it before its day. Each finishes on the next try.
#[test]
fn a_stop_leaves_the_later_steps_for_the_next_try() {
    for whole in [false, true] {
        let root = journal(&[FIRST, LAST]);
        let root = root.path();
        let person = json!({"id": "a", "name": "Ann", "type": "Person"});
        write(
            root,
            "entities/a/entity.json",
            person.to_string().as_bytes(),
        );
        let faces = "entities/a/faceprints.npz";
        write(root, faces, b"not an archive");
        let heard = Heard::new(root);
        let delete = || {
            if whole {
                heard.delete_import()
            } else {
                heard.delete(unit(FIRST), &[FIRST])
            }
        };
        delete().unwrap_err();
        assert_eq!(marker(root, FIRST), None, "{whole}");
        assert_eq!(heard.take(), Vec::<String>::new(), "{whole}");
        assert_eq!(queued(root), [0, 0]);

        fs::remove_file(root.join(faces)).unwrap();
        heard.search_fails.set(true);
        assert_eq!(heard.sweep().len(), 1);
        let (files, id) = marker(root, FIRST).unwrap();
        assert_eq!(files, [format!("{FIRST}/audio.flac")]);
        assert_eq!(heard.take().len(), 1, "{whole}: only search was told");
        assert_eq!(queued(root), [0, 0]);

        // Something new under the old name before the next try is no part of the delete.
        fs::remove_dir_all(root.join(FIRST)).unwrap();
        write(root, &format!("{FIRST}/audio.flac"), b"newer");
        heard.search_fails.set(false);
        assert_eq!(heard.sweep(), Vec::<String>::new());
        assert_eq!(marker(root, FIRST), None, "{whole}");
        assert_eq!(
            fs::read(root.join(FIRST).join("audio.flac")).unwrap(),
            b"newer"
        );
        let said = heard.take();
        assert!(said[0].starts_with("gone ") && said[1].starts_with("Detached "));
        assert!(said[1].ends_with(" at [1, 0]"), "{said:?}");

        heard.search_fails.set(true);
        heard.recover(&id).unwrap_err();
        assert_eq!(heard.take().len(), 1, "{whole}: only search was told");
        assert_eq!(queued(root), [1, 0]);
        heard.search_fails.set(false);
        assert_eq!(heard.sweep(), Vec::<String>::new());
        assert_eq!(queued(root), [2, 0]);
        assert_eq!(
            fs::read(root.join(FIRST).join("audio.flac")).unwrap(),
            b"sound"
        );
        assert!(solstone_core_trash::list(root).unwrap().is_empty());
    }
}

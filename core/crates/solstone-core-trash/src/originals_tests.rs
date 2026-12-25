// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an erase does with originals waiting in the trash, as it is told
//! before and as it happens.

use super::*;
use crate::tests::tempfile_dir;
use solstone_core_removals::Page;
use std::fs;

const RECORD: &str = "imports/20261101_090000";
const FIRST: &str = "chronicle/20261101/import.document/090000_300";
const LAST: &str = "chronicle/20261101/import.document/093000_300";
/// Named as [`FIRST`] is, and longer.
const LONGER: &str = "chronicle/20261101/import.document/090000_3001";
/// The same time as [`FIRST`], from something else.
const OTHER: &str = "chronicle/20261101/phone/090000_300";
const RELEASED: &str = "released.flac";
const DAMAGED: &str = "damaged.flac";

struct Open;
impl Hold for Open {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Takes anything; a segment of the import needs its record.
struct Any;
impl Kind for Any {
    fn handles(&self, _: &Unit) -> bool {
        true
    }
    fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
        Ok(Box::new(Open))
    }
    fn present(&self, journal: &Path, path: &str) -> bool {
        journal.join(path).exists()
    }
    fn may_be_needed(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Import { .. })
    }
    fn needs(&self, _: &Path, unit: &Unit) -> Vec<String> {
        match unit {
            Unit::Segment { stream, .. } if stream == "import.document" => vec![RECORD.to_owned()],
            _ => Vec::new(),
        }
    }
    fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
        Ok(())
    }
}

fn journal() -> (tempfile_dir::Dir, PathBuf) {
    let dir = tempfile_dir::Dir::new();
    let root = dir.path().to_path_buf();
    fs::create_dir_all(root.join(RECORD)).unwrap();
    for segment in [FIRST, LONGER, LAST, OTHER] {
        fs::create_dir_all(root.join(segment)).unwrap();
        for file in [RELEASED, DAMAGED, "transcript.jsonl"] {
            fs::write(root.join(segment).join(file), b"synthetic").unwrap();
        }
    }
    (dir, root)
}

fn web() -> Surface {
    Surface::Web {
        page: Page::Transcripts,
    }
}

fn place(segment: &str) -> (String, String, String) {
    let parts: Vec<&str> = segment.split('/').collect();
    (parts[1].into(), parts[2].into(), parts[3].into())
}

fn originals(segment: &str, file: &str) -> Unit {
    let (day, stream, segment) = place(segment);
    Unit::Originals {
        day,
        stream,
        segment,
        files: vec![file.into()],
    }
}

/// An original retention released from `segment`, settled in the trash.
fn release(root: &Path, segment: &str) -> String {
    let path = format!("{segment}/{RELEASED}");
    let linked = detach_linked(
        root,
        &Any,
        originals(segment, RELEASED),
        Action::OriginalsRelease,
        web(),
        vec![path.clone()],
        &[],
        None,
    )
    .unwrap();
    fs::remove_file(root.join(path)).unwrap();
    finish_linked(root, &Any, linked).unwrap().unwrap().id
}

/// A damaged original moved out of `segment` on its own.
fn set_aside(root: &Path, segment: &str) -> String {
    detach(
        root,
        &Any,
        originals(segment, DAMAGED),
        Action::OriginalsRelease,
        web(),
        vec![format!("{segment}/{DAMAGED}")],
    )
    .unwrap()
    .id
}

fn trash_segment(root: &Path, segment: &str) -> Item {
    let (day, stream, key) = place(segment);
    detach(
        root,
        &Any,
        Unit::Segment {
            day,
            stream,
            segment: key,
        },
        Action::SegmentDelete,
        web(),
        vec![segment.into()],
    )
    .unwrap()
}

fn asked(root: &Path, homes: &[&str]) -> Result<OriginalsWithin, TrashError> {
    originals_within(root, &[], || {
        Ok(homes.iter().map(|&home| home.to_owned()).collect())
    })
}

fn named(root: &Path, ids: &[&str]) -> Result<OriginalsWithin, TrashError> {
    let ids: Vec<String> = ids.iter().map(|&id| id.to_owned()).collect();
    originals_within(root, &ids, || Ok(Vec::new()))
}

const fn says(goes: bool, stays: bool) -> OriginalsWithin {
    OriginalsWithin { goes, stays }
}

fn erase_now(root: &Path, id: &str) {
    erase(root, &[&Any], id, Action::Erase, web()).unwrap();
}

fn there(root: &Path, id: &str) -> bool {
    item(root, id).unwrap().is_some()
}

/// Break an item's record, as a stop or a failing disk leaves one.
fn break_record(root: &Path, id: &str) {
    fs::write(root.join(TRASH_DIR).join(id).join(ITEM_FILE), b"{").unwrap();
}

/// Told before the recording is trashed and again from the trash, and what the
/// erase then does is what was told.
#[test]
fn what_is_told_is_what_the_erase_does() {
    for (released, damaged) in [(false, false), (true, false), (false, true), (true, true)] {
        let (_dir, root) = journal();
        let goes = released.then(|| release(&root, FIRST));
        let stays = damaged.then(|| set_aside(&root, FIRST));
        // Other recordings from the same time keep theirs, and say nothing.
        let others = [LONGER, OTHER].map(|other| [release(&root, other), set_aside(&root, other)]);
        let told = says(released, damaged);
        assert_eq!(asked(&root, &[FIRST]).unwrap(), told);
        let recording = trash_segment(&root, FIRST);
        assert_eq!(named(&root, &[&recording.id]).unwrap(), told);
        erase_now(&root, &recording.id);
        assert!(goes.is_none_or(|id| !there(&root, &id)));
        assert!(stays.is_none_or(|id| there(&root, &id)));
        assert!(others.iter().flatten().all(|id| there(&root, id)));
    }
}

/// An erase that takes what needs it takes the originals released from that.
#[test]
fn originals_of_a_segment_erased_with_its_import_are_told() {
    let (_dir, root) = journal();
    let goes = release(&root, FIRST);
    let stays = set_aside(&root, FIRST);
    let first = trash_segment(&root, FIRST);
    assert_eq!(asked(&root, &[LAST]).unwrap(), says(false, false));
    assert_eq!(asked(&root, &[RECORD, LAST]).unwrap(), says(true, true));
    let import = detach(
        &root,
        &Any,
        Unit::Import {
            source: "audio".into(),
            id: "20261101_090000".into(),
        },
        Action::SegmentDelete,
        web(),
        vec![RECORD.into(), LAST.into()],
    )
    .unwrap();
    assert_eq!(named(&root, &[&import.id]).unwrap(), says(true, true));
    erase_now(&root, &import.id);
    assert!(!there(&root, &first.id) && !there(&root, &goes) && there(&root, &stays));
}

/// Originals picked with their recording are erased as themselves.
#[test]
fn an_original_erased_as_itself_is_not_told_again() {
    let (_dir, root) = journal();
    let released = release(&root, FIRST);
    let damaged = set_aside(&root, FIRST);
    let recording = trash_segment(&root, FIRST).id;
    let told = |ids: &[&str]| named(&root, ids).unwrap();
    assert_eq!(told(&[&recording, &released]), says(false, true));
    assert_eq!(told(&[&recording, &damaged]), says(true, false));
    assert_eq!(told(&[&recording, &released, &damaged]), says(false, false));
    // One that has left the trash since says nothing.
    assert_eq!(told(&["20261101-gone"]), says(false, false));
}

/// A record that can't be read could be anything from the recording, so the
/// answer waits; one of another recording's changes nothing.
#[test]
fn a_record_that_cannot_be_read_stops_only_the_answer_it_could_change() {
    let (_dir, root) = journal();
    release(&root, FIRST);
    set_aside(&root, OTHER);
    break_record(&root, &release(&root, LAST));
    assert_eq!(asked(&root, &[FIRST]).unwrap(), says(true, false));
    assert_eq!(asked(&root, &[OTHER]).unwrap(), says(false, true));
    let refused = asked(&root, &[FIRST, LAST]).unwrap_err();
    // What went wrong with it, for the owner to open.
    assert!(refused.cause().starts_with("item "), "{refused:?}");
    // A whole recording trashed from there before counts the same.
    let (_dir, root) = journal();
    break_record(&root, &trash_segment(&root, OTHER).id);
    assert!(asked(&root, &[OTHER]).is_err());
    assert_eq!(asked(&root, &[FIRST]).unwrap(), says(false, false));
}

/// One still moving isn't settled either way; one already being erased is no
/// longer waiting.
#[test]
fn an_original_part_way_through_a_step_is_not_guessed_at() {
    let (_dir, root) = journal();
    let id = release(&root, FIRST);
    let mut moving = read_item(&root, &id).unwrap().unwrap();
    for state in [State::Detaching, State::Attaching] {
        moving.state = state;
        publish(&root, &moving).unwrap();
        let refused = asked(&root, &[FIRST]);
        assert!(matches!(refused, Err(TrashError::InFlight)), "{refused:?}");
        assert_eq!(asked(&root, &[LAST]).unwrap(), says(false, false));
    }
    moving.state = State::Erasing;
    publish(&root, &moving).unwrap();
    assert_eq!(asked(&root, &[FIRST]).unwrap(), says(false, false));
}

/// What an erase would take can be slow to work out, so it is only asked when
/// something in the trash could count.
#[test]
fn nothing_waiting_answers_without_reading_the_journal() {
    let (_dir, root) = journal();
    let read = std::cell::Cell::new(0);
    let ask = || {
        originals_within(&root, &[], || {
            read.set(read.get() + 1);
            Ok(vec![FIRST.to_owned()])
        })
        .unwrap()
    };
    trash_segment(&root, LAST);
    assert_eq!((ask(), read.get()), (says(false, false), 0));
    release(&root, FIRST);
    assert_eq!((ask(), read.get()), (says(true, false), 1));
}

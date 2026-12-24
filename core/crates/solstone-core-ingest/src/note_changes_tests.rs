// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

const NOON: i64 = 1_795_521_600_000;

fn note(path: &str, text: &str, changed_at_ms: i64) -> NoteState {
    NoteState {
        path: path.to_owned(),
        text: text.to_owned(),
        content_hash: text.to_owned(),
        changed_at_ms,
    }
}

/// An upload to a journal holding these notes. `damaged.md` can't be read.
fn upload(
    held: Vec<NoteState>,
) -> NoteChanges<impl Fn(&str, &str) -> Result<Option<NoteState>, String>> {
    NoteChanges::new(move |_, path| match path {
        "damaged.md" => Err("damaged".to_owned()),
        _ => Ok(held.iter().find(|note| note.path == path).cloned()),
    })
}

fn said<R, E>(changes: &NoteChanges<R>, known: &[StoredRename]) -> String
where
    R: Fn(&str, &str) -> Result<Option<NoteState>, E>,
{
    changes
        .transcript(|_| known, &Message::NoteRemoved)
        .map(Document::into_text)
        .unwrap_or_default()
}

fn saved<R>(changes: &NoteChanges<R>, path: &str) -> Option<String> {
    let note = changes.notes[&key("p", path)].as_ref();
    note.map(|note| note.text.clone())
}

fn rename(from: &str, to: &str, at_ms: i64) -> StoredRename {
    StoredRename {
        from: from.to_owned(),
        to: to.to_owned(),
        at_ms,
    }
}

#[test]
fn entries_are_in_time_order_and_by_path_at_one_moment() {
    let mut changes = upload(vec![]);
    for (path, at) in [("b.md", 1), ("a.md", 1), ("c.md", 0)] {
        changes
            .written("p", note(path, "text\n", NOON + at))
            .unwrap();
    }
    let memory = said(&changes, &[]);
    let paths: Vec<_> = memory
        .lines()
        .filter_map(|line| line.strip_prefix("Source: "))
        .collect();
    assert_eq!(paths, ["c.md", "a.md", "b.md"]);
}

#[test]
fn a_rename_explains_link_edits_up_to_a_day_either_side() {
    let known = [rename("Alex.md", "Al.md", NOON)];
    for (after, explained) in [
        (RENAME_MEMORY_MS, true),
        (RENAME_MEMORY_MS + 1, false),
        (-RENAME_MEMORY_MS, true),
        (-RENAME_MEMORY_MS - 1, false),
    ] {
        let mut changes = upload(vec![note("n.md", "See [[Alex]].\n", 0)]);
        let edit = note("n.md", "See [[Al]].\n", NOON + after);
        assert!(changes.written("p", edit).unwrap());
        assert_eq!(said(&changes, &known).is_empty(), explained, "{after}");
        assert_eq!(saved(&changes, "n.md").unwrap(), "See [[Al]].\n");
    }
}

#[test]
fn renames_are_held_for_a_day_from_the_latest() {
    let mut held = vec![
        rename("a.md", "b.md", NOON - RENAME_MEMORY_MS - 1),
        rename("c.md", "d.md", NOON - RENAME_MEMORY_MS),
    ];
    remember_renames(&mut held, vec![rename("e.md", "f.md", NOON)]);
    let from: Vec<_> = held.iter().map(|rename| &rename.from[..]).collect();
    assert_eq!(from, ["c.md", "e.md"]);
}

#[test]
fn a_change_as_old_as_the_note_held_counts_and_an_older_one_does_not() {
    for (at, counts) in [(NOON, true), (NOON - 1, false)] {
        let mut changes = upload(vec![note("a.md", "one\n", NOON)]);
        let edit = note("a.md", "two\n", at);
        assert_eq!(changes.written("p", edit).unwrap(), counts);
        assert_eq!(changes.notes.is_empty(), !counts);

        let mut changes = upload(vec![note("a.md", "one\n", NOON)]);
        let moved = changes.renamed("p", "a.md", note("b.md", "one\n", at));
        assert!(matches!(moved, Ok(Renamed::Applied(changed)) if changed == counts));
        assert_eq!(changes.notes.is_empty(), !counts);
        assert_eq!(changes.renames.is_empty(), !counts);
    }
}

#[test]
fn a_change_follows_its_note_through_renames() {
    let mut changes = upload(vec![note("a.md", "one\n", 0)]);
    let steps = ["one\ntwo\n", "one\ntwo\n", "one\nthree\n"];
    changes.written("p", note("a.md", steps[0], NOON)).unwrap();
    for (from, to) in [("a.md", "b.md"), ("b.md", "c.md")] {
        let moved = changes.renamed("p", from, note(to, steps[1], NOON + 1));
        assert!(matches!(moved, Ok(Renamed::Applied(true))));
    }
    changes
        .written("p", note("c.md", steps[2], NOON + 2))
        .unwrap();
    assert_eq!(
        said(&changes, &[]),
        "## c\nSource: c.md\nrenamed from a.md\n\nthree\n"
    );
    // Removed, it goes by the name it had before the upload.
    changes.removed("p", "c.md", NOON + 3).unwrap();
    assert_eq!(
        said(&changes, &[]),
        "## a\nSource: a.md\nno longer in the vault\n"
    );
    assert!(changes.notes.values().all(Option::is_none));
}

#[test]
fn a_note_removed_and_then_renamed_is_only_renamed() {
    let mut changes = upload(vec![note("a.md", "one\n", 0)]);
    changes.removed("p", "a.md", NOON).unwrap();
    let moved = changes.renamed("p", "a.md", note("b.md", "one\n", NOON + 1));
    assert!(matches!(moved, Ok(Renamed::Applied(true))));
    assert_eq!(
        said(&changes, &[]),
        "## b\nSource: b.md\nrenamed from a.md\n"
    );
}

#[test]
fn a_blank_note_or_one_gone_by_the_end_says_nothing_at_first_sight() {
    let mut changes = upload(vec![]);
    changes.written("p", note("blank.md", " \n", NOON)).unwrap();
    changes
        .written("p", note("brief.md", "text\n", NOON))
        .unwrap();
    changes.removed("p", "brief.md", NOON + 1).unwrap();
    assert_eq!(said(&changes, &[]), "");
    assert_eq!(saved(&changes, "blank.md").unwrap(), " \n");
    assert_eq!(saved(&changes, "brief.md"), None);
}

#[test]
fn a_rename_reads_only_the_path_it_came_from() {
    let mut changes = upload(vec![note("a.md", "one\n", 0)]);
    let moved = changes.renamed("p", "a.md", note("damaged.md", "one\n", NOON));
    assert!(matches!(moved, Ok(Renamed::Applied(true))));
    let moved = changes.renamed("p", "unknown.md", note("b.md", "one\n", NOON));
    assert!(matches!(moved, Ok(Renamed::NotHeld(note)) if note.path == "b.md"));
    let mut changes = upload(vec![]);
    let moved = changes.renamed("p", "damaged.md", note("b.md", "one\n", NOON));
    assert!(moved.is_err());
}

#[test]
fn a_note_renamed_to_the_path_it_has_is_kept() {
    let mut changes = upload(vec![note("a.md", "one\n", 0)]);
    let moved = changes.renamed("p", "a.md", note("a.md", "one\n", NOON));
    assert!(matches!(moved, Ok(Renamed::Applied(true))));
    assert_eq!(saved(&changes, "a.md").unwrap(), "one\n");
}

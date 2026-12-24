// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::PathBuf;

use serde_json::Value;
use solstone_core_format::stored_markdown::{Message, display_receipt_path};

use super::*;

const DAY: &str = "20261118";
const STREAM: &str = "import.example";

fn write(segment: &str, name: &str, body: &str) -> Write {
    let mut text = Document::default();
    text.push_str(body);
    Write {
        day: DAY.to_owned(),
        segment: segment.to_owned(),
        entry: NoteEntry {
            path: format!("{name}.md"),
            status: None,
            body: text,
        },
    }
}

fn hold(journal: &Path, segment: &str, text: &str) -> PathBuf {
    let dir = stream_segment_dir(journal, DAY, STREAM, segment);
    fs::create_dir_all(&dir).unwrap();
    let transcript = dir.join(NOTE_TRANSCRIPT_FILE);
    fs::write(&transcript, text).unwrap();
    transcript
}

fn spans(file: &PlannedFile) -> Vec<Value> {
    let receipt: Value = serde_json::from_slice(file.display_receipt.as_ref().unwrap()).unwrap();
    receipt["spans"].as_array().unwrap().clone()
}

#[test]
fn recordings_come_in_the_order_they_first_appear_and_hold_all_their_notes() {
    let journal = tempfile::tempdir().unwrap();
    let files = compose(
        journal.path(),
        STREAM,
        &[
            write("124000_300", "Late", "later on"),
            write("120000_300", "Morning", "first words"),
            write("124000_300", "Kettle", "beside the late one"),
        ],
    )
    .unwrap();

    let seen: Vec<_> = files
        .iter()
        .map(|f| (f.segment.as_str(), f.units))
        .collect();
    assert_eq!(seen, [("124000_300", 2), ("120000_300", 1)]);
    let late = files[0].contents.find("later on").unwrap();
    assert!(late < files[0].contents.find("beside the late one").unwrap());
    assert!(!files[0].contents.contains("first words"));
}

#[test]
fn a_note_goes_after_what_the_transcript_holds() {
    for held in ["## Older\n\nkept words\n", "## Older\n\nkept words"] {
        let journal = tempfile::tempdir().unwrap();
        hold(journal.path(), "120000_300", held);
        let files = compose(
            journal.path(),
            STREAM,
            &[write("120000_300", "Morning", "first words")],
        )
        .unwrap();
        let added = files[0].contents.strip_prefix(held.trim_end()).unwrap();
        assert!(added.starts_with("\n\n## Morning\n"), "{added:?}");
        assert!(added.ends_with("first words\n"), "{added:?}");
    }
}

#[test]
fn an_empty_missing_or_removed_transcript_starts_fresh() {
    let notes = [write("120000_300", "Morning", "first words")];
    let nowhere = tempfile::tempdir().unwrap();
    let fresh = compose(nowhere.path(), STREAM, &notes).unwrap();

    let empty = tempfile::tempdir().unwrap();
    hold(empty.path(), "120000_300", "");
    assert_eq!(compose(empty.path(), STREAM, &notes).unwrap(), fresh);

    let missing = tempfile::tempdir().unwrap();
    fs::remove_file(hold(missing.path(), "120000_300", "")).unwrap();
    assert_eq!(compose(missing.path(), STREAM, &notes).unwrap(), fresh);

    let removed = tempfile::tempdir().unwrap();
    let transcript = hold(removed.path(), "120000_300", "## Older\n\nremoved words\n");
    fs::write(transcript.with_file_name("tombstone.json"), "{}").unwrap();
    assert!(!segment_live(removed.path(), DAY, STREAM, "120000_300").unwrap());
    assert_eq!(compose(removed.path(), STREAM, &notes).unwrap(), fresh);
}

#[test]
fn a_receipt_keeps_the_earlier_spans_where_they_were() {
    let journal = tempfile::tempdir().unwrap();
    let first = compose(
        journal.path(),
        STREAM,
        &[write("120000_300", "Morning", "first words")],
    )
    .unwrap()
    .remove(0);
    let transcript = hold(journal.path(), "120000_300", &first.contents);
    let receipt = display_receipt_path(&transcript);
    fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    fs::write(receipt, first.display_receipt.as_ref().unwrap()).unwrap();

    let mut edit = write("120000_300", "Morning", "first wide words");
    let mut status = Document::default();
    status.push_message(Message::NoteEdited);
    edit.entry.status = Some(status);
    let second = compose(journal.path(), STREAM, &[edit]).unwrap().remove(0);

    let (earlier, now) = (spans(&first), spans(&second));
    assert!(!earlier.is_empty());
    assert_eq!(now[..earlier.len()], earlier[..]);
    // The added note's source line and its "edited" line.
    assert_eq!(now.len(), earlier.len() + 2);
    let start = usize::try_from(now[earlier.len()]["start"].as_u64().unwrap()).unwrap();
    assert!(start >= first.contents.len());
}

#[test]
fn a_note_with_no_place_yet_is_live() {
    let journal = tempfile::tempdir().unwrap();
    assert!(segment_live(journal.path(), "", STREAM, "120000_300").unwrap());
    assert!(segment_live(journal.path(), DAY, STREAM, "").unwrap());
    assert!(!segment_live(journal.path(), DAY, STREAM, "120000_300").unwrap());
}

/// The folder's own name fits in a file name, and the name a removal under way gives it doesn't,
/// so asking about the removal fails.
#[cfg(unix)]
#[test]
fn a_deletion_state_that_cannot_be_read_stops_the_plan() {
    let journal = tempfile::tempdir().unwrap();
    let segment = "1".repeat(250);
    let transcript = hold(journal.path(), &segment, "## Older\n\nkept words\n");
    assert!(segment_live(journal.path(), DAY, STREAM, &segment).is_err());
    assert!(
        compose(
            journal.path(),
            STREAM,
            &[write(&segment, "Morning", "first words")]
        )
        .is_err()
    );
    assert_eq!(
        fs::read_to_string(transcript).unwrap(),
        "## Older\n\nkept words\n"
    );
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Notes an import adds to a recording's `note_transcript.md`.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use solstone_core_format::obsidian::{NOTE_TRANSCRIPT_FILE, NoteEntry, render_transcript_document};
use solstone_core_format::stored_markdown::Document;
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state, stream_segment_dir};

/// A rendered `note_transcript.md` for one recording.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedFile {
    pub day: String,
    pub segment: String,
    pub contents: String,
    pub units: u64,
    pub display_receipt: Option<Vec<u8>>,
}

/// A note, or an edit to one, and the recording it goes in.
pub(crate) struct Write {
    pub(crate) day: String,
    pub(crate) segment: String,
    pub(crate) entry: NoteEntry<Document>,
}

/// Render each recording's notes after what its transcript already holds, in the order the
/// recordings first appear in `writes`.
///
/// The result replaces the transcript, so `stream` must be the one it will be saved to: in any
/// other, the notes already there aren't found. A transcript that can't be read counts as missing.
pub(crate) fn compose(
    journal: &Path,
    stream: &str,
    writes: &[Write],
) -> Result<Vec<PlannedFile>, String> {
    let mut order = Vec::new();
    let mut groups: HashMap<(String, String), Vec<NoteEntry<Document>>> = HashMap::new();
    for write in writes {
        let key = (write.day.clone(), write.segment.clone());
        if !groups.contains_key(&key) {
            order.push(key.clone());
        }
        groups.entry(key).or_default().push(write.entry.clone());
    }
    let mut files = Vec::new();
    for key in order {
        let entries = groups.remove(&key).unwrap_or_default();
        let transcript_path =
            stream_segment_dir(journal, &key.0, stream, &key.1).join(NOTE_TRANSCRIPT_FILE);
        let prior = if segment_live(journal, &key.0, stream, &key.1)? {
            fs::read_to_string(&transcript_path).ok()
        } else {
            None
        };
        let doc = match prior {
            Some(body) if !body.is_empty() => {
                let mut doc = Document::resume_existing(journal, &transcript_path, body);
                for entry in &entries {
                    if !doc.ends_with('\n') {
                        doc.push_str("\n");
                    }
                    doc.push_str("\n");
                    let rendered = render_transcript_document(std::slice::from_ref(entry));
                    doc.push_document(&rendered);
                }
                doc
            }
            _ => render_transcript_document(&entries),
        };
        let display_receipt = match doc.display_receipt_bytes() {
            Ok(bytes) => bytes,
            Err(error) => {
                log::warn!("note transcript display metadata unavailable: {error}");
                None
            }
        };
        files.push(PlannedFile {
            day: key.0,
            segment: key.1,
            contents: doc.into_text(),
            units: u64::try_from(entries.len()).unwrap_or(0),
            display_receipt,
        });
    }
    Ok(files)
}

/// Whether the recording a note was placed in is still there. A note with no place yet counts as
/// live. Unlike [`solstone_core_segment::segment_live`], a deletion state that can't be read is an
/// error, so nothing is written over a recording in doubt.
pub(crate) fn segment_live(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Result<bool, String> {
    if day.is_empty() || segment.is_empty() {
        return Ok(true);
    }
    let dir = stream_segment_dir(journal, day, stream, segment);
    if !dir.is_dir() {
        return Ok(false);
    }
    match owner_deletion_state(&dir) {
        Ok(OwnerDeletionState::Live) => Ok(true),
        Ok(_) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
#[path = "note_transcript_tests.rs"]
mod tests;

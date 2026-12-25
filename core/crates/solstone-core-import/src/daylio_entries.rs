// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The entries Daylio imports keep, one file each, and what of them can be read.
//!
//! A note is written from the entries placed in it, and can be the only copy left of one that
//! can't be read. So a delete asks here before it moves anything, and the step that writes a note
//! again asks the same question of the same reader.

use std::path::Path;

/// Where the entries are, in the journal.
pub const DAYLIO_ENTRIES_REL: &str = "config/daylio-imports/entries";

/// A tracked historical diary occurrence stored in the in-memory ledger.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Occurrence {
    pub id: String,
    pub fingerprint: String,
    pub ordinal: usize,
    pub source_civil_date: String,
    pub source_civil_minute: String,
    pub display_date: String,
    pub display_weekday: String,
    pub display_clock: String,
    pub source_zone_name: String,
    pub fold_side: Option<String>,
    pub journal_zone_name: String,
    pub journal_day: String,
    pub segment_key: String,
    pub window_start_epoch: i64,
    pub mood: String,
    pub activities: String,
    pub title: String,
    pub body: String,
    pub extras: Vec<(String, String)>,
    pub edit_lineage: Vec<String>,
}

/// A stored occurrence record in `config/daylio-imports/entries/<fingerprint>_<ordinal>.json`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredOccurrence {
    pub day: String,
    pub segment: String,
    pub import_id: String,
    #[serde(flatten)]
    pub occurrence: Occurrence,
}

/// Whose an entry is and the note it belongs in.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Place {
    pub import_id: String,
    pub day: String,
    pub segment: String,
}

/// What one entry's file gives.
#[derive(Clone, Debug)]
pub enum Entry {
    /// All of it.
    Whole(Box<StoredOccurrence>),
    /// Its place, and why the rest can't be read.
    PlaceOnly(Place, String),
    /// Nothing, and why.
    Unreadable(String),
}

/// Every entry's file, by name, in no order, with a log line for each that can't be read whole.
/// An error is the folder's own: it isn't there, or can't be listed.
pub fn read_entries(journal: &Path) -> std::io::Result<Vec<(String, Entry)>> {
    let mut entries = Vec::new();
    for listed in std::fs::read_dir(journal.join(DAYLIO_ENTRIES_REL))? {
        let path = match listed {
            Ok(listed) => listed.path(),
            Err(error) => {
                let why = format!("{DAYLIO_ENTRIES_REL}: {error}");
                entries.push((String::new(), Entry::Unreadable(why)));
                continue;
            }
        };
        // `operation.json` is an import's own marker, not an entry.
        if path.extension().is_none_or(|ext| ext != "json")
            || path.file_stem().is_some_and(|stem| stem == "operation")
        {
            continue;
        }
        let (name, entry) = match path.file_name().and_then(|name| name.to_str()) {
            Some(name) => (name.to_owned(), read_entry(&path)),
            // What can't be named can't be moved.
            None => (
                String::new(),
                Entry::Unreadable(format!("{}: not a name it can move by", path.display())),
            ),
        };
        if let Entry::PlaceOnly(_, why) | Entry::Unreadable(why) = &entry {
            log::warn!("a Daylio entry can't be read whole: {why}");
        }
        entries.push((name, entry));
    }
    Ok(entries)
}

fn read_entry(path: &Path) -> Entry {
    let failed = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => return Entry::Unreadable(failed(&error)),
    };
    match serde_json::from_slice(&bytes) {
        Ok(entry) => Entry::Whole(entry),
        Err(error) => match serde_json::from_slice(&bytes) {
            Ok(place) => Entry::PlaceOnly(place, failed(&error)),
            Err(_) => Entry::Unreadable(failed(&error)),
        },
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keep the text search reads for a watched folder in step with its record.
//!
//! `talents/screen_text.md` holds lines rendered from the segment's
//! `talents/folder_activity.json`. When the way they are rendered changes, the
//! lines already stored don't. This renders them again from the record, which
//! it never changes, and leaves recognized text in the same file as it is.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;

use solstone_core_format::folder::{
    FOLDER_ACTIVITY_FILE, StoredFolderActivity, extract_non_folder_screen_text,
    merge_folder_activity_with_screen_text,
};
use solstone_core_journal_io::paths::{PathOrDay, read_day_segments};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use solstone_core_segment::output_attempt::SegmentMutation;
use solstone_core_segment::{LockOptions, SegmentError, is_folder_stream, list_days};
use solstone_core_system::segment_publication;

#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct FolderTextReport {
    pub rewritten: usize,
    /// Being written by something else; the next run looks again.
    pub busy: usize,
    /// Days, folders and segments that couldn't be read or rewritten.
    pub failed: usize,
    pub first_failure: Option<String>,
}

impl FolderTextReport {
    fn fail(&mut self, path: &Path, error: impl std::fmt::Display) {
        self.failed += 1;
        self.first_failure
            .get_or_insert_with(|| format!("{}: {error}", path.display()));
    }
}

/// Render every folder segment's lines again and rewrite the ones that differ.
/// Whatever can't be read is counted and the rest still runs. Stops between
/// segments when `checkpoint` says so.
pub(crate) fn refresh_folder_text(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FolderTextReport, SegmentError> {
    let mut report = FolderTextReport::default();
    let known: RefCell<HashMap<String, bool>> = RefCell::default();
    let is_folder = |stream: &OsStr| {
        stream.to_str().is_some_and(|stream| {
            *known
                .borrow_mut()
                .entry(stream.to_owned())
                .or_insert_with(|| is_folder_stream(journal, stream))
        })
    };
    for (_, day_dir) in list_days(journal)? {
        let day = match read_day_segments(journal, PathOrDay::Directory(&day_dir), is_folder) {
            Ok(day) => day,
            Err(error) => {
                report.fail(&day_dir, error);
                continue;
            }
        };
        for (path, error) in &day.unread {
            report.fail(path, error);
        }
        for segment in &day.segments {
            // Segments outside any stream folder are listed whatever is asked.
            if segment.stream().is_direct() {
                continue;
            }
            if checkpoint().is_err() {
                return Ok(report);
            }
            match refresh_segment(journal, segment.path()) {
                Ok(true) => report.rewritten += 1,
                Ok(false) => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => report.busy += 1,
                Err(error) => report.fail(segment.path(), error),
            }
        }
    }
    Ok(report)
}

/// Whether the segment's text was rewritten. `WouldBlock` means something else
/// is writing the segment.
fn refresh_segment(journal: &Path, segment: &Path) -> io::Result<bool> {
    let talents = segment.join("talents");
    if newer_text(&talents)?.is_none() {
        return Ok(false);
    }
    // Ingest and recognition write both files under this same exclusion, so
    // what was read before holding it may already be old.
    let now = LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    };
    let _exclusion = SegmentMutation::acquire(segment, now)?;
    let Some((stored, text)) = newer_text(&talents)? else {
        return Ok(false);
    };
    let path = talents.join("screen_text.md");
    let private = AtomicWriteOptions { mode: Some(0o600) };
    atomic_replace(&path, text.as_bytes(), private).map_err(io::Error::other)?;
    if let Err(error) = solstone_core_indexer_todo::enqueue_path(journal, &path) {
        log::warn!("folder text indexer enqueue failed: {error}");
    } else if let Err(error) = segment_publication::carry_rewrite(
        journal,
        segment,
        &path,
        stored.as_bytes(),
        text.as_bytes(),
    ) {
        log::warn!("folder text publication left behind: {error}");
    }
    Ok(true)
}

/// What is stored and what the record gives now, when they differ.
fn newer_text(talents: &Path) -> io::Result<Option<(String, String)>> {
    let activity: StoredFolderActivity = match std::fs::read(talents.join(FOLDER_ACTIVITY_FILE)) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    // A record with nothing in it can't speak for lines that are there.
    if activity.events.is_empty() {
        return Ok(None);
    }
    let stored = match std::fs::read_to_string(talents.join("screen_text.md")) {
        Ok(stored) => stored,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let text =
        merge_folder_activity_with_screen_text(&activity, &extract_non_folder_screen_text(&stored));
    Ok((text != stored).then_some((stored, text)))
}

#[cfg(test)]
#[path = "folder_text_tests.rs"]
mod tests;

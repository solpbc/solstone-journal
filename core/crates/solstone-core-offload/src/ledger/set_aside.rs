// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Lines cut from the record, and the copies kept of them.
//!
//! [`super::writer`] settles an unfinished last line so that the rest of the
//! record can be used, and keeps its bytes in a file of its own beside it. An
//! append that stopped leaves such a line, and nothing had acted on it. So does
//! a day file that lost its end later, to a full disk under a copy of the
//! journal say, and then the line, or one behind it, may have named the only
//! copy of a recording. The two look the same, so while a copy is there a
//! turn-off doesn't delete the backup on the record's word, and what an owner
//! reads about their backup says that it may be missing something.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
use solstone_core_journal_io::media::MediaDirectory;
use solstone_core_journal_io::paths::SegmentLayout;
use solstone_core_retention::archive_catalog::codec::component;
use solstone_core_retention::brought_back::discover;

/// Not a `.jsonl` name: every reader refuses one in this folder that isn't a day.
const ENDING: &str = "-cut.txt";

/// What a line cut from `day` is kept as.
#[cfg(any(unix, windows))]
pub(super) fn name(day: &str) -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    format!("{day}{SET_ASIDE_MARKER}{seconds}{ENDING}")
}

/// Whether a file in the record's folder is a copy of a line cut from it.
pub(crate) fn is_copy(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name.contains(SET_ASIDE_MARKER) && name.ends_with(ENDING)
}

/// Every such file in a folder, as a pattern `restic find` reads.
pub(crate) fn pattern() -> String {
    format!("*{SET_ASIDE_MARKER}*{ENDING}")
}

/// The folder the record is in. `None` when this journal has none.
pub(super) fn folder(root: &Arc<JournalRoot>) -> io::Result<Option<Arc<MediaDirectory>>> {
    let mut directory = MediaDirectory::open(Arc::clone(root), Path::new(""))?;
    for name in ["health", "offload"] {
        let Some(child) = directory.open_child(OsStr::new(name))? else {
            return Ok(None);
        };
        directory = child;
    }
    Ok(Some(directory))
}

/// Whether a line was ever cut from this record. A folder that can't be listed
/// may hold one.
pub(crate) fn any(root: &Arc<JournalRoot>) -> bool {
    let entries = match folder(root) {
        Ok(Some(folder)) => folder.entries(usize::MAX),
        Ok(None) => return false,
        Err(_) => return true,
    };
    let Ok(Some(entries)) = entries else {
        return true;
    };
    entries.iter().any(|entry| is_copy(&entry.name))
}

/// Whether every file a whole line names is on disk at the size it gives.
pub(super) fn on_disk(root: &Arc<JournalRoot>, day: &str, line: &[u8]) -> bool {
    serde_json::from_slice(line).is_ok_and(|line| {
        recording(root, day, &line)
            .is_some_and(|(folder, files)| files.iter().all(|file| file.on_disk(&folder)))
    })
}

struct Named {
    name: String,
    bytes: u64,
}

impl Named {
    fn on_disk(&self, folder: &Path) -> bool {
        std::fs::symlink_metadata(folder.join(&self.name))
            .is_ok_and(|found| found.is_file() && found.len() == self.bytes)
    }
}

/// The recording a line is about and the files it names. `None` when it doesn't
/// say, or doesn't give a file's size.
fn recording(root: &Arc<JournalRoot>, day: &str, line: &Value) -> Option<(PathBuf, Vec<Named>)> {
    let binding = &line["binding"];
    let (stream, dir, layout, files) = if binding.is_null() {
        let at = (&line["stream"], &line["segment_dir"], &line["layout"]);
        (at.0, at.1, at.2, &line["files"])
    } else {
        let target = &binding["target"];
        let at = (&target["stream"], &target["dir"], &binding["layout"]);
        (at.0, at.1, at.2, &binding["files"])
    };
    let plain = |value: &Value| {
        value
            .as_str()
            .filter(|name| component(name))
            .map(str::to_owned)
    };
    let stream = plain(stream)?;
    let folder = if let Some(dir) = plain(dir) {
        let day = root.canonical_path().join("chronicle").join(day);
        match serde_json::from_value(layout.clone()).ok()? {
            SegmentLayout::Direct => day.join(dir),
            SegmentLayout::Named => day.join(stream).join(dir),
        }
    } else {
        // An older line names only the segment: the one folder it can mean.
        let key = plain(&line["segment"])?;
        let segments = discover(root, day).ok()?;
        let mut matching = segments.iter().filter(|segment| {
            segment
                .locator_identity()
                .is_ok_and(|identity| identity.stream == stream && identity.key == key)
        });
        let (Some(segment), None) = (matching.next(), matching.next()) else {
            return None;
        };
        segment.path().to_owned()
    };
    let files = files
        .as_array()
        .filter(|files| !files.is_empty())?
        .iter()
        .map(|file| {
            Some(Named {
                name: plain(&file["name"])?,
                bytes: file["bytes"].as_u64()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((folder, files))
}

#[cfg(test)]
mod tests;

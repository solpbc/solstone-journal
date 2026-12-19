// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Classify the images behind an activity without guessing from its ID.

use serde_json::{Map, Value};
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSegmentKind {
    Photo,
    Screenshot,
    Other,
}

fn classify_image_segment(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> ImageSegmentKind {
    if !solstone_core_journal_io::is_day_key(day)
        || segment.is_empty()
        || segment.contains('/')
        || segment.contains('\\')
        || segment == "."
        || segment == ".."
    {
        return ImageSegmentKind::Other;
    }
    for prefix in ["chronicle/", ""] {
        let rel = format!("{prefix}{day}/{stream}/{segment}");
        let Ok(dir) = solstone_core_journal_io::contained_path(journal_root, &rel) else {
            continue;
        };
        let Ok(Some(entries)) = solstone_core_journal_io::list_dir_entries_bounded(&dir, 64) else {
            continue;
        };
        let mut has_photo = false;
        let mut has_screenshot = false;
        for entry in entries {
            if entry.kind != solstone_core_journal_io::DirEntryKind::File {
                continue;
            }
            if entry.name == "image_transcript.md" {
                has_photo = true;
            } else if entry.name == "screenshot_transcript.md" {
                has_screenshot = true;
            }
        }
        if has_screenshot {
            return ImageSegmentKind::Screenshot;
        }
        if has_photo {
            return ImageSegmentKind::Photo;
        }
    }
    ImageSegmentKind::Other
}

/// True when `record` comes from `import.image` or `photos` and every segment
/// it names on `day` is a real photo segment (`image_transcript.md` present and
/// no `screenshot_transcript.md`). Never infers from activity IDs.
pub fn is_real_photo_record(
    journal_root: &Path,
    day: &str,
    record: &Map<String, Value>,
    cache: &mut BTreeMap<(String, String), ImageSegmentKind>,
) -> bool {
    let Some(stream) = record.get("stream").and_then(Value::as_str) else {
        return false;
    };
    if stream != "import.image"
        && stream != "photos"
        && !crate::is_photos_stream(journal_root, stream)
    {
        return false;
    }
    let Some(segments) = record.get("segments").and_then(Value::as_array) else {
        return false;
    };
    let seg_names: Vec<&str> = segments
        .iter()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if seg_names.is_empty() {
        return false;
    }
    seg_names.into_iter().all(|seg| {
        let key = (day.to_owned(), format!("{stream}/{seg}"));
        let kind = *cache
            .entry(key)
            .or_insert_with(|| classify_image_segment(journal_root, day, stream, seg));
        kind == ImageSegmentKind::Photo
    })
}

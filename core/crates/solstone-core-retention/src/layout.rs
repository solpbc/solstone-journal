// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Where a segment lives, journal-relative. **The only place this crate builds a
//! chronicle path.**
//!
//! # 🔴 The default stream has no directory
//!
//! A segment in the default stream lives at `chronicle/<day>/<dir>` — the stream
//! component is **absent**, not the literal `_default`. Both reference
//! implementations encode this rule and both express it as a branch, because there is
//! no way to derive it.
//!
//! Every earlier wave of this crate built the path by interpolating four components
//! unconditionally, which is right for a named stream and produces a path that does
//! not exist for the default one. The consequence was not a wrong deletion — an
//! absent path is refused — but a silent one: every default-stream segment would be
//! reported as *not removed, entry missing*, and a sweep would skip the owner's
//! oldest data forever while reporting success. That is why this is one function and
//! `tests/architecture.rs` forbids the interpolation anywhere else.

use std::path::Path;

use solstone_core_journal_io::paths::{DEFAULT_STREAM, SegmentLayout};

/// Whether the journal has a chronicle directory to scan.
pub fn chronicle_root_is_dir(journal: &Path) -> bool {
    journal.join("chronicle").is_dir()
}

/// The directory holding a stream's segments, journal-relative.
pub fn stream_rel(day: &str, stream: &str) -> String {
    if stream == DEFAULT_STREAM {
        format!("chronicle/{day}")
    } else {
        format!("chronicle/{day}/{stream}")
    }
}

/// A segment directory, journal-relative.
///
/// ⛔ `dir` is the directory **name**, never a key parsed out of it.
pub fn segment_rel(day: &str, stream: &str, dir: &str) -> String {
    format!("{}/{}", stream_rel(day, stream), dir)
}

/// The day, stream and directory name of a segment path [`segment_rel`] built.
pub fn parse_segment_rel(rel: &str) -> Option<(String, String, String)> {
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        ["chronicle", day, dir] => Some((
            (*day).to_owned(),
            DEFAULT_STREAM.to_owned(),
            (*dir).to_owned(),
        )),
        ["chronicle", day, stream, dir] if *stream != DEFAULT_STREAM => {
            Some(((*day).to_owned(), (*stream).to_owned(), (*dir).to_owned()))
        }
        _ => None,
    }
}

/// A file inside a segment, journal-relative.
pub fn content_rel(day: &str, stream: &str, dir: &str, name: &str) -> String {
    format!("{}/{}", segment_rel(day, stream, dir), name)
}

/// The exact stream parent selected by an observed layout.
pub(crate) fn stream_rel_with_layout(day: &str, stream: &str, layout: SegmentLayout) -> String {
    match layout {
        SegmentLayout::Direct => format!("chronicle/{day}"),
        SegmentLayout::Named => format!("chronicle/{day}/{stream}"),
    }
}

/// [`segment_rel`], in the given layout.
pub fn segment_rel_with_layout(
    day: &str,
    stream: &str,
    dir: &str,
    layout: SegmentLayout,
) -> String {
    format!("{}/{dir}", stream_rel_with_layout(day, stream, layout))
}

/// [`content_rel`], in the given layout.
pub fn content_rel_with_layout(
    day: &str,
    stream: &str,
    dir: &str,
    name: &str,
    layout: SegmentLayout,
) -> String {
    format!(
        "{}/{name}",
        segment_rel_with_layout(day, stream, dir, layout)
    )
}

/// A canonical operational-log leaf inside one Chronicle day health directory.
pub fn oplog_rel(day: &str, leaf: &str) -> String {
    format!("{}/{leaf}", day_health_rel(day))
}

pub(crate) fn day_health_rel(day: &str) -> String {
    format!("chronicle/{day}/health")
}

/// The stream name for a segment found directly under a day directory.
pub fn default_stream() -> &'static str {
    DEFAULT_STREAM
}

/// One quarantined failed-ingest file below `chronicle/<day>/observer/failed/`.
pub fn quarantined_ingest_rel(day: &str, segment: &str, stamp: &str, file: &str) -> String {
    format!("chronicle/{day}/observer/failed/{segment}/{stamp}/{file}")
}

/// The `chronicle/<day>/observer/failed` quarantine directory for one day.
pub fn quarantined_ingest_day_rel(day: &str) -> String {
    format!("chronicle/{day}/observer/failed")
}

/// Parse a validated journal-relative path under `chronicle/<day>/observer/failed/`.
pub fn parse_quarantined_ingest_rel(rel: &str) -> Option<(String, String, String, String)> {
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        ["chronicle", day, "observer", "failed", segment, stamp, file]
            if solstone_core_format::segment::is_date_key(day)
                && valid_quarantine_segment(segment)
                && !stamp.is_empty()
                && stamp.bytes().all(|b| b.is_ascii_digit())
                && crate::ContentName::new(file)
                    .is_some_and(|name| !name.as_str().starts_with('.')) =>
        {
            Some((
                (*day).to_owned(),
                (*segment).to_owned(),
                (*stamp).to_owned(),
                (*file).to_owned(),
            ))
        }
        _ => None,
    }
}

fn valid_quarantine_segment(segment: &str) -> bool {
    !segment.is_empty()
        && !segment.starts_with('.')
        && segment != "."
        && segment != ".."
        && !segment.contains(['/', '\\'])
        && segment.chars().all(|c| !c.is_control())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code; the crate-level denials exist to constrain the verbs"
)]
mod tests {
    use super::*;

    #[test]
    fn explicit_layout_keeps_named_default_distinct() {
        assert_eq!(
            content_rel_with_layout(
                "20261010",
                "_default",
                "120000_60",
                "a.flac",
                SegmentLayout::Direct
            ),
            "chronicle/20261010/120000_60/a.flac"
        );
        assert_eq!(
            content_rel_with_layout(
                "20261010",
                "_default",
                "120000_60",
                "a.flac",
                SegmentLayout::Named
            ),
            "chronicle/20261010/_default/120000_60/a.flac"
        );
    }

    #[test]
    fn a_named_stream_carries_its_component() {
        assert_eq!(
            segment_rel("20260805", "field.audio", "070000_17"),
            "chronicle/20260805/field.audio/070000_17"
        );
        assert_eq!(
            content_rel("20260805", "field.audio", "070000_17", "audio.flac"),
            "chronicle/20260805/field.audio/070000_17/audio.flac"
        );
    }

    /// 🔴 The rule the earlier waves got wrong.
    #[test]
    fn the_default_stream_has_no_component_at_all() {
        assert_eq!(
            segment_rel("20260805", DEFAULT_STREAM, "070000_17"),
            "chronicle/20260805/070000_17"
        );
        assert_eq!(
            content_rel("20260805", DEFAULT_STREAM, "070000_17", "audio.flac"),
            "chronicle/20260805/070000_17/audio.flac"
        );
        assert_eq!(stream_rel("20260805", DEFAULT_STREAM), "chronicle/20260805");
    }

    /// The literal must never appear as a path component.
    #[test]
    fn the_default_stream_name_never_reaches_a_path() {
        for built in [
            stream_rel("20260805", DEFAULT_STREAM),
            segment_rel("20260805", DEFAULT_STREAM, "070000_17"),
            content_rel("20260805", DEFAULT_STREAM, "070000_17", "audio.flac"),
        ] {
            assert!(
                !built.contains(DEFAULT_STREAM),
                "`{built}` names the default stream, which is not a directory"
            );
        }
    }

    /// A stream whose name merely resembles the default is a real directory.
    #[test]
    fn only_the_exact_default_name_is_elided() {
        for stream in ["_defaults", "default", "_Default", "_default "] {
            let built = segment_rel("20260805", stream, "070000_17");
            assert_eq!(
                built,
                format!("chronicle/20260805/{stream}/070000_17"),
                "`{stream}` is not the default stream"
            );
        }
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use serde_json::{Map, Value};

/// Identity is admitted once from an observing event and never reconstructed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SegmentKey {
    pub day: String,
    pub stream: Option<String>,
    pub segment: String,
}

#[derive(Clone, Debug)]
pub struct SegmentContext {
    pub key: SegmentKey,
    pub cid: Option<String>,
    pub source: Option<String>,
    pub batch: bool,
    pub meta: Option<Map<String, Value>>,
}

#[derive(Clone, Debug)]
pub struct WorkItem {
    pub context: SegmentContext,
    pub file_path: PathBuf,
    pub handler: String,
    pub queued_at: std::time::SystemTime,
}

#[derive(Debug)]
pub struct SegmentState {
    pub context: SegmentContext,
    pub pending: HashSet<PathBuf>,
    pub started_at: Instant,
    pub errors: Vec<String>,
    /// Why some of this segment's files were held rather than dispatched,
    /// carried onto its `observed` event when the dispatched rest completes.
    pub hold_note: Option<&'static str>,
    /// True when every file in the observing announcement is a journal library
    /// photo (`chronicle/<day>/photos/<segment>/library_photo.jpg`). The
    /// library-photo handler itself advances `stream.updated` whenever visible
    /// photo state changes, so Sense completion does not unconditionally bump
    /// the day marker on no-op retries or holds.
    pub library_photo_only: bool,
    /// True when at least one file in this segment batch settled cleanly (exit 0)
    /// or flipped an email segment from blocking-thinking to non-blocking, so a
    /// sibling's exit 69 deferral does not suppress advancing `stream.updated`.
    pub any_succeeded: bool,
}

impl SegmentState {
    pub fn new(context: SegmentContext) -> Self {
        Self {
            context,
            pending: HashSet::new(),
            started_at: Instant::now(),
            errors: Vec::new(),
            hold_note: None,
            library_photo_only: false,
            any_succeeded: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compound_key_keeps_same_segment_in_two_streams_distinct() {
        let a = SegmentKey {
            day: "20260812".into(),
            stream: Some("a".into()),
            segment: "120000_30".into(),
        };
        let b = SegmentKey {
            day: "20260812".into(),
            stream: Some("b".into()),
            segment: "120000_30".into(),
        };
        assert_ne!(a, b);
    }
}

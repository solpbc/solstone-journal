// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a device's latest accepted upload carried, read from that segment's
//! own custody receipts.
//!
//! A device's own capture uploads under no source name (a computer's screen
//! and audio) or as `mobile-segment` (a phone's). The ledger keys its accept
//! time by that name, so it cannot say which kinds arrived. The receipts the
//! journal already keeps for the segment can: they list every file the upload
//! wrote. This reads them; it records nothing.

use std::collections::BTreeSet;
use std::path::Path;

use solstone_core_callosum::DeviceIngestEvent;
use solstone_core_segment::{SegmentDir, StreamVisibilityIndex};

use crate::listing::segment_events_with;

/// A kind of capture an upload can carry inside one segment.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CarriedKind {
    Audio,
    Screen,
    Location,
}

impl CarriedKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Screen => "screen",
            Self::Location => "location",
        }
    }
}

/// Preloaded stream visibility index so a caller inspecting several devices
/// or own-capture sources loads `streams/` once per request.
#[derive(Clone, Debug)]
pub struct CarriedLookup {
    index: Option<StreamVisibilityIndex>,
}

impl CarriedLookup {
    pub fn load(journal_root: &Path) -> Self {
        Self {
            index: StreamVisibilityIndex::load(journal_root).ok(),
        }
    }
}

/// The kinds of capture this device's upload into `day`/`segment` under
/// `source` carried, in a fixed order, reusing a preloaded [`CarriedLookup`].
pub fn carried_kinds_with(
    journal_root: &Path,
    lookup: &CarriedLookup,
    cid: &str,
    source: &str,
    day: &str,
    segment: &str,
) -> BTreeSet<CarriedKind> {
    let Some(index) = lookup.index.as_ref() else {
        return BTreeSet::new();
    };
    let mut kinds = BTreeSet::new();
    for stream in index.visible_stream_names(cid, source) {
        let Ok(dir) = SegmentDir::resolve(journal_root, day, segment, &stream) else {
            continue;
        };
        if !dir.path().is_dir() {
            continue;
        }
        let Ok(events) = segment_events_with(index, dir.path(), day, &stream, segment, cid, source)
        else {
            continue;
        };
        kinds.extend(events.iter().flat_map(event_kinds));
    }
    kinds
}

/// The kinds of capture this device's upload into `day`/`segment` under
/// `source` carried, in a fixed order.
///
/// Any read failure, a missing segment, or a receipt that is not this
/// device's returns an empty set: the caller then shows only what the ledger
/// already says, never a kind it did not see.
pub fn carried_kinds(
    journal_root: &Path,
    cid: &str,
    source: &str,
    day: &str,
    segment: &str,
) -> BTreeSet<CarriedKind> {
    let lookup = CarriedLookup::load(journal_root);
    carried_kinds_with(journal_root, &lookup, cid, source, day, segment)
}

fn event_kinds(event: &DeviceIngestEvent) -> impl Iterator<Item = CarriedKind> + '_ {
    event
        .files
        .iter()
        .filter_map(|file| file_kind(&file.submitted))
}

/// The kind of capture a submitted file name holds, when the name says so.
fn file_kind(name: &str) -> Option<CarriedKind> {
    let lowered = name.to_ascii_lowercase();
    let (stem, extension) = lowered.rsplit_once('.')?;
    match extension {
        "flac" | "opus" | "ogg" | "m4a" | "mp3" | "wav" => Some(CarriedKind::Audio),
        "webm" | "mp4" | "mov" => Some(CarriedKind::Screen),
        "jsonl" if stem == "location" || stem.ends_with("_location") => Some(CarriedKind::Location),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_name_their_kind() {
        // What the computers' and the phone's own capture uploads carry.
        for name in [
            "120000_300_audio.m4a",
            "audio.flac",
            "mic_audio.flac",
            "audio.m4a",
        ] {
            assert_eq!(file_kind(name), Some(CarriedKind::Audio), "{name}");
        }
        for name in [
            "120000_300_display_1_screen.mp4",
            "left_DP-1_screen.webm",
            "display_1_screen.mp4",
            "screen.mp4",
        ] {
            assert_eq!(file_kind(name), Some(CarriedKind::Screen), "{name}");
        }
        assert_eq!(file_kind("location.jsonl"), Some(CarriedKind::Location));
        // Other line files are not location, and an unknown file is no kind.
        for name in [
            "120000_300_protected_video.jsonl",
            "120000_300_abc_desktop_activity.jsonl",
            "browser_pages.jsonl",
            "metadata.jsonl",
            "mic.pcm",
            "noextension",
        ] {
            assert_eq!(file_kind(name), None, "{name}");
        }
    }

    #[test]
    fn carried_kinds_with_matches_carried_kinds_without_rescanning_registry() {
        use std::fs;

        use solstone_core_segment::{
            StreamHints, bind_named_stream, registry_cache_test_counters,
            reset_registry_cache_test_counters,
        };

        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let cid_c = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let day = "20261220";
        let seg = "090000_300";

        // 1. Non-takeover bound stream for cid_a (source "").
        let bound_a = bind_named_stream(
            journal,
            day,
            seg,
            "desk_a",
            cid_a,
            "",
            &StreamHints::default(),
        )
        .unwrap();
        fs::create_dir_all(bound_a.segment.path()).unwrap();
        fs::write(
            bound_a.segment.path().join("events.jsonl"),
            serde_json::json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 1,
                "ts": "2026-12-20T09:05:00Z",
                "cid": cid_a,
                "source": "",
                "stream": "desk_a",
                "day": day,
                "segment": seg,
                "files": [
                    {"submitted": "audio.m4a", "written": "audio.m4a", "size": 10, "sha256": "00"},
                    {"submitted": "screen.webm", "written": "screen.webm", "size": 20, "sha256": "11"}
                ],
                "meta": {}
            })
            .to_string()
                + "\n",
        )
        .unwrap();

        // 2. Continuity ancestor stream: cid_b wrote into `phone_old` before takeover by cid_c.
        let _bound_b = bind_named_stream(
            journal,
            day,
            seg,
            "phone_old",
            cid_b,
            "mobile-segment",
            &StreamHints::default(),
        )
        .unwrap();
        fs::write(
            journal.join("streams/continuity.json"),
            serde_json::json!({
                "version": 1,
                "streams": {
                    "phone_old": {
                        "source": "mobile-segment",
                        "writers": [cid_b, cid_c]
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let phone_seg = journal
            .join("chronicle")
            .join(day)
            .join("phone_old")
            .join(seg);
        fs::create_dir_all(&phone_seg).unwrap();
        fs::write(
            phone_seg.join("events.jsonl"),
            serde_json::json!({
                "record_type": "device_ingest",
                "record_version": 1,
                "outcome": "accepted",
                "protocol_version": 1,
                "ts": "2026-12-20T09:05:00Z",
                "cid": cid_b,
                "source": "mobile-segment",
                "stream": "phone_old",
                "day": day,
                "segment": seg,
                "files": [
                    {"submitted": "location.jsonl", "written": "location.jsonl", "size": 5, "sha256": "22"}
                ],
                "meta": {}
            })
            .to_string()
                + "\n",
        )
        .unwrap();

        // Expected results via direct `carried_kinds` (negative twin: rescans registry).
        reset_registry_cache_test_counters();
        let expected_a = carried_kinds(journal, cid_a, "", day, seg);
        let expected_c = carried_kinds(journal, cid_c, "mobile-segment", day, seg);
        let expected_missing = carried_kinds(journal, cid_a, "", day, "235900_60");
        assert!(
            registry_cache_test_counters().0 >= 3,
            "direct carried_kinds must scan registry per call"
        );
        assert_eq!(
            expected_a,
            BTreeSet::from([CarriedKind::Audio, CarriedKind::Screen])
        );
        assert_eq!(expected_c, BTreeSet::from([CarriedKind::Location]));
        assert!(expected_missing.is_empty());

        // Shared CarriedLookup: 1 scan during load, 0 scans across all lookups.
        reset_registry_cache_test_counters();
        let lookup = CarriedLookup::load(journal);
        assert_eq!(registry_cache_test_counters().0, 1);

        reset_registry_cache_test_counters();
        assert_eq!(
            carried_kinds_with(journal, &lookup, cid_a, "", day, seg),
            expected_a
        );
        assert_eq!(
            carried_kinds_with(journal, &lookup, cid_c, "mobile-segment", day, seg),
            expected_c
        );
        assert_eq!(
            carried_kinds_with(journal, &lookup, cid_a, "", day, "235900_60"),
            expected_missing
        );
        assert_eq!(
            registry_cache_test_counters().0,
            0,
            "carried_kinds_with must perform zero registry scans after load"
        );
    }
}

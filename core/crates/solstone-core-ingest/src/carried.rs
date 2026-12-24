// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a device's latest accepted upload carried, read from that segment's
//! own custody receipts, and what its recent ones did.
//!
//! A device's own capture uploads under no source name (a computer's screen
//! and audio) or as `mobile-segment` (a phone's). The ledger keys its accept
//! time by that name, so it cannot say which kinds arrived. The receipts the
//! journal already keeps for the segment can: they list every file the upload
//! wrote. This reads them; it records nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use jiff::civil::Date;
use serde_json::Value;
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, DurableEventsReport, read_durable_events,
};
use solstone_core_segment::{SegmentDir, StreamVisibilityIndex, list_stream_segments};

use crate::listing::segment_events_with;

/// A kind of capture an upload can carry inside one segment.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CarriedKind {
    Audio,
    Screen,
    Location,
}

impl CarriedKind {
    const ALL: [Self; 3] = [Self::Audio, Self::Screen, Self::Location];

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

/// How far [`recent_kinds`] looks back: this many of the device's segments, and
/// this many days for a device that seldom uploads.
const RECENT_SEGMENTS: usize = 50;
const RECENT_DAYS: usize = 30;

/// Each kind of capture a device sent lately, with when its newest upload of
/// that kind was accepted in Unix milliseconds, or `None` when nothing logged it.
pub type RecentKinds = BTreeMap<CarriedKind, Option<i64>>;

/// The last answer for each journal, device and source, with the upload it was for.
type Remembered = HashMap<(PathBuf, String, String), ([String; 3], RecentKinds)>;
static REMEMBERED: LazyLock<Mutex<Remembered>> = LazyLock::new(Mutex::default);

/// The kinds of capture this device itself sent under `source`, looking back
/// from its last accepted upload: into `day`/`segment`, at `accepted_at`.
///
/// The answer is remembered until the device's next accepted upload, so asking
/// again reads nothing. One that is short because something couldn't be read is
/// not, so the next ask tries again. `None` when the journal's streams can't be
/// read.
pub fn recent_kinds(
    journal_root: &Path,
    lookup: &CarriedLookup,
    cid: &str,
    source: &str,
    day: &str,
    segment: &str,
    accepted_at: &str,
) -> Option<RecentKinds> {
    let key = (journal_root.into(), cid.to_owned(), source.to_owned());
    let upload = [day, segment, accepted_at].map(str::to_owned);
    let remembered = || REMEMBERED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((last, kinds)) = remembered().get(&key)
        && *last == upload
    {
        return Some(kinds.clone());
    }
    let streams = lookup.index.as_ref()?.visible_stream_names(cid, source);
    let (kinds, whole) = look_back(journal_root, &streams, cid, source, day, segment);
    if whole {
        remembered().insert(key, (upload, kinds.clone()));
    }
    Some(kinds)
}

/// What the walk back found, and whether everything it came to could be read.
/// A day or a log that isn't there reads as empty.
fn look_back(
    journal_root: &Path,
    streams: &[String],
    cid: &str,
    source: &str,
    day: &str,
    segment: &str,
) -> (RecentKinds, bool) {
    let mut found = RecentKinds::new();
    let mut whole = true;
    let mut left = RECENT_SEGMENTS;
    let last = Date::strptime("%Y%m%d", day).ok();
    for date in std::iter::successors(last, |date| date.yesterday().ok()).take(RECENT_DAYS) {
        let date = date.strftime("%Y%m%d").to_string();
        let mut segments: Vec<_> = streams
            .iter()
            .filter_map(|stream| {
                let listed = list_stream_segments(journal_root, &date, stream);
                whole &= listed.is_ok();
                listed.ok()
            })
            .flatten()
            .filter(|found| date != day || found.key() <= segment)
            .collect();
        segments.sort_by(|a, b| b.key().cmp(a.key()));
        for segment in segments {
            if left == 0 || found.len() == CarriedKind::ALL.len() {
                return (found, whole);
            }
            left -= 1;
            let Ok(report) = read_durable_events(segment.path()) else {
                whole = false;
                continue;
            };
            for (kind, at) in own_kinds(&report, cid, source) {
                found.entry(kind).or_insert(at);
            }
        }
    }
    (found, whole)
}

/// What `cid` sent into one segment. A stream can hold the uploads of a device
/// it was taken over from, so every row has to name this one. The receipts say
/// what arrived, and the notice logged as it did says when.
fn own_kinds(report: &DurableEventsReport, cid: &str, source: &str) -> RecentKinds {
    let mut kinds = RecentKinds::new();
    let mut logged = RecentKinds::new();
    for record in &report.records {
        match record {
            DurableEvent::DeviceIngest(event) if event.cid == cid && event.source == source => {
                kinds.extend(event_kinds(event).map(|kind| (kind, None)));
            }
            DurableEvent::Callosum(event)
                if event.tract == "observe"
                    && event.event == "observing"
                    && event.extra.get("cid").and_then(Value::as_str) == Some(cid)
                    && event.extra.get("source").and_then(Value::as_str) == Some(source) =>
            {
                let files = event.extra.get("files").and_then(Value::as_array);
                for kind in files
                    .into_iter()
                    .flatten()
                    .filter_map(|file| file_kind(file.as_str()?))
                {
                    let at = logged.entry(kind).or_default();
                    *at = (*at).max(event.ts);
                }
            }
            _ => {}
        }
    }
    for (kind, at) in &mut kinds {
        *at = logged.get(kind).copied().flatten();
    }
    kinds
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

    const PHONE: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    const OLD_PHONE: &str =
        "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const SOURCE: &str = "mobile-segment";
    const DAY: &str = "20261220";
    /// When the journal logged that an upload arrived.
    const AT: i64 = 1_797_000_000_000;

    /// A journal where `PHONE` took over the stream `OLD_PHONE` wrote.
    fn taken_over() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        solstone_core_segment::bind_named_stream(
            root.path(),
            DAY,
            "000000_1",
            "phone",
            OLD_PHONE,
            SOURCE,
            &solstone_core_segment::StreamHints::default(),
        )
        .unwrap();
        std::fs::write(
            root.path().join("streams/continuity.json"),
            serde_json::json!({
                "version": 1,
                "streams": {"phone": {"source": SOURCE, "writers": [OLD_PHONE, PHONE]}}
            })
            .to_string(),
        )
        .unwrap();
        root
    }

    /// `cid` uploads `file` into the segment, logged at `at` if it was.
    fn upload(root: &Path, cid: &str, day: &str, segment: &str, file: &str, at: Option<i64>) {
        let dir = root.join("chronicle").join(day).join("phone").join(segment);
        std::fs::create_dir_all(&dir).unwrap();
        let mut rows = vec![serde_json::json!({
            "record_type": "device_ingest", "record_version": 1, "outcome": "accepted",
            "protocol_version": 3, "cid": cid, "source": SOURCE, "stream": "phone",
            "day": day, "segment": segment, "meta": {},
            "files": [{"submitted": file, "written": file, "size": 1, "sha256": "00"}],
        })];
        rows.extend(at.map(|at| {
            serde_json::json!({
                "tract": "observe", "event": "observing", "ts": at, "cid": cid,
                "source": SOURCE, "stream": "phone", "day": day, "segment": segment,
                "files": [file],
            })
        }));
        let path = dir.join("events.jsonl");
        let mut log = std::fs::read_to_string(&path).unwrap_or_default();
        for row in rows {
            log.push_str(&format!("{row}\n"));
        }
        std::fs::write(path, log).unwrap();
    }

    /// What the page is told, the last upload being into `day`/`segment`.
    fn recent(root: &Path, day: &str, segment: &str) -> RecentKinds {
        let lookup = CarriedLookup::load(root);
        recent_kinds(root, &lookup, PHONE, SOURCE, day, segment, "then").unwrap()
    }

    #[test]
    fn each_kind_sent_lately_has_its_own_time() {
        let root = taken_over();
        let root = root.path();
        upload(root, PHONE, "20261218", "230000_300", "mic_audio.m4a", None);
        upload(root, PHONE, DAY, "080000_300", "location.jsonl", Some(AT));
        upload(
            root,
            PHONE,
            DAY,
            "090000_300",
            "location.jsonl",
            Some(AT + 1),
        );
        upload(root, PHONE, DAY, "090500_300", "screen.mp4", Some(AT + 2));
        // Two uploads of one kind into one segment: the later one counts.
        upload(
            root,
            PHONE,
            DAY,
            "090500_300",
            "two_screen.mp4",
            Some(AT + 3),
        );
        assert_eq!(
            recent(root, DAY, "090500_300"),
            RecentKinds::from([
                (CarriedKind::Location, Some(AT + 1)),
                (CarriedKind::Screen, Some(AT + 3)),
                // It arrived, and nothing says when.
                (CarriedKind::Audio, None),
            ])
        );
    }

    #[test]
    fn a_stream_taken_over_counts_only_the_devices_own_uploads() {
        let root = taken_over();
        let root = root.path();
        upload(
            root,
            OLD_PHONE,
            DAY,
            "080000_300",
            "location.jsonl",
            Some(AT),
        );
        upload(root, PHONE, DAY, "090000_300", "screen.mp4", Some(AT + 1));
        // One segment both wrote into.
        upload(
            root,
            OLD_PHONE,
            DAY,
            "090000_300",
            "a_screen.mp4",
            Some(AT + 9),
        );
        upload(
            root,
            OLD_PHONE,
            DAY,
            "090000_300",
            "mic_audio.m4a",
            Some(AT + 9),
        );
        assert_eq!(
            recent(root, DAY, "090000_300"),
            RecentKinds::from([(CarriedKind::Screen, Some(AT + 1))])
        );
    }

    #[test]
    fn it_looks_back_so_far_and_no_further() {
        let segment = |n: usize| format!("{:02}{:02}00_60", n / 60, n % 60);
        for (first, listed) in [(1, true), (0, false)] {
            let root = taken_over();
            let root = root.path();
            for n in 1..=RECENT_SEGMENTS {
                upload(root, PHONE, DAY, &segment(n), "screen.mp4", Some(AT));
            }
            upload(
                root,
                PHONE,
                DAY,
                &segment(first),
                "location.jsonl",
                Some(AT),
            );
            let kinds = recent(root, DAY, &segment(RECENT_SEGMENTS));
            assert_eq!(
                kinds.contains_key(&CarriedKind::Location),
                listed,
                "{first}"
            );
        }
        for (day, listed) in [("20261121", true), ("20261120", false)] {
            let root = taken_over();
            let root = root.path();
            upload(root, PHONE, day, "090000_300", "location.jsonl", Some(AT));
            upload(root, PHONE, DAY, "090000_300", "screen.mp4", Some(AT));
            let kinds = recent(root, DAY, "090000_300");
            assert_eq!(kinds.contains_key(&CarriedKind::Location), listed, "{day}");
        }
    }

    #[test]
    fn nothing_is_read_again_until_the_next_upload() {
        let root = taken_over();
        let root = root.path();
        upload(root, PHONE, DAY, "090000_300", "screen.mp4", Some(AT));
        // No log in a segment, and no earlier day: neither is a failed read.
        std::fs::create_dir_all(root.join(format!("chronicle/{DAY}/phone/084000_300"))).unwrap();
        let lookup = CarriedLookup::load(root);
        let ask = |segment: &str, at: &str| {
            recent_kinds(root, &lookup, PHONE, SOURCE, DAY, segment, at).unwrap()
        };
        let first = ask("090000_300", "one");
        assert_eq!(first.len(), 1);
        // Whatever is on disk now is not looked at.
        upload(root, PHONE, DAY, "085500_300", "location.jsonl", Some(AT));
        assert_eq!(ask("090000_300", "one"), first);
        // Another upload into the same segment is a new one.
        assert_eq!(ask("090000_300", "two").len(), 2);
        std::fs::remove_dir_all(root.join("chronicle")).unwrap();
        assert_eq!(ask("090000_300", "two").len(), 2);
        assert!(ask("090500_300", "three").is_empty());
    }

    #[test]
    fn an_answer_a_failed_read_cut_short_is_not_remembered() {
        let root = taken_over();
        let root = root.path();
        upload(root, PHONE, DAY, "085500_300", "location.jsonl", Some(AT));
        upload(root, PHONE, DAY, "090000_300", "screen.mp4", Some(AT));
        let log = root.join(format!("chronicle/{DAY}/phone/085500_300/events.jsonl"));
        let kept = std::fs::read(&log).unwrap();
        // A folder in the log's place is there and can't be read.
        std::fs::remove_file(&log).unwrap();
        std::fs::create_dir(&log).unwrap();
        assert_eq!(recent(root, DAY, "090000_300").len(), 1);
        std::fs::remove_dir(&log).unwrap();
        std::fs::write(&log, kept).unwrap();
        assert_eq!(recent(root, DAY, "090000_300").len(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn an_answer_without_a_day_that_could_not_be_listed_is_not_remembered() {
        use std::os::unix::fs::PermissionsExt;
        let root = taken_over();
        let root = root.path();
        upload(
            root,
            PHONE,
            "20261219",
            "090000_300",
            "location.jsonl",
            Some(AT),
        );
        upload(root, PHONE, DAY, "090000_300", "screen.mp4", Some(AT));
        let stream = root.join("chronicle/20261219/phone");
        let open =
            |mode| std::fs::set_permissions(&stream, PermissionsExt::from_mode(mode)).unwrap();
        open(0o000);
        assert!(std::fs::read_dir(&stream).is_err(), "run without root");
        let short = recent(root, DAY, "090000_300");
        open(0o755);
        assert_eq!(short.len(), 1);
        assert_eq!(recent(root, DAY, "090000_300").len(), 2);
    }
}

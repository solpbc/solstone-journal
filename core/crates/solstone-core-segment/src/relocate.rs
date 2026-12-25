// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable relocation of a segment directory to a new day or key.
//!
//! A segment move is a segment write, so the mutation lives behind this door
//! rather than in the CLI that plans and renders it. Four durable steps happen
//! here: the directory move, `events.jsonl` re-stamping, the successor marker
//! repoint, and the stream-tail repair. Planning, index maintenance, and
//! post-move verification stay with the caller.
//!
//! The directory move is the pivot. It either happens or nothing does, so its
//! failure is a refusal. Every later step can fail on its own without unwinding
//! the move, so each reports separately and the caller decides what that means.
//!
//! Records elsewhere can name a segment's place: a Glow's receipt, and the
//! backup's record of its originals. A move that would leave one of those
//! naming the wrong recording is refused before the pivot. Every lock a later
//! step needs is taken before it too.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;
use solstone_core_journal_io::{
    AtomicWriteOptions, JsonWriteOptions, LockOptions, atomic_replace, ensure_directory,
    find_available_segment, hold_lock, hold_path_gate, read_text, rename_within, write_json,
};

use crate::cooperation::Cooperation;
use crate::stream_record::stream_record_path;
use crate::stream_repair::{
    MarkerTail, RepairOutcome, TailMarkerCopy, repair_held_stream_tail,
    repair_stream_tail_from_markers,
};
use crate::{SegmentError, StreamAdvance, is_safe_stream_component};

/// A relocation step that could not be completed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RelocationError(String);

impl RelocationError {
    /// Describe a relocation step failure.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for RelocationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for RelocationError {}

/// One end of a relocation: where a segment directory sits on disk.
#[derive(Clone, Debug)]
pub struct RelocationEnd {
    /// The `YYYYMMDD` day directory holding the segment.
    pub day: String,
    /// The `HHMMSS_LEN` segment key.
    pub segment: String,
    /// The absolute segment directory.
    pub path: PathBuf,
    /// The journal-relative segment directory.
    pub disk_rel: String,
    /// The journal-relative parent of the segment directory.
    pub parent_rel: String,
}

/// A planned relocation, ready to be applied.
pub struct Relocation<'a> {
    /// The journal root both ends are relative to.
    pub journal: &'a Path,
    /// Where the segment is now.
    pub source: &'a RelocationEnd,
    /// Where the segment is going.
    pub destination: &'a RelocationEnd,
    /// The successor whose chain marker points at `source`, when the caller's
    /// plan resolved exactly one. An absent or ambiguous chain is the caller's
    /// policy to report; this door patches only what it is handed.
    pub successor: Option<&'a RelocationEnd>,
    /// The stream named by the source marker, whose tail is repaired.
    pub stream: &'a str,
    /// The source marker sequence carried onto the destination.
    pub sequence: u64,
    /// How the stream record is locked, from before the move to the tail repair.
    pub locks: LockOptions,
    /// The caller's last check, made with every lock held and nothing changed.
    /// Records this crate can't read, such as the backup's, are checked here.
    pub admit: &'a dyn Fn() -> Result<(), RelocationError>,
}

/// Why a relocation did not move the directory. A destination parent may exist.
#[derive(Debug)]
pub enum RelocationRefusal {
    /// The destination appeared between planning and the move.
    DestinationExists,
    /// This recording can't be moved from or to these places. Nothing changed.
    Held(RelocationError),
    /// The directory move itself failed.
    Failed(RelocationError),
}

/// What each durable step of an applied relocation did.
///
/// The directory move succeeded. Every field records a step taken after it.
#[derive(Debug)]
pub struct RelocationOutcome {
    /// Re-stamped `events.jsonl` object lines, or why none were re-stamped.
    pub events: Result<u64, RelocationError>,
    /// The successor marker repoint, when a successor was supplied.
    pub successor: Option<Result<(), RelocationError>>,
    /// The stream-tail repair.
    pub tail: RepairOutcome,
    /// Chronicle days whose stream structure was durably changed by this
    /// relocation. The caller advances health only for this exact set.
    pub mutated_days: BTreeSet<String>,
}

/// Choose an unused segment key under `parent`, claiming nothing.
///
/// Planning must know the key the move will land on before anything is
/// written, so the search lives with the mutation that consumes it rather than
/// with the caller that renders it.
pub fn available_segment_key(
    parent: &Path,
    candidate: &str,
    max_attempts: usize,
) -> Result<Option<String>, RelocationError> {
    find_available_segment(parent, candidate, max_attempts)
        .map_err(|error| RelocationError(error.to_string()))
}

/// Move a segment directory and re-author the identity that pointed at it.
pub fn relocate_segment(
    relocation: &Relocation<'_>,
) -> Result<RelocationOutcome, RelocationRefusal> {
    relocate_segment_for(relocation, solstone_core_cli_copy::ENGLISH)
}

pub fn relocate_segment_for(
    relocation: &Relocation<'_>,
    locale: &'static str,
) -> Result<RelocationOutcome, RelocationRefusal> {
    let guard = Cooperation::admit_for(relocation.journal, locale)
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error)))?;
    for end in [
        Some(relocation.source),
        Some(relocation.destination),
        relocation.successor,
    ]
    .into_iter()
    .flatten()
    {
        validate_end(&guard, end).map_err(RelocationRefusal::Failed)?;
    }
    guard
        .before_phase(&[&relocation.source.path, &relocation.destination.path])
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error)))?;
    ensure_directory(&guard.journal().join(&relocation.destination.parent_rel))
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))?;
    let _live_locks = claim_pivots(
        [
            Some(relocation.source),
            Some(relocation.destination),
            relocation.successor,
        ]
        .into_iter()
        .flatten()
        .map(|end| end.path.clone()),
        locale,
    )
    .map_err(RelocationRefusal::Failed)?;
    // A stream that is advancing now would leave the later steps undone, and a
    // moved tail that its record still names stops every upload after it.
    let record = stream_record_path(guard.journal(), relocation.stream);
    let record_lock = (is_safe_stream_component(relocation.stream) && record.exists())
        .then(|| hold_lock(&record, relocation.locks))
        .transpose()
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))?;
    let admitted = solstone_core_journal_io::JournalRoot::open(&relocation.source.path)
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))?;
    admitted
        .revalidate_canonical_binding()
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))?;
    for path in [&relocation.source.path, &relocation.destination.path] {
        if crate::owner_deleted(path)
            .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))?
        {
            return Err(RelocationRefusal::Failed(RelocationError::new(
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.segment.relocation.deleted",
                    &[],
                ),
            )));
        }
    }
    if crate::glow::bound_to_its_place(
        relocation.journal,
        &relocation.source.path,
        &relocation.destination.disk_rel,
    ) {
        return Err(RelocationRefusal::Held(RelocationError::new(
            solstone_core_cli_copy::render_for(locale, "journal.cli.segment.relocation.glow", &[]),
        )));
    }
    (relocation.admit)().map_err(RelocationRefusal::Held)?;
    guard
        .before_phase(&[&relocation.source.path, &relocation.destination.path])
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error)))?;
    move_directory(relocation, &guard)?;
    #[cfg(all(test, unix, feature = "full-tests"))]
    crate::cooperation::tests::checkpoint(crate::cooperation::tests::Phase::AfterPivot);
    let destination = relocation.destination;
    let mut mutated_days = BTreeSet::from([relocation.source.day.clone(), destination.day.clone()]);
    let events = guard
        .before_phase(&[&destination.path])
        .map_err(RelocationError)
        .and_then(|()| rewrite_events(destination, &guard, None));
    let successor = relocation.successor.map(|end| {
        guard
            .before_phase(&[&end.path])
            .map_err(RelocationError)
            .and_then(|()| {
                let record = record_lock.is_some().then_some(record.as_path());
                patch_successor(relocation, end, record, &guard, &mut mutated_days)
            })
    });
    let tail = if guard.before_phase(&[&destination.path]).is_ok() {
        let tail = MarkerTail {
            last_day: &destination.day,
            last_segment: &destination.segment,
            max_seq: relocation.sequence,
        };
        match &record_lock {
            Some(_) => repair_held_stream_tail(&record, &tail, own_marker(destination).as_ref()),
            None => repair_stream_tail_from_markers(
                guard.journal(),
                relocation.stream,
                &tail,
                relocation.locks,
            ),
        }
    } else {
        RepairOutcome::WriteFailed
    };
    Ok(RelocationOutcome {
        events,
        successor,
        tail,
        mutated_days,
    })
}

/// Re-stamp `day` and `segment` in `destination/events.jsonl` when completing
/// an interrupted relocation whose directory move already landed.
pub fn restamp_relocated_events(
    journal: &Path,
    destination: &RelocationEnd,
) -> Result<u64, RelocationError> {
    let guard = Cooperation::admit_for(journal, solstone_core_cli_copy::ENGLISH)
        .map_err(RelocationError)?;
    validate_end(&guard, destination)?;
    guard
        .before_phase(&[&destination.path])
        .map_err(RelocationError)?;
    let _live_lock = claim_pivots([destination.path.clone()], solstone_core_cli_copy::ENGLISH)?;
    let admitted = solstone_core_journal_io::JournalRoot::open(&destination.path)
        .map_err(|error| RelocationError(error.to_string()))?;
    admitted
        .revalidate_canonical_binding()
        .map_err(|error| RelocationError(error.to_string()))?;
    if crate::owner_deleted(&destination.path)
        .map_err(|error| RelocationError(error.to_string()))?
    {
        return Err(RelocationError::new(solstone_core_cli_copy::render_for(
            guard.locale,
            "journal.cli.segment.relocation.deleted",
            &[],
        )));
    }
    guard
        .before_phase(&[&destination.path])
        .map_err(RelocationError)?;
    rewrite_events(destination, &guard, Some(&admitted))
}

fn validate_end(guard: &Cooperation, end: &RelocationEnd) -> Result<(), RelocationError> {
    guard.target(&end.path).map_err(RelocationError)?;
    guard
        .target(&guard.journal().join(&end.parent_rel))
        .map_err(RelocationError)?;
    let parts = end.disk_rel.split('/').collect::<Vec<_>>();
    let day = solstone_core_journal_io::day_path(guard.journal(), &end.day, false)
        .map_err(|error| RelocationError(error.to_string()))?;
    if !matches!(parts.len(), 3 | 4)
        || parts.first().copied() != Some("chronicle")
        || parts.get(1).copied() != Some(end.day.as_str())
        || end.path != guard.journal().join(&end.disk_rel)
        || end.path.parent() != Some(guard.journal().join(&end.parent_rel).as_path())
        || !end.path.starts_with(day)
    {
        return Err(RelocationError::new(solstone_core_cli_copy::render_for(
            guard.locale,
            "journal.cli.segment.relocation.location",
            &[],
        )));
    }
    Ok(())
}

// Existing agent-memory advancement holds current then predecessor. Pivots
// must not wait with one live name held: nonblocking acquisition prevents a
// cycle with that holder regardless of chronological/path ordering.
fn claim_pivots(
    paths: impl IntoIterator<Item = PathBuf>,
    locale: &str,
) -> Result<Vec<crate::output_attempt::SegmentMutation>, RelocationError> {
    paths
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|path| {
            crate::output_attempt::SegmentMutation::acquire_for(
                &path,
                LockOptions {
                    timeout: std::time::Duration::ZERO,
                    ..LockOptions::default()
                },
                locale,
            )
            .map_err(|error| RelocationError(error.to_string()))
        })
        .collect()
}

fn move_directory(
    relocation: &Relocation<'_>,
    guard: &Cooperation,
) -> Result<(), RelocationRefusal> {
    let journal = guard.journal();
    let destination = relocation.destination;
    // The caller's collision check can become stale while it reads markers and
    // the index. This narrows that window to check-to-syscall, but cannot
    // make rename atomic: rename(2) has no no-replace mode through this seam.
    if destination.path.exists() {
        return Err(RelocationRefusal::DestinationExists);
    }
    rename_within(journal, &relocation.source.disk_rel, &destination.disk_rel)
        .map_err(|error| RelocationRefusal::Failed(RelocationError(error.to_string())))
}

/// Re-stamp `day` and `segment` on every object line, leaving the rest alone.
///
/// Non-object and unparsable lines survive byte-for-byte: a move must not be a
/// silent opportunity to normalize content the mover does not understand.
fn rewrite_events(
    destination: &RelocationEnd,
    guard: &Cooperation,
    admitted: Option<&solstone_core_journal_io::JournalRoot>,
) -> Result<u64, RelocationError> {
    let path = destination.path.join("events.jsonl");
    let _gate = hold_path_gate(&path);
    let text =
        read_text(&path, String::new()).map_err(|error| RelocationError(error.to_string()))?;
    if text.is_empty() {
        return Ok(0);
    }
    let mut lines = text.split('\n').collect::<Vec<_>>();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    let mut rewritten = Vec::with_capacity(lines.len());
    let mut count = 0;
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            rewritten.push(line.to_owned());
            continue;
        }
        match serde_json::from_str::<Value>(trimmed) {
            Ok(mut value) if value.is_object() => {
                let object = value.as_object_mut().expect("object checked");
                let already_stamped = object.get("day").and_then(Value::as_str)
                    == Some(destination.day.as_str())
                    && object.get("segment").and_then(Value::as_str)
                        == Some(destination.segment.as_str());
                if already_stamped {
                    rewritten.push(line.to_owned());
                } else {
                    object.insert("day".to_owned(), Value::String(destination.day.clone()));
                    object.insert(
                        "segment".to_owned(),
                        Value::String(destination.segment.clone()),
                    );
                    rewritten.push(serde_json::to_string(&value).expect("value serializes"));
                    count += 1;
                }
            }
            Ok(_) | Err(_) => rewritten.push(line.to_owned()),
        }
    }
    if count == 0 {
        return Ok(0);
    }
    let replacement = format!("{}\n", rewritten.join("\n"));
    guard
        .before_phase(&[&destination.path])
        .map_err(RelocationError)?;
    if let Some(admitted) = admitted {
        admitted
            .revalidate_canonical_binding()
            .map_err(|error| RelocationError(error.to_string()))?;
    }
    atomic_replace(path, replacement.as_bytes(), AtomicWriteOptions::default())
        .map_err(|error| RelocationError(error.to_string()))?;
    Ok(count)
}

/// What a segment's own marker says of its place in the stream. A move leaves it
/// as it was.
fn own_marker(end: &RelocationEnd) -> Option<StreamAdvance> {
    let text = read_text(end.path.join("stream.json"), String::new()).ok()?;
    serde_json::from_str(&text).ok()
}

/// Repoint the marker after the moved segment, and the exact copy of it that the
/// stream record keeps while that segment is the tail. `record` is the held
/// stream record, when there is one.
fn patch_successor(
    relocation: &Relocation<'_>,
    successor: &RelocationEnd,
    record: Option<&Path>,
    guard: &Cooperation,
    mutated_days: &mut BTreeSet<String>,
) -> Result<(), RelocationError> {
    let refused =
        |id| RelocationError::new(solstone_core_cli_copy::render_for(guard.locale, id, &[]));
    let unreadable = || refused("journal.cli.segment.relocation.marker");
    let path = successor.path.join("stream.json");
    let text = read_text(&path, String::new()).map_err(|_| unreadable())?;
    let mut marker = serde_json::from_str::<Value>(&text).map_err(|_| unreadable())?;
    let before =
        serde_json::from_value::<StreamAdvance>(marker.clone()).map_err(|_| unreadable())?;
    if marker["stream"] != relocation.stream
        || before.prev_day.as_deref() != Some(&relocation.source.day)
        || before.prev_segment.as_deref() != Some(&relocation.source.segment)
    {
        return Err(refused("journal.cli.segment.relocation.successor"));
    }
    let after = StreamAdvance {
        prev_day: Some(relocation.destination.day.clone()),
        prev_segment: Some(relocation.destination.segment.clone()),
        seq: before.seq,
    };
    marker["prev_day"] = Value::from(relocation.destination.day.as_str());
    marker["prev_segment"] = Value::from(relocation.destination.segment.as_str());
    guard
        .before_phase(&[&successor.path])
        .map_err(RelocationError)?;
    let failed = |error: SegmentError| RelocationError(error.to_string());
    let copy = match record {
        Some(record) => TailMarkerCopy::take(record, &successor.day, &successor.segment, &before)
            .map_err(failed)?,
        None => None,
    };
    let written = write_json(path, &marker, JsonWriteOptions::default())
        .map_err(|error| RelocationError(error.to_string()));
    if written.is_ok() {
        mutated_days.insert(successor.day.clone());
    }
    let kept = copy.map_or(Ok(()), |copy| {
        copy.put(if written.is_ok() { &after } else { &before })
            .map_err(failed)
    });
    written.and(kept)
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::fs;

    use serde_json::json;
    #[cfg(feature = "full-tests")]
    use solstone_core_journal_io::activity_obligations::run_with_spoiled_looks;

    use super::*;
    use crate::test_support::TempDir;

    struct Fixture {
        root: TempDir,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                root: TempDir::new(),
            }
        }

        fn path(&self) -> &Path {
            self.root.path()
        }

        fn end(&self, day: &str, stream: &str, segment: &str) -> RelocationEnd {
            let (disk_rel, parent_rel) = if stream == solstone_core_journal_io::DEFAULT_STREAM {
                (
                    format!("chronicle/{day}/{segment}"),
                    format!("chronicle/{day}"),
                )
            } else {
                (
                    format!("chronicle/{day}/{stream}/{segment}"),
                    format!("chronicle/{day}/{stream}"),
                )
            };
            RelocationEnd {
                day: day.to_owned(),
                segment: segment.to_owned(),
                path: crate::segment_dir::SegmentDir::resolve(self.path(), day, segment, stream)
                    .expect("valid fixture endpoint")
                    .path()
                    .to_path_buf(),
                disk_rel,
                parent_rel,
            }
        }

        fn create(&self, end: &RelocationEnd, marker: Value) -> &Self {
            fs::create_dir_all(&end.path).expect("segment directory");
            fs::write(
                end.path.join("stream.json"),
                serde_json::to_string(&marker).expect("marker serializes"),
            )
            .expect("marker written");
            self
        }

        fn stream_state(&self, stream: &str, day: &str, segment: &str, seq: u64) -> PathBuf {
            let path = self.path().join("streams").join(format!("{stream}.json"));
            fs::create_dir_all(path.parent().expect("streams parent")).expect("streams directory");
            fs::write(
                &path,
                serde_json::to_string(&json!({
                    "name": stream, "kind": "capture", "host": "desk", "platform": "linux",
                    "created_at": 7, "last_day": day, "last_segment": segment, "seq": seq,
                    // Tail repair never rewrites identity keys; a legacy "did" stays "did".
                    "did": "device-1", "source": "microphone", "unknown": {"kept": true}
                }))
                .expect("state serializes"),
            )
            .expect("state written");
            path
        }
    }

    fn relocation<'a>(
        journal: &'a Path,
        source: &'a RelocationEnd,
        destination: &'a RelocationEnd,
        successor: Option<&'a RelocationEnd>,
        stream: &'a str,
        sequence: u64,
    ) -> Relocation<'a> {
        Relocation {
            journal,
            source,
            destination,
            successor,
            stream,
            sequence,
            locks: LockOptions::default(),
            admit: &|| Ok(()),
        }
    }

    #[test]
    fn all_four_durable_steps_land_and_preserve_unowned_marker_and_event_content() {
        let fixture = Fixture::new();
        let source = fixture.end("20260304", "_default", "090000_60");
        let destination = fixture.end("20260305", "_default", "090000_60");
        let successor = fixture.end("20260307", "_default", "100000_60");
        fixture.create(&source, json!({"stream": "workstation", "seq": 5}));
        fixture.create(
            &successor,
            json!({"stream": "workstation", "seq": 6, "prev_day": "20260304",
                "prev_segment": "090000_60", "unknown": "kept"}),
        );
        fs::write(
            source.path.join("events.jsonl"),
            "{\"day\":\"20260304\",\"segment\":\"090000_60\"}\nnot json\n\n",
        )
        .expect("events written");
        let state = fixture.stream_state("workstation", "20260304", "090000_60", 5);
        let before: Value =
            serde_json::from_str(&fs::read_to_string(&state).expect("state read")).expect("state");

        let outcome = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            Some(&successor),
            "workstation",
            5,
        ))
        .expect("relocation applies");

        assert!(!source.path.exists());
        assert!(destination.path.is_dir());
        assert_eq!(outcome.events, Ok(1));
        let events =
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read");
        assert!(events.contains("\"day\":\"20260305\""));
        assert!(events.contains("not json\n\n"));
        assert_eq!(outcome.successor, Some(Ok(())));
        let patched: Value = serde_json::from_str(
            &fs::read_to_string(successor.path.join("stream.json")).expect("marker read"),
        )
        .expect("marker");
        assert_eq!(patched["prev_day"], "20260305");
        assert_eq!(patched["prev_segment"], "090000_60");
        assert_eq!(patched["unknown"], "kept");
        assert!(matches!(
            outcome.tail,
            RepairOutcome::Repaired | RepairOutcome::Unchanged(_)
        ));
        let repaired: Value =
            serde_json::from_str(&fs::read_to_string(&state).expect("state read")).expect("state");
        // Tail repair patches last_day/last_segment/seq in place; "did" is preserved verbatim.
        for key in [
            "did",
            "source",
            "created_at",
            "kind",
            "host",
            "platform",
            "unknown",
        ] {
            assert_eq!(
                repaired.get(key),
                before.get(key),
                "{key} was not preserved"
            );
        }
        assert_eq!(repaired["last_day"], "20260305");
    }

    fn device() -> String {
        format!("sha256:{}", "1".repeat(64))
    }

    /// Upload to a bound stream as ingest does, creating the segment's folder.
    fn upload(fixture: &Fixture, day: &str, segment: &str) -> Result<StreamAdvance, SegmentError> {
        let dir = crate::SegmentDir::resolve(fixture.path(), day, segment, "desk").unwrap();
        fs::create_dir_all(dir.path()).unwrap();
        crate::advance_bound_stream(
            "desk",
            day,
            segment,
            &dir,
            crate::StreamHints::default(),
            &device(),
            "desk",
        )
    }

    /// A stream whose first recordings came in the way uploads do.
    fn uploaded(segments: &[(&str, &str)]) -> Fixture {
        let fixture = Fixture::new();
        crate::bind_named_stream(
            fixture.path(),
            segments[0].0,
            segments[0].1,
            "desk",
            &device(),
            "desk",
            &crate::StreamHints::default(),
        )
        .unwrap();
        for (day, segment) in segments {
            upload(&fixture, day, segment).unwrap();
        }
        fixture
    }

    fn record_of(fixture: &Fixture) -> Value {
        let path = stream_record_path(fixture.path(), "desk");
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    fn marker_of(end: &RelocationEnd) -> Value {
        serde_json::from_slice(&fs::read(end.path.join("stream.json")).unwrap()).unwrap()
    }

    fn move_first(fixture: &Fixture, back: bool) -> RelocationOutcome {
        let mut ends = [
            fixture.end("20260304", "desk", "090000_60"),
            fixture.end("20260303", "desk", "090000_60"),
        ];
        if back {
            ends.reverse();
        }
        let next = fixture.end("20260304", "desk", "100000_60");
        relocate_segment(&relocation(
            fixture.path(),
            &ends[0],
            &ends[1],
            Some(&next),
            "desk",
            1,
        ))
        .unwrap()
    }

    #[test]
    fn uploads_continue_after_the_recording_before_the_latest_moves() {
        let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
        let next = fixture.end("20260304", "desk", "100000_60");
        let outcome = move_first(&fixture, false);
        assert_eq!(outcome.successor, Some(Ok(())));
        assert_eq!(
            outcome.tail,
            RepairOutcome::Unchanged(crate::UnchangedReason::RecordAhead)
        );
        let (record, marker) = (record_of(&fixture), marker_of(&next));
        assert_eq!(marker["prev_day"], "20260303");
        for key in ["prev_day", "prev_segment", "seq"] {
            assert_eq!(record["last_marker"][key], marker[key], "{key}");
        }
        assert_eq!(record["seq"], 2);
        // The latest one sent again, then a new one.
        let again = upload(&fixture, "20260304", "100000_60").unwrap();
        assert_eq!(
            (again.seq, again.prev_day.as_deref()),
            (2, Some("20260303"))
        );
        assert_eq!(upload(&fixture, "20260304", "110000_60").unwrap().seq, 3);
    }

    #[test]
    fn a_later_tail_and_a_copy_that_already_disagrees_are_left_as_they_are() {
        // The recording after the moved one isn't the latest.
        let fixture = uploaded(&[
            ("20260304", "090000_60"),
            ("20260304", "100000_60"),
            ("20260304", "110000_60"),
        ]);
        let before = record_of(&fixture);
        assert_eq!(move_first(&fixture, false).successor, Some(Ok(())));
        assert_eq!(record_of(&fixture), before);
        assert_eq!(upload(&fixture, "20260304", "120000_60").unwrap().seq, 4);

        // A stream stopped by an earlier version's move: only the marker went.
        let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
        let stopped = record_of(&fixture);
        move_first(&fixture, false);
        write_json(
            stream_record_path(fixture.path(), "desk"),
            &stopped,
            JsonWriteOptions::default(),
        )
        .unwrap();
        assert!(upload(&fixture, "20260304", "110000_60").is_err());
        assert_eq!(record_of(&fixture), stopped);
        // Moving the recording back makes the two agree again.
        assert_eq!(move_first(&fixture, true).successor, Some(Ok(())));
        assert_eq!(record_of(&fixture), stopped);
        assert_eq!(upload(&fixture, "20260304", "110000_60").unwrap().seq, 3);

        // One that disagrees for another reason isn't made to agree by a move.
        let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
        let mut other = record_of(&fixture);
        other["last_marker"]["prev_day"] = json!("20260301");
        write_json(
            stream_record_path(fixture.path(), "desk"),
            &other,
            JsonWriteOptions::default(),
        )
        .unwrap();
        assert_eq!(move_first(&fixture, false).successor, Some(Ok(())));
        assert_eq!(record_of(&fixture), other);
        assert!(upload(&fixture, "20260304", "110000_60").is_err());
    }

    #[test]
    fn every_stop_while_the_next_marker_changes_leaves_a_stream_that_advances() {
        for stop in ["copy taken", "marker written", "marker not written"] {
            let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
            let next = fixture.end("20260304", "desk", "100000_60");
            let path = stream_record_path(fixture.path(), "desk");
            let advance: StreamAdvance = serde_json::from_value(marker_of(&next)).unwrap();
            let copy = TailMarkerCopy::take(&path, "20260304", "100000_60", &advance)
                .unwrap()
                .expect("the copy is the marker");
            assert!(record_of(&fixture).get("last_marker").is_none());
            if stop == "marker written" {
                let mut marker = marker_of(&next);
                marker["prev_day"] = json!("20260303");
                write_json(
                    next.path.join("stream.json"),
                    &marker,
                    JsonWriteOptions::default(),
                )
                .unwrap();
            } else if stop == "marker not written" {
                copy.put(&advance).unwrap();
                assert_eq!(record_of(&fixture)["last_marker"]["prev_day"], "20260304");
            }
            assert_eq!(
                upload(&fixture, "20260304", "110000_60").unwrap().seq,
                3,
                "{stop}"
            );
        }
    }

    #[test]
    fn a_move_refuses_before_it_starts_when_it_could_not_finish() {
        // The recording before the latest, and the latest itself.
        for (segment, successor, seq) in [("090000_60", true, 1), ("100000_60", false, 2)] {
            for held in ["stream record", "next recording", "caller"] {
                if held == "next recording" && !successor {
                    continue;
                }
                let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
                let source = fixture.end("20260304", "desk", segment);
                let destination = fixture.end("20260303", "desk", segment);
                let next = fixture.end("20260304", "desk", "100000_60");
                let before = (record_of(&fixture), marker_of(&source), marker_of(&next));
                let no_wait = LockOptions {
                    timeout: std::time::Duration::ZERO,
                    ..LockOptions::default()
                };
                let record = stream_record_path(fixture.path(), "desk");
                let _record =
                    (held == "stream record").then(|| hold_lock(&record, no_wait).unwrap());
                let _next = (held == "next recording").then(|| {
                    crate::output_attempt::SegmentMutation::acquire(&next.path, no_wait).unwrap()
                });
                let seen = std::cell::Cell::new(false);
                let admit = || {
                    // Everything the later steps need is already held.
                    assert!(hold_lock(&record, no_wait).is_err());
                    for path in [&source.path, &destination.path, &next.path] {
                        let taken = crate::output_attempt::SegmentMutation::acquire(path, no_wait);
                        assert!(taken.is_err());
                    }
                    seen.set(true);
                    Err(RelocationError::new("held"))
                };
                let mut request = relocation(
                    fixture.path(),
                    &source,
                    &destination,
                    successor.then_some(&next),
                    "desk",
                    seq,
                );
                request.locks = no_wait;
                request.admit = &admit;
                let refused = relocate_segment(&request).unwrap_err();
                assert_eq!(
                    matches!(refused, RelocationRefusal::Held(_)),
                    held == "caller",
                    "{held}: {refused:?}"
                );
                assert_eq!(seen.get(), held == "caller");
                assert!(!destination.path.exists());
                assert_eq!(
                    before,
                    (record_of(&fixture), marker_of(&source), marker_of(&next))
                );
            }
        }
    }

    #[test]
    fn a_next_recording_that_follows_another_one_is_left_as_it_is() {
        let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
        let next = fixture.end("20260304", "desk", "100000_60");
        for (key, value) in [("prev_segment", "080000_60"), ("stream", "other")] {
            let original = marker_of(&next);
            let mut marker = original.clone();
            marker[key] = json!(value);
            fs::write(next.path.join("stream.json"), marker.to_string()).unwrap();
            let record = record_of(&fixture);
            let ends = [
                fixture.end("20260304", "desk", "090000_60"),
                fixture.end("20260303", "desk", "090000_60"),
            ];
            let go = |from: &RelocationEnd, to: &RelocationEnd| {
                relocate_segment(&relocation(
                    fixture.path(),
                    from,
                    to,
                    Some(&next),
                    "desk",
                    1,
                ))
                .unwrap()
            };
            assert!(go(&ends[0], &ends[1]).successor.unwrap().is_err());
            assert_eq!(marker_of(&next), marker);
            assert_eq!(record_of(&fixture), record);
            assert!(go(&ends[1], &ends[0]).successor.unwrap().is_err());
            fs::write(next.path.join("stream.json"), original.to_string()).unwrap();
        }
    }

    #[test]
    fn a_stream_record_that_cannot_be_read_does_not_stop_the_next_marker() {
        for damaged in ["{\"seq\":", "[]", "{\"seq\":\"two\"}"] {
            let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
            let next = fixture.end("20260304", "desk", "100000_60");
            let record = stream_record_path(fixture.path(), "desk");
            fs::write(&record, damaged).unwrap();
            let outcome = move_first(&fixture, false);
            assert_eq!(outcome.successor, Some(Ok(())), "{damaged}");
            assert_eq!(outcome.tail, RepairOutcome::Malformed, "{damaged}");
            assert_eq!(marker_of(&next)["prev_day"], "20260303");
            assert_eq!(fs::read_to_string(&record).unwrap(), damaged);
        }
    }

    #[test]
    fn the_latest_recording_keeps_its_exact_copy_when_it_moves() {
        let fixture = uploaded(&[("20260304", "090000_60"), ("20260304", "100000_60")]);
        let before = record_of(&fixture);
        let latest = fixture.end("20260304", "desk", "100000_60");
        let destination = fixture.end("20260305", "desk", "100000_60");
        let go = |from: &RelocationEnd, to: &RelocationEnd| {
            relocate_segment(&relocation(fixture.path(), from, to, None, "desk", 2)).unwrap()
        };
        assert_eq!(go(&latest, &destination).tail, RepairOutcome::Repaired);
        let after = record_of(&fixture);
        assert_eq!(after["last_day"], "20260305");
        assert_eq!(after["last_marker"], before["last_marker"]);
        assert!(after["last_marker"].is_object());
        // A copy that disagrees with the marker is dropped, as it always was.
        let mut other = after.clone();
        other["last_marker"]["prev_day"] = json!("20260301");
        write_json(
            stream_record_path(fixture.path(), "desk"),
            &other,
            JsonWriteOptions::default(),
        )
        .unwrap();
        assert_eq!(go(&destination, &latest).tail, RepairOutcome::Repaired);
        assert!(record_of(&fixture).get("last_marker").is_none());
        assert_eq!(upload(&fixture, "20260304", "110000_60").unwrap().seq, 3);
    }

    #[test]
    fn a_memory_saves_after_the_latest_one_moves() {
        let fixture = Fixture::new();
        let source = "f".repeat(64);
        let cid = format!("sha256:{source}");
        let stream = format!("agent-memory-{source}");
        let save = |segment: &str| {
            let dir =
                crate::SegmentDir::resolve(fixture.path(), "20260304", segment, &stream).unwrap();
            fs::create_dir_all(dir.path()).unwrap();
            let live = solstone_core_journal_io::hold_lock(dir.path(), LockOptions::default());
            crate::advance_agent_memory_stream(
                &stream,
                "20260304",
                segment,
                &dir,
                &cid,
                &source,
                &live.unwrap(),
            )
        };
        crate::bind_agent_memory_stream(
            fixture.path(),
            "20260304",
            "090000_1",
            &stream,
            &cid,
            &source,
        )
        .unwrap();
        save("090000_1").unwrap();
        save("100000_1").unwrap();
        relocate_segment(&relocation(
            fixture.path(),
            &fixture.end("20260304", &stream, "100000_1"),
            &fixture.end("20260303", &stream, "100000_1"),
            None,
            &stream,
            2,
        ))
        .unwrap();
        let third = save("110000_1").unwrap();
        assert_eq!(
            (third.seq, third.prev_day.as_deref()),
            (3, Some("20260303"))
        );
    }

    #[test]
    fn a_glow_stays_where_its_receipt_names_or_goes_back_there() {
        const ID: &str = "00000000-0000-4000-8000-000000000002";
        for device in [None, Some("watch")] {
            let fixture = Fixture::new();
            // The journal is often reached by a path that isn't its canonical one.
            #[cfg(unix)]
            let link = {
                let link = fixture.path().join("here");
                std::os::unix::fs::symlink(fixture.path(), &link).unwrap();
                link
            };
            #[cfg(windows)]
            let link = fixture.path().to_path_buf();
            let source = fixture.end("20260304", "lab_glow", "090000_60");
            let destination = fixture.end("20260305", "lab_glow", "090000_60");
            fixture.create(&source, json!({"stream": "lab_glow", "seq": 1}));
            let mut manifest = json!({
                "id": ID, "source": "glow", "owner": true, "opened_at": "2026-03-04T09:00:00Z",
                "duration_ms": 60000, "text": "", "typing_ms": [],
                "media": [{"file": "glow-0.gwav", "kind": "voice", "at_ms": 0}],
            });
            if let Some(device) = device {
                manifest["device"] = json!(device);
            }
            let manifest = manifest.to_string();
            fs::write(source.path.join("glow.json"), &manifest).unwrap();
            fs::write(source.path.join("glow-0.gwav"), b"voice").unwrap();
            let proof = |name: &str, bytes: &[u8]| {
                let digest = <sha2::Sha256 as sha2::Digest>::digest(bytes);
                json!({"written": name, "size": bytes.len(), "sha256": format!("{digest:x}")})
            };
            let event = json!({
                "record_type": "device_ingest", "stream": "lab_glow", "cid": "lab",
                "source": if device.is_some() { "watch-glow" } else { "glow" },
                "day": "20260304", "segment": "090000_60",
                "files": [proof("glow.json", manifest.as_bytes()), proof("glow-0.gwav", b"voice")],
            });
            fs::write(source.path.join("events.jsonl"), format!("{event}\n")).unwrap();
            let received = fixture.path().join("config").join("glow").join("received");
            fs::create_dir_all(&received).unwrap();
            fs::write(
                received.join(ID),
                json!({"done": true, "day": "20260304", "stream": "lab_glow",
                    "key": "090000_60", "cid": "lab"})
                .to_string(),
            )
            .unwrap();
            let go = |from: &RelocationEnd, to: &RelocationEnd| {
                relocate_segment(&relocation(&link, from, to, None, "lab_glow", 1))
            };
            let loads = |end: &RelocationEnd| crate::glow::load(&end.path).is_some();
            assert_eq!(loads(&source), crate::glow::ENABLED);
            assert!(matches!(
                go(&source, &destination),
                Err(RelocationRefusal::Held(_))
            ));
            assert!(source.path.is_dir() && !destination.path.exists());
            assert_eq!(loads(&source), crate::glow::ENABLED);
            // As an earlier version left it: only the way back is open.
            fs::create_dir_all(destination.path.parent().unwrap()).unwrap();
            fs::rename(&source.path, &destination.path).unwrap();
            let events = destination.path.join("events.jsonl");
            let moved = fs::read_to_string(&events)
                .unwrap()
                .replace("20260304", "20260305");
            fs::write(&events, moved).unwrap();
            assert!(!loads(&destination));
            let third = fixture.end("20260306", "lab_glow", "090000_60");
            assert!(matches!(
                go(&destination, &third),
                Err(RelocationRefusal::Held(_))
            ));
            go(&destination, &source).unwrap();
            assert_eq!(loads(&source), crate::glow::ENABLED);
            // Without its receipt nothing shows where it belongs.
            fs::remove_file(received.join(ID)).unwrap();
            assert!(matches!(
                go(&source, &destination),
                Err(RelocationRefusal::Held(_))
            ));
        }
    }

    /// Five of the looks come after the folder has moved, where only the import
    /// could finish what a refusal leaves. It moves a segment 19 times.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_listing_that_changes_during_any_one_look_stops_nothing() {
        let moved = |first, times| {
            let fixture = Fixture::new();
            let source = fixture.end("20260304", "_default", "090000_60");
            let destination = fixture.end("20260305", "_default", "090000_60");
            let successor = fixture.end("20260307", "_default", "100000_60");
            fixture.create(&source, json!({"stream": "workstation", "seq": 5}));
            fixture.create(
                &successor,
                json!({"stream": "workstation", "seq": 6, "prev_day": "20260304",
                    "prev_segment": "090000_60"}),
            );
            fs::write(
                source.path.join("events.jsonl"),
                "{\"day\":\"20260304\",\"segment\":\"090000_60\"}\n",
            )
            .expect("events written");
            fixture.stream_state("workstation", "20260304", "090000_60", 5);
            let (outcome, looks) = run_with_spoiled_looks(first, times, || {
                relocate_segment(&relocation(
                    fixture.path(),
                    &source,
                    &destination,
                    Some(&successor),
                    "workstation",
                    5,
                ))
            });
            let whole = outcome.is_ok_and(|outcome| {
                outcome.events == Ok(1)
                    && outcome.successor == Some(Ok(()))
                    && matches!(
                        outcome.tail,
                        RepairOutcome::Repaired | RepairOutcome::Unchanged(_)
                    )
            });
            (whole, destination.path.is_dir(), looks)
        };
        let (whole, _, looks) = moved(1, 0);
        assert!(whole);
        assert_eq!(looks, 8);
        for nth in 1..=looks {
            let (whole, _, again) = moved(nth, 1);
            assert!(whole && again == looks + 1, "look {nth}");
        }
        // One that keeps changing still refuses, before and after the move.
        for nth in 1..=looks {
            assert!(!moved(nth, 3).0, "look {nth}");
        }
        assert!(!moved(1, 3).1 && moved(looks, 3).1);
    }

    #[test]
    fn a_destination_appearing_after_planning_refuses_without_touching_either_segment() {
        let fixture = Fixture::new();
        let source = fixture.end("20260304", "work", "090000_60");
        let destination = fixture.end("20260305", "work", "090000_60");
        fixture.create(&source, json!({"stream": "work", "seq": 1}));
        fixture.create(&destination, json!({"sentinel": true}));
        let source_before = fs::read(source.path.join("stream.json")).expect("source read");

        let refusal = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            None,
            "work",
            1,
        ))
        .expect_err("collision refuses");

        assert!(matches!(refusal, RelocationRefusal::DestinationExists));
        assert!(source.path.is_dir());
        assert_eq!(
            fs::read(source.path.join("stream.json")).expect("source read"),
            source_before
        );
        let held: Value = serde_json::from_str(
            &fs::read_to_string(destination.path.join("stream.json")).expect("destination read"),
        )
        .expect("marker");
        assert_eq!(held["sentinel"], true);
    }

    #[test]
    fn a_missing_source_refuses_and_leaves_the_created_destination_parent_empty() {
        let fixture = Fixture::new();
        let source = fixture.end("20260304", "work", "090000_60");
        let destination = fixture.end("20260305", "work", "090000_60");

        let refusal = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            None,
            "work",
            1,
        ))
        .expect_err("absent source refuses");

        assert!(matches!(refusal, RelocationRefusal::Failed(_)));
        assert!(!destination.path.exists());
    }

    #[test]
    fn an_absent_successor_is_not_patched_and_a_malformed_one_reports_without_unwinding() {
        let fixture = Fixture::new();
        let source = fixture.end("20260304", "work", "090000_60");
        let destination = fixture.end("20260305", "work", "090000_60");
        fixture.create(&source, json!({"stream": "work", "seq": 1}));
        let outcome = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            None,
            "work",
            1,
        ))
        .expect("relocation applies");
        assert_eq!(outcome.successor, None);
        assert!(destination.path.is_dir());

        let fixture = Fixture::new();
        let source = fixture.end("20260304", "work", "090000_60");
        let destination = fixture.end("20260305", "work", "090000_60");
        let successor = fixture.end("20260306", "work", "100000_60");
        fixture.create(&source, json!({"stream": "work", "seq": 1}));
        fs::create_dir_all(&successor.path).expect("successor directory");
        fs::write(successor.path.join("stream.json"), "{ not json").expect("marker written");

        let outcome = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            Some(&successor),
            "work",
            1,
        ))
        .expect("relocation applies");

        assert_eq!(
            outcome.successor,
            Some(Err(RelocationError::new("could not read marker")))
        );
        assert!(destination.path.is_dir(), "the move is not unwound");
    }

    #[test]
    fn a_stream_without_a_record_reports_no_record_after_the_directory_has_moved() {
        let fixture = Fixture::new();
        let source = fixture.end("20260304", "work", "090000_60");
        let destination = fixture.end("20260305", "work", "090000_60");
        fixture.create(&source, json!({"stream": "work", "seq": 1}));

        let outcome = relocate_segment(&relocation(
            fixture.path(),
            &source,
            &destination,
            None,
            "work",
            1,
        ))
        .expect("relocation applies");

        assert_eq!(outcome.tail, RepairOutcome::NoRecord);
        assert!(destination.path.is_dir());
    }

    /// Build one flat day-child segment with an optional marker and content.
    #[test]
    fn key_search_returns_the_candidate_when_free_and_claims_nothing_either_way() {
        let fixture = Fixture::new();
        let parent = fixture
            .path()
            .join("chronicle")
            .join("20260305")
            .join("work");
        fs::create_dir_all(&parent).expect("parent directory");

        assert_eq!(
            available_segment_key(&parent, "090000_60", 100).expect("search runs"),
            Some("090000_60".to_owned())
        );
        assert!(!parent.join("090000_60").exists(), "nothing was claimed");

        fs::create_dir_all(parent.join("090000_60")).expect("occupied key");
        let chosen = available_segment_key(&parent, "090000_60", 100)
            .expect("search runs")
            .expect("a free key exists");
        assert_ne!(chosen, "090000_60");
        assert!(!parent.join(&chosen).exists(), "nothing was claimed");

        assert!(available_segment_key(&parent, "not-a-key", 100).is_err());
    }

    #[test]
    fn restamp_relocated_events_restamps_stale_skips_current_and_absent_and_refuses_deleted() {
        let fixture = Fixture::new();
        let destination = fixture.end("20260305", "work", "090000_60");
        fixture.create(&destination, json!({"stream": "work", "seq": 1}));

        // Absent events.jsonl is a zero-write no-op.
        assert_eq!(
            restamp_relocated_events(fixture.path(), &destination),
            Ok(0)
        );
        assert!(!destination.path.join("events.jsonl").exists());

        // Stale-day, stale-segment, missing-field, and non-string-field JSON objects
        // are stamped while non-JSON lines survive untouched.
        fs::write(
            destination.path.join("events.jsonl"),
            "{\"day\":\"20260304\",\"segment\":\"090000_60\"}\n{\"day\":\"20260305\",\"segment\":\"080000_60\"}\n{\"event\":\"bare\"}\n{\"day\":123,\"segment\":\"090000_60\"}\nnot json\n",
        )
        .expect("events written");
        assert_eq!(
            restamp_relocated_events(fixture.path(), &destination),
            Ok(4)
        );
        let stamped =
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read");
        let lines: Vec<&str> = stamped.lines().collect();
        assert_eq!(lines.len(), 5);
        for line in &lines[..4] {
            let value: Value = serde_json::from_str(line).expect("json line");
            assert_eq!(value["day"], "20260305");
            assert_eq!(value["segment"], "090000_60");
        }
        assert_eq!(lines[4], "not json");

        // Already-current events.jsonl returns Ok(0) without rewriting bytes.
        // Non-canonical whitespace and no trailing newline distinguish a true
        // zero-write no-op from re-serializing identical fields.
        let exact_current = "{ \"segment\": \"090000_60\", \"day\": \"20260305\", \"keep\": 1 }";
        fs::write(destination.path.join("events.jsonl"), exact_current).expect("events written");
        assert_eq!(
            restamp_relocated_events(fixture.path(), &destination),
            Ok(0)
        );
        assert_eq!(
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read"),
            exact_current
        );

        // Owner-deleted destination refuses without modifying events.jsonl.
        let stale = "{\"day\":\"20260304\",\"segment\":\"090000_60\"}\n";
        fs::write(destination.path.join("events.jsonl"), stale).expect("events written");
        fs::write(
            destination.path.join("tombstone.json"),
            b"{\"deleted\":true}",
        )
        .expect("tombstone written");
        assert!(restamp_relocated_events(fixture.path(), &destination).is_err());
        assert_eq!(
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read"),
            stale
        );
    }

    #[test]
    fn restamp_relocated_events_enforces_segment_lock_and_activity_cooperation() {
        let fixture = Fixture::new();
        let destination = fixture.end("20260305", "work", "090000_60");
        fixture.create(&destination, json!({"stream": "work", "seq": 1}));
        let stale = "{\"day\":\"20260304\",\"segment\":\"090000_60\"}\n";
        fs::write(destination.path.join("events.jsonl"), stale).expect("events written");

        // Held SegmentMutation lock refuses without modifying events.jsonl.
        let held_pivot = crate::output_attempt::SegmentMutation::acquire_for(
            &destination.path,
            LockOptions {
                timeout: std::time::Duration::ZERO,
                ..LockOptions::default()
            },
            solstone_core_cli_copy::ENGLISH,
        )
        .expect("segment mutation lock acquired");
        assert!(restamp_relocated_events(fixture.path(), &destination).is_err());
        assert_eq!(
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read"),
            stale
        );
        drop(held_pivot);

        // Held ActivityLease refuses without modifying events.jsonl.
        let root_handle = std::sync::Arc::new(
            solstone_core_journal_io::JournalRoot::open(fixture.path()).unwrap(),
        );
        let held_activity =
            solstone_core_journal_io::activity::ActivityLease::try_acquire(root_handle)
                .expect("activity lease acquired");
        assert!(restamp_relocated_events(fixture.path(), &destination).is_err());
        assert_eq!(
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read"),
            stale
        );
        drop(held_activity);

        // Once both locks are released, restamping succeeds.
        assert_eq!(
            restamp_relocated_events(fixture.path(), &destination),
            Ok(1)
        );
        let stamped =
            fs::read_to_string(destination.path.join("events.jsonl")).expect("events read");
        assert!(stamped.contains("\"day\":\"20260305\""));
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Publication of already-created import segments and files.

use std::collections::{BTreeSet, HashSet};
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_format::content::strava_body::STRAVA_STREAM;
use solstone_core_journal_io::{AtomicWriteError, JsonWriteOptions, write_json};
use solstone_core_segment::{
    SegmentError, StreamAdvance, StreamHints, UnboundStreamAdvanceError, advance_unbound_stream,
    touch_stream_health_marker,
};

use crate::events::{
    EnrichmentReady, EventEmitter, ObservedSegment, emit_enrichment_ready, emit_observe_observed,
    emit_supervisor_drain,
};

pub const LEGACY_PUBLICATION_SCHEMA: &str = "solstone.import.publication.v1";
pub const PUBLICATION_SCHEMA: &str = "solstone.import.publication.v2";

#[derive(Clone, Debug)]
pub struct CreatedSegment {
    pub day: String,
    pub segment: String,
    pub stream: String,
    pub hints: StreamHints,
}

pub struct PublicationInput<'a> {
    pub journal: &'a Path,
    pub import_dir: Option<&'a Path>,
    pub import_id: &'a str,
    pub importer: &'a str,
    pub revision: Option<&'a str>,
    pub segments: &'a [CreatedSegment],
    pub files_created: &'a [PathBuf],
    /// Files queued for search alone. They bind no segment, mark no day as
    /// changed and ask for no processing: calendar note files beside an
    /// import's transcripts, and those a re-save removed.
    pub index_only: &'a [PathBuf],
    pub may_write_record: Option<&'a (dyn Fn() -> bool + 'a)>,
}

#[derive(Debug)]
pub enum PublishError {
    Thinking(String),
    RecordWrite(AtomicWriteError),
    RecordRead {
        path: PathBuf,
        source: std::io::Error,
    },
    RecordDecode {
        path: PathBuf,
        source: serde_json::Error,
    },
    /// Cancellation or a refused predicate won before any publication side effect.
    NotAdmitted,
    /// The attempt generation changed after stream, index, or marker writes
    /// had started. The publication record and its events were not written.
    Superseded,
}

impl fmt::Display for PublishError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Thinking(error) => formatter.write_str(error),
            Self::RecordWrite(error) => error.fmt(formatter),
            Self::RecordRead { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::RecordDecode { path, source } => {
                write!(formatter, "{}: {source}", path.display())
            }
            Self::NotAdmitted => formatter.write_str("import stopped before publication"),
            Self::Superseded => formatter.write_str("publication superseded by a newer attempt"),
        }
    }
}

impl Error for PublishError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Thinking(_) | Self::NotAdmitted | Self::Superseded => None,
            Self::RecordWrite(error) => Some(error),
            Self::RecordRead { source, .. } => Some(source),
            Self::RecordDecode { source, .. } => Some(source),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicationStatus {
    Success,
    Failure,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SegmentBindingOutcome {
    Bound {
        prev_day: Option<String>,
        prev_segment: Option<String>,
        seq: u64,
    },
    OwnerDeleted,
    FailedAtAdvance {
        error: String,
    },
    FailedAtMarkerWrite {
        error: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SegmentPublicationOutcome {
    pub day: String,
    pub segment: String,
    pub stream: String,
    pub outcome: SegmentBindingOutcome,
    /// The segment held only body records when published, so it asks for no
    /// thinking. Left out when false, which keeps every earlier record's bytes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body_only: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct QueuedFile {
    pub path: PathBuf,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct IndexedFileError {
    pub path: PathBuf,
    pub error: String,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct IndexPublicationOutcomes {
    #[serde(default, alias = "published")]
    pub queued: Vec<QueuedFile>,
    pub declined: Vec<PathBuf>,
    pub errored: Vec<IndexedFileError>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DayMarkerStatus {
    Touched,
    Failed { error: String },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DayMarkerOutcome {
    pub day: String,
    pub outcome: DayMarkerStatus,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PublicationRecord {
    pub schema: String,
    pub status: PublicationStatus,
    pub segments: Vec<SegmentPublicationOutcome>,
    pub indexing: IndexPublicationOutcomes,
    pub day_markers: Vec<DayMarkerOutcome>,
}

/// How many arrived segments one import announces. Open pages refresh on any one of them, and
/// thinking starts from the drain that follows, which finds every segment on disk. Each one is
/// its own connection and goes to every listener, so tens of thousands at once swamp them.
const ANNOUNCED_SEGMENTS: usize = 32;

/// Whether a file sits in any of these segments, each a day, stream and segment.
/// One lookup per file: an import can hold tens of thousands of both.
fn is_path_under_any(path: &Path, segments: &HashSet<[&str; 3]>) -> bool {
    if segments.is_empty() {
        return false;
    }
    let components: Vec<&str> = path
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    components
        .windows(4)
        .any(|w| w[0] == "chronicle" && segments.contains(&[w[1], w[2], w[3]]))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueFileOutcome {
    Queued,
    Declined,
}

/// Injectable publication side effects. Real and fake implementations share one seam.
pub trait PublicationOperations {
    fn advance_stream(
        &self,
        journal: &Path,
        segment: &CreatedSegment,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError>;
    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String>;
    fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String>;
    /// A day that gained only body records moves this marker, not the stream
    /// marker, whose completion it would hold open with no daily work to close it.
    fn touch_body_marker(&self, _journal: &Path, _day: &str) -> Result<(), String> {
        Ok(())
    }
    fn emit_observed(
        &self,
        journal: &Path,
        revision: Option<&str>,
        day: &str,
        segment: &str,
        stream: &str,
    );
    fn emit_enrichment_ready(
        &self,
        journal: &Path,
        revision: Option<&str>,
        import_id: &str,
        importer: &str,
        days: &[String],
        entries_written: u64,
    );
    fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str);
}

pub struct NativePublicationOperations;

impl PublicationOperations for NativePublicationOperations {
    fn advance_stream(
        &self,
        journal: &Path,
        segment: &CreatedSegment,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        advance_unbound_stream(
            journal,
            &segment.stream,
            &segment.day,
            &segment.segment,
            segment.hints.clone(),
        )
    }

    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
        if !solstone_core_indexer_store::scan::publication_path_is_indexable(journal, path) {
            return Ok(QueueFileOutcome::Declined);
        }
        solstone_core_indexer_store::todo::enqueue_path(journal, path)
            .map(|()| QueueFileOutcome::Queued)
            .map_err(|error| error.to_string())
    }

    fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        touch_stream_health_marker(journal, day).map_err(|error| error.to_string())
    }

    fn touch_body_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        solstone_core_journal_io::bump_body_marker(journal, day)
            .map(drop)
            .map_err(|error| error.to_string())
    }

    fn emit_observed(
        &self,
        journal: &Path,
        revision: Option<&str>,
        day: &str,
        segment: &str,
        stream: &str,
    ) {
        let emitter = EventEmitter::new(journal, revision);
        emit_observe_observed(
            &emitter,
            &ObservedSegment {
                day: day.to_owned(),
                segment: segment.to_owned(),
                stream: stream.to_owned(),
            },
        );
    }

    fn emit_enrichment_ready(
        &self,
        journal: &Path,
        revision: Option<&str>,
        import_id: &str,
        importer: &str,
        days: &[String],
        entries_written: u64,
    ) {
        let emitter = EventEmitter::new(journal, revision);
        emit_enrichment_ready(
            &emitter,
            &EnrichmentReady {
                import_id: import_id.to_owned(),
                importer: importer.to_owned(),
                days: days.to_vec(),
                entries_written,
            },
        );
    }

    fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
        emit_supervisor_drain(&EventEmitter::new(journal, revision), day);
    }
}

impl<T: PublicationOperations + ?Sized> PublicationOperations for &T {
    fn advance_stream(
        &self,
        journal: &Path,
        segment: &CreatedSegment,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        (**self).advance_stream(journal, segment)
    }

    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
        (**self).enqueue_path(journal, path)
    }

    fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        (**self).touch_stream_health_marker(journal, day)
    }

    fn touch_body_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        (**self).touch_body_marker(journal, day)
    }

    fn emit_observed(
        &self,
        journal: &Path,
        revision: Option<&str>,
        day: &str,
        segment: &str,
        stream: &str,
    ) {
        (**self).emit_observed(journal, revision, day, segment, stream);
    }

    fn emit_enrichment_ready(
        &self,
        journal: &Path,
        revision: Option<&str>,
        import_id: &str,
        importer: &str,
        days: &[String],
        entries_written: u64,
    ) {
        (**self).emit_enrichment_ready(
            journal,
            revision,
            import_id,
            importer,
            days,
            entries_written,
        );
    }

    fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
        (**self).emit_drain(journal, revision, day);
    }
}

struct PendingDrain {
    journal: PathBuf,
    revision: Option<String>,
    day: String,
}

/// Coalesces repeated `supervisor/drain` notifications across multi-item syncs
/// into at most one wake per journal on [`Self::flush`] (or on [`Drop`] if a
/// caller returns early before explicit flush).
pub struct DeferredDrainOperations<O: PublicationOperations = NativePublicationOperations> {
    inner: O,
    pending: std::sync::Mutex<Option<PendingDrain>>,
}

impl<O: PublicationOperations> DeferredDrainOperations<O> {
    pub fn new(inner: O) -> Self {
        Self {
            inner,
            pending: std::sync::Mutex::new(None),
        }
    }

    /// Emit at most one coalesced `supervisor/drain` for any recorded publications.
    pub fn flush(&self) {
        let pending = self
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(pending) = pending {
            self.inner
                .emit_drain(&pending.journal, pending.revision.as_deref(), &pending.day);
        }
    }
}

impl<O: PublicationOperations> Drop for DeferredDrainOperations<O> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.flush();
        }
    }
}

impl<O: PublicationOperations> PublicationOperations for DeferredDrainOperations<O> {
    fn advance_stream(
        &self,
        journal: &Path,
        segment: &CreatedSegment,
    ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        self.inner.advance_stream(journal, segment)
    }

    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
        self.inner.enqueue_path(journal, path)
    }

    fn touch_stream_health_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        self.inner.touch_stream_health_marker(journal, day)
    }

    fn touch_body_marker(&self, journal: &Path, day: &str) -> Result<(), String> {
        self.inner.touch_body_marker(journal, day)
    }

    fn emit_observed(
        &self,
        journal: &Path,
        revision: Option<&str>,
        day: &str,
        segment: &str,
        stream: &str,
    ) {
        self.inner
            .emit_observed(journal, revision, day, segment, stream);
    }

    fn emit_enrichment_ready(
        &self,
        journal: &Path,
        revision: Option<&str>,
        import_id: &str,
        importer: &str,
        days: &[String],
        entries_written: u64,
    ) {
        self.inner.emit_enrichment_ready(
            journal,
            revision,
            import_id,
            importer,
            days,
            entries_written,
        );
    }

    fn emit_drain(&self, journal: &Path, revision: Option<&str>, day: &str) {
        let displaced = {
            let mut slot = self.pending.lock().unwrap_or_else(|e| e.into_inner());
            match slot.as_mut() {
                Some(existing) if existing.journal == journal => {
                    if day > existing.day.as_str() {
                        existing.day = day.to_owned();
                    }
                    existing.revision = revision.map(str::to_owned);
                    None
                }
                _ => slot.replace(PendingDrain {
                    journal: journal.to_owned(),
                    revision: revision.map(str::to_owned),
                    day: day.to_owned(),
                }),
            }
        };
        if let Some(previous) = displaced {
            self.inner.emit_drain(
                &previous.journal,
                previous.revision.as_deref(),
                &previous.day,
            );
        }
    }
}

pub fn publish(input: PublicationInput<'_>) -> Result<PublicationRecord, PublishError> {
    publish_with_operations(input, &NativePublicationOperations)
}

pub fn publish_with_operations(
    input: PublicationInput<'_>,
    operations: &dyn PublicationOperations,
) -> Result<PublicationRecord, PublishError> {
    // Admission is the one point before stream, index, marker, and event writes.
    // A refusal here leaves those untouched. Cancellation that arrives after
    // this check does not unwind the transaction. The attempt generation is
    // read again immediately before the publication record and its events.
    let admitted =
        input.may_write_record.is_none_or(|predicate| predicate()) && crate::work_continues();
    if !admitted {
        return Err(PublishError::NotAdmitted);
    }
    let mut segments = Vec::with_capacity(input.segments.len());
    let mut failed_streams = BTreeSet::new();
    for segment in input.segments {
        let outcome = if failed_streams.contains(&segment.stream) {
            SegmentBindingOutcome::FailedAtAdvance {
                error: "not attempted after an earlier topology failure in this stream".to_owned(),
            }
        } else {
            match operations.advance_stream(input.journal, segment) {
                Ok(advance) => SegmentBindingOutcome::Bound {
                    prev_day: advance.prev_day,
                    prev_segment: advance.prev_segment,
                    seq: advance.seq,
                },
                Err(UnboundStreamAdvanceError::Advance(SegmentError::Tombstoned { .. })) => {
                    SegmentBindingOutcome::OwnerDeleted
                }
                Err(UnboundStreamAdvanceError::Advance(error)) => {
                    failed_streams.insert(segment.stream.clone());
                    SegmentBindingOutcome::FailedAtAdvance {
                        error: error.to_string(),
                    }
                }
                Err(UnboundStreamAdvanceError::MarkerWrite { path, source }) => {
                    failed_streams.insert(segment.stream.clone());
                    SegmentBindingOutcome::FailedAtMarkerWrite {
                        error: format!("{}: {source}", path.display()),
                    }
                }
            }
        };
        let body_only = matches!(outcome, SegmentBindingOutcome::Bound { .. })
            && solstone_core_segment::is_body_only_dir(
                &segment.stream,
                &input
                    .journal
                    .join("chronicle")
                    .join(&segment.day)
                    .join(&segment.stream)
                    .join(&segment.segment),
            );
        segments.push(SegmentPublicationOutcome {
            day: segment.day.clone(),
            segment: segment.segment.clone(),
            stream: segment.stream.clone(),
            outcome,
            body_only,
        });
    }

    let deleted: HashSet<[&str; 3]> = segments
        .iter()
        .filter(|s| matches!(s.outcome, SegmentBindingOutcome::OwnerDeleted))
        .map(|s| [s.day.as_str(), &s.stream, &s.segment])
        .collect();
    let mut indexing = IndexPublicationOutcomes::default();
    for path in input.files_created.iter().chain(input.index_only) {
        if is_path_under_any(path, &deleted) {
            continue;
        }
        match operations.enqueue_path(input.journal, path) {
            Ok(QueueFileOutcome::Queued) => {
                indexing.queued.push(QueuedFile {
                    path: path.clone(),
                    warnings: Vec::new(),
                });
            }
            Ok(QueueFileOutcome::Declined) => indexing.declined.push(path.clone()),
            Err(error) => indexing.errored.push(IndexedFileError {
                path: path.clone(),
                error,
            }),
        }
    }

    // A list of connections asks for no thinking and leaves its day as it was:
    // years of them arrive at once, on days finished long ago.
    let connections: HashSet<[String; 3]> = segments
        .iter()
        .map(|s| [s.day.clone(), s.stream.clone(), s.segment.clone()])
        .filter(|[day, stream, segment]| {
            solstone_core_segment::is_connections_dir(
                &input
                    .journal
                    .join("chronicle")
                    .join(day)
                    .join(stream)
                    .join(segment),
            )
        })
        .collect();
    let lists_connections = |s: &SegmentPublicationOutcome| {
        connections.contains(&[s.day.clone(), s.stream.clone(), s.segment.clone()])
    };
    // A Strava tile never asks for thinking, whatever its directory holds, so
    // one the body-only test rejects is never read by a model either.
    let thinks = |s_out: &SegmentPublicationOutcome| {
        matches!(s_out.outcome, SegmentBindingOutcome::Bound { .. })
            && !s_out.body_only
            && !lists_connections(s_out)
            && !s_out.stream.starts_with(crate::home_assistant::PREFIX)
            && s_out.stream != STRAVA_STREAM
    };
    let days_where = |body_only: bool| {
        input
            .segments
            .iter()
            .zip(&segments)
            .filter(|(_, s_out)| {
                matches!(s_out.outcome, SegmentBindingOutcome::Bound { .. })
                    && s_out.body_only == body_only
                    && !lists_connections(s_out)
            })
            .map(|(s_in, _)| s_in.day.clone())
            .collect::<BTreeSet<_>>()
    };
    // Only what isn't body records asks for thinking.
    let days = days_where(false).into_iter().collect::<Vec<_>>();
    let thinking_days = segments
        .iter()
        .filter(|s_out| thinks(s_out))
        .map(|s_out| s_out.day.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let body_days = days_where(true)
        .into_iter()
        .filter(|day| !days.contains(day))
        .collect::<Vec<_>>();
    let mut day_markers = Vec::with_capacity(days.len() + body_days.len());
    for day in &days {
        let outcome = match operations.touch_stream_health_marker(input.journal, day) {
            Ok(()) => DayMarkerStatus::Touched,
            Err(error) => DayMarkerStatus::Failed { error },
        };
        day_markers.push(DayMarkerOutcome {
            day: day.clone(),
            outcome,
        });
    }
    for day in &body_days {
        let outcome = match operations.touch_body_marker(input.journal, day) {
            Ok(()) => DayMarkerStatus::Touched,
            Err(error) => DayMarkerStatus::Failed { error },
        };
        day_markers.push(DayMarkerOutcome {
            day: day.clone(),
            outcome,
        });
    }
    let not_thinking: HashSet<[&str; 3]> = segments
        .iter()
        .filter(|s_out| !thinks(s_out))
        .map(|s| [s.day.as_str(), &s.stream, &s.segment])
        .collect();
    let thinking_file_count = input
        .files_created
        .iter()
        .filter(|path| !is_path_under_any(path, &not_thinking))
        .count();

    let failed = segments.iter().any(|segment| {
        matches!(
            segment.outcome,
            SegmentBindingOutcome::FailedAtAdvance { .. }
                | SegmentBindingOutcome::FailedAtMarkerWrite { .. }
        )
    }) || !indexing.errored.is_empty()
        || day_markers
            .iter()
            .any(|marker| matches!(marker.outcome, DayMarkerStatus::Failed { .. }));
    // Generation only. A cancellation that won after admission still finishes
    // this transaction, including its record and events.
    let still_this_attempt = input.may_write_record.is_none_or(|predicate| predicate());
    if !still_this_attempt {
        return Err(PublishError::Superseded);
    }
    let mut record = PublicationRecord {
        schema: PUBLICATION_SCHEMA.to_owned(),
        status: if failed {
            PublicationStatus::Failure
        } else {
            PublicationStatus::Success
        },
        segments,
        indexing,
        day_markers,
    };
    record = write_publication_record(input.import_dir, &record)?;
    // The durable coordinate scope is visible before any admission wakeup.
    for segment in record
        .segments
        .iter()
        .filter(|segment| thinks(segment))
        .take(ANNOUNCED_SEGMENTS)
    {
        operations.emit_observed(
            input.journal,
            input.revision,
            &segment.day,
            &segment.segment,
            &segment.stream,
        );
    }
    if let Some(day) = thinking_days.last() {
        operations.emit_drain(input.journal, input.revision, day);
    }
    if thinking_file_count > 0 && !thinking_days.is_empty() {
        operations.emit_enrichment_ready(
            input.journal,
            input.revision,
            input.import_id,
            input.importer,
            &thinking_days,
            u64::try_from(thinking_file_count).expect("file count fits u64"),
        );
    }
    Ok(record)
}

pub fn write_publication_record(
    import_dir: Option<&Path>,
    record: &PublicationRecord,
) -> Result<PublicationRecord, PublishError> {
    let Some(import_dir) = import_dir else {
        return Ok(record.clone());
    };
    let _lock = solstone_core_journal_io::hold_lock(
        import_dir.join("thinking.lock"),
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| PublishError::Thinking(error.to_string()))?;
    let mut record = record.clone();
    if read_publication_record(import_dir)?
        .is_some_and(|old| old.schema == LEGACY_PUBLICATION_SCHEMA)
    {
        // A pre-ladder import can finish a retry without acquiring fresh
        // spending consent. Its files remain visible to ordinary discovery.
        record.schema = LEGACY_PUBLICATION_SCHEMA.into();
    } else {
        crate::thinking::prepare(import_dir).map_err(PublishError::Thinking)?;
    }
    write_json(
        import_dir.join("imported.json"),
        &record,
        JsonWriteOptions::default(),
    )
    .map_err(PublishError::RecordWrite)?;
    Ok(record)
}

pub fn read_publication_record(
    import_dir: &Path,
) -> Result<Option<PublicationRecord>, PublishError> {
    let path = import_dir.join("imported.json");
    let contents = match fs::read(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(PublishError::RecordRead { path, source }),
    };
    serde_json::from_slice(&contents)
        .map(Some)
        .map_err(|source| PublishError::RecordDecode { path, source })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use solstone_core_indexer_store::merge::fingerprint_edge_rows;
    use solstone_core_segment::{SegmentError, UnboundStreamAdvanceError};

    use super::*;

    #[derive(Default)]
    struct FakeOperations {
        durable_scope: Option<PathBuf>,
        advances: RefCell<Vec<Result<StreamAdvance, UnboundStreamAdvanceError>>>,
        enqueues: RefCell<Vec<Result<QueueFileOutcome, String>>>,
        enqueues_seen: RefCell<Vec<PathBuf>>,
        markers: RefCell<Vec<String>>,
        body_markers: RefCell<Vec<String>>,
        observed: RefCell<Vec<(String, String, String)>>,
        enrichment: RefCell<Vec<(Vec<String>, u64)>>,
        drains: RefCell<Vec<String>>,
    }

    impl FakeOperations {
        fn with_advances(advances: Vec<Result<StreamAdvance, UnboundStreamAdvanceError>>) -> Self {
            Self {
                advances: RefCell::new(advances),
                ..Self::default()
            }
        }
    }

    impl PublicationOperations for FakeOperations {
        fn advance_stream(
            &self,
            _: &Path,
            _: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            self.advances.borrow_mut().remove(0)
        }

        fn enqueue_path(&self, _: &Path, path: &Path) -> Result<QueueFileOutcome, String> {
            self.enqueues_seen.borrow_mut().push(path.to_path_buf());
            self.enqueues.borrow_mut().remove(0)
        }

        fn touch_stream_health_marker(&self, _: &Path, day: &str) -> Result<(), String> {
            self.markers.borrow_mut().push(day.to_owned());
            Ok(())
        }

        fn touch_body_marker(&self, _: &Path, day: &str) -> Result<(), String> {
            self.body_markers.borrow_mut().push(day.to_owned());
            Ok(())
        }

        fn emit_observed(&self, _: &Path, _: Option<&str>, day: &str, segment: &str, stream: &str) {
            if let Some(directory) = &self.durable_scope {
                let record = read_publication_record(directory)
                    .unwrap()
                    .expect("published before notification");
                assert!(record.segments.iter().any(|row| row.day == day
                    && row.segment == segment
                    && row.stream == stream
                    && matches!(row.outcome, SegmentBindingOutcome::Bound { .. })));
            }
            self.observed.borrow_mut().push((
                day.to_owned(),
                segment.to_owned(),
                stream.to_owned(),
            ));
        }

        fn emit_enrichment_ready(
            &self,
            _: &Path,
            _: Option<&str>,
            _: &str,
            _: &str,
            days: &[String],
            entries_written: u64,
        ) {
            self.enrichment
                .borrow_mut()
                .push((days.to_vec(), entries_written));
        }

        fn emit_drain(&self, _: &Path, _: Option<&str>, day: &str) {
            self.drains.borrow_mut().push(day.to_owned());
        }
    }

    fn segment(day: &str, key: &str) -> CreatedSegment {
        CreatedSegment {
            day: day.to_owned(),
            segment: key.to_owned(),
            stream: "import.apple".to_owned(),
            hints: StreamHints::default(),
        }
    }

    fn advance(sequence: u64) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
        Ok(StreamAdvance {
            prev_day: None,
            prev_segment: None,
            seq: sequence,
        })
    }

    fn input<'a>(
        journal: &'a Path,
        import_dir: Option<&'a Path>,
        segments: &'a [CreatedSegment],
        files: &'a [PathBuf],
    ) -> PublicationInput<'a> {
        PublicationInput {
            journal,
            import_dir,
            import_id: "import-1",
            importer: "ics",
            revision: Some("test"),
            segments,
            files_created: files,
            index_only: &[],
            may_write_record: None,
        }
    }

    #[test]
    fn a_large_import_announces_a_few_segments_and_drains_once() {
        let temporary = tempfile::TempDir::new().unwrap();
        let segments: Vec<_> = (0..100)
            .map(|at| segment("20260801", &format!("12{:02}{:02}_1", at / 60, at % 60)))
            .collect();
        let fake = FakeOperations::with_advances((1..=100).map(advance).collect());
        let record =
            publish_with_operations(input(temporary.path(), None, &segments, &[]), &fake).unwrap();
        assert_eq!(record.segments.len(), 100);
        assert_eq!(fake.observed.borrow().len(), ANNOUNCED_SEGMENTS);
        assert_eq!(*fake.drains.borrow(), ["20260801"]);
    }

    #[test]
    fn marker_failure_stops_later_advances_in_that_stream() {
        let temporary = tempfile::TempDir::new().unwrap();
        let mut other_stream = segment("20260801", "120300_60");
        other_stream.stream = "import.google".to_owned();
        let segments = vec![
            segment("20260801", "120000_60"),
            segment("20260801", "120100_60"),
            segment("20260801", "120200_60"),
            other_stream,
        ];
        let fake = FakeOperations::with_advances(vec![
            advance(1),
            Err(UnboundStreamAdvanceError::MarkerWrite {
                path: PathBuf::from("marker"),
                source: AtomicWriteError::Io {
                    path: PathBuf::from("marker"),
                    source: std::io::Error::other("blocked"),
                },
            }),
            advance(3),
        ]);
        let record =
            publish_with_operations(input(temporary.path(), None, &segments, &[]), &fake).unwrap();
        assert!(matches!(record.status, PublicationStatus::Failure));
        assert!(matches!(
            record.segments[1].outcome,
            SegmentBindingOutcome::FailedAtMarkerWrite { .. }
        ));
        assert!(matches!(
            &record.segments[2].outcome,
            SegmentBindingOutcome::FailedAtAdvance { error }
                if error.contains("not attempted")
        ));
        assert!(matches!(
            record.segments[3].outcome,
            SegmentBindingOutcome::Bound { .. }
        ));
        assert_eq!(fake.observed.borrow().len(), 2);
        assert_eq!(record.segments.len(), 4);
    }

    #[test]
    fn separates_index_published_declined_and_errored_outcomes() {
        let temporary = tempfile::TempDir::new().unwrap();
        let segments = vec![segment("20260801", "120000_60")];
        let files = vec![
            PathBuf::from("first.jsonl"),
            PathBuf::from("declined.raw"),
            PathBuf::from("failed.jsonl"),
            PathBuf::from("last.jsonl"),
        ];
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![
                Ok(QueueFileOutcome::Queued),
                Ok(QueueFileOutcome::Declined),
                Err("index broke".to_owned()),
                Ok(QueueFileOutcome::Queued),
            ]),
            ..FakeOperations::default()
        };
        let record =
            publish_with_operations(input(temporary.path(), None, &segments, &files), &fake)
                .unwrap();
        assert_eq!(record.indexing.queued.len(), 2);
        assert_eq!(
            record.indexing.declined,
            vec![PathBuf::from("declined.raw")]
        );
        assert_eq!(
            record.indexing.errored[0].path,
            PathBuf::from("failed.jsonl")
        );
        assert_eq!(fake.observed.borrow().len(), 1);
        assert!(matches!(record.status, PublicationStatus::Failure));
    }

    #[test]
    fn markers_drains_and_enrichment_use_sorted_distinct_segment_days() {
        let temporary = tempfile::TempDir::new().unwrap();
        let segments = vec![
            segment("20260803", "120000_60"),
            segment("20260801", "120100_60"),
            segment("20260802", "120200_60"),
            segment("20260801", "120300_60"),
        ];
        let files = vec![PathBuf::from("stream-name-two-levels-up/file.jsonl")];
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1), advance(2), advance(3), advance(4)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        publish_with_operations(input(temporary.path(), None, &segments, &files), &fake).unwrap();
        let expected = vec![
            "20260801".to_owned(),
            "20260802".to_owned(),
            "20260803".to_owned(),
        ];
        assert_eq!(*fake.markers.borrow(), expected);
        assert_eq!(*fake.drains.borrow(), vec!["20260803".to_owned()]);
        assert_eq!(*fake.enrichment.borrow(), vec![(expected, 1)]);
        assert_eq!(fake.observed.borrow().len(), 4);
    }

    #[test]
    fn index_only_files_are_queued_for_search_and_ask_for_no_processing() {
        let temporary = tempfile::TempDir::new().unwrap();
        let notes = vec![
            PathBuf::from("chronicle/20260801/import.ics/120000_60/calendar_a.jsonl"),
            PathBuf::from("chronicle/20260802/import.ics/090000_60/calendar_b.jsonl"),
        ];
        let fake = FakeOperations {
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued); 2]),
            ..FakeOperations::default()
        };
        let mut alone = input(temporary.path(), None, &[], &[]);
        alone.index_only = &notes;
        let record = publish_with_operations(alone, &fake).unwrap();
        assert_eq!(*fake.enqueues_seen.borrow(), notes);
        assert_eq!(record.indexing.queued.len(), 2);
        assert!(record.day_markers.is_empty());
        assert!(fake.markers.borrow().is_empty());
        assert!(fake.drains.borrow().is_empty());
        assert!(fake.enrichment.borrow().is_empty());

        // The twin: the transcript beside them still marks its day and asks
        // for processing, counted without the calendar files.
        let segments = vec![segment("20260801", "120000_60")];
        let transcript = vec![PathBuf::from(
            "chronicle/20260801/import.ics/120000_60/event_transcript.md",
        )];
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued); 3]),
            ..FakeOperations::default()
        };
        let mut both = input(temporary.path(), None, &segments, &transcript);
        both.index_only = &notes;
        publish_with_operations(both, &fake).unwrap();
        assert_eq!(fake.enqueues_seen.borrow().len(), 3);
        assert_eq!(*fake.markers.borrow(), vec!["20260801".to_owned()]);
        assert_eq!(
            *fake.enrichment.borrow(),
            vec![(vec!["20260801".to_owned()], 1)]
        );
    }

    #[test]
    fn empty_archive_shaped_publication_emits_no_day_side_effects() {
        let temporary = tempfile::TempDir::new().unwrap();
        let fake = FakeOperations::default();
        let record =
            publish_with_operations(input(temporary.path(), None, &[], &[]), &fake).unwrap();
        assert!(record.day_markers.is_empty());
        assert!(fake.markers.borrow().is_empty());
        assert!(fake.drains.borrow().is_empty());
        assert!(fake.enrichment.borrow().is_empty());
    }

    #[test]
    fn persisted_record_round_trips_separate_index_buckets() {
        let temporary = tempfile::TempDir::new().unwrap();
        let import_dir = temporary.path().join("imports/import-1");
        fs::create_dir_all(&import_dir).unwrap();
        let segments = vec![segment("20260801", "120000_60")];
        let files = vec![PathBuf::from("declined.raw"), PathBuf::from("failed.jsonl")];
        let fake = FakeOperations {
            durable_scope: Some(import_dir.clone()),
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![
                Ok(QueueFileOutcome::Declined),
                Err("bad index".to_owned()),
            ]),
            ..FakeOperations::default()
        };
        publish_with_operations(
            input(temporary.path(), Some(&import_dir), &segments, &files),
            &fake,
        )
        .unwrap();
        let saved = read_publication_record(&import_dir).unwrap().unwrap();
        assert_eq!(saved.indexing.declined, vec![PathBuf::from("declined.raw")]);
        assert_eq!(
            saved.indexing.errored[0].path,
            PathBuf::from("failed.jsonl")
        );
    }

    #[test]
    fn failed_scope_publication_emits_no_admission_notifications() {
        let temporary = tempfile::tempdir().unwrap();
        let import_dir = temporary.path().join("imports/broken");
        fs::create_dir_all(&import_dir).unwrap();
        fs::create_dir(import_dir.join("imported.json")).unwrap();
        let segments = vec![segment("20260801", "120000_60")];
        let fake = FakeOperations::with_advances(vec![advance(1)]);
        assert!(
            publish_with_operations(
                input(temporary.path(), Some(&import_dir), &segments, &[]),
                &fake
            )
            .is_err()
        );
        assert!(fake.observed.borrow().is_empty());
        assert!(fake.drains.borrow().is_empty());
        assert!(fake.enrichment.borrow().is_empty());
    }

    #[test]
    fn no_import_directory_never_mutates_owner_source() {
        let temporary = tempfile::TempDir::new().unwrap();
        let owner = temporary.path().join("owner");
        fs::create_dir_all(&owner).unwrap();
        fs::write(owner.join("source.txt"), "source").unwrap();
        // A generic text/audio path would be trivial: it has already copied media into
        // imports before its try block. This exercises the pre-setup None contract.
        let report = crate::observe_source_immutability(&owner, |_| {
            write_publication_record(
                None,
                &PublicationRecord {
                    schema: PUBLICATION_SCHEMA.to_owned(),
                    status: PublicationStatus::Success,
                    segments: vec![],
                    indexing: IndexPublicationOutcomes::default(),
                    day_markers: vec![],
                },
            )
            .unwrap();
        })
        .unwrap();
        assert!(!report.violated());
    }

    #[test]
    fn clean_indexing_keeps_empty_declined_and_errored_vectors() {
        let temporary = tempfile::TempDir::new().unwrap();
        let segments = vec![segment("20260801", "120000_60")];
        let files = vec![PathBuf::from("one.jsonl")];
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        let record =
            publish_with_operations(input(temporary.path(), None, &segments, &files), &fake)
                .unwrap();
        assert_eq!(record.indexing.queued.len(), 1);
        assert!(record.indexing.declined.is_empty());
        assert!(record.indexing.errored.is_empty());
        assert_eq!(record.status, PublicationStatus::Success);
    }

    #[test]
    fn real_publish_indexes_edge_source_and_unchanged_republish_is_stable() {
        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        for (entity, name) in [("alice", "Alice Edge"), ("bob", "Bob Edge")] {
            let entity_path = root.join(format!("entities/{entity}/entity.json"));
            fs::create_dir_all(entity_path.parent().unwrap()).unwrap();
            fs::write(
                entity_path,
                format!(r#"{{"name":"{name}","type":"Person"}}"#),
            )
            .unwrap();
            let facet_path = root.join(format!("facets/work/entities/{entity}/entity.json"));
            fs::create_dir_all(facet_path.parent().unwrap()).unwrap();
            fs::write(facet_path, "{}").unwrap();
        }
        let source = root.join("facets/work/entities/20260304.jsonl");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(
            &source,
            "{\"name\":\"Alice Edge\",\"segments\":[\"s1\"]}\n{\"name\":\"Bob Edge\",\"segments\":[\"s1\"]}\n",
        )
        .unwrap();
        solstone_core_indexer_store::db::reset_index(root).unwrap();
        let before = fingerprint_edge_rows(root).unwrap();
        let files = vec![source];

        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(root),
            Default::default(),
        )
        .unwrap();
        let first = publish(input(root, None, &[], &files)).unwrap();
        assert_eq!(first.indexing.queued.len(), 1);
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(root)
                .unwrap()
                .keys,
            ["facets/work/entities/20260304.jsonl"]
        );
        drop(lease);
        solstone_core_indexer_store::todo::drain(root, Default::default()).unwrap();
        let after_first = fingerprint_edge_rows(root).unwrap();
        assert_ne!(after_first, before);

        let second = publish(input(root, None, &[], &files)).unwrap();
        assert_eq!(second.indexing.queued.len(), 1);
        solstone_core_indexer_store::todo::drain(root, Default::default()).unwrap();
        assert_eq!(fingerprint_edge_rows(root).unwrap(), after_first);
        let check = solstone_core_indexer_store::scan::scan_journal(root, false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }

    #[test]
    fn advance_error_stops_only_that_stream() {
        let temporary = tempfile::TempDir::new().unwrap();
        let mut other_stream = segment("20260801", "120200_60");
        other_stream.stream = "import.google".to_owned();
        let segments = vec![
            segment("20260801", "120000_60"),
            segment("20260801", "120100_60"),
            other_stream,
        ];
        let fake = FakeOperations::with_advances(vec![
            Err(UnboundStreamAdvanceError::Advance(
                SegmentError::StreamInput("forced"),
            )),
            advance(2),
        ]);
        let record =
            publish_with_operations(input(temporary.path(), None, &segments, &[]), &fake).unwrap();
        assert!(matches!(
            record.segments[0].outcome,
            SegmentBindingOutcome::FailedAtAdvance { .. }
        ));
        assert!(matches!(
            record.segments[1].outcome,
            SegmentBindingOutcome::FailedAtAdvance { .. }
        ));
        assert!(matches!(
            record.segments[2].outcome,
            SegmentBindingOutcome::Bound { .. }
        ));
    }

    #[test]
    fn a_recent_body_day_starts_thinking_like_any_other_import() {
        let temporary = tempfile::TempDir::new().unwrap();
        for stream in ["import.apple_health", "import.oura"] {
            let mut s = segment("20260729", "120000_60");
            s.stream = stream.to_string();
            let file = temporary.path().join(format!(
                "chronicle/20260729/{stream}/120000_60/workout.json"
            ));
            let fake = FakeOperations {
                advances: RefCell::new(vec![advance(1)]),
                enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
                ..FakeOperations::default()
            };
            let record = publish_with_operations(
                input(temporary.path(), None, &[s], std::slice::from_ref(&file)),
                &fake,
            )
            .unwrap();
            assert_eq!(record.status, PublicationStatus::Success);
            assert_eq!(fake.observed.borrow().len(), 1);
            assert_eq!(*fake.markers.borrow(), vec!["20260729".to_owned()]);
            assert_eq!(*fake.drains.borrow(), vec!["20260729".to_owned()]);
            assert_eq!(
                *fake.enrichment.borrow(),
                vec![(vec!["20260729".to_owned()], 1)]
            );
        }
    }

    #[test]
    fn an_older_body_day_enters_the_same_paced_discovery_as_other_imports() {
        let temporary = tempfile::TempDir::new().unwrap();
        let mut old = segment("20260728", "120000_60");
        old.stream = "import.oura".to_string();
        let file = temporary
            .path()
            .join("chronicle/20260728/import.oura/120000_60/day.md");
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        let record = publish_with_operations(
            input(temporary.path(), None, &[old], std::slice::from_ref(&file)),
            &fake,
        )
        .unwrap();
        assert_eq!(record.status, PublicationStatus::Success);
        assert!(matches!(
            record.segments[0].outcome,
            SegmentBindingOutcome::Bound { .. }
        ));
        assert_eq!(*fake.enqueues_seen.borrow(), vec![file]);
        assert_eq!(fake.observed.borrow().len(), 1);
        assert_eq!(record.day_markers.len(), 1);
        assert_eq!(*fake.drains.borrow(), vec!["20260728".to_owned()]);
        assert_eq!(fake.enrichment.borrow().len(), 1);

        // Source age does not remove a published import from discovery.
        let fake = FakeOperations::with_advances(vec![advance(1)]);
        publish_with_operations(
            input(
                temporary.path(),
                None,
                &[segment("20200101", "120000_60")],
                &[],
            ),
            &fake,
        )
        .unwrap();
        assert_eq!(*fake.drains.borrow(), vec!["20200101".to_owned()]);
    }

    #[test]
    fn a_body_only_segment_starts_no_thinking_at_any_age_beside_one_that_does() {
        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        for day in ["20261010", "20190102"] {
            let dir = root
                .join("chronicle")
                .join(day)
                .join("import.apple_health/063000_300");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("body.jsonl"), "{}\n").unwrap();
            fs::write(dir.join("body.jsonl.lock"), "").unwrap();
            let mut body = segment(day, "063000_300");
            body.stream = "import.apple_health".to_string();
            let file = dir.join("body.jsonl");
            let fake = FakeOperations {
                advances: RefCell::new(vec![advance(1)]),
                enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
                ..FakeOperations::default()
            };
            let record = publish_with_operations(
                input(root, None, &[body], std::slice::from_ref(&file)),
                &fake,
            )
            .unwrap();
            assert!(record.segments[0].body_only);
            assert_eq!(
                *fake.enqueues_seen.borrow(),
                vec![file],
                "search still gets it"
            );
            assert!(fake.observed.borrow().is_empty());
            assert!(fake.drains.borrow().is_empty());
            assert!(fake.enrichment.borrow().is_empty());
            assert!(
                fake.markers.borrow().is_empty(),
                "the stream marker doesn't move"
            );
        }

        // An older card in the same stream, and any segment beside it, keeps going.
        let card = root.join("chronicle/20261011/import.apple_health/000000_300");
        fs::create_dir_all(&card).unwrap();
        fs::write(card.join("day_summary_transcript.md"), "a card\n").unwrap();
        fs::write(card.join("body.jsonl"), "{}\n").unwrap();
        let mut older = segment("20261011", "000000_300");
        older.stream = "import.apple_health".to_string();
        let file = card.join("day_summary_transcript.md");
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        let record = publish_with_operations(
            input(root, None, &[older], std::slice::from_ref(&file)),
            &fake,
        )
        .unwrap();
        assert!(!record.segments[0].body_only);
        assert_eq!(fake.observed.borrow().len(), 1);
        assert_eq!(*fake.markers.borrow(), vec!["20261011".to_owned()]);
    }

    fn strava_tile(root: &Path, day: &str, key: &str, files: &[&str]) -> (CreatedSegment, PathBuf) {
        let dir = root
            .join("chronicle")
            .join(day)
            .join("import.strava")
            .join(key);
        for file in files {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{}\n").unwrap();
        }
        let mut tile = segment(day, key);
        tile.stream = "import.strava".to_owned();
        (tile, dir.join("workout.json"))
    }

    #[test]
    fn a_strava_tile_starts_no_thinking_while_another_segment_beside_it_does() {
        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        let (new_tile, new_file) = strava_tile(root, "20261020", "070000_300", &["workout.json"]);
        // A tile Sense read before it counted as body data, written again.
        let (sensed, sensed_file) = strava_tile(
            root,
            "20261021",
            "070000_300",
            &[
                "workout.json",
                "stream.json",
                "talents/sense.json",
                "talents/facets.json",
            ],
        );
        // A tile the body-only test rejects: something else turned up in it.
        let (odd, odd_file) = strava_tile(
            root,
            "20261022",
            "070000_300",
            &["workout.json", "notes.md"],
        );
        let mut other = segment("20261020", "090000_300");
        other.stream = "import.archive".to_owned();
        let other_file = root.join("chronicle/20261020/import.archive/090000_300/audio.jsonl");
        let segments = vec![new_tile, sensed, odd, other];
        let files = vec![new_file, sensed_file, odd_file, other_file];
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1), advance(2), advance(3), advance(4)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued); 4]),
            ..FakeOperations::default()
        };
        let record = publish_with_operations(input(root, None, &segments, &files), &fake).unwrap();
        assert_eq!(record.status, PublicationStatus::Success);
        assert_eq!(
            *fake.enqueues_seen.borrow(),
            files,
            "search still gets every tile"
        );
        assert_eq!(
            record
                .segments
                .iter()
                .map(|s| s.body_only)
                .collect::<Vec<_>>(),
            vec![true, true, false, false]
        );
        assert_eq!(
            *fake.observed.borrow(),
            vec![(
                "20261020".to_owned(),
                "090000_300".to_owned(),
                "import.archive".to_owned()
            )]
        );
        assert_eq!(*fake.drains.borrow(), vec!["20261020".to_owned()]);
        assert_eq!(
            *fake.enrichment.borrow(),
            vec![(vec!["20261020".to_owned()], 1)]
        );
        // The sensed tile's day gained only body data. The rejected tile's day
        // keeps the stream marker, and still asks no thinking.
        assert_eq!(*fake.body_markers.borrow(), vec!["20261021".to_owned()]);
        assert_eq!(
            *fake.markers.borrow(),
            vec!["20261020".to_owned(), "20261022".to_owned()]
        );

        // Alone, a new tile asks for nothing and moves the body marker.
        let (tile, file) = strava_tile(root, "20261023", "070000_300", &["workout.json"]);
        let fake = FakeOperations {
            advances: RefCell::new(vec![advance(1)]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        publish_with_operations(
            input(root, None, &[tile], std::slice::from_ref(&file)),
            &fake,
        )
        .unwrap();
        assert!(fake.observed.borrow().is_empty());
        assert!(fake.drains.borrow().is_empty());
        assert!(fake.enrichment.borrow().is_empty());
        assert!(fake.markers.borrow().is_empty());
        assert_eq!(*fake.body_markers.borrow(), vec!["20261023".to_owned()]);
    }

    #[test]
    fn real_publish_of_an_old_body_day_retains_declined_index_status_and_durable_scope() {
        let temporary = tempfile::TempDir::new().unwrap();
        let file_path = temporary
            .path()
            .join("chronicle/20260801/import.strava/120000_60/body.csv");
        fs::create_dir_all(file_path.parent().unwrap()).unwrap();
        fs::write(&file_path, "header\n1,2,3\n").unwrap();
        let mut s = segment("20260801", "120000_60");
        s.stream = "import.strava".to_string();
        let files = vec![file_path.clone()];

        let record = publish(input(temporary.path(), None, &[s], &files)).unwrap();
        assert_eq!(record.status, PublicationStatus::Success);
        assert_eq!(record.indexing.declined, vec![file_path]);
        assert!(record.indexing.queued.is_empty());
        assert_eq!(record.day_markers.len(), 1);
    }

    #[test]
    fn publish_with_tombstoned_segment_binds_owner_deleted_and_skips_rescan() {
        let temporary = tempfile::TempDir::new().unwrap();
        let seg1 = segment("20260801", "120000_60");
        let seg2 = segment("20260801", "120100_60");
        let file1 = temporary
            .path()
            .join("chronicle/20260801/import.apple/120000_60/file1.jsonl");
        let file2 = temporary
            .path()
            .join("chronicle/20260801/import.apple/120100_60/file2.jsonl");
        let files = vec![file1, file2.clone()];
        let fake = FakeOperations {
            advances: RefCell::new(vec![
                Err(UnboundStreamAdvanceError::Advance(
                    SegmentError::Tombstoned {
                        path: PathBuf::from("deleted"),
                    },
                )),
                advance(2),
            ]),
            enqueues: RefCell::new(vec![Ok(QueueFileOutcome::Queued)]),
            ..FakeOperations::default()
        };
        let record =
            publish_with_operations(input(temporary.path(), None, &[seg1, seg2], &files), &fake)
                .unwrap();
        assert_eq!(record.status, PublicationStatus::Success);
        assert_eq!(
            record.segments[0].outcome,
            SegmentBindingOutcome::OwnerDeleted
        );
        assert!(matches!(
            record.segments[1].outcome,
            SegmentBindingOutcome::Bound { .. }
        ));
        assert_eq!(*fake.enqueues_seen.borrow(), vec![file2]);
        assert_eq!(fake.observed.borrow().len(), 1);
        assert_eq!(
            *fake.enrichment.borrow(),
            vec![(vec!["20260801".to_owned()], 1)]
        );
    }

    #[test]
    fn cancellation_before_admission_writes_nothing() {
        let temporary = tempfile::TempDir::new().unwrap();
        let stop = crate::WorkStop::new();
        let _guard = crate::WorkStopGuard::install(&stop);
        stop.request();
        let segments = vec![segment("20260801", "120000_60")];
        let fake = FakeOperations::default();
        let error = publish_with_operations(input(temporary.path(), None, &segments, &[]), &fake)
            .unwrap_err();
        assert!(matches!(error, PublishError::NotAdmitted));
        assert!(fake.enqueues_seen.borrow().is_empty());
        assert!(fake.markers.borrow().is_empty());
        assert!(fake.observed.borrow().is_empty());
        assert!(fake.drains.borrow().is_empty());
    }

    #[test]
    fn rejected_predicate_writes_nothing() {
        let temporary = tempfile::TempDir::new().unwrap();
        let segments = vec![segment("20260801", "120000_60")];
        let mut publication = input(temporary.path(), None, &segments, &[]);
        publication.may_write_record = Some(&|| false);
        let fake = FakeOperations::default();
        let error = publish_with_operations(publication, &fake).unwrap_err();
        assert!(matches!(error, PublishError::NotAdmitted));
        assert!(fake.markers.borrow().is_empty());
        assert!(fake.observed.borrow().is_empty());
    }

    #[test]
    fn admitted_transaction_finishes_after_cancel_and_the_next_one_does_not_start() {
        let temporary = tempfile::TempDir::new().unwrap();
        let stop = crate::WorkStop::new();
        let worker_stop = stop.clone();
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let journal = temporary.path().to_path_buf();
        let worker = std::thread::spawn(move || {
            let _guard = crate::WorkStopGuard::install(&worker_stop);
            let ops = AdmissionGate {
                started: started_tx,
                release: release_rx,
            };
            let segments = vec![segment("20260801", "120000_60")];
            let mut publication = input(&journal, None, &segments, &[]);
            publication.may_write_record = Some(&|| true);
            let first = publish_with_operations(publication, &ops).unwrap();
            let mut again = input(&journal, None, &segments, &[]);
            again.may_write_record = Some(&|| true);
            let second = publish_with_operations(again, &ExplodeOnUse);
            (first.status, second.unwrap_err())
        });
        started_rx.recv().unwrap();
        stop.request();
        release_tx.send(()).unwrap();
        let (status, second) = worker.join().unwrap();
        assert_eq!(status, PublicationStatus::Success);
        assert!(matches!(second, PublishError::NotAdmitted));
    }

    #[test]
    fn generation_change_during_admission_skips_the_record_and_events() {
        let temporary = tempfile::TempDir::new().unwrap();
        let journal = temporary.path().to_path_buf();
        let import_id = "20260809_090000";
        let admitted = crate::admit_running_attempt(&journal, import_id, 1_000, None).unwrap();
        assert_eq!(admitted.generation, 1);
        let import_dir = journal.join("imports").join(import_id);
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let emitted = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let worker_journal = journal.clone();
        let worker_dir = import_dir.clone();
        let worker_emitted = std::sync::Arc::clone(&emitted);
        let worker = std::thread::spawn(move || {
            let ops = GenerationGate {
                started: started_tx,
                release: release_rx,
                emitted: worker_emitted,
            };
            let segments = vec![segment("20260801", "120000_60")];
            let mut publication = input(&worker_journal, Some(&worker_dir), &segments, &[]);
            publication.import_id = import_id;
            let generation = admitted.generation;
            let may_write = || {
                crate::read_provenance(&worker_journal, import_id)
                    .ok()
                    .flatten()
                    .and_then(|metadata| crate::get_attempt_facts(&metadata))
                    .is_some_and(|facts| facts.generation == generation)
            };
            publication.may_write_record = Some(&may_write);
            publish_with_operations(publication, &ops)
        });
        started_rx.recv().unwrap();
        let newer = crate::admit_running_attempt(&journal, import_id, 2_000, None).unwrap();
        assert_eq!(newer.generation, 2);
        assert_eq!(newer.state, crate::AttemptState::Running);
        release_tx.send(()).unwrap();
        let error = worker.join().unwrap().unwrap_err();
        assert!(matches!(error, PublishError::Superseded));
        assert!(!import_dir.join("imported.json").exists());
        assert!(!emitted.load(std::sync::atomic::Ordering::Acquire));
        let facts = crate::read_provenance(&journal, import_id)
            .unwrap()
            .and_then(|metadata| crate::get_attempt_facts(&metadata))
            .unwrap();
        assert_eq!(facts.generation, 2);
        assert_eq!(facts.state, crate::AttemptState::Running);
        crate::release_attempt(&journal, import_id);
    }

    struct GenerationGate {
        started: std::sync::mpsc::Sender<()>,
        release: std::sync::mpsc::Receiver<()>,
        emitted: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl PublicationOperations for GenerationGate {
        fn advance_stream(
            &self,
            _: &Path,
            _: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            self.started.send(()).unwrap();
            self.release.recv().unwrap();
            advance(1)
        }

        fn enqueue_path(&self, _: &Path, _: &Path) -> Result<QueueFileOutcome, String> {
            Ok(QueueFileOutcome::Queued)
        }

        fn touch_stream_health_marker(&self, _: &Path, _: &str) -> Result<(), String> {
            Ok(())
        }

        fn emit_observed(&self, _: &Path, _: Option<&str>, _: &str, _: &str, _: &str) {
            self.emitted
                .store(true, std::sync::atomic::Ordering::Release);
        }

        fn emit_enrichment_ready(
            &self,
            _: &Path,
            _: Option<&str>,
            _: &str,
            _: &str,
            _: &[String],
            _: u64,
        ) {
            self.emitted
                .store(true, std::sync::atomic::Ordering::Release);
        }

        fn emit_drain(&self, _: &Path, _: Option<&str>, _: &str) {
            self.emitted
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }

    struct AdmissionGate {
        started: std::sync::mpsc::Sender<()>,
        release: std::sync::mpsc::Receiver<()>,
    }

    impl PublicationOperations for AdmissionGate {
        fn advance_stream(
            &self,
            _: &Path,
            _: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            self.started.send(()).unwrap();
            self.release.recv().unwrap();
            advance(1)
        }

        fn enqueue_path(&self, _: &Path, _: &Path) -> Result<QueueFileOutcome, String> {
            Ok(QueueFileOutcome::Queued)
        }

        fn touch_stream_health_marker(&self, _: &Path, _: &str) -> Result<(), String> {
            Ok(())
        }

        fn emit_observed(&self, _: &Path, _: Option<&str>, _: &str, _: &str, _: &str) {}

        fn emit_enrichment_ready(
            &self,
            _: &Path,
            _: Option<&str>,
            _: &str,
            _: &str,
            _: &[String],
            _: u64,
        ) {
        }

        fn emit_drain(&self, _: &Path, _: Option<&str>, _: &str) {}
    }

    struct ExplodeOnUse;

    impl PublicationOperations for ExplodeOnUse {
        fn advance_stream(
            &self,
            _: &Path,
            _: &CreatedSegment,
        ) -> Result<StreamAdvance, UnboundStreamAdvanceError> {
            panic!("later publication started after cancellation");
        }

        fn enqueue_path(&self, _: &Path, _: &Path) -> Result<QueueFileOutcome, String> {
            panic!("later index write started after cancellation");
        }

        fn touch_stream_health_marker(&self, _: &Path, _: &str) -> Result<(), String> {
            panic!("later marker write started after cancellation");
        }

        fn emit_observed(&self, _: &Path, _: Option<&str>, _: &str, _: &str, _: &str) {
            panic!("later event started after cancellation");
        }

        fn emit_enrichment_ready(
            &self,
            _: &Path,
            _: Option<&str>,
            _: &str,
            _: &str,
            _: &[String],
            _: u64,
        ) {
            panic!("later event started after cancellation");
        }

        fn emit_drain(&self, _: &Path, _: Option<&str>, _: &str) {
            panic!("later event started after cancellation");
        }
    }

    #[test]
    fn deferred_drain_coalesces_to_max_day_flushes_once_and_flushes_on_drop() {
        let tmp = tempfile::TempDir::new().unwrap();
        let fake = FakeOperations::with_advances((1..=5).map(advance).collect());
        let deferred = DeferredDrainOperations::new(&fake);
        for (idx, day) in ["20261220", "20261225", "20261222", "20261221", "20261224"]
            .into_iter()
            .enumerate()
        {
            let seg = [segment(day, &format!("120{idx}00_60"))];
            publish_with_operations(input(tmp.path(), None, &seg, &[]), &deferred).unwrap();
        }
        assert!(fake.drains.borrow().is_empty());
        deferred.flush();
        assert_eq!(*fake.drains.borrow(), ["20261225"]);
        // Second explicit flush and subsequent Drop emit zero additional drains.
        deferred.flush();
        drop(deferred);
        assert_eq!(*fake.drains.borrow(), ["20261225"]);

        // Early drop without explicit flush (simulating `?` error return) still flushes once.
        let fake_drop = FakeOperations::with_advances(vec![advance(1), advance(2)]);
        {
            let deferred = DeferredDrainOperations::new(&fake_drop);
            let seg1 = [segment("20261218", "090000_60")];
            let seg2 = [segment("20261219", "090000_60")];
            publish_with_operations(input(tmp.path(), None, &seg1, &[]), &deferred).unwrap();
            publish_with_operations(input(tmp.path(), None, &seg2, &[]), &deferred).unwrap();
            assert!(fake_drop.drains.borrow().is_empty());
        }
        assert_eq!(*fake_drop.drains.borrow(), ["20261219"]);

        // Switching journals flushes the previous journal's pending drain immediately.
        let other = tempfile::TempDir::new().unwrap();
        let fake_multi = FakeOperations::with_advances(vec![advance(1), advance(2)]);
        {
            let deferred = DeferredDrainOperations::new(&fake_multi);
            let seg1 = [segment("20261210", "080000_60")];
            let seg2 = [segment("20261211", "080000_60")];
            publish_with_operations(input(tmp.path(), None, &seg1, &[]), &deferred).unwrap();
            assert!(fake_multi.drains.borrow().is_empty());
            publish_with_operations(input(other.path(), None, &seg2, &[]), &deferred).unwrap();
            assert_eq!(*fake_multi.drains.borrow(), ["20261210"]);
            deferred.flush();
            assert_eq!(*fake_multi.drains.borrow(), ["20261210", "20261211"]);
        }

        // Zero published items emit zero drains on flush and drop.
        let fake_empty = FakeOperations::default();
        {
            let deferred = DeferredDrainOperations::new(&fake_empty);
            deferred.flush();
        }
        assert!(fake_empty.drains.borrow().is_empty());
    }

    #[test]
    fn deferred_drain_emits_zero_for_non_thinking_and_owner_deleted_segments() {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut ha = segment("20261220", "100000_60");
        ha.stream = format!("{}sensor", crate::home_assistant::PREFIX);
        let mut strava = segment("20261221", "100000_60");
        strava.stream = STRAVA_STREAM.to_owned();
        let deleted = segment("20261222", "100000_60");
        let fake = FakeOperations::with_advances(vec![
            advance(1),
            advance(2),
            Err(UnboundStreamAdvanceError::Advance(
                SegmentError::Tombstoned {
                    path: tmp.path().join("tombstone.json"),
                },
            )),
        ]);
        let deferred = DeferredDrainOperations::new(&fake);
        for seg in [ha, strava, deleted] {
            publish_with_operations(input(tmp.path(), None, &[seg], &[]), &deferred).unwrap();
        }
        deferred.flush();
        drop(deferred);
        assert!(fake.drains.borrow().is_empty());
    }
}

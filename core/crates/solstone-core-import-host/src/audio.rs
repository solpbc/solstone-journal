// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native generic audio import.

use std::collections::BTreeSet;
use std::fs;
use std::future::Future;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use ffmpeg_next as ffmpeg;
use jiff::civil::DateTime;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_callosum::CallosumSocketConnection;
use solstone_core_journal_io::{
    HealthMarkerKind, JsonWriteOptions, health_marker_path, write_json,
};
use solstone_core_processing_record::{
    media::{MediaKind, media_kind},
    predicate::{TerminalProofOutcome, evaluate_terminal_proof, is_failure_exhausted},
    vocab,
};
use solstone_core_segment::{ImportSource, Kind, StreamHints, touch_stream_health_marker};
use solstone_core_system::speech_routing::recording_waits_for_a_change;
use solstone_core_system_health::sanitize_os_bytes_for_terminal_bounded;
use tokio::time::{Instant, timeout};

use solstone_core_import::ImportError;
use solstone_core_import::events::{
    EventEmitter, ObservingMeta, ObservingSegment, emit_observe_observing,
};
use solstone_core_import::projection::{AUDIO_GAPS_FILE, AudioGap};
use solstone_core_import::publish::CreatedSegment;
use solstone_core_import::staging::{ensure_import_private_chain, import_directory};

use crate::cli_argv::recording_offset;

const AUDIO_RECORD_SCHEMA: &str = "solstone.import.audio.v1";
const AUDIO_RECORD_NAME: &str = "audio-import.json";
const CHUNK_SECONDS: f64 = 300.0;
/// Bounded advisory-lock wait during mid-loop abort rollback so an urgent
/// `!work_continues()` stop never stalls for tens of seconds per chunk.
const ROLLBACK_LOCK_TIMEOUT: Duration = Duration::from_millis(250);
/// A collision walk must remain safely short of the next five-minute chunk key.
pub const COLLISION_FORWARD_PROBE_LIMIT: u32 = 60;

/// Request for a generic stream-copy audio import.
#[derive(Clone, Debug)]
pub struct AudioImportRequest {
    pub source_media: PathBuf,
    pub journal_root: PathBuf,
    pub day: String,
    pub base_timestamp: DateTime,
    pub source_instant: Option<Timestamp>,
    pub import_id: String,
    pub stream: String,
    pub facet: Option<String>,
    pub setting: Option<String>,
    pub wait_for_processing: bool,
    pub stall_timeout: Duration,
    /// Added to `stall_timeout` per second of the longest segment still owed.
    pub stall_audio_factor: f64,
    pub poll_interval: Duration,
}

/// What the probe learns about the source before any segment is allocated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioSourceProbe {
    pub duration_seconds: f64,
    /// The codec of the stream a chunk copies, or `None` when the source has no audio stream.
    pub audio_codec: Option<ffmpeg::codec::Id>,
}

/// Probe failure classification used by the injectable probe seam.
#[derive(Clone, Debug)]
pub enum AudioProbeError {
    Unavailable { detail: String },
    InputUnreadable { detail: String },
}

/// Slice failure classification used by the injectable remux seam.
#[derive(Clone, Debug)]
pub enum AudioSliceError {
    /// The input was not readable as an audio container and aborts the import.
    InputUnreadable { detail: String },
    /// The input has no audio stream and aborts the import.
    NoAudioStream,
    /// A one-chunk output/remux failure that may be recorded as a dropped chunk.
    Remux { error: ffmpeg::Error },
}

impl AudioSliceError {
    fn is_tolerated(&self) -> bool {
        matches!(
            self,
            Self::Remux {
                error: ffmpeg::Error::InvalidData
                    | ffmpeg::Error::Other {
                        errno: ffmpeg::error::EINVAL
                    }
                    | ffmpeg::Error::OutputChanged
            }
        )
    }

    fn detail(&self) -> String {
        match self {
            Self::InputUnreadable { detail } => detail.clone(),
            Self::NoAudioStream => "input has no audio stream".to_owned(),
            Self::Remux { error } => error.to_string(),
        }
    }
}

/// Owned processing-wait callback. Returns a `'static` future so it can be joined.
pub type ProcessingWaitFn =
    fn(
        AudioImportRequest,
        PathBuf,
        AudioImportRecord,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>>;

/// Named, generic import side effects. Tests inject closures without media fixtures.
pub struct AudioImportSeams<P, S, E> {
    pub probe: P,
    pub slice: S,
    pub emit_observing: E,
    pub wait: ProcessingWaitFn,
}

/// A chunk that could not be remuxed while other chunks were created.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DroppedAudioChunk {
    pub index: u64,
    pub start_offset_seconds: f64,
    pub duration_seconds: f64,
    pub reason: String,
}

/// Terminal processing status returned by optional waiting.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessingWaitOutcome {
    pub requested: bool,
    pub failed_segments: Vec<String>,
    pub stalled_segments: Vec<String>,
}

/// Successful outputs shared by complete and partial imports.
#[derive(Clone, Debug)]
pub struct AudioImportComplete {
    pub segments: Vec<CreatedSegment>,
    pub files_created: Vec<PathBuf>,
    pub record_path: PathBuf,
    pub processing: ProcessingWaitOutcome,
}

/// A successful import with one or more deliberately dropped remux chunks.
#[derive(Clone, Debug)]
pub struct AudioImportPartial {
    pub created: AudioImportComplete,
    pub dropped_chunks: Vec<DroppedAudioChunk>,
}

/// The structurally distinct result for full and partial audio imports.
#[derive(Clone, Debug)]
pub enum AudioImportOutcome {
    Complete(AudioImportComplete),
    Partial(AudioImportPartial),
}

impl AudioImportOutcome {
    #[must_use]
    pub fn created(&self) -> &AudioImportComplete {
        match self {
            Self::Complete(created) => created,
            Self::Partial(partial) => &partial.created,
        }
    }

    #[must_use]
    pub fn dropped_chunks(&self) -> &[DroppedAudioChunk] {
        match self {
            Self::Complete(_) => &[],
            Self::Partial(partial) => &partial.dropped_chunks,
        }
    }

    /// Partial imports must not create a positive manifest that suppresses recovery.
    #[must_use]
    pub fn writes_dedupe_manifest(&self) -> bool {
        matches!(self, Self::Complete(_))
    }
}

/// Durable, audio-owned import result record.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioImportRecord {
    pub schema: String,
    pub source_media: PathBuf,
    pub day: String,
    pub stream: String,
    pub import_id: String,
    pub created_segments: Vec<AudioImportRecordSegment>,
    /// What earlier runs of this import made that this one didn't, such as the
    /// first copy of a recording imported again with `--force`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_segments: Vec<AudioImportRecordSegment>,
    pub dropped_chunks: Vec<DroppedAudioChunk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abort: Option<AudioImportAbort>,
    pub wait: AudioWaitRecord,
}

/// Context retained when audio preparation cannot complete.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioImportAbort {
    pub chunk_index: Option<u64>,
    pub start_offset_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    pub reason: String,
}

/// A created segment's true source-time data, independent of its collision key.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioImportRecordSegment {
    pub key: String,
    pub day: String,
    pub stream: String,
    pub chunk_index: u64,
    pub start_offset_seconds: f64,
    pub start_timestamp: String,
    pub duration_seconds: f64,
    pub file_path: PathBuf,
    pub processing: AudioProcessingState,
}

/// Processing state persisted beside a native audio import.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioProcessingState {
    NotRequested,
    Pending,
    Succeeded,
    Failed,
    Stalled,
}

/// State of a requested processing wait.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum AudioWaitRecord {
    NotRequested,
    Waiting,
    Finished {
        failed_segments: Vec<String>,
        stalled_segments: Vec<String>,
    },
}

/// Import audio using ffmpeg-next and the journal's existing observing emitter.
pub async fn import_audio(request: AudioImportRequest) -> Result<AudioImportOutcome, ImportError> {
    let journal = request.journal_root.clone();
    import_audio_with_seams(
        request,
        AudioImportSeams {
            probe: native_source_probe,
            slice: native_remux_slice,
            emit_observing: move |segment: &ObservingSegment| {
                emit_observe_observing(&EventEmitter::new(journal.as_path(), None), segment);
            },
            wait: native_processing_wait,
        },
    )
    .await
}

/// Staged result of synchronously installing one embedded audio attachment.
/// Call [`finalize_embedded_audio`] after the enclosing import commits to advance
/// stream health markers and emit `observe.observing` for background transcription.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct EmbeddedAudioInstall {
    #[serde(skip)]
    pub created: Vec<CreatedSegment>,
    #[serde(skip)]
    pub files_created: Vec<PathBuf>,
    /// The parts of the recording that couldn't be read.
    #[serde(skip)]
    pub dropped: Vec<DroppedAudioChunk>,
    touched_days: BTreeSet<String>,
    observing: Vec<ObservingSegment>,
}

/// Shorter than this isn't told from a container's rounding.
const UNREAD_SECONDS: f64 = 2.0;

/// The end of a part that a cut-off recording stopped in. Its header can claim more audio than
/// the file holds, so what was written is measured: the part came in, and this didn't.
fn unread_tail(
    source: &Path,
    output: &Path,
    index: u64,
    start_offset_seconds: f64,
    duration_seconds: f64,
) -> Option<DroppedAudioChunk> {
    let written = match written_seconds(output) {
        Ok(written) => written,
        Err(error) => {
            log::warn!("couldn't measure {}: {error}", output.display());
            return None;
        }
    };
    if duration_seconds - written <= UNREAD_SECONDS {
        return None;
    }
    let (first, last) = sound_span(source);
    let origin = if is_m4a(output) {
        start_offset_seconds
    } else {
        start_offset_seconds.max(first)
    };
    let start = origin + written;
    let missing = (start_offset_seconds + duration_seconds).min(last) - start;
    (missing > UNREAD_SECONDS).then(|| DroppedAudioChunk {
        index,
        start_offset_seconds: start,
        duration_seconds: missing,
        reason: "no audio could be read here".to_owned(),
    })
}

/// The chosen container determines which additional tracks can travel with the main one.
fn audio_tracks(input: &ffmpeg::format::context::Input) -> Vec<usize> {
    let Some(best) = input.streams().best(ffmpeg::media::Type::Audio) else {
        return Vec::new();
    };
    let mut tracks = vec![best.index()];
    if audio_container_for_codec(best.parameters().id()) == Some("m4a") {
        tracks.extend(
            input
                .streams()
                .filter(|stream| {
                    stream.index() != best.index()
                        && stream.parameters().medium() == ffmpeg::media::Type::Audio
                        && audio_container_for_codec(stream.parameters().id()) == Some("m4a")
                })
                .map(|stream| stream.index()),
        );
    }
    tracks
}

fn is_m4a(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("m4a"))
}

fn written_seconds(path: &Path) -> Result<f64, ffmpeg::Error> {
    ffmpeg::init()?;
    let mut input = open_input(path)?;
    let tracks = audio_tracks(&input);
    let mut first = f64::INFINITY;
    let mut last = f64::NEG_INFINITY;
    for (stream, packet) in input.packets() {
        if tracks.contains(&stream.index())
            && let Some(at) = packet.pts().or_else(|| packet.dts())
        {
            let base = f64::from(stream.time_base());
            first = first.min(at as f64 * base);
            last = last.max(at.saturating_add(packet.duration()) as f64 * base);
        }
    }
    if !last.is_finite() {
        return Err(ffmpeg::Error::InvalidData);
    }
    // A lone late track can be the only one left in a cut.
    Ok(if is_m4a(path) { last } else { last - first })
}

/// Leaves out what isn't missing: a video's sound can start after its picture, or end before it.
fn keep_within_sound(source: &Path, parts: &mut Vec<DroppedAudioChunk>) {
    if parts.is_empty() {
        return;
    }
    let (first, last) = sound_span(source);
    parts.retain_mut(|part| {
        let end = part.start_offset_seconds + part.duration_seconds;
        if first <= part.start_offset_seconds && end <= last {
            return true;
        }
        part.start_offset_seconds = part.start_offset_seconds.max(first);
        part.duration_seconds = end.min(last) - part.start_offset_seconds;
        part.duration_seconds > UNREAD_SECONDS
    });
}

/// Where a file's sound starts and ends. A container that doesn't say is taken as all sound.
fn sound_span(source: &Path) -> (f64, f64) {
    let read = || {
        ffmpeg::init().ok()?;
        let input = open_input(source).ok()?;
        audio_tracks(&input)
            .into_iter()
            .filter_map(|index| {
                let stream = input.stream(index)?;
                let time_base = f64::from(stream.time_base());
                let first = stream.start_time().max(0);
                let last = if stream.duration() > 0 {
                    first.saturating_add(stream.duration()) as f64 * time_base
                } else {
                    f64::INFINITY
                };
                Some((first as f64 * time_base, last))
            })
            .reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
    };
    read().unwrap_or((0.0, f64::INFINITY))
}

/// Keep what an import couldn't read with its records, for its page to say. An earlier try's
/// list is replaced.
pub(crate) fn write_audio_gaps(
    journal_root: &Path,
    import_id: &str,
    gaps: &[AudioGap],
) -> Result<(), String> {
    let directory =
        ensure_import_private_chain(journal_root, import_id).map_err(|error| error.to_string())?;
    let path = directory.join(AUDIO_GAPS_FILE);
    if !gaps.is_empty() {
        return write_json(&path, &gaps, JsonWriteOptions::default())
            .map_err(|error| error.to_string());
    }
    match fs::remove_file(&path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(()),
    }
}

/// The import page's words about `gaps`, for the terminal: which parts, what went wrong with
/// each, and where to look. Empty without any.
pub(crate) fn audio_gaps_said(gaps: &[AudioGap], app: &str) -> String {
    use solstone_core_window_catalog::Value as Word;
    if gaps.is_empty() {
        return String::new();
    }
    let say = |id: &str, args: &[(&str, Word<'_>)]| {
        solstone_core_window_catalog::render(solstone_core_cli_copy::cli_locale(), id, args)
    };
    let recordings = gaps
        .iter()
        .map(|gap| gap.recording)
        .collect::<BTreeSet<_>>()
        .len();
    let count = recordings.to_string();
    let mut lines = vec![say(
        "journal.window.import.detail.audio.gap.said",
        &[
            ("quantity", Word::Cardinal(recordings as i64)),
            ("count", Word::String(&count)),
        ],
    )];
    for gap in gaps {
        let recorded_at = gap.recorded_at.as_deref().unwrap_or_default();
        let recorded = DateTime::strptime("%Y%m%d_%H%M%S", recorded_at).map_or_else(
            |_| recorded_at.to_owned(),
            |at| at.strftime("%Y-%m-%d %H:%M").to_string(),
        );
        let start = recording_offset(gap.start_offset_seconds);
        let end = recording_offset(gap.start_offset_seconds + gap.duration_seconds);
        let range = say(
            "journal.window.import.detail.audio.gap.recording",
            &[
                ("recorded", Word::String(&recorded)),
                ("start", Word::String(&start)),
                ("end", Word::String(&end)),
            ],
        );
        lines.push(format!("{range} ({})", gap.reason));
    }
    lines.push(say(
        "journal.window.import.detail.audio.gap.step.app",
        &[("app", Word::String(app))],
    ));
    lines.push(format!(
        "{} https://support.solstone.app/",
        say("journal.window.health.link.label.get.help", &[])
    ));
    lines.join("\n") + "\n"
}

/// Advance stream health markers and emit `observe.observing` for committed embedded
/// audio attachments.
pub(crate) fn finalize_embedded_audio(
    journal_root: &Path,
    installs: &[EmbeddedAudioInstall],
) -> Result<(), ImportError> {
    let mut touched_days = BTreeSet::new();
    for install in installs {
        touched_days.extend(install.touched_days.iter().cloned());
    }
    for day in &touched_days {
        touch_stream_health_marker(journal_root, day).map_err(|error| {
            ImportError::StreamMarkerWrite {
                path: health_marker_path(journal_root, day, HealthMarkerKind::Stream),
                message: format!("could not advance stream marker after audio import: {error}"),
            }
        })?;
    }
    let emitter = EventEmitter::new(journal_root, None);
    for install in installs {
        for segment in &install.observing {
            emit_observe_observing(&emitter, segment);
        }
    }
    Ok(())
}

/// Synchronously import one embedded audio attachment (for example a voice recording
/// inside an Apple Journal export) into `request.stream` without writing a single-file
/// `audio_import.json` record. Call [`finalize_embedded_audio`] once the enclosing import
/// has finished durably to emit `observe.observing`.
pub(crate) fn import_embedded_audio_sync(
    request: AudioImportRequest,
) -> Result<Option<EmbeddedAudioInstall>, ImportError> {
    import_embedded_audio_with_seams(request, native_source_probe, native_remux_slice)
}

fn import_embedded_audio_with_seams<P, S>(
    request: AudioImportRequest,
    mut probe_fn: P,
    slice_fn: S,
) -> Result<Option<EmbeddedAudioInstall>, ImportError>
where
    P: for<'path> FnMut(&'path Path) -> Result<AudioSourceProbe, AudioProbeError>,
    S: for<'source, 'output> FnMut(
        &'source Path,
        &'output Path,
        f64,
        f64,
    ) -> Result<(), AudioSliceError>,
{
    let probe = probe_fn(&request.source_media)
        .map_err(|error| probe_error(&request.source_media, error))?;
    if probe.audio_codec.is_none() {
        return Ok(None);
    }
    let extension = recording_extension(&request.source_media, &probe)?;
    let cut = cut_recording(&request, probe.duration_seconds, &extension, slice_fn)
        .map_err(|stopped| append_rollback_notes(stopped.error, &stopped.notes))?;
    Ok(Some(EmbeddedAudioInstall {
        touched_days: cut
            .created
            .iter()
            .map(|segment| segment.day.clone())
            .collect(),
        created: cut.created,
        files_created: cut.files_created,
        dropped: cut.dropped,
        observing: cut.observing,
    }))
}

/// Import audio with named, generic probe, slice, and observing seams.
pub async fn import_audio_with_seams<P, S, E>(
    request: AudioImportRequest,
    mut seams: AudioImportSeams<P, S, E>,
) -> Result<AudioImportOutcome, ImportError>
where
    P: for<'path> FnMut(&'path Path) -> Result<AudioSourceProbe, AudioProbeError>,
    S: for<'source, 'output> FnMut(
        &'source Path,
        &'output Path,
        f64,
        f64,
    ) -> Result<(), AudioSliceError>,
    E: for<'segment> FnMut(&'segment ObservingSegment),
{
    let probe = (seams.probe)(&request.source_media)
        .map_err(|error| probe_error(&request.source_media, error))?;
    let extension = recording_extension(&request.source_media, &probe)?;
    let CutRecording {
        created,
        files_created,
        observing,
        chunks,
        dropped: dropped_chunks,
    } = match cut_recording(
        &request,
        probe.duration_seconds,
        &extension,
        &mut seams.slice,
    ) {
        Ok(cut) => cut,
        Err(stopped) => {
            let StoppedCut {
                error,
                abort,
                remaining,
                dropped,
                ..
            } = *stopped;
            let every_chunk_tried = abort.chunk_index.is_none();
            match write_aborted_audio_import_record(&request, remaining, dropped, abort) {
                Err(record_error) if every_chunk_tried => return Err(record_error),
                // What stopped the import matters more than its record.
                Err(record_error) => log::warn!(
                    "audio import {} could not persist abort record or stream marker: {record_error}",
                    request.import_id
                ),
                Ok(()) => {}
            }
            return Err(error);
        }
    };

    let mut record = AudioImportRecord {
        schema: AUDIO_RECORD_SCHEMA.to_owned(),
        source_media: request.source_media.clone(),
        day: request.day.clone(),
        stream: request.stream.clone(),
        import_id: request.import_id.clone(),
        earlier_segments: earlier_segments(&request, &chunks),
        created_segments: chunks,
        dropped_chunks: dropped_chunks.clone(),
        abort: None,
        wait: if request.wait_for_processing {
            AudioWaitRecord::Waiting
        } else {
            AudioWaitRecord::NotRequested
        },
    };
    let record_path =
        write_audio_import_record(&request.journal_root, &request.import_id, &record)?;

    if let Err(error) = touch_stream_health_marker(&request.journal_root, &request.day) {
        let reason = format!("could not advance stream marker after audio import: {error}");
        record.abort = Some(AudioImportAbort {
            chunk_index: None,
            start_offset_seconds: None,
            duration_seconds: None,
            reason: reason.clone(),
        });
        record.wait = AudioWaitRecord::NotRequested;
        let diagnostic_error =
            write_audio_import_record(&request.journal_root, &request.import_id, &record)
                .err()
                .map(|error| {
                    format!("; additionally could not persist the terminal record: {error}")
                })
                .unwrap_or_default();
        return Err(ImportError::StreamMarkerWrite {
            path: health_marker_path(
                &request.journal_root,
                &request.day,
                HealthMarkerKind::Stream,
            ),
            message: format!("{reason}{diagnostic_error}"),
        });
    }

    for segment in &observing {
        (seams.emit_observing)(segment);
    }

    let processing = if request.wait_for_processing {
        join_owned_wait(seams.wait, request.clone(), record_path.clone(), record).await?
    } else {
        ProcessingWaitOutcome::default()
    };

    let complete = AudioImportComplete {
        segments: created,
        files_created,
        record_path,
        processing,
    };
    if dropped_chunks.is_empty() {
        Ok(AudioImportOutcome::Complete(complete))
    } else {
        Ok(AudioImportOutcome::Partial(AudioImportPartial {
            created: complete,
            dropped_chunks,
        }))
    }
}

/// The container extension for a recording's chunks, once its length and audio can be cut.
fn recording_extension(
    source_media: &Path,
    probe: &AudioSourceProbe,
) -> Result<String, ImportError> {
    if !probe.duration_seconds.is_finite() || probe.duration_seconds < 0.0 {
        return Err(ImportError::AudioDurationUnavailable {
            path: source_media.to_path_buf(),
            detail: "duration probe returned a non-finite or negative value".to_owned(),
        });
    }
    let source_extension = source_media
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or_else(|| ImportError::AudioInputUnreadable {
            path: source_media.to_path_buf(),
            detail: "source media has no UTF-8 container extension".to_owned(),
        })?;
    chunk_extension(source_extension, probe.audio_codec).ok_or_else(|| {
        ImportError::AudioInputUnreadable {
            path: source_media.to_path_buf(),
            detail: format!(
                "its audio track ({:?}) has no audio-only container to copy into",
                probe.audio_codec
            ),
        }
    })
}

/// A recording cut into chunks, each its own segment.
struct CutRecording {
    created: Vec<CreatedSegment>,
    files_created: Vec<PathBuf>,
    observing: Vec<ObservingSegment>,
    /// Each chunk's true place in the recording, for a record.
    chunks: Vec<AudioImportRecordSegment>,
    /// What couldn't be read, where the source has sound.
    dropped: Vec<DroppedAudioChunk>,
}

/// A cut that made nothing to keep: it stopped and took its chunks back, or none came through.
struct StoppedCut {
    error: ImportError,
    /// What couldn't be taken back, or was left because it isn't this import's any more.
    notes: Vec<String>,
    /// Where and why it stopped, notes included. It names no chunk when every one was tried.
    abort: AudioImportAbort,
    /// This import's chunks that are still in the journal.
    remaining: Vec<AudioImportRecordSegment>,
    dropped: Vec<DroppedAudioChunk>,
}

/// One chunk that stops the import, after its own cleanup.
struct FailedChunk {
    error: ImportError,
    /// The abort record's words for it.
    reason: String,
    notes: Vec<String>,
    /// The chunk itself, when its audio couldn't be taken back.
    remaining: Option<AudioImportRecordSegment>,
}

impl From<ImportError> for Box<FailedChunk> {
    fn from(error: ImportError) -> Self {
        Self::new(FailedChunk {
            reason: error.to_string(),
            error,
            notes: Vec::new(),
            remaining: None,
        })
    }
}

/// What a cut has done so far.
#[derive(Default)]
struct CutProgress {
    chunks: Vec<AudioImportRecordSegment>,
    dropped: Vec<DroppedAudioChunk>,
    rollback: Vec<RollbackSegment>,
}

/// Cut a recording into five-minute chunks, each its own segment. A chunk that can't be copied
/// is dropped and the rest go on. Anything else takes back every chunk made so far, so trying
/// again lands on the same keys.
fn cut_recording<S>(
    request: &AudioImportRequest,
    duration: f64,
    extension: &str,
    mut slice: S,
) -> Result<CutRecording, Box<StoppedCut>>
where
    S: FnMut(&Path, &Path, f64, f64) -> Result<(), AudioSliceError>,
{
    let count = chunk_count(duration);
    let mut progress = CutProgress::default();
    for index in 0..count {
        let start_offset_seconds = index as f64 * CHUNK_SECONDS;
        let duration_seconds = if index + 1 == count {
            duration - start_offset_seconds
        } else {
            CHUNK_SECONDS
        };
        if let Err(failed) = cut_chunk(
            request,
            extension,
            (index, start_offset_seconds, duration_seconds),
            &mut slice,
            &mut progress,
        ) {
            let FailedChunk {
                error,
                reason,
                mut notes,
                remaining: this_chunk,
            } = *failed;
            let CutProgress {
                chunks: mut remaining,
                dropped,
                rollback,
            } = progress;
            notes.extend(rollback_prior_segments(rollback, &mut remaining));
            remaining.extend(this_chunk);
            return Err(Box::new(StoppedCut {
                abort: AudioImportAbort {
                    chunk_index: Some(index),
                    start_offset_seconds: Some(start_offset_seconds),
                    duration_seconds: Some(duration_seconds),
                    reason: format_abort_reason(&reason, &notes),
                },
                error,
                notes,
                remaining,
                dropped,
            }));
        }
    }

    let CutProgress {
        chunks,
        mut dropped,
        ..
    } = progress;
    if chunks.is_empty() {
        let error = ImportError::NoAudioSegmentsCreated {
            path: request.source_media.clone(),
        };
        return Err(Box::new(StoppedCut {
            abort: AudioImportAbort {
                chunk_index: None,
                start_offset_seconds: None,
                duration_seconds: None,
                reason: error.to_string(),
            },
            error,
            notes: Vec::new(),
            remaining: chunks,
            dropped,
        }));
    }
    keep_within_sound(&request.source_media, &mut dropped);
    Ok(CutRecording {
        created: chunks
            .iter()
            .map(|chunk| CreatedSegment {
                day: chunk.day.clone(),
                segment: chunk.key.clone(),
                stream: chunk.stream.clone(),
                hints: StreamHints {
                    kind: Some(Kind::Imported(ImportSource::Named("audio".to_owned()))),
                    host: None,
                    platform: None,
                },
            })
            .collect(),
        files_created: chunks.iter().map(|chunk| chunk.file_path.clone()).collect(),
        observing: chunks
            .iter()
            .map(|chunk| ObservingSegment {
                segment: chunk.key.clone(),
                day: chunk.day.clone(),
                files: vec![format!("imported_audio.{extension}")],
                meta: ObservingMeta {
                    import_id: request.import_id.clone(),
                    stream: request.stream.clone(),
                    facet: request.facet.clone(),
                    setting: request.setting.clone(),
                },
                stream: chunk.stream.clone(),
            })
            .collect(),
        chunks,
        dropped,
    })
}

/// Cut one chunk into a segment of its own and add it to `progress`, or drop it. The segment's
/// directory handle closes here, so a long recording holds one at a time.
fn cut_chunk<S>(
    request: &AudioImportRequest,
    extension: &str,
    (index, start_offset_seconds, duration_seconds): (u64, f64, f64),
    slice: &mut S,
    progress: &mut CutProgress,
) -> Result<(), Box<FailedChunk>>
where
    S: FnMut(&Path, &Path, f64, f64) -> Result<(), AudioSliceError>,
{
    let rejected = |detail: String| ImportError::AudioSliceRejected {
        path: request.source_media.clone(),
        chunk_index: index,
        start_offset_seconds,
        duration_seconds,
        detail,
    };
    if !solstone_core_import::work_continues() {
        return Err(rejected("import stopped".to_owned()).into());
    }
    let true_start = chunk_start(request, index)?;
    let day = solstone_core_time::day_key(true_start.date());
    let segment_parent = request
        .journal_root
        .join("chronicle")
        .join(&day)
        .join(&request.stream);
    fs::create_dir_all(&segment_parent).map_err(|error| ImportError::AudioSegmentDirectory {
        path: segment_parent.clone(),
        message: error.to_string(),
    })?;
    let key_duration = duration_seconds.ceil().max(1.0) as u64;
    let (key, segment_dir, admitted, reclaimed) =
        allocate_segment_directory(request, &segment_parent, true_start, key_duration)?;
    let output = segment_dir.join(format!("imported_audio.{extension}"));

    match slice(
        &request.source_media,
        &output,
        start_offset_seconds,
        duration_seconds,
    ) {
        Ok(()) => {}
        Err(error) if error.is_tolerated() => {
            remove_failed_audio_segment(&segment_dir, &admitted, reclaimed).map_err(|error| {
                ImportError::AudioSegmentDirectory {
                    path: segment_dir,
                    message: error.to_string(),
                }
            })?;
            progress.dropped.push(DroppedAudioChunk {
                index,
                start_offset_seconds,
                duration_seconds,
                reason: error.detail(),
            });
            return Ok(());
        }
        Err(error) => {
            let mut failed = Box::<FailedChunk>::from(rejected(error.detail()));
            if let Err(cleanup_error) = remove_failed_audio_segment_with_options(
                &segment_dir,
                &admitted,
                reclaimed,
                rollback_lock_options(),
            ) {
                failed.notes.push(format!(
                    "cleanup left {}: {cleanup_error}",
                    segment_dir.display()
                ));
            }
            return Err(failed);
        }
    }

    let chunk = AudioImportRecordSegment {
        key,
        day,
        stream: request.stream.clone(),
        chunk_index: index,
        start_offset_seconds,
        start_timestamp: true_start.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
        duration_seconds,
        file_path: output.clone(),
        processing: if request.wait_for_processing {
            AudioProcessingState::Pending
        } else {
            AudioProcessingState::NotRequested
        },
    };
    // The mobile shared worker admits these exact completed slice
    // bytes, rather than fabricating a device-ingest receipt.
    // Publish custody before recording this chunk as created so an
    // abort cleans up both this chunk and all prior chunks.
    #[cfg(unix)]
    if let Err(message) = crate::audio_custody::publish(
        &admitted,
        &request.import_id,
        output.file_name().expect("allocated audio filename"),
    ) {
        let (notes, remaining) =
            match cleanup_current_failed_chunk(&segment_dir, &admitted, reclaimed) {
                RollbackDisposition::RolledBack => (Vec::new(), None),
                RollbackDisposition::NotOursOrGone(note) => (vec![note], None),
                RollbackDisposition::StillOursFailed(note) => (
                    vec![note],
                    Some(AudioImportRecordSegment {
                        processing: AudioProcessingState::NotRequested,
                        ..chunk
                    }),
                ),
            };
        return Err(Box::new(FailedChunk {
            error: ImportError::AudioSegmentDirectory {
                path: segment_dir,
                message: message.clone(),
            },
            reason: message,
            notes,
            remaining,
        }));
    }
    progress.rollback.push(RollbackSegment::capture(
        &segment_dir,
        &output,
        &admitted,
        reclaimed,
        &request.import_id,
    ));
    progress.dropped.extend(unread_tail(
        &request.source_media,
        &output,
        index,
        start_offset_seconds,
        duration_seconds,
    ));
    progress.chunks.push(chunk);
    Ok(())
}

/// Lightweight, FD-free rollback record for one audio segment created during an
/// in-flight chunk loop. Dropping the live `JournalRoot` handle each iteration
/// keeps open descriptors O(1) on very long recordings; rollback reopens the
/// directory without following symlinks, checks object identity + canonical
/// path + owner tombstone (and custody `import_id` on Unix) before deleting.
struct RollbackSegment {
    segment_dir: PathBuf,
    file_path: PathBuf,
    expected_identity: solstone_core_journal_io::ObjectIdentity,
    expected_canonical: PathBuf,
    reclaimed: bool,
    #[cfg(unix)]
    import_id: String,
}

impl RollbackSegment {
    fn capture(
        segment_dir: &Path,
        file_path: &Path,
        admitted: &solstone_core_journal_io::JournalRoot,
        reclaimed: bool,
        import_id: &str,
    ) -> Self {
        #[cfg(not(unix))]
        let _ = import_id;
        Self {
            segment_dir: segment_dir.to_path_buf(),
            file_path: file_path.to_path_buf(),
            expected_identity: admitted.identity(),
            expected_canonical: admitted.canonical_path().to_path_buf(),
            reclaimed,
            #[cfg(unix)]
            import_id: import_id.to_owned(),
        }
    }
}

enum RollbackDisposition {
    /// Segment directory was removed (or emptied if reclaimed).
    RolledBack,
    /// Segment is already gone, replaced by the owner, owner-deleted, or
    /// belongs to another import. Do NOT delete it and do NOT keep it in
    /// `created_segments` (so downstream import trash never deletes owner data).
    NotOursOrGone(String),
    /// Segment still matches our import identity, but cleanup failed due to
    /// lock contention or I/O error. Keep it in `created_segments` truthfully.
    StillOursFailed(String),
}

fn rollback_lock_options() -> solstone_core_journal_io::LockOptions {
    solstone_core_journal_io::LockOptions {
        timeout: ROLLBACK_LOCK_TIMEOUT,
        ..solstone_core_journal_io::LockOptions::default()
    }
}

fn open_segment_no_follow(
    path: &Path,
) -> Result<solstone_core_journal_io::JournalRoot, solstone_core_journal_io::JournalRootError> {
    #[cfg(unix)]
    {
        solstone_core_journal_io::JournalRoot::open_no_follow(path)
    }
    #[cfg(windows)]
    {
        // Windows `JournalRoot::open` opens with `FILE_FLAG_OPEN_REPARSE_POINT`
        // and refuses reparse points / symlinks.
        solstone_core_journal_io::JournalRoot::open(path)
    }
}

#[cfg(unix)]
fn custody_belongs_to_other_import(
    current: &solstone_core_journal_io::JournalRoot,
    expected_import_id: &str,
) -> Option<String> {
    let dir = solstone_core_journal_io::FlatDirectory::from_root(current).ok()?;
    let receipt = solstone_core_journal_io::read_observed_file_bounded(
        &dir,
        std::ffi::OsStr::new("imported-audio-custody.json"),
        16384,
    )
    .ok()??;
    let parsed: Value = serde_json::from_slice(&receipt.bytes).ok()?;
    let found = parsed.get("import_id").and_then(Value::as_str)?;
    (found != expected_import_id).then(|| found.to_owned())
}

fn segment_has_tombstone(path: &Path) -> bool {
    fs::symlink_metadata(path.join("tombstone.json")).is_ok()
}

#[cfg(unix)]
fn cleanup_current_failed_chunk(
    segment_dir: &Path,
    admitted: &solstone_core_journal_io::JournalRoot,
    reclaimed: bool,
) -> RollbackDisposition {
    if segment_has_tombstone(segment_dir) {
        return RollbackDisposition::NotOursOrGone(format!(
            "rollback skipped {} (deleted by owner)",
            segment_dir.display()
        ));
    }
    match remove_failed_audio_segment_with_options(
        segment_dir,
        admitted,
        reclaimed,
        rollback_lock_options(),
    ) {
        Ok(()) => RollbackDisposition::RolledBack,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound
                || fs::symlink_metadata(segment_dir).is_err()
                || segment_has_tombstone(segment_dir)
                || admitted.revalidate_canonical_binding().is_err()
            {
                RollbackDisposition::NotOursOrGone(format!(
                    "rollback skipped {} (no longer owned by import: {error})",
                    segment_dir.display()
                ))
            } else {
                RollbackDisposition::StillOursFailed(format!(
                    "cleanup left {}: {error}",
                    segment_dir.display()
                ))
            }
        }
    }
}

fn rollback_one_segment(entry: &RollbackSegment) -> RollbackDisposition {
    let current = match open_segment_no_follow(&entry.segment_dir) {
        Ok(root) => root,
        Err(solstone_core_journal_io::JournalRootError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::NotFound =>
        {
            return RollbackDisposition::NotOursOrGone(format!(
                "rollback skipped {} (already removed)",
                entry.segment_dir.display()
            ));
        }
        Err(
            error @ (solstone_core_journal_io::JournalRootError::Invalid { .. }
            | solstone_core_journal_io::JournalRootError::Changed),
        ) => {
            return RollbackDisposition::NotOursOrGone(format!(
                "rollback skipped {} ({error})",
                entry.segment_dir.display()
            ));
        }
        Err(error) => {
            return RollbackDisposition::StillOursFailed(format!(
                "rollback left {}: {error}",
                entry.segment_dir.display()
            ));
        }
    };

    if current.identity() != entry.expected_identity
        || current.canonical_path() != entry.expected_canonical
    {
        return RollbackDisposition::NotOursOrGone(format!(
            "rollback skipped {} (directory replaced)",
            entry.segment_dir.display()
        ));
    }
    if segment_has_tombstone(&entry.segment_dir) {
        return RollbackDisposition::NotOursOrGone(format!(
            "rollback skipped {} (deleted by owner)",
            entry.segment_dir.display()
        ));
    }
    #[cfg(unix)]
    if let Some(other_id) = custody_belongs_to_other_import(&current, &entry.import_id) {
        return RollbackDisposition::NotOursOrGone(format!(
            "rollback skipped {} (owned by import {other_id})",
            entry.segment_dir.display()
        ));
    }

    match remove_failed_audio_segment_with_options(
        &entry.segment_dir,
        &current,
        entry.reclaimed,
        rollback_lock_options(),
    ) {
        Ok(()) => RollbackDisposition::RolledBack,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound
                || fs::symlink_metadata(&entry.segment_dir).is_err()
                || segment_has_tombstone(&entry.segment_dir)
                || current.revalidate_canonical_binding().is_err()
            {
                RollbackDisposition::NotOursOrGone(format!(
                    "rollback skipped {} (changed during cleanup: {error})",
                    entry.segment_dir.display()
                ))
            } else {
                RollbackDisposition::StillOursFailed(format!(
                    "rollback left {}: {error}",
                    entry.segment_dir.display()
                ))
            }
        }
    }
}

/// Roll back prior chunks written during an aborted audio import in LIFO order.
/// Returns human-readable diagnostic notes for any chunk that was skipped
/// (replaced/owner-deleted) or could not be removed.
fn rollback_prior_segments(
    rollback: Vec<RollbackSegment>,
    created_records: &mut Vec<AudioImportRecordSegment>,
) -> Vec<String> {
    let mut notes = Vec::new();
    for entry in rollback.into_iter().rev() {
        match rollback_one_segment(&entry) {
            RollbackDisposition::RolledBack => {
                created_records.retain(|record| record.file_path != entry.file_path);
            }
            RollbackDisposition::NotOursOrGone(note) => {
                created_records.retain(|record| record.file_path != entry.file_path);
                notes.push(note);
            }
            RollbackDisposition::StillOursFailed(note) => notes.push(note),
        }
    }
    notes
}

fn format_abort_reason(base: &str, notes: &[String]) -> String {
    if notes.is_empty() {
        base.to_owned()
    } else {
        format!("{base}; {}", notes.join("; "))
    }
}

fn append_rollback_notes(mut error: ImportError, notes: &[String]) -> ImportError {
    if notes.is_empty() {
        return error;
    }
    let suffix = notes.join("; ");
    match &mut error {
        ImportError::AudioSliceRejected { detail, .. } => {
            detail.push_str("; ");
            detail.push_str(&suffix);
        }
        ImportError::AudioSegmentDirectory { message, .. } => {
            message.push_str("; ");
            message.push_str(&suffix);
        }
        other => {
            log::warn!("embedded audio rollback note after {other}: {suffix}");
        }
    }
    error
}

/// The segments this import's record already names and this run didn't make.
/// The record is about to be replaced, and deleting the import takes only what
/// the record names.
fn earlier_segments(
    request: &AudioImportRequest,
    created: &[AudioImportRecordSegment],
) -> Vec<AudioImportRecordSegment> {
    let record = match read_audio_import_record(&request.journal_root, &request.import_id) {
        Ok(Some(record)) => record,
        Ok(None) => return Vec::new(),
        Err(error) => {
            log::warn!("audio import {}: {error}", request.import_id);
            return Vec::new();
        }
    };
    let mut earlier = record.earlier_segments;
    earlier.extend(record.created_segments);
    earlier.retain(|segment| {
        !created.iter().any(|made| {
            (&made.day, &made.stream, &made.key) == (&segment.day, &segment.stream, &segment.key)
        })
    });
    earlier
}

fn write_aborted_audio_import_record(
    request: &AudioImportRequest,
    created_segments: Vec<AudioImportRecordSegment>,
    dropped_chunks: Vec<DroppedAudioChunk>,
    abort: AudioImportAbort,
) -> Result<(), ImportError> {
    let surviving_days: BTreeSet<String> = created_segments
        .iter()
        .map(|segment| segment.day.clone())
        .collect();
    let record = AudioImportRecord {
        schema: AUDIO_RECORD_SCHEMA.to_owned(),
        source_media: request.source_media.clone(),
        day: request.day.clone(),
        stream: request.stream.clone(),
        import_id: request.import_id.clone(),
        earlier_segments: earlier_segments(request, &created_segments),
        created_segments,
        dropped_chunks,
        abort: Some(abort),
        wait: AudioWaitRecord::NotRequested,
    };
    write_audio_import_record(&request.journal_root, &request.import_id, &record)?;
    for day in surviving_days {
        touch_stream_health_marker(&request.journal_root, &day).map_err(|error| {
            ImportError::StreamMarkerWrite {
                path: health_marker_path(&request.journal_root, &day, HealthMarkerKind::Stream),
                message: format!(
                    "could not advance stream marker after aborted audio import: {error}"
                ),
            }
        })?;
    }
    Ok(())
}

/// Read the audio-owned durable record for one import, if it exists.
pub fn read_audio_import_record(
    journal_root: &Path,
    import_id: &str,
) -> Result<Option<AudioImportRecord>, ImportError> {
    let path = import_directory(journal_root, import_id)?.join(AUDIO_RECORD_NAME);
    match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|error| ImportError::AudioRecordRead {
                    path,
                    message: error.to_string(),
                })
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ImportError::AudioRecordRead {
            path,
            message: error.to_string(),
        }),
    }
}

/// Atomically write the audio-owned durable record for one import.
pub fn write_audio_import_record(
    journal_root: &Path,
    import_id: &str,
    record: &AudioImportRecord,
) -> Result<PathBuf, ImportError> {
    let path = ensure_import_private_chain(journal_root, import_id)?.join(AUDIO_RECORD_NAME);
    write_json(&path, record, JsonWriteOptions::default()).map_err(|error| {
        ImportError::AudioRecordWrite {
            path: path.clone(),
            message: error.to_string(),
        }
    })?;
    Ok(path)
}

/// The container extension for one imported chunk.
///
/// 🔴 The extension IS the routing decision: the observer picks a chunk's handler from it
/// ([`media_kind`]), so a chunk must carry an audio extension or it is never transcribed. A
/// chunk cut from a video container keeps only the audio stream, and naming it after its
/// source (`imported_audio.mp4`) sent an audio-only file to the video handler, which cannot
/// decode it. An audio source keeps its own container, as it always has. A video source's
/// audio is copied into the audio container its codec fits; `None` means no container in the
/// journal's FFmpeg build takes that codec by stream copy, and the import is refused rather
/// than misrouted. With no audio stream at all the source container is kept, so the slice
/// reports the missing stream exactly as before.
#[must_use]
pub fn chunk_extension(
    source_extension: &str,
    audio_codec: Option<ffmpeg::codec::Id>,
) -> Option<String> {
    if media_kind(source_extension) == Some(MediaKind::Audio) {
        return Some(source_extension.to_owned());
    }
    match audio_codec {
        None => Some(source_extension.to_owned()),
        Some(codec) => audio_container_for_codec(codec).map(str::to_owned),
    }
}

/// The audio-only container a stream of this codec is copied into, limited to the muxers the
/// journal's FFmpeg build compiles and the codecs (and source codec tags) each accepts without
/// re-encoding. The build has no audio encoders, so a codec with no entry cannot be imported.
#[must_use]
pub fn audio_container_for_codec(codec: ffmpeg::codec::Id) -> Option<&'static str> {
    use ffmpeg::codec::Id;
    match codec {
        // The `ipod` muxer's codec table: AAC, ALAC and AC-3, and nothing else audio.
        Id::AAC | Id::ALAC | Id::AC3 => Some("m4a"),
        Id::MP3 => Some("mp3"),
        Id::OPUS | Id::VORBIS => Some("ogg"),
        Id::FLAC => Some("flac"),
        // ⛔ No WAV arm. PCM in a video container comes from QuickTime, which tags it `sowt` or
        // `twos`; a stream copy carries that tag, the WAV muxer refuses it, and clearing a
        // codec tag needs `unsafe` the workspace forbids. Such a file is refused, not dropped
        // chunk by chunk.
        _ => None,
    }
}

fn chunk_count(duration: f64) -> u64 {
    ((duration + CHUNK_SECONDS - 1.0) / CHUNK_SECONDS)
        .floor()
        .max(1.0) as u64
}

fn chunk_start(request: &AudioImportRequest, index: u64) -> Result<DateTime, ImportError> {
    let zone = solstone_core_journal_config::owner_zone(&request.journal_root);
    // A timestamp without an offset chooses the first occurrence of a repeated
    // local clock. Elapsed audio time then crosses DST in the owner's zone.
    let unreadable = || ImportError::AudioInputUnreadable {
        path: request.source_media.clone(),
        detail: "the import start time does not exist in your time zone".to_owned(),
    };
    let start = request
        .source_instant
        .map(|instant| instant.to_zoned_datetime(zone.clone()))
        .or_else(|| solstone_core_time::from_local(&zone, request.base_timestamp).earliest())
        .ok_or_else(unreadable)?;
    let elapsed = SignedDuration::from_secs((index * CHUNK_SECONDS as u64) as i64);
    Ok(start
        .checked_add(elapsed)
        .map_err(|_| unreadable())?
        .datetime())
}

/// Probe and plan generic audio without creating a segment or requesting a model.
pub fn preview(
    request: &AudioImportRequest,
) -> Result<solstone_core_import::size::ImportSize, ImportError> {
    let probe = native_source_probe(&request.source_media)
        .map_err(|error| probe_error(&request.source_media, error))?;
    preview_with_probe(request, probe)
}

fn probe_error(path: &Path, error: AudioProbeError) -> ImportError {
    match error {
        AudioProbeError::Unavailable { detail } => ImportError::AudioDurationUnavailable {
            path: path.to_path_buf(),
            detail,
        },
        AudioProbeError::InputUnreadable { detail } => ImportError::AudioInputUnreadable {
            path: path.to_path_buf(),
            detail,
        },
    }
}

/// Keep the media library's own log lines out of a command an owner typed.
/// Every failure it reports also comes back as an error the importer words
/// itself, so its lines only repeat that in the library's terms.
pub fn quiet_media_log() {
    ffmpeg::log::set_level(ffmpeg::log::Level::Quiet);
}

pub fn preview_with_probe(
    request: &AudioImportRequest,
    probe: AudioSourceProbe,
) -> Result<solstone_core_import::size::ImportSize, ImportError> {
    let duration = probe.duration_seconds;
    if !duration.is_finite() || duration < 0.0 {
        return Err(ImportError::AudioDurationUnavailable {
            path: request.source_media.clone(),
            detail: "duration probe returned a non-finite or negative value".to_owned(),
        });
    }
    let extension = request
        .source_media
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if probe.audio_codec.is_none() || chunk_extension(extension, probe.audio_codec).is_none() {
        return Err(ImportError::AudioInputUnreadable {
            path: request.source_media.clone(),
            detail: "no supported audio track to import".to_owned(),
        });
    }
    let mut recordings = BTreeSet::new();
    for index in 0..chunk_count(duration) {
        let start = chunk_start(request, index)?;
        let day = solstone_core_time::day_key(start.date());
        let remaining = duration - index as f64 * CHUNK_SECONDS;
        let length = if index + 1 == chunk_count(duration) {
            remaining
        } else {
            remaining.min(CHUNK_SECONDS)
        }
        .ceil()
        .max(1.0) as u64;
        let parent = request
            .journal_root
            .join("chronicle")
            .join(&day)
            .join(&request.stream);
        let mut found = None;
        for attempt in 0..COLLISION_FORWARD_PROBE_LIMIT {
            let Some((segment, _)) = segment_candidate(request, &parent, start, length, attempt)?
            else {
                continue;
            };
            let recording = solstone_core_import::size::Recording {
                day: day.clone(),
                stream: request.stream.clone(),
                segment,
            };
            if !recordings.contains(&recording) {
                found = Some(recording);
                break;
            }
        }
        let recording = found.ok_or_else(|| ImportError::AudioSegmentCollision {
            day,
            stream: request.stream.clone(),
            start: solstone_core_time::civil_display(start),
            attempts: COLLISION_FORWARD_PROBE_LIMIT,
        })?;
        recordings.insert(recording);
    }
    Ok(solstone_core_import::size::ImportSize {
        recordings,
        ..Default::default()
    })
}

fn segment_candidate(
    request: &AudioImportRequest,
    parent: &Path,
    true_start: DateTime,
    key_duration: u64,
    attempt: u32,
) -> Result<Option<(String, PathBuf)>, ImportError> {
    let candidate = true_start
        .checked_add(SignedDuration::from_secs(i64::from(attempt)))
        .ok()
        .filter(|candidate| candidate.date() == true_start.date());
    let Some(candidate) = candidate else {
        return Err(ImportError::AudioSegmentDayOverflow {
            day: solstone_core_time::day_key(true_start.date()),
            stream: request.stream.clone(),
            start: solstone_core_time::civil_display(true_start),
        });
    };
    let segment = format!("{}_{key_duration}", candidate.strftime("%H%M%S"));
    let path = parent.join(&segment);
    let occupied = solstone_core_journal_io::path_lexists(&path).map_err(|error| {
        ImportError::AudioSegmentDirectory {
            path: path.clone(),
            message: error.to_string(),
        }
    })?;
    let state = solstone_core_segment::owner_deletion_state(&path).map_err(|error| {
        ImportError::AudioSegmentDirectory {
            path: path.clone(),
            message: error.to_string(),
        }
    })?;
    // A key the owner removed is free again: what arrives is new data. Only
    // live content or a removal still in progress steps on to the next key.
    let free = match state {
        solstone_core_segment::OwnerDeletionState::Live => !occupied,
        solstone_core_segment::OwnerDeletionState::Deleted => true,
        solstone_core_segment::OwnerDeletionState::Staged
        | solstone_core_segment::OwnerDeletionState::Occupied => false,
    };
    Ok(free.then_some((segment, path)))
}

fn allocate_segment_directory(
    request: &AudioImportRequest,
    parent: &Path,
    true_start: DateTime,
    key_duration: u64,
) -> Result<(String, PathBuf, solstone_core_journal_io::JournalRoot, bool), ImportError> {
    for attempt in 0..COLLISION_FORWARD_PROBE_LIMIT {
        let Some((segment, path)) =
            segment_candidate(request, parent, true_start, key_duration, attempt)?
        else {
            continue;
        };
        // The removed segment's tombstone gives way before the write lock is
        // taken; its emptied folder stays and this chunk is written into it.
        let reclaimed =
            match solstone_core_segment::reclaim_for_arrival(&path).map_err(|error| {
                ImportError::AudioSegmentDirectory {
                    path: path.clone(),
                    message: error.to_string(),
                }
            })? {
                solstone_core_segment::Arrival::Free => false,
                solstone_core_segment::Arrival::Reclaimed => true,
                solstone_core_segment::Arrival::Live | solstone_core_segment::Arrival::Removing => {
                    continue;
                }
            };
        let _allocation = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &path,
            solstone_core_journal_io::LockOptions::default(),
        )
        .map_err(|error| ImportError::AudioSegmentDirectory {
            path: path.clone(),
            message: error.to_string(),
        })?;
        let created = if reclaimed {
            // Under the lock, the reclaimed folder is ours only while it is
            // still empty; anything written into it meanwhile steps us on.
            match empty_directory(&path) {
                Ok(true) => Ok(()),
                Ok(false) => continue,
                Err(error) => Err(error),
            }
        } else {
            fs::create_dir(&path)
        };
        match created {
            Ok(()) => {
                let admitted =
                    solstone_core_journal_io::JournalRoot::open(&path).map_err(|error| {
                        ImportError::AudioSegmentDirectory {
                            path: path.clone(),
                            message: error.to_string(),
                        }
                    })?;
                return Ok((segment, path, admitted, reclaimed));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(ImportError::AudioSegmentDirectory {
                    path,
                    message: error.to_string(),
                });
            }
        }
    }
    Err(ImportError::AudioSegmentCollision {
        day: request.day.clone(),
        stream: request.stream.clone(),
        start: true_start.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
        attempts: COLLISION_FORWARD_PROBE_LIMIT,
    })
}

/// Demuxers this call site reads; every other demuxer compiled into FFmpeg is refused.
pub(crate) const INPUT_FORMATS: &str = "flac,matroska,mov,mp3,ogg,wav";

/// Opens a local media file, restricted to [`INPUT_FORMATS`] and the `file` protocol.
pub(crate) fn open_input(path: &Path) -> Result<ffmpeg::format::context::Input, ffmpeg::Error> {
    let mut options = ffmpeg::Dictionary::new();
    options.set("protocol_whitelist", "file");
    options.set("format_whitelist", INPUT_FORMATS);
    ffmpeg::format::input_with_dictionary(path, options)
}

fn native_source_probe(path: &Path) -> Result<AudioSourceProbe, AudioProbeError> {
    ffmpeg::init().map_err(|error| AudioProbeError::Unavailable {
        detail: error.to_string(),
    })?;
    let input = open_input(path).map_err(|error| AudioProbeError::InputUnreadable {
        detail: error.to_string(),
    })?;
    let raw_duration = input.duration();
    if raw_duration == ffmpeg::ffi::AV_NOPTS_VALUE {
        return Err(AudioProbeError::Unavailable {
            detail: "container duration is unavailable".to_owned(),
        });
    }
    let audio_codec = input
        .streams()
        .best(ffmpeg::media::Type::Audio)
        .map(|stream| stream.parameters().id());
    Ok(AudioSourceProbe {
        duration_seconds: raw_duration as f64 / f64::from(ffmpeg::ffi::AV_TIME_BASE),
        audio_codec,
    })
}

#[cfg(feature = "native-remux-corpus")]
fn native_duration_probe(path: &Path) -> Result<f64, AudioProbeError> {
    native_source_probe(path).map(|probe| probe.duration_seconds)
}

fn native_remux_slice(
    source: &Path,
    output: &Path,
    start_seconds: f64,
    duration_seconds: f64,
) -> Result<(), AudioSliceError> {
    publish_audio_slice(
        source,
        output,
        start_seconds,
        duration_seconds,
        remux_slice_to_stage,
    )
}

fn publish_audio_slice(
    source: &Path,
    output: &Path,
    start_seconds: f64,
    duration_seconds: f64,
    remux: impl FnOnce(&Path, &Path, f64, f64) -> Result<(), AudioSliceError>,
) -> Result<(), AudioSliceError> {
    let failure = |error: std::io::Error| AudioSliceError::InputUnreadable {
        detail: error.to_string(),
    };
    let parent = output
        .parent()
        .ok_or_else(|| failure(std::io::Error::other("audio output has no parent")))?;
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [output.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(failure)?;
    let staging = tempfile::Builder::new()
        .prefix(".remux-stage-")
        .tempdir_in(parent)
        .map_err(failure)?;
    let staged_output = staging.path().join(output.file_name().unwrap_or_default());
    remux(source, &staged_output, start_seconds, duration_seconds)?;
    let _commit = claims.commit(parent).map_err(failure)?;
    if fs::symlink_metadata(output).is_ok() {
        return Err(failure(std::io::Error::other(
            "audio output appeared before publication",
        )));
    }
    solstone_core_journal_io::install_file(
        &staged_output,
        output,
        solstone_core_journal_io::AtomicWriteOptions::default(),
    )
    .map_err(|error| AudioSliceError::InputUnreadable {
        detail: error.to_string(),
    })
}

fn empty_directory(path: &Path) -> std::io::Result<bool> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Ok(false);
    }
    Ok(fs::read_dir(path)?.next().is_none())
}

/// Remove a chunk's segment after its slice failed. A folder reclaimed from an
/// earlier removal keeps standing, emptied, because a stream chain may name it.
fn remove_failed_audio_segment(
    segment: &Path,
    admitted: &solstone_core_journal_io::JournalRoot,
    keep_folder: bool,
) -> Result<(), std::io::Error> {
    remove_failed_audio_segment_with_options(
        segment,
        admitted,
        keep_folder,
        solstone_core_journal_io::LockOptions::default(),
    )
}

fn remove_failed_audio_segment_with_options(
    segment: &Path,
    admitted: &solstone_core_journal_io::JournalRoot,
    keep_folder: bool,
    lock_options: solstone_core_journal_io::LockOptions,
) -> Result<(), std::io::Error> {
    let claims =
        solstone_core_segment::output_attempt::OutputClaims::discover(segment, lock_options)?;
    let mutation = claims.into_directory_mutation(segment)?;
    mutation.revalidate()?;
    admitted
        .revalidate_canonical_binding()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    if !keep_folder {
        return fs::remove_dir_all(segment);
    }
    for entry in fs::read_dir(segment)? {
        let entry = entry?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.ends_with(".lock"))
        {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn remux_slice_to_stage(
    source: &Path,
    output: &Path,
    start_seconds: f64,
    duration_seconds: f64,
) -> Result<(), AudioSliceError> {
    ffmpeg::init().map_err(|error| AudioSliceError::InputUnreadable {
        detail: error.to_string(),
    })?;
    let mut input = open_input(source).map_err(|error| AudioSliceError::InputUnreadable {
        detail: error.to_string(),
    })?;
    let mut tracks = audio_tracks(&input);
    if tracks.is_empty() {
        return Err(AudioSliceError::NoAudioStream);
    }
    if !is_m4a(output) {
        tracks.truncate(1);
    }
    loop {
        match copy_tracks(&mut input, output, start_seconds, duration_seconds, &tracks) {
            Ok(()) => return Ok(()),
            Err((error, failed)) => {
                let Some(index) = incompatible_track(error, failed, tracks.len()) else {
                    return Err(AudioSliceError::Remux { error });
                };
                let dropped = tracks.remove(index);
                log::warn!("cannot mux track {dropped}: {error}, retrying without it");
                input = open_input(source).map_err(|error| AudioSliceError::InputUnreadable {
                    detail: error.to_string(),
                })?;
            }
        }
    }
}

fn incompatible_track(error: ffmpeg::Error, failed: Option<usize>, count: usize) -> Option<usize> {
    if count < 2
        || !matches!(
            error,
            ffmpeg::Error::InvalidData
                | ffmpeg::Error::Other {
                    errno: ffmpeg::error::EINVAL
                }
        )
    {
        return None;
    }
    failed
}

fn first_rejected<E>(
    count: usize,
    mut accepts: impl FnMut(usize) -> Result<bool, E>,
) -> Result<usize, E> {
    let (mut good, mut bad) = (0, count);
    while bad - good > 1 {
        let mid = good.midpoint(bad);
        if accepts(mid)? {
            good = mid;
        } else {
            bad = mid;
        }
    }
    Ok(good)
}

fn copy_tracks(
    input: &mut ffmpeg::format::context::Input,
    output: &Path,
    start_seconds: f64,
    duration_seconds: f64,
    tracks: &[usize],
) -> Result<(), (ffmpeg::Error, Option<usize>)> {
    let general = |error| (error, None);
    let seek_timestamp = (start_seconds * f64::from(ffmpeg::ffi::AV_TIME_BASE)) as i64;
    input.seek(seek_timestamp, ..).map_err(general)?;
    let cut_clock = is_m4a(output);
    let header = |selected: &[usize]| {
        let mut out = ffmpeg::format::output(output).map_err(general)?;
        for (index, &track) in selected.iter().enumerate() {
            let stream = input
                .stream(track)
                .ok_or_else(|| general(ffmpeg::Error::StreamNotFound))?;
            let mut audio = out
                .add_stream(ffmpeg::encoder::find(ffmpeg::codec::Id::None))
                .map_err(|e| (e, Some(index)))?;
            audio.set_parameters(stream.parameters());
        }
        out.write_header()
            .map_err(|e| (e, selected.len().checked_sub(1)))?;
        Ok(out)
    };
    let mut output_context = match header(tracks) {
        Ok(out) => out,
        Err((error, failed)) => {
            if incompatible_track(error, failed, tracks.len()).is_none() {
                return Err((error, failed));
            }
            // A header refusal doesn't identify the bad stream. Find the
            // first rejected prefix before discarding any later companion.
            let index = first_rejected(tracks.len(), |len| match header(&tracks[..len]) {
                Ok(_) => Ok(true),
                Err((e, track)) if incompatible_track(e, track, tracks.len()).is_some() => {
                    Ok(false)
                }
                Err(other) => Err(other),
            })?;
            return Err((error, Some(index)));
        }
    };
    let mut done = vec![false; tracks.len()];
    let mut wrote_packet = false;
    let mut single_origin = None;
    for (stream, mut packet) in input.packets() {
        let Some(output_index) = tracks.iter().position(|&i| i == stream.index()) else {
            continue;
        };
        let Some(timestamp) = packet.pts().or_else(|| packet.dts()) else {
            continue;
        };
        let input_time_base = stream.time_base();
        let base = f64::from(input_time_base);
        let packet_seconds = timestamp as f64 * base;
        if start_seconds > 0. && packet_seconds < start_seconds {
            continue;
        }
        if packet_seconds >= start_seconds + duration_seconds {
            done[output_index] = true;
            if done.iter().all(|ended| *ended) {
                break;
            }
            continue;
        }
        // Keep negative priming packets. All tracks in a mix share the cut
        // origin, even when only a late track has packets in this window.
        let origin_timestamp = if cut_clock {
            (start_seconds / base).round() as i64
        } else {
            *single_origin.get_or_insert(if start_seconds <= 0. {
                timestamp.max(0)
            } else {
                timestamp
            })
        };
        if let Some(pts) = packet.pts() {
            packet.set_pts(Some(pts.saturating_sub(origin_timestamp)));
        }
        if let Some(dts) = packet.dts() {
            packet.set_dts(Some(dts.saturating_sub(origin_timestamp)));
        }
        let output_time_base = output_context
            .stream(output_index)
            .expect("newly added output stream must remain present")
            .time_base();
        packet.rescale_ts(input_time_base, output_time_base);
        packet.set_position(-1);
        packet.set_stream(output_index);
        packet
            .write_interleaved(&mut output_context)
            .map_err(|error| (error, Some(output_index)))?;
        wrote_packet = true;
    }
    if !wrote_packet {
        return Err(general(ffmpeg::Error::InvalidData));
    }
    output_context.write_trailer().map_err(general)
}

/// Join an owned processing-wait future so a panic becomes `AudioProcessingWait`.
async fn join_owned_wait(
    wait: ProcessingWaitFn,
    request: AudioImportRequest,
    record_path: PathBuf,
    record: AudioImportRecord,
) -> Result<ProcessingWaitOutcome, ImportError> {
    match tokio::spawn(wait(request, record_path, record)).await {
        Ok(Ok(outcome)) => Ok(outcome),
        Ok(Err(error)) => Err(error),
        Err(join_error) => Err(ImportError::AudioProcessingWait {
            detail: join_error_detail(join_error),
        }),
    }
}

fn join_error_detail(error: tokio::task::JoinError) -> String {
    if error.is_cancelled() {
        return sanitize_os_bytes_for_terminal_bounded(b"audio processing wait was cancelled");
    }
    let payload = error.into_panic();
    if let Some(message) = payload.downcast_ref::<String>() {
        return sanitize_os_bytes_for_terminal_bounded(message.as_bytes());
    }
    if let Some(message) = payload.downcast_ref::<&str>() {
        return sanitize_os_bytes_for_terminal_bounded(message.as_bytes());
    }
    sanitize_os_bytes_for_terminal_bounded(b"task panicked")
}

/// Production processing wait. Boxes today's `wait_for_processing` body.
pub fn native_processing_wait(
    request: AudioImportRequest,
    record_path: PathBuf,
    mut record: AudioImportRecord,
) -> Pin<Box<dyn Future<Output = Result<ProcessingWaitOutcome, ImportError>> + Send>> {
    // Captured on the thread that built the future, which is the thread that
    // installed the guard. The spawned task checks this stop, not that thread's
    // local slot.
    let stop = solstone_core_import::installed_stop();
    Box::pin(async move { wait_for_processing(&request, &record_path, &mut record, stop).await })
}

async fn wait_for_processing(
    request: &AudioImportRequest,
    record_path: &Path,
    record: &mut AudioImportRecord,
    stop: Option<solstone_core_import::WorkStop>,
) -> Result<ProcessingWaitOutcome, ImportError> {
    let halted = || {
        stop.as_ref()
            .is_some_and(solstone_core_import::WorkStop::is_requested)
    };
    if halted() {
        return Ok(processing_outcome(record));
    }
    let mut connection = CallosumSocketConnection::new(
        request.journal_root.join("health/callosum.sock"),
        Map::new(),
    );
    connection.start();

    let mut last_progress = Instant::now();
    if reconcile_processing_from_disk(&request.journal_root, record) {
        if halted() {
            connection.stop().await;
            return Ok(processing_outcome(record));
        }
        last_progress = Instant::now();
        write_audio_record_at(record_path, record)?;
    }
    while record.created_segments.iter().any(is_pending) {
        if halted() {
            connection.stop().await;
            return Ok(processing_outcome(record));
        }
        let now = Instant::now();
        let deadline = last_progress + stall_window(request, record);
        if now >= deadline {
            break;
        }
        let remaining = deadline - now;
        let poll_timeout = request.poll_interval.min(remaining);
        if let Ok(Some(envelope)) = timeout(poll_timeout, connection.next_message()).await {
            let disk_progress = reconcile_processing_from_disk(&request.journal_root, record);
            let event_progress =
                apply_observed_event(record, &envelope.tract, &envelope.event, &envelope.extra);
            if disk_progress || event_progress {
                if halted() {
                    connection.stop().await;
                    return Ok(processing_outcome(record));
                }
                last_progress = Instant::now();
                write_audio_record_at(record_path, record)?;
            }
        }
        if reconcile_processing_from_disk(&request.journal_root, record) {
            if halted() {
                connection.stop().await;
                return Ok(processing_outcome(record));
            }
            last_progress = Instant::now();
            write_audio_record_at(record_path, record)?;
        }
    }
    connection.stop().await;
    if halted() {
        return Ok(processing_outcome(record));
    }
    if reconcile_processing_from_disk(&request.journal_root, record) {
        write_audio_record_at(record_path, record)?;
    }
    for segment in &mut record.created_segments {
        if segment.processing == AudioProcessingState::Pending {
            segment.processing = AudioProcessingState::Stalled;
        }
    }
    let processing = processing_outcome(record);
    record.wait = AudioWaitRecord::Finished {
        failed_segments: processing.failed_segments.clone(),
        stalled_segments: processing.stalled_segments.clone(),
    };
    write_audio_record_at(record_path, record)?;
    Ok(processing)
}

fn reconcile_processing_from_disk(journal_root: &Path, record: &mut AudioImportRecord) -> bool {
    let mut progressed = false;
    for segment in &mut record.created_segments {
        if !is_pending(segment) {
            continue;
        }
        // A recording whose language isn't offered yet waits in the journal, perhaps for months.
        // It is filed, so the import is done with it, as it is when it hands processing over.
        if recording_waits_for_a_change(journal_root, &segment.file_path) {
            segment.processing = AudioProcessingState::NotRequested;
            progressed = true;
            continue;
        }
        let Some(value) = read_processing_record(&segment.file_path) else {
            continue;
        };
        let input_size = fs::metadata(&segment.file_path)
            .map(|metadata| metadata.len())
            .unwrap_or_default();
        let state = if evaluate_terminal_proof(Some(&value), vocab::HANDLER_TRANSCRIBE, input_size)
            == TerminalProofOutcome::Held
        {
            Some(AudioProcessingState::Succeeded)
        } else if is_failure_exhausted(&value) {
            Some(AudioProcessingState::Failed)
        } else {
            None
        };
        if let Some(state) = state {
            segment.processing = state;
            progressed = true;
        }
    }
    progressed
}

fn read_processing_record(raw_file: &Path) -> Option<Value> {
    let sidecar = raw_file.with_extension("jsonl");
    let file = fs::File::open(sidecar).ok()?;
    let mut reader = BufReader::new(file);
    let mut row = Vec::new();
    loop {
        row.clear();
        let count = reader.read_until(b'\n', &mut row).ok()?;
        if count == 0 || row.len() > vocab::MAX_FIRST_ROW_BYTES {
            return None;
        }
        let line = std::str::from_utf8(&row).ok()?.trim();
        if !line.is_empty() {
            return serde_json::from_str::<Value>(line)
                .ok()
                .and_then(|value| value.get("_solstone_processing").cloned());
        }
    }
}

fn write_audio_record_at(path: &Path, record: &AudioImportRecord) -> Result<(), ImportError> {
    write_json(path, record, JsonWriteOptions::default()).map_err(|error| {
        ImportError::AudioRecordWrite {
            path: path.to_path_buf(),
            message: error.to_string(),
        }
    })
}

fn apply_observed_event(
    record: &mut AudioImportRecord,
    tract: &str,
    event: &str,
    fields: &Map<String, Value>,
) -> bool {
    if tract != "observe" || event != "observed" {
        return false;
    }
    let Some(key) = fields.get("segment").and_then(Value::as_str) else {
        return false;
    };
    // Sense held the segment (its backend was not ready, or there was too little free memory
    // to transcribe) and will take it up again: it is neither done nor failed yet.
    if fields.get("note").and_then(Value::as_str) == Some("handler_deferred") {
        return false;
    }
    let failed = fields.contains_key("error");
    let Some(segment) = record
        .created_segments
        .iter_mut()
        .find(|segment| segment.key == key && segment.processing == AudioProcessingState::Pending)
    else {
        return false;
    };
    segment.processing = if failed {
        AudioProcessingState::Failed
    } else {
        AudioProcessingState::Succeeded
    };
    true
}

/// How long the wait goes without a segment finishing before it calls the rest
/// stalled. A segment takes time in proportion to its audio, and a computer
/// without a GPU can transcribe slower than real time, so the window grows with
/// the longest segment still owed rather than staying fixed.
fn stall_window(request: &AudioImportRequest, record: &AudioImportRecord) -> Duration {
    let longest = record
        .created_segments
        .iter()
        .filter(|segment| is_pending(segment))
        .map(|segment| segment.duration_seconds)
        .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
        .fold(0.0_f64, f64::max);
    request.stall_timeout
        + Duration::try_from_secs_f64(longest * request.stall_audio_factor).unwrap_or_default()
}

fn is_pending(segment: &AudioImportRecordSegment) -> bool {
    segment.processing == AudioProcessingState::Pending
}

fn processing_outcome(record: &AudioImportRecord) -> ProcessingWaitOutcome {
    ProcessingWaitOutcome {
        requested: true,
        failed_segments: record
            .created_segments
            .iter()
            .filter(|segment| segment.processing == AudioProcessingState::Failed)
            .map(|segment| segment.key.clone())
            .collect(),
        stalled_segments: record
            .created_segments
            .iter()
            .filter(|segment| segment.processing == AudioProcessingState::Stalled)
            .map(|segment| segment.key.clone())
            .collect(),
    }
}

#[cfg(feature = "native-remux-corpus")]
#[doc(hidden)]
pub mod native_long_audio_remux_corpus {
    use std::collections::hash_map::DefaultHasher;
    use std::fs;
    use std::hash::{Hash, Hasher};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    const CHUNK_DURATION_SECONDS: f64 = 300.0;
    const MINIMUM_LONG_SOURCE_SECONDS: f64 = 600.0;
    const DURATION_TOLERANCE_SECONDS: f64 = 0.2;
    const MAX_PACKET_BYTES: usize = 64 * 1024;
    /// A damaged-source case that runs longer than this fails as a hang.
    const CASE_WALL_CLOCK: Duration = Duration::from_secs(60);
    /// The truncated cases keep this share of each fixture's bytes.
    const TRUNCATED_PERCENT: usize = 55;
    /// Bytes zeroed in the middle of a source for the mid-file corruption cases.
    const ZEROED_BLOCK_BYTES: usize = 64 * 1024;

    struct LongRemuxCase {
        name: &'static str,
        sha256: &'static str,
    }

    const LONG_REMUX_CASES: &[LongRemuxCase] = &[
        LongRemuxCase {
            name: "long-remux.m4a",
            sha256: "9fa32cc1abf18fd45df3baa262cfde34b19b3af06683fc94533ab96e54be7b03",
        },
        LongRemuxCase {
            name: "long-remux.mp3",
            sha256: "ef3d1abba9574662379855f6ca712b3da9e897e5e263da18884c9960ea98c5a8",
        },
        LongRemuxCase {
            name: "long-remux.opus",
            sha256: "af5ee11e2dbe9e27a5e2e6a0cd93278efb107ca6b2b04f5d5f37e9d7f3ec7029",
        },
        LongRemuxCase {
            name: "long-remux.wav",
            sha256: "344a3af761f706271f6d7b23105caa8758b089773762f36046c96b419636eef7",
        },
    ];

    #[derive(Debug, PartialEq, Eq)]
    struct CodecConfiguration {
        id: ffmpeg::codec::Id,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct PacketSummary {
        codec: CodecConfiguration,
        packet_count: u64,
        packet_bytes: u64,
        payload_hash: u64,
        max_packet_bytes: usize,
    }

    fn repository_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    fn fixture_path(name: &str) -> PathBuf {
        repository_root()
            .join("core/fixtures/long_audio_remux_corpus")
            .join(name)
    }

    fn codec_configuration(stream: &ffmpeg::format::stream::Stream<'_>) -> CodecConfiguration {
        let parameters = stream.parameters();
        CodecConfiguration {
            id: parameters.id(),
        }
    }

    fn packets_in_slice(path: &Path, start_seconds: f64, duration_seconds: f64) -> PacketSummary {
        let summary = packets_in_window(path, start_seconds, duration_seconds)
            .expect("seek long remux fixture");
        assert!(
            summary.packet_count > 0,
            "long remux slice carries audio packets"
        );
        summary
    }

    /// The audio packets a reader gets for one chunk window, with their PTS/DTS order checked.
    /// `None` when the source cannot seek to the window's start; an empty window has no packets.
    fn packets_in_window(
        path: &Path,
        start_seconds: f64,
        duration_seconds: f64,
    ) -> Option<PacketSummary> {
        ffmpeg::init().expect("initialize FFmpeg for long remux proof");
        let mut input = ffmpeg::format::input(path).expect("open long remux fixture");
        let stream = input
            .streams()
            .best(ffmpeg::media::Type::Audio)
            .expect("long remux fixture has audio");
        let input_index = stream.index();
        let input_time_base = stream.time_base();
        let codec = codec_configuration(&stream);
        let seek_timestamp = (start_seconds * f64::from(ffmpeg::ffi::AV_TIME_BASE)) as i64;
        input.seek(seek_timestamp, ..).ok()?;

        let end_seconds = start_seconds + duration_seconds;
        let mut payload_hasher = DefaultHasher::new();
        let mut packet_count = 0_u64;
        let mut packet_bytes = 0_u64;
        let mut max_packet_bytes = 0_usize;
        let mut last_pts = None;
        let mut last_dts = None;
        for (packet_stream, packet) in input.packets() {
            if packet_stream.index() != input_index {
                continue;
            }
            let Some(timestamp) = packet.pts().or_else(|| packet.dts()) else {
                continue;
            };
            let packet_seconds = timestamp as f64 * f64::from(input_time_base);
            // The first chunk owns every packet before its end, including those before zero.
            if start_seconds > 0.0 && packet_seconds < start_seconds {
                continue;
            }
            if packet_seconds >= end_seconds {
                break;
            }
            if let Some(pts) = packet.pts() {
                assert!(
                    last_pts.is_none_or(|last| pts >= last),
                    "non-monotonic packet PTS"
                );
                last_pts = Some(pts);
            }
            if let Some(dts) = packet.dts() {
                assert!(
                    last_dts.is_none_or(|last| dts >= last),
                    "non-monotonic packet DTS"
                );
                last_dts = Some(dts);
            }
            let payload = packet.data().unwrap_or_default();
            payload.hash(&mut payload_hasher);
            packet_count += 1;
            packet_bytes += payload.len() as u64;
            max_packet_bytes = max_packet_bytes.max(payload.len());
        }
        Some(PacketSummary {
            codec,
            packet_count,
            packet_bytes,
            payload_hash: payload_hasher.finish(),
            max_packet_bytes,
        })
    }

    pub fn run() {
        for case in LONG_REMUX_CASES {
            let source = fixture_path(case.name);
            assert_eq!(
                solstone_core_import::hash_source(&source)
                    .expect("hash long remux fixture")
                    .into_inner(),
                case.sha256,
                "fixture digest changed: {}",
                source.display()
            );
            let source_duration =
                native_duration_probe(&source).expect("read long remux source duration");
            assert!(
                source_duration > MINIMUM_LONG_SOURCE_SECONDS,
                "{} is not a longer-than-ten-minute source",
                source.display()
            );

            let temporary = tempfile::tempdir().expect("create long remux temporary directory");
            let corrupt = temporary.path().join(format!("corrupt-{}", case.name));
            fs::write(&corrupt, b"not a media container").expect("write corrupt source");
            assert!(matches!(
                native_remux_slice(&corrupt, &temporary.path().join(case.name), 0.0, 1.0),
                Err(AudioSliceError::InputUnreadable { .. })
            ));

            for (chunk_index, start_seconds) in [0.0, 300.0, 600.0].into_iter().enumerate() {
                let expected_duration =
                    (source_duration - start_seconds).clamp(0.0, CHUNK_DURATION_SECONDS);
                let expected = packets_in_slice(&source, start_seconds, expected_duration);
                let output = temporary
                    .path()
                    .join(format!("{chunk_index}-{}", case.name));
                native_remux_slice(&source, &output, start_seconds, expected_duration)
                    .expect("packet-preserving native remux succeeds");
                let actual = packets_in_slice(&output, 0.0, f64::INFINITY);
                assert_eq!(actual.codec, expected.codec, "codec configuration changes");
                assert_eq!(
                    actual.packet_count, expected.packet_count,
                    "packet count changes"
                );
                assert_eq!(
                    actual.packet_bytes, expected.packet_bytes,
                    "packet bytes change"
                );
                assert_eq!(
                    actual.payload_hash, expected.payload_hash,
                    "packet payload changes"
                );
                assert!(
                    actual.max_packet_bytes <= MAX_PACKET_BYTES,
                    "a remux packet exceeded the bounded packet budget"
                );
                let output_duration =
                    native_duration_probe(&output).expect("read packet-preserving remux duration");
                assert!(
                    (output_duration - expected_duration).abs() <= DURATION_TOLERANCE_SECONDS,
                    "remux duration {output_duration} differs from expected {expected_duration} for {}",
                    output.display()
                );
            }
        }
    }

    /// What an opened decoder reads from a stream's parameters. Opening it parses the codec's
    /// extradata (AAC takes rate and layout from its AudioSpecificConfig, Opus from its
    /// OpusHead), so a remux that dropped or altered extradata changes this.
    #[derive(Debug, PartialEq, Eq)]
    struct DecoderConfiguration {
        id: ffmpeg::codec::Id,
        rate: u32,
        channels: u16,
        format: ffmpeg::format::Sample,
        block_align: usize,
    }

    fn decoder_configuration(path: &Path) -> DecoderConfiguration {
        ffmpeg::init().expect("initialize FFmpeg for long remux proof");
        let input = ffmpeg::format::input(path).expect("open remux file");
        let stream = input
            .streams()
            .best(ffmpeg::media::Type::Audio)
            .expect("remux file has audio");
        let decoder = ffmpeg::codec::context::Context::from_parameters(stream.parameters())
            .expect("read stream parameters")
            .decoder()
            .audio()
            .expect("open the stream's audio decoder");
        DecoderConfiguration {
            id: decoder.id(),
            rate: decoder.rate(),
            channels: decoder.channels(),
            format: decoder.format(),
            block_align: decoder.align(),
        }
    }

    /// Runs one case off-thread so a hang fails here instead of at the leg timeout.
    fn within_wall_clock<T: Send + 'static>(
        label: String,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> T {
        let (sender, receiver) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let _ = sender.send(work());
        });
        match receiver.recv_timeout(CASE_WALL_CLOCK) {
            Ok(value) => value,
            Err(mpsc::RecvTimeoutError::Disconnected) => match worker.join() {
                Err(panic) => std::panic::resume_unwind(panic),
                Ok(()) => panic!("{label}: case ended without a result"),
            },
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("{label}: still running after {CASE_WALL_CLOCK:?}")
            }
        }
    }

    fn source_extension(name: &str) -> &str {
        name.rsplit_once('.').map_or("", |(_, extension)| extension)
    }

    /// The chunks the import cuts from a source whose container reports this duration.
    fn chunk_windows(source_duration: f64) -> Vec<(usize, f64, f64)> {
        (0_usize..)
            .map(|index| (index, index as f64 * CHUNK_DURATION_SECONDS))
            .take_while(|(index, start)| *index == 0 || *start < source_duration)
            .map(|(index, start)| {
                let duration = (source_duration - start).clamp(0.0, CHUNK_DURATION_SECONDS);
                (index, start, duration)
            })
            .collect()
    }

    fn remux_chunk(
        source: &Path,
        output: &Path,
        start_seconds: f64,
        duration_seconds: f64,
    ) -> Result<(), AudioSliceError> {
        let (source, output) = (source.to_owned(), output.to_owned());
        within_wall_clock(format!("remux {}", source.display()), move || {
            native_remux_slice(&source, &output, start_seconds, duration_seconds)
        })
    }

    /// Codec configuration survives the remux, outputs carry the container the import names
    /// them with, and damaged sources fail or yield only what they hold, within a bound.
    pub fn run_configuration_and_damage() {
        for case in LONG_REMUX_CASES {
            let source = fixture_path(case.name);
            assert_eq!(
                solstone_core_import::hash_source(&source)
                    .expect("hash long remux fixture")
                    .into_inner(),
                case.sha256,
                "fixture digest changed: {}",
                source.display()
            );
            let extension = source_extension(case.name);
            let source_codec = decoder_configuration(&source);
            let output_extension = chunk_extension(extension, Some(source_codec.id))
                .expect("the import names a container for this source");
            let temporary = tempfile::tempdir().expect("create damaged remux temporary directory");

            let source_duration =
                native_duration_probe(&source).expect("read long remux source duration");
            for (chunk_index, start_seconds, duration_seconds) in chunk_windows(source_duration) {
                let output = temporary
                    .path()
                    .join(format!("config-{chunk_index}.{output_extension}"));
                remux_chunk(&source, &output, start_seconds, duration_seconds)
                    .expect("packet-preserving native remux succeeds");
                assert!(
                    unread_tail(&source, &output, 0, start_seconds, duration_seconds).is_none(),
                    "a whole {} is said to miss part of chunk {chunk_index}",
                    case.name
                );
                assert_eq!(
                    decoder_configuration(&output),
                    source_codec,
                    "codec configuration changes in {}",
                    output.display()
                );
            }

            let bytes = fs::read(&source).expect("read long remux fixture");
            let truncated = temporary.path().join(format!("truncated.{extension}"));
            fs::write(&truncated, &bytes[..bytes.len() * TRUNCATED_PERCENT / 100])
                .expect("write truncated source");
            check_truncated_source(case.name, &truncated, &temporary, &output_extension);

            if matches!(extension, "mp3" | "opus") {
                let mut damaged = bytes.clone();
                let middle = damaged.len() / 2;
                damaged[middle..middle + ZEROED_BLOCK_BYTES].fill(0);
                let corrupt = temporary.path().join(format!("zeroed.{extension}"));
                fs::write(&corrupt, damaged).expect("write mid-file corrupted source");
                check_mid_file_corruption(&corrupt, &temporary, &output_extension);
            }
        }
    }

    /// A byte prefix: a container whose index sits past the cut is unreadable; otherwise every
    /// chunk window with packets left is remuxed packet-identically, and a window the prefix no
    /// longer reaches fails rather than publishing an empty chunk.
    fn check_truncated_source(
        name: &str,
        truncated: &Path,
        temporary: &tempfile::TempDir,
        output_extension: &str,
    ) {
        let Ok(source_duration) = native_duration_probe(truncated) else {
            let output = temporary
                .path()
                .join(format!("truncated-unreadable.{output_extension}"));
            assert!(
                matches!(
                    remux_chunk(truncated, &output, 0.0, CHUNK_DURATION_SECONDS),
                    Err(AudioSliceError::InputUnreadable { .. })
                ),
                "an unreadable truncated {name} is refused as unreadable"
            );
            return;
        };
        assert_ne!(
            source_extension(name),
            "m4a",
            "a truncated m4a keeps its index at the tail and must be unreadable"
        );
        for (chunk_index, start_seconds, duration_seconds) in chunk_windows(source_duration) {
            let expected = packets_in_window(truncated, start_seconds, duration_seconds)
                .filter(|summary| summary.packet_count > 0);
            let output = temporary
                .path()
                .join(format!("truncated-{chunk_index}.{output_extension}"));
            let result = remux_chunk(truncated, &output, start_seconds, duration_seconds);
            match expected {
                Some(expected) => {
                    result.unwrap_or_else(|error| {
                        panic!(
                            "truncated {name} chunk {chunk_index} has packets but failed: {}",
                            error.detail()
                        )
                    });
                    let actual = packets_in_slice(&output, 0.0, f64::INFINITY);
                    assert_eq!(
                        actual, expected,
                        "truncated {name} chunk {chunk_index} changes packets"
                    );
                }
                None => assert!(
                    result.is_err(),
                    "truncated {name} chunk {chunk_index} has no packets left but was published"
                ),
            }
        }
    }

    /// A zeroed block mid-file: each chunk either fails or publishes a readable file whose
    /// packets keep their order. No panic and no hang; how much audio a damaged chunk loses
    /// is not pinned here.
    fn check_mid_file_corruption(
        corrupt: &Path,
        temporary: &tempfile::TempDir,
        output_extension: &str,
    ) {
        let source_duration =
            native_duration_probe(corrupt).expect("a mid-file corruption keeps the header");
        for (chunk_index, start_seconds, duration_seconds) in chunk_windows(source_duration) {
            let output = temporary
                .path()
                .join(format!("zeroed-{chunk_index}.{output_extension}"));
            if remux_chunk(corrupt, &output, start_seconds, duration_seconds).is_ok() {
                packets_in_window(&output, 0.0, f64::INFINITY)
                    .expect("a published damaged chunk is readable");
            }
        }
    }
}

#[cfg(test)]
mod publication_tests {
    use super::*;

    #[cfg(feature = "full-tests")]
    #[test]
    fn raw_remux_publication_keeps_attempt_outside_segment_and_refuses_stale_or_deleted_parent() {
        for mutation in ["unchanged", "deleted", "replaced"] {
            let root = tempfile::tempdir().unwrap();
            let segment = root.path().join("segment");
            fs::create_dir(&segment).unwrap();
            let output = segment.join("imported_audio.flac");
            let result =
                publish_audio_slice(Path::new("unused"), &output, 0.0, 1.0, |_, staged, _, _| {
                    let options = solstone_core_journal_io::LockOptions {
                        timeout: Duration::ZERO,
                        ..Default::default()
                    };
                    assert!(
                        solstone_core_journal_io::hold_lock(
                            output.with_extension("jsonl"),
                            options
                        )
                        .is_err()
                    );
                    assert!(solstone_core_journal_io::hold_lock(&segment, options).is_ok());
                    fs::write(staged, b"synthetic remux").unwrap();
                    match mutation {
                        "deleted" => fs::write(segment.join("tombstone.json"), b"{}").unwrap(),
                        "replaced" => {
                            let renamed = fs::rename(&segment, root.path().join("previous"));
                            #[cfg(windows)]
                            if let Err(error) = &renamed {
                                // Windows protects the live admitted directory from replacement.
                                assert!(matches!(error.raw_os_error(), Some(5 | 32)), "{error}");
                                assert!(segment.is_dir());
                                assert!(!root.path().join("previous").exists());
                                assert!(!output.exists());
                                return Err(AudioSliceError::InputUnreadable {
                                    detail: "fixture namespace replacement was refused".into(),
                                });
                            }
                            renamed.unwrap();
                            fs::create_dir(&segment).unwrap();
                        }
                        _ => (),
                    }
                    Ok(())
                });
            if mutation == "unchanged" {
                result.unwrap();
                assert_eq!(fs::read(output).unwrap(), b"synthetic remux");
            } else {
                assert!(result.is_err(), "{mutation}");
                assert!(!output.exists(), "{mutation}");
            }
        }
    }

    #[test]
    fn failed_slice_cleanup_preserves_owner_deletion_and_reused_directories() {
        for mutation in ["unchanged", "deleted", "replaced"] {
            let root = tempfile::tempdir().unwrap();
            let segment = root.path().join("segment");
            fs::create_dir(&segment).unwrap();
            let admitted = solstone_core_journal_io::JournalRoot::open(&segment).unwrap();
            match mutation {
                "deleted" => fs::write(segment.join("tombstone.json"), b"{}").unwrap(),
                "replaced" => {
                    fs::rename(&segment, root.path().join("previous")).unwrap();
                    fs::create_dir(&segment).unwrap();
                    fs::write(segment.join("owner.txt"), b"keep").unwrap();
                }
                _ => (),
            }
            let result = remove_failed_audio_segment(&segment, &admitted, false);
            if mutation == "unchanged" {
                result.unwrap();
                assert!(!segment.exists());
            } else {
                assert!(result.is_err());
                assert!(segment.exists());
            }
        }
    }

    /// A FLAC keeps its whole length in its header when it's cut off, and in each part made
    /// from it. A video's sound can start after its picture or end before it, and then nothing
    /// is missing.
    #[test]
    fn a_cut_recording_says_where_it_stops_and_a_shorter_soundtrack_says_nothing() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/missing_audio");
        for (name, missing) in [
            ("cut.flac", true),
            ("short-sound.mov", false),
            ("late-sound.mov", false),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let installed = import_embedded_audio_sync(AudioImportRequest {
                source_instant: None,
                source_media: fixtures.join(name),
                journal_root: journal.path().to_owned(),
                day: "20260811".to_owned(),
                base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00")
                    .unwrap(),
                import_id: "20260811_120000".to_owned(),
                stream: "import.audio".to_owned(),
                facet: None,
                setting: None,
                wait_for_processing: false,
                stall_timeout: Duration::from_secs(600),
                stall_audio_factor: 0.0,
                poll_interval: Duration::from_secs(1),
            })
            .unwrap()
            .unwrap();
            let gaps = &installed.dropped;
            if !missing {
                assert!(gaps.is_empty(), "{name}: {gaps:?}");
                continue;
            }
            // The part it stops in, and the last one.
            assert_eq!(gaps.len(), 2, "{name}: {gaps:?}");
            assert!(
                (325.0..340.0).contains(&gaps[0].start_offset_seconds),
                "{name}: {gaps:?}"
            );
            for (gap, end) in gaps.iter().zip([600.0, 605.0]) {
                let ends = gap.start_offset_seconds + gap.duration_seconds;
                assert!((ends - end).abs() < 0.5, "{name}: {gaps:?}");
            }
        }
        // Parts with no sound of their own, before it starts and after it ends, and one that
        // holds some of it.
        let part = |start_offset_seconds, duration_seconds| DroppedAudioChunk {
            index: 0,
            start_offset_seconds,
            duration_seconds,
            reason: String::new(),
        };
        for (name, parts, kept) in [
            (
                "late-sound.mov",
                vec![part(0.0, 4.0), part(0.0, 15.0)],
                (4.872, 15.0),
            ),
            (
                "short-sound.mov",
                vec![part(10.0, 1.8), part(5.0, 25.0)],
                (5.0, 10.0),
            ),
        ] {
            let mut parts = parts;
            keep_within_sound(&fixtures.join(name), &mut parts);
            assert_eq!(parts.len(), 1, "{name}: {parts:?}");
            let start = parts[0].start_offset_seconds;
            let end = start + parts[0].duration_seconds;
            assert!(
                (start - kept.0).abs() < 0.1 && (end - kept.1).abs() < 0.1,
                "{name}: {parts:?}"
            );
        }
    }

    fn recording(root: &Path, start: &str) -> AudioImportRequest {
        AudioImportRequest {
            source_instant: None,
            source_media: root.join("source.m4a"),
            journal_root: root.join("journal"),
            day: "20260811".to_owned(),
            base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", start).unwrap(),
            import_id: "20260811_120000".to_owned(),
            stream: "import.audio".to_owned(),
            facet: None,
            setting: None,
            wait_for_processing: false,
            stall_timeout: Duration::from_secs(600),
            stall_audio_factor: 0.0,
            poll_interval: Duration::from_secs(1),
        }
    }

    fn sound(
        duration_seconds: f64,
        audio_codec: Option<ffmpeg::codec::Id>,
    ) -> impl FnMut(&Path) -> Result<AudioSourceProbe, AudioProbeError> {
        move |_: &Path| {
            Ok(AudioSourceProbe {
                duration_seconds,
                audio_codec,
            })
        }
    }

    /// Import a file by itself, not inside a larger import, and read back its record.
    async fn on_its_own(
        request: &AudioImportRequest,
        probe: impl FnMut(&Path) -> Result<AudioSourceProbe, AudioProbeError>,
        slice: impl FnMut(&Path, &Path, f64, f64) -> Result<(), AudioSliceError>,
    ) -> (
        Result<AudioImportOutcome, ImportError>,
        Option<AudioImportRecord>,
    ) {
        let seams = AudioImportSeams {
            probe,
            slice,
            emit_observing: |_: &ObservingSegment| {},
            wait: native_processing_wait,
        };
        let outcome = import_audio_with_seams(request.clone(), seams).await;
        let record = read_audio_import_record(&request.journal_root, &request.import_id);
        (outcome, record.ok().flatten())
    }

    const AAC: Option<ffmpeg::codec::Id> = Some(ffmpeg::codec::Id::AAC);

    fn unreadable_part() -> AudioSliceError {
        AudioSliceError::Remux {
            error: ffmpeg::Error::InvalidData,
        }
    }

    /// Fifteen minutes from 23:55, with the part from midnight unreadable.
    #[tokio::test]
    async fn a_chunk_keeps_its_own_day_and_place_past_midnight_and_a_missing_part() {
        let slice = |_: &Path, output: &Path, start: f64, _: f64| {
            if start == 300.0 {
                return Err(unreadable_part());
            }
            fs::write(output, b"audio").unwrap();
            Ok(())
        };
        let made = [("20260811", "235500_300"), ("20260812", "000500_300")];

        let temp = tempfile::tempdir().unwrap();
        let request = recording(temp.path(), "2026-08-11T23:55:00");
        let install = import_embedded_audio_with_seams(request, sound(900.0, AAC), slice)
            .unwrap()
            .unwrap();
        let created: Vec<_> = install
            .created
            .iter()
            .map(|part| (part.day.as_str(), part.segment.as_str()))
            .collect();
        assert_eq!(created, made);
        assert!(install.touched_days.iter().eq(["20260811", "20260812"]));

        let temp = tempfile::tempdir().unwrap();
        let request = recording(temp.path(), "2026-08-11T23:55:00");
        let (outcome, record) = on_its_own(&request, sound(900.0, AAC), slice).await;
        assert!(matches!(outcome, Ok(AudioImportOutcome::Partial(_))));
        let places: Vec<_> = record
            .as_ref()
            .unwrap()
            .created_segments
            .iter()
            .map(|part| {
                (
                    (part.day.as_str(), part.key.as_str()),
                    part.chunk_index,
                    part.start_offset_seconds,
                    part.start_timestamp.as_str(),
                )
            })
            .collect();
        assert_eq!(
            places,
            [
                (made[0], 0, 0.0, "2026-08-11T23:55:00"),
                (made[1], 2, 600.0, "2026-08-12T00:05:00"),
            ]
        );
    }

    /// Deleting the import takes only what its record names, so a chunk whose receipt failed and
    /// that can't be removed is named beside the one before it.
    #[cfg(all(unix, feature = "full-tests"))]
    #[tokio::test]
    async fn a_failed_receipt_names_every_chunk_that_stays_behind() {
        let held = std::cell::RefCell::new(Vec::new());
        let slice = |_: &Path, output: &Path, start: f64, _: f64| {
            fs::write(output, b"audio").unwrap();
            if start == 300.0 {
                let segment = output.parent().unwrap();
                fs::write(segment.join("imported-audio-custody.json"), b"{}").unwrap();
                for held_segment in [&segment.with_file_name("120000_300"), segment] {
                    held.borrow_mut().push(
                        solstone_core_segment::output_attempt::SegmentMutation::acquire(
                            held_segment,
                            solstone_core_journal_io::LockOptions::default(),
                        )
                        .unwrap(),
                    );
                }
            }
            Ok(())
        };

        let temp = tempfile::tempdir().unwrap();
        let request = recording(temp.path(), "2026-08-11T12:00:00");
        let stopped = import_embedded_audio_with_seams(request, sound(600.0, AAC), slice);
        let Err(ImportError::AudioSegmentDirectory { message, .. }) = stopped else {
            panic!("{stopped:?}");
        };
        for left in ["120000_300", "120500_300"] {
            assert!(message.contains(left), "{message}");
        }

        let temp = tempfile::tempdir().unwrap();
        let mut request = recording(temp.path(), "2026-08-11T12:00:00");
        request.wait_for_processing = true;
        let (outcome, record) = on_its_own(&request, sound(600.0, AAC), slice).await;
        assert!(matches!(
            outcome,
            Err(ImportError::AudioSegmentDirectory { .. })
        ));
        let left: Vec<_> = record
            .as_ref()
            .unwrap()
            .created_segments
            .iter()
            .map(|part| (part.key.as_str(), &part.processing))
            .collect();
        assert_eq!(
            left,
            [
                ("120000_300", &AudioProcessingState::Pending),
                ("120500_300", &AudioProcessingState::NotRequested),
            ]
        );
        let things = solstone_core_import::import_trash::import_things(
            &request.journal_root,
            &request.import_id,
        )
        .unwrap();
        assert_eq!(things.segments.len(), 2, "{:?}", things.segments);
    }

    /// The clip's sound starts after its picture. A record of a failed import keeps the whole
    /// range it tried, and losing that record is the error when there is nothing else to report.
    #[tokio::test]
    async fn a_recording_with_no_readable_part_fails_and_its_record_keeps_the_range() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/missing_audio/late-sound.mov");
        let slice = |_: &Path, _: &Path, _: f64, _: f64| Err(unreadable_part());
        let clip = |root: &Path| AudioImportRequest {
            source_media: source.clone(),
            ..recording(root, "2026-08-11T12:00:00")
        };

        let temp = tempfile::tempdir().unwrap();
        let stopped = import_embedded_audio_with_seams(clip(temp.path()), sound(15.0, AAC), slice);
        assert!(matches!(
            stopped,
            Err(ImportError::NoAudioSegmentsCreated { .. })
        ));

        let temp = tempfile::tempdir().unwrap();
        let (outcome, record) = on_its_own(&clip(temp.path()), sound(15.0, AAC), slice).await;
        assert!(matches!(
            outcome,
            Err(ImportError::NoAudioSegmentsCreated { .. })
        ));
        let record = record.unwrap();
        assert_eq!(record.abort.unwrap().chunk_index, None);
        let [part] = &record.dropped_chunks[..] else {
            panic!("{:?}", record.dropped_chunks);
        };
        assert_eq!(
            (part.start_offset_seconds, part.duration_seconds),
            (0.0, 15.0)
        );

        let temp = tempfile::tempdir().unwrap();
        let request = clip(temp.path());
        fs::create_dir_all(&request.journal_root).unwrap();
        fs::write(request.journal_root.join("imports"), b"not a folder").unwrap();
        let (outcome, _) = on_its_own(&request, sound(15.0, AAC), slice).await;
        assert!(matches!(outcome, Err(ImportError::PathResolution { .. })));
    }

    /// A clip with no sound is nothing to a larger import, whatever its length says, and a
    /// failure for a file brought in by itself.
    #[tokio::test]
    async fn a_recording_with_no_track_is_skipped_inside_an_import_and_fails_on_its_own() {
        let slice = |_: &Path, _: &Path, _: f64, _: f64| Err(AudioSliceError::NoAudioStream);

        let temp = tempfile::tempdir().unwrap();
        let request = recording(temp.path(), "2026-08-11T12:00:00");
        let skipped = import_embedded_audio_with_seams(request, sound(f64::NAN, None), slice);
        assert!(matches!(skipped, Ok(None)), "{skipped:?}");
        assert!(!temp.path().join("journal").exists());

        let request = recording(temp.path(), "2026-08-11T12:00:00");
        let (outcome, record) = on_its_own(&request, sound(600.0, None), slice).await;
        assert!(matches!(
            outcome,
            Err(ImportError::AudioSliceRejected { chunk_index: 0, .. })
        ));
        let record = record.unwrap();
        assert_eq!(record.abort.unwrap().chunk_index, Some(0));
        assert!(record.created_segments.is_empty());
        let segment = "journal/chronicle/20260811/import.audio/120000_300";
        assert!(!temp.path().join(segment).exists());
    }

    #[test]
    fn embedded_audio_mid_loop_abort_rolls_back_prior_chunks_and_surfaces_cleanup_notes() {
        let temp = tempfile::tempdir().unwrap();
        let make_req = |id: &str| AudioImportRequest {
            source_instant: None,
            source_media: temp.path().join("source.m4a"),
            journal_root: temp.path().join("journal"),
            day: "20260811".to_owned(),
            base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
            import_id: id.to_owned(),
            stream: "import.audio".to_owned(),
            facet: None,
            setting: None,
            wait_for_processing: false,
            stall_timeout: Duration::from_secs(600),
            stall_audio_factor: 0.0,
            poll_interval: Duration::from_secs(1),
        };
        let parent = temp
            .path()
            .join("journal")
            .join("chronicle")
            .join("20260811")
            .join("import.audio");

        // 1. Mid-loop !work_continues() rolls back chunk 0 cleanly; retry uses exact canonical keys.
        // Chunk 0 succeeds (including custody publication), chunk 1 triggers a tolerated drop and
        // requests stop so chunk 2 hits the top-of-loop `!work_continues()` check cleanly on all platforms.
        let stop = solstone_core_import::WorkStop::new();
        {
            let _guard = solstone_core_import::WorkStopGuard::install(&stop);
            let stop_for_slice = stop.clone();
            let err = import_embedded_audio_with_seams(
                make_req("20260811_120001"),
                |_| {
                    Ok(AudioSourceProbe {
                        duration_seconds: 900.0,
                        audio_codec: Some(ffmpeg::codec::Id::AAC),
                    })
                },
                move |_, output, start, _| {
                    let chunk = (start / 300.0) as u64;
                    match chunk {
                        0 => {
                            fs::write(output, b"audio").unwrap();
                            Ok(())
                        }
                        1 => {
                            stop_for_slice.request();
                            Err(AudioSliceError::Remux {
                                error: ffmpeg::Error::InvalidData,
                            })
                        }
                        _ => unreachable!("chunk 2 must stop before slice"),
                    }
                },
            )
            .unwrap_err();
            assert!(matches!(
                err,
                ImportError::AudioSliceRejected {
                    chunk_index: 2,
                    ref detail,
                    ..
                } if detail == "import stopped"
            ));
        }
        assert!(
            !parent.join("120000_300").exists(),
            "chunk 0 must be rolled back on embedded !work_continues() stop"
        );

        // Retry with no stop uses the exact canonical keys without +1s collisions.
        let install = import_embedded_audio_with_seams(
            make_req("20260811_120002"),
            |_| {
                Ok(AudioSourceProbe {
                    duration_seconds: 600.0,
                    audio_codec: Some(ffmpeg::codec::Id::AAC),
                })
            },
            |_, output, _, _| {
                fs::write(output, b"audio").unwrap();
                Ok(())
            },
        )
        .unwrap()
        .unwrap();
        let keys: Vec<&str> = install.created.iter().map(|s| s.segment.as_str()).collect();
        assert_eq!(keys, vec!["120000_300", "120500_300"]);

        // 2. Non-tolerated slice failure with a held lock on chunk 0 surfaces the rollback note.
        let locked_temp = tempfile::tempdir().unwrap();
        let locked_req = AudioImportRequest {
            source_instant: None,
            source_media: locked_temp.path().join("source.m4a"),
            journal_root: locked_temp.path().join("journal"),
            day: "20260811".to_owned(),
            base_timestamp: DateTime::strptime("%Y-%m-%dT%H:%M:%S", "2026-08-11T12:00:00").unwrap(),
            import_id: "20260811_120003".to_owned(),
            stream: "import.audio".to_owned(),
            facet: None,
            setting: None,
            wait_for_processing: false,
            stall_timeout: Duration::from_secs(600),
            stall_audio_factor: 0.0,
            poll_interval: Duration::from_secs(1),
        };
        let locked_chunk0 = locked_req
            .journal_root
            .join("chronicle")
            .join("20260811")
            .join("import.audio")
            .join("120000_300");
        let mut held_lock = None;
        let err = import_embedded_audio_with_seams(
            locked_req,
            |_| {
                Ok(AudioSourceProbe {
                    duration_seconds: 600.0,
                    audio_codec: Some(ffmpeg::codec::Id::AAC),
                })
            },
            |_, output, start, _| {
                if start == 0.0 {
                    fs::write(output, b"audio").unwrap();
                    Ok(())
                } else {
                    held_lock = Some(
                        solstone_core_segment::output_attempt::SegmentMutation::acquire(
                            &locked_chunk0,
                            solstone_core_journal_io::LockOptions::default(),
                        )
                        .unwrap(),
                    );
                    Err(AudioSliceError::Remux {
                        error: ffmpeg::Error::Other {
                            errno: ffmpeg::error::EACCES,
                        },
                    })
                }
            },
        )
        .unwrap_err();
        drop(held_lock);
        assert!(
            err.to_string().contains("rollback left"),
            "embedded abort error must surface rollback failure note: {err}"
        );
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod staggered_tests {
    use super::*;
    use solstone_core_observe_audio::{
        UnitDecoder, decode_clip_wav_from_file, decode_f32_mono, playback_mix_wav,
    };

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(name)
    }

    #[test]
    fn retry_only_for_incompatible_streams() {
        let mut tracks = [true, false, true].to_vec();
        let index = first_rejected(tracks.len(), |n| {
            Ok::<_, ()>(tracks[..n].iter().all(|x| *x))
        })
        .unwrap();
        tracks.remove(index);
        assert_eq!(tracks, [true, true]);
        use ffmpeg::Error;
        assert_eq!(incompatible_track(Error::InvalidData, Some(0), 2), Some(0));
        assert_eq!(incompatible_track(Error::InvalidData, Some(0), 1), None);
        assert_eq!(incompatible_track(Error::InvalidData, None, 2), None);
        assert_eq!(
            incompatible_track(
                Error::Other {
                    errno: ffmpeg::error::EIO
                },
                Some(1),
                2
            ),
            None
        );
    }

    #[test]
    fn gaps_and_broken_companions_do_not_end_a_clip_early() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("test.m4a");
        let clip =
            |start| decode_clip_wav_from_file(fs::File::open(&path).unwrap(), start, 3000, None);
        let source = fs::read(fixture("staggered.m4a")).unwrap();
        let mut bytes = source.clone();
        // Extend the empty edit on the second track to fifteen seconds.
        let edit = bytes.windows(4).rposition(|w| w == b"elst").unwrap() + 12;
        bytes[edit..edit + 4].copy_from_slice(&15000u32.to_be_bytes());
        fs::write(&path, &bytes).unwrap();
        for start in [0, 4000, 11000] {
            let gap = clip(start).unwrap().unwrap();
            assert_eq!(gap.duration_ms, 3000);
            assert!(gap.has_more);
            assert!(gap.total_duration_ms.unwrap() >= 18000);
            assert!(gap.wav[44..].iter().all(|x| *x == 0));
        }
        assert!(
            clip(15000).unwrap().unwrap().wav[44..]
                .iter()
                .any(|x| *x != 0)
        );
        let mut bytes = source;
        for index in 0..2 {
            let codec = bytes.windows(4).position(|w| w == b"mp4a").unwrap();
            // Remove both the codec tag and its elementary stream descriptor.
            bytes[codec..codec + 4].copy_from_slice(b"xxxx");
            let descriptor = bytes.windows(4).position(|w| w == b"esds").unwrap();
            bytes[descriptor..descriptor + 4].copy_from_slice(b"free");
            fs::write(&path, &bytes).unwrap();
            if index == 0 {
                assert!(
                    decode_f32_mono(&path)
                        .unwrap()
                        .iter()
                        .any(|x| x.abs() > 0.01)
                );
                assert!(clip(0).unwrap().unwrap().wav[44..].iter().any(|x| *x != 0));
            } else {
                assert!(decode_f32_mono(&path).is_err());
                assert!(clip(0).is_err());
            }
        }
    }

    #[test]
    fn staggered_tracks_survive_the_cut_and_mix_on_one_clock() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.M4A");
        fs::copy(fixture("staggered.m4a"), &source).unwrap();
        let output = root.path().join("part.M4A");
        native_remux_slice(&source, &output, 0., 3.).unwrap();
        let late = root.path().join("late.m4a");
        native_remux_slice(&source, &late, 3., 1.).unwrap();
        assert!(written_seconds(&output).unwrap() > 2.9);
        assert!(written_seconds(&late).unwrap() > 0.9);
        for path in [&source, &output] {
            let pcm = decode_f32_mono(path).unwrap();
            assert!(pcm[..12000].iter().all(|x| x.abs() < 0.001));
            assert!(pcm[18000..24000].iter().any(|x| x.abs() > 0.01));
            let mut reader = UnitDecoder::open(path).unwrap();
            let mut samples = Vec::new();
            while let Some(batch) = reader.pull(1800).unwrap() {
                samples.extend(batch);
            }
            assert_eq!(samples.len(), pcm.len());
            assert!(samples == pcm);
            assert!(playback_mix_wav(path).unwrap().is_some());
            let clip = decode_clip_wav_from_file(fs::File::open(path).unwrap(), 0, 2000, None)
                .unwrap()
                .unwrap();
            assert!(clip.wav[44..24044].iter().all(|x| *x == 0));
            assert!(clip.wav[36044..].iter().any(|x| *x != 0));
        }
    }
}

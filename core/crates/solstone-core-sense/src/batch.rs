// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Historical-day scanning and dispatch for `journal sense --day`.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};
use solstone_core_callosum::{CallosumEnvelope, CallosumSocketConnection};
use solstone_core_journal_io::{
    DEFAULT_STREAM, PathOrDay, Segment, SegmentIdentityError, bump_stream_marker,
    check_record_identities, iter_segments, sync_dir,
};
use solstone_core_processing_record::{
    MediaKind, media_kind, read_processing_record_header, should_reenter_analysis_output,
};
use thiserror::Error;

#[cfg(test)]
use crate::config::resolve_concurrency;
use crate::config::{read_config_in, resolve_concurrency_in};
use crate::dispatch::{
    BatchMarkerPolicy, Outbound, SenseDispatcher, SenseExecutor, SenseJobResult,
};

/// Existing output classes that can be deleted before a batch reprocess.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReprocessKind {
    Screen,
    Audio,
    Image,
    All,
}

impl ReprocessKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Screen => "screen",
            Self::Audio => "audio",
            Self::Image => "image",
            Self::All => "all",
        }
    }
}

/// Parsed owner-facing inputs for a finite historical-day run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchRequest {
    pub day: String,
    pub jobs: i64,
    pub reprocess: Option<ReprocessKind>,
    pub segment: Option<String>,
    pub stream: Option<String>,
    pub dry_run: bool,
    pub verbose: bool,
    pub debug: bool,
}

/// A source file found by a batch scan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchWork {
    pub path: PathBuf,
    pub handler: &'static str,
    pub stream: String,
    pub segment: String,
}

#[derive(Debug, Error)]
pub enum BatchError {
    #[error(transparent)]
    Paths(#[from] solstone_core_journal_io::PathError),
    #[error("could not scan {path}: {source}")]
    Scan {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("could not delete {path}: {source}")]
    Delete {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("reprocess removed {path}, but could not durably mark day {day} dirty: {detail}")]
    PostDelete {
        path: PathBuf,
        day: String,
        detail: String,
    },
    #[error("batch callosum runtime unavailable")]
    Runtime,
    #[error("sense batch timed out after {timeout:?}")]
    TimedOut { timeout: Duration },
    #[error("Sense worker did not stop cleanly")]
    WorkerJoin,
    #[error("sense batch lease error: {0}")]
    Lease(#[from] solstone_core_journal_io::LeaseError),
    #[error("sense batch lease for day {day} is held by another process")]
    LeaseContended { day: String },
    #[error("{failed} failed of {ran} ran")]
    Failed { failed: usize, ran: usize },
    #[error("sense batch refused: {0}")]
    Identity(#[from] SegmentIdentityError),
    #[error("sense batch refused: {}", .0.render(solstone_core_cli_copy::ENGLISH))]
    Refusal(solstone_core_cli_copy::Diagnostic),
    #[error("sense batch refused: {reason}")]
    Unrepresentable { reason: String },
}

impl BatchError {
    pub fn render(&self, locale: &str) -> String {
        let refused = |reason: &str| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.refused",
                [("reason", &(reason))],
            )
        };
        match self {
            Self::Paths(error) => {
                solstone_core_journal_io::cli_diagnostics::path_detail(locale, error)
            }
            Self::Unrepresentable { reason } => refused(reason),
            Self::Refusal(diagnostic) => refused(&diagnostic.render(locale)),
            Self::Identity(error) => {
                refused(&solstone_core_journal_io::cli_diagnostics::segment_identity(locale, error))
            }
            Self::Scan { path, source } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.scan",
                [("path", &(path.display())), ("error", &(source))],
            ),
            Self::Delete { path, source } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.delete",
                [("path", &(path.display())), ("error", &(source))],
            ),
            Self::PostDelete { path, day, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.deleted.dirty",
                [
                    ("path", &(path.display())),
                    ("day", &(day)),
                    ("detail", &(detail)),
                ],
            ),
            Self::Runtime => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.sense.error.runtime",
                &[],
            ),
            Self::TimedOut { timeout } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.timeout",
                [("duration", &(format!("{timeout:?}")))],
            ),
            Self::WorkerJoin => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.sense.error.join",
                &[],
            ),
            Self::Lease(error) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.lease",
                [("error", &(error))],
            ),
            Self::LeaseContended { day } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.held",
                [("day", &(day))],
            ),
            Self::Failed { failed, ran } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.sense.error.failed",
                [("failed", &(failed)), ("ran", &(ran))],
            ),
        }
    }
}

fn selected_segments<'a>(
    segments: &'a [Segment],
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
) -> Vec<&'a Segment> {
    segments
        .iter()
        .filter(|segment| stream_filter.is_none_or(|value| segment.stream().matches(value)))
        .filter(|segment| segment_filter.is_none_or(|value| segment.key() == value))
        .collect()
}

/// Run one finite historical-day batch.
pub fn run_batch(journal: &Path, request: &BatchRequest) -> Result<(), BatchError> {
    run_batch_with_environment(
        journal,
        request,
        &solstone_core_system::process::ChildLaunchContext::default(),
    )
}

/// Run one finite historical-day batch with scoped native-child environment.
pub fn run_batch_with_environment(
    journal: &Path,
    request: &BatchRequest,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), BatchError> {
    run_batch_with_environment_and_timeout(journal, request, child_environment, None)
}

/// Run one finite historical-day batch with scoped native-child environment
/// and an optional aggregate deadline. A timeout stops the dispatcher and
/// reaps its managed child processes before returning [`BatchError::TimedOut`].
pub fn run_batch_with_environment_and_timeout(
    journal: &Path,
    request: &BatchRequest,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Option<Duration>,
) -> Result<(), BatchError> {
    run_batch_in(
        None,
        journal,
        request,
        child_environment,
        timeout,
        BatchMarkerPolicy::AdvanceStream,
    )
}

/// Run Sense as one phase enclosed by a whole-day lifecycle. The enclosing
/// finalizer owns the single stream/daily marker transition for that attempt.
pub fn run_batch_for_whole_day_with_environment_and_timeout(
    journal: &Path,
    request: &BatchRequest,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Option<Duration>,
) -> Result<(), BatchError> {
    run_batch_in(
        None,
        journal,
        request,
        child_environment,
        timeout,
        BatchMarkerPolicy::EnclosedWholeDay,
    )
}

pub fn run_batch_in(
    terminal_locale: Option<&str>,
    journal: &Path,
    request: &BatchRequest,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Option<Duration>,
    marker_policy: BatchMarkerPolicy,
) -> Result<(), BatchError> {
    let deadline = timeout.map(BatchDeadline::new);
    check_deadline(deadline)?;
    let day_dir = journal.join("chronicle").join(&request.day);
    if !day_dir.exists() {
        println!(
            "{}",
            solstone_core_cli_copy::display_for(
                terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.think.sense.day.missing",
                [("path", &(day_dir.display()))]
            )
        );
        return Ok(());
    }

    let _lease = match crate::lease::acquire_sense_day_lease(journal, &request.day)? {
        Some(lease) => lease,
        None => match marker_policy {
            BatchMarkerPolicy::EnclosedWholeDay => {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::display_for(
                        terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
                        "journal.cli.think.sense.lease.skip",
                        [("day", &request.day)]
                    )
                );
                return Ok(());
            }
            BatchMarkerPolicy::AdvanceStream => {
                return Err(BatchError::LeaseContended {
                    day: request.day.clone(),
                });
            }
        },
    };

    let listed = iter_segments(journal, PathOrDay::Directory(&day_dir))?;
    check_record_identities(selected_segments(
        &listed,
        request.segment.as_deref(),
        request.stream.as_deref(),
    ))?;
    check_deadline(deadline)?;

    let locale = terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    if let Some(reprocess) = request.reprocess {
        let DeletedOutputs {
            deleted,
            kept_voice_only,
            kept_while_voice_only_on,
        } = delete_outputs_counted_in(
            terminal_locale,
            journal,
            &day_dir,
            reprocess,
            request.segment.as_deref(),
            request.stream.as_deref(),
            request.dry_run,
        )?;
        check_deadline(deadline)?;
        if kept_voice_only > 0 {
            let count = kept_voice_only.to_string();
            println!(
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.sense.reprocess.kept.voice.only",
                    &[
                        (
                            "quantity",
                            solstone_core_cli_copy::Value::Cardinal(
                                i64::try_from(kept_voice_only).unwrap_or(i64::MAX),
                            ),
                        ),
                        ("count", solstone_core_cli_copy::Value::String(&count)),
                    ],
                )
            );
        }
        if kept_while_voice_only_on > 0 {
            let count = kept_while_voice_only_on.to_string();
            println!(
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.sense.reprocess.kept.before.voice.only",
                    &[
                        (
                            "quantity",
                            solstone_core_cli_copy::Value::Cardinal(
                                i64::try_from(kept_while_voice_only_on).unwrap_or(i64::MAX),
                            ),
                        ),
                        ("count", solstone_core_cli_copy::Value::String(&count)),
                    ],
                )
            );
        }
        if request.dry_run {
            if deleted.is_empty() {
                println!(
                    "{}",
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.sense.reprocess.dry.empty",
                        &[],
                    )
                );
            } else {
                let count = deleted.len().to_string();
                println!(
                    "{}",
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.sense.reprocess.dry.would.delete",
                        &[
                            (
                                "quantity",
                                solstone_core_cli_copy::Value::Cardinal(
                                    i64::try_from(deleted.len()).unwrap_or(i64::MAX),
                                ),
                            ),
                            ("count", solstone_core_cli_copy::Value::String(&count)),
                        ],
                    )
                );
                for path in deleted {
                    println!("  {}", journal_relative_path(journal, &path));
                }
            }
            return Ok(());
        }
        let count = deleted.len().to_string();
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.sense.reprocess.deleted.count",
                &[
                    (
                        "quantity",
                        solstone_core_cli_copy::Value::Cardinal(
                            i64::try_from(deleted.len()).unwrap_or(i64::MAX),
                        ),
                    ),
                    ("count", solstone_core_cli_copy::Value::String(&count)),
                ],
            )
        );
    }

    let modality = match request.reprocess {
        Some(ReprocessKind::Audio) => Some(ReprocessKind::Audio),
        Some(ReprocessKind::Screen) => Some(ReprocessKind::Screen),
        Some(ReprocessKind::Image) => Some(ReprocessKind::Image),
        Some(ReprocessKind::All) | None => None,
    };
    if request.dry_run {
        let work = scan_unprocessed(
            journal,
            &day_dir,
            request.segment.as_deref(),
            request.stream.as_deref(),
            modality,
        )?;
        check_deadline(deadline)?;
        print_dry_run(terminal_locale, journal, &work);
        return Ok(());
    }

    let message = match request.segment.as_deref() {
        Some(segment) => solstone_core_cli_copy::render_for(
            terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
            "journal.cli.think.sense.processing.segment",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(if terminal_locale.is_some() {
                        request.jobs
                    } else {
                        0
                    }),
                ),
                (
                    "day",
                    solstone_core_cli_copy::Value::String(&(request.day).to_string()),
                ),
                ("segment", solstone_core_cli_copy::Value::String(segment)),
                (
                    "jobs",
                    solstone_core_cli_copy::Value::String(&(request.jobs).to_string()),
                ),
            ],
        ),
        None => solstone_core_cli_copy::render_for(
            terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
            "journal.cli.think.sense.processing.day",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(if terminal_locale.is_some() {
                        request.jobs
                    } else {
                        0
                    }),
                ),
                (
                    "day",
                    solstone_core_cli_copy::Value::String(&(request.day).to_string()),
                ),
                (
                    "jobs",
                    solstone_core_cli_copy::Value::String(&(request.jobs).to_string()),
                ),
            ],
        ),
    };
    println!("{message}");
    process_day_with_environment(
        terminal_locale,
        journal,
        request,
        modality,
        child_environment,
        deadline,
        marker_policy,
    )
}

/// Install the finite-run signal path without changing the event service's
/// graceful shutdown handler. SIGTERM follows the shell-visible 128+15 rule.
pub fn install_batch_signal_handlers() {
    #[cfg(unix)]
    {
        let _ = std::thread::Builder::new()
            .name("sense-batch-signals".into())
            .spawn(|| {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                runtime.block_on(async {
                    let Ok(mut terminate) =
                        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    else {
                        return;
                    };
                    tokio::select! {
                        _ = terminate.recv() => std::process::exit(143),
                        _ = tokio::signal::ctrl_c() => std::process::exit(130),
                    }
                });
            });
    }
}

/// Scan a day for matching source files whose sidecar does not prove completion.
pub fn scan_unprocessed(
    journal: &Path,
    day_dir: &Path,
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
    modality_filter: Option<ReprocessKind>,
) -> Result<Vec<BatchWork>, BatchError> {
    scan_with_executor(
        journal,
        day_dir,
        segment_filter,
        stream_filter,
        modality_filter,
        None,
    )
}

fn scan_with_executor(
    journal: &Path,
    day_dir: &Path,
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
    modality_filter: Option<ReprocessKind>,
    executor: Option<&dyn SenseExecutor>,
) -> Result<Vec<BatchWork>, BatchError> {
    let mut work = Vec::new();
    for segment in iter_segments(journal, PathOrDay::Directory(day_dir))? {
        if stream_filter.is_some_and(|value| !segment.stream().matches(value)) {
            continue;
        }
        if segment_filter.is_some_and(|value| value != segment.key()) {
            continue;
        }
        let identity = segment.record_identity()?;
        if identity.stream == "photos"
            && matches!(
                modality_filter,
                None | Some(ReprocessKind::All | ReprocessKind::Image)
            )
            && solstone_core_segment::photo_observation::library_photo_is_pending(segment.path())
        {
            // A crash in cleanup may already have removed the pixels. The
            // manifest still obligates the handler to finish the disposition.
            work.push(BatchWork {
                path: segment
                    .path()
                    .join(solstone_core_format::content::LIBRARY_PHOTO_RAW),
                handler: "depict",
                stream: identity.stream.to_owned(),
                segment: identity.key.to_owned(),
            });
        }
        if solstone_core_format::content::segment_items::attachment_stream(identity.stream)
            && matches!(
                modality_filter,
                None | Some(ReprocessKind::All | ReprocessKind::Image)
            )
        {
            let pending = solstone_core_format::content::segment_items::pending_raw_attachments(
                segment.path(),
            );
            // Explicit batch repair includes `waiting` files so newly configured engines
            // or newly installed local readers pick up parked email attachments.
            for item in pending
                .unread
                .into_iter()
                .chain(pending.waiting)
                .chain(pending.needs_cleanup)
                .filter(|item| executor.is_none_or(|host| host.admit_attachment(item)))
            {
                if modality_filter == Some(ReprocessKind::Image)
                    && !matches!(
                        item.path
                            .extension()
                            .and_then(|e| e.to_str())
                            .map(str::to_ascii_lowercase)
                            .as_deref(),
                        Some("jpg" | "jpeg" | "png" | "webp" | "gif")
                    )
                {
                    continue;
                }
                work.push(BatchWork {
                    path: item.path,
                    handler: "depict",
                    stream: identity.stream.to_owned(),
                    segment: identity.key.to_owned(),
                });
            }
        }
        let followers = solstone_core_segment::glow::load(segment.path())
            .map(|g| g.followers())
            .unwrap_or_default();
        let entries = fs::read_dir(segment.path()).map_err(|source| BatchError::Scan {
            path: segment.path().to_path_buf(),
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| BatchError::Scan {
                path: segment.path().to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if !entry
                .file_type()
                .map_err(|source| BatchError::Scan {
                    path: path.clone(),
                    source,
                })?
                .is_file()
            {
                continue;
            }
            if crate::registry::is_library_photo_raw(&path)
                || crate::registry::is_email_attachment_raw(&path)
            {
                continue;
            }
            if path
                .file_name()
                .and_then(|v| v.to_str())
                .is_some_and(|n| followers.contains(n))
            {
                continue;
            }
            let Some(handler) = handler_for_path(&path) else {
                continue;
            };
            if !matches_modality(&path, modality_filter) {
                continue;
            }
            let output = solstone_core_segment::glow::output(&path);
            if modality_filter == Some(ReprocessKind::Image) {
                if output.exists() {
                    continue;
                }
            } else if output.exists()
                && !should_reenter_analysis_output(
                    read_processing_record_header(&output).as_ref(),
                    &output,
                    handler,
                )
            {
                continue;
            }
            if handler == "depict"
                && (identity.stream.starts_with("import.")
                    || identity.stream == "photos"
                    || segment
                        .path()
                        .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
                        .is_file())
            {
                continue;
            }
            work.push(BatchWork {
                path,
                handler,
                stream: identity.stream.to_owned(),
                segment: identity.key.to_owned(),
            });
        }
    }
    work.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(work)
}

/// Delete selected JSONL outputs, or list them when `dry_run` is true.
pub fn delete_outputs(
    journal: &Path,
    day_dir: &Path,
    reprocess: ReprocessKind,
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
    dry_run: bool,
) -> Result<Vec<PathBuf>, BatchError> {
    delete_outputs_counted(
        journal,
        day_dir,
        reprocess,
        segment_filter,
        stream_filter,
        dry_run,
    )
    .map(|outcome| outcome.deleted)
}

/// What a reprocess deletion did.
#[derive(Debug, Default)]
pub struct DeletedOutputs {
    pub deleted: Vec<PathBuf>,
    /// Voice-only outputs left in place: a voice-only result is final and is never reprocessed.
    pub kept_voice_only: usize,
    /// Transcripts made without voice-only filtering, left in place while it is on: reprocessing
    /// them now would filter them and delete their originals.
    pub kept_while_voice_only_on: usize,
}

/// A finished transcript made without voice-only filtering.
fn is_unfiltered_transcript(path: &Path) -> bool {
    use solstone_core_processing_record::vocab;
    match solstone_core_processing_record::read_processing_record_header(path) {
        Some(record) => {
            record.get("handler").and_then(Value::as_str) == Some(vocab::HANDLER_TRANSCRIBE)
                && matches!(
                    record.get("state").and_then(Value::as_str),
                    Some(vocab::STATE_ANALYZED | vocab::STATE_EMPTY)
                )
                && !solstone_core_processing_record::owner_voice_filtered(&record)
        }
        None => solstone_core_processing_record::jsonl_has_row_with_key(
            path,
            vocab::AUDIO_TRANSCRIPT_ROW_KEY,
        ),
    }
}

fn owner_voice_only_on(journal: &Path) -> bool {
    solstone_core_journal_config::read_journal_config(journal)
        .ok()
        .and_then(|config| config.config)
        .and_then(|config| config.get("transcribe").cloned())
        .and_then(|transcribe| transcribe.get("owner_voice_only").cloned())
        == Some(Value::Bool(true))
}

/// A voice-only output (success or failure) is never deleted for reprocessing.
fn is_voice_only_output(path: &Path) -> bool {
    solstone_core_processing_record::read_processing_record_header(path)
        .as_ref()
        .is_some_and(solstone_core_processing_record::owner_voice_filtered)
}

/// [`delete_outputs`], also counting the voice-only outputs it left in place.
pub fn delete_outputs_counted(
    journal: &Path,
    day_dir: &Path,
    reprocess: ReprocessKind,
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
    dry_run: bool,
) -> Result<DeletedOutputs, BatchError> {
    delete_outputs_counted_in(
        None,
        journal,
        day_dir,
        reprocess,
        segment_filter,
        stream_filter,
        dry_run,
    )
}

/// [`delete_outputs_counted`], rendering progress lines in `terminal_locale`.
pub fn delete_outputs_counted_in(
    terminal_locale: Option<&str>,
    journal: &Path,
    day_dir: &Path,
    reprocess: ReprocessKind,
    segment_filter: Option<&str>,
    stream_filter: Option<&str>,
    dry_run: bool,
) -> Result<DeletedOutputs, BatchError> {
    let locale = terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let mut outcome = DeletedOutputs::default();
    if !day_dir.exists() {
        return Ok(outcome);
    }
    let voice_only_on = owner_voice_only_on(journal);
    let listed = iter_segments(journal, PathOrDay::Directory(day_dir))?;
    check_record_identities(selected_segments(&listed, segment_filter, stream_filter))?;
    for segment in listed {
        if stream_filter.is_some_and(|value| !segment.stream().matches(value)) {
            continue;
        }
        if segment_filter.is_some_and(|value| value != segment.key()) {
            continue;
        }
        let admitted =
            solstone_core_journal_io::JournalRoot::open(segment.path()).map_err(|error| {
                BatchError::Scan {
                    path: segment.path().to_path_buf(),
                    source: std::io::Error::other(error.to_string()),
                }
            })?;
        for entry in fs::read_dir(segment.path()).map_err(|source| BatchError::Scan {
            path: segment.path().to_path_buf(),
            source,
        })? {
            let entry = entry.map_err(|source| BatchError::Scan {
                path: segment.path().to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if !entry
                .file_type()
                .map_err(|source| BatchError::Scan {
                    path: path.clone(),
                    source,
                })?
                .is_file()
                || path.extension().and_then(|value| value.to_str()) != Some("jsonl")
            {
                continue;
            }
            let selected = match reprocess {
                // This branch deliberately does not lowercase the output stem or
                // source extension. It proves source correspondence by exact name.
                ReprocessKind::All => has_exact_media_source(segment.path(), &path),
                // These branches deliberately lowercase only the JSONL stem.
                ReprocessKind::Screen => screen_output_name(&path),
                ReprocessKind::Audio => audio_output_name(&path),
                ReprocessKind::Image => false,
            };
            if !selected {
                continue;
            }
            if is_voice_only_output(&path) {
                outcome.kept_voice_only += 1;
                continue;
            }
            if voice_only_on && is_unfiltered_transcript(&path) {
                outcome.kept_while_voice_only_on += 1;
                continue;
            }
            if dry_run {
                outcome.deleted.push(path.clone());
            } else {
                let failure = |source| BatchError::Delete {
                    path: path.clone(),
                    source,
                };
                let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
                    [path.clone()],
                    solstone_core_journal_io::LockOptions::default(),
                )
                .map_err(failure)?;
                let _commit = claims.commit(segment.path()).map_err(failure)?;
                admitted
                    .revalidate_canonical_binding()
                    .map_err(|error| failure(std::io::Error::other(error.to_string())))?;
                if !fs::symlink_metadata(&path)
                    .map_err(failure)?
                    .file_type()
                    .is_file()
                    || (matches!(reprocess, ReprocessKind::All)
                        && !has_exact_media_source(segment.path(), &path))
                {
                    return Err(failure(std::io::Error::other(
                        "reprocess selection changed before deletion",
                    )));
                }
                // Re-read under the claim: a voice-only result published after selection
                // is final too.
                if is_voice_only_output(&path) {
                    outcome.kept_voice_only += 1;
                    continue;
                }
                // A journal rel is `/`-separated on every platform; the native
                // spelling carries backslashes on Windows, which `sync_dir` refuses.
                let parent = path
                    .parent()
                    .and_then(|parent| parent.strip_prefix(journal).ok())
                    .and_then(|parent| {
                        parent
                            .components()
                            .map(|component| component.as_os_str().to_str())
                            .collect::<Option<Vec<_>>>()
                    })
                    .map(|components| components.join("/"))
                    .ok_or_else(|| BatchError::Unrepresentable {
                        reason: format!(
                            "reprocess output parent is not journal-relative UTF-8: {}",
                            path.display()
                        ),
                    })?;
                let day = day_dir
                    .file_name()
                    .and_then(|value| value.to_str())
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| BatchError::Unrepresentable {
                        reason: format!(
                            "reprocess day directory has no UTF-8 day key: {}",
                            day_dir.display()
                        ),
                    })?
                    .to_owned();
                fs::remove_file(&path).map_err(|source| BatchError::Delete {
                    path: path.clone(),
                    source,
                })?;
                outcome.deleted.push(path.clone());
                // The unlink and its dirty transition precede every later
                // fallible scan/deadline/dispatcher step. A failed marker is
                // terminal, but cannot pretend the already-removed output was
                // restored.
                let sync = sync_dir(journal, &parent).map_err(|error| error.to_string());
                let marker = bump_stream_marker(journal, &day).map_err(|error| error.to_string());
                if sync.is_err() || marker.is_err() {
                    let mut details = Vec::new();
                    if let Err(error) = sync {
                        details.push(format!("output directory sync failed: {error}"));
                    }
                    if let Err(error) = marker {
                        details.push(format!("stream marker write failed: {error}"));
                    }
                    return Err(BatchError::PostDelete {
                        path,
                        day,
                        detail: details.join("; "),
                    });
                }
                println!(
                    "{}",
                    solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.think.sense.reprocess.deleted.file",
                        [("path", &path.display())],
                    )
                );
            }
        }
    }
    outcome.deleted.sort();
    Ok(outcome)
}

/// Dispatch a scanned day through the native handler worker/process path.
pub fn process_day(
    journal: &Path,
    request: &BatchRequest,
    modality_filter: Option<ReprocessKind>,
) -> Result<(), BatchError> {
    process_day_with_environment(
        None,
        journal,
        request,
        modality_filter,
        &solstone_core_system::process::ChildLaunchContext::default(),
        None,
        BatchMarkerPolicy::AdvanceStream,
    )
}

fn process_day_with_environment(
    terminal_locale: Option<&str>,
    journal: &Path,
    request: &BatchRequest,
    modality_filter: Option<ReprocessKind>,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    deadline: Option<BatchDeadline>,
    marker_policy: BatchMarkerPolicy,
) -> Result<(), BatchError> {
    process_day_with_dispatcher(
        terminal_locale,
        journal,
        request,
        modality_filter,
        |outbound, describe_workers| {
            SenseDispatcher::new_batch_with_environment(
                terminal_locale,
                journal.to_path_buf(),
                request.verbose,
                request.debug,
                outbound,
                describe_workers,
                child_environment.clone(),
                marker_policy,
            )
        },
        deadline,
    )
}

#[cfg(feature = "test-stubs")]
/// Dispatch a batch through the built fixture handler while preserving the
/// production callosum lifecycle.
pub fn process_day_with_fixture_program(
    journal: &Path,
    request: &BatchRequest,
    modality_filter: Option<ReprocessKind>,
    program: PathBuf,
) -> Result<(), BatchError> {
    process_day_with_fixture_program_and_timeout(journal, request, modality_filter, program, None)
}

#[cfg(feature = "test-stubs")]
/// Dispatch a fixture-backed batch with an optional aggregate deadline.
pub fn process_day_with_fixture_program_and_timeout(
    journal: &Path,
    request: &BatchRequest,
    modality_filter: Option<ReprocessKind>,
    program: PathBuf,
    timeout: Option<Duration>,
) -> Result<(), BatchError> {
    let deadline = timeout.map(BatchDeadline::new);
    process_day_with_dispatcher(
        None,
        journal,
        request,
        modality_filter,
        |outbound, describe_workers| {
            SenseDispatcher::new_batch_with_fixture_program(
                journal.to_path_buf(),
                request.verbose,
                request.debug,
                outbound,
                describe_workers,
                program,
                BatchMarkerPolicy::AdvanceStream,
            )
        },
        deadline,
    )
}

fn process_day_with_dispatcher<F>(
    terminal_locale: Option<&str>,
    journal: &Path,
    request: &BatchRequest,
    modality_filter: Option<ReprocessKind>,
    make_dispatcher: F,
    deadline: Option<BatchDeadline>,
) -> Result<(), BatchError>
where
    F: FnOnce(mpsc::Sender<Outbound>, usize) -> SenseDispatcher,
{
    check_deadline(deadline)?;
    let day_dir = journal.join("chronicle").join(&request.day);
    let work = scan_unprocessed(
        journal,
        &day_dir,
        request.segment.as_deref(),
        request.stream.as_deref(),
        modality_filter,
    )?;
    process_work_with_dispatcher(
        terminal_locale,
        journal,
        request,
        work,
        make_dispatcher,
        deadline,
    )
}

fn process_work_with_dispatcher<F>(
    terminal_locale: Option<&str>,
    journal: &Path,
    request: &BatchRequest,
    work: Vec<BatchWork>,
    make_dispatcher: F,
    deadline: Option<BatchDeadline>,
) -> Result<(), BatchError>
where
    F: FnOnce(mpsc::Sender<Outbound>, usize) -> SenseDispatcher,
{
    check_deadline(deadline)?;
    if work.is_empty() {
        println!(
            "{}",
            solstone_core_cli_copy::display_for(
                terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.think.sense.nothing",
                [(
                    "path",
                    &(journal.join("chronicle").join(&request.day).display())
                )]
            )
        );
        return Ok(());
    }
    print_processing_summary(terminal_locale, &work);

    let locale = terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let config = read_config_in(locale, journal);
    let describe_workers = batch_describe_workers(locale, &config, request.jobs);

    let (outbound, receiver) = mpsc::channel::<Outbound>();
    let dispatcher = Arc::new(make_dispatcher(outbound, describe_workers));
    let messages = group_by_segment(&work)
        .into_iter()
        .map(|(stream, segment, files)| {
            let mut extra = Map::from_iter([
                ("day".into(), Value::String(request.day.clone())),
                ("segment".into(), Value::String(segment)),
                (
                    "files".into(),
                    Value::Array(files.into_iter().map(Value::String).collect()),
                ),
                ("batch".into(), Value::Bool(true)),
            ]);
            if let Some(stream) = stream {
                extra.insert("stream".into(), Value::String(stream));
            }
            CallosumEnvelope {
                tract: "observe".into(),
                event: "observing".into(),
                ts: None,
                extra,
            }
        })
        .collect::<Vec<_>>();
    run_batch_dispatcher(
        journal,
        Arc::clone(&dispatcher),
        receiver,
        messages,
        deadline,
    )?;
    let (failed, ran) = dispatcher.tally.snapshot();
    if failed > 0 {
        return Err(BatchError::Failed { failed, ran });
    }
    let deferred = dispatcher.tally.deferred();
    if deferred > 0 {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.think.sense.deferred",
                &[
                    (
                        "quantity",
                        solstone_core_cli_copy::Value::Cardinal(
                            (if terminal_locale.is_some() { ran } else { 0 }) as i64
                        )
                    ),
                    (
                        "deferred",
                        solstone_core_cli_copy::Value::String(&(deferred).to_string())
                    ),
                    (
                        "ran",
                        solstone_core_cli_copy::Value::String(&(ran).to_string())
                    )
                ]
            )
        );
    } else {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.think.sense.complete",
                &[]
            )
        );
    }
    Ok(())
}

/// Run the maintained finite Sense lifecycle using an in-process handler owner.
pub fn run_batch_with_executor(
    journal: &Path,
    request: &BatchRequest,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Option<Duration>,
    executor: Arc<dyn SenseExecutor>,
    marker_policy: crate::dispatch::BatchMarkerPolicy,
) -> Result<(), BatchError> {
    if request.reprocess.is_some() || request.dry_run {
        return Err(BatchError::Unrepresentable {
            reason: "hosted Sense requires ordinary processing".into(),
        });
    }
    if executor.cancelled() {
        return Ok(());
    }
    let _lease =
        crate::lease::acquire_sense_day_lease(journal, &request.day)?.ok_or_else(|| {
            BatchError::LeaseContended {
                day: request.day.clone(),
            }
        })?;
    let deadline = timeout.map(BatchDeadline::new);
    check_deadline(deadline)?;
    let work = scan_with_executor(
        journal,
        &journal.join("chronicle").join(&request.day),
        request.segment.as_deref(),
        request.stream.as_deref(),
        None,
        Some(executor.as_ref()),
    )?;
    process_work_with_dispatcher(
        None,
        journal,
        request,
        work,
        |outbound, describe_workers| {
            SenseDispatcher::new_batch_with_executor(
                journal.to_path_buf(),
                request.verbose,
                request.debug,
                outbound,
                describe_workers,
                child_environment.clone(),
                executor,
                marker_policy,
            )
        },
        deadline,
    )
}

/// Dispatch exactly one held native output without deleting any prior rows.
/// Permission consumption belongs to the native writer under OutputClaims.
pub fn retry_file(
    journal: &Path,
    unit: &solstone_core_system::work_retry::Unit,
    attempt: &solstone_core_system::work_retry::Attempt,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Duration,
    executor: Option<Arc<dyn SenseExecutor>>,
) -> Result<(), BatchError> {
    retry_file_in(
        None,
        journal,
        unit,
        attempt,
        child_environment,
        timeout,
        executor,
    )
}

pub fn retry_file_in(
    terminal_locale: Option<&str>,
    journal: &Path,
    unit: &solstone_core_system::work_retry::Unit,
    attempt: &solstone_core_system::work_retry::Attempt,
    child_environment: &solstone_core_system::process::ChildLaunchContext,
    timeout: Duration,
    executor: Option<Arc<dyn SenseExecutor>>,
) -> Result<(), BatchError> {
    use solstone_core_system::work_retry::{Unit, raw};
    let refuse = |reason| BatchError::Unrepresentable { reason };
    let Unit::Raw {
        day,
        stream,
        segment,
        handler,
        output,
        ..
    } = unit
    else {
        return Err(BatchError::Refusal(
            solstone_core_cli_copy::Diagnostic::new("journal.cli.think.sense.retry.kind", []),
        ));
    };
    let output = unit
        .segment_directory(journal)
        .map_err(refuse)?
        .join(output);
    let evidence = raw::inspect_output(journal, &output)
        .map_err(refuse)?
        .ok_or_else(|| {
            BatchError::Refusal(solstone_core_cli_copy::Diagnostic::new(
                "journal.cli.think.retry.raw.released",
                [],
            ))
        })?;
    if &evidence.unit != unit
        || evidence.input != attempt.input
        || evidence.reason != attempt.reason
    {
        return Err(BatchError::Refusal(
            solstone_core_cli_copy::Diagnostic::new("journal.cli.think.sense.retry.changed", []),
        ));
    }
    let handler = match handler.as_str() {
        "describe" => "describe",
        "depict" => "depict",
        "transcribe" => "transcribe",
        _ => {
            return Err(BatchError::Refusal(
                solstone_core_cli_copy::Diagnostic::new(
                    "journal.cli.think.sense.retry.handler",
                    [],
                ),
            ));
        }
    };
    if crate::registry::match_handler(
        journal,
        &evidence.input_path,
        &crate::registry::default_registry(1),
    )
    .is_none_or(|spec| spec.name != handler)
    {
        return Err(BatchError::Refusal(
            solstone_core_cli_copy::Diagnostic::new("journal.cli.think.sense.retry.mismatch", []),
        ));
    }
    if let Some(executor) = executor {
        let context = crate::work::SegmentContext {
            key: crate::work::SegmentKey {
                day: day.clone(),
                stream: Some(stream.clone()),
                segment: segment.clone(),
            },
            cid: None,
            source: None,
            batch: true,
            meta: None,
        };
        let cancel = AtomicBool::new(false);
        let result = executor.execute(
            handler,
            &evidence.input_path,
            &context,
            Some(attempt),
            &cancel,
        );
        return match result {
            SenseJobResult::Finished(0) => Ok(()),
            SenseJobResult::Finished(code) => Err(refuse(format!("{handler} exit {code}"))),
            SenseJobResult::Hold => Err(refuse(format!("{handler} held"))),
        };
    }
    let _lease = crate::lease::acquire_sense_day_lease(journal, day)?
        .ok_or_else(|| BatchError::LeaseContended { day: day.clone() })?;
    let listed = iter_segments(journal, PathOrDay::Day(day))?;
    check_record_identities(selected_segments(&listed, Some(segment), Some(stream)))?;
    let mut environment = child_environment.clone();
    environment
        .environment
        .insert(raw::JOURNAL_ENV.into(), journal.as_os_str().into());
    environment
        .environment
        .insert(raw::UNIT_ENV.into(), unit.id().map_err(refuse)?.into());
    environment
        .environment
        .insert(raw::CAUSE_ENV.into(), attempt.cause.clone().into());
    environment.environment.insert(
        raw::ATTEMPT_ENV.into(),
        serde_json::to_string(attempt)
            .map_err(|e| refuse(e.to_string()))?
            .into(),
    );
    let request = BatchRequest {
        day: day.clone(),
        jobs: 1,
        reprocess: None,
        segment: Some(segment.clone()),
        stream: Some(stream.clone()),
        dry_run: false,
        verbose: false,
        debug: false,
    };
    process_work_with_dispatcher(
        terminal_locale,
        journal,
        &request,
        vec![BatchWork {
            path: evidence.input_path,
            handler,
            stream: stream.clone(),
            segment: segment.clone(),
        }],
        |outbound, workers| {
            SenseDispatcher::new_batch_with_environment(
                terminal_locale,
                journal.to_path_buf(),
                false,
                false,
                outbound,
                workers,
                environment,
                BatchMarkerPolicy::AdvanceStream,
            )
        },
        Some(BatchDeadline::new(timeout)),
    )
}

fn run_batch_dispatcher(
    journal: &Path,
    dispatcher: Arc<SenseDispatcher>,
    receiver: mpsc::Receiver<Outbound>,
    messages: Vec<CallosumEnvelope>,
    deadline: Option<BatchDeadline>,
) -> Result<(), BatchError> {
    let connection =
        CallosumSocketConnection::new(journal.join("health/callosum.sock"), Map::new());
    let dispatching = Arc::clone(&dispatcher);
    let timeout_limit = deadline.map(|value| value.limit);
    let timed_out = Arc::new(AtomicBool::new(false));
    let timeout_result = Arc::clone(&timed_out);
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("sense-batch")
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            dispatcher.stop_and_wait();
            return Err(BatchError::Runtime);
        }
    };
    let (_, workers_joined) = runtime.block_on(crate::service::run_batch_until_checked(
        connection,
        dispatcher,
        receiver,
        async move {
            let remaining = deadline.map(BatchDeadline::remaining);
            let wait_until_idle = async move {
                for message in messages {
                    dispatching.handle(&message);
                    tokio::task::yield_now().await;
                }
                while !dispatching.is_idle() {
                    if dispatching.execution_cancelled() {
                        dispatching.stop();
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
            };
            if let Some(remaining) = remaining {
                if remaining.is_zero()
                    || tokio::time::timeout(remaining, wait_until_idle)
                        .await
                        .is_err()
                {
                    timeout_result.store(true, Ordering::SeqCst);
                }
            } else {
                wait_until_idle.await;
            }
        },
    ));
    if !workers_joined {
        return Err(BatchError::WorkerJoin);
    }
    if timed_out.load(Ordering::SeqCst) {
        return Err(BatchError::TimedOut {
            timeout: timeout_limit.expect("timed out batch has a limit"),
        });
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct BatchDeadline {
    limit: Duration,
    started: Instant,
}

impl BatchDeadline {
    fn new(limit: Duration) -> Self {
        Self {
            limit,
            started: Instant::now(),
        }
    }

    fn remaining(self) -> Duration {
        self.limit.saturating_sub(self.started.elapsed())
    }
}

fn check_deadline(deadline: Option<BatchDeadline>) -> Result<(), BatchError> {
    if let Some(deadline) = deadline
        && deadline.started.elapsed() >= deadline.limit
    {
        return Err(BatchError::TimedOut {
            timeout: deadline.limit,
        });
    }
    Ok(())
}

fn group_by_segment(work: &[BatchWork]) -> Vec<(Option<String>, String, Vec<String>)> {
    let mut groups = BTreeMap::<(Option<String>, String), Vec<String>>::new();
    for item in work {
        let Some(name) = item.path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        groups
            .entry((
                (item.stream != DEFAULT_STREAM).then(|| item.stream.clone()),
                item.segment.clone(),
            ))
            .or_default()
            .push(name.to_owned());
    }
    groups
        .into_iter()
        .map(|((stream, segment), files)| (stream, segment, files))
        .collect()
}

fn print_dry_run(terminal_locale: Option<&str>, journal: &Path, work: &[BatchWork]) {
    let locale = terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    if work.is_empty() {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(locale, "journal.cli.think.sense.dry.empty", &[])
        );
        return;
    }
    let breakdown = extension_breakdown(work);
    let count = work.len().to_string();
    println!(
        "{}",
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.sense.dry.would.process",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(
                        i64::try_from(work.len()).unwrap_or(i64::MAX),
                    ),
                ),
                ("count", solstone_core_cli_copy::Value::String(&count)),
                (
                    "breakdown",
                    solstone_core_cli_copy::Value::String(&breakdown),
                ),
            ],
        )
    );
    for item in work {
        println!("  {}", journal_relative_path(journal, &item.path));
    }
}

fn print_processing_summary(terminal_locale: Option<&str>, work: &[BatchWork]) {
    println!(
        "{}",
        solstone_core_cli_copy::render_for(
            terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
            "journal.cli.think.sense.files",
            &[
                (
                    "quantity",
                    solstone_core_cli_copy::Value::Cardinal(
                        (if terminal_locale.is_some() {
                            work.len()
                        } else {
                            0
                        }) as i64
                    )
                ),
                (
                    "extensions",
                    solstone_core_cli_copy::Value::String(&(extension_breakdown(work)).to_string())
                ),
                (
                    "count",
                    solstone_core_cli_copy::Value::String(&(work.len()).to_string())
                )
            ]
        )
    );
}

fn extension_breakdown(work: &[BatchWork]) -> String {
    let mut counts = BTreeMap::<String, usize>::new();
    for item in work {
        let extension = item
            .path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| format!(".{}", value.to_ascii_lowercase()))
            .unwrap_or_default();
        *counts.entry(extension).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(extension, count)| format!("{count} {extension}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn journal_relative_path(journal: &Path, path: &Path) -> String {
    path.strip_prefix(journal)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn matches_modality(path: &Path, modality: Option<ReprocessKind>) -> bool {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if let Some(handler) = solstone_core_segment::glow::handler(path) {
        return match modality {
            Some(ReprocessKind::Audio) => handler == "transcribe",
            Some(ReprocessKind::Image) => handler == "depict",
            Some(ReprocessKind::Screen) => false,
            Some(ReprocessKind::All) | None => true,
        };
    }
    let screenshot = is_screenshot(path);
    match modality {
        Some(ReprocessKind::Audio) => media_kind(extension) == Some(MediaKind::Audio),
        Some(ReprocessKind::Screen) => {
            screenshot || media_kind(extension) == Some(MediaKind::Video)
        }
        Some(ReprocessKind::Image) => {
            !screenshot && media_kind(extension) == Some(MediaKind::Image)
        }
        Some(ReprocessKind::All) | None => true,
    }
}

/// A screenshot is a still read the way a screen is, never depicted as a photo.
fn is_screenshot(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(solstone_core_format::screenshots::is_screen_still_file_name)
}

fn handler_for_path(path: &Path) -> Option<&'static str> {
    if solstone_core_segment::glow::is_input(path) {
        return solstone_core_segment::glow::handler(path);
    }
    if is_screenshot(path) {
        return Some("describe");
    }
    match media_kind(path.extension()?.to_str()?)? {
        MediaKind::Audio => Some("transcribe"),
        MediaKind::Video => Some("describe"),
        MediaKind::Image => Some("depict"),
    }
}

fn has_exact_media_source(segment: &Path, output: &Path) -> bool {
    let Some(stem) = output.file_stem().and_then(|value| value.to_str()) else {
        return false;
    };
    fs::read_dir(segment).ok().is_some_and(|entries| {
        entries.filter_map(Result::ok).any(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry.path().file_stem().and_then(|value| value.to_str()) == Some(stem)
                && matches!(
                    entry
                        .path()
                        .extension()
                        .and_then(|value| value.to_str())
                        .and_then(media_kind),
                    Some(MediaKind::Audio | MediaKind::Video)
                )
        })
    })
}

fn screen_output_name(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    stem.ends_with("_screen") || stem == "screen"
}

fn audio_output_name(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    stem.ends_with("_audio") || stem == "audio"
}

fn batch_describe_workers(locale: &str, config: &Map<String, Value>, jobs: i64) -> usize {
    let configured = resolve_concurrency_in(locale, config, "describe");
    usize::try_from(jobs).unwrap_or(1).max(1).max(configured)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use solstone_core_journal_io::{HealthMarkerKind, HealthMarkerState, read_health_marker};

    use super::*;

    fn segment(root: &Path) -> PathBuf {
        let path = root
            .join("chronicle")
            .join("20260812")
            .join("capture")
            .join("120000_1");
        fs::create_dir_all(&path).expect("segment");
        path
    }

    #[test]
    fn reprocess_keeps_voice_only_outputs_in_every_mode() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let day = temp.path().join("chronicle").join("20260812");
        let header = |record: serde_json::Value| {
            format!(
                "{}\n",
                serde_json::json!({"raw": "mic_audio.flac", "_solstone_processing": record})
            )
        };
        for record in [
            serde_json::json!({"state": "analyzed", "owner_voice_filter": true}),
            serde_json::json!({"state": "failed", "owner_voice_filter": true}),
        ] {
            fs::write(path.join("mic_audio.jsonl"), header(record)).expect("sidecar");
            fs::write(path.join("mic_audio.flac"), "audio").expect("source");
            for (kind, dry_run) in [
                (ReprocessKind::All, true),
                (ReprocessKind::Audio, true),
                (ReprocessKind::All, false),
                (ReprocessKind::Audio, false),
            ] {
                let outcome = delete_outputs_counted(temp.path(), &day, kind, None, None, dry_run)
                    .expect("reprocess");
                assert!(outcome.deleted.is_empty());
                assert_eq!(outcome.kept_voice_only, 1);
                assert!(path.join("mic_audio.jsonl").exists());
            }
        }
        // While voice-only is on, an ordinary finished transcript is kept, not reprocessed.
        fs::create_dir_all(temp.path().join("config")).expect("config dir");
        fs::write(
            temp.path().join("config/journal.json"),
            r#"{"transcribe": {"owner_voice_only": true}}"#,
        )
        .expect("config");
        fs::write(
            path.join("mic_audio.jsonl"),
            header(serde_json::json!({"state": "analyzed", "handler": "transcribe"})),
        )
        .expect("sidecar");
        let outcome =
            delete_outputs_counted(temp.path(), &day, ReprocessKind::Audio, None, None, false)
                .expect("reprocess");
        assert!(outcome.deleted.is_empty());
        assert_eq!(outcome.kept_while_voice_only_on, 1);
        fs::remove_file(temp.path().join("config/journal.json")).expect("config");
        // An ordinary output in the same segment is still deleted.
        fs::write(
            path.join("mic_audio.jsonl"),
            header(serde_json::json!({"state": "analyzed"})),
        )
        .expect("sidecar");
        let outcome =
            delete_outputs_counted(temp.path(), &day, ReprocessKind::Audio, None, None, false)
                .expect("reprocess");
        assert_eq!(outcome.deleted, vec![path.join("mic_audio.jsonl")]);
        assert_eq!(outcome.kept_voice_only, 0);
    }

    #[test]
    fn all_reprocess_uses_exact_source_name_while_screen_lowercases_only_its_stem() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        fs::write(path.join("Screen.jsonl"), "{}\n").expect("sidecar");
        fs::write(path.join("screen.WEBM"), "video").expect("source");

        let all = delete_outputs(
            temp.path(),
            &temp.path().join("chronicle").join("20260812"),
            ReprocessKind::All,
            None,
            None,
            true,
        )
        .expect("all scan");
        assert!(
            all.is_empty(),
            "all must not lowercase source correspondence"
        );
        let screen = delete_outputs(
            temp.path(),
            &temp.path().join("chronicle").join("20260812"),
            ReprocessKind::Screen,
            None,
            None,
            true,
        )
        .expect("screen scan");
        assert_eq!(screen, vec![path.join("Screen.jsonl")]);
    }

    #[test]
    fn suffix_reprocess_selects_orphaned_outputs_but_all_does_not() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let output = path.join("orphan_screen.jsonl");
        fs::write(&output, "{}\n").expect("sidecar");
        let day = temp.path().join("chronicle").join("20260812");

        assert!(
            delete_outputs(temp.path(), &day, ReprocessKind::All, None, None, true)
                .expect("all scan")
                .is_empty()
        );
        assert_eq!(
            delete_outputs(temp.path(), &day, ReprocessKind::Screen, None, None, true)
                .expect("screen scan"),
            vec![output]
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn reprocess_waits_for_output_attempt_and_preserves_late_owner_deletion() {
        use std::sync::mpsc;
        use std::time::Duration;
        for deleted in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let directory = segment(temp.path());
            let output = directory.join("audio.jsonl");
            fs::write(&output, b"proof").unwrap();
            let claim = solstone_core_segment::output_attempt::OutputClaims::acquire(
                [output.clone()],
                Default::default(),
            )
            .unwrap();
            let journal = temp.path().to_path_buf();
            let (started_tx, started_rx) = mpsc::channel();
            let (done_tx, done_rx) = mpsc::channel();
            let worker = std::thread::spawn(move || {
                started_tx.send(()).unwrap();
                done_tx
                    .send(delete_outputs(
                        &journal,
                        &journal.join("chronicle").join("20260812"),
                        ReprocessKind::Audio,
                        None,
                        None,
                        false,
                    ))
                    .unwrap();
            });
            started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(done_rx.recv_timeout(Duration::from_millis(50)).is_err());
            assert!(
                solstone_core_journal_io::hold_lock(
                    &directory,
                    solstone_core_journal_io::LockOptions {
                        timeout: Duration::ZERO,
                        ..Default::default()
                    }
                )
                .is_ok()
            );
            if deleted {
                fs::write(directory.join("tombstone.json"), b"{}").unwrap();
            }
            drop(claim);
            let result = done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            worker.join().unwrap();
            if deleted {
                assert!(result.is_err());
                assert_eq!(fs::read(&output).unwrap(), b"proof");
            } else {
                assert_eq!(result.unwrap(), vec![output.clone()]);
                assert!(!output.exists());
            }
        }
    }

    #[test]
    fn all_reprocess_selects_nonconforming_source_pairs_that_suffix_modes_skip() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let output = path.join("meeting.jsonl");
        fs::write(&output, "{}\n").expect("sidecar");
        fs::write(path.join("meeting.mp4"), "video").expect("source");
        let day = temp.path().join("chronicle").join("20260812");

        assert_eq!(
            delete_outputs(temp.path(), &day, ReprocessKind::All, None, None, true)
                .expect("all scan"),
            vec![output.clone()]
        );
        assert!(
            delete_outputs(temp.path(), &day, ReprocessKind::Screen, None, None, true)
                .expect("screen scan")
                .is_empty()
        );
        assert!(
            delete_outputs(temp.path(), &day, ReprocessKind::Audio, None, None, true)
                .expect("audio scan")
                .is_empty()
        );
    }

    #[test]
    fn dry_run_reprocess_leaves_selected_sidecar_in_place() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let output = path.join("audio.jsonl");
        fs::write(&output, "{}\n").expect("sidecar");
        let request = BatchRequest {
            day: "20260812".into(),
            jobs: 1,
            reprocess: Some(ReprocessKind::Audio),
            segment: None,
            stream: None,
            dry_run: true,
            verbose: false,
            debug: false,
        };
        run_batch(temp.path(), &request).expect("dry run");
        assert!(output.exists());
    }

    #[test]
    fn orphan_reprocess_deletion_dirties_day_without_a_worker_completion() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let output = path.join("orphan_screen.jsonl");
        fs::write(&output, "{}\n").expect("sidecar");
        let request = BatchRequest {
            day: "20260812".into(),
            jobs: 1,
            reprocess: Some(ReprocessKind::Screen),
            segment: None,
            stream: None,
            dry_run: false,
            verbose: false,
            debug: false,
        };

        run_batch(temp.path(), &request).expect("orphan deletion completes");

        assert!(!output.exists());
        assert!(matches!(
            read_health_marker(temp.path(), "20260812", HealthMarkerKind::Stream)
                .expect("stream marker"),
            HealthMarkerState::Versioned { marker, .. } if marker.generation == 1
        ));
    }

    #[test]
    fn marker_failure_after_reprocess_deletion_is_terminal_and_retains_the_deletion() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let output = path.join("orphan_screen.jsonl");
        fs::write(&output, "{}\n").expect("sidecar");
        fs::create_dir_all(
            temp.path()
                .join("chronicle")
                .join("20260812")
                .join("health")
                .join("stream.updated"),
        )
        .expect("block stream marker");

        let result = delete_outputs(
            temp.path(),
            &temp.path().join("chronicle").join("20260812"),
            ReprocessKind::Screen,
            None,
            None,
            false,
        );

        assert!(matches!(
            result,
            Err(BatchError::PostDelete { path, day, detail })
                if path == output
                    && day == "20260812"
                    && detail.contains("stream marker write failed")
        ));
        assert!(
            !output.exists(),
            "terminal marker failure must not claim the deletion rolled back"
        );
    }

    #[test]
    fn filters_and_modality_limit_the_scan_independently() {
        let temp = tempfile::tempdir().expect("journal");
        let first = segment(temp.path());
        fs::write(first.join("audio.flac"), "audio").expect("audio");
        fs::write(first.join("screen.webm"), "video").expect("video");
        let second = temp
            .path()
            .join("chronicle")
            .join("20260812")
            .join("other")
            .join("120001_1");
        fs::create_dir_all(&second).expect("second segment");
        fs::write(second.join("other.flac"), "audio").expect("other audio");
        let day = temp.path().join("chronicle").join("20260812");

        let audio = scan_unprocessed(
            temp.path(),
            &day,
            Some("120000_1"),
            Some("capture"),
            Some(ReprocessKind::Audio),
        )
        .expect("scan");
        assert_eq!(audio.len(), 1);
        assert_eq!(audio[0].handler, "transcribe");
        assert!(
            scan_unprocessed(temp.path(), &day, Some("missing"), None, None)
                .expect("no match")
                .is_empty()
        );
    }

    #[test]
    fn existing_describe_failure_reenters_but_timestamp_evidence_does_not() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        fs::write(path.join("screen.webm"), "video").expect("video");
        fs::write(
            path.join("screen.jsonl"),
            "{\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"describe\",\"attempts\":2}}\n",
        )
        .expect("retryable sidecar");
        let day = temp.path().join("chronicle").join("20260812");
        assert_eq!(
            scan_unprocessed(temp.path(), &day, None, None, None)
                .expect("retry scan")
                .len(),
            1
        );
        fs::write(
            path.join("screen.jsonl"),
            "{\"frame_id\":1,\"timestamp\":0.0}\n",
        )
        .expect("evidence sidecar");
        assert!(
            scan_unprocessed(temp.path(), &day, None, None, None)
                .expect("evidence scan")
                .is_empty()
        );
    }

    #[test]
    fn retryable_transcribe_failure_reenters_scan_until_exhaustion() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        fs::write(path.join("audio.flac"), "audio").expect("audio");
        let day = temp.path().join("chronicle").join("20260812");

        // AC4: attempts=1 -> included in scan
        fs::write(
            path.join("audio.jsonl"),
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":1}}\n",
        )
        .expect("retryable sidecar");
        assert_eq!(
            scan_unprocessed(temp.path(), &day, None, None, None)
                .expect("retry scan")
                .len(),
            1
        );

        // AC5: attempts=3 -> exhausted, not included in scan
        fs::write(
            path.join("audio.jsonl"),
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":3}}\n",
        )
        .expect("exhausted sidecar");
        assert!(
            scan_unprocessed(temp.path(), &day, None, None, None)
                .expect("exhausted scan")
                .is_empty()
        );

        // AC6: unreadable recordless sidecar (b"done") -> skipped
        fs::write(path.join("audio.jsonl"), b"done").expect("recordless sidecar");
        assert!(
            scan_unprocessed(temp.path(), &day, None, None, None)
                .expect("recordless scan")
                .is_empty()
        );
    }

    #[test]
    fn old_parakeet_availability_failures_reenter_ordinary_scan() {
        let temp = tempfile::tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(path.join("audio.flac"), b"retained audio").unwrap();
        let day = temp.path().join("chronicle/20260812");
        for reason in ["server_not_ready", "no_port"] {
            for attempts in [3, 1000] {
                let header = serde_json::json!({"_solstone_processing":{
                    "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                    "reason_code":reason,"attempts":attempts
                }});
                fs::write(path.join("audio.jsonl"), format!("{header}\n")).unwrap();
                let work = scan_unprocessed(temp.path(), &day, None, None, None).unwrap();
                assert_eq!(work.len(), 1);
                assert_eq!(work[0].handler, "transcribe");
                assert_eq!(
                    fs::read(path.join("audio.flac")).unwrap(),
                    b"retained audio"
                );
            }
        }
    }

    #[test]
    fn a_speech_overload_reenters_ordinary_scan_until_the_shared_bound() {
        let temp = tempfile::tempdir().unwrap();
        let path = segment(temp.path());
        fs::write(path.join("audio.flac"), b"retained audio").unwrap();
        let day = temp.path().join("chronicle/20260812");
        for (attempts, owed) in [(0, true), (2, true), (3, false)] {
            let header = serde_json::json!({"_solstone_processing":{
                "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                "reason_code":"hosted_transcribe_backpressure","attempts":attempts
            }});
            fs::write(path.join("audio.jsonl"), format!("{header}\n")).unwrap();
            let work = scan_unprocessed(temp.path(), &day, None, None, None).unwrap();
            assert_eq!(work.len(), usize::from(owed), "attempts={attempts}");
        }
    }

    #[test]
    fn interrupted_library_copy_reenters_the_still_worker_until_disposed() {
        use crate::registry::{default_registry, match_handler};
        use solstone_core_format::content::{
            LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT,
        };

        let temp = tempfile::tempdir().unwrap();
        let day = temp.path().join("chronicle/20261130");
        let segment = day.join("photos/145200_0");
        fs::create_dir_all(&segment).unwrap();
        let raw = segment.join(LIBRARY_PHOTO_RAW);
        let input = segment.join(LIBRARY_PHOTO_INPUT);
        fs::write(&input, b"{}").unwrap();
        fs::write(&raw, b"reduced JPEG").unwrap();
        let scan = || scan_unprocessed(temp.path(), &day, None, None, None).unwrap();
        let initial = scan();
        assert_eq!(initial.len(), 1);
        assert_eq!(initial[0].path, raw);
        let spec = match_handler(temp.path(), &raw, &default_registry(1)).unwrap();
        assert_eq!(spec.name, initial[0].handler);
        assert_eq!(spec.command[1], "--library-photo");

        // A source-bound rejection is separate from completed cleanup. The
        // image is gone but its file job still has a coordinate and outcome.
        fs::write(
            segment.join(LIBRARY_PHOTO_RESULT),
            br#"{"status":"left_out"}"#,
        )
        .unwrap();
        fs::remove_file(&raw).unwrap();
        assert_eq!(scan().len(), 1);
        assert!(crate::unfinished_output(&raw, spec.name).is_some());
        fs::remove_file(input).unwrap();
        assert!(scan().is_empty());
        assert!(crate::unfinished_output(&raw, spec.name).is_none());
    }

    #[test]
    fn a_screenshot_is_screen_work_for_describe_and_never_image_work() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let day = temp.path().join("chronicle").join("20260812");
        fs::write(path.join("screenshot_screen.png"), b"shot").expect("screenshot");

        for filter in [None, Some(ReprocessKind::Screen), Some(ReprocessKind::All)] {
            let work = scan_unprocessed(temp.path(), &day, None, None, filter).expect("scan");
            assert_eq!(work.len(), 1, "{filter:?}");
            assert_eq!(work[0].handler, "describe", "{filter:?}");
        }
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("image scan");
        assert!(work.is_empty());

        // A failed read is deleted for a screen reprocess and the still stays.
        fs::write(
            path.join("screenshot_screen.jsonl"),
            b"{\"_solstone_processing\":{\"state\":\"failed\",\"handler\":\"describe\"}}\n",
        )
        .expect("failed sidecar");
        let deleted = delete_outputs(temp.path(), &day, ReprocessKind::Screen, None, None, false)
            .expect("delete");
        assert_eq!(deleted, vec![path.join("screenshot_screen.jsonl")]);
        assert!(path.join("screenshot_screen.png").exists());
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Screen))
            .expect("rescan");
        assert_eq!(work.len(), 1);
    }

    #[test]
    fn image_reprocess_scans_bare_stills_and_never_deletes_sidecars() {
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        let day = temp.path().join("chronicle").join("20260812");

        // Two bare stills -> work length 2, both depict
        fs::write(path.join("camera-1.jpg"), b"img1").expect("img1");
        fs::write(path.join("camera-2.jpg"), b"img2").expect("img2");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan");
        assert_eq!(work.len(), 2);
        assert_eq!(work[0].handler, "depict");
        assert_eq!(work[1].handler, "depict");

        // Bare audio beside bare still: audio not selected, still is
        fs::write(path.join("audio.flac"), b"audio").expect("audio");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan with audio");
        assert_eq!(work.len(), 2);
        assert!(work.iter().all(|item| item.handler == "depict"));

        // delete_outputs returns empty vec and leaves sidecars / files untouched
        let deleted = delete_outputs(temp.path(), &day, ReprocessKind::Image, None, None, false)
            .expect("delete");
        assert!(deleted.is_empty());
        assert!(path.join("camera-1.jpg").exists());
        assert!(path.join("camera-2.jpg").exists());

        // Analyzed sidecar is not selected; sidecar bytes identical before and after delete_outputs
        let analyzed_bytes = b"{\"_solstone_processing\":{\"state\":\"analyzed\",\"handler\":\"depict\"}}\n{\"start\":\"00:00:00\",\"text\":\"A clear photo.\"}\n";
        fs::write(path.join("camera-1.jsonl"), analyzed_bytes).expect("analyzed sidecar");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan after analyzed");
        assert_eq!(work.len(), 1);
        assert_eq!(work[0].path, path.join("camera-2.jpg"));

        let _ = delete_outputs(temp.path(), &day, ReprocessKind::Image, None, None, false)
            .expect("delete image");
        assert_eq!(
            fs::read(path.join("camera-1.jsonl")).expect("read sidecar"),
            analyzed_bytes
        );

        // state: failed and failed-final (exhausted, attempts: 3) sidecars are not selected
        let failed_bytes = b"{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"model_busy\",\"handler\":\"depict\",\"attempts\":1}}\n";
        fs::write(path.join("camera-2.jsonl"), failed_bytes).expect("failed sidecar");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan after failed");
        assert!(work.is_empty());

        let exhausted_bytes = b"{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"model_exhausted\",\"handler\":\"depict\",\"attempts\":3}}\n";
        fs::write(path.join("camera-2.jsonl"), exhausted_bytes).expect("exhausted sidecar");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan after exhausted");
        assert!(work.is_empty());

        let deleted = delete_outputs(temp.path(), &day, ReprocessKind::Image, None, None, false)
            .expect("delete image");
        assert!(deleted.is_empty());
        assert_eq!(
            fs::read(path.join("camera-2.jsonl")).expect("read exhausted sidecar"),
            exhausted_bytes
        );
        assert!(path.join("camera-1.jpg").exists());
        assert!(path.join("camera-2.jpg").exists());
    }

    #[test]
    fn image_reprocess_skips_import_stream_stills() {
        let temp = tempfile::tempdir().expect("journal");
        let import_dir = temp
            .path()
            .join("chronicle")
            .join("20260812")
            .join("import.camera")
            .join("120000_1");
        fs::create_dir_all(&import_dir).expect("import segment");
        fs::write(import_dir.join("photo.jpg"), b"imported").expect("photo");

        let day = temp.path().join("chronicle").join("20260812");
        let work = scan_unprocessed(temp.path(), &day, None, None, Some(ReprocessKind::Image))
            .expect("scan");
        assert!(work.is_empty());
    }

    #[test]
    fn depict_reentry_distinguishes_unfiltered_image_only_and_import_streams() {
        let temp = tempfile::tempdir().expect("journal");
        let day = temp.path().join("chronicle").join("20260812");
        let capture = day.join("capture").join("120000_1");
        let imported = day.join("import.image").join("120000_1");
        fs::create_dir_all(&capture).expect("capture");
        fs::create_dir_all(&imported).expect("import");
        let sidecar = |reason: &str, attempts: i64| {
            format!(
                "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"{}\",\"reason_code\":\"{reason}\",\"handler\":\"{}\",\"attempts\":{attempts}}}}}\n",
                solstone_core_processing_record::vocab::SCHEMA,
                solstone_core_processing_record::vocab::STATE_FAILED,
                solstone_core_processing_record::vocab::HANDLER_DEPICT,
            )
        };
        fs::write(capture.join("retry-1.png"), b"a").unwrap();
        fs::write(
            capture.join("retry-1.jsonl"),
            sidecar(
                solstone_core_processing_record::vocab::REASON_ANALYSIS_FAILED,
                1,
            ),
        )
        .unwrap();
        fs::write(capture.join("retry-2.png"), b"b").unwrap();
        fs::write(
            capture.join("retry-2.jsonl"),
            sidecar(
                solstone_core_processing_record::vocab::REASON_ANALYSIS_FAILED,
                2,
            ),
        )
        .unwrap();
        fs::write(capture.join("exhausted.png"), b"c").unwrap();
        fs::write(
            capture.join("exhausted.jsonl"),
            sidecar(
                solstone_core_processing_record::vocab::REASON_ANALYSIS_FAILED,
                3,
            ),
        )
        .unwrap();
        fs::write(capture.join("corrupt.png"), b"d").unwrap();
        fs::write(
            capture.join("corrupt.jsonl"),
            sidecar(
                solstone_core_processing_record::vocab::REASON_CORRUPT_INPUT,
                1,
            ),
        )
        .unwrap();
        fs::write(capture.join("bare.png"), b"e").unwrap();
        fs::write(imported.join("imported.png"), b"f").unwrap();
        fs::write(
            imported.join("imported.jsonl"),
            sidecar(
                solstone_core_processing_record::vocab::REASON_ANALYSIS_FAILED,
                1,
            ),
        )
        .unwrap();
        fs::write(imported.join("bare-import.png"), b"g").unwrap();

        let names = |filter: Option<ReprocessKind>| {
            scan_unprocessed(temp.path(), &day, None, None, filter)
                .expect("scan")
                .into_iter()
                .map(|item| {
                    item.path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(None),
            vec![
                "bare.png".to_owned(),
                "retry-1.png".to_owned(),
                "retry-2.png".to_owned(),
            ]
        );
        assert_eq!(
            names(Some(ReprocessKind::Image)),
            vec!["bare.png".to_owned()]
        );
    }

    #[test]
    fn depict_dispatch_survives_for_a_non_import_image() {
        assert_eq!(
            handler_for_path(std::path::Path::new("photo.png")),
            Some("depict")
        );
        let temp = tempfile::tempdir().expect("journal");
        let path = segment(temp.path());
        fs::write(path.join("photo.png"), b"image").expect("image");
        let work = scan_unprocessed(
            temp.path(),
            &temp.path().join("chronicle").join("20260812"),
            None,
            None,
            None,
        )
        .expect("scan");
        assert_eq!(work.len(), 1);
        assert_eq!(work[0].handler, "depict");
    }

    #[test]
    fn jobs_elevates_only_batch_describe_concurrency() {
        let config = serde_json::json!({
            "describe": {"max_concurrent": 2},
            "transcribe": {"max_concurrent": 7},
            "depict": {"max_concurrent": 5},
        });
        let config = config.as_object().expect("config");
        assert_eq!(
            batch_describe_workers(solstone_core_cli_copy::ENGLISH, config, 9),
            9
        );
        assert_eq!(
            batch_describe_workers(solstone_core_cli_copy::ENGLISH, config, -1),
            2
        );
        assert_eq!(resolve_concurrency(config, "transcribe"), 7);
        assert_eq!(resolve_concurrency(config, "depict"), 5);
    }

    #[test]
    fn scan_unprocessed_emits_email_attachments_unread_waiting_cleanup_and_skips_symlinks() {
        use solstone_core_format::content::segment_items::{
            AttachmentStateRecord, ITEMS_DIR, STATE_FILE,
        };

        let temp = tempfile::tempdir().expect("journal");
        let day = temp.path().join("chronicle/20261206");
        let seg = day.join("import.email/101600_0");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("conversation_transcript.jsonl"), "{}\n").unwrap();

        let mk_state = |id: &str, rec: AttachmentStateRecord| {
            let d = seg.join(ITEMS_DIR).join(id);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(STATE_FILE), serde_json::to_vec(&rec).unwrap()).unwrap();
        };

        let id_unread = "01".repeat(32);
        let f_unread = format!("att_{id_unread}.pdf");
        fs::write(seg.join(&f_unread), b"pdf").unwrap();

        let id_wait = "02".repeat(32);
        let f_wait = format!("att_{id_wait}.jpg");
        fs::write(seg.join(&f_wait), b"jpg").unwrap();
        mk_state(
            &id_wait,
            AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("blocked".into()),
                ..Default::default()
            },
        );

        let id_clean = "03".repeat(32);
        let f_clean = format!("att_{id_clean}.pdf");
        fs::write(seg.join(&f_clean), b"pdf").unwrap();
        mk_state(
            &id_clean,
            AttachmentStateRecord {
                state: "encrypted".into(),
                settled: true,
                keep_original: Some(false),
                ..Default::default()
            },
        );

        // Settled with keep_original: true must NOT be emitted.
        let id_kept = "04".repeat(32);
        fs::write(seg.join(format!("att_{id_kept}.pdf")), b"pdf").unwrap();
        mk_state(
            &id_kept,
            AttachmentStateRecord {
                state: "ready".into(),
                settled: true,
                keep_original: Some(true),
                ..Default::default()
            },
        );
        fs::write(
            seg.join(ITEMS_DIR)
                .join(&id_kept)
                .join("document_transcript.md"),
            "# kept\n",
        )
        .unwrap();

        #[cfg(unix)]
        {
            let target = temp.path().join("outside.pdf");
            fs::write(&target, b"x").unwrap();
            let id_sym = "05".repeat(32);
            std::os::unix::fs::symlink(&target, seg.join(format!("att_{id_sym}.pdf"))).unwrap();
        }

        let work = scan_unprocessed(temp.path(), &day, None, None, None).unwrap();
        let mut names: Vec<String> = work
            .iter()
            .map(|w| {
                assert_eq!(w.handler, "depict");
                w.path.file_name().unwrap().to_str().unwrap().to_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, vec![f_unread, f_wait, f_clean]);
    }

    #[test]
    fn scan_unprocessed_discovers_exhausted_kept_and_due_legacy_library_photos() {
        let temp = tempfile::tempdir().unwrap();
        let day = "20261129";
        let make_obs = |seg: &str, state: &str, retries: u32, updated_at: &str| {
            serde_json::json!({
                "schema": 1,
                "observation_revision": 1,
                "source": {
                    "day": day,
                    "stream": "photos",
                    "segment": seg,
                    "artifact_selector": "original.jpg",
                    "source_sha256": "deadbeef"
                },
                "time": {
                    "placed_at": "2026-11-29T12:00:00",
                    "precision": "second",
                    "provenance": "library_metadata",
                    "time_source": "capture"
                },
                "state": state,
                "retry_count": retries,
                "updated_at": updated_at
            })
            .to_string()
        };

        // Shape A: kept with retry_after: None and retry_count >= 6.
        let shape_a = temp
            .path()
            .join("chronicle")
            .join(day)
            .join("photos/100000_0");
        fs::create_dir_all(&shape_a).unwrap();
        fs::write(
            shape_a.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept"}"#,
        )
        .unwrap();
        fs::write(
            shape_a.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            make_obs("100000_0", "transient_failure", 6, "2026-12-07T00:00:00Z"),
        )
        .unwrap();

        // Shape B: legacy no-result photos segment past backoff.
        let shape_b = temp
            .path()
            .join("chronicle")
            .join(day)
            .join("photos/100100_0");
        fs::create_dir_all(&shape_b).unwrap();
        fs::write(shape_b.join("original.jpg"), b"jpg").unwrap();
        fs::write(
            shape_b.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            make_obs("100100_0", "transient_failure", 1, "2020-01-01T00:00:00Z"),
        )
        .unwrap();

        // Settled legacy ready photo must NOT be emitted.
        let ready = temp
            .path()
            .join("chronicle")
            .join(day)
            .join("photos/100200_0");
        fs::create_dir_all(&ready).unwrap();
        fs::write(ready.join("original.jpg"), b"jpg").unwrap();
        fs::write(
            ready.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            make_obs("100200_0", "ready", 0, "2020-01-01T00:00:00Z"),
        )
        .unwrap();

        let day_dir = temp.path().join("chronicle").join(day);
        let work = scan_unprocessed(temp.path(), &day_dir, None, None, None).unwrap();
        let mut segs: Vec<String> = work.into_iter().map(|w| w.segment).collect();
        segs.sort();
        assert_eq!(segs, vec!["100000_0".to_owned(), "100100_0".to_owned()]);
    }
}

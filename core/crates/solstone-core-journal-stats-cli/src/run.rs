// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{collections::BTreeMap, ffi::OsString, path::Path};

use jiff::Timestamp;
use solstone_core_cli_copy as copy;
use solstone_core_system_health::{FilesystemHealthLogSource, FilesystemSegmentSource};
use solstone_core_talent_config::read_talent_overrides_checked;

use crate::{
    BacklogViewReader, CacheStatus, DayCacheWriter, DayScanRequest, DocumentWriter,
    FilesystemDayCacheWriter, backlog::degraded_backlog_view, cli, document::UnreadableDay,
    document::assemble_document, scan_day_with_checkpoint, tokens::scan_tokens_with_checkpoint,
};

/// Observable result of a journal-level CLI invocation.
#[derive(Debug, PartialEq, Eq)]
pub struct CliRun {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

/// Run journal statistics with caller-supplied time, package roots, and seams.
pub fn run_cli(
    args: &[OsString],
    journal_root: &Path,
    now: Timestamp,
    system_talent_root: &Path,
    apps_root: &Path,
    backlog_reader: &dyn BacklogViewReader,
    document_writer: &dyn DocumentWriter,
) -> CliRun {
    run_cli_with_cache(
        args,
        journal_root,
        now,
        system_talent_root,
        apps_root,
        backlog_reader,
        document_writer,
        &FilesystemDayCacheWriter,
    )
}

/// Run journal statistics with a caller-supplied day-cache writer.
#[allow(clippy::too_many_arguments)]
pub fn run_cli_with_cache<W: DayCacheWriter>(
    args: &[OsString],
    journal_root: &Path,
    now: Timestamp,
    system_talent_root: &Path,
    apps_root: &Path,
    backlog_reader: &dyn BacklogViewReader,
    document_writer: &dyn DocumentWriter,
    cache_writer: &W,
) -> CliRun {
    run_cli_with_admission(
        args,
        journal_root,
        now,
        system_talent_root,
        apps_root,
        backlog_reader,
        document_writer,
        cache_writer,
        None,
    )
}

/// Run hosted statistics with the admitted task's publication checkpoint.
#[allow(clippy::too_many_arguments)]
pub fn run_cli_with_cache_checked<W: DayCacheWriter>(
    args: &[OsString],
    journal_root: &Path,
    now: Timestamp,
    system_talent_root: &Path,
    apps_root: &Path,
    backlog_reader: &dyn BacklogViewReader,
    document_writer: &dyn DocumentWriter,
    cache_writer: &W,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> CliRun {
    run_cli_with_admission(
        args,
        journal_root,
        now,
        system_talent_root,
        apps_root,
        backlog_reader,
        document_writer,
        cache_writer,
        Some(checkpoint),
    )
}

#[allow(clippy::too_many_arguments)]
fn run_cli_with_admission<W: DayCacheWriter>(
    args: &[OsString],
    journal_root: &Path,
    now: Timestamp,
    system_talent_root: &Path,
    apps_root: &Path,
    backlog_reader: &dyn BacklogViewReader,
    document_writer: &dyn DocumentWriter,
    cache_writer: &W,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
) -> CliRun {
    let options = match cli::parse(args) {
        Ok(cli::ParseResult::Help) => {
            return success(format!("{}\n", copy::text("journal.cli.stats.help")));
        }
        Ok(cli::ParseResult::Options(options)) => options,
        Err(error) => {
            return CliRun {
                stdout: String::new(),
                stderr: format!("{error}\n"),
                exit_code: 2,
            };
        }
    };

    if options.health_only {
        let admit = || checkpoint.map_or(Ok(()), |check| check());
        return match crate::update_health_observation_checked(
            journal_root,
            now,
            system_talent_root,
            apps_root,
            &admit,
        ) {
            Ok(()) => CliRun {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: 0,
            },
            Err(error) => CliRun {
                stdout: String::new(),
                stderr: format!("{error}\n"),
                exit_code: 1,
            },
        };
    }
    match run(
        journal_root,
        now,
        system_talent_root,
        apps_root,
        options.use_cache,
        backlog_reader,
        document_writer,
        cache_writer,
        options.debug,
        options.mode,
        checkpoint,
    ) {
        Ok(None) => CliRun {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        },
        Ok(Some((day_count, diagnostics))) => {
            let path = format!("{}/stats.json", journal_root.display());
            let mut stderr = String::new();
            if options.verbose {
                stderr.push_str(&copy::strings("journal.cli.stats.saved", [("path", &path)]));
                stderr.push('\n');
            }
            if options.debug {
                for diagnostic in diagnostics {
                    stderr.push_str(&format!("{diagnostic}\n"));
                }
            }
            CliRun {
                stdout: format!(
                    "{}\n",
                    copy::render(
                        "journal.cli.stats.written",
                        &[
                            ("days", copy::Value::Cardinal(day_count as i64)),
                            ("path", copy::Value::String(&path))
                        ]
                    )
                ),
                stderr,
                exit_code: 0,
            }
        }
        Err(error) => CliRun {
            stdout: String::new(),
            stderr: format!("{error}\n"),
            exit_code: 1,
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn run<W: DayCacheWriter>(
    journal_root: &Path,
    now: Timestamp,
    system_talent_root: &Path,
    apps_root: &Path,
    use_cache: bool,
    backlog_reader: &dyn BacklogViewReader,
    document_writer: &dyn DocumentWriter,
    cache_writer: &W,
    debug: bool,
    mode: cli::ReportMode,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    let admit = || checkpoint.map_or(Ok(()), |checkpoint| checkpoint());
    admit()?;
    // Daily processing and a scheduled summary can overlap. Hold the same
    // retained-root lock from before the scan through final publication, so
    // an older scan cannot replace a newer result after finishing later.
    let root = solstone_core_journal_io::JournalRoot::open(journal_root)
        .map_err(|error| error.to_string())?;
    let checked = || {
        admit()?;
        root.revalidate_canonical_binding()
            .map_err(|error| error.to_string())
    };
    let _scan = solstone_core_journal_io::hold_lock_bound_checked(
        &root,
        std::ffi::OsStr::new("stats.json"),
        root.canonical_path(),
        solstone_core_journal_io::LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
        false,
        &checked,
    )
    .map_err(|error| error.to_string())?;
    let checkpoint = Some(&checked as &dyn Fn() -> Result<(), String>);
    let admit = || checked();
    admit()?;
    // The supervisor may have queued this before a manual or mobile refresh
    // completed. Re-evaluate after admitting the single writer.
    let maintenance = mode == cli::ReportMode::Maintenance;
    if maintenance && !crate::historical_refresh::full_maintenance_due(journal_root, now)? {
        return Ok(None);
    }
    let claimed =
        crate::historical_refresh::claim_refresh(journal_root, now, maintenance, &checked)?;
    let days = solstone_core_journal_io::day_dirs(journal_root)
        .map_err(|error| copy::display("journal.cli.stats.enumerate", [("error", &error)]))?;
    let mut days = days.into_iter().collect::<Vec<_>>();
    days.sort_by(|left, right| left.0.cmp(&right.0));

    let segments = FilesystemSegmentSource;
    let health = FilesystemHealthLogSource::new(journal_root);
    let talent_overrides = read_talent_overrides_checked(journal_root).map_err(|path| {
        copy::display("journal.cli.stats.overrides", [("path", &path.display())])
    })?;
    // Journal-scoped prerequisites are resolved once, before any day is
    // scanned.  Their failure is a property of the journal's configuration,
    // not of whichever day happened to sort first, and it must not be reported
    // against a day or contained as if that day were damaged.
    let today = solstone_core_system::daily_coverage::local_day(journal_root, now);
    let mut pass =
        crate::refresh::SourcePass::load(journal_root, system_talent_root, apps_root, &today)
            .map_err(|err| {
                copy::strings(
                    "journal.cli.stats.configuration",
                    [("error", &err.to_string())],
                )
            })?;
    let mut caches = BTreeMap::new();
    let mut migrate = std::collections::BTreeSet::new();
    // A background upgrade keeps serving the previous report while it rebuilds
    // a bounded number of incompatible or absent contributions per pass.
    let may_warm = mode != cli::ReportMode::Explicit && days.len() > crate::refresh::SWEEP_DAYS;
    if use_cache {
        for (day, dir) in &days {
            admit()?;
            let cached = crate::cache::read_day_cache(&dir.join("stats.json"));
            if may_warm
                && cached
                    .as_ref()
                    .and_then(|s| s.input_revision)
                    .is_none_or(|r| r.configuration != pass.configuration)
                && crate::cache::unreadable_checked_at(dir).is_none()
            {
                migrate.insert(day.clone());
            }
            if let Some(scan) = cached
                && scan.input_revision.is_some()
            {
                caches.insert(day.clone(), scan);
            }
        }
    }
    use crate::historical_refresh::Claim;
    let (rotation, more_evidence) = if maintenance || mode == cli::ReportMode::Scheduled {
        crate::refresh::oldest(&caches, now)
    } else {
        Default::default()
    };
    // A quiet historical sweep can checkpoint just its selected days. Keep
    // the previous completed observations until the sweep can finish.
    let needs_slice = more_evidence && claimed == Claim::EvidenceOnly && migrate.is_empty();
    let needs_warmup = migrate.len() > crate::refresh::SWEEP_DAYS;
    let keep_previous = (needs_slice || needs_warmup)
        && crate::historical_refresh::usable_saved_report(journal_root, now);
    let evidence_slice = needs_slice && keep_previous;
    days.reverse();
    if evidence_slice {
        days.sort_by_key(|(day, _)| !rotation.contains(day));
    }
    let mut slice_progress = evidence_slice;
    let warming = needs_warmup && keep_previous;
    if warming {
        days.sort_by_key(|(day, _)| !migrate.contains(day));
    }
    let mut warmed = 0;
    let mut evidence_at = now;
    let mut scans = BTreeMap::new();
    let mut diagnostics = Vec::new();
    let mut evidence_unreadable_days = Vec::new();
    // Publish each contribution as it finishes so an interrupted migration can resume.
    for (index, (day, _)) in days.into_iter().enumerate() {
        admit()?;
        if slice_progress && index == rotation.len() {
            crate::historical_refresh::record_publication(journal_root, &checked)?;
            return Ok(None);
        }
        // One day's damaged bytes cannot discard every other day's statistics.
        // A day that cannot be scanned contributes nothing and is named with
        // its cause.  A failure caused by the day's content is remembered
        // against a fingerprint of its inputs, so an unchanged damaged day is
        // not read again on every run, and any change to those inputs scans it
        // again, so the failure never outlives a repair.
        let outcome = scan_day_with_checkpoint(
            DayScanRequest {
                journal_root,
                day: &day,
                now,
                system_talent_root,
                apps_root,
                talent_overrides: talent_overrides.as_ref(),
                segment_source: &segments,
                health_source: &health,
                cache_writer,
            },
            use_cache,
            checkpoint,
            &mut pass,
            caches.remove(&day),
            rotation.contains(&day) || (evidence_slice && !slice_progress),
        );
        // Stop/root loss is not damaged evidence and cannot make a successful
        // final document, even when an optional cache publication soft-fails.
        admit()?;
        match outcome {
            Ok(outcome) => {
                if matches!(outcome.cache_status, CacheStatus::SaveFailed { .. }) {
                    // If per-day progress cannot be saved, finish and publish
                    // an observed full sweep rather than retry the same slice forever.
                    slice_progress = false;
                }
                if warming && migrate.contains(&day) && outcome.cache_status == CacheStatus::Saved {
                    warmed += 1;
                    if warmed == crate::refresh::SWEEP_DAYS {
                        // Retain the work claim. A restart or the next quarter-hour tick
                        // resumes using the contributions already published. Unsavable
                        // caches cannot hold the report hostage.
                        if claimed == Claim::None {
                            crate::historical_refresh::record_pending_refresh(
                                journal_root,
                                now,
                                &checked,
                            )?;
                        }
                        return Ok(None);
                    }
                }
                if debug && let CacheStatus::SaveFailed { message } = &outcome.cache_status {
                    diagnostics.push(copy::strings(
                        "journal.cli.stats.day.cache",
                        [("day", &day), ("error", message)],
                    ));
                }
                if let Some(coverage) = &outcome.scan.daily_coverage
                    && let Ok(observed) = Timestamp::from_millisecond(coverage.as_of_ms)
                    && matches!(outcome.cache_status, CacheStatus::Hit)
                {
                    evidence_at = evidence_at.min(observed);
                }
                scans.insert(day, outcome.scan);
            }
            Err(error) => {
                if slice_progress
                    && crate::cache::unreadable_checked_at(
                        &journal_root.join("chronicle").join(&day),
                    )
                    .is_none()
                {
                    slice_progress = false;
                }
                if matches!(
                    error,
                    crate::JournalStatsError::Remembered { .. }
                        | crate::JournalStatsError::UnchangedUnreadable(_)
                ) && let Some(observed) =
                    crate::cache::unreadable_checked_at(&journal_root.join("chronicle").join(&day))
                {
                    evidence_at = evidence_at.min(observed);
                }
                evidence_unreadable_days.push(UnreadableDay {
                    day: day.clone(),
                    cause: error.to_string(),
                    cause_copy: error.stored_cause(),
                });
            }
        }
    }

    let backlog = backlog_reader
        .read_backlog_view(journal_root, now, system_talent_root, apps_root)
        .unwrap_or_else(|_| degraded_backlog_view());
    admit()?;
    let tokens =
        scan_tokens_with_checkpoint(journal_root, now, use_cache, &mut diagnostics, checkpoint)?;
    admit()?;
    evidence_unreadable_days.sort_by(|left, right| left.day.cmp(&right.day));
    let document = assemble_document(
        &scans,
        tokens,
        backlog,
        evidence_at,
        evidence_unreadable_days,
    );
    document.validate().map_err(|error| {
        copy::strings(
            "journal.cli.stats.validate",
            [("error", &error.render(copy::cli_locale()))],
        )
    })?;
    let written = if let Some(checkpoint) = checkpoint {
        document_writer.write_document_checked(
            &journal_root.join("stats.json"),
            &document,
            checkpoint,
        )
    } else {
        document_writer.write_document(&journal_root.join("stats.json"), &document)
    };
    written.map_err(|error| {
        copy::strings(
            "journal.cli.stats.write",
            [("error", &error.render(copy::cli_locale()))],
        )
    })?;
    let observed = solstone_core_time::rfc3339(
        now,
        jiff::tz::Offset::UTC,
        solstone_core_time::Precision::Micros,
        false,
    );
    use solstone_core_system_health::{
        EVIDENCE_OBSERVATION_FILE, EvidenceObservation, HEALTH_OBSERVATION_FILE, HealthObservation,
    };
    // Commit derived views only after the compatibility report succeeds.
    let disk_measured_at = scans.values().filter_map(|day| day.disk_measured_at).min();
    let publish =
        |name: &str| crate::publication::StatsPublication::open(&journal_root.join(name), &checked);
    (|| -> Result<(), crate::JournalStatsError> {
        publish(HEALTH_OBSERVATION_FILE)?.json(
            &HealthObservation::new(&observed, &document.backlog),
            &checked,
        )?;
        publish(EVIDENCE_OBSERVATION_FILE)?.json(
            &EvidenceObservation::new(
                &document.generated_at,
                &document.evidence_unreadable_days,
                &document.segment_fold_failed_days,
            ),
            &checked,
        )?;
        publish("stats-dashboard.json")?
            .json(&document.dashboard(&observed, disk_measured_at), &checked)
    })()
    .map_err(|error| error.render(copy::cli_locale()))?;
    if !debug {
        diagnostics.clear();
    }
    if claimed != Claim::None {
        crate::historical_refresh::record_publication(journal_root, &checked)?;
    }
    Ok(Some((document.day_count, diagnostics)))
}

fn success(stdout: String) -> CliRun {
    CliRun {
        stdout,
        stderr: String::new(),
        exit_code: 0,
    }
}

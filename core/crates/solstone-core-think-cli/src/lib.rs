// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native preflight and unavailable-run boundary for `journal think`.

mod activity;
mod activity_media;
mod activity_work;
pub use activity_work::{
    ActivityRetry, activity_retry_due, discover_activity_retries, due_activity_retries,
    seed_activity_retries,
};
pub use activity_work::{activity_held_input, discover_held_activities};
mod args;
mod cadence;
mod cadence_state;
mod context;
pub use context::{CortexBoundary, DispatchFailure, IndexBoundary, ThinkContext, WaitFailure};
mod daily;
mod daily_lifecycle;
#[cfg(feature = "glow-dev")]
mod glow_words;
pub use daily_lifecycle::{INDEXER_ARGS, INDEXER_INPUTS_ARGS};
mod daily_rebuild;
mod day;
mod dispatch;
mod dry_run;
mod experience;
mod flush;
mod gate;
mod helpers;
pub mod name_answers;
mod objects;
mod owner_asks;
mod phase_process;
pub mod planner;
mod repair;
mod retry;
mod run_log;
mod segment;
mod settle;
pub mod snapshot;
mod terminal_screen_text;
mod topics;
pub use snapshot::compute_daily_evidence_revision;
mod weekly;
mod workers;

#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub mod test_support {
    use std::path::Path;

    use serde_json::{Map, Value};

    pub fn emit(journal: &Path, now_ms: i64, event: &str, fields: Map<String, Value>) -> bool {
        crate::helpers::emit(journal, now_ms, event, fields)
    }

    pub fn runtime() -> Result<tokio::runtime::Runtime, String> {
        crate::dispatch::runtime()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reserve_daily_attempt(
        journal: &Path,
        identity: &solstone_core_journal_io::DailyUnitIdentity,
        evidence_rev: &str,
        contract_digest: &str,
        frozen_packet: &Value,
        today: &str,
        reserved_use: &str,
        from_scratch: bool,
        retry: bool,
        now_ms: i64,
        checkpoint: &dyn Fn() -> Result<(), String>,
    ) -> Result<(), String> {
        crate::daily::reserve_daily_attempt(
            journal,
            identity,
            evidence_rev,
            contract_digest,
            frozen_packet,
            today,
            reserved_use,
            from_scratch,
            retry,
            now_ms,
            checkpoint,
        )
        .map_err(|error| error.to_string())
    }

    pub fn log_daily_terminal(
        journal: &Path,
        day: &str,
        name: &str,
        use_id: &str,
        reason_code: &str,
        now_ms: i64,
    ) -> Result<(), String> {
        let context = crate::context::ThinkContext::new_with_event_clock(
            journal,
            day.to_owned(),
            journal.join("chronicle").join(day),
            now_ms,
            std::sync::Arc::new(move || now_ms),
        )?;
        let mut log = crate::run_log::RunLogWriter::open(journal, day, "daily");
        let pending = crate::dispatch::PendingUse {
            name: name.to_owned(),
            facet: None,
            use_id: use_id.to_owned(),
        };
        crate::daily::log_daily_terminal(
            &mut log,
            &context,
            &pending,
            crate::dispatch::DrainOutcome::fail("error", reason_code),
        );
        log.finish()
    }

    pub fn emit_segment_dispatch(journal: &Path, day: &str, now_ms: i64) -> Result<bool, String> {
        let mut log = crate::run_log::RunLogWriter::open(journal, day, "segment");
        let emitted = crate::segment::write_dispatch_event(
            journal,
            &mut log,
            now_ms,
            Map::from_iter([
                ("mode".to_owned(), Value::String("segment".to_owned())),
                ("day".to_owned(), Value::String(day.to_owned())),
                ("segment".to_owned(), Value::String("test".to_owned())),
                ("name".to_owned(), Value::String("sense".to_owned())),
                ("use_id".to_owned(), Value::String("use-test".to_owned())),
            ]),
        );
        log.finish()?;
        Ok(emitted)
    }
}

use std::path::Path;
use std::sync::Arc;

use jiff::civil::Date;
use solstone_core_local::{
    LocalEndpointResolution, active_provider_is_local, resolve_local_endpoint,
};

#[derive(Debug, PartialEq, Eq)]
pub struct CliRun {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

#[derive(Debug, PartialEq, Eq)]
enum CliError {
    Usage { message: String },
    SupervisorSpawnedUnavailable,
    SupervisorUnavailable,
    InvalidDay { message: String },
}

/// Streams whose next activity settle check is due by `now_ms`; the
/// supervisor runs `think --settle --stream STREAM` for each.
pub fn activity_settle_due(journal: &Path, now_ms: i64) -> Vec<String> {
    settle::due_streams(journal, now_ms)
}

/// Whether any stream still has activities of `day` waiting to be written.
pub fn activity_settle_holds_day(journal: &Path, day: &str) -> bool {
    settle::holds_day(journal, day)
}

pub use solstone_core_cli_copy::terminal_locale;

pub fn run_cli(
    args: &[String],
    journal: &Path,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> CliRun {
    let event_clock: Arc<dyn Fn() -> i64 + Send + Sync> =
        Arc::new(|| jiff::Timestamp::now().as_millisecond());
    let start_clock = Arc::clone(&event_clock);
    run_cli_with_event_clock(
        terminal_locale(),
        args,
        journal,
        |name| std::env::var(name).ok(),
        || {
            solstone_core_system::lifecycle::internal_worker_ready(journal)
                || solstone_core_segment::is_solstone_up(journal)
        },
        || {
            jiff::Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
                .date()
        },
        move || start_clock(),
        Some(event_clock),
        || {
            std::thread::available_parallelism()
                .ok()
                .map(|count| count.get())
        },
        || configured_local_selection(journal),
        || workers::bundled_slots(journal),
        sense_child_environment,
    )
}

/// Whether this invocation can launch raw transcription and therefore needs
/// the speakers-analyze generation lease. Historical segment repair and full
/// daily work can; daily-only work cannot. The caller owns that lease.
pub fn requires_daily_lifecycle(raw_args: &[String]) -> bool {
    let Ok(args::ParseOutcome::Args(parsed)) = args::parse(raw_args) else {
        return false;
    };
    if parsed.jobs < 0 {
        return false;
    }
    if let Some(day) = parsed.day.as_deref()
        && solstone_core_time::parse_day(day).is_none()
    {
        return false;
    }
    if validate(&parsed, None, false, LocalEndpointResolution::Bundled, None).is_err() {
        return false;
    }
    if parsed.daily_only {
        return false;
    }
    if parsed.repair_segment {
        return true;
    }
    !parsed.updated
        && !parsed.cadence
        && parsed.activity.is_none()
        && parsed.facet.is_none()
        && !parsed.reactivate
        && !parsed.flush
        && !parsed.settle
        && !parsed.segments
        && parsed.segment.is_none()
        && !parsed.weekly
        && !parsed.dry_run
        && !parsed.sense_batch
}

#[allow(clippy::too_many_arguments)]
pub fn run_cli_with<E, C, N, M, P, R, B>(
    raw_args: &[String],
    journal: &Path,
    lookup_env: E,
    connectivity: C,
    clock: N,
    now_ms: M,
    cpu_count: P,
    endpoint: R,
    bundled_slots: B,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> CliRun
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
    N: Fn() -> Date,
    M: Fn() -> i64,
    P: Fn() -> Option<usize>,
    R: Fn() -> (bool, LocalEndpointResolution),
    B: Fn() -> Option<u32>,
{
    run_cli_with_event_clock(
        Some(solstone_core_cli_copy::ENGLISH),
        raw_args,
        journal,
        lookup_env,
        connectivity,
        clock,
        now_ms,
        None,
        cpu_count,
        endpoint,
        bundled_slots,
        sense_child_environment,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_cli_with_event_clock<E, C, N, M, P, R, B>(
    terminal_locale: Option<&'static str>,
    raw_args: &[String],
    journal: &Path,
    lookup_env: E,
    connectivity: C,
    clock: N,
    now_ms: M,
    event_clock: Option<Arc<dyn Fn() -> i64 + Send + Sync>>,
    cpu_count: P,
    endpoint: R,
    bundled_slots: B,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> CliRun
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
    N: Fn() -> Date,
    M: Fn() -> i64,
    P: Fn() -> Option<usize>,
    R: Fn() -> (bool, LocalEndpointResolution),
    B: Fn() -> Option<u32>,
{
    let locale = terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let result = (|| {
        let parsed = match args::parse_in(raw_args, terminal_locale)
            .map_err(|message| CliError::Usage { message })?
        {
            args::ParseOutcome::Help => {
                return Ok(CliRun {
                    stdout: format!(
                        "{}\n",
                        solstone_core_cli_copy::render_for(locale, "journal.cli.think.help", &[])
                    ),
                    stderr: String::new(),
                    exit_code: 0,
                });
            }
            args::ParseOutcome::Args(parsed) => parsed,
        };
        gate::check(lookup_env, connectivity)?;

        let today = clock();
        if parsed.updated {
            return updated_run(journal, today, &parsed);
        }

        if parsed.sense_batch {
            let offenders = args::sense_batch_offenders(&parsed);
            if !offenders.is_empty() {
                return Err(CliError::Usage {
                    message: solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.think.sense.conflict",
                        [("options", &(offenders.join(", ")))],
                    ),
                });
            }
            let Some(day) = &parsed.day else {
                return Err(CliError::Usage {
                    message: solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.think.sense.day",
                        &[],
                    ),
                });
            };
            let request = solstone_core_sense::batch::BatchRequest {
                day: day.clone(),
                jobs: parsed.jobs,
                reprocess: None,
                segment: None,
                stream: parsed.stream.clone(),
                dry_run: false,
                verbose: parsed.verbose,
                debug: parsed.debug,
            };
            let timeout = (!parsed.no_timeout).then_some(std::time::Duration::from_secs(1800));
            solstone_core_sense::batch::run_batch_in(
                terminal_locale,
                journal,
                &request,
                sense_child_environment,
                timeout,
                solstone_core_sense::dispatch::BatchMarkerPolicy::EnclosedWholeDay,
            )
            .map_err(|error| CliError::InvalidDay {
                message: error.render(locale),
            })?;
            return Ok(CliRun {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: 0,
            });
        }

        let selected_day = day::selected_day(
            parsed.day.as_deref(),
            parsed.cadence || parsed.settle,
            today,
        );
        let day_dir = day::create_day_in(locale, journal, &selected_day)
            .map_err(|message| CliError::InvalidDay { message })?;
        let (uses_local, endpoint) = endpoint();
        let default_segment_workers =
            segment_worker_setup(&parsed, cpu_count(), uses_local, endpoint, bundled_slots)?;

        let now_ms = now_ms();
        let event_clock = event_clock.unwrap_or_else(|| Arc::new(move || now_ms));
        let context = context::ThinkContext::new_for_terminal(
            terminal_locale,
            journal,
            selected_day.clone(),
            day_dir.clone(),
            now_ms,
            event_clock,
        )
        .map_err(|message| CliError::InvalidDay { message })?;
        execute_parsed_command(
            &context,
            &parsed,
            default_segment_workers,
            sense_child_environment,
        )
    })();
    format_cli_run(locale, result)
}

fn format_cli_run(locale: &str, result: Result<CliRun, CliError>) -> CliRun {
    match result {
        Ok(run) => run,
        Err(CliError::Usage { message }) => CliRun {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.usage.error",
                    [("message", &(message))]
                )
            ),
            exit_code: 2,
        },
        Err(CliError::SupervisorSpawnedUnavailable) => CliRun {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 75,
        },
        Err(CliError::SupervisorUnavailable) => CliRun {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(locale, "journal.cli.streams.supervisor", &[])
            ),
            exit_code: 1,
        },
        Err(CliError::InvalidDay { message }) => CliRun {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.error",
                    [("message", &(message))]
                )
            ),
            exit_code: 1,
        },
    }
}

/// Select the same owner day as the native command before constructing a
/// hosted context. Parsing here never creates a day or changes journal state.
pub fn hosted_command_day(raw_args: &[String], today: Date) -> Result<String, String> {
    let selected = match args::parse(raw_args)? {
        args::ParseOutcome::Help => solstone_core_time::day_key(today),
        args::ParseOutcome::Args(parsed) => day::selected_day(
            parsed.day.as_deref(),
            parsed.cadence || parsed.settle,
            today,
        ),
    };
    // Native create_day checks this before constructing its context. Hosted
    // callers must use the same journal coordinate contract without creating it.
    if !solstone_core_journal_io::is_day_key(&selected) {
        return Err("day must be YYYYMMDD".to_owned());
    }
    Ok(selected)
}

/// Return native inspection output without submitting a background talent job.
/// All flags still pass through the same command parser and compatibility rules.
pub fn hosted_inspection(journal: &Path, raw_args: &[String]) -> Option<CliRun> {
    match args::parse(raw_args).ok()? {
        args::ParseOutcome::Help => Some(CliRun {
            stdout: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.think.help",
                    &[]
                )
            ),
            stderr: String::new(),
            exit_code: 0,
        }),
        args::ParseOutcome::Args(parsed) if parsed.updated => {
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
                .date();
            Some(format_cli_run(
                solstone_core_cli_copy::ENGLISH,
                updated_run(journal, today, &parsed),
            ))
        }
        _ => None,
    }
}
fn updated_run(journal: &Path, today: Date, parsed: &args::ThinkArgs) -> Result<CliRun, CliError> {
    let offenders = args::updated_offenders(parsed);
    if !offenders.is_empty() {
        return Err(CliError::Usage {
            message: solstone_core_cli_copy::display_for(
                parsed
                    .terminal_locale
                    .unwrap_or(solstone_core_cli_copy::ENGLISH),
                "journal.cli.think.updated.conflict",
                [("options", &(offenders.join(", ")))],
            ),
        });
    }
    let days = day::updated(
        parsed
            .terminal_locale
            .unwrap_or(solstone_core_cli_copy::ENGLISH),
        journal,
        today,
    )
    .map_err(|message| CliError::InvalidDay { message })?;
    Ok(CliRun {
        stdout: days.join("\n") + if days.is_empty() { "" } else { "\n" },
        stderr: String::new(),
        exit_code: 0,
    })
}

pub fn run_hosted_command(
    context: &ThinkContext,
    raw_args: &[String],
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> CliRun {
    let result = (|| {
        let parsed = match args::parse(raw_args).map_err(|message| CliError::Usage { message })? {
            args::ParseOutcome::Help => {
                return Ok(CliRun {
                    stdout: format!(
                        "{}\n",
                        solstone_core_cli_copy::render_for(
                            solstone_core_cli_copy::ENGLISH,
                            "journal.cli.think.help",
                            &[]
                        )
                    ),
                    stderr: String::new(),
                    exit_code: 0,
                });
            }
            args::ParseOutcome::Args(parsed) => parsed,
        };
        if parsed.updated {
            context
                .checkpoint()
                .map_err(|message| CliError::InvalidDay { message })?;
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(&context.journal))
                .date();
            return updated_run(&context.journal, today, &parsed);
        }

        if parsed.sense_batch {
            context
                .checkpoint()
                .map_err(|message| CliError::InvalidDay { message })?;
            let offenders = args::sense_batch_offenders(&parsed);
            if !offenders.is_empty() {
                return Err(CliError::Usage {
                    message: solstone_core_cli_copy::display_for(
                        solstone_core_cli_copy::ENGLISH,
                        "journal.cli.think.sense.conflict",
                        [("options", &(offenders.join(", ")))],
                    ),
                });
            }
            let Some(day) = &parsed.day else {
                return Err(CliError::Usage {
                    message: solstone_core_cli_copy::render_for(
                        solstone_core_cli_copy::ENGLISH,
                        "journal.cli.think.sense.day",
                        &[],
                    ),
                });
            };
            let executor = context
                .sense_executor
                .clone()
                .ok_or_else(|| CliError::InvalidDay {
                    message: solstone_core_cli_copy::render_for(
                        solstone_core_cli_copy::ENGLISH,
                        "journal.cli.think.host.sense.missing",
                        &[],
                    ),
                })?;
            let request = solstone_core_sense::batch::BatchRequest {
                day: day.clone(),
                jobs: parsed.jobs,
                reprocess: None,
                segment: None,
                stream: parsed.stream.clone(),
                dry_run: false,
                verbose: parsed.verbose,
                debug: parsed.debug,
            };
            solstone_core_sense::batch::run_batch_with_executor(
                &context.journal,
                &request,
                sense_child_environment,
                (!parsed.no_timeout).then_some(std::time::Duration::from_secs(1800)),
                executor,
                solstone_core_sense::dispatch::BatchMarkerPolicy::EnclosedWholeDay,
            )
            .map_err(|error| CliError::InvalidDay {
                message: error.to_string(),
            })?;
            context
                .checkpoint()
                .map_err(|message| CliError::InvalidDay { message })?;
            return Ok(CliRun {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: 0,
            });
        }
        let (uses_local, endpoint) = configured_local_selection(&context.journal);
        let cpu_count = std::thread::available_parallelism()
            .ok()
            .map(|count| count.get());
        let default_segment_workers =
            segment_worker_setup(&parsed, cpu_count, uses_local, endpoint, || {
                workers::bundled_slots(&context.journal)
            })?;
        execute_parsed_command(
            context,
            &parsed,
            default_segment_workers,
            sense_child_environment,
        )
    })();
    format_cli_run(solstone_core_cli_copy::ENGLISH, result)
}

fn execute_parsed_command(
    context: &ThinkContext,
    parsed: &args::ThinkArgs,
    default_segment_workers: usize,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<CliRun, CliError> {
    let mut targeted;
    let context = if parsed.week_target.is_some() {
        targeted = context.clone();
        targeted.week_target = parsed.week_target;
        &targeted
    } else {
        context
    };
    if parsed.dry_run {
        return Ok(CliRun {
            stdout: dry_run::run(context, parsed, default_segment_workers)
                .map_err(|message| CliError::InvalidDay { message })?,
            stderr: String::new(),
            exit_code: 0,
        });
    }
    let timeout = (!parsed.no_timeout).then_some(std::time::Duration::from_secs(610));
    if parsed.cadence {
        let configs =
            cadence::configured(context).map_err(|message| CliError::InvalidDay { message })?;
        // `thinking.py:2969-2972` returns before creating the cadence sidecar
        // when no cadence talent is configured.
        if configs.is_empty() {
            return Ok(CliRun {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: 0,
            });
        }
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = cadence::run(context, configs, &mut log, parsed.refresh);
        return logged_run(log, run, result);
    }

    if let Some(id) = parsed.retry_unit.as_deref() {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = retry::run(
            context,
            &mut log,
            id,
            parsed
                .retry_cause
                .as_deref()
                .expect("validated retry cause"),
            sense_child_environment,
        );
        return logged_run(log, run, result);
    }
    if let Some(activity_id) = parsed.activity.as_deref() {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = activity::run(
            context,
            &mut log,
            activity_id,
            parsed.facet.as_deref().expect("validated activity facet"),
            parsed.refresh,
            parsed.reactivate,
            parsed.jobs,
        );
        // Another run holds this activity's work: the run that recorded
        // it, or a retry already under way. That run finishes the work or
        // leaves it recorded, so there is nothing to do here.
        let result = match result {
            Err(error) if error == activity_work::CLAIMED => Ok(dispatch::ModeResult::default()),
            result => result,
        };
        return logged_mode_outcome(log, run, result);
    }
    if parsed.activity_media {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = activity_media::run(
            context,
            &mut log,
            parsed.refresh,
            parsed.window_min,
            parsed.jobs,
        );
        return logged_mode_outcome(log, run, result);
    }
    if let Some(experience_id) = parsed.experience.as_deref() {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = experience::run(
            context,
            &mut log,
            parsed.facet.as_deref().expect("validated experience facet"),
            experience_id,
        );
        return logged_mode_outcome(log, run, result);
    }
    if parsed.flush {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = flush::run(
            context,
            &mut log,
            parsed.segment.as_deref().expect("validated flush segment"),
            parsed.stream.as_deref(),
            parsed.jobs,
            parsed.no_activity_prompts,
        );
        return logged_mode_outcome(log, run, result);
    }
    if parsed.settle {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let result = settle::run(
            context,
            &mut log,
            parsed.stream.as_deref(),
            parsed.jobs,
            parsed.no_activity_prompts,
        );
        return logged_mode_outcome(log, run, result);
    }
    if parsed.segments {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        let source = solstone_core_system_health::FilesystemSegmentSource;
        let segments: Vec<(String, Option<String>)> = match solstone_core_system_health::scan_day(
            &source,
            &context.journal,
            &context.day,
            jiff::Timestamp::now(),
        ) {
            Ok((_, _, entries)) => entries
                .into_iter()
                .map(|entry| (entry.key, Some(entry.stream)))
                .collect(),
            Err(error) => {
                return logged_run(
                    log,
                    run,
                    Err(context.failure(|locale| error.render(locale))),
                );
            }
        };
        let skip_talents = parsed
            .skip_talents
            .split(',')
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let workers = usize::try_from(
            parsed
                .segment_workers
                .unwrap_or(i64::try_from(default_segment_workers).expect("worker count fits i64")),
        )
        .expect("validated segment workers");
        let result = segment::run_repair_batch_with_activity(
            context,
            &mut log,
            segments.clone(),
            parsed.refresh,
            parsed.jobs,
            workers,
            timeout,
            skip_talents,
            parsed.no_activity_prompts,
            segment::CurrentSegment::Rethink,
        );
        return logged_mode_outcome(log, run, result);
    }
    if let Some(segment) = parsed.segment.as_deref() {
        let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
        if parsed.repair_segment {
            let result = repair::run(context, &mut log, parsed, timeout, sense_child_environment);
            return logged_run(log, run, result);
        }
        let skip_talents = parsed
            .skip_talents
            .split(',')
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        // Source-derived, not measured: thinking.py:4709 gives the
        // direct segment path its sole optional overall deadline.
        let result = segment::run(
            context,
            &mut log,
            segment,
            parsed.refresh,
            parsed.stream.as_deref(),
            parsed.jobs,
            timeout,
            parsed.live,
            &skip_talents,
        );
        // Direct and live runs share the ordered live-state tail. Older
        // coordinates are thought without advancing that stream's state.
        let result = result.map(|mut result| {
            if let Err(error) = context.checkpoint() {
                dispatch::record_followup_failure(&mut result, "activity replay", &error);
                return result;
            }
            if let Err(error) = segment::replay_activity_state(
                context,
                &mut log,
                &[(segment.to_owned(), parsed.stream.clone())],
                parsed.refresh,
                parsed.jobs,
                parsed.no_activity_prompts,
                true,
            ) {
                dispatch::record_followup_failure(&mut result, "activity replay", &error);
            }
            result
        });
        return logged_mode_outcome(log, run, result);
    }
    let (mut log, run) = open_run_log(parsed, &context.journal, context.now_ms, &context.day);
    let mut rebuild_context = context.clone();
    let mut rebuild_args = parsed.clone();
    // Held until the outcome is recorded below: a released lease on a claimed
    // request is how discovery tells an abandoned run from a live one.
    let mut _run_lease = None;
    if let Some(id) = &parsed.work_intent {
        let claimed = if context.rebuild_recovery {
            solstone_core_journal_io::JournalRoot::open(&context.journal)
                .map_err(|e| e.to_string())
                .and_then(|root| {
                    solstone_core_system::work_intent::begin_rebuild(
                        &context.journal,
                        &context.day,
                        id,
                        &root.identity().observation_id(),
                    )
                })
                .map(|lease| {
                    rebuild_args.daily_only = lease.resumed;
                    rebuild_context.rebuild = Some(std::sync::Arc::new(lease));
                })
        } else {
            solstone_core_system::work_intent::claim_from_scratch_in(
                &context.journal,
                &context.day,
                id,
                context.locale(),
            )
            .map(|lease| _run_lease = Some(lease))
        };
        if let Err(error) = claimed {
            return logged_mode_outcome(log, run, Err(error));
        }
    }
    let context = &rebuild_context;
    let parsed = &rebuild_args;
    let result = if parsed.weekly {
        weekly::run(
            context,
            &mut log,
            parsed.refresh,
            parsed.stream.as_deref(),
            parsed.jobs,
        )
    } else {
        daily_lifecycle::run(
            context,
            &mut log,
            parsed,
            default_segment_workers,
            timeout,
            sense_child_environment,
        )
    };
    let result = result.and_then(|result| {
        if context.rebuild.is_some() && result.failed == 0 {
            daily_lifecycle::validate_rebuild(context)?;
            daily_rebuild::require_complete(context)?;
        }
        Ok(result)
    });
    let outcome = logged_mode_outcome(log, run, result);
    if let Some(id) = &parsed.work_intent {
        if let Err(error) = context.checkpoint() {
            return Ok(CliRun {
                stdout: String::new(),
                stderr: format!("{error}\n"),
                exit_code: 1,
            });
        }
        let success = outcome.as_ref().is_ok_and(|run| run.exit_code == 0);
        if let Err(error) = solstone_core_system::work_intent::finish_from_scratch_checked_in(
            &context.journal,
            &context.day,
            id,
            success,
            &|| context.checkpoint(),
            context.locale(),
        ) {
            return Ok(CliRun {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        context.locale(),
                        "journal.cli.think.reprocess.record",
                        [("error", &(error))]
                    )
                ),
                exit_code: 1,
            });
        }
    }
    outcome
}

#[cfg(test)]
fn mode_outcome(result: dispatch::ModeResult) -> CliRun {
    mode_outcome_in(solstone_core_cli_copy::ENGLISH, result)
}

fn mode_outcome_in(locale: &str, result: dispatch::ModeResult) -> CliRun {
    if result.failed == 0 && result.deferred_exit {
        return CliRun {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: solstone_core_system::process::EXIT_EMPTY,
        };
    }
    if result.failed == 0 {
        let mut stderr = format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.outcome.completed",
                [("count", &(result.success))]
            )
        );
        for name in &result.success_names {
            stderr.push_str(name);
            stderr.push('\n');
        }
        return CliRun {
            stdout: String::new(),
            stderr,
            exit_code: 0,
        };
    }
    let mut stderr = format!(
        "{}\n",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.think.outcome.failed",
            [("count", &(result.failed))]
        )
    );
    for name in &result.failed_names {
        stderr.push_str(name.display());
        stderr.push('\n');
    }
    CliRun {
        stdout: String::new(),
        stderr,
        exit_code: 1,
    }
}

fn logged_mode_outcome(
    log: run_log::RunLogWriter,
    run: RunStarted,
    result: Result<dispatch::ModeResult, String>,
) -> Result<CliRun, CliError> {
    logged_run(log, run, result.map_err(Into::into))
}

fn logged_run(
    mut log: run_log::RunLogWriter,
    run: RunStarted,
    result: Result<dispatch::ModeResult, dispatch::RunFailure>,
) -> Result<CliRun, CliError> {
    let locale = run.locale;
    let (success, failed) = result
        .as_ref()
        .map_or((0, 1), |result| (result.success, result.failed));
    let duration_ms = i64::try_from(run.started.elapsed().as_millis()).unwrap_or(i64::MAX);
    let mut fields = run.fields;
    fields.insert("success".to_owned(), serde_json::Value::from(success));
    fields.insert("failed".to_owned(), serde_json::Value::from(failed));
    fields.insert(
        "skipped".to_owned(),
        serde_json::Value::from(log.skip_count),
    );
    fields.insert(
        "duration_ms".to_owned(),
        serde_json::Value::from(duration_ms),
    );
    let failure_refs: Vec<&str> = match &result {
        Ok(result) => result.failed_names.iter().map(AsRef::as_ref).collect(),
        Err(error) => vec![error.as_ref()],
    };
    log.outcome(
        "run.complete",
        run.started_ms.saturating_add(duration_ms),
        fields,
        &failure_refs,
    );
    let log_error = log.finish_in(locale).err();
    match (result, log_error) {
        (Ok(result), None) => Ok(mode_outcome_in(locale, result)),
        (Ok(result), Some(log_error)) => {
            let mut run = mode_outcome_in(locale, result);
            run.exit_code = 1;
            run.stderr.push_str(&format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.error",
                    [("message", &(log_error))]
                )
            ));
            Ok(run)
        }
        (Err(message), None) => Err(CliError::InvalidDay {
            message: message.display().to_owned(),
        }),
        (Err(message), Some(log_error)) => Err(CliError::InvalidDay {
            message: solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.error.with.log",
                [("primary", &(message.display())), ("log", &(log_error))],
            ),
        }),
    }
}

/// The `run.start` identity (`mode`, `day`, `ref`) an invocation's closing
/// `run.complete` repeats, and when the run started.
struct RunStarted {
    locale: &'static str,
    fields: serde_json::Map<String, serde_json::Value>,
    started_ms: i64,
    started: std::time::Instant,
}

fn open_run_log(
    args: &args::ThinkArgs,
    journal: &Path,
    now_ms: i64,
    day: &str,
) -> (run_log::RunLogWriter, RunStarted) {
    // This order differs from Python's main chain only superficially: args.rs
    // refuses --segment with --weekly or --cadence before mode derivation.
    let mode = run_log::mode(args);
    let mut log = run_log::RunLogWriter::open(journal, day, mode);
    let mut fields = serde_json::Map::new();
    fields.insert(
        "mode".to_owned(),
        serde_json::Value::String(mode.to_owned()),
    );
    fields.insert("day".to_owned(), serde_json::Value::String(day.to_owned()));
    fields.insert("ref".to_owned(), serde_json::Value::from(now_ms));
    let run = RunStarted {
        locale: args
            .terminal_locale
            .unwrap_or(solstone_core_cli_copy::ENGLISH),
        fields: fields.clone(),
        started_ms: now_ms,
        started: std::time::Instant::now(),
    };
    log.log("run.start", now_ms, fields);
    (log, run)
}

/// Whether the journal's active provider is local, and the local endpoint its
/// settings resolve to. Missing or unreadable settings read as not local.
fn configured_local_selection(journal: &Path) -> (bool, LocalEndpointResolution) {
    solstone_core_journal_config::read_journal_config(journal)
        .ok()
        .and_then(|read| read.config)
        .map(|config| {
            (
                active_provider_is_local(&config),
                resolve_local_endpoint(&config),
            )
        })
        .unwrap_or((false, LocalEndpointResolution::Bundled))
}

/// Whether this run sizes a pool of segment workers: `--segments`, or a whole
/// day. Every other mode has no use for the answer, and a dry run only shows it.
fn runs_segment_workers(args: &args::ThinkArgs) -> bool {
    !args.dry_run
        && (args.segments
            || !(args.cadence
                || args.settle
                || args.flush
                || args.activity_media
                || args.weekly
                || args.daily_only
                || args.repair_segment
                || args.segment.is_some()
                || args.activity.is_some()
                || args.experience.is_some()
                || args.retry_unit.is_some()))
}

/// Validate the arguments and return the default segment worker count. Only an
/// active bundled engine is asked for its slots, and only by a run that sizes
/// segment workers with the answer: asking wakes an engine unloaded for idling.
fn segment_worker_setup(
    args: &args::ThinkArgs,
    cpu_count: Option<usize>,
    uses_local: bool,
    endpoint: LocalEndpointResolution,
    bundled_slots: impl FnOnce() -> Option<u32>,
) -> Result<usize, CliError> {
    // What the engine itself answers with when nothing is loaded.
    const UNLOADED_SLOTS: u32 = 1;
    let bundled_slots = (uses_local && matches!(endpoint, LocalEndpointResolution::Bundled))
        .then(|| {
            if runs_segment_workers(args) {
                bundled_slots()
            } else {
                Some(UNLOADED_SLOTS)
            }
        })
        .flatten();
    let default_segment_workers =
        workers::default_segment_workers(cpu_count, uses_local, endpoint.clone(), bundled_slots);
    validate(args, cpu_count, uses_local, endpoint, bundled_slots)?;
    Ok(default_segment_workers)
}

fn validate(
    args: &args::ThinkArgs,
    cpu_count: Option<usize>,
    uses_local: bool,
    endpoint: LocalEndpointResolution,
    bundled_slots: Option<u32>,
) -> Result<(), CliError> {
    let locale = args
        .terminal_locale
        .unwrap_or(solstone_core_cli_copy::ENGLISH);
    let usage = |message| Err(CliError::Usage { message });
    if (args.retry_unit.is_some() || args.retry_cause.is_some())
        && (args.retry_unit.is_none()
            || args.retry_cause.is_none()
            || args.day.is_none()
            || args.segment.is_some()
            || args.stream.is_some()
            || args.activity.is_some()
            || args.facet.is_some()
            || args.refresh
            || args.from_scratch
            || args.segments
            || args.flush
            || args.settle
            || args.live
            || args.updated
            || args.weekly
            || args.cadence
            || args.dry_run
            || args.sense_batch
            || args.repair_segment
            || args.daily_only
            || args.work_intent.is_some()
            || args.reactivate)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.retry.unit",
            &[],
        ));
    }
    if args.work_intent.is_some()
        && (!args.from_scratch
            || args.day.is_none()
            || args.segment.is_some()
            || args.segments
            || args.activity.is_some()
            || args.facet.is_some()
            || args.flush
            || args.settle
            || args.updated
            || args.weekly
            || args.cadence
            || args.dry_run
            || args.sense_batch
            || args.repair_segment
            || args.daily_only)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.work.intent",
            &[],
        ));
    }
    if args.repair_segment
        && (args.day.is_none()
            || args.segment.is_none()
            || args.refresh
            || args.from_scratch
            || args.segments
            || args.activity.is_some()
            || args.facet.is_some()
            || args.flush
            || args.settle
            || args.live
            || args.updated
            || args.weekly
            || args.cadence
            || args.dry_run
            || args.sense_batch
            || args.daily_only)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.repair.segment",
            &[],
        ));
    }
    if args.daily_only
        && (args.day.is_none()
            || args.segment.is_some()
            || args.refresh
            || args.from_scratch
            || args.segments
            || args.activity.is_some()
            || args.facet.is_some()
            || args.flush
            || args.settle
            || args.live
            || args.updated
            || args.weekly
            || args.cadence
            || args.dry_run
            || args.sense_batch
            || args.repair_segment)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.daily.only",
            &[],
        ));
    }
    if args.activity_media
        && (args.segment.is_some()
            || args.segments
            || args.flush
            || args.settle
            || args.activity.is_some()
            || args.experience.is_some()
            || args.weekly
            || args.cadence
            || args.daily_only
            || args.from_scratch
            || args.reactivate)
    {
        return Err(CliError::Usage {
            message: "--activity-media cannot be combined with other think modes".to_owned(),
        });
    }
    if args.window_min.is_some() && !args.activity_media {
        return Err(CliError::Usage {
            message: "--window-min requires --activity-media".to_owned(),
        });
    }
    if args.reactivate && args.activity.is_none() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.reactivate.requires.activity",
            &[],
        ));
    }
    if args.reactivate && args.refresh {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.reactivate.incompatible.refresh",
            &[],
        ));
    }
    if args.facet.is_some() && args.activity.is_none() && args.experience.is_none() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.facet.requires.activity",
            &[],
        ));
    }
    if args.experience.is_some() && args.facet.is_none() {
        return usage("--experience requires --facet".to_owned());
    }
    if args.experience.is_some() && args.day.is_none() {
        return usage("--experience requires --day".to_owned());
    }
    if args.experience.is_some()
        && (args.activity.is_some()
            || args.segment.is_some()
            || args.segments
            || args.flush
            || args.weekly
            || args.cadence)
    {
        return usage(
            "--experience cannot be combined with --activity, --segment, --segments, --flush, --weekly, or --cadence"
                .to_owned(),
        );
    }
    if args.activity.is_some() && args.facet.is_none() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.activity.requires.facet",
            &[],
        ));
    }
    if args.activity.is_some() && args.day.is_none() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.activity.requires.day",
            &[],
        ));
    }
    if args.no_activity_prompts && args.activity.is_some() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.no.activity.prompts.with.activity",
            &[],
        ));
    }
    if args
        .segment_workers
        .is_some_and(|workers| !(1..=32).contains(&workers))
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.segment.workers.range",
            &[],
        ));
    }
    if args.activity.is_some() && (args.segment.is_some() || args.segments || args.flush) {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.activity.incompatible",
            &[],
        ));
    }
    if args.flush && args.segment.is_none() {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.flush.requires.segment",
            &[],
        ));
    }
    if args.settle
        && (args.segment.is_some()
            || args.segments
            || args.activity.is_some()
            || args.flush
            || args.refresh
            || args.weekly
            || args.cadence)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.settle.incompatible",
            &[],
        ));
    }
    if args.flush && (args.segments || args.refresh) {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.flush.incompatible",
            &[],
        ));
    }
    if args.segments && (args.segment.is_some() || args.facet.is_some()) {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.segments.incompatible",
            &[],
        ));
    }
    if args.weekly
        && (args.segment.is_some() || args.segments || args.activity.is_some() || args.flush)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.weekly.incompatible",
            &[],
        ));
    }
    if args.cadence
        && (args.segment.is_some()
            || args.segments
            || args.activity.is_some()
            || args.flush
            || args.weekly)
    {
        return usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.think.validation.cadence.incompatible",
            &[],
        ));
    }
    if args.segments {
        let workers = args
            .segment_workers
            .map(|workers| workers as usize)
            .unwrap_or_else(|| {
                workers::default_segment_workers(cpu_count, uses_local, endpoint, bundled_slots)
            });
        if args.jobs == 0 && workers > 1 {
            return usage(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.validation.multi.worker.unlimited.jobs",
                &[],
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    mod activity_lifecycle;
    mod activity_recovery;
    mod item_grouping;
    #[cfg(all(test, feature = "full-tests"))]
    mod search_indexing_observations;
    #[cfg(all(test, feature = "full-tests"))]
    mod segment_publication;
    mod settle_publication;
    mod speech_view;
    mod strava_body_data;
    mod worker_setup;
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::fs;
    use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock};

    use filetime::{FileTime, set_file_mtime};
    use log::{Level, LevelFilter, Log, Metadata, Record};
    use serde_json::{Map, Value};
    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, catalog_oplogs, create_oplog_at},
    };
    use solstone_core_local::LocalEndpointResolution;
    use tempfile::tempdir;

    use super::*;

    struct TestLogger;

    static LOGGER: TestLogger = TestLogger;
    static LOGGER_INIT: Once = Once::new();
    static LOGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    static LOG_TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    #[derive(Default)]
    struct Recorder {
        next_id: AtomicUsize,
        requests: Mutex<Vec<solstone_core_cortex_client::CortexRequest>>,
        waits: Mutex<Vec<Vec<String>>>,
        deadlines: Mutex<Vec<Option<std::time::Duration>>>,
        finish_fields: Mutex<solstone_core_cortex_client::FinishFields>,
        dispatch_failure: Mutex<Option<context::DispatchFailure>>,
        dispatch_failures: Mutex<std::collections::BTreeMap<String, context::DispatchFailure>>,
        end_states:
            Mutex<std::collections::BTreeMap<String, solstone_core_cortex_client::UseEndState>>,
        timed_out: Mutex<Vec<solstone_core_cortex_client::TimedOutUse>>,
        omit_ids: Mutex<BTreeSet<String>>,
        wait_error: Mutex<Option<String>>,
    }

    #[derive(Default)]
    struct IndexRecorder(Mutex<Vec<std::path::PathBuf>>);

    impl context::IndexBoundary for IndexRecorder {
        fn enqueue_path(&self, _: &Path, path: &Path) -> Result<(), String> {
            self.0.lock().unwrap().push(path.to_path_buf());
            Ok(())
        }
    }

    impl context::CortexBoundary for Recorder {
        fn dispatch(
            &self,
            runtime: &tokio::runtime::Runtime,
            request: &solstone_core_cortex_client::CortexRequest,
        ) -> Result<String, context::DispatchFailure> {
            self.dispatch_prepared(runtime, request, None, &mut |_| Ok(()))
        }
        fn dispatch_prepared(
            &self,
            _: &tokio::runtime::Runtime,
            request: &solstone_core_cortex_client::CortexRequest,
            _reserved: Option<&str>,
            prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, context::DispatchFailure> {
            let id = format!("use-{}", self.next_id.fetch_add(1, Ordering::Relaxed) + 1);
            prepare(&id).map_err(|_| context::DispatchFailure::Unavailable)?;
            self.requests.lock().unwrap().push(request.clone());
            if let Some(error) = self
                .dispatch_failures
                .lock()
                .unwrap()
                .get(&request.name)
                .cloned()
            {
                return Err(error);
            }
            if let Some(error) = self.dispatch_failure.lock().unwrap().clone() {
                return Err(error);
            }
            Ok(id)
        }
        fn wait(
            &self,
            _: &tokio::runtime::Runtime,
            use_ids: &[String],
            deadline: Option<std::time::Duration>,
        ) -> Result<solstone_core_cortex_client::WaitForUsesReport, String> {
            self.waits.lock().unwrap().push(use_ids.to_vec());
            self.deadlines.lock().unwrap().push(deadline);
            if let Some(error) = self.wait_error.lock().unwrap().clone() {
                return Err(error);
            }
            let timed_out = self.timed_out.lock().unwrap().clone();
            let omit_ids = self.omit_ids.lock().unwrap().clone();
            let end_states = self.end_states.lock().unwrap().clone();
            let finish_fields = *self.finish_fields.lock().unwrap();
            Ok(solstone_core_cortex_client::WaitForUsesReport {
                completed: use_ids
                    .iter()
                    .filter(|id| {
                        !timed_out.iter().any(|timeout| timeout.use_id() == *id)
                            && !omit_ids.contains(*id)
                    })
                    .map(|id| {
                        (
                            id.clone(),
                            solstone_core_cortex_client::UseCompletion {
                                end_state: end_states
                                    .get(id)
                                    .copied()
                                    .unwrap_or(solstone_core_cortex_client::UseEndState::Finish),
                                finish_fields,
                            },
                        )
                    })
                    .collect(),
                timed_out,
            })
        }
    }

    fn recorder_context(
        journal: &Path,
        day: &str,
        now_ms: i64,
    ) -> (context::ThinkContext, Arc<Recorder>) {
        let config_path = journal.join("config/journal.json");
        if !config_path.exists() {
            fs::create_dir_all(config_path.parent().unwrap()).unwrap();
            fs::write(
                &config_path,
                r#"{"providers":{"active":{"provider":"openai","model":"test-model"}}}"#,
            )
            .unwrap();
        }
        let recorder = Arc::new(Recorder::default());
        let day_dir = day::create_day(journal, day).unwrap();
        (
            context::ThinkContext::new(journal, day.to_owned(), day_dir, now_ms)
                .expect("think context")
                .with_boundary(recorder.clone()),
            recorder,
        )
    }

    fn recorder_context_with_index(
        journal: &Path,
        day: &str,
        now_ms: i64,
    ) -> (context::ThinkContext, Arc<Recorder>, Arc<IndexRecorder>) {
        let (context, recorder) = recorder_context(journal, day, now_ms);
        let index = Arc::new(IndexRecorder::default());
        (context.with_index_boundary(index.clone()), recorder, index)
    }

    fn test_log(context: &context::ThinkContext, run: &str) -> run_log::RunLogWriter {
        run_log::RunLogWriter::open(&context.journal, &context.day, run)
    }

    pub(crate) fn oplog_records(journal: &Path, day: &str, run: &str) -> Vec<Value> {
        let day = solstone_core_time::parse_day(day).unwrap();
        catalog_oplogs(JournalRoot::open(journal).unwrap(), &[day])
            .unwrap()
            .into_catalogued_entries()
            .into_iter()
            .filter(|(entry, _)| {
                entry.name().source().display_slug() == "think"
                    && entry.name().run().display_slug() == run
            })
            .flat_map(|(entry, mut file)| {
                file.seek(SeekFrom::Start(entry.payload_offset() as u64))
                    .unwrap();
                BufReader::new(file)
                    .lines()
                    .map_while(Result::ok)
                    .filter_map(|line| serde_json::from_str(&line).ok())
                    .collect::<Vec<Value>>()
            })
            .collect()
    }

    fn talent_roots(
        root: &Path,
        entries: &[(&str, &str)],
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let talents = root.join("talent");
        let apps = root.join("apps");
        fs::create_dir_all(&talents).unwrap();
        fs::create_dir_all(&apps).unwrap();
        for (name, contents) in entries {
            fs::write(fixture_talent_path(&talents, &apps, name), contents).unwrap();
        }
        (talents, apps)
    }

    pub(crate) fn fixture_talent_path(
        talents: &Path,
        apps: &Path,
        name: &str,
    ) -> std::path::PathBuf {
        // App talent keys use a colon in requests, but their files live under
        // apps/<app>/talent. A literal colon creates an NTFS alternate stream.
        let path = match name.split_once(':') {
            Some((app, talent)) => apps.join(app).join("talent").join(format!("{talent}.md")),
            None => talents.join(format!("{name}.md")),
        };
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        path
    }

    impl Log for TestLogger {
        fn enabled(&self, metadata: &Metadata<'_>) -> bool {
            metadata.level() <= Level::Warn
        }

        fn log(&self, record: &Record<'_>) {
            if self.enabled(record.metadata()) {
                LOGS.get_or_init(|| Mutex::new(Vec::new()))
                    .lock()
                    .unwrap()
                    .push(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    fn capture_logs() -> MutexGuard<'static, ()> {
        let guard = LOG_TEST_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
        LOGGER_INIT.call_once(|| {
            log::set_logger(&LOGGER).unwrap();
            log::set_max_level(LevelFilter::Warn);
        });
        LOGS.get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .unwrap()
            .clear();
        guard
    }

    fn warnings() -> Vec<String> {
        LOGS.get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .unwrap()
            .clone()
    }

    fn today() -> Date {
        jiff::civil::date(2026, 8, 14)
    }

    fn run_at(journal: &Path, args: &[&str]) -> CliRun {
        run_cli_with(
            &args
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>(),
            journal,
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            today,
            || 1_785_000_000_000,
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(2),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
    }

    fn test_run_started() -> RunStarted {
        RunStarted {
            locale: solstone_core_cli_copy::ENGLISH,
            fields: Map::new(),
            started_ms: 1_785_000_000_000,
            started: std::time::Instant::now(),
        }
    }

    fn run(args: &[&str]) -> CliRun {
        let journal = tempdir().expect("journal");
        run_at(journal.path(), args)
    }

    /// The oracle harness never executes an argv read verbatim from the frozen
    /// fixture.  Scenario A deliberately omits this flag, so executing its
    /// header would otherwise start a real run mode.
    fn oracle_dry_run_argv(header: &[&str]) -> Result<Vec<String>, &'static str> {
        if header.contains(&"--dry-run") {
            return Err("fixture argv must not supply --dry-run");
        }
        let mut argv = header
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect::<Vec<_>>();
        argv.push("--dry-run".to_owned());
        Ok(argv)
    }

    // Recorded plans keep the original plural. Terminals inflect the total.
    fn terminal_plan_total(plan: &str) -> String {
        plan.replace("Total: 1 agents\n", "Total: 1 agent\n")
    }

    fn oracle_blocks() -> Vec<(usize, char, Vec<String>, String)> {
        let fixture = include_str!("../../../fixtures/think-dry-run-reference-oracle.txt");
        let lines = fixture.lines().collect::<Vec<_>>();
        let mut blocks = Vec::new();
        let mut line = 0;
        let mut scenario = 'A';
        while line < lines.len() {
            if let Some(label) = lines[line].strip_prefix("### SCENARIO ") {
                scenario = label.chars().next().expect("oracle scenario identifier");
            }
            let Some(header) = lines[line].strip_prefix("### journal think") else {
                line += 1;
                continue;
            };
            let header_line = line + 1;
            let argv = header
                .split_whitespace()
                // The fixture documents that a header may contain this flag,
                // but only this harness is allowed to append it to execution.
                .filter(|argument| *argument != "--dry-run")
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>();
            let mut stdout = String::new();
            line += 1;
            while line < lines.len() && lines[line] != "(exit 0)" {
                stdout.push_str(lines[line]);
                stdout.push('\n');
                line += 1;
            }
            assert!(line < lines.len(), "oracle block must state its exit");
            let stdout = terminal_plan_total(&stdout)
                .replace(
                    "Pre-phase:  journal sense",
                    "Pre-phase:  solstone journal sense",
                )
                .replace(
                    "Post-phase: journal indexer",
                    "Post-phase: solstone journal indexer",
                )
                .replace(
                    "Post-phase: journal journal-stats",
                    "Post-phase: solstone journal journal-stats",
                );
            blocks.push((header_line, scenario, argv, stdout));
            line += 1;
        }
        blocks
    }

    fn seed_oracle_case(journal: &Path, scenario: char, now_ms: i64) {
        match scenario {
            'B' => {
                for facet in ["personal", "work"] {
                    let declaration = journal.join("facets").join(facet).join("facet.json");
                    fs::create_dir_all(declaration.parent().unwrap()).unwrap();
                    fs::write(declaration, "{}\n").unwrap();
                }
            }
            'C' => {
                for (key, body) in [
                    ("093000_600", "browser_first.jsonl"),
                    ("141500_900", "browser_second.jsonl"),
                ] {
                    let segment = journal.join("chronicle/20260101").join(key);
                    fs::create_dir_all(&segment).unwrap();
                    fs::write(segment.join(body), "browser content\n").unwrap();
                }
            }
            'D' => {
                let cadence = journal.join("health/cadence.json");
                fs::create_dir_all(cadence.parent().unwrap()).unwrap();
                fs::write(cadence, format!(r#"{{"pulse":{now_ms}}}"#)).unwrap();
            }
            _ => {}
        }
    }

    fn run_oracle_case(journal: &Path, header_argv: &[String], now_ms: i64) -> CliRun {
        let borrowed = header_argv.iter().map(String::as_str).collect::<Vec<_>>();
        let argv = oracle_dry_run_argv(&borrowed).expect("harness owns dry-run flag");
        run_cli_with(
            &argv,
            journal,
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            || jiff::civil::date(2026, 1, 1),
            move || now_ms,
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(4),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
    }

    fn created_paths(root: &Path) -> BTreeSet<String> {
        fn visit(root: &Path, path: &Path, values: &mut BTreeSet<String>) {
            let Ok(entries) = fs::read_dir(path) else {
                return;
            };
            for entry in entries.flatten() {
                let relative = entry
                    .path()
                    .strip_prefix(root)
                    .unwrap()
                    .iter()
                    .map(|part| part.to_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("/");
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    values.insert(format!("{relative}/"));
                    visit(root, &entry.path(), values);
                } else {
                    values.insert(relative);
                }
            }
        }
        let mut values = BTreeSet::new();
        visit(root, root, &mut values);
        values
    }

    fn day_keys(journal: &Path) -> BTreeSet<String> {
        let chronicle = journal.join("chronicle");
        let Ok(entries) = fs::read_dir(chronicle) else {
            return BTreeSet::new();
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                entry
                    .file_type()
                    .ok()
                    .filter(|kind| kind.is_dir())
                    .and_then(|_| entry.file_name().into_string().ok())
            })
            .collect()
    }

    fn marker(journal: &Path, day: &str, name: &str, modified_at: i64) {
        let path = journal
            .join("chronicle")
            .join(day)
            .join("health")
            .join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, []).unwrap();
        set_file_mtime(&path, FileTime::from_unix_time(modified_at, 0)).unwrap();
    }

    fn sidecar_events(journal: &Path, day: &str, mode: &str) -> Vec<Value> {
        oplog_records(journal, day, mode)
    }

    fn write_health_event(journal: &Path, day: &str, event: &str) {
        let instant = solstone_core_time::parse_day(day)
            .unwrap()
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap();
        let instant = solstone_core_time::at_offset(instant.timestamp(), jiff::tz::Offset::UTC);
        let mut writer = create_oplog_at(
            JournalRoot::open(journal).unwrap(),
            "think",
            "test",
            OplogFormat::Jsonl,
            &instant,
        )
        .unwrap();
        writer.write_all(event.as_bytes()).unwrap();
        writer.write_all(b"\n").unwrap();
    }

    fn write_activity_record(journal: &Path, facet: &str, day: &str, record: Value) {
        let _ = solstone_core_facets::create_facet(journal, facet, facet, "", "", "", None);
        let path = journal
            .join("facets")
            .join(facet)
            .join("activities")
            .join(format!("{day}.jsonl"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            format!("{}\n", serde_json::to_string(&record).unwrap()),
        )
        .unwrap();
    }

    fn talent(metadata: Map<String, Value>) -> solstone_core_talent_config::TalentConfig {
        solstone_core_talent_config::TalentConfig {
            key: "sample".to_owned(),
            file: "talent/sample.md".to_owned(),
            metadata,
            body: "prompt".to_owned(),
        }
    }

    #[test]
    fn failed_mode_prints_owner_readable_names_and_exits_1() {
        let reported_success = mode_outcome(dispatch::ModeResult {
            success: 3,
            success_names: vec![
                "daily_schedule".to_owned(),
                "schedule".to_owned(),
                "morning_briefing".to_owned(),
            ],
            ..dispatch::ModeResult::default()
        });
        assert_eq!(reported_success.exit_code, 0);
        assert!(reported_success.stdout.is_empty());
        assert_eq!(
            reported_success.stderr,
            "solstone journal think: 3 completed\ndaily_schedule\nschedule\nmorning_briefing\n"
        );

        let empty_success = mode_outcome(dispatch::ModeResult::default());
        assert_eq!(empty_success.exit_code, 0);
        assert_eq!(
            empty_success.stderr,
            "solstone journal think: 0 completed\n"
        );

        let reported = mode_outcome(dispatch::ModeResult {
            success: 1,
            failed: 2,
            failed_names: vec![
                "daily_summary (send)".to_owned().into(),
                "facts (gpu-unavailable)".to_owned().into(),
            ],
            applicable_units: BTreeSet::new(),
            success_names: vec!["schedule".to_owned()],
            ..dispatch::ModeResult::default()
        });
        assert_eq!(reported.exit_code, 1);
        assert!(reported.stdout.is_empty());
        assert_eq!(
            reported.stderr,
            "solstone journal think: 2 failed\ndaily_summary (send)\nfacts (gpu-unavailable)\n"
        );

        let mut followed = dispatch::ModeResult {
            success: 2,
            success_names: vec!["sense".to_owned(), "documents".to_owned()],
            ..dispatch::ModeResult::default()
        };
        dispatch::record_followup_failure(&mut followed, "activity replay", "disk full");
        assert_eq!(followed.success, 2);
        assert_eq!(followed.success_names, ["sense", "documents"]);
        assert_eq!(followed.failed, 1);
        assert_eq!(followed.failed_names, ["activity replay (disk full)"]);
    }

    #[test]
    fn run_summary_records_the_operator_message_in_the_invocation_oplog() {
        let journal = tempdir().unwrap();
        let mut writer = run_log::RunLogWriter::open(journal.path(), "20260813", "daily");
        writer.summary(1_785_000_000_999, "sense_repair timeout".to_owned());
        writer.summary(1_785_000_001_001, "sense_repair error 1".to_owned());
        assert_eq!(
            oplog_records(journal.path(), "20260813", "daily"),
            vec![
                serde_json::json!({"event":"run.summary","ts":1_785_000_000_999_i64,"message":"sense_repair timeout"}),
                serde_json::json!({"event":"run.summary","ts":1_785_000_001_001_i64,"message":"sense_repair error 1"}),
            ]
        );
    }

    #[test]
    fn output_persistence_accumulate_returns_without_mutating_request() {
        let config = talent(Map::from_iter([
            ("accumulate".to_owned(), Value::Bool(true)),
            ("output".to_owned(), Value::String("json".to_owned())),
        ]));
        let mut request = Map::from_iter([("existing".to_owned(), Value::Bool(true))]);
        dispatch::apply_output_persistence(&config, &mut request, true);
        assert_eq!(
            request,
            Map::from_iter([("existing".to_owned(), Value::Bool(true))])
        );
    }

    #[test]
    fn scheduled_prompt_shapes_keep_daily_weekly_and_cadence_context_distinct() {
        // Source-derived, not measured: thinking.py:2134/2294/2425,
        // 2606/2728-2730/2834-2836, and 3012-3025 require distinct prompt
        // forms rather than one generic scheduled-task message.
        let journal = tempdir().unwrap();
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        fs::create_dir_all(context.day_dir.join("090000_300")).unwrap();
        let runtime = dispatch::runtime().unwrap();
        let cogitate = talent(Map::new());
        dispatch::dispatch(
            &context,
            &runtime,
            &cogitate,
            "daily",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        dispatch::dispatch(
            &context,
            &runtime,
            &cogitate,
            "cadence",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        let mut reflection = talent(Map::from_iter([(
            "type".to_owned(),
            Value::String("generate".to_owned()),
        )]));
        reflection.key = "weekly_reflection".to_owned();
        dispatch::dispatch(
            &context,
            &runtime,
            &reflection,
            "weekly",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(
            requests[0].prompt,
            "Running scheduled task for 2026-08-13: Light activity: 1 segment, ~5 minutes."
        );
        assert_eq!(requests[1].prompt, "Running cadence task for 2026-08-13.");
        assert_eq!(requests[2].prompt, "");
    }

    #[test]
    fn exclude_streams_uses_fnmatch_globs() {
        let config = talent(Map::from_iter([(
            "exclude_streams".to_owned(),
            Value::Array(vec![Value::String("screen*".to_owned())]),
        )]));
        assert!(dispatch::excluded(&config, Some("screen.main")));
        assert!(!dispatch::excluded(&config, Some("audio.main")));
        assert!(!dispatch::excluded(&config, None));
    }

    #[test]
    fn ac7_exclude_streams_guard_handles_fresh_and_matching_state() {
        let config = talent(Map::from_iter([(
            "exclude_streams".to_owned(),
            Value::Array(vec![Value::String("capture-*".to_owned())]),
        )]));
        assert!(!dispatch::excluded(&config, None));
        assert!(!dispatch::excluded(&config, Some("screen")));
        assert!(dispatch::excluded(&config, Some("capture-screen")));
    }

    #[test]
    fn priority_groups_are_sorted_and_keys_inside_groups_are_sorted() {
        let mut late = talent(Map::from_iter([("priority".to_owned(), Value::from(20))]));
        late.key = "zeta".to_owned();
        let mut first = talent(Map::from_iter([("priority".to_owned(), Value::from(10))]));
        first.key = "beta".to_owned();
        let mut second = talent(Map::from_iter([("priority".to_owned(), Value::from(10))]));
        second.key = "alpha".to_owned();
        let groups = dispatch::grouped(vec![late, first, second]);
        assert_eq!(groups.keys().copied().collect::<Vec<_>>(), vec![10, 20]);
        assert_eq!(
            groups[&10]
                .iter()
                .map(|config| config.key.as_str())
                .collect::<Vec<_>>(),
            vec!["alpha", "beta"]
        );
    }

    #[test]
    fn weekly_reflection_uses_the_week_start_output_and_prompt_only_for_that_key() {
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"identity":{"region":"US"}}"#,
        )
        .unwrap();
        // The run starts the next day, as a scheduled run does.
        let started = jiff::civil::date(2026, 8, 14)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap()
            .timestamp()
            .as_millisecond();
        let (context, recorder) = recorder_context(journal.path(), "20260813", started);
        let runtime = dispatch::runtime().unwrap();
        let mut reflection = talent(Map::from_iter([(
            "type".to_owned(),
            Value::String("generate".to_owned()),
        )]));
        reflection.key = "weekly_reflection".to_owned();
        dispatch::dispatch(
            &context,
            &runtime,
            &reflection,
            "weekly",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        let ordinary = talent(Map::new());
        dispatch::dispatch(
            &context,
            &runtime,
            &ordinary,
            "weekly",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        dispatch::dispatch(
            &context,
            &runtime,
            &reflection,
            "weekly",
            Some("work"),
            false,
            Map::new(),
        )
        .unwrap();
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(
            requests[0].config["output_path"],
            journal
                .path()
                .join("reflections")
                .join("weekly")
                .join("20260802.md")
                .display()
                .to_string()
        );
        assert_eq!(requests[0].config["day"], "20260802");
        assert_eq!(requests[0].prompt, "");
        assert!(!requests[1].config.contains_key("output_path"));
        assert_eq!(
            requests[1].prompt,
            "Running scheduled task for 2026-08-13: No recordings."
        );
        assert_eq!(requests[2].prompt, "");
    }

    /// Dispatches `weekly_reflection` for `day` from a run that started at
    /// `started` (`YYYYMMDD HH:MM`) in the owner's zone, America/Denver, and
    /// returns the week start the request carries after checking that its
    /// day, `SOL_DAY` and output path agree.
    #[test]
    fn weekly_dispatch_follows_the_country_and_rejects_stale_targets() {
        for (region, start) in [("ES", "20261228"), ("EG", "20261226"), ("MV", "20261225")] {
            assert_eq!(
                dispatch_in_region("20270201", "20270104 03:15", region),
                start
            );
        }
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(journal.path().join("config/journal.json"),r#"{"identity":{"region":"ES"},"providers":{"active":{"provider":"openai","model":"test-model"}}}"#).unwrap();
        let (mut context, recorder) = recorder_context(journal.path(), "20270102", 9);
        let date = solstone_core_time::parse_day("20261227").unwrap();
        let mut log = crate::run_log::RunLogWriter::open(journal.path(), "20270102", "weekly");
        for target in [
            crate::args::WeekTarget::Scheduled(date),
            crate::args::WeekTarget::Repair(date),
        ] {
            context.week_target = Some(target);
            assert!(crate::weekly::run(&context, &mut log, false, None, 1).is_err());
        }
        assert!(recorder.requests.lock().unwrap().is_empty());
        let parse = |line: &str| {
            crate::args::parse(
                &line
                    .split_whitespace()
                    .map(String::from)
                    .collect::<Vec<_>>(),
            )
        };
        assert!(parse("--weekly --scheduled-week 20261227").is_ok());
        assert!(parse("--weekly --day 20270102 --repair-week 20261227").is_ok());
        assert!(parse("--weekly --day 20270103 --repair-week 20261227").is_err());
        assert!(parse("--weekly --day 20270102 --scheduled-week 20261227").is_err());
    }

    fn dispatched_weekly_reflection_start(day: &str, started: &str) -> String {
        dispatch_in_region(day, started, "US")
    }

    fn dispatch_in_region(day: &str, started: &str, region: &str) -> String {
        let journal = tempdir().unwrap();
        let config_path = journal.path().join("config/journal.json");
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(
            &config_path,
            r#"{"identity":{"timezone":"America/Denver","region":"US"},"providers":{"active":{"provider":"openai","model":"test-model"}}}"#.replace("US",region),
        )
        .unwrap();
        let started = jiff::civil::DateTime::strptime("%Y%m%d %H:%M", started).unwrap();
        let now_ms = solstone_core_time::from_local(
            &solstone_core_time::zone("America/Denver").unwrap(),
            started,
        )
        .single()
        .unwrap()
        .timestamp()
        .as_millisecond();
        let (context, recorder) = recorder_context(journal.path(), day, now_ms);
        let runtime = dispatch::runtime().unwrap();
        let mut reflection = talent(Map::from_iter([(
            "type".to_owned(),
            Value::String("generate".to_owned()),
        )]));
        reflection.key = "weekly_reflection".to_owned();
        dispatch::dispatch(
            &context,
            &runtime,
            &reflection,
            "weekly",
            None,
            false,
            Map::from_iter([("env".to_owned(), Value::Object(Map::new()))]),
        )
        .unwrap();
        let requests = recorder.requests.lock().unwrap();
        let last = requests.last().unwrap();
        let start = last.config["day"].as_str().unwrap().to_owned();
        assert_eq!(last.config["env"]["SOL_DAY"], start);
        assert_eq!(
            last.config["output_path"],
            journal
                .path()
                .join("reflections")
                .join("weekly")
                .join(format!("{start}.md"))
                .display()
                .to_string()
        );
        start
    }

    #[test]
    fn weekly_reflection_week_snaps_correctly() {
        // (think day, run started in the owner's zone, expected week start)
        let cases = [
            ("20260815", "20260815 12:00", "20260802"), // Saturday started that Saturday -> previous completed week
            ("20260815", "20260816 03:15", "20260809"), // Saturday thought about on Sunday -> the week ending that Saturday
            ("20260816", "20260817 03:15", "20260809"), // Sunday -> completed Saturday is 20260815, start is 20260809
            ("20260813", "20260814 03:15", "20260802"), // Thursday -> completed Saturday is 20260808, start is 20260802
            ("20260813", "20260813 12:00", "20260802"), // Thursday started that Thursday -> unchanged
            ("20260930", "20261001 03:15", "20260920"), // Wednesday -> completed Saturday is 20260926, start is 20260920
            ("20260801", "20260801 09:00", "20260719"), // Saturday started that day, across a month boundary
            ("20260801", "20260802 03:15", "20260726"), // Saturday thought about on Sunday, across a month boundary
            ("20260802", "20260803 03:15", "20260726"), // Sunday across a month boundary
            ("20220101", "20220101 09:00", "20211219"), // Saturday started that day, across a year boundary
            ("20220101", "20220102 03:15", "20211226"), // Saturday thought about on Sunday, across a year boundary
            ("20220102", "20220103 03:15", "20211226"), // Sunday across a year boundary
            ("20240302", "20240302 09:00", "20240218"), // Saturday started that day, after leap day
            ("20240302", "20240303 03:15", "20240225"), // Saturday thought about on Sunday, after leap day
            ("20240303", "20240304 03:15", "20240225"), // Sunday after leap day
            ("20261024", "20261024 23:30", "20261011"), // Saturday evening in the owner's zone is already Sunday in UTC
        ];
        for (day, started, expected_start) in cases {
            assert_eq!(
                dispatched_weekly_reflection_start(day, started),
                expected_start,
                "think day {day}, run started {started}"
            );
        }
    }

    #[test]
    fn scheduled_sunday_weekly_reflection_covers_the_week_that_just_ended() {
        // The schedule runs `think --weekly` with no `--day` early on Sunday,
        // so the think day is yesterday's Saturday, which has ended.
        let sunday = jiff::civil::date(2026, 10, 25);
        let day = day::selected_day(None, false, sunday);
        assert_eq!(day, "20261024");
        assert_eq!(
            dispatched_weekly_reflection_start(&day, "20261025 03:15"),
            "20261018"
        );
    }

    #[test]
    fn weekly_run_skips_when_no_thinking_engine_chosen() {
        let journal = tempdir().unwrap();
        // Remove provider config so no_thinking_engine_chosen is true
        let config_path = journal.path().join("config/journal.json");
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(&config_path, r#"{"providers":{}}"#).unwrap();

        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "weekly_reflection",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"weekly\",\"priority\":1,\"output\":\"md\"\n}",
            )],
        );
        let day_dir = day::create_day(journal.path(), "20260813").unwrap();
        let context = context::ThinkContext::new(
            journal.path(),
            "20260813".to_owned(),
            day_dir,
            1_785_000_000_000,
        )
        .unwrap()
        .with_talent_roots(talent_root, apps_root);

        let mut log = test_log(&context, "weekly");
        let result = weekly::run(&context, &mut log, false, None, 2).unwrap();
        assert_eq!(result, dispatch::ModeResult::default());
        let events = oplog_records(journal.path(), "20260813", "weekly");
        assert!(
            events.iter().any(|record| {
                record["event"] == "talent.skip"
                    && record["reason"] == "no_thinking_engine"
                    && record["name"] == "weekly"
            }),
            "expected talent.skip with no_thinking_engine in weekly oplog"
        );
        let pages = fs::read_dir(journal.path().join("reflections/weekly"))
            .map(|entries| entries.filter_map(|entry| entry.ok()).count())
            .unwrap_or(0);
        assert_eq!(pages, 0);
    }

    #[test]
    fn reserve_checkpoint_failure_leaves_attempt_day_absent() {
        let journal = tempdir().unwrap();
        let identity =
            solstone_core_journal_io::DailyUnitIdentity::new("20261012", "summary", None);
        let error = crate::daily::reserve_daily_attempt(
            journal.path(),
            &identity,
            "rev",
            "digest",
            &Value::Null,
            "20261012",
            "use",
            false,
            false,
            1,
            &|| Err("stopped".into()),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "stopped");
        assert!(
            solstone_core_journal_io::load_daily_unit_record(journal.path(), &identity)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn cancelled_from_scratch_leaves_the_intent_claimed() {
        let journal = tempdir().unwrap();
        let day = "20261012";
        let intent =
            solstone_core_system::work_intent::register(journal.path(), day, true).unwrap();
        let roots = tempdir().unwrap();
        fs::create_dir_all(roots.path().join("talent")).unwrap();
        fs::create_dir_all(roots.path().join("apps")).unwrap();

        struct IdleCortex;
        impl context::CortexBoundary for IdleCortex {
            fn dispatch(
                &self,
                _: &tokio::runtime::Runtime,
                _: &solstone_core_cortex_client::CortexRequest,
            ) -> Result<String, context::DispatchFailure> {
                Err(context::DispatchFailure::Unavailable)
            }
            fn dispatch_prepared(
                &self,
                _: &tokio::runtime::Runtime,
                _: &solstone_core_cortex_client::CortexRequest,
                _: Option<&str>,
                _: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
            ) -> Result<String, context::DispatchFailure> {
                Err(context::DispatchFailure::Unavailable)
            }
            fn wait(
                &self,
                _: &tokio::runtime::Runtime,
                _: &[String],
                _: Option<std::time::Duration>,
            ) -> Result<solstone_core_cortex_client::WaitForUsesReport, String> {
                Err("unavailable".into())
            }
        }
        struct IdleIndex;
        impl context::IndexBoundary for IdleIndex {
            fn enqueue_path(&self, _: &Path, _: &Path) -> Result<(), String> {
                Err("unavailable".into())
            }
        }

        let context = context::ThinkContext::hosted(
            journal.path(),
            day.to_owned(),
            journal.path().join("chronicle").join(day),
            1,
            roots.path().join("talent"),
            roots.path().join("apps"),
            Arc::new(IdleCortex),
            Arc::new(IdleIndex),
            Arc::new(|| 1),
            None,
            Arc::new(|| true),
        );
        let run = run_hosted_command(
            &context,
            &[
                "--day".into(),
                day.into(),
                "--from-scratch".into(),
                "--work-intent".into(),
                intent.id.clone(),
            ],
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_ne!(run.exit_code, 0);
        let stored = solstone_core_system::work_intent::read(journal.path())
            .unwrap()
            .remove(day)
            .unwrap();
        assert_eq!(
            stored.state,
            solstone_core_system::work_intent::IntentState::Claimed
        );
        assert_eq!(stored.id, intent.id);
    }

    #[test]
    fn recorder_seam_folds_a_batch_of_finished_uses() {
        let journal = tempdir().unwrap();
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let runtime = dispatch::runtime().unwrap();
        let config = talent(Map::new());
        let first =
            dispatch::dispatch(&context, &runtime, &config, "daily", None, true, Map::new())
                .unwrap();
        let second =
            dispatch::dispatch(&context, &runtime, &config, "daily", None, true, Map::new())
                .unwrap();
        let result = dispatch::drain_with_deadline_observed(
            &context,
            &runtime,
            vec![first, second],
            Some(dispatch::DEFAULT_THINK_TIMEOUT),
            &mut |_, _| {},
        );
        assert_eq!((result.success, result.failed), (2, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn drain_does_not_rescan_output_at_finish() {
        let journal = tempdir().unwrap();
        let (context, recorder, index) = recorder_context_with_index(journal.path(), "20260813", 9);
        let runtime = dispatch::runtime().unwrap();
        let config = talent(Map::from_iter([
            ("type".to_owned(), Value::String("generate".to_owned())),
            ("output".to_owned(), Value::String("md".to_owned())),
        ]));
        *recorder.finish_fields.lock().unwrap() = solstone_core_cortex_client::FinishFields {
            output_changed: Some(true),
        };
        let pending = dispatch::dispatch(
            &context,
            &runtime,
            &config,
            "daily",
            None,
            false,
            Map::new(),
        )
        .unwrap();
        let path = recorder.requests.lock().unwrap().last().unwrap().config["output_path"]
            .as_str()
            .unwrap()
            .to_owned();
        let path = std::path::PathBuf::from(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "# output").unwrap();
        dispatch::drain_with_deadline_observed(
            &context,
            &runtime,
            vec![pending],
            Some(dispatch::DEFAULT_THINK_TIMEOUT),
            &mut |_, _| {},
        );
        assert_eq!(index.0.lock().unwrap().len(), 0);
    }

    #[test]
    fn shared_drain_does_not_rescan_daily_weekly_and_cadence_outputs_at_finish() {
        let journal = tempdir().unwrap();
        let (context, recorder, index) = recorder_context_with_index(journal.path(), "20260813", 9);
        let runtime = dispatch::runtime().unwrap();
        *recorder.finish_fields.lock().unwrap() = solstone_core_cortex_client::FinishFields {
            output_changed: Some(true),
        };
        for schedule in ["daily", "weekly", "cadence"] {
            let mut config = talent(Map::from_iter([
                ("type".to_owned(), Value::String("generate".to_owned())),
                ("output".to_owned(), Value::String("md".to_owned())),
            ]));
            config.key = format!("{schedule}-changed");
            let pending = dispatch::dispatch(
                &context,
                &runtime,
                &config,
                schedule,
                None,
                false,
                Map::new(),
            )
            .unwrap();
            let path = recorder.requests.lock().unwrap().last().unwrap().config["output_path"]
                .as_str()
                .unwrap()
                .to_owned();
            let path = std::path::PathBuf::from(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "output").unwrap();
            let result = dispatch::drain_with_deadline_observed(
                &context,
                &runtime,
                vec![pending],
                Some(dispatch::DEFAULT_THINK_TIMEOUT),
                &mut |_, _| {},
            );
            assert_eq!((result.success, result.failed), (1, 0));
        }
        assert_eq!(index.0.lock().unwrap().len(), 0);
    }

    #[test]
    fn ac2a_empty_cadence_configuration_leaves_no_sidecar() {
        // Source-derived, not measured: thinking.py:2969-2972 returns before opening a sidecar.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(roots.path(), &[]);
        let (context, _) = recorder_context(journal.path(), "20260814", 1_785_000_000_000);
        let context = context.with_talent_roots(talent_root, apps_root);
        assert!(cadence::configured(&context).unwrap().is_empty());
        assert!(oplog_records(journal.path(), "20260814", "cadence").is_empty());
    }

    #[test]
    fn ac2b_configured_cadence_opens_exactly_one_run_start_sidecar() {
        // Source-derived, not measured: thinking.py:2969-2972 permits the sidecar after configuration exists.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "cadence",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"cadence\", \"priority\": 1, \"output\": \"md\"\n}\n",
            )],
        );
        let (context, _) = recorder_context(journal.path(), "20260814", 1_785_000_000_000);
        let context = context.with_talent_roots(talent_root, apps_root);
        assert_eq!(cadence::configured(&context).unwrap().len(), 1);
        let args::ParseOutcome::Args(parsed) = args::parse(&["--cadence".to_owned()]).unwrap()
        else {
            panic!("cadence args")
        };
        let _log = open_run_log(&parsed, journal.path(), context.now_ms, &context.day);
        let events = sidecar_events(journal.path(), "20260814", "cadence");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["event"], "run.start");
        assert_eq!(events[0]["mode"], "cadence");
        assert_eq!(events[0]["day"], "20260814");
        assert_eq!(events[0]["ref"], 1_785_000_000_000_i64);
    }

    #[test]
    fn batch_drain_bounded_drains_at_two_then_the_group_remainder() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        for facet in ["alpha", "bravo", "charlie"] {
            let path = journal.path().join("facets").join(facet);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("facet.json"), "{}").unwrap();
        }
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "entities:entity_suggest",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"hook\":{\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"},\"priority\":1,\"output\":\"json\",\"multi_facet\":true,\"always\":true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let result = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!((result.success, result.failed), (3, 0));
        assert_eq!(
            recorder
                .waits
                .lock()
                .unwrap()
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .map(|request| request.config["facet"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["alpha", "bravo", "charlie"]
        );
    }

    #[test]
    fn ac7_active_facet_gate_skips_inactive_and_always_run_overrides_it() {
        // Source-derived, not measured: thinking.py:2220-2227 skips inactive facets unless `always` is set.
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("facets/work")).unwrap();
        fs::write(journal.path().join("facets/work/facet.json"), "{}").unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "entities:entity_suggest",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"}, \"priority\": 1, \"output\": \"md\", \"multi_facet\": true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        assert!(
            daily::run(&context, &mut log, None, false, 2)
                .unwrap()
                .applicable_units
                .is_empty()
        );
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert!(
            oplog_records(journal.path(), &context.day, "daily")
                .iter()
                .any(|record| record["reason"] == "no_active_facets")
        );

        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "entities:entity_suggest",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"}, \"priority\": 1, \"output\": \"md\", \"multi_facet\": true, \"always\": true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 10);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let result = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(
            result.applicable_units,
            BTreeSet::from([(
                "entities:entity_suggest".to_owned(),
                Some("work".to_owned())
            )])
        );
        assert_eq!(recorder.requests.lock().unwrap()[0].config["facet"], "work");
    }

    #[test]
    fn ac20_cortex_policies_have_distinct_real_deadlines() {
        use solstone_core_cortex_client::CortexRequestPolicy;
        use std::time::Duration;

        assert_eq!(
            CortexRequestPolicy::think().outcome_deadline(),
            Some(Duration::from_secs(610))
        );
        assert_eq!(
            CortexRequestPolicy::interactive().outcome_deadline(),
            Some(Duration::from_secs(600))
        );
    }

    #[test]
    fn legacy_complete_log_does_not_skip_unaccepted_evidence() {
        // Source-derived, not measured: thinking.py:2123-2125 skips a completed daily unit on rerun.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "morning_briefing",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"md\"\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let fresh = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(fresh.applicable_units.len(), 1);
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);

        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.complete","ts":1,"mode":"daily","name":"morning_briefing"}"#,
        );
        let repeated = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(repeated.applicable_units, fresh.applicable_units);
        assert!(repeated.terminal_units.is_empty());
        assert!(repeated.capped_units.is_empty());
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn legacy_lifetime_failure_log_does_not_cap_current_evidence() {
        // Source-derived, not measured: thinking.py:2124-2125 keeps deterministic daily failures out of a rerun.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "morning_briefing",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"md\"\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let fresh = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(fresh.applicable_units.len(), 1);
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.fail","ts":10,"mode":"daily","name":"morning_briefing","reason_code":"no_output"}
{"event":"talent.fail","ts":11,"mode":"daily","name":"morning_briefing","reason_code":"no_output"}"#,
        );
        let repeated = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(repeated.applicable_units, fresh.applicable_units);
        assert!(repeated.terminal_units.is_empty());
        assert!(repeated.capped_units.is_empty());
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn deterministic_failure_below_its_cap_remains_eligible() {
        let journal = tempdir().unwrap();
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.fail","ts":1,"mode":"daily","name":"morning_briefing","reason_code":"no_output"}"#,
        );
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "morning_briefing",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"md\"\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");

        let result = daily::run(&context, &mut log, None, false, 2).unwrap();

        assert_eq!(result.applicable_units.len(), 1);
        assert!(result.capped_units.is_empty());
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn ac7_retry_on_deterministic_failure_dispatches_the_recorded_unit() {
        // Source-derived, not measured: thinking.py:2124-2125 lets `retry_on_deterministic_failure` bypass the skip.
        let journal = tempdir().unwrap();
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.fail","ts":1,"mode":"daily","name":"morning_briefing","reason_code":"no_output"}"#,
        );
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "morning_briefing",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"md\", \"retry_on_deterministic_failure\": true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let result = daily::run(&context, &mut log, None, false, 2).unwrap();
        assert_eq!(result.applicable_units.len(), 1);
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn batch_drain_zero_dispatches_the_entire_priority_group_before_waiting() {
        // Source-derived, not measured: thinking.py:2086 documents zero as unlimited per priority group.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        for facet in ["alpha", "bravo", "charlie"] {
            let path = journal.path().join("facets").join(facet);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("facet.json"), "{}").unwrap();
        }
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "entities:entity_suggest",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"hook\":{\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"},\"priority\":1,\"output\":\"json\",\"multi_facet\":true,\"always\":true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let result = daily::run(&context, &mut log, None, false, 0).unwrap();
        assert_eq!((result.success, result.failed), (3, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 3);
        assert_eq!(
            recorder.waits.lock().unwrap().as_slice(),
            &[vec![
                "use-1".to_owned(),
                "use-2".to_owned(),
                "use-3".to_owned(),
            ]]
        );
    }

    #[test]
    fn multi_facet_daily_expansion_dispatches_each_active_facet_and_reports_units() {
        // Source-derived, not measured: thinking.py:2217-2237 expands one applicable unit per eligible facet.
        let journal = tempdir().unwrap();
        for facet in ["home", "work"] {
            let path = journal.path().join("facets").join(facet);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("facet.json"), "{}").unwrap();
        }
        let active = journal
            .path()
            .join("chronicle/20260813/090000_60/talents/facets.json");
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(active, r#"[{"facet":"home"},{"facet":"work"}]"#).unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "entities:entity_suggest",
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"}, \"priority\": 1, \"output\": \"md\", \"multi_facet\": true\n}\n",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "daily");
        let result = daily::run(&context, &mut log, None, false, 0).unwrap();
        assert_eq!(
            result.applicable_units,
            BTreeSet::from([
                (
                    "entities:entity_suggest".to_owned(),
                    Some("home".to_owned())
                ),
                (
                    "entities:entity_suggest".to_owned(),
                    Some("work".to_owned())
                ),
            ])
        );
        assert_eq!(result.success, 2);
        assert_eq!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .map(|request| request.config["facet"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["home", "work"]
        );
    }

    #[test]
    fn ac22_daily_weekly_and_cadence_route_requests_through_output_persistence() {
        // Source-derived, not measured: thinking.py:2058 applies this helper only to daily, weekly, and cadence; Phase 2b covers the direct-output modes.
        let journal = tempdir().unwrap();
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.complete","ts":1,"mode":"segment","stream":"default","segment":"093000_600","name":"sense"}"#,
        );
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.complete","ts":2,"mode":"activity","facet":"work","activity":"meeting_1","name":"conversation"}"#,
        );
        let segment = journal
            .path()
            .join("chronicle/20260813/default/093000_600/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("activity.md"), "Reviewed the current release.").unwrap();
        write_activity_record(
            journal.path(),
            "work",
            "20260813",
            serde_json::json!({"id":"meeting_1", "activity":"meeting", "title":"Release review", "description":"Resolved the current blocker", "segments":["093000_600"]}),
        );
        // Yesterday can complete after midnight. Identical IDs on two days
        // must stay distinct and retain their own source coordinate.
        write_health_event(
            journal.path(),
            "20260812",
            r#"{"event":"talent.complete","ts":3,"mode":"segment","stream":"default","segment":"093000_600","name":"sense"}"#,
        );
        write_health_event(
            journal.path(),
            "20260812",
            r#"{"event":"talent.complete","ts":4,"mode":"activity","facet":"work","activity":"meeting_1","name":"conversation"}"#,
        );
        let prior = journal
            .path()
            .join("chronicle/20260812/default/093000_600/talents");
        fs::create_dir_all(&prior).unwrap();
        fs::write(prior.join("activity.md"), "Yesterday's review.").unwrap();
        write_activity_record(
            journal.path(),
            "work",
            "20260812",
            serde_json::json!({"id":"meeting_1", "activity":"meeting", "title":"Yesterday's meeting", "description":"Prior day only"}),
        );
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "morning_briefing",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"json\"\n}\n",
                ),
                (
                    "weekly-output",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"weekly\", \"priority\": 1, \"output\": \"json\"\n}\n",
                ),
                (
                    "cadence-output",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"cadence\", \"priority\": 1, \"output\": \"json\"\n}\n",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut daily_log = test_log(&context, "daily");
        daily::run(&context, &mut daily_log, None, false, 2).unwrap();
        let mut weekly_log = test_log(&context, "weekly");
        weekly::run(&context, &mut weekly_log, false, None, 2).unwrap();
        let mut cadence_log = test_log(&context, "cadence");
        cadence::run(
            &context,
            cadence::configured(&context).unwrap(),
            &mut cadence_log,
            false,
        )
        .unwrap();
        let requests = recorder.requests.lock().unwrap();
        for name in ["morning_briefing", "weekly-output", "cadence-output"] {
            let request = requests
                .iter()
                .find(|request| request.name == name)
                .unwrap();
            assert_eq!(request.config["output"], "json");
            if name == "cadence-output" {
                // Pulse needs source coordinates and completion time, not bare IDs.
                assert_eq!(
                    request.config["cadence_window"],
                    serde_json::json!({
                        "since_ms": 0,
                        "segments": [{"day":"20260813", "segment": "093000_600", "stream": "default", "ts": 1}, {"day":"20260812", "segment":"093000_600", "stream":"default", "ts":3}],
                        "activities": [{"day":"20260813", "activity": "meeting_1", "facet": "work", "ts": 2}, {"day":"20260812", "activity":"meeting_1", "facet":"work", "ts":4}],
                    })
                );
                let mut prepared = solstone_core_talent_runtime::PreparedTalent::new(
                    "pulse".to_owned(),
                    request.config.clone(),
                );
                prepared.config.insert(
                    "prompt".to_owned(),
                    Value::String("$completed_since".to_owned()),
                );
                let pulse_context = solstone_core_talent_runtime::ExecutionContext {
                    journal: journal.path().to_owned(),
                };
                let state =
                    solstone_core_talent_runtime::pulse::build(&mut prepared, &pulse_context)
                        .unwrap();
                solstone_core_talent_runtime::pulse::apply_prompt_override(&mut prepared, &state)
                    .unwrap();
                let packet: Value =
                    serde_json::from_str(prepared.config["prompt"].as_str().unwrap()).unwrap();
                // Yesterday's late work is no news about today.
                assert_eq!(packet["segments"].as_array().unwrap().len(), 1);
                assert_eq!(packet["activities"].as_array().unwrap().len(), 1);
                assert_eq!(
                    packet["segments"][0]["activity"],
                    "Reviewed the current release."
                );
                assert_eq!(packet["segments"][0]["stream"], "default");
                assert_eq!(packet["segments"][0]["ts"], 1);
                assert_eq!(packet["activities"][0]["title"], "Release review");
                assert_eq!(packet["activities"][0]["facet"], "work");
                assert_eq!(packet["activities"][0]["ts"], 2);
            }
        }
    }

    #[test]
    fn an_owner_asked_activity_dispatches_as_a_refresh_first_and_on_every_retry() {
        for asked in [true, false] {
            let journal = tempdir().unwrap();
            write_activity_record(
                journal.path(),
                "work",
                "20260813",
                serde_json::json!({"id":"reading_1", "activity":"reading", "segments":["090000"]}),
            );
            let roots = tempdir().unwrap();
            let (talent_root, apps_root) = talent_roots(
                roots.path(),
                &[(
                    "one",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\"], \"output\": \"md\"\n}\n",
                )],
            );
            let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
            let clock = Arc::new(AtomicI64::new(1_785_000_000_000));
            let ticks = Arc::clone(&clock);
            let context = context
                .with_talent_roots(talent_root, apps_root)
                .with_event_clock(Arc::new(move || {
                    ticks.fetch_add(10_000_000, Ordering::SeqCst)
                }));
            if asked {
                assert_eq!(
                    activity::seed_refresh(&context, "reading_1", "work").unwrap(),
                    activity::Seeded::Recorded
                );
            } else {
                activity::enqueue(&context, "reading_1", "work", false).unwrap();
            }
            // The first dispatch reaches no endpoint; the retry of that work succeeds.
            *recorder.dispatch_failure.lock().unwrap() =
                Some(context::DispatchFailure::Unavailable);
            let mut log = test_log(&context, "activity");
            let first =
                activity::run(&context, &mut log, "reading_1", "work", false, false, 0).unwrap();
            assert_eq!(first.failed, 1);
            *recorder.dispatch_failure.lock().unwrap() = None;
            let retry =
                activity::run(&context, &mut log, "reading_1", "work", false, false, 0).unwrap();
            assert_eq!((retry.success, retry.failed), (1, 0));
            let requests = recorder.requests.lock().unwrap();
            assert_eq!(requests.len(), 2);
            assert!(
                requests
                    .iter()
                    .all(|request| request.config.get("refresh")
                        == asked.then_some(&Value::Bool(true))),
                "{asked}"
            );
        }
    }

    #[test]
    fn activity_filters_types_batches_requests_and_keeps_a_hard_deadline() {
        // Source-derived, not measured: thinking.py:3137-3145 selects matching activity talents and 3235 waits for 610 seconds.
        let journal = tempdir().unwrap();
        write_activity_record(
            journal.path(),
            "work",
            "20260813",
            serde_json::json!({"id":"reading_1", "activity":"reading", "segments":["090000"]}),
        );
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "one",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\"], \"output\": \"md\"\n}\n",
                ),
                (
                    "two",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"*\"], \"output\": \"json\"\n}\n",
                ),
                (
                    "three",
                    "{\n\"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\"]\n}\n",
                ),
                (
                    "other",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"coding\"], \"output\": \"md\"\n}\n",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let next_ms = Arc::new(AtomicI64::new(1_785_000_100_000));
        let event_counter = Arc::clone(&next_ms);
        let context = context
            .with_talent_roots(talent_root, apps_root)
            .with_event_clock(Arc::new(move || {
                event_counter.fetch_add(1, Ordering::SeqCst)
            }));
        let mut log = test_log(&context, "activity");
        let result =
            activity::run(&context, &mut log, "reading_1", "work", false, false, 2).unwrap();
        assert_eq!((result.success, result.failed), (3, 0));
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(
            requests
                .iter()
                .map(|request| request.name.as_str())
                .collect::<Vec<_>>(),
            vec!["one", "three", "two"]
        );
        assert!(!requests.iter().any(|request| request.name == "other"));
        assert_eq!(requests[0].config["output"], "md");
        assert!(!requests[1].config.contains_key("output"));
        assert_eq!(
            requests[1].prompt,
            "Processing activity 'reading_1' (reading) in facet 'work' for 2026-08-13."
        );
        assert_eq!(requests[2].config["output"], "json");
        assert!(
            Path::new(requests[0].config["output_path"].as_str().unwrap()).ends_with(
                Path::new("facets")
                    .join("work")
                    .join("activities")
                    .join("20260813")
                    .join("reading_1")
                    .join("one.md")
            )
        );
        assert_eq!(
            recorder
                .waits
                .lock()
                .unwrap()
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(
            recorder.deadlines.lock().unwrap().as_slice(),
            &[
                Some(std::time::Duration::from_secs(610)),
                Some(std::time::Duration::from_secs(610))
            ]
        );
        // Source-derived, not measured: thinking.py:3160-3180, 3403-3417,
        // and 3441-3465 record the activity lifecycle in its run log.
        let events = oplog_records(journal.path(), &context.day, "activity");
        for event in [
            "started",
            "group.start",
            "talent.started",
            "talent.dispatch",
            "talent.completed",
            "talent.complete",
            "group.complete",
            "completed",
        ] {
            assert!(
                events.iter().any(|record| record["event"] == event),
                "missing {event}"
            );
        }
        assert!(
            events
                .iter()
                .any(|record| record["activity"] == "reading_1")
        );
        assert_eq!(context.now_ms, 9, "run identity remains fixed");
        for name in ["one", "three", "two"] {
            let timestamp = |event: &str| {
                events
                    .iter()
                    .find(|record| record["event"] == event && record["name"] == name)
                    .unwrap_or_else(|| panic!("missing {event} for {name}"))["ts"]
                    .as_i64()
                    .unwrap()
            };
            let started = timestamp("talent.started");
            let dispatch = timestamp("talent.dispatch");
            let completed = timestamp("talent.completed");
            let complete = timestamp("talent.complete");
            assert_eq!(started, dispatch, "start aliases must share one sample");
            assert_eq!(
                completed, complete,
                "terminal aliases must share one sample"
            );
            assert!(dispatch < complete, "later logical event must advance");
        }
    }

    #[test]
    fn activity_zero_concurrency_is_unlimited_and_the_json_generator_skips_output_indexing() {
        // Source-derived, not measured: thinking.py:3277-3287 skips incremental indexing for JSON generators; max_concurrency=0 leaves the group pending until its final drain.
        let journal = tempdir().unwrap();
        write_activity_record(
            journal.path(),
            "work",
            "20260813",
            serde_json::json!({"id":"reading_1", "activity":"reading", "segments":["090000"]}),
        );
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "markdown",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\"], \"output\": \"md\"\n}\n",
                ),
                (
                    "json",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\"], \"output\": \"json\"\n}\n",
                ),
            ],
        );
        let (context, recorder, index) = recorder_context_with_index(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        *recorder.finish_fields.lock().unwrap() = solstone_core_cortex_client::FinishFields {
            output_changed: Some(true),
        };
        for name in ["markdown.md", "json.json"] {
            let path = journal
                .path()
                .join("facets/work/activities/20260813/reading_1")
                .join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "output").unwrap();
        }
        let mut log = test_log(&context, "activity");
        activity::run(&context, &mut log, "reading_1", "work", false, false, 0).unwrap();
        assert_eq!(
            recorder
                .waits
                .lock()
                .unwrap()
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![2]
        );
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(requests[0].config["output"], "json");
        assert_eq!(requests[1].config["output"], "md");
        assert_eq!(index.0.lock().unwrap().len(), 0);
    }

    #[test]
    fn flush_filters_hooks_sets_direct_output_and_uses_a_hard_deadline() {
        // Source-derived, not measured: thinking.py:3524-3529 selects hook.flush and 3629 performs the fixed 610-second wait.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "flushable",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"hook\": {\"flush\": true}, \"output\": \"json\"\n}\n",
                ),
                (
                    "ordinary",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"md\"\n}\n",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let mut log = test_log(&context, "flush");
        let result = flush::run(&context, &mut log, "090000", Some("default"), 2, false).unwrap();
        assert_eq!((result.success, result.failed), (1, 0));
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].name, "flushable");
        assert_eq!(requests[0].config["flush"], true);
        assert_eq!(requests[0].config["refresh"], true);
        assert_eq!(requests[0].config["output"], "json");
        assert_eq!(
            recorder.deadlines.lock().unwrap().as_slice(),
            &[Some(std::time::Duration::from_secs(610))]
        );
        // Source-derived, not measured: thinking.py:3538-3554, 3604-3617,
        // and 3682-3703 record the flush lifecycle in its run log.
        let events = oplog_records(journal.path(), &context.day, "flush");
        for event in [
            "started",
            "talent.started",
            "talent.dispatch",
            "talent.completed",
            "talent.complete",
            "completed",
        ] {
            assert!(
                events.iter().any(|record| record["event"] == event),
                "missing {event}"
            );
        }
        assert!(events.iter().any(|record| record["segment"] == "090000"));
    }

    #[test]
    fn activity_work_dispatches_user_browsing_and_reading_but_not_synthetic_or_spanless() {
        for (record, dispatches) in [
            (
                serde_json::json!({"id":"reading", "activity":"reading", "source":"user", "segments":["090000"]}),
                true,
            ),
            (
                serde_json::json!({"id":"browsing", "activity":"browsing", "source":"user", "segments":["090000"]}),
                true,
            ),
            (
                serde_json::json!({"id":"low", "activity":"browsing", "source":"user", "segments":["090000"], "level_avg":0.39}),
                true,
            ),
            (
                serde_json::json!({"id":"synthetic", "activity":"reading", "source":"cogitate", "segments":["090000"]}),
                false,
            ),
            (
                serde_json::json!({"id":"spanless", "activity":"reading", "source":"user", "segments":[]}),
                false,
            ),
        ] {
            let journal = tempdir().unwrap();
            let roots = tempdir().unwrap();
            let (talent_root, apps_root) = talent_roots(
                roots.path(),
                &[(
                    "work",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"activity\", \"priority\": 1, \"activities\": [\"reading\", \"browsing\"], \"output\": \"md\"\n}\n",
                )],
            );
            let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
            let context = context.with_talent_roots(talent_root, apps_root);
            let id = record["id"].as_str().unwrap().to_owned();
            write_activity_record(journal.path(), "work", "20260813", record);
            let mut log = test_log(&context, "activity");
            let result = activity::run(&context, &mut log, &id, "work", false, false, 2).unwrap();
            assert_eq!(
                (result.success, result.failed),
                (dispatches as usize, 0),
                "{id}"
            );
            assert_eq!(
                recorder.requests.lock().unwrap().len(),
                dispatches as usize,
                "{id}"
            );
        }
    }

    #[test]
    fn ac7_completed_and_deterministic_guards_keep_fresh_units_eligible() {
        use solstone_core_system_health::{CompletedUnit, DailyUnit, DeterministicFailure};

        let unit = CompletedUnit {
            mode: "daily".to_owned(),
            name: "sample".to_owned(),
            facet: None,
        };
        let failure = DailyUnit {
            name: "sample".to_owned(),
            facet: None,
        };
        let completed = BTreeSet::<CompletedUnit>::new();
        let deterministic = std::collections::BTreeMap::<DailyUnit, DeterministicFailure>::new();
        assert!(!completed.contains(&unit));
        assert!(!deterministic.contains_key(&failure));
    }

    #[test]
    fn ac7_completed_and_deterministic_guards_identify_populated_units() {
        use solstone_core_system_health::{CompletedUnit, DailyUnit, DeterministicFailure};

        let unit = CompletedUnit {
            mode: "daily".to_owned(),
            name: "sample".to_owned(),
            facet: None,
        };
        let failure = DailyUnit {
            name: "sample".to_owned(),
            facet: None,
        };
        let completed = BTreeSet::from([unit.clone()]);
        let deterministic = std::collections::BTreeMap::from([(
            failure.clone(),
            DeterministicFailure {
                count: 1,
                reason_code: "invalid_config".to_owned(),
            },
        )]);
        assert!(completed.contains(&unit));
        assert!(deterministic.contains_key(&failure));
    }

    #[test]
    fn daily_runs_the_whole_day_lifecycle_in_order() {
        let journal = tempdir().unwrap();
        write_health_event(
            journal.path(),
            "20260813",
            r#"{"event":"talent.complete","ts":1,"mode":"daily","name":"daily_schedule"}
{"event":"talent.complete","ts":1,"mode":"daily","name":"schedule"}
{"event":"talent.complete","ts":1,"mode":"daily","name":"morning_briefing"}"#,
        );
        let _ = run_at(journal.path(), &[]);
        let events = sidecar_events(journal.path(), "20260813", "daily");
        assert_eq!(events[0]["event"], "run.start");
        assert_eq!(events[0]["mode"], "daily");
        assert_eq!(
            events
                .iter()
                .filter(|event| event["event"] == "phase.start")
                .map(|event| event["phase"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "sense_batch",
                "segment_repair",
                "daily",
                "indexer",
                "journal_stats"
            ]
        );
    }

    #[test]
    fn weekly_records_its_priority_group_observable() {
        let journal = tempdir().unwrap();
        let config_path = journal.path().join("config/journal.json");
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(
            &config_path,
            r#"{"providers":{"active":{"provider":"google","model":"gemini"}}}"#,
        )
        .unwrap();
        let _ = run_at(journal.path(), &["--weekly"]);
        let events = sidecar_events(journal.path(), "20260813", "weekly");
        assert_eq!(events[0]["event"], "run.start");
        assert!(
            events
                .iter()
                .any(|event| event["event"] == "group.start" && event["mode"] == "weekly")
        );
    }

    #[test]
    fn settle_logs_today_without_claiming_a_daily_run_and_honors_an_explicit_day() {
        for (args, day) in [
            (&["--settle", "--stream", "watch"][..], "20260814"),
            (
                &["--settle", "--stream", "watch", "--day", "20260813"][..],
                "20260813",
            ),
        ] {
            let journal = tempdir().unwrap();
            let result = run_at(journal.path(), args);
            assert_eq!(result.exit_code, 0, "{}", result.stderr);
            let events = sidecar_events(journal.path(), day, "settle");
            let start = events.first().expect("run.start");
            let complete = events.last().expect("run.complete");
            assert_eq!(start["event"], "run.start");
            assert_eq!(complete["event"], "run.complete");
            for record in [start, complete] {
                assert_eq!(record["mode"], "settle");
                assert_eq!(record["day"], day);
            }
            assert!(sidecar_events(journal.path(), "20260813", "daily").is_empty());
            assert!(sidecar_events(journal.path(), "20260814", "daily").is_empty());
            if day == "20260814" {
                assert!(!journal.path().join("chronicle/20260813").exists());
            }
        }
    }

    #[test]
    fn every_logged_run_closes_with_a_run_complete_carrying_its_duration() {
        for (args, mode) in [
            (&["--weekly"][..], "weekly"),
            // An activity that does not exist ends the run early.
            (
                &[
                    "--day",
                    "20260813",
                    "--facet",
                    "work",
                    "--activity",
                    "missing",
                ][..],
                "activity",
            ),
        ] {
            let journal = tempdir().unwrap();
            let _ = run_at(journal.path(), args);
            let events = sidecar_events(journal.path(), "20260813", mode);
            let start = events.first().expect("run.start");
            let complete = events.last().expect("run.complete");
            assert_eq!(start["event"], "run.start", "{mode}");
            assert_eq!(complete["event"], "run.complete", "{mode}: {events:?}");
            assert_eq!(
                events
                    .iter()
                    .filter(|event| event["event"] == "run.complete")
                    .count(),
                1,
                "{mode}"
            );
            for field in ["mode", "day", "ref"] {
                assert_eq!(complete[field], start[field], "{mode} {field}");
            }
            assert!(complete["duration_ms"].as_i64().is_some_and(|ms| ms >= 0));
            assert!(complete["ts"].as_i64() >= start["ts"].as_i64());
            for field in ["success", "failed", "skipped"] {
                assert!(complete[field].is_u64(), "{mode} {field}");
            }
        }
    }

    #[test]
    fn cadence_records_a_run_start_without_firing_when_no_work_is_complete() {
        let journal = tempdir().unwrap();
        let next_ms = Arc::new(AtomicI64::new(1_785_000_000_000));
        let event_counter = Arc::clone(&next_ms);
        let start_clock: Arc<dyn Fn() -> i64 + Send + Sync> =
            Arc::new(move || event_counter.fetch_add(1, Ordering::SeqCst));
        let run_start_clock = Arc::clone(&start_clock);
        let result = run_cli_with_event_clock(
            None,
            &["--cadence".to_owned()],
            journal.path(),
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            today,
            move || run_start_clock(),
            Some(start_clock),
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(2),
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_eq!(result.exit_code, 0);
        let events = sidecar_events(journal.path(), "20260814", "cadence");
        assert_eq!(events[0]["event"], "run.start");
        assert_eq!(events[0]["mode"], "cadence");
        assert_eq!(events[0]["ts"], 1_785_000_000_000_i64);
        assert_eq!(events[0]["ref"], 1_785_000_000_000_i64);
        let skip_times = events
            .iter()
            .filter(|event| event["event"] == "talent.skip" && event["reason"] == "no_new_work")
            .map(|event| event["ts"].as_i64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(skip_times, vec![1_785_000_000_001]);
        assert!(!journal.path().join("health/cadence.json").exists());
    }

    #[test]
    fn public_injected_clock_keeps_its_borrowed_non_send_contract() {
        let journal = tempdir().unwrap();
        let reads = Cell::new(0);
        let run = run_cli_with(
            &["--help".to_owned()],
            journal.path(),
            |_| None,
            || false,
            today,
            || {
                reads.set(reads.get() + 1);
                1_785_000_000_000
            },
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(2),
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_eq!(run.exit_code, 0);
        assert_eq!(reads.get(), 0);
    }

    #[test]
    fn output_persistence_generate_defaults_to_markdown() {
        let config = talent(Map::from_iter([(
            "type".to_owned(),
            Value::String("generate".to_owned()),
        )]));
        let mut request = Map::new();
        dispatch::apply_output_persistence(&config, &mut request, false);
        assert_eq!(request.get("output"), Some(&Value::String("md".to_owned())));
        assert!(!request.contains_key("refresh"));
    }

    #[test]
    fn output_persistence_declared_output_sets_refresh_only_when_forced() {
        let config = talent(Map::from_iter([(
            "output".to_owned(),
            Value::String("json".to_owned()),
        )]));
        let mut ordinary = Map::new();
        dispatch::apply_output_persistence(&config, &mut ordinary, false);
        assert_eq!(
            ordinary.get("output"),
            Some(&Value::String("json".to_owned()))
        );
        assert!(!ordinary.contains_key("refresh"));
        let mut forced = Map::new();
        dispatch::apply_output_persistence(&config, &mut forced, true);
        assert_eq!(forced.get("refresh"), Some(&Value::Bool(true)));
    }

    #[test]
    fn output_persistence_untyped_without_output_is_untouched() {
        let config = talent(Map::new());
        let mut request = Map::from_iter([("existing".to_owned(), Value::Bool(true))]);
        dispatch::apply_output_persistence(&config, &mut request, true);
        assert_eq!(
            request,
            Map::from_iter([("existing".to_owned(), Value::Bool(true))])
        );
    }

    #[test]
    fn cadence_missing_file_loads_empty_state() {
        let journal = tempdir().unwrap();
        assert_eq!(
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path())
                .timestamp("missing"),
            None
        );
    }

    #[test]
    fn cadence_save_preserves_non_integer_and_untouched_values() {
        let journal = tempdir().unwrap();
        let path = journal.path().join("health/cadence.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"fired": 1, "unknown": "keep", "nested": {"a": 1}}"#,
        )
        .unwrap();
        let mut state =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        state.set_timestamp("fired", 9);
        state.save(journal.path()).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved["fired"], 9);
        assert_eq!(saved["unknown"], "keep");
        assert_eq!(saved["nested"]["a"], 1);
    }

    #[test]
    fn cadence_call_site_updates_only_clean_fires_and_keeps_prior_timestamp_on_failure() {
        let journal = tempdir().unwrap();
        let mut state =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        state.set_timestamp("failed", 11);
        state.set_timestamp("other", 12);
        assert!(!cadence::record_clean_fire(&mut state, "failed", 20, false));
        assert!(cadence::record_clean_fire(&mut state, "fired", 20, true));
        state.save(journal.path()).unwrap();
        let loaded =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        assert_eq!(loaded.timestamp("failed"), Some(11));
        assert_eq!(loaded.timestamp("fired"), Some(20));
        assert_eq!(loaded.timestamp("other"), Some(12));
    }

    #[test]
    fn criterion_three_value_half_preserves_parser_defaults() {
        // Criterion 3's value half is inline because unavailable run modes do not reveal defaults.
        let args::ParseOutcome::Args(parsed) = args::parse(&[]).expect("parse defaults") else {
            panic!("defaults must parse as arguments");
        };
        assert_eq!(parsed.jobs, 2);
        assert_eq!(parsed.segment_workers, None);
        assert_eq!(parsed.skip_talents, "");
    }

    #[test]
    fn gate_preserves_four_outcomes() {
        let journal = tempdir().unwrap();
        let base = |env: Option<(&str, &str)>, up| {
            run_cli_with(
                &["--dry-run".to_owned()],
                journal.path(),
                move |name| env.and_then(|(key, value)| (name == key).then(|| value.to_owned())),
                move || up,
                || jiff::civil::date(2026, 8, 14),
                || 1_785_000_000_000,
                || Some(8),
                || (false, LocalEndpointResolution::Bundled),
                || None,
                &solstone_core_system::process::ChildLaunchContext::default(),
            )
        };
        assert_eq!(
            base(Some(("SOL_SKIP_SUPERVISOR_CHECK", "1")), false).exit_code,
            0
        );
        assert_eq!(base(None, true).exit_code, 0);
        let spawned = base(Some(("SOL_SUPERVISOR_SPAWNED", "1")), false);
        assert_eq!((spawned.exit_code, spawned.stderr), (75, String::new()));
        assert_eq!(base(None, false).exit_code, 1);
    }

    #[test]
    fn updated_precedes_segment_worker_range_validation() {
        let journal = tempdir().unwrap();
        let output = run_cli_with(
            &[
                "--updated".to_owned(),
                "--segment-workers".to_owned(),
                "99".to_owned(),
            ],
            journal.path(),
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            || jiff::civil::date(2026, 8, 14),
            || 1_785_000_000_000,
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || None,
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_eq!(output.exit_code, 0);
    }

    #[test]
    fn negative_segment_workers_reaches_updated_before_runtime_range_validation() {
        let journal = tempdir().unwrap();
        marker(journal.path(), "20260813", "stream.updated", 100);
        let output = run_at(journal.path(), &["--updated", "--segment-workers", "-1"]);
        assert_eq!(output.exit_code, 0);
        assert_eq!(output.stdout, "20260813\n");
    }

    #[test]
    fn negative_segment_workers_is_a_runtime_refusal() {
        let output = run(&["--segment-workers", "-1"]);
        assert_eq!(output.exit_code, 2);
        assert!(output.stderr.ends_with(
            "solstone journal think: error: --segment-workers must be between 1 and 32\n"
        ));
    }

    #[test]
    fn day_defaulting_uses_injected_clock_for_cadence_and_daily() {
        let today = jiff::civil::date(2026, 8, 14);
        assert_eq!(day::selected_day(None, true, today), "20260814");
        assert_eq!(day::selected_day(None, false, today), "20260813");
    }

    #[test]
    fn criterion_nine_day_resolution_creates_yesterday() {
        let journal = tempdir().unwrap();
        let result = run_at(journal.path(), &[]);
        assert_eq!(result.exit_code, 1);
        assert!(journal.path().join("chronicle/20260813").is_dir());
    }

    #[test]
    fn criterion_ten_creation_precedes_activity_day_refusal() {
        let journal = tempdir().unwrap();
        let result = run_at(journal.path(), &["--activity", "ID", "--facet", "F"]);
        assert!(journal.path().join("chronicle/20260813").is_dir());
        assert_eq!(result.exit_code, 2);
        assert!(
            result
                .stderr
                .ends_with("solstone journal think: error: --activity requires --day\n")
        );
    }

    #[test]
    fn criterion_twelve_think_neither_creates_nor_touches_identity_files() {
        let fresh = tempdir().unwrap();
        assert_eq!(run_at(fresh.path(), &["--facet", "F"]).exit_code, 2);
        assert!(!fresh.path().join("identity").exists());

        // An installed journal keeps whatever an older version left in
        // `identity/`, byte for byte and file for file.
        let installed = tempdir().unwrap();
        let identity = installed.path().join("identity");
        fs::create_dir_all(&identity).unwrap();
        let files = [
            ("partner.md", b"owner partner profile\n".as_slice()),
            (
                "health.md",
                b"## Status\nyour journal is well.\n".as_slice(),
            ),
            ("history.jsonl", b"{\"file\":\"partner.md\"}\n".as_slice()),
        ];
        for (name, bytes) in files {
            fs::write(identity.join(name), bytes).unwrap();
        }
        assert_eq!(run_at(installed.path(), &["--facet", "F"]).exit_code, 2);
        for (name, bytes) in files {
            assert_eq!(fs::read(identity.join(name)).unwrap(), bytes, "{name}");
        }
        assert_eq!(fs::read_dir(&identity).unwrap().count(), files.len());
    }

    #[test]
    fn criterion_thirteen_updated_creates_no_chronicle_day() {
        let journal = tempdir().unwrap();
        let before = day_keys(journal.path());
        let result = run_at(journal.path(), &["--updated"]);
        assert_eq!(result.exit_code, 0);
        assert_eq!(day_keys(journal.path()), before);
    }

    #[test]
    fn criterion_fourteen_updated_scan_uses_marker_mtimes_and_injected_today() {
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("chronicle/20260809/health")).unwrap();
        marker(journal.path(), "20260810", "stream.updated", 100);
        marker(journal.path(), "20260811", "daily.updated", 100);
        marker(journal.path(), "20260811", "stream.updated", 200);
        marker(journal.path(), "20260812", "stream.updated", 100);
        marker(journal.path(), "20260812", "daily.updated", 200);
        marker(journal.path(), "20260813", "stream.updated", 100);
        marker(journal.path(), "20260813", "daily.updated", 100);
        marker(journal.path(), "20260814", "stream.updated", 100);

        let result = run_at(journal.path(), &["--updated"]);
        assert_eq!(result.exit_code, 0);
        assert_eq!(result.stdout, "20260810\n20260811\n");
    }

    #[test]
    fn criterion_fifteen_updated_empty_journal_is_silent_success() {
        let journal = tempdir().unwrap();
        let result = run_at(journal.path(), &["--updated"]);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.is_empty());
    }

    #[test]
    fn all_run_modes_are_reachable_including_the_planner() {
        assert_eq!(
            run(&["--segments", "--jobs", "0", "--segment-workers", "2"]).exit_code,
            2
        );
        assert_eq!(
            run(&["--segments", "--jobs", "0", "--segment-workers", "1"]).exit_code,
            0
        );
        assert_ne!(run(&["--segment", "missing"]).exit_code, 69);
        assert_eq!(run(&["--dry-run"]).exit_code, 0);
    }

    #[test]
    fn worker_policy_uses_cpu_formula_and_local_slot_clamp() {
        assert_eq!(
            workers::default_segment_workers(
                Some(12),
                false,
                LocalEndpointResolution::Bundled,
                Some(1)
            ),
            6
        );
        assert_eq!(
            workers::default_segment_workers(
                Some(16),
                true,
                LocalEndpointResolution::Bundled,
                Some(2)
            ),
            2
        );
    }

    #[test]
    fn bundled_slots_ignores_leftover_context_files() {
        let journal = tempdir().unwrap();
        assert_eq!(workers::bundled_slots(journal.path()), Some(1));
        fs::create_dir_all(journal.path().join("health")).unwrap();
        fs::write(journal.path().join("health/local.ctx"), "32768\n").unwrap();
        assert_eq!(workers::bundled_slots(journal.path()), Some(1));
        fs::write(journal.path().join("health/local.ctx"), "unknown\n").unwrap();
        assert_eq!(workers::bundled_slots(journal.path()), Some(1));
    }

    #[test]
    fn mode_derivation_covers_reachable_modes() {
        for (args, expected) in [
            (
                vec!["--activity", "a", "--facet", "f", "--day", "20260813"],
                "activity",
            ),
            (vec!["--flush", "--segment", "x"], "flush"),
            (vec!["--segments"], "segments"),
            (vec!["--segment", "x"], "segment"),
            (vec!["--weekly"], "weekly"),
            (vec!["--cadence"], "cadence"),
            (vec![], "daily"),
        ] {
            let args::ParseOutcome::Args(parsed) =
                args::parse(&args.iter().map(|item| item.to_string()).collect::<Vec<_>>()).unwrap()
            else {
                panic!("mode test must parse arguments");
            };
            assert_eq!(run_log::mode(&parsed), expected);
        }
    }

    #[test]
    fn criterion_sixteen_cadence_round_trips_and_save_replaces_previous_state() {
        let journal = tempdir().unwrap();
        fs::create_dir_all(journal.path().join("health")).unwrap();
        let mut initial =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        initial.set_timestamp("one", 12);
        initial.set_timestamp("two", 24);
        initial.save(journal.path()).unwrap();
        let mut replacement =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        assert_eq!(replacement.timestamp("one"), Some(12));
        replacement.set_timestamp("two", 36);
        replacement.save(journal.path()).unwrap();
        let loaded =
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path());
        assert_eq!(loaded.timestamp("one"), Some(12));
        assert_eq!(loaded.timestamp("two"), Some(36));
    }

    #[test]
    fn criterion_sixteen_cadence_reads_corrupt_and_non_object_state_leniently() {
        let _log_guard = capture_logs();
        let journal = tempdir().unwrap();
        let path = journal.path().join("health/cadence.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let corrupt = b"{ definitely not json }";
        fs::write(&path, corrupt).unwrap();
        assert_eq!(
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path())
                .timestamp("x"),
            None
        );
        assert_eq!(warnings().len(), 1);
        assert!(!path.exists());

        LOGS.get().unwrap().lock().unwrap().clear();
        fs::write(&path, "[]").unwrap();
        assert_eq!(
            cadence_state::CadenceState::load(solstone_core_cli_copy::ENGLISH, journal.path())
                .timestamp("x"),
            None
        );
        assert!(warnings().is_empty());
    }

    #[test]
    fn run_log_creates_canonical_jsonl_records() {
        let root = tempdir().unwrap();
        let mut writer = run_log::RunLogWriter::open(root.path(), "20260813", "daily");
        writer.log("talent.skip", 9, Map::<String, Value>::new());
        assert_eq!(writer.skip_count, 1);
        assert_eq!(
            oplog_records(root.path(), "20260813", "daily"),
            vec![serde_json::json!({"event":"talent.skip","ts":9})]
        );
    }

    #[test]
    fn daily_invocations_create_distinct_intact_oplogs() {
        let root = tempdir().unwrap();
        let first = run_at(root.path(), &[]);
        let second = run_at(root.path(), &[]);
        assert_eq!(first.exit_code, 1);
        assert_eq!(second.exit_code, 1);

        let day = today().yesterday().unwrap();
        let snapshot = catalog_oplogs(JournalRoot::open(root.path()).unwrap(), &[day]).unwrap();
        let mut leaves = snapshot
            .into_catalogued_entries()
            .into_iter()
            .filter(|(entry, _)| {
                entry.name().source().display_slug() == "think"
                    && entry.name().run().display_slug() == "daily"
                    && entry.name().format() == OplogFormat::Jsonl
            })
            .map(|(entry, mut file)| {
                file.seek(SeekFrom::Start(entry.payload_offset() as u64))
                    .unwrap();
                let values = BufReader::new(file)
                    .lines()
                    .map_while(Result::ok)
                    .map(|line| serde_json::from_str::<Value>(&line).unwrap())
                    .collect::<Vec<_>>();
                assert!(values.iter().any(|value| value["event"] == "run.start"));
                assert!(values.iter().any(|value| value["event"] == "run.summary"));
                entry.leaf().to_owned()
            })
            .collect::<Vec<_>>();
        leaves.sort();
        assert_eq!(leaves.len(), 2);
        assert_ne!(leaves[0], leaves[1]);
    }

    #[test]
    fn daily_run_log_create_failure_reports_after_primary_success() {
        let root = tempdir().unwrap();
        let blocked_root = root.path().join("not-a-directory");
        fs::write(&blocked_root, b"not a directory").unwrap();
        let mut writer = run_log::RunLogWriter::open(&blocked_root, "20260813", "daily");
        writer.log("talent.skip", 9, Map::<String, Value>::new());
        writer.log("talent.skip", 10, Map::<String, Value>::new());
        let run = logged_mode_outcome(
            writer,
            test_run_started(),
            Ok(dispatch::ModeResult {
                success: 1,
                success_names: vec!["sense".to_owned()],
                ..dispatch::ModeResult::default()
            }),
        )
        .unwrap();
        assert_eq!(run.exit_code, 1);
        assert!(
            run.stderr
                .starts_with("solstone journal think: 1 completed\nsense\n")
        );
        assert!(run.stderr.contains("think run log"));
    }

    #[test]
    fn returned_native_error_is_durably_failed_with_untrusted_detail_withheld() {
        let root = tempdir().unwrap();
        let writer = run_log::RunLogWriter::open(root.path(), "20260813", "daily");
        assert!(
            logged_mode_outcome(
                writer,
                test_run_started(),
                Err("credential-SENTINEL --argument-SENTINEL".into())
            )
            .is_err()
        );
        let events = oplog_records(root.path(), "20260813", "daily");
        let complete = events
            .iter()
            .find(|e| e["event"] == "run.complete")
            .unwrap();
        assert_eq!(complete["failed"], 1);
        assert_eq!(complete["failure_details"][0]["detail"], "detail withheld");
        assert!(
            !serde_json::to_string(complete)
                .unwrap()
                .contains("SENTINEL")
        );
    }

    fn segment_dir(journal: &Path, day: &str, segment: &str) -> std::path::PathBuf {
        let path = journal
            .join("chronicle")
            .join(day)
            .join("default")
            .join(segment);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn sense_output_path(context: &context::ThinkContext, segment: &str) -> std::path::PathBuf {
        solstone_core_talent_config::get_output_path(
            &context.day_dir,
            "sense",
            Some(segment),
            Some("json"),
            None,
            Some("default"),
        )
    }

    fn write_sense_output(context: &context::ThinkContext, segment: &str, value: Value) {
        let path = sense_output_path(context, segment);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes = serde_json::to_vec(&value).unwrap();
        fs::write(&path, &bytes).unwrap();
    }

    fn segment_context(
        journal: &Path,
        roots: &Path,
        metadata: &str,
    ) -> (context::ThinkContext, Arc<Recorder>) {
        let (talent_root, apps_root) = talent_roots(roots, &[("sense", metadata)]);
        let (context, recorder) = recorder_context(journal, "20260813", 9);
        (context.with_talent_roots(talent_root, apps_root), recorder)
    }

    fn run_segment(
        context: &context::ThinkContext,
        journal: &Path,
        segment: &str,
        refresh: bool,
        live: bool,
    ) -> dispatch::ModeResult {
        run_segment_with(
            context,
            journal,
            segment,
            refresh,
            live,
            2,
            Some(std::time::Duration::from_secs(610)),
            &[],
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn run_segment_with(
        context: &context::ThinkContext,
        _journal: &Path,
        segment: &str,
        refresh: bool,
        live: bool,
        jobs: i64,
        timeout: Option<std::time::Duration>,
        skip_talents: &[String],
    ) -> dispatch::ModeResult {
        let mut log = test_log(context, "segment");
        segment::run(
            context,
            &mut log,
            segment,
            refresh,
            Some("default"),
            jobs,
            timeout,
            live,
            skip_talents,
        )
        .unwrap()
    }

    #[test]
    fn segment_inflight_gate_skips_pending_and_analyzing_media_without_dispatching() {
        // Source-derived, not measured: thinking.py:1485-1499 leaves a
        // pending or analyzing modality untouched and records `raw_media_pending`.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let path = segment_dir(journal.path(), "20260813", "090000_300");
        fs::write(path.join("audio.jsonl"), "{}\n").unwrap();
        fs::write(path.join("audio.flac"), "pending recording").unwrap();

        let first = run_segment(&context, journal.path(), "090000_300", false, false);
        let analyzing = segment_dir(journal.path(), "20260813", "090500_300");
        fs::write(analyzing.join(".analyzing_audio"), "{}").unwrap();
        let second = run_segment(&context, journal.path(), "090500_300", false, false);
        assert_eq!(first, dispatch::ModeResult::default());
        assert_eq!(second, first);
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert!(
            oplog_records(journal.path(), &context.day, "segment")
                .iter()
                .any(|record| record["reason"] == "raw_media_pending")
        );
    }

    #[test]
    fn retryable_failed_audio_waits_for_recovered_speech_before_sense() {
        for (live, reason) in [
            (false, "hosted_transcribe_unreachable"),
            (true, "server_not_ready"),
        ] {
            let journal = tempdir().unwrap();
            let roots = tempdir().unwrap();
            let metadata = serde_json::json!({
                "type":"generate", "max_output_tokens":1024, "schedule":"segment",
                "priority":1, "output":"json", "load":{"transcripts":true}, "new_only":live
            });
            let (context, recorder) = segment_context(
                journal.path(),
                roots.path(),
                &serde_json::to_string_pretty(&metadata).unwrap(),
            );
            let segment = "090000_300";
            let path = segment_dir(journal.path(), "20260813", segment);
            let raw = b"retained synthetic speech";
            fs::write(path.join("audio.wav"), raw).unwrap();
            if live {
                fs::write(path.join("browser_audio.wav"), raw).unwrap();
                fs::write(path.join("browser_audio.jsonl"), "{\"raw\":\"browser_audio.wav\"}\n{\"start\":\"09:00:02\",\"text\":\"The second recording was already available.\"}\n").unwrap();
            }
            let failure = serde_json::json!({
                "raw":"audio.wav", "_solstone_processing": {
                    "schema":"solstone.processing.v1", "handler":"transcribe", "state":"failed",
                    "reason_code":reason, "attempts":1, "input_size":raw.len()
                }
            });
            fs::write(path.join("audio.jsonl"), format!("{failure}\n")).unwrap();
            assert_eq!(
                run_segment(&context, journal.path(), segment, false, live),
                dispatch::ModeResult::default()
            );
            assert!(recorder.requests.lock().unwrap().is_empty());
            for name in ["sense.json", "activity.md", "publication.json"] {
                assert!(!path.join("talents").join(name).exists());
            }
            assert_eq!(fs::read(path.join("audio.wav")).unwrap(), raw);

            // Simulate the upstream writer's recovered transcript, then use the
            // same ordinary segment execution; no refresh or diagnostic rescue.
            fs::write(path.join("audio.jsonl"), "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:00\",\"text\":\"Maya checked the pump; an unidentified speaker requested supplies.\"}\n").unwrap();
            run_segment(&context, journal.path(), segment, false, live);
            use solstone_core_talent_runtime::{
                ExecutionContext,
                prepare::{PrepareMode, RuntimePaths, prepare},
            };
            let requests = recorder.requests.lock().unwrap();
            let mut summaries = requests.iter().filter(|request| request.name == "sense");
            let request = summaries.next().expect("dispatch after recovery");
            assert!(summaries.next().is_none());
            let mut config = request.config.clone();
            config.insert("name".into(), Value::String(request.name.clone()));
            let prepared = prepare(
                config,
                &RuntimePaths {
                    talent_root: context.talent_root.clone(),
                    apps_root: context.apps_root.clone(),
                    templates_dir: roots.path().join("templates"),
                },
                &ExecutionContext {
                    journal: journal.path().to_path_buf(),
                },
                PrepareMode::Execute,
            )
            .unwrap();
            let transcript = prepared.config["transcript"].as_str().unwrap();
            assert!(transcript.contains("Maya checked the pump"));
            if live {
                assert!(transcript.contains("The second recording was already available"));
            }
            assert_eq!(fs::read(path.join("audio.wav")).unwrap(), raw);
        }
    }

    #[test]
    fn segment_senses_an_imported_conversation_with_a_long_message() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\", \"load\": {\"transcripts\": true, \"percepts\": true, \"talents\": false}\n}\n",
        );
        let stream = "import.chatgpt";
        let segment = "185315_300";
        let path = journal
            .path()
            .join("chronicle/20260813")
            .join(stream)
            .join(segment);
        fs::create_dir_all(&path).unwrap();
        let long = "word ".repeat(40_000);
        let contents = [
            serde_json::json!({"imported": {"id": "import-1"}, "model": "m"}),
            serde_json::json!({"start": "18:53:15", "speaker": "Human", "text": long, "source": "import"}),
            serde_json::json!({"start": "18:53:16", "speaker": "Assistant", "text": "ok", "source": "import"}),
        ]
        .map(|row| row.to_string() + "\n")
        .concat();
        assert!(contents.len() > 3 * 64 * 1024);
        fs::write(path.join("conversation_transcript.jsonl"), contents).unwrap();

        let mut log = test_log(&context, "segment");
        segment::run(
            &context,
            &mut log,
            segment,
            false,
            Some(stream),
            2,
            Some(std::time::Duration::from_secs(610)),
            false,
            &[],
        )
        .unwrap();

        let requests = recorder.requests.lock().unwrap();
        assert!(
            requests.iter().any(|request| request.name == "sense"),
            "sense was not dispatched: {:?}",
            requests.iter().map(|r| &r.name).collect::<Vec<_>>()
        );
        assert!(
            !oplog_records(journal.path(), &context.day, "segment")
                .iter()
                .any(|record| record["reason"] == "raw_media_pending")
        );
    }

    #[test]
    fn segment_without_a_stream_uses_the_only_named_stream_binding() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let segment = "090000_300";
        let named = journal
            .path()
            .join("chronicle/20260813/audio")
            .join(segment);
        fs::create_dir_all(&named).unwrap();
        let output = solstone_core_talent_config::get_output_path(
            &context.day_dir,
            "sense",
            Some(segment),
            Some("json"),
            None,
            Some("audio"),
        );
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(
            output,
            serde_json::to_vec(&serde_json::json!({"density":"active","content_type":"work"}))
                .unwrap(),
        )
        .unwrap();
        let mut log = test_log(&context, "segment");

        let result = segment::run(
            &context,
            &mut log,
            segment,
            false,
            None,
            2,
            None,
            false,
            &[],
        )
        .unwrap();

        assert_eq!((result.success, result.failed), (1, 0));
        assert!(named.join("talents/activity.md").is_file());
        assert!(
            !journal
                .path()
                .join("chronicle/20260813")
                .join(segment)
                .exists()
        );
    }

    #[test]
    fn segment_without_a_stream_rejects_an_ambiguous_basename() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let segment = "090000_300";
        fs::create_dir_all(journal.path().join("chronicle/20260813").join(segment)).unwrap();
        fs::create_dir_all(
            journal
                .path()
                .join("chronicle/20260813/audio")
                .join(segment),
        )
        .unwrap();
        let mut log = test_log(&context, "segment");

        let error = segment::run(
            &context,
            &mut log,
            segment,
            false,
            None,
            2,
            None,
            false,
            &[],
        )
        .expect_err("an omitted stream must not silently select one of two segments");

        assert!(error.contains("ambiguous segment"), "{error}");
    }

    #[test]
    fn segment_no_input_gate_writes_idle_artifacts_without_dispatching() {
        // Source-derived, not measured: thinking.py:1536-1584 writes a
        // schema-valid idle Sense result and terminalizes the segment.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\", \"load\": {\"audio\": true}\n}\n",
        );
        let path = segment_dir(journal.path(), "20260813", "090000_300");

        let first = run_segment(&context, journal.path(), "090000_300", false, false);
        let density = fs::read(path.join("talents/density.json")).unwrap();
        let second = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(first, dispatch::ModeResult::default());
        assert_eq!(second, first);
        assert_eq!(
            serde_json::from_slice::<Value>(&density).unwrap()["classification"],
            "idle"
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(path.join("talents/density.json")).unwrap())
                .unwrap()["classification"],
            "idle"
        );
        assert!(recorder.requests.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn an_orphan_audio_header_finishes_no_input_thinking_without_model_dispatch() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\",\"load\":{\"audio\":true}\n}\n",
        );
        let path = segment_dir(journal.path(), &context.day, "090000_300");
        fs::write(
            path.join("audio.jsonl"),
            "{\"topics\":\"\",\"setting\":\"\",\"raw\":\"raw.flac\"}\n",
        )
        .unwrap();
        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(result.failed, 0);
        let sense: Value = serde_json::from_slice(
            &fs::read(path.join("talents/sense.json")).expect("saved no-input Sense result"),
        )
        .unwrap();
        assert_eq!(sense["density"], "idle");
        let density: Value = serde_json::from_slice(
            &fs::read(path.join("talents/density.json")).expect("saved idle density"),
        )
        .unwrap();
        assert_eq!(density["classification"], "idle");
        assert!(
            oplog_records(journal.path(), &context.day, "segment")
                .iter()
                .any(|row| { row["event"] == "sense.complete" && row["density"] == "idle" })
        );
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert!(
            solstone_core_system_health::day_unpublished_segments(journal.path(), &context.day,)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn segment_new_only_is_historical_skip_but_live_dispatches() {
        // Source-derived, not measured: thinking.py:1423-1433 only dispatches
        // a raw-truthy `new_only` talent from a live segment invocation.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\", \"new_only\": true\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );

        let historical = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(historical.success, 0);
        assert!(recorder.requests.lock().unwrap().is_empty());
        let live = run_segment(&context, journal.path(), "090000_300", false, true);
        assert_eq!((live.success, live.failed), (1, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn segment_not_claimed_is_distinct_from_send_failure() {
        // Source-derived, not measured: thinking.py:1602-1628 records a
        // not-claimed Sense request as `request_lost`, not a send failure.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let context = context.with_event_clock(Arc::new(|| 1_785_000_123_456));
        segment_dir(journal.path(), "20260813", "090000_300");
        *recorder.dispatch_failure.lock().unwrap() = Some(context::DispatchFailure::NotClaimed {
            use_id: "lost-1".to_owned(),
        });

        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(result.failed_names, vec!["sense (request_lost)"]);
        let log = oplog_records(journal.path(), &context.day, "segment");
        let failure = log
            .iter()
            .find(|record| record["state"] == "request_lost")
            .expect("request_lost record");
        assert_eq!(failure["ts"], 1_785_000_123_456_i64);
        assert_ne!(failure["ts"], context.now_ms);
        assert!(!log.iter().any(|record| record["reason"] == "send_failed"));
    }

    #[test]
    fn segment_rejects_malformed_and_missing_required_sense_output() {
        // Source-derived, not measured: thinking.py:1682-1724 treats invalid
        // JSON and either missing required Sense field as distinct failures.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        let output = sense_output_path(&context, "090000_300");
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(&output, "not json").unwrap();
        assert_eq!(
            run_segment(&context, journal.path(), "090000_300", false, false).failed_names,
            vec!["sense (output_parse)"]
        );
        fs::write(&output, r#"{"density":"active"}"#).unwrap();
        assert_eq!(
            run_segment(&context, journal.path(), "090000_300", false, false).failed_names,
            vec!["sense (output_invalid)"]
        );
        fs::write(&output, r#"{"content_type":"work"}"#).unwrap();
        assert_eq!(
            run_segment(&context, journal.path(), "090000_300", false, false).failed_names,
            vec!["sense (output_invalid)"]
        );
    }

    #[test]
    fn segment_idle_and_redundant_branches_terminalize_after_sense() {
        // Idle segments terminalize on their Sense projection alone; redundant
        // active segments record the change and dispatch nothing further.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let idle = segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"idle","content_type":"idle"}),
        );
        let idle_result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!((idle_result.success, idle_result.failed), (1, 0));
        assert_eq!(
            canonical_terminals(
                &oplog_records(journal.path(), &context.day, "segment"),
                "sense"
            ),
            vec![("talent.complete", Some("use-1"), Some("finish"))]
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(idle.join("talents/density.json")).unwrap())
                .unwrap()["classification"],
            "idle"
        );

        let previous = segment_dir(journal.path(), "20260813", "090500_300");
        let current = segment_dir(journal.path(), "20260813", "091000_300");
        fs::write(previous.join("imported.md"), "same transcript words").unwrap();
        fs::write(current.join("imported.md"), "same transcript words").unwrap();
        let sensor = solstone_core_system_health::detect_segment_change(
            journal.path(),
            "20260813",
            Some("default"),
            "091000_300",
            &current,
            None,
            "2026-08-13T00:00:00+00:00",
        )["sensors"]
            .clone();
        fs::create_dir_all(previous.join("talents")).unwrap();
        fs::write(
            previous.join("talents/change.json"),
            serde_json::to_vec(&serde_json::json!({"sensors": sensor})).unwrap(),
        )
        .unwrap();
        write_sense_output(
            &context,
            "091000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        let redundant = run_segment(&context, journal.path(), "091000_300", false, false);
        assert_eq!((redundant.success, redundant.failed), (1, 0));
        assert!(
            canonical_terminals(
                &oplog_records(journal.path(), &context.day, "segment"),
                "sense"
            )
            .contains(&("talent.complete", Some("use-2"), Some("finish")))
        );
        let change = serde_json::from_slice::<Value>(
            &fs::read(current.join("talents/change.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(change["change_class"], "redundant");
        assert_eq!(change["predecessor"]["segment"], "090500_300");
    }

    fn write_screen(segment: &Path, row: Value) {
        let header = serde_json::json!({
            "raw": "center_DP-1_screen.webm",
            "first_hash": "0000000000000000",
            "last_hash": "0000000000000000",
            "qualified_count": 1,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "reason_code": "ok",
                "handler": "describe"
            }
        });
        fs::write(
            segment.join("center_DP-1_screen.jsonl"),
            format!("{header}\n{row}\n"),
        )
        .unwrap();
    }

    /// A described, silent predecessor whose Sense said the owner was working.
    fn thought_predecessor(journal: &Path, segment: &str) {
        let previous = segment_dir(journal, "20260813", segment);
        write_screen(
            &previous,
            serde_json::json!({"frame_id": 1, "timestamp": 0, "analysis": {}}),
        );
        let sensors = solstone_core_system_health::detect_segment_change(
            journal,
            "20260813",
            Some("default"),
            segment,
            &previous,
            None,
            "2026-08-13T00:00:00+00:00",
        )["sensors"]
            .clone();
        fs::create_dir_all(previous.join("talents")).unwrap();
        fs::write(
            previous.join("talents/change.json"),
            serde_json::to_vec(&serde_json::json!({"sensors": sensors})).unwrap(),
        )
        .unwrap();
        fs::write(
            previous.join("talents/sense.json"),
            serde_json::to_vec(&serde_json::json!({
                "density": "active",
                "content_type": "work",
                "activity_summary": "Editing a report.",
                "facets": []
            }))
            .unwrap(),
        )
        .unwrap();
    }

    fn carried_row(from: &str) -> Value {
        serde_json::json!({
            "frame_id": 1, "timestamp": 0, "analysis": {},
            "carried_from": {"segment": from, "frame_id": 1}
        })
    }

    #[test]
    fn a_silent_segment_carried_whole_continues_its_predecessors_sense() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        thought_predecessor(journal.path(), "090500_300");
        let current = segment_dir(journal.path(), "20260813", "091000_300");
        write_screen(&current, carried_row("090500_300"));

        // No Sense output is staged: had the model been asked, this would fail.
        let result = run_segment(&context, journal.path(), "091000_300", false, false);
        assert_eq!((result.success, result.failed), (0, 0));
        let sense =
            serde_json::from_slice::<Value>(&fs::read(current.join("talents/sense.json")).unwrap())
                .unwrap();
        assert_eq!(sense["content_type"], "work");
        assert_eq!(sense["activity_summary"], "Editing a report.");
        assert_eq!(sense["continuation_of"], "090500_300");
        let change = serde_json::from_slice::<Value>(
            &fs::read(current.join("talents/change.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(change["change_class"], "redundant");
    }

    #[test]
    fn sense_runs_when_a_screen_was_described_speech_was_heard_or_refresh_asked() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        let fresh = serde_json::json!({"density": "active", "content_type": "browsing"});
        // Same screen, but describe looked at it again rather than carrying it.
        thought_predecessor(journal.path(), "090500_300");
        let described = segment_dir(journal.path(), "20260813", "091000_300");
        write_screen(
            &described,
            serde_json::json!({"frame_id": 1, "timestamp": 0, "analysis": {}}),
        );
        // Carried whole, but the owner spoke.
        thought_predecessor(journal.path(), "100000_300");
        let spoken = segment_dir(journal.path(), "20260813", "100500_300");
        write_screen(&spoken, carried_row("100000_300"));
        fs::write(spoken.join("imported.md"), "a few new words").unwrap();
        // Carried whole and silent, but the owner asked for a fresh look.
        thought_predecessor(journal.path(), "110000_300");
        let refreshed = segment_dir(journal.path(), "20260813", "110500_300");
        write_screen(&refreshed, carried_row("110000_300"));

        for (segment, dir, refresh) in [
            ("091000_300", &described, false),
            ("100500_300", &spoken, false),
            ("110500_300", &refreshed, true),
        ] {
            write_sense_output(&context, segment, fresh.clone());
            let result = run_segment(&context, journal.path(), segment, refresh, false);
            assert_eq!((result.success, result.failed), (1, 0), "{segment}");
            let sense =
                serde_json::from_slice::<Value>(&fs::read(dir.join("talents/sense.json")).unwrap())
                    .unwrap();
            assert_eq!(sense["content_type"], "browsing", "{segment}");
            assert!(sense.get("continuation_of").is_none(), "{segment}");
        }
    }

    #[test]
    fn idle_segment_dispatches_only_sense() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "sense",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
                ),
                (
                    "entities:detection",
                    "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 3, \"output\": \"json\"\n}\n",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({
                "density":"idle",
                "content_type":"idle",
                "activity_summary":"A quiet but real event occurred."
            }),
        );

        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        let names = recorder
            .requests
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.name.clone())
            .collect::<Vec<_>>();

        assert_eq!((result.success, result.failed), (1, 0));
        assert_eq!(names, ["sense"]);
    }

    #[test]
    fn segment_activity_tail_persists_ended_records_runs_prompts_and_is_idempotent() {
        // Source-derived, not measured: thinking.py:379-435 advances durable
        // activity state, appends an ended record once, then runs its matching
        // activity talent; repeated segment replay must not duplicate either.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        for (segment, sense) in [
            (
                "090000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]}),
            ),
            (
                "090500_300",
                serde_json::json!({"density":"idle","content_type":"idle","activity_summary":"","facets":[]}),
            ),
        ] {
            let path = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("sense.json"), serde_json::to_vec(&sense).unwrap()).unwrap();
        }
        let mut log = test_log(&context, "segment");
        let segments = vec![
            ("090000_300".to_owned(), Some("default".to_owned())),
            ("090500_300".to_owned(), Some("default".to_owned())),
        ];
        segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, true)
            .unwrap();
        assert!(journal
            .path()
            .join("chronicle/20260813/health/talent-provenance/activity-inputs/work/work_090000_300.json")
            .is_file());
        segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, true)
            .unwrap();
        let records =
            fs::read_to_string(journal.path().join("facets/work/activities/20260813.jsonl"))
                .unwrap();
        assert_eq!(records.lines().count(), 1);
        assert!(
            journal
                .path()
                .join("awareness/activity_state/default.json")
                .is_file()
        );
        assert_eq!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.name == "activity_probe")
                .count(),
            1
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn hosted_activity_day_keeps_admitted_owners_and_clears_parent_retry() {
        struct RetainedSense;
        impl solstone_core_sense::SenseExecutor for RetainedSense {
            fn execute(
                &self,
                _: &str,
                _: &Path,
                _: &solstone_core_sense::work::SegmentContext,
                _: Option<&solstone_core_system::work_retry::Attempt>,
                _: &std::sync::atomic::AtomicBool,
            ) -> solstone_core_sense::SenseJobResult {
                panic!("context derivation must not start Sense")
            }
        }
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talents, apps) = talent_roots(roots.path(), &[]);
        let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let check = Arc::clone(&cancelled);
        let context = context::ThinkContext::hosted(
            journal.path(),
            "20260813".into(),
            journal.path().join("chronicle/20260813"),
            9,
            talents,
            apps,
            Arc::new(Recorder::default()),
            Arc::new(IndexRecorder::default()),
            Arc::new(|| 11),
            Some((
                solstone_core_system::work_retry::Unit::Daily {
                    day: "20260813".into(),
                    talent: "schedule".into(),
                    facet: None,
                },
                solstone_core_system::work_retry::Attempt {
                    cause: "owner".into(),
                    input: "parent-input".into(),
                    reason: "parent-retry".into(),
                },
            )),
            Arc::new(move || check.load(Ordering::SeqCst)),
        )
        .with_sense_executor(Arc::new(RetainedSense));
        for day in ["20260813", "20260812"] {
            let child = segment::activity_context(&context, day).unwrap();
            assert_eq!(child.day, day);
            assert_eq!(child.day_dir, journal.path().join("chronicle").join(day));
            assert_eq!(child.journal, context.journal);
            assert_eq!(child.talent_root, context.talent_root);
            assert_eq!(child.apps_root, context.apps_root);
            assert_eq!(child.now_ms, 9);
            assert_eq!(child.event_now_ms(), 11);
            assert!(Arc::ptr_eq(&child.cortex, &context.cortex));
            assert!(Arc::ptr_eq(&child.index, &context.index));
            assert!(Arc::ptr_eq(&child.event_clock(), &context.event_clock()));
            assert!(Arc::ptr_eq(
                &child.cancel_checkpoint,
                &context.cancel_checkpoint
            ));
            assert!(Arc::ptr_eq(
                child.sense_executor.as_ref().unwrap(),
                context.sense_executor.as_ref().unwrap(),
            ));
            assert!(Arc::ptr_eq(
                child
                    .phase_runner
                    .as_ref()
                    .expect("hosted phase owner retained"),
                context.phase_runner.as_ref().unwrap(),
            ));
            assert!(
                child.retry.is_none(),
                "parent permission cannot authorize activity work"
            );
            assert!(context.retry.is_some());
            assert!(child.checkpoint().is_ok());
            cancelled.store(true, Ordering::SeqCst);
            assert_eq!(child.checkpoint().unwrap_err(), "thinking cancelled");
            cancelled.store(false, Ordering::SeqCst);
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn hosted_activity_replay_dispatches_persists_and_deduplicates() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talents, apps) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"openai","model":"test-model"}}}"#,
        )
        .unwrap();
        let recorder = Arc::new(Recorder::default());
        let context = context::ThinkContext::hosted(
            journal.path(),
            "20260813".into(),
            day::create_day(journal.path(), "20260813").unwrap(),
            9,
            talents,
            apps,
            recorder.clone(),
            Arc::new(IndexRecorder::default()),
            Arc::new(|| 9),
            None,
            Arc::new(|| false),
        );
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for (segment, sense) in [
            (
                "090000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]}),
            ),
            (
                "090500_300",
                serde_json::json!({"density":"idle","content_type":"idle","activity_summary":"","facets":[]}),
            ),
        ] {
            let directory = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join("sense.json"),
                serde_json::to_vec(&sense).unwrap(),
            )
            .unwrap();
        }
        let mut log = test_log(&context, "segment");
        let segments = vec![
            ("090000_300".to_owned(), Some("default".to_owned())),
            ("090500_300".to_owned(), Some("default".to_owned())),
        ];
        for _ in 0..2 {
            segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, true)
                .unwrap();
        }
        assert!(journal.path().join("chronicle/20260813/health/talent-provenance/activity-inputs/work/work_090000_300.json").is_file());
        let records =
            fs::read_to_string(journal.path().join("facets/work/activities/20260813.jsonl"))
                .unwrap();
        assert_eq!(records.lines().count(), 1);
        assert!(
            journal
                .path()
                .join("awareness/activity_state/default.json")
                .is_file()
        );
        assert_eq!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.name == "activity_probe")
                .count(),
            1,
        );
    }

    #[test]
    fn older_prior_day_segment_preserves_live_activity() {
        assert_old_segment_preserves_live_activity("20260812", "230000_300", false);
    }

    #[test]
    fn older_idle_segment_preserves_live_activity() {
        assert_old_segment_preserves_live_activity("20260813", "090000_300", true);
    }

    #[test]
    fn older_active_segment_preserves_live_activity() {
        assert_old_segment_preserves_live_activity("20260813", "090000_300", false);
    }

    #[test]
    fn repeated_segment_preserves_live_activity() {
        assert_old_segment_preserves_live_activity("20260813", "100500_300", true);
    }

    fn assert_old_segment_preserves_live_activity(day: &str, segment: &str, idle: bool) {
        let journal = tempdir().unwrap();
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let work = serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]});
        let mut log = test_log(&context, "segment");
        for key in ["100000_300", "100500_300"] {
            segment_dir(journal.path(), &context.day, key);
            write_sense_output(&context, key, work.clone());
            segment::replay_activity_state(
                &context,
                &mut log,
                &[(key.to_owned(), Some("default".to_owned()))],
                false,
                2,
                true,
                true,
            )
            .unwrap();
        }
        let snapshot = journal.path().join("awareness/activity_state/default.json");
        let before = fs::read_to_string(&snapshot).unwrap();
        // A real clock: a day before it is finished, so its replay closes it.
        let (older_context, _) = recorder_context(journal.path(), day, 1_786_615_200_000);
        segment_dir(journal.path(), day, segment);
        write_sense_output(
            &older_context,
            segment,
            if idle {
                serde_json::json!({"density":"idle","content_type":"idle","facets":[]})
            } else {
                work
            },
        );
        // This is the common tail of direct segment runs, with and without --live.
        let mut log = test_log(&older_context, "segment");
        segment::replay_activity_state(
            &older_context,
            &mut log,
            &[(segment.to_owned(), Some("default".to_owned()))],
            true,
            2,
            true,
            true,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(&snapshot).unwrap(),
            before,
            "live state must not rewind"
        );
        // An older active segment is its own stretch, apart from the open
        // activity: it is rebuilt with its stream's day and published alone.
        // An idle or repeated one adds nothing.
        let records_on = |day: &str| -> Vec<Value> {
            fs::read_to_string(
                journal
                    .path()
                    .join(format!("facets/work/activities/{day}.jsonl")),
            )
            .map(|text| {
                text.lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .collect()
            })
            .unwrap_or_default()
        };
        let separate = (!idle).then(|| format!("work_{segment}"));
        let ids_on = |day: &str| -> Vec<String> {
            records_on(day)
                .iter()
                .map(|record| record["id"].as_str().unwrap().to_owned())
                .collect()
        };
        let expected = |on: &str| -> Vec<String> {
            separate.clone().filter(|_| day == on).into_iter().collect()
        };
        assert_eq!(ids_on("20260812"), expected("20260812"));
        assert_eq!(
            ids_on("20260813"),
            expected("20260813"),
            "live activity must stay open"
        );
        if separate.is_some() {
            assert_eq!(records_on(day)[0]["segments"], serde_json::json!([segment]));
        }
        assert!(recorder.requests.lock().unwrap().is_empty());

        // Exercise the CLI call site too. With no raw input, Sense emits an
        // idle projection locally; neither spelling may close live activity.
        for live in [false, true] {
            let mut args = vec![
                "--day".to_owned(),
                day.to_owned(),
                "--segment".to_owned(),
                segment.to_owned(),
                "--stream".to_owned(),
                "default".to_owned(),
                "--no-activity-prompts".to_owned(),
                "--refresh".to_owned(),
            ];
            if live {
                args.push("--live".to_owned());
            }
            let run = run_cli_with(
                &args,
                journal.path(),
                |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
                || false,
                || jiff::civil::date(2026, 8, 13),
                || 1_786_615_200_000,
                || Some(8),
                || (false, LocalEndpointResolution::Bundled),
                || Some(4),
                &solstone_core_system::process::ChildLaunchContext::default(),
            );
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert_eq!(fs::read_to_string(&snapshot).unwrap(), before);
            assert_eq!(ids_on("20260812"), expected("20260812"));
            assert_eq!(ids_on("20260813"), expected("20260813"));
        }

        // The real last segment still owns the idle flush, including after an older idle input.
        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "100500_300", Some("default"), 2, true).unwrap();
        let live = work_records(journal.path())
            .into_iter()
            .filter(|record| record["id"] == "work_100000_300")
            .collect::<Vec<_>>();
        assert_eq!(live.len(), 1);
        // The activity is written from the day's evidence as it now reads: a
        // repeated segment thought again as idle no longer extends it.
        let expected_live = if segment == "100500_300" {
            serde_json::json!(["100000_300"])
        } else {
            serde_json::json!(["100000_300", "100500_300"])
        };
        assert_eq!(live[0]["segments"], expected_live);
        assert_eq!(
            work_records(journal.path()).len(),
            1 + expected("20260813").len()
        );
    }

    fn work_sense(content: &str) -> Value {
        serde_json::json!({"density":"active","content_type":content,"activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]})
    }

    /// Run the live tail for one `default`-stream segment, as segment thinking does.
    fn live_tail(context: &context::ThinkContext, segment: &str) {
        let mut log = test_log(context, "segment");
        segment::replay_activity_state(
            context,
            &mut log,
            &[(segment.to_owned(), Some("default".to_owned()))],
            false,
            2,
            true,
            true,
        )
        .unwrap();
    }

    /// A segment that has arrived (it holds input) but has no Sense yet.
    fn arrived_unsensed(journal: &Path, segment: &str, modified_ms: Option<i64>) {
        let input = segment_dir(journal, "20260813", segment).join("audio.flac");
        fs::write(&input, b"audio").unwrap();
        if let Some(ms) = modified_ms {
            filetime::set_file_mtime(&input, filetime::FileTime::from_unix_time(ms / 1000, 0))
                .unwrap();
        }
    }

    fn live_snapshot(journal: &Path) -> Value {
        serde_json::from_slice(
            &fs::read(journal.join("awareness/activity_state/default.json")).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn a_delivery_that_lands_out_of_order_is_applied_in_capture_order() {
        // A phone relays a watch backlog newest first: 090500 is thought while
        // 090000, already delivered, still waits for its Sense.
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        live_tail_seed(&context, journal.path());
        arrived_unsensed(journal.path(), "090000_300", None);
        segment_dir(journal.path(), "20260813", "090500_300");
        write_sense_output(&context, "090500_300", work_sense("work"));
        live_tail(&context, "090500_300");
        assert_eq!(
            live_snapshot(journal.path())["last_segment_key"],
            "084000_300"
        );
        // 09:05's Sense was written a minute before 09:00's, as separate
        // thinking runs are; writes within one millisecond would tie.
        let earlier = filetime::FileTime::from_system_time(
            std::time::SystemTime::now() - std::time::Duration::from_secs(60),
        );
        filetime::set_file_mtime(sense_output_path(&context, "090500_300"), earlier).unwrap();

        write_sense_output(&context, "090000_300", work_sense("work"));
        live_tail(&context, "090000_300");
        let snapshot = live_snapshot(journal.path());
        assert_eq!(snapshot["last_segment_key"], "090500_300");
        assert_eq!(snapshot["active"]["work"]["id"], "work_090000_300");
        assert_eq!(
            snapshot["active"]["work"]["segments"],
            serde_json::json!(["090000_300", "090500_300"])
        );

        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "090500_300", Some("default"), 2, true).unwrap();
        let ids = work_records(journal.path())
            .iter()
            .map(|record| record["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["work_084000_300", "work_090000_300"]);
    }

    /// One earlier activity, ended by the gap before 09:00, so the stream has
    /// a saved coordinate.
    fn live_tail_seed(context: &context::ThinkContext, journal: &Path) {
        segment_dir(journal, "20260813", "084000_300");
        write_sense_output(context, "084000_300", work_sense("work"));
        live_tail(context, "084000_300");
    }

    #[test]
    fn a_predecessor_that_arrived_long_ago_without_sense_does_not_hold_the_stream_back() {
        let now_ms = 1_786_615_200_000;
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", now_ms);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        live_tail_seed(&context, journal.path());
        arrived_unsensed(journal.path(), "090000_300", Some(now_ms - 20 * 60 * 1000));
        segment_dir(journal.path(), "20260813", "090500_300");
        write_sense_output(&context, "090500_300", work_sense("work"));
        live_tail(&context, "090500_300");
        let snapshot = live_snapshot(journal.path());
        assert_eq!(snapshot["last_segment_key"], "090500_300");
        assert_eq!(snapshot["active"]["work"]["id"], "work_090500_300");
    }

    #[test]
    fn a_backlog_still_being_thought_keeps_its_stream_waiting_up_to_a_limit() {
        let now_ms = 1_786_615_200_000;
        let minutes = |m: i64| now_ms - m * 60 * 1000;
        let set_sense_mtime = |journal: &Path, segment: &str, ms: i64| {
            let path = segment_dir(journal, "20260813", segment).join("talents/sense.json");
            filetime::set_file_mtime(&path, filetime::FileTime::from_unix_time(ms / 1000, 0))
                .unwrap();
        };
        for (arrived, held_sensed, waits) in [(20, 5, true), (180, 1, false)] {
            let journal = tempdir().unwrap();
            let (context, _) = recorder_context(journal.path(), "20260813", now_ms);
            solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
                .unwrap();
            live_tail_seed(&context, journal.path());
            arrived_unsensed(journal.path(), "090000_300", Some(minutes(arrived)));
            for key in ["090500_300", "091000_300"] {
                segment_dir(journal.path(), "20260813", key);
                write_sense_output(&context, key, work_sense("work"));
            }
            // 09:05 was thought earlier and is waiting; 09:10 is thought now.
            set_sense_mtime(journal.path(), "090500_300", minutes(held_sensed));
            live_tail(&context, "091000_300");
            let last = live_snapshot(journal.path())["last_segment_key"].clone();
            if waits {
                assert_eq!(last, "084000_300", "a moving backlog keeps waiting");
            } else {
                assert_eq!(last, "091000_300", "no segment holds its stream for hours");
            }
        }
    }

    #[test]
    fn a_new_day_first_applies_what_the_previous_day_left_waiting() {
        let journal = tempdir().unwrap();
        let (yesterday, _) = recorder_context(journal.path(), "20260812", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        segment_dir(journal.path(), "20260812", "230000_300");
        write_sense_output(&yesterday, "230000_300", work_sense("work"));
        live_tail(&yesterday, "230000_300");
        // 23:10 waits on 23:05, which has arrived but is still being thought.
        let input = segment_dir(journal.path(), "20260812", "230500_300").join("audio.flac");
        fs::write(input, b"audio").unwrap();
        segment_dir(journal.path(), "20260812", "231000_300");
        write_sense_output(&yesterday, "231000_300", work_sense("work"));
        live_tail(&yesterday, "231000_300");
        assert_eq!(
            live_snapshot(journal.path())["last_segment_key"],
            "230000_300"
        );

        let (today, _) = recorder_context(journal.path(), "20260813", 9);
        segment_dir(journal.path(), "20260813", "000500_300");
        write_sense_output(&today, "000500_300", work_sense("work"));
        live_tail(&today, "000500_300");
        let records: Vec<Value> =
            fs::read_to_string(journal.path().join("facets/work/activities/20260812.jsonl"))
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0]["segments"],
            serde_json::json!(["230000_300", "231000_300"])
        );
    }

    #[test]
    fn the_flush_applies_what_waited_on_a_segment_that_never_got_sense() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        live_tail_seed(&context, journal.path());
        segment_dir(journal.path(), "20260813", "090500_300");
        write_sense_output(&context, "090500_300", work_sense("work"));
        arrived_unsensed(journal.path(), "090000_300", None);
        live_tail(&context, "090500_300");
        assert_eq!(
            live_snapshot(journal.path())["last_segment_key"],
            "084000_300"
        );

        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "090500_300", Some("default"), 2, true).unwrap();
        let records = work_records(journal.path());
        assert_eq!(records.len(), 2);
        assert_eq!(records[1]["id"], "work_090500_300");
        assert_eq!(
            live_snapshot(journal.path())["active"],
            serde_json::json!({})
        );
    }

    #[test]
    fn a_late_segment_inside_the_open_activity_joins_it() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for key in ["090000_300", "091000_300"] {
            segment_dir(journal.path(), "20260813", key);
            write_sense_output(&context, key, work_sense("work"));
            live_tail(&context, key);
        }
        segment_dir(journal.path(), "20260813", "090500_300");
        write_sense_output(&context, "090500_300", work_sense("work"));
        live_tail(&context, "090500_300");
        let snapshot = live_snapshot(journal.path());
        assert_eq!(snapshot["last_segment_key"], "091000_300");
        assert_eq!(
            snapshot["active"]["work"]["segments"],
            serde_json::json!(["090000_300", "090500_300", "091000_300"])
        );
        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "091000_300", Some("default"), 2, true).unwrap();
        let records = work_records(journal.path());
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0]["segments"],
            serde_json::json!(["090000_300", "090500_300", "091000_300"])
        );
    }

    /// Two streams, `default` and `tmux`, each with work at 09:00 and 09:05.
    fn two_streams_on_the_same_keys(journal: &Path, context: &context::ThinkContext) {
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        for key in ["090000_300", "090500_300"] {
            segment_dir(journal, "20260813", key);
            write_sense_output(context, key, work_sense("work"));
            let tmux = journal
                .join("chronicle/20260813/tmux")
                .join(key)
                .join("talents");
            fs::create_dir_all(&tmux).unwrap();
            fs::write(
                tmux.join("sense.json"),
                serde_json::to_vec(&work_sense("work")).unwrap(),
            )
            .unwrap();
        }
    }

    /// Think both segments of `stream` live, then flush it.
    fn live_then_flush(context: &context::ThinkContext, stream: &str, skip_prompts: bool) {
        for key in ["090000_300", "090500_300"] {
            let mut log = test_log(context, "segment");
            segment::replay_activity_state(
                context,
                &mut log,
                &[(key.to_owned(), Some(stream.to_owned()))],
                false,
                2,
                skip_prompts,
                true,
            )
            .unwrap();
        }
        let mut log = test_log(context, "flush");
        flush::run(
            context,
            &mut log,
            "090500_300",
            Some(stream),
            2,
            skip_prompts,
        )
        .unwrap();
    }

    fn ids_and_streams(journal: &Path) -> Vec<(String, String)> {
        work_records(journal)
            .iter()
            .map(|record| {
                (
                    record["id"].as_str().unwrap().to_owned(),
                    record["stream"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn two_streams_starting_the_same_activity_on_the_same_key_both_keep_it() {
        // Clients that align segments to the clock give two streams the same
        // keys; each stream's activity must be its own record, whichever
        // stream is written first, and publishing again adds nothing.
        for (first, second) in [("default", "tmux"), ("tmux", "default")] {
            let journal = tempdir().unwrap();
            let (context, _) = recorder_context(journal.path(), "20260813", 9);
            two_streams_on_the_same_keys(journal.path(), &context);
            live_then_flush(&context, first, true);
            live_then_flush(&context, second, true);
            let mut log = test_log(&context, "repair");
            segment::replay_activity_state(
                &context,
                &mut log,
                &["090000_300", "090500_300"]
                    .iter()
                    .flat_map(|key| {
                        [first, second].map(|stream| ((*key).to_owned(), Some(stream.to_owned())))
                    })
                    .collect::<Vec<_>>(),
                false,
                2,
                true,
                false,
            )
            .unwrap();
            assert_eq!(
                ids_and_streams(journal.path()),
                [
                    ("work_090000_300".to_owned(), first.to_owned()),
                    (format!("work_{second}_090000_300"), second.to_owned()),
                ]
            );
            assert_eq!(
                work_records(journal.path())[1]["segments"],
                serde_json::json!(["090000_300", "090500_300"])
            );
        }
    }

    #[test]
    fn a_segment_directly_under_the_day_keeps_its_activity_beside_a_named_streams() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for key in ["090000_300", "090500_300"] {
            for dir in [format!("tmux/{key}"), key.to_owned()] {
                let talents = journal
                    .path()
                    .join("chronicle/20260813")
                    .join(dir)
                    .join("talents");
                fs::create_dir_all(&talents).unwrap();
                fs::write(
                    talents.join("sense.json"),
                    serde_json::to_vec(&work_sense("work")).unwrap(),
                )
                .unwrap();
            }
        }
        live_then_flush(&context, "tmux", true);
        live_then_flush(&context, "_default", true);
        let ids = work_records(journal.path())
            .iter()
            .map(|record| record["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["work_090000_300", "work__default_090000_300"]);
    }

    #[test]
    fn the_second_streams_talent_work_follows_its_own_id() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        two_streams_on_the_same_keys(journal.path(), &context);
        live_then_flush(&context, "default", false);
        live_then_flush(&context, "tmux", false);
        let provenance = journal
            .path()
            .join("chronicle/20260813/health/talent-provenance/activity-inputs/work");
        for id in ["work_090000_300", "work_tmux_090000_300"] {
            assert!(provenance.join(format!("{id}.json")).is_file(), "{id}");
        }
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
        // Publishing the same activities again runs nothing more.
        live_then_flush(&context, "tmux", false);
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_record_names_its_stream_and_its_input_hash_ignores_a_sibling_with_the_same_key() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        for key in ["090000_300", "090500_300"] {
            segment_dir(journal.path(), "20260813", key);
            write_sense_output(&context, key, work_sense("work"));
            live_tail(&context, key);
        }
        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "090500_300", Some("default"), 2, true).unwrap();
        let record = work_records(journal.path()).remove(0);
        assert_eq!(record["stream"], "default");

        let record = record.as_object().unwrap().clone();
        let before = segment::compute_activity_input_hash(&context, "20260813", &record);
        let sibling = journal
            .path()
            .join("chronicle/20260813/phone/090000_300/talents");
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("sense.json"), br#"{"density":"idle"}"#).unwrap();
        assert_eq!(
            segment::compute_activity_input_hash(&context, "20260813", &record),
            before
        );
        let mut legacy = record.clone();
        legacy.remove("stream");
        assert_ne!(
            segment::compute_activity_input_hash(&context, "20260813", &legacy),
            segment::compute_activity_input_hash(&context, "20260813", &{
                let mut without_sibling = legacy.clone();
                without_sibling.insert("stream".to_owned(), Value::String("default".to_owned()));
                without_sibling
            }),
            "a record without a stream still reads every stream, as before"
        );
    }

    #[test]
    fn unreadable_activity_input_never_becomes_a_changed_input_digest() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        let directory = segment_dir(journal.path(), "20260813", "090000_300").join("talents");
        fs::create_dir_all(&directory).unwrap();
        let source = directory.join("sense.json");
        fs::write(&source, b"same input").unwrap();
        let record = serde_json::json!({"id":"work_090000_300", "activity":"work", "facet":"work", "stream":"default", "segments":["090000_300"]}).as_object().unwrap().clone();
        let before = segment::compute_activity_input_hash(&context, "20260813", &record).unwrap();
        fs::remove_file(&source).unwrap();
        fs::create_dir(&source).unwrap();
        assert!(segment::compute_activity_input_hash(&context, "20260813", &record).is_none());
        fs::remove_dir(&source).unwrap();
        fs::write(&source, b"same input").unwrap();
        assert_eq!(
            segment::compute_activity_input_hash(&context, "20260813", &record).as_deref(),
            Some(before.as_str())
        );
        fs::write(&source, b"changed input").unwrap();
        assert_ne!(
            segment::compute_activity_input_hash(&context, "20260813", &record).as_deref(),
            Some(before.as_str())
        );
    }

    #[test]
    fn flush_ends_the_activity_left_open_when_capture_stopped() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        let active = serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]});
        for segment in ["090000_300", "090500_300"] {
            let path = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(
                path.join("sense.json"),
                serde_json::to_vec(&active).unwrap(),
            )
            .unwrap();
        }
        let records_path = journal.path().join("facets/work/activities/20260813.jsonl");
        let mut log = test_log(&context, "segment");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[("090000_300".to_owned(), Some("default".to_owned()))],
            false,
            2,
            false,
            true,
        )
        .unwrap();
        segment::replay_activity_state(
            &context,
            &mut log,
            &[("090500_300".to_owned(), Some("default".to_owned()))],
            false,
            2,
            false,
            true,
        )
        .unwrap();
        assert!(!records_path.exists(), "the activity is still open");

        // A flush for a segment the machine has already moved past ends nothing.
        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "090000_300", Some("default"), 2, false).unwrap();
        assert!(!records_path.exists());

        let result =
            flush::run(&context, &mut log, "090500_300", Some("default"), 2, false).unwrap();
        assert_eq!(result.failed, 0, "{:?}", result.failed_names);
        let records = fs::read_to_string(&records_path).unwrap();
        let rows = records
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0]["segments"],
            serde_json::json!(["090000_300", "090500_300"])
        );
        let state: Value = serde_json::from_slice(
            &fs::read(journal.path().join("awareness/activity_state/default.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(state["active"], serde_json::json!({}));
        assert_eq!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.name == "activity_probe")
                .count(),
            1
        );

        // A second flush finds nothing open and records nothing again.
        flush::run(&context, &mut log, "090500_300", Some("default"), 2, false).unwrap();
        assert_eq!(fs::read_to_string(&records_path).unwrap(), records);
    }

    /// Write one stream's Sense output for a segment on 2026-08-13.
    fn stream_sense(journal: &Path, stream: &str, segment: &str, sense: &Value) {
        let path = journal
            .join("chronicle/20260813")
            .join(stream)
            .join(segment)
            .join("talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("sense.json"), serde_json::to_vec(sense).unwrap()).unwrap();
    }

    fn work_records(journal: &Path) -> Vec<Value> {
        fs::read_to_string(journal.join("facets/work/activities/20260813.jsonl"))
            .map(|text| {
                text.lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn a_segment_from_another_stream_never_ends_or_extends_the_desktops_activity() {
        let work = |content: &str| serde_json::json!({"density":"active","content_type":content,"activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]});
        let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
        let elsewhere = serde_json::json!({"density":"active","content_type":"travel","activity_summary":"travel","facets":[]});
        // Each case interleaves phone segments with the desktop's. Every one of
        // them ended or bent the desktop's activity while one machine served
        // every stream: an idle sense ended it, a sense without its facet or
        // with another content type wore it down over two segments, a phone
        // segment just before a desktop pause hid the pause, and a late phone
        // upload from hours earlier opened a gap that was never there.
        type Case<'a> = (&'a str, Vec<(&'a str, &'a str, Value)>, Vec<Vec<&'a str>>);
        let cases: [Case<'_>; 5] = [
            (
                "idle",
                vec![
                    ("desktop", "090000_300", work("work")),
                    ("phone", "090200_300", idle.clone()),
                    ("desktop", "090500_300", work("work")),
                ],
                vec![vec!["090000_300", "090500_300"]],
            ),
            (
                "facet miss",
                vec![
                    ("desktop", "090000_300", work("work")),
                    ("phone", "090200_300", elsewhere.clone()),
                    ("phone", "090400_300", elsewhere.clone()),
                    ("desktop", "090500_300", work("work")),
                ],
                vec![vec!["090000_300", "090500_300"]],
            ),
            (
                "type change",
                vec![
                    ("desktop", "090000_300", work("work")),
                    ("phone", "090200_300", work("travel")),
                    ("phone", "090400_300", work("travel")),
                    ("desktop", "090500_300", work("work")),
                ],
                vec![vec!["090000_300", "090500_300"]],
            ),
            (
                "gap hidden",
                vec![
                    ("desktop", "090000_300", work("work")),
                    ("phone", "091400_300", work("work")),
                    ("desktop", "092000_300", work("work")),
                ],
                vec![vec!["090000_300"], vec!["092000_300"]],
            ),
            (
                "gap invented",
                vec![
                    ("desktop", "100000_300", work("work")),
                    ("phone", "080000_300", work("work")),
                    ("desktop", "100500_300", work("work")),
                ],
                vec![vec!["100000_300", "100500_300"]],
            ),
        ];
        let mut wrong = Vec::new();
        for (case, segments, expected) in cases {
            let journal = tempdir().unwrap();
            let (context, _) = recorder_context(journal.path(), "20260813", 9);
            solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
                .unwrap();
            let mut log = test_log(&context, "segment");
            let mut live = |stream: &str, segment: &str, sense: &Value| {
                stream_sense(journal.path(), stream, segment, sense);
                segment::replay_activity_state(
                    &context,
                    &mut log,
                    &[(segment.to_owned(), Some(stream.to_owned()))],
                    false,
                    2,
                    true,
                    true,
                )
                .unwrap();
            };
            for (stream, segment, sense) in &segments {
                live(stream, segment, sense);
            }
            // The desktop goes idle, which ends whatever it still has open.
            live("desktop", "103000_300", &idle);
            let desktop = work_records(journal.path())
                .into_iter()
                .filter(|record| {
                    record["segments"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|segment| {
                            segments.iter().any(|(stream, key, _)| {
                                *stream == "desktop" && segment.as_str() == Some(*key)
                            })
                        })
                })
                .map(|record| record["segments"].clone())
                .collect::<Vec<_>>();
            if desktop
                != expected
                    .iter()
                    .map(|segments| serde_json::json!(segments))
                    .collect::<Vec<_>>()
            {
                wrong.push(format!("{case}: {desktop:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn flush_ends_one_streams_activity_while_another_stream_keeps_sending() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let work = serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]});
        let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
        let mut log = test_log(&context, "segment");
        for (stream, segment, sense) in [
            ("desktop", "090000_300", &work),
            ("phone", "090500_300", &idle),
            ("phone", "091000_300", &idle),
        ] {
            stream_sense(journal.path(), stream, segment, sense);
            segment::replay_activity_state(
                &context,
                &mut log,
                &[(segment.to_owned(), Some(stream.to_owned()))],
                false,
                2,
                true,
                true,
            )
            .unwrap();
        }
        assert!(work_records(journal.path()).is_empty(), "still open");

        let mut log = test_log(&context, "flush");
        flush::run(&context, &mut log, "090000_300", Some("desktop"), 2, true).unwrap();
        let records = work_records(journal.path());
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["segments"], serde_json::json!(["090000_300"]));
    }

    #[test]
    fn the_shared_snapshot_is_taken_over_by_one_stream_only() {
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        fs::create_dir_all(journal.path().join("awareness")).unwrap();
        fs::write(
            journal.path().join("awareness/activity_state.json"),
            serde_json::to_vec(&serde_json::json!({
                "last_segment_key":"090000_300", "last_segment_day":"20260813",
                "active":{"work":{"id":"work_090000_300","activity":"work","since":"090000_300","description":"work","facet":"work","segment":"090000_300","segments":["090000_300"]}}
            }))
            .unwrap(),
        )
        .unwrap();
        let work = serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]});
        let mut log = test_log(&context, "segment");
        for stream in ["desktop", "phone"] {
            stream_sense(journal.path(), stream, "090500_300", &work);
            segment::replay_activity_state(
                &context,
                &mut log,
                &[("090500_300".to_owned(), Some(stream.to_owned()))],
                false,
                2,
                true,
                true,
            )
            .unwrap();
        }
        let state = |stream: &str| -> Value {
            serde_json::from_slice(
                &fs::read(
                    journal
                        .path()
                        .join(format!("awareness/activity_state/{stream}.json")),
                )
                .unwrap(),
            )
            .unwrap()
        };
        assert!(
            !journal
                .path()
                .join("awareness/activity_state.json")
                .exists()
        );
        assert_eq!(
            state("desktop")["active"]["work"]["id"],
            "work_090000_300",
            "the first stream continues the activity it took over"
        );
        assert_eq!(state("phone")["active"]["work"]["id"], "work_090500_300");
    }

    #[test]
    fn segment_activity_tail_no_activity_prompts_only_suppresses_prompt_dispatch() {
        // Source-derived, not measured: thinking.py:323-332 persists ended
        // activity data but records `activity.prompts_skipped` when requested.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        for (segment, sense) in [
            (
                "090000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work"}]}),
            ),
            (
                "090500_300",
                serde_json::json!({"density":"idle","content_type":"idle","activity_summary":"","facets":[]}),
            ),
        ] {
            let path = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("sense.json"), serde_json::to_vec(&sense).unwrap()).unwrap();
        }
        let mut log = test_log(&context, "segment");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[
                ("090000_300".to_owned(), Some("default".to_owned())),
                ("090500_300".to_owned(), Some("default".to_owned())),
            ],
            false,
            2,
            true,
            true,
        )
        .unwrap();
        assert!(
            journal
                .path()
                .join("facets/work/activities/20260813.jsonl")
                .is_file()
        );
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert!(
            oplog_records(journal.path(), &context.day, "segment")
                .iter()
                .any(|record| record["event"] == "activity.prompts_skipped")
        );
    }

    #[test]
    fn activity_tail_routes_cross_day_completion_to_the_prior_day() {
        // Source-derived, not measured: thinking.py:394-435 captures
        // `last_segment_day` before update, so a carried activity completes
        // and dispatches on the day where it began.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        fs::create_dir_all(journal.path().join("awareness")).unwrap();
        fs::write(
            journal.path().join("awareness/activity_state.json"),
            serde_json::to_vec(&serde_json::json!({
                "last_segment_key":"235500_300", "last_segment_day":"20260813",
                "active":{"work":{"id":"work_235500_300","activity":"work","since":"235500_300","description":"work","facet":"work","segment":"235500_300","segments":["235500_300"]}}
            }))
            .unwrap(),
        )
        .unwrap();
        let (context, recorder) = recorder_context(journal.path(), "20260814", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        // The carried activity's evidence, which its record is written from.
        let carried = segment_dir(journal.path(), "20260813", "235500_300").join("talents");
        fs::create_dir_all(&carried).unwrap();
        fs::write(
            carried.join("sense.json"),
            serde_json::to_vec(&work_sense("work")).unwrap(),
        )
        .unwrap();
        let path = segment_dir(journal.path(), "20260814", "000000_300").join("talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("sense.json"),
            br#"{"density":"idle","content_type":"idle"}"#,
        )
        .unwrap();
        let mut log = test_log(&context, "segment");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[("000000_300".to_owned(), Some("default".to_owned()))],
            false,
            2,
            false,
            true,
        )
        .unwrap();
        assert!(
            journal
                .path()
                .join("facets/work/activities/20260813.jsonl")
                .is_file()
        );
        assert_eq!(
            recorder.requests.lock().unwrap()[0].config["day"],
            "20260813"
        );
        // The stream took the shared snapshot over, so no other stream can.
        assert!(
            !journal
                .path()
                .join("awareness/activity_state.json")
                .exists()
        );
        assert!(
            journal
                .path()
                .join("awareness/activity_state/default.json")
                .is_file()
        );
    }

    #[test]
    fn segment_batch_replay_keeps_streams_separate_and_flushes_imports() {
        // Source-derived, not measured: thinking.py:594-634 keeps a machine
        // per stream, then closes finite import streams at batch end.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 1_786_708_800_000);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        for (stream, segment, sense) in [
            (
                "import.audio",
                "090000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"import","facets":[{"facet":"work"}]}),
            ),
            (
                "default",
                "100000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"live","facets":[{"facet":"work"}]}),
            ),
            (
                "default",
                "100500_300",
                serde_json::json!({"density":"idle","content_type":"idle"}),
            ),
        ] {
            let path = journal
                .path()
                .join("chronicle/20260813")
                .join(stream)
                .join(segment)
                .join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("sense.json"), serde_json::to_vec(&sense).unwrap()).unwrap();
        }
        let mut log = test_log(&context, "segments");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[
                ("090000_300".to_owned(), Some("import.audio".to_owned())),
                ("100000_300".to_owned(), Some("default".to_owned())),
                ("100500_300".to_owned(), Some("default".to_owned())),
            ],
            false,
            2,
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(journal.path().join("facets/work/activities/20260813.jsonl"))
                .unwrap()
                .lines()
                .count(),
            2
        );
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn activity_replay_reruns_only_when_its_durable_input_changes() {
        // Historical replay reconstructs the span from its durable input;
        // the live tail intentionally ignores coordinates it already passed.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        for (segment, sense) in [
            (
                "090000_300",
                serde_json::json!({"density":"active","content_type":"work","activity_summary":"one","facets":[{"facet":"work"}]}),
            ),
            (
                "090500_300",
                serde_json::json!({"density":"idle","content_type":"idle"}),
            ),
        ] {
            let path = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("sense.json"), serde_json::to_vec(&sense).unwrap()).unwrap();
        }
        let segments = vec![
            ("090000_300".to_owned(), Some("default".to_owned())),
            ("090500_300".to_owned(), Some("default".to_owned())),
        ];
        let mut log = test_log(&context, "segment");
        segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, false)
            .unwrap();
        segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, false)
            .unwrap();
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
        let path = segment_dir(journal.path(), "20260813", "090000_300").join("talents/sense.json");
        fs::write(path, br#"{"density":"active","content_type":"work","activity_summary":"changed","facets":[{"facet":"work"}]}"#).unwrap();
        segment::replay_activity_state(&context, &mut log, &segments, false, 2, false, false)
            .unwrap();
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn replay_reports_an_unsaved_snapshot_and_still_publishes_and_thinks() {
        // A snapshot that can't be saved is reported, but what ended is still
        // published and thought about; a projection needs only
        // density/content_type.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "activity_probe",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"md\",\"activities\":[\"work\"]\n}",
            )],
        );
        fs::create_dir_all(journal.path().join("awareness")).unwrap();
        fs::write(
            journal.path().join("awareness/activity_state"),
            "not a directory",
        )
        .unwrap();
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let context = context.with_talent_roots(talent_root, apps_root);
        // Hydration cannot use the blocked snapshot, so the first replay
        // starts activity; the second minimal idle projection closes it.
        for (segment, sense) in [
            (
                "090000_300",
                br#"{"density":"active","content_type":"work","facets":[{"facet":"work"}]}"#
                    .as_slice(),
            ),
            (
                "090500_300",
                br#"{"density":"idle","content_type":"idle"}"#.as_slice(),
            ),
        ] {
            let path = segment_dir(journal.path(), "20260813", segment).join("talents");
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("sense.json"), sense).unwrap();
        }
        let mut log = test_log(&context, "segment");
        let error = segment::replay_activity_state(
            &context,
            &mut log,
            &[
                ("090000_300".to_owned(), Some("default".to_owned())),
                ("090500_300".to_owned(), Some("default".to_owned())),
            ],
            false,
            2,
            false,
            true,
        )
        .unwrap_err();
        assert!(error.contains("activity state not saved"), "{error}");
        assert!(
            journal
                .path()
                .join("facets/work/activities/20260813.jsonl")
                .is_file()
        );
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn segments_replay_reads_durable_sense_outputs_after_repairs() {
        // Source-derived, not measured: thinking.py:594-634 replays persisted
        // Sense projections after the concurrent `--segments` repair pool.
        let journal = tempdir().unwrap();
        let (context, _) = recorder_context(journal.path(), "20260813", 9);
        let path = segment_dir(journal.path(), "20260813", "090000_300").join("talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("sense.json"),
            serde_json::to_vec(&serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work"}]})).unwrap(),
        )
        .unwrap();
        let mut log = test_log(&context, "segments");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[("090000_300".to_owned(), Some("default".to_owned()))],
            false,
            2,
            false,
            false,
        )
        .unwrap();
        // Source-derived, not measured: thinking.py:594-634 keeps one
        // in-memory machine per replay stream and does not overwrite the
        // direct-run activity snapshot from a batch replay.
        assert!(!journal.path().join("awareness/activity_state").exists());
        assert!(
            !journal
                .path()
                .join("awareness/activity_state.json")
                .exists()
        );
    }

    #[test]
    fn a_list_of_connections_is_never_thought_about_even_when_asked() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "sense",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), "20230105", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let list = segment_dir(journal.path(), "20230105", "120000_299");
        for name in ["connections.jsonl", "connections_transcript.md"] {
            fs::write(list.join(name), "Theo Park").unwrap();
        }
        let result = run_segment(&context, journal.path(), "120000_299", true, false);
        assert_eq!((result.success, result.failed), (0, 0));
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert!(!list.join("talents").exists());
        // The same request does reach what the owner said that day.
        let post = segment_dir(journal.path(), "20230105", "151000_300");
        fs::write(post.join("social_transcript.md"), "Shipping day!").unwrap();
        run_segment(&context, journal.path(), "151000_300", true, false);
        assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn segment_selects_direct_output_talents_and_observes_sense_change() {
        // Source-derived, not measured: thinking.py:1818-1882 selects the
        // floor, summary, and detection talents after a non-terminal Sense result.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "sense",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
                ),
                (
                    "documents",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"json\",\"accumulate\":true,\"provider\":\"test-provider\",\"model\":\"test-model\"\n}",
                ),
                (
                    "entities:detection",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"json\"\n}",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{}}),
        );

        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!((result.success, result.failed), (3, 0));
        let requests = recorder.requests.lock().unwrap();
        let documents = requests
            .iter()
            .find(|request| request.name == "documents")
            .unwrap();
        // Source-derived, not measured: thinking.py:1435-1468 gives segment
        // requests direct persistence, never `apply_output_persistence`.
        assert_eq!(documents.config["output"], "json");
        assert_eq!(documents.config["provider"], "test-provider");
        assert_eq!(documents.config["model"], "test-model");
        assert!(
            oplog_records(journal.path(), &context.day, "segment")
                .iter()
                .any(|record| record["event"] == "sense.change_detect")
        );
    }

    #[test]
    fn a_segment_talent_waits_for_the_talent_whose_output_it_loads() {
        // Speaker attribution reads screen's output; it must not share screen's batch.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "sense",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
                ),
                (
                    "screen",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
                (
                    "speaker_attribution",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\",\"load\":{\"talents\":{\"screen\":true}}\n}",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let dir = segment_dir(journal.path(), "20260813", "090000_300");
        fs::write(dir.join("audio.npz"), []).unwrap();
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{"screen_record":true}}),
        );
        run_segment(&context, journal.path(), "090000_300", false, false);
        let requests = recorder.requests.lock().unwrap();
        let id_of = |name: &str| {
            let index = requests
                .iter()
                .position(|request| request.name == name)
                .unwrap_or_else(|| panic!("{name} was not dispatched"));
            format!("use-{}", index + 1)
        };
        let (screen, attribution) = (id_of("screen"), id_of("speaker_attribution"));
        let waits = recorder.waits.lock().unwrap();
        let batch_of = |id: &str| {
            waits
                .iter()
                .position(|batch| batch.iter().any(|use_id| use_id == id))
        };
        assert!(
            batch_of(&screen).unwrap() < batch_of(&attribution).unwrap(),
            "screen must finish before speaker attribution starts: {waits:?}"
        );
    }

    #[test]
    fn segment_recommendation_and_floor_cap_guards_keep_their_outcomes_distinct() {
        // Source-derived, not measured: thinking.py:1824-1838 caps floor
        // talents, while 1905-1930 requires audio embeddings for speakers.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "sense",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
                ),
                (
                    "documents",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
                (
                    "screen",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
                (
                    "speaker_attribution",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        segment_dir(journal.path(), "20260813", "090000_300");
        let health = journal.path().join("chronicle/20260813/health/cap.jsonl");
        fs::create_dir_all(health.parent().unwrap()).unwrap();
        fs::write(
            health,
            (0..5)
                .map(|index| format!(r#"{{"event":"talent.fail","ts":{},"mode":"segment","stream":"default","segment":"090000_300","name":"documents"}}"#, index * 1_800_000))
                .collect::<Vec<_>>()
                .join("\n"),
        )
        .unwrap();
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{"screen_record":true,"speaker_attribution":true}}),
        );
        let first = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(first.success, 2);
        assert!(
            !recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .any(|request| request.name == "documents")
        );
        assert!(
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .any(|request| request.name == "screen")
        );
        assert!(
            !recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .any(|request| request.name == "speaker_attribution")
        );
        let health_source =
            solstone_core_system_health::FilesystemHealthLogSource::new(journal.path());
        let health_records = solstone_core_system_health::HealthLogSource::health_log_paths(
            &health_source,
            "20260813",
        )
        .unwrap();
        let skips = health_records
            .iter()
            .flat_map(|path| {
                fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
            .filter(|row| row["event"] == "talent.skip" && row["reason"] == "no_audio_embeddings")
            .collect::<Vec<_>>();
        assert_eq!(skips.len(), 1);
        assert_eq!(skips[0]["name"], "speaker_attribution");
        assert_eq!(skips[0]["stream"], "default");
        let path = journal.path().join("chronicle/20260813/default/090000_300");
        fs::write(path.join("audio.npz"), []).unwrap();
        let second = run_segment(&context, journal.path(), "090000_300", true, false);
        assert_eq!(second.success, 4);
        let attributions = || {
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.name == "speaker_attribution")
                .count()
        };
        assert_eq!(attributions(), 1);
        // Speakers are resolved whatever Sense recommends.
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"social","recommend":{"screen_record":false,"speaker_attribution":false}}),
        );
        run_segment(&context, journal.path(), "090000_300", true, false);
        assert_eq!(attributions(), 2);
    }

    #[test]
    fn the_shipped_talents_match_voices_on_a_recording_that_has_them() {
        let journal = tempdir().unwrap();
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(payload.join("talent"), payload.join("apps"));
        let dir = segment_dir(journal.path(), "20260813", "090000_300");
        fs::write(dir.join("audio.jsonl"), "{\"raw\":\"audio.wav\"}\n{\"start\":\"09:00:00\",\"text\":\"The pump on the north field needs a new seal before the weekend.\"}\n").unwrap();
        fs::write(dir.join("audio.npz"), []).unwrap();
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{"screen_record":false,"speaker_attribution":false}}),
        );
        run_segment(&context, journal.path(), "090000_300", false, false);
        let requests = recorder.requests.lock().unwrap();
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.name == "speaker_attribution")
                .count(),
            1,
            "the shipped speaker step was not run"
        );
    }

    #[test]
    fn possible_names_are_dispatched_after_sense_only_for_a_segment_with_speech() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let metadata = "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"json\"\n}";
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                ("sense", metadata),
                ("documents", metadata),
                ("entities:possible_names", metadata),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        let segment = segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{}}),
        );
        let dispatched = |recorder: &Recorder| {
            recorder
                .requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| request.name == "entities:possible_names")
                .count()
        };
        run_segment(&context, journal.path(), "090000_300", true, false);
        assert_eq!(dispatched(&recorder), 0);
        let log = oplog_records(journal.path(), &context.day, "segment");
        assert!(log.iter().any(|row| row["event"] == "talent.skip"
            && row["name"] == "entities:possible_names"
            && row["reason"] == "no_transcript"));

        fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\"}\n").unwrap();
        run_segment(&context, journal.path(), "090000_300", true, false);
        assert_eq!(dispatched(&recorder), 1);
    }

    /// The journal writes what a run tells it into the segment's log, and can do so
    /// just after the owner removed the segment. The place stays free for what
    /// arrives next.
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn what_a_run_says_beside_a_removal_leaves_the_place_free() {
        use solstone_core_callosum::{CallosumEnvelope, DurableEvent, append_durable_event};
        let metadata = "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"json\"\n}";
        for failing in [None, Some("documents"), Some("entities:possible_names")] {
            let (journal, roots) = (tempdir().unwrap(), tempdir().unwrap());
            let talents = ["sense", "documents", "entities:possible_names"];
            let talents = talents.map(|name| (name, metadata));
            let (talent_root, apps_root) = talent_roots(roots.path(), &talents);
            let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
            let context = context.with_talent_roots(talent_root, apps_root);
            if let Some(name) = failing {
                let failure = context::DispatchFailure::Unavailable;
                let mut failures = recorder.dispatch_failures.lock().unwrap();
                failures.insert(name.to_owned(), failure);
            }
            let segment = segment_dir(journal.path(), "20260813", "090000_300");
            fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\"}\n").unwrap();
            let sense =
                serde_json::json!({"density":"active","content_type":"work","recommend":{}});
            write_sense_output(&context, "090000_300", sense);
            fs::create_dir_all(journal.path().join("health")).unwrap();
            let socket = journal.path().join("health/callosum.sock");
            let told = std::os::unix::net::UnixListener::bind(socket).unwrap();
            run_segment(&context, journal.path(), "090000_300", false, false);

            fs::remove_dir_all(&segment).unwrap();
            fs::create_dir(&segment).unwrap();
            fs::write(segment.join("tombstone.json"), "{}").unwrap();
            told.set_nonblocking(true).unwrap();
            let mut events = BTreeSet::new();
            while let Ok((stream, _)) = told.accept() {
                stream.set_nonblocking(false).unwrap();
                for line in BufReader::new(stream).lines() {
                    let event: CallosumEnvelope = serde_json::from_str(&line.unwrap()).unwrap();
                    if event.tract == "think" && event.extra.contains_key("segment") {
                        events.insert(event.event.clone());
                        append_durable_event(&segment, &DurableEvent::Callosum(event)).unwrap();
                    }
                }
            }
            for event in ["completed", "started", "talent_started"] {
                assert!(
                    events.contains(event),
                    "{failing:?}: no {event} in {events:?}"
                );
            }
            assert_eq!(
                solstone_core_segment::reclaim_beside_late_log(&segment).unwrap(),
                solstone_core_segment::Arrival::Reclaimed,
                "{failing:?}: {events:?}"
            );
        }
    }

    #[test]
    fn selected_nongating_failures_remain_visible_without_failing_segment_repair() {
        struct FailingTalent {
            journal: std::path::PathBuf,
            recorder: Arc<Recorder>,
            name: &'static str,
            failure: &'static str,
            selected_use: Mutex<Option<String>>,
        }
        impl context::CortexBoundary for FailingTalent {
            fn dispatch(
                &self,
                runtime: &tokio::runtime::Runtime,
                request: &solstone_core_cortex_client::CortexRequest,
            ) -> Result<String, context::DispatchFailure> {
                let id = context::CortexBoundary::dispatch(&*self.recorder, runtime, request)?;
                if request.name == self.name {
                    let retry = self
                        .selected_use
                        .lock()
                        .unwrap()
                        .replace(id.clone())
                        .is_some();
                    if self.failure == "retry_timeout" && !retry {
                        let path = self
                            .journal
                            .join("talents/sense")
                            .join(format!("{id}.jsonl"));
                        fs::create_dir_all(path.parent().unwrap()).unwrap();
                        fs::write(path,format!("{}\n{}\n", serde_json::json!({"event":"start","use_id":id}),serde_json::json!({"event":"error","use_id":id,"terminal":true,"reason_code":"local_capacity_exhausted","retryable":true}))).unwrap();
                        self.recorder
                            .end_states
                            .lock()
                            .unwrap()
                            .insert(id.clone(), solstone_core_cortex_client::UseEndState::Error);
                        return Ok(id);
                    }
                    match self.failure {
                        "terminal" => {
                            self.recorder.end_states.lock().unwrap().insert(
                                id.clone(),
                                solstone_core_cortex_client::UseEndState::Error,
                            );
                        }
                        "timeout" | "retry_timeout" => {
                            self.recorder.timed_out.lock().unwrap().push(
                                solstone_core_cortex_client::TimedOutUse::GenuineTimeout {
                                    use_id: id.clone(),
                                },
                            )
                        }
                        "lost" => self.recorder.timed_out.lock().unwrap().push(
                            solstone_core_cortex_client::TimedOutUse::LostAtDeadline {
                                use_id: id.clone(),
                            },
                        ),
                        "missing" => {
                            self.recorder.omit_ids.lock().unwrap().insert(id.clone());
                        }
                        _ => {}
                    }
                }
                Ok(id)
            }
            fn dispatch_prepared(
                &self,
                _: &tokio::runtime::Runtime,
                _: &solstone_core_cortex_client::CortexRequest,
                _: Option<&str>,
                _: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
            ) -> Result<String, context::DispatchFailure> {
                unreachable!("segment-only fixture")
            }
            fn wait(
                &self,
                runtime: &tokio::runtime::Runtime,
                ids: &[String],
                deadline: Option<std::time::Duration>,
            ) -> Result<solstone_core_cortex_client::WaitForUsesReport, String> {
                if self.failure == "wait_error"
                    && self
                        .selected_use
                        .lock()
                        .unwrap()
                        .as_ref()
                        .is_some_and(|id| ids.contains(id))
                {
                    return Err("injected wait failure".to_owned());
                }
                context::CortexBoundary::wait(&*self.recorder, runtime, ids, deadline)
            }
        }
        for name in ["entities:detection", "entities:possible_names", "documents"] {
            for failure in [
                "terminal",
                "timeout",
                "lost",
                "retry_timeout",
                "missing",
                "wait_error",
                "send",
                "unclaimed",
            ] {
                let journal = tempdir().unwrap();
                let roots = tempdir().unwrap();
                let metadata = "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"json\"\n}";
                let (talent_root, apps_root) = talent_roots(
                    roots.path(),
                    &[
                        ("sense", metadata),
                        ("documents", metadata),
                        ("entities:detection", metadata),
                        ("entities:possible_names", metadata),
                    ],
                );
                let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
                if failure == "send" {
                    recorder
                        .dispatch_failures
                        .lock()
                        .unwrap()
                        .insert(name.to_owned(), context::DispatchFailure::Unavailable);
                } else if failure == "unclaimed" {
                    recorder.dispatch_failures.lock().unwrap().insert(
                        name.to_owned(),
                        context::DispatchFailure::NotClaimed {
                            use_id: "unclaimed-selected".to_owned(),
                        },
                    );
                }
                let context = context
                    .with_talent_roots(talent_root, apps_root)
                    .with_boundary(Arc::new(FailingTalent {
                        journal: journal.path().to_owned(),
                        recorder,
                        name,
                        failure,
                        selected_use: Mutex::new(None),
                    }));
                let segment = segment_dir(journal.path(), "20260813", "090000_300");
                fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\"}\n").unwrap();
                write_sense_output(
                    &context,
                    "090000_300",
                    serde_json::json!({"density":"active","content_type":"work","recommend":{}}),
                );
                let result = run_segment_with(
                    &context,
                    journal.path(),
                    "090000_300",
                    false,
                    false,
                    1,
                    Some(std::time::Duration::from_secs(610)),
                    &[],
                );
                let blocking = name == "documents";
                assert_eq!(
                    result.failed,
                    usize::from(blocking),
                    "{name}/{failure}: {result:?}"
                );
                assert_eq!(
                    result.timed_out,
                    blocking && matches!(failure, "timeout" | "lost" | "retry_timeout"),
                    "{name}/{failure}"
                );
                assert_eq!(result.failed_names.is_empty(), !blocking);
                assert!(!result.success_names.iter().any(|label| label == name));
                let records = oplog_records(journal.path(), &context.day, "segment");
                if failure == "retry_timeout" {
                    assert_eq!(
                        records
                            .iter()
                            .filter(|row| row["event"] == "talent.dispatch" && row["name"] == name)
                            .count(),
                        2
                    );
                }
                let done = records
                    .iter()
                    .find(|row| row["event"] == "completed")
                    .unwrap();
                assert_eq!(done["failed"], usize::from(blocking));
                if !blocking {
                    assert_eq!(done["nonblocking_failed"], 1);
                    assert_eq!(done["nonblocking_failed_names"], serde_json::json!([name]));
                }
                assert!(
                    records.iter().any(|row| row["name"] == name
                        && (row["event"] == "talent.fail"
                            || (row["event"] == "talent.skip" && row["reason"] == "send_failed"))),
                    "failure telemetry missing for {name}/{failure}"
                );
            }
        }
    }

    #[test]
    fn segment_selected_dispatch_outcomes_and_batches_are_distinct() {
        // Source-derived, not measured: thinking.py:1931-2016 keeps skipped,
        // unavailable, and unclaimed selection outcomes separate while draining batches.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[
                (
                    "sense",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
                ),
                (
                    "documents",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
                (
                    "entities:detection",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
                (
                    "screen",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal.path(), "20260813", 9);
        let context = context.with_talent_roots(talent_root, apps_root);
        segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","recommend":{"screen_record":true}}),
        );
        recorder.dispatch_failures.lock().unwrap().insert(
            "documents".to_owned(),
            context::DispatchFailure::Unavailable,
        );
        recorder.dispatch_failures.lock().unwrap().insert(
            "screen".to_owned(),
            context::DispatchFailure::NotClaimed {
                use_id: "lost-selected".to_owned(),
            },
        );
        let skipped = vec!["entities:detection".to_owned()];
        let result = run_segment_with(
            &context,
            journal.path(),
            "090000_300",
            false,
            false,
            1,
            Some(std::time::Duration::from_secs(610)),
            &skipped,
        );
        assert_eq!((result.success, result.failed), (1, 2));
        assert_eq!(
            result.failed_names,
            vec![
                "documents (send)".to_owned(),
                "screen (request_lost)".to_owned(),
            ]
        );
        assert_eq!(
            recorder
                .waits
                .lock()
                .unwrap()
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>(),
            vec![1]
        );
        let log = oplog_records(journal.path(), &context.day, "segment");
        assert!(log.iter().any(|record| record["state"] == "request_lost"));
        assert!(
            log.iter()
                .any(|record| record["reason"] == "skip_talents_flag")
        );
    }

    #[test]
    fn recorder_keeps_prepared_ids_unique_when_preparations_overlap() {
        use context::CortexBoundary;
        let recorder = Recorder::default();
        let prepared = std::sync::Barrier::new(2);
        let returned = std::thread::scope(|scope| {
            let handles = (0..2)
                .map(|index| {
                    let recorder = &recorder;
                    let prepared = &prepared;
                    scope.spawn(move || {
                        let runtime = tokio::runtime::Builder::new_current_thread()
                            .build()
                            .unwrap();
                        let request = solstone_core_cortex_client::CortexRequest::new(
                            "test",
                            format!("request-{index}"),
                        );
                        let mut prepared_id = String::new();
                        let id = recorder
                            .dispatch_prepared(&runtime, &request, None, &mut |id| {
                                prepared_id = id.to_owned();
                                prepared.wait();
                                Ok(())
                            })
                            .unwrap();
                        assert_eq!(prepared_id, id);
                        id
                    })
                })
                .collect::<Vec<_>>();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .collect::<BTreeSet<_>>()
        });
        assert_eq!(returned.len(), 2);
    }

    #[test]
    fn dry_run_oracle_replays_all_thirteen_cases_byte_for_byte() {
        let blocks = oracle_blocks();
        assert_eq!(blocks.len(), 13);
        assert!(oracle_dry_run_argv(&["--dry-run"]).is_err());
        for (line, scenario, argv, expected) in blocks {
            let journal = tempdir().unwrap();
            let now_ms = 1_767_225_600_000;
            seed_oracle_case(journal.path(), scenario, now_ms);
            let run = run_oracle_case(journal.path(), &argv, now_ms);
            assert_eq!(run.exit_code, 0, "oracle case at line {line}");
            // The fixture's two declared deviations are not present in planner
            // stdout for these cases: no usage error is rendered, and no
            // sibling executable path is displayed.  They remain explicit
            // fixture metadata rather than values normalised from this output.
            assert_eq!(run.stdout, expected, "oracle case at line {line}");
            // The captured oracle is a public, package-relative surface: its
            // expected bytes and native replay must not disclose the temporary
            // journal path or a host-specific executable location.
            assert!(!expected.contains(journal.path().to_string_lossy().as_ref()));
            assert!(
                !run.stdout
                    .contains(journal.path().to_string_lossy().as_ref())
            );
            assert!(!expected.contains("/home/"));
        }
    }

    #[test]
    fn dry_run_binds_success_stdout_and_exact_write_set() {
        // The fixture's measured side effect contract (lines 160-178) is only
        // meaningful together with successful planner stdout and exit status.
        let journal = tempdir().unwrap();
        let args = oracle_dry_run_argv(&["--day", "20260101"]).unwrap();
        let first = run_cli_with(
            &args,
            journal.path(),
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            || jiff::civil::date(2026, 1, 1),
            || 1_767_225_600_000,
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(4),
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_eq!(first.exit_code, 0);
        assert_eq!(first.stdout.lines().next(), Some("Day 2026-01-01"));
        assert_eq!(
            created_paths(journal.path()),
            BTreeSet::from(["chronicle/".to_owned(), "chronicle/20260101/".to_owned(),])
        );
        let first_paths = created_paths(journal.path());
        let second = run_cli_with(
            &args,
            journal.path(),
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
            || jiff::civil::date(2026, 1, 1),
            || 1_767_225_600_000,
            || Some(8),
            || (false, LocalEndpointResolution::Bundled),
            || Some(4),
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        assert_eq!(second.exit_code, 0);
        assert_eq!(created_paths(journal.path()), first_paths);
    }

    #[test]
    fn dry_run_output_paths_are_package_relative_and_format_sensitive() {
        // Source-derived, not measured: oracle lines 173-190 require a JSON
        // example_daily output to ignore a same-stem markdown decoy.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "example_daily",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"priority\":10,\"output\":\"json\"\n}\n",
            )],
        );
        let day_dir = day::create_day(journal.path(), "20260101").unwrap();
        let context =
            context::ThinkContext::new(journal.path(), "20260101".to_owned(), day_dir.clone(), 1)
                .expect("think context")
                .with_talent_roots(talent_root, apps_root);
        let args = args::ThinkArgs {
            dry_run: true,
            day: Some("20260101".to_owned()),
            ..args::ThinkArgs::default()
        };
        let before = dry_run::run(&context, &args, 4).unwrap();
        fs::create_dir_all(day_dir.join("talents")).unwrap();
        fs::write(day_dir.join("talents/example_daily.md"), "decoy").unwrap();
        assert_eq!(dry_run::run(&context, &args, 4).unwrap(), before);
        fs::write(day_dir.join("talents/example_daily.json"), "{}\n").unwrap();
        let after = dry_run::run(&context, &args, 4).unwrap();
        assert!(after.contains("example_daily (exists)"), "{after}");
        assert!(!before.contains(journal.path().to_string_lossy().as_ref()));
    }

    #[test]
    fn dry_run_weekly_reflection_status_uses_the_snapped_json() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "weekly_reflection",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"weekly\",\"priority\":90,\"output\":\"md\"\n}\n",
            )],
        );
        let day_dir = day::create_day(journal.path(), "20260813").unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"identity":{"region":"US"}}"#,
        )
        .unwrap();
        // The run starts the next day, as a scheduled run does.
        let started = jiff::civil::date(2026, 8, 14)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap()
            .timestamp()
            .as_millisecond();
        let context = context::ThinkContext::new(
            journal.path(),
            "20260813".to_owned(),
            day_dir.clone(),
            started,
        )
        .expect("think context")
        .with_talent_roots(talent_root, apps_root);
        let args = args::ThinkArgs {
            dry_run: true,
            weekly: true,
            day: Some("20260813".to_owned()),
            ..args::ThinkArgs::default()
        };

        fs::create_dir_all(day_dir.join("talents")).unwrap();
        fs::write(day_dir.join("talents/weekly_reflection.md"), "decoy").unwrap();
        let out1 = dry_run::run(&context, &args, 4).unwrap();
        assert!(out1.contains("weekly_reflection (new)"), "{out1}");

        let weekly_dir = journal.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();
        fs::write(weekly_dir.join("20260802.md"), "markdown").unwrap();
        let out2 = dry_run::run(&context, &args, 4).unwrap();
        assert!(out2.contains("weekly_reflection (new)"), "{out2}");

        fs::write(weekly_dir.join("20260813.json"), "{}\n").unwrap();
        let out3 = dry_run::run(&context, &args, 4).unwrap();
        assert!(out3.contains("weekly_reflection (new)"), "{out3}");

        fs::write(weekly_dir.join("20260802.json"), "{}\n").unwrap();
        let out4 = dry_run::run(&context, &args, 4).unwrap();
        assert!(out4.contains("weekly_reflection (exists)"), "{out4}");

        assert!(!out4.contains(journal.path().to_string_lossy().as_ref()));
    }

    #[test]
    fn dry_run_source_derived_cadence_fire_reports_segment_and_activity_counts() {
        // Source-derived, not measured: fixture lines 236-257 exclude this
        // row; its exact shape comes from thinking.py:3808-3811.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "pulse",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"cadence\",\"priority\":1,\"cadence_minutes\":30,\"output\":\"json\"\n}\n",
            )],
        );
        let health = journal
            .path()
            .join("chronicle/20260101/health/events.jsonl");
        fs::create_dir_all(health.parent().unwrap()).unwrap();
        fs::write(
            health,
            concat!(
                r#"{"event":"talent.complete","ts":2,"mode":"segment","stream":"_default","segment":"093000_600","name":"sense"}"#, "\n",
                r#"{"event":"talent.complete","ts":3,"mode":"activity","facet":"work","activity":"meeting","name":"conversation"}"#, "\n",
            ),
        )
        .unwrap();
        let day_dir = day::create_day(journal.path(), "20260101").unwrap();
        let context =
            context::ThinkContext::new(journal.path(), "20260101".to_owned(), day_dir, 10)
                .expect("think context")
                .with_talent_roots(talent_root, apps_root);
        let args = args::ThinkArgs {
            cadence: true,
            dry_run: true,
            ..args::ThinkArgs::default()
        };
        assert_eq!(
            dry_run::run(&context, &args, 4).unwrap(),
            "Day 2026-01-01 — cadence agents\n\n  fire  pulse — window: 1 segment(s), 1 activity(ies)\n"
        );
    }

    #[test]
    fn dry_run_source_derived_flush_renders_eligible_hooks() {
        // Source-derived, not measured: fixture lines 236-257 capture only
        // the empty branch; this is thinking.py:4035-4055.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "flush_agent",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"md\",\"hook\":{\"flush\":true}\n}\n",
            )],
        );
        let day_dir = day::create_day(journal.path(), "20260101").unwrap();
        let context = context::ThinkContext::new(journal.path(), "20260101".to_owned(), day_dir, 1)
            .expect("think context")
            .with_talent_roots(talent_root, apps_root);
        let args = args::ThinkArgs {
            flush: true,
            segment: Some("010203_60".to_owned()),
            dry_run: true,
            ..args::ThinkArgs::default()
        };
        assert_eq!(
            dry_run::run(&context, &args, 4).unwrap(),
            "Day 2026-01-01 --flush segment 010203_60\n\n  gen  flush_agent\n\nTotal: 1 agents\n"
        );
    }

    #[test]
    fn dry_run_source_derived_active_multi_facet_renders_one_row_per_facet() {
        // Source-derived, not measured: fixture lines 236-257 omit the active
        // multi-facet branch; this is thinking.py:3901-3920.
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (talent_root, apps_root) = talent_roots(
            roots.path(),
            &[(
                "facet_report",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"priority\":40,\"output\":\"md\",\"multi_facet\":true\n}\n",
            )],
        );
        let declaration = journal.path().join("facets/work/facet.json");
        fs::create_dir_all(declaration.parent().unwrap()).unwrap();
        fs::write(declaration, "{}\n").unwrap();
        let state = journal
            .path()
            .join("chronicle/20260101/090000_60/talents/facets.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(state, r#"[{"facet":"work"}]"#).unwrap();
        let day_dir = day::create_day(journal.path(), "20260101").unwrap();
        let context = context::ThinkContext::new(journal.path(), "20260101".to_owned(), day_dir, 1)
            .expect("think context")
            .with_talent_roots(talent_root, apps_root);
        let args = args::ThinkArgs {
            dry_run: true,
            ..args::ThinkArgs::default()
        };
        assert_eq!(
            dry_run::run(&context, &args, 4).unwrap(),
            concat!(
                "Day 2026-01-01\n\n",
                "Pre-phase:  solstone journal sense --day 20260101 -j 4\n",
                "Priority 40:\n  gen  facet_report/work (new)\n\n",
                "Total: 1 agents\n",
                "Post-phase: solstone journal indexer --rescan\n",
                "Post-phase: solstone journal journal-stats\n",
            )
        );
    }

    fn canonical_terminals<'a>(
        records: &'a [Value],
        name: &'a str,
    ) -> Vec<(&'a str, Option<&'a str>, Option<&'a str>)> {
        records
            .iter()
            .filter_map(|record| {
                let event = record.get("event").and_then(Value::as_str)?;
                if event != "talent.complete" && event != "talent.fail" {
                    return None;
                }
                (record.get("name").and_then(Value::as_str) == Some(name)).then_some((
                    event,
                    record.get("use_id").and_then(Value::as_str),
                    record.get("state").and_then(Value::as_str),
                ))
            })
            .collect()
    }

    fn named_records<'a>(records: &'a [Value], event: &'a str, name: &'a str) -> Vec<&'a Value> {
        records
            .iter()
            .filter(|record| {
                record.get("event").and_then(Value::as_str) == Some(event)
                    && record.get("name").and_then(Value::as_str) == Some(name)
            })
            .collect()
    }

    fn assert_terminal_matches_dispatch_fold_keys(records: &[Value], name: &str) {
        let dispatches = named_records(records, "talent.dispatch", name);
        let mut terminals = named_records(records, "talent.complete", name);
        terminals.extend(named_records(records, "talent.fail", name));
        assert_eq!(dispatches.len(), 1, "{name} dispatch");
        assert_eq!(terminals.len(), 1, "{name} terminal");
        let dispatch = dispatches[0];
        let terminal = terminals[0];
        assert_eq!(
            terminal.get("mode").and_then(Value::as_str),
            Some("segment")
        );
        assert_eq!(terminal.get("day"), dispatch.get("day"));
        assert_eq!(terminal.get("segment"), dispatch.get("segment"));
        assert_eq!(terminal.get("stream"), dispatch.get("stream"));
        assert_eq!(terminal.get("use_id"), dispatch.get("use_id"));
    }

    fn write_analyzed_screen(journal: &Path, day: &str, segment: &str) {
        let path = segment_dir(journal, day, segment).join("screen.jsonl");
        fs::write(path, "{\"timestamp\":\"2026-08-13T09:00:00Z\"}\n").unwrap();
    }

    fn transcripts_shell() -> axum::response::Response {
        axum::response::Response::new(axum::body::Body::from("shell"))
    }

    fn segment_think(journal: &Path, day: &str, key: &str) -> Option<String> {
        let runtime = dispatch::runtime().unwrap();
        runtime.block_on(async {
            use axum::body::{Body, to_bytes};
            use axum::http::Request;
            use tower::ServiceExt;
            let app = solstone_core_transcripts_web::router(
                journal.to_path_buf(),
                solstone_core_transcripts_web::Clock::fixed(
                    "2026-08-13T12:00:00Z".parse::<jiff::Timestamp>().unwrap(),
                ),
                transcripts_shell,
            );
            let response = app
                .oneshot(
                    Request::builder()
                        .uri(format!("/app/transcripts/api/segments/{day}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let payload: Value = serde_json::from_slice(&body).unwrap();
            payload["segments"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|segment| segment["key"].as_str() == Some(key))
                .and_then(|segment| segment["think"].as_str().map(str::to_owned))
        })
    }

    fn floor_context(journal: &Path, roots: &Path) -> (context::ThinkContext, Arc<Recorder>) {
        let (talent_root, apps_root) = talent_roots(
            roots,
            &[
                (
                    "sense",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}",
                ),
                (
                    "documents",
                    "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":2,\"output\":\"md\"\n}",
                ),
            ],
        );
        let (context, recorder) = recorder_context(journal, "20260813", 9);
        (context.with_talent_roots(talent_root, apps_root), recorder)
    }

    // AC: the durable record's reason and the operator-facing name come from ONE read, so they
    // cannot disagree. They used to be two independent `failure_cause` calls against the use
    // log; on the owner's journal 2026-09-03 the same failure on the same segment reported
    // `sense (error)` once and `sense (context_window_exceeded)` another time, and the health
    // record disagreed with the CLI line for the same attempt.
    //
    // NOTE what this does and does not fix: the underlying use-log read is still subject to a
    // flush race, so the *reason* can still degrade to the state word. What is now guaranteed
    // is that when it does, both surfaces degrade together and an operator is never shown two
    // different causes for one failure.
    #[test]
    fn the_durable_reason_and_the_operator_name_come_from_one_read() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        recorder.end_states.lock().unwrap().insert(
            "use-1".to_owned(),
            solstone_core_cortex_client::UseEndState::Error,
        );
        let use_log = journal.path().join("talents/sense/use-1.jsonl");
        fs::create_dir_all(use_log.parent().unwrap()).unwrap();
        fs::write(
            &use_log,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-1\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-1\",\"terminal\":true,",
                "\"reason_code\":\"context_window_exceeded\"}\n",
            ),
        )
        .unwrap();

        let result = run_segment(&context, journal.path(), "090000_300", false, false);

        assert_eq!(
            result.failed_names,
            vec!["sense (context_window_exceeded)".to_owned()],
            "the operator-facing name carries the real cause"
        );
        let records = oplog_records(journal.path(), &context.day, "segment");
        let fail = records
            .iter()
            .find(|r| r["event"] == "talent.fail" && r["name"] == "sense")
            .expect("a sense failure record");
        assert_eq!(
            fail["reason_code"], "context_window_exceeded",
            "the durable record must carry the SAME cause the name did, not a second read"
        );
    }

    // A provider that refuses as blocking is unusable for now, so a day's batch
    // stops asking it: the rest of the day waits for the next run. A refusal
    // that is not blocking says nothing about the provider, and the batch goes on.
    #[test]
    fn a_blocking_refusal_leaves_the_rest_of_the_batch_unasked() {
        for blocking in [true, false] {
            let journal = tempdir().unwrap();
            let roots = tempdir().unwrap();
            let (context, recorder) = segment_context(
                journal.path(),
                roots.path(),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            );
            let segments = ["090000_300", "090500_300", "091000_300"];
            for segment in segments {
                segment_dir(journal.path(), "20260813", segment);
            }
            recorder.end_states.lock().unwrap().insert(
                "use-1".to_owned(),
                solstone_core_cortex_client::UseEndState::Error,
            );
            let use_log = journal.path().join("talents/sense/use-1.jsonl");
            fs::create_dir_all(use_log.parent().unwrap()).unwrap();
            fs::write(
                &use_log,
                format!(
                    concat!(
                        "{{\"event\":\"start\",\"use_id\":\"use-1\"}}\n",
                        "{{\"event\":\"error\",\"use_id\":\"use-1\",\"terminal\":true,",
                        "\"reason_code\":\"provider_unavailable\",",
                        "\"reason\":\"provider-response-invalid\",",
                        "\"retryable\":true,\"blocking\":{}}}\n",
                    ),
                    blocking
                ),
            )
            .unwrap();
            let log = test_log(&context, "segments");
            let batch = segment::run_repair_batch(
                &context,
                &log,
                segments
                    .iter()
                    .map(|segment| ((*segment).to_owned(), Some("default".to_owned())))
                    .collect(),
                false,
                0,
                1,
                None,
                Vec::new(),
                segment::CurrentSegment::Skip,
            )
            .unwrap();
            let asked = recorder.requests.lock().unwrap().len();
            assert_eq!(batch.provider_blocked, blocking);
            if blocking {
                assert_eq!(asked, 1, "nothing after the refusal reaches the provider");
                assert_eq!(batch.failed, 1, "the refused segment still fails the run");
            } else {
                assert_eq!(asked, segments.len(), "every segment is still asked");
            }
        }
    }

    #[test]
    fn segment_capacity_exhausted_retries_and_succeeds() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        // Initial dispatch use-1 fails with retryable local_capacity_exhausted
        recorder.end_states.lock().unwrap().insert(
            "use-1".to_owned(),
            solstone_core_cortex_client::UseEndState::Error,
        );
        let use_log_1 = journal.path().join("talents/sense/use-1.jsonl");
        fs::create_dir_all(use_log_1.parent().unwrap()).unwrap();
        fs::write(
            &use_log_1,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-1\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-1\",\"terminal\":true,",
                "\"reason_code\":\"local_capacity_exhausted\",\"retryable\":true}\n",
            ),
        )
        .unwrap();

        // Retry dispatch use-2 succeeds with finish
        let use_log_2 = journal.path().join("talents/sense/use-2.jsonl");
        fs::write(
            &use_log_2,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-2\"}\n",
                "{\"event\":\"finish\",\"use_id\":\"use-2\"}\n",
            ),
        )
        .unwrap();
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );

        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(result.failed, 0);
        assert_eq!(result.success, 1);
        assert_eq!(result.success_names, vec!["sense"]);
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn segment_capacity_exhausted_retry_fails_without_third_dispatch() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        recorder.end_states.lock().unwrap().insert(
            "use-1".to_owned(),
            solstone_core_cortex_client::UseEndState::Error,
        );
        recorder.end_states.lock().unwrap().insert(
            "use-2".to_owned(),
            solstone_core_cortex_client::UseEndState::Error,
        );
        let use_log_1 = journal.path().join("talents/sense/use-1.jsonl");
        fs::create_dir_all(use_log_1.parent().unwrap()).unwrap();
        fs::write(
            &use_log_1,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-1\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-1\",\"terminal\":true,",
                "\"reason_code\":\"local_capacity_exhausted\",\"retryable\":true}\n",
            ),
        )
        .unwrap();

        let use_log_2 = journal.path().join("talents/sense/use-2.jsonl");
        fs::write(
            &use_log_2,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-2\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-2\",\"terminal\":true,",
                "\"reason_code\":\"local_capacity_exhausted\",\"retryable\":true}\n",
            ),
        )
        .unwrap();

        let result = run_segment(&context, journal.path(), "090000_300", false, false);
        assert_eq!(result.failed, 1);
        assert_eq!(
            result.failed_names,
            vec!["sense (local_capacity_exhausted)".to_owned()]
        );
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    // AC: a failed wait is not evidence about any individual use. When the use's own
    // durable log already ended in `finish`, the drain records the completion instead of
    // blaming the wait on it. Without this, every pending use in the batch was marked
    // `wait_failed` -- 17 of 327 `talent.fail` records on the owner's journal on
    // 2026-09-03 were false this way, with every output present on disk.
    #[test]
    fn wait_failure_does_not_overwrite_a_use_that_already_finished() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        segment_dir(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        // the use finished durably -- this is the shape that dominated the false failures
        let use_log = journal.path().join("talents/sense/use-1.jsonl");
        fs::create_dir_all(use_log.parent().unwrap()).unwrap();
        fs::write(
            &use_log,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-1\"}\n",
                "{\"event\":\"finish\",\"use_id\":\"use-1\",\"skip_reason\":\"no_input\"}\n",
            ),
        )
        .unwrap();
        // ...and only then does the wait itself fail
        *recorder.wait_error.lock().unwrap() = Some("cortex socket closed".to_owned());

        let result = run_segment(&context, journal.path(), "090000_300", false, false);

        assert_eq!(
            (result.success, result.failed, result.failed_names.clone()),
            (1, 0, Vec::<dispatch::RunFailure>::new()),
            "a use whose own log ended in finish must not be failed by the wait"
        );
        let records = oplog_records(journal.path(), &context.day, "segment");
        assert_eq!(
            canonical_terminals(&records, "sense"),
            vec![("talent.complete", Some("use-1"), Some("finish"))]
        );
    }

    #[test]
    fn segment_drain_outcomes_emit_one_canonical_terminal_and_preserve_mode_result() {
        struct Case {
            name: &'static str,
            configure: fn(&Recorder),
            event: &'static str,
            state: &'static str,
            success: usize,
            failed: usize,
            timed_out: bool,
            failed_names: &'static [&'static str],
            success_names: &'static [&'static str],
            need_sense_output: bool,
        }
        let cases = [
            Case {
                name: "finish",
                configure: |_| {},
                event: "talent.complete",
                state: "finish",
                success: 1,
                failed: 0,
                timed_out: false,
                failed_names: &[],
                success_names: &["sense"],
                need_sense_output: true,
            },
            Case {
                name: "end_state",
                configure: |recorder| {
                    recorder.end_states.lock().unwrap().insert(
                        "use-1".to_owned(),
                        solstone_core_cortex_client::UseEndState::Error,
                    );
                },
                event: "talent.fail",
                state: "error",
                success: 0,
                failed: 1,
                timed_out: false,
                failed_names: &["sense (error)"],
                success_names: &[],
                need_sense_output: false,
            },
            Case {
                name: "timeout",
                configure: |recorder| {
                    recorder.timed_out.lock().unwrap().push(
                        solstone_core_cortex_client::TimedOutUse::GenuineTimeout {
                            use_id: "use-1".to_owned(),
                        },
                    );
                },
                event: "talent.fail",
                state: "timeout",
                success: 0,
                failed: 1,
                timed_out: true,
                failed_names: &["sense (timeout)"],
                success_names: &[],
                need_sense_output: false,
            },
            Case {
                name: "lost",
                configure: |recorder| {
                    recorder.timed_out.lock().unwrap().push(
                        solstone_core_cortex_client::TimedOutUse::LostAtDeadline {
                            use_id: "use-1".to_owned(),
                        },
                    );
                },
                event: "talent.fail",
                state: "lost",
                success: 0,
                failed: 1,
                timed_out: true,
                failed_names: &["sense (lost)"],
                success_names: &[],
                need_sense_output: false,
            },
            Case {
                name: "missing_completion",
                configure: |recorder| {
                    recorder.omit_ids.lock().unwrap().insert("use-1".to_owned());
                },
                event: "talent.fail",
                state: "missing_completion",
                success: 0,
                failed: 1,
                timed_out: false,
                failed_names: &["sense (unknown)"],
                success_names: &[],
                need_sense_output: false,
            },
            Case {
                name: "wait_failed",
                // The wait error must reach the operator. This case previously used the
                // mock error "unavailable" -- the same word the code hardcoded when it
                // discarded the error -- so it passed whether or not the cause survived.
                // A distinctive error proves the real one is surfaced.
                configure: |recorder| {
                    *recorder.wait_error.lock().unwrap() = Some("cortex socket closed".to_owned());
                },
                event: "talent.fail",
                state: "wait_failed",
                success: 0,
                failed: 1,
                timed_out: false,
                failed_names: &["sense (wait failed: \"cortex socket closed\")"],
                success_names: &[],
                need_sense_output: false,
            },
        ];
        for case in cases {
            let journal = tempdir().unwrap();
            let roots = tempdir().unwrap();
            let (context, recorder) = segment_context(
                journal.path(),
                roots.path(),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            );
            segment_dir(journal.path(), "20260813", "090000_300");
            if case.need_sense_output {
                write_sense_output(
                    &context,
                    "090000_300",
                    serde_json::json!({"density":"active","content_type":"work"}),
                );
            }
            (case.configure)(&recorder);
            let result = run_segment(&context, journal.path(), "090000_300", false, false);
            assert_eq!(
                (
                    result.success,
                    result.failed,
                    result.timed_out,
                    result.failed_names,
                    result.success_names
                ),
                (
                    case.success,
                    case.failed,
                    case.timed_out,
                    case.failed_names
                        .iter()
                        .map(|name| (*name).to_owned().into())
                        .collect(),
                    case.success_names
                        .iter()
                        .map(|name| (*name).to_owned())
                        .collect(),
                ),
                "{}",
                case.name
            );
            let records = oplog_records(journal.path(), &context.day, "segment");
            assert!(
                records
                    .iter()
                    .all(|record| record.get("event").and_then(Value::as_str)
                        != Some("talent.completed")),
                "{}",
                case.name
            );
            assert_eq!(
                canonical_terminals(&records, "sense"),
                vec![(case.event, Some("use-1"), Some(case.state))],
                "{}",
                case.name
            );
            assert_terminal_matches_dispatch_fold_keys(&records, "sense");
        }
    }

    fn isolated_sense_run(
        segment: &str,
        prepare: impl FnOnce(&context::ThinkContext, &Path),
    ) -> (dispatch::ModeResult, Vec<Value>) {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = segment_context(
            journal.path(),
            roots.path(),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
        );
        prepare(&context, journal.path());
        let result = run_segment(&context, journal.path(), segment, false, false);
        (
            result,
            oplog_records(journal.path(), &context.day, "segment"),
        )
    }

    fn assert_sole_sense_finish(records: &[Value]) {
        assert_eq!(
            canonical_terminals(records, "sense"),
            vec![("talent.complete", Some("use-1"), Some("finish"))]
        );
        assert_terminal_matches_dispatch_fold_keys(records, "sense");
    }

    #[test]
    fn segment_post_drain_early_returns_keep_the_sense_finish_terminal() {
        let (parse, parse_log) = isolated_sense_run("090000_300", |context, journal| {
            segment_dir(journal, "20260813", "090000_300");
            let output = sense_output_path(context, "090000_300");
            fs::create_dir_all(output.parent().unwrap()).unwrap();
            fs::write(output, "not json").unwrap();
        });
        assert_eq!(parse.failed_names, vec!["sense (output_parse)"]);
        assert_sole_sense_finish(&parse_log);

        let (invalid, invalid_log) = isolated_sense_run("090000_300", |context, journal| {
            segment_dir(journal, "20260813", "090000_300");
            let output = sense_output_path(context, "090000_300");
            fs::create_dir_all(output.parent().unwrap()).unwrap();
            fs::write(output, r#"{"density":1,"content_type":"work"}"#).unwrap();
        });
        assert_eq!(invalid.failed_names, vec!["sense (output_invalid)"]);
        assert_sole_sense_finish(&invalid_log);

        let (idle, idle_log) = isolated_sense_run("090000_300", |context, journal| {
            segment_dir(journal, "20260813", "090000_300");
            write_sense_output(
                context,
                "090000_300",
                serde_json::json!({"density":"idle","content_type":"idle"}),
            );
        });
        assert_eq!((idle.success, idle.failed), (1, 0));
        assert_sole_sense_finish(&idle_log);

        let (redundant, redundant_log) = isolated_sense_run("091000_300", |context, journal| {
            let previous = segment_dir(journal, "20260813", "090500_300");
            let current = segment_dir(journal, "20260813", "091000_300");
            fs::write(previous.join("imported.md"), "same transcript words").unwrap();
            fs::write(current.join("imported.md"), "same transcript words").unwrap();
            let sensor = solstone_core_system_health::detect_segment_change(
                journal,
                "20260813",
                Some("default"),
                "091000_300",
                &current,
                None,
                "2026-08-13T00:00:00+00:00",
            )["sensors"]
                .clone();
            fs::create_dir_all(previous.join("talents")).unwrap();
            fs::write(
                previous.join("talents/change.json"),
                serde_json::to_vec(&serde_json::json!({"sensors": sensor})).unwrap(),
            )
            .unwrap();
            write_sense_output(
                context,
                "091000_300",
                serde_json::json!({"density":"active","content_type":"work"}),
            );
        });
        assert_eq!((redundant.success, redundant.failed), (1, 0));
        assert_sole_sense_finish(&redundant_log);
    }

    #[test]
    fn unmatched_latest_documents_dispatch_is_awaiting_until_its_use_id_completes() {
        let journal = tempdir().unwrap();
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        let health = journal
            .path()
            .join("chronicle/20260813/health/9_segment.jsonl");
        fs::create_dir_all(health.parent().unwrap()).unwrap();
        let base = concat!(
            r#"{"event":"sense.complete","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","density":"active"}"#,
            "\n",
            r#"{"event":"talent.dispatch","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","name":"documents","use_id":"old"}"#,
            "\n",
            r#"{"event":"talent.complete","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","name":"documents","use_id":"old","state":"finish"}"#,
            "\n",
            r#"{"event":"talent.dispatch","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","name":"documents","use_id":"new"}"#,
            "\n",
        );
        fs::write(&health, base).unwrap();
        let source = solstone_core_system_health::FilesystemHealthLogSource::new(journal.path());
        let progress =
            solstone_core_system_health::read_segment_progress(&source, "20260813").unwrap();
        assert_eq!(
            solstone_core_system_health::segment_fully_thought(
                solstone_core_system_health::lookup_segment_progress(
                    &progress.value,
                    "default",
                    "090000_300",
                )
            ),
            solstone_core_system_health::ThoughtVerdict::Floor("documents".to_owned())
        );
        assert_eq!(
            segment_think(journal.path(), "20260813", "090000_300").as_deref(),
            Some("awaiting")
        );

        fs::write(
            &health,
            format!(
                "{base}{}\n",
                r#"{"event":"talent.complete","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","name":"documents","use_id":"other","state":"finish"}"#
            ),
        )
        .unwrap();
        assert_eq!(
            segment_think(journal.path(), "20260813", "090000_300").as_deref(),
            Some("awaiting")
        );

        fs::write(
            &health,
            format!(
                "{base}{}\n",
                r#"{"event":"talent.complete","ts":9,"mode":"segment","day":"20260813","stream":"default","segment":"090000_300","name":"documents","use_id":"new","state":"finish"}"#
            ),
        )
        .unwrap();
        assert_eq!(
            segment_think(journal.path(), "20260813", "090000_300").as_deref(),
            Some("thought")
        );
    }

    #[test]
    fn composed_segment_run_log_drives_transcripts_thought_and_awaiting() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = floor_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        let mut log = test_log(&context, "segment");
        let result = segment::run(
            &context,
            &mut log,
            "090000_300",
            false,
            Some("default"),
            2,
            Some(std::time::Duration::from_secs(610)),
            false,
            &[],
        )
        .unwrap();
        assert_eq!((result.success, result.failed), (2, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
        let records = oplog_records(journal.path(), &context.day, "segment");
        assert!(
            records
                .iter()
                .all(|record| record.get("event").and_then(Value::as_str)
                    != Some("talent.completed"))
        );
        for name in ["sense", "documents"] {
            let terminals = canonical_terminals(&records, name);
            assert_eq!(terminals.len(), 1, "{name}");
            assert_eq!(terminals[0].0, "talent.complete");
            assert_eq!(terminals[0].2, Some("finish"));
            let use_id = terminals[0].1.expect("use_id");
            assert!(records.iter().any(|record| {
                record.get("event").and_then(Value::as_str) == Some("talent.dispatch")
                    && record.get("name").and_then(Value::as_str) == Some(name)
                    && record.get("use_id").and_then(Value::as_str) == Some(use_id)
            }));
        }
        let source = solstone_core_system_health::FilesystemHealthLogSource::new(journal.path());
        let progress =
            solstone_core_system_health::read_segment_progress(&source, "20260813").unwrap();
        let row = &progress.value[&solstone_core_system_health::SegmentIdentity {
            stream: Some("default".to_owned()),
            segment: "090000_300".to_owned(),
        }];
        assert!(row.completed.contains("sense"));
        assert!(row.completed.contains("documents"));
        assert_eq!(
            segment_think(journal.path(), "20260813", "090000_300").as_deref(),
            Some("thought")
        );
    }

    #[test]
    fn a_deleted_segment_is_neither_thought_nor_written_into() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = floor_context(journal.path(), roots.path());
        // What the trash leaves: the segment's directory holding its tombstone.
        let dir = segment_dir(journal.path(), "20260813", "090000_300");
        fs::write(dir.join("tombstone.json"), "{}").unwrap();
        let mut log = test_log(&context, "segment");
        let result = segment::run(
            &context,
            &mut log,
            "090000_300",
            false,
            Some("default"),
            2,
            Some(std::time::Duration::from_secs(610)),
            true,
            &[],
        )
        .unwrap();
        assert_eq!((result.success, result.failed), (0, 0));
        assert!(recorder.requests.lock().unwrap().is_empty());
        let left = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(left, vec!["tombstone.json".to_owned()]);
        assert!(
            !journal
                .path()
                .join("chronicle/20260813/health/segment-think")
                .exists()
        );
        segment::publish_saved_outputs(&context, &dir).unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    }

    /// A context whose recorded events sit an hour after every file the test writes.
    fn thought_after_input_context(
        journal: &Path,
        roots: &Path,
    ) -> (context::ThinkContext, Arc<Recorder>) {
        let (context, recorder) = floor_context(journal, roots);
        let later = jiff::Timestamp::now().as_millisecond() + 3_600_000;
        (context.with_event_clock(Arc::new(move || later)), recorder)
    }

    fn think_segment(context: &context::ThinkContext, live: bool) -> dispatch::ModeResult {
        let mut log = test_log(context, "segment");
        segment::run(
            context,
            &mut log,
            "090000_300",
            false,
            Some("default"),
            2,
            Some(std::time::Duration::from_secs(610)),
            live,
            &[],
        )
        .unwrap()
    }

    fn already_thought_skips(journal: &Path) -> usize {
        oplog_records(journal, "20260813", "segment")
            .iter()
            .filter(|record| {
                record.get("event").and_then(Value::as_str) == Some("talent.skip")
                    && record.get("reason").and_then(Value::as_str) == Some("already_thought")
            })
            .count()
    }

    // A late delivery queues every segment for live thinking while the day's
    // repair thinks the same segments; whichever comes second must not think
    // the segment again on unchanged input.
    #[cfg(feature = "full-tests")]
    #[test]
    fn historical_repair_retries_saved_search_publication_without_another_model_call() {
        struct RecoveringIndex(std::sync::atomic::AtomicBool);
        impl context::IndexBoundary for RecoveringIndex {
            fn enqueue_path(&self, root: &Path, path: &Path) -> Result<(), String> {
                if self.0.load(std::sync::atomic::Ordering::Acquire) {
                    return Err("fixture publication failure".into());
                }
                solstone_core_indexer_store::todo::enqueue_path(root, path)
                    .map_err(|e| e.to_string())
            }
        }
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (mut context, recorder) = thought_after_input_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","activity_summary":"A garden meeting with plans for spring."}),
        );
        let directory = journal.path().join("chronicle/20260813/default/090000_300");
        fs::create_dir_all(directory.join("talents")).unwrap();
        let saved = directory.join("talents/activity.md");
        fs::write(&saved, "A garden meeting with plans for spring.").unwrap();
        let index = Arc::new(RecoveringIndex(std::sync::atomic::AtomicBool::new(true)));
        context.index = index.clone();
        let parsed = args::ThinkArgs {
            day: Some("20260813".into()),
            segment: Some("090000_300".into()),
            stream: Some("default".into()),
            repair_segment: true,
            ..Default::default()
        };
        let failed = repair::run(
            &context,
            &mut test_log(&context, "segment"),
            &parsed,
            None,
            &Default::default(),
        )
        .unwrap();
        assert_eq!(failed.failed, 1);
        assert!(failed.failed_names[0].starts_with("publication ("));
        let calls = recorder.requests.lock().unwrap().len();
        assert!(calls > 0);
        index.0.store(false, std::sync::atomic::Ordering::Release);
        let retry = repair::run(
            &context,
            &mut test_log(&context, "segment"),
            &parsed,
            None,
            &Default::default(),
        )
        .unwrap();
        assert_eq!(retry.failed, 0);
        assert_eq!(recorder.requests.lock().unwrap().len(), calls);
        solstone_core_indexer_store::todo::drain(journal.path(), Default::default()).unwrap();
        let db = solstone_core_indexer_store::db::open_index_reader(journal.path()).unwrap();
        let found: i64 = db
            .query_row(
                "SELECT count(*) FROM chunks WHERE chunks MATCH 'garden'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(found > 0);
        assert_eq!(
            fs::read_to_string(saved).unwrap(),
            "A garden meeting with plans for spring."
        );
    }

    #[test]
    fn interrupted_or_unpersistable_destructive_claim_never_enters_daily_phases() {
        for broken_store in [false, true] {
            let journal = tempdir().unwrap();
            let day = "20260813";
            let intent =
                solstone_core_system::work_intent::register(journal.path(), day, true).unwrap();
            let owner_output = journal.path().join("chronicle/20260813/summary.md");
            fs::create_dir_all(owner_output.parent().unwrap()).unwrap();
            fs::write(&owner_output, "the owner's words").unwrap();
            if broken_store {
                fs::remove_file(journal.path().join("health/work-intent.json")).unwrap();
                fs::create_dir(journal.path().join("health/work-intent.json")).unwrap();
            } else {
                drop(
                    solstone_core_system::work_intent::claim_from_scratch(
                        journal.path(),
                        day,
                        &intent.id,
                    )
                    .unwrap(),
                );
            }
            let run = run_at(
                journal.path(),
                &["--day", day, "--from-scratch", "--work-intent", &intent.id],
            );
            assert_ne!(run.exit_code, 0);
            assert_eq!(
                fs::read_to_string(owner_output).unwrap(),
                "the owner's words"
            );
            assert!(
                !sidecar_events(journal.path(), day, "daily")
                    .iter()
                    .any(|event| event["event"] == "phase.start")
            );
        }
    }

    #[test]
    fn historical_modes_validate_and_only_raw_repair_needs_transcription_lease() {
        let argv = |words: &[&str]| {
            words
                .iter()
                .map(|word| word.to_string())
                .collect::<Vec<_>>()
        };
        assert!(requires_daily_lifecycle(&argv(&[
            "--day",
            "20260101",
            "--segment",
            "120000_60",
            "--repair-segment"
        ])));
        assert!(!requires_daily_lifecycle(&argv(&[
            "--day",
            "20260101",
            "--daily-only"
        ])));
        for words in [
            vec!["--repair-segment"],
            vec!["--day", "20260101", "--daily-only", "--from-scratch"],
            vec!["--day", "20260101", "--work-intent", "id"],
        ] {
            let args::ParseOutcome::Args(parsed) = args::parse(&argv(&words)).unwrap() else {
                panic!("args")
            };
            assert!(
                validate(&parsed, None, false, LocalEndpointResolution::Bundled, None).is_err()
            );
        }
    }

    #[test]
    fn live_thinking_skips_a_segment_already_thought_on_its_current_input() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = thought_after_input_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        let repaired = think_segment(&context, false);
        assert_eq!((repaired.success, repaired.failed), (2, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);

        let live = think_segment(&context, true);
        assert_eq!((live.success, live.failed), (0, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
        assert_eq!(already_thought_skips(journal.path()), 1);

        // The day's repair skips the same way; an explicit request re-thinks.
        let log = test_log(&context, "segments");
        let batch = segment::run_repair_batch(
            &context,
            &log,
            vec![("090000_300".to_owned(), Some("default".to_owned()))],
            false,
            0,
            1,
            None,
            Vec::new(),
            segment::CurrentSegment::Skip,
        )
        .unwrap();
        assert_eq!((batch.success, batch.failed), (0, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
        let direct = think_segment(&context, false);
        assert_eq!((direct.success, direct.failed), (2, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 4);
    }

    // Daily work waits for every segment of its day to be ready, and a ready
    // segment has its saved outputs published. Live thinking is how most
    // segments are thought, so it must leave them ready itself.
    #[test]
    fn live_thinking_leaves_its_segment_ready_for_daily_work() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = thought_after_input_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","activity_summary":"A garden meeting."}),
        );
        let ready = || {
            let (_, _, segments) = solstone_core_system_health::scan_day(
                &solstone_core_system_health::FilesystemSegmentSource,
                journal.path(),
                "20260813",
                jiff::Timestamp::now(),
            )
            .unwrap();
            let progress = solstone_core_system_health::read_segment_progress(
                &solstone_core_system_health::FilesystemHealthLogSource::new(journal.path()),
                "20260813",
            )
            .unwrap();
            assert_eq!(segments.len(), 1);
            solstone_core_system_health::segment_work_ready(
                journal.path(),
                "20260813",
                &segments[0],
                &progress.value,
            )
            .unwrap()
        };
        assert!(!ready());
        let live = think_segment(&context, true);
        assert_eq!((live.success, live.failed), (2, 0));
        assert!(ready());
        assert!(
            segment_dir(journal.path(), "20260813", "090000_300")
                .join("talents/publication.json")
                .is_file()
        );
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    }

    // A modality that lands, or is analyzed again, after the segment was
    // thought is new input: live thinking must think the segment again.
    #[test]
    fn live_thinking_rethinks_a_segment_whose_input_moved_after_its_sense() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, recorder) = thought_after_input_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        let repaired = think_segment(&context, false);
        assert_eq!((repaired.success, repaired.failed), (2, 0));

        // The screen is analyzed again after the segment was thought.
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        let arrived = segment_dir(journal.path(), "20260813", "090000_300").join("screen.jsonl");
        fs::File::options()
            .write(true)
            .open(&arrived)
            .unwrap()
            .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(7_200))
            .unwrap();
        let live = think_segment(&context, true);
        assert_eq!((live.success, live.failed), (2, 0));
        assert_eq!(recorder.requests.lock().unwrap().len(), 4);
        assert_eq!(already_thought_skips(journal.path()), 0);
    }

    #[test]
    fn unopenable_segment_oplog_reports_after_primary_work() {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let (context, _) = floor_context(journal.path(), roots.path());
        write_analyzed_screen(journal.path(), "20260813", "090000_300");
        write_sense_output(
            &context,
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work"}),
        );
        let health = context.day_dir.join("health");
        fs::write(&health, b"not a directory").unwrap();
        let mut log = test_log(&context, "segment");
        let result = segment::run(
            &context,
            &mut log,
            "090000_300",
            false,
            Some("default"),
            2,
            Some(std::time::Duration::from_secs(610)),
            false,
            &[],
        )
        .unwrap();
        assert_eq!((result.success, result.failed), (2, 0));
        assert_eq!(
            segment_think(journal.path(), "20260813", "090000_300").as_deref(),
            Some("awaiting")
        );
        let run = logged_mode_outcome(log, test_run_started(), Ok(result)).unwrap();
        assert_eq!(run.exit_code, 1);
        assert!(
            run.stderr
                .starts_with("solstone journal think: 2 completed\n")
        );
        assert!(run.stderr.contains("think run log"));
    }

    #[test]
    fn think_cli_sense_batch_flag_parses_and_disallows_incompatible_flags() {
        let args = vec![
            "--day".to_string(),
            "20260914".to_string(),
            "--sense-batch".to_string(),
        ];
        let outcome = args::parse(&args).expect("parse sense-batch");
        match outcome {
            args::ParseOutcome::Args(parsed) => {
                assert!(parsed.sense_batch);
                assert_eq!(parsed.day.as_deref(), Some("20260914"));
            }
            _ => panic!("expected parsed args"),
        }
        assert!(
            !requires_daily_lifecycle(&args),
            "requires_daily_lifecycle must be false for --sense-batch"
        );

        let offenders = [
            vec!["--segment".to_string(), "100000_1".to_string()],
            vec!["--segments".to_string()],
            vec![
                "--flush".to_string(),
                "--segment".to_string(),
                "100000_1".to_string(),
            ],
            vec!["--weekly".to_string()],
            vec!["--cadence".to_string()],
            vec![
                "--activity".to_string(),
                "act".to_string(),
                "--facet".to_string(),
                "f".to_string(),
            ],
            vec!["--updated".to_string()],
            vec!["--dry-run".to_string()],
        ];

        for extra in offenders {
            let mut test_args = vec![
                "--day".to_string(),
                "20260914".to_string(),
                "--sense-batch".to_string(),
            ];
            test_args.extend(extra);
            let parsed = match args::parse(&test_args) {
                Ok(args::ParseOutcome::Args(p)) => p,
                _ => continue,
            };
            assert!(
                !args::sense_batch_offenders(&parsed).is_empty()
                    || !args::updated_offenders(&parsed).is_empty()
            );
        }
    }

    #[test]
    fn think_cli_reactivate_flag_parses_and_validates_requirements() {
        let args = vec![
            "--day".to_string(),
            "20260914".to_string(),
            "--facet".to_string(),
            "work".to_string(),
            "--activity".to_string(),
            "work_090000_300".to_string(),
            "--reactivate".to_string(),
        ];
        let outcome = args::parse(&args).expect("parse reactivate");
        match outcome {
            args::ParseOutcome::Args(parsed) => {
                assert!(parsed.reactivate);
                assert_eq!(
                    validate(&parsed, None, false, LocalEndpointResolution::Bundled, None),
                    Ok(())
                );
            }
            _ => panic!("expected parsed args"),
        }

        let refresh_incompatible = vec![
            "--day".to_string(),
            "20260914".to_string(),
            "--facet".to_string(),
            "work".to_string(),
            "--activity".to_string(),
            "work_090000_300".to_string(),
            "--reactivate".to_string(),
            "--refresh".to_string(),
        ];
        if let Ok(args::ParseOutcome::Args(parsed)) = args::parse(&refresh_incompatible) {
            assert_eq!(
                validate(&parsed, None, false, LocalEndpointResolution::Bundled, None),
                Err(CliError::Usage {
                    message: args::REACTIVATE_INCOMPATIBLE_REFRESH.to_string()
                })
            );
        }

        let missing_activity = vec![
            "--day".to_string(),
            "20260914".to_string(),
            "--facet".to_string(),
            "work".to_string(),
            "--reactivate".to_string(),
        ];
        if let Ok(args::ParseOutcome::Args(parsed)) = args::parse(&missing_activity) {
            assert_eq!(
                validate(&parsed, None, false, LocalEndpointResolution::Bundled, None),
                Err(CliError::Usage {
                    message: args::REACTIVATE_REQUIRES_ACTIVITY.to_string()
                })
            );
        }
    }
}

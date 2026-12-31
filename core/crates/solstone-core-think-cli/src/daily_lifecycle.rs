// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whole-day catchup composition for the unscoped `journal think --day` mode.

#[cfg(all(test, feature = "full-tests"))]
#[path = "retained_activity_tests.rs"]
mod retained_activity_tests;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    HealthMarkerKind, HealthMarkerState, PublishOutcome, publish_daily_marker_if_current,
    read_health_marker,
};
use solstone_core_system::catchup::{
    DailyProgress, SegmentRepairOutcome, read_raw_input_fingerprint, record_segment_repair_attempt,
    record_segment_repair_outcome,
};
use solstone_core_system_health::{
    FilesystemHealthLogSource, FilesystemSegmentSource, SegmentIdentity, blocked_segment_details,
    read_segment_progress, scan_day,
};

use crate::args::ThinkArgs;
use crate::context::ThinkContext;
use crate::daily;
use crate::dispatch::{DEFAULT_THINK_TIMEOUT, ModeResult, merge_mode_result};
use crate::helpers;
use crate::phase_process::{
    NativePhaseProcessRunner, PhaseProcessOutcome, PhaseProcessRunner, journal_command,
};
use crate::run_log::RunLogWriter;
use crate::segment;

#[derive(Clone)]
struct CompletionScope {
    attempt: DailyProgress,
    scoped_stream: bool,
    observed_generation: u64,
    observed_fingerprint: String,
}

#[derive(Clone, Default)]
struct SegmentPhaseOutcome {
    result: ModeResult,
    blockers: Option<BTreeSet<SegmentIdentity>>,
}

/// Whether a phase's failure is evidence about the day being processed.
///
/// A day certifies its own completion from its own evidence and results.  A
/// phase that takes the whole journal as input can fail for reasons belonging
/// to some other day, so its failure is reported but never withholds this
/// day's completion marker.  Declaring the scope beside the phase name keeps
/// the classification from being inferred at the gate, and makes a phase added
/// later state which it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PhaseScope {
    /// Input and failure are properties of the day being processed.
    Day,
    /// Input is the whole journal; failure says nothing about this day.
    Corpus,
}

const REQUIRED_PHASES: [(&str, PhaseScope); 5] = [
    ("sense_batch", PhaseScope::Day),
    ("segment_repair", PhaseScope::Day),
    ("daily", PhaseScope::Day),
    // `indexer --rescan` walks every indexable file in the journal.
    ("indexer", PhaseScope::Corpus),
    // `journal-stats` scans every day directory and writes one document.
    ("journal_stats", PhaseScope::Corpus),
];
const SKIP_SEGMENT_REPAIR_FAILED: &str = "segment_repair_failed";
const SKIP_READINESS_UNAVAILABLE: &str = "readiness_unavailable";
const SKIP_BLOCKED: &str = "blocked";
const SKIP_NOTHING_CHANGED: &str = "nothing_changed";
const SENSE_PHASE_TIMEOUT: Duration = Duration::from_secs(1_800);
const INDEXER_PHASE_TIMEOUT: Duration = Duration::from_secs(3_600);
/// `solstone-core` arguments for the bounded search-input drain before daily thinking.
pub const INDEXER_INPUTS_ARGS: &[&str] =
    &["indexer", "drain", "--force", "--budget-seconds", "600"];
/// `solstone-core` arguments for the whole-journal indexer phase. The drain
/// stops itself before the phase timeout: a stop it makes is not counted
/// against the entry in hand, a kill is.
pub const INDEXER_ARGS: &[&str] = &["indexer", "drain", "--budget-seconds", "3300"];
const STATS_PHASE_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Clone, Copy)]
struct PhaseBudget {
    timeout: Duration,
    scope: &'static str,
}

impl PhaseBudget {
    const fn aggregate(timeout: Duration) -> Self {
        Self {
            timeout,
            scope: "aggregate",
        }
    }

    const fn per_unit(timeout: Duration, scope: &'static str) -> Self {
        Self { timeout, scope }
    }
}

/// Execute the ordered whole-day catchup lifecycle.
pub(crate) fn run(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    args: &ThinkArgs,
    default_segment_workers: usize,
    timeout: Option<Duration>,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<ModeResult, String> {
    if let Some(runner) = context.phase_runner.as_deref() {
        run_with_phase_process(
            context,
            log,
            args,
            default_segment_workers,
            timeout,
            runner,
            sense_child_environment,
        )
    } else {
        run_with_phase_process(
            context,
            log,
            args,
            default_segment_workers,
            timeout,
            &NativePhaseProcessRunner,
            sense_child_environment,
        )
    }
}

fn run_with_phase_process(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    args: &ThinkArgs,
    default_segment_workers: usize,
    timeout: Option<Duration>,
    phase_process: &dyn PhaseProcessRunner,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<ModeResult, String> {
    if context.rebuild.as_ref().is_some_and(|lease| lease.resumed) {
        validate_rebuild(context)?;
    }
    let prior_uses = if context.rebuild.is_some() && !args.daily_only {
        Some(
            read_segment_progress(
                &FilesystemHealthLogSource::new(&context.journal),
                &context.day,
            )
            .map_err(|e| e.to_string())?
            .value
            .into_values()
            .flat_map(|p| p.completed_uses.into_values())
            .collect::<BTreeSet<_>>(),
        )
    } else {
        None
    };
    if args.daily_only {
        // A thought segment owed only its publication does not hold the day:
        // publish it here, with no model call, rather than wait for a repair.
        let unpublished = solstone_core_system_health::day_unpublished_segments_typed(
            &context.journal,
            &context.day,
        )
        .map_err(|error| error.render(context.locale()))?
        .ok_or_else(|| {
            solstone_core_cli_copy::render_for(
                context.locale(),
                "journal.cli.think.phase.daily.prerequisites",
                &[],
            )
        })?;
        for segment_dir in unpublished {
            segment::publish_saved_outputs(context, &segment_dir)?;
        }
        if !solstone_core_system_health::day_segments_ready_typed(&context.journal, &context.day)
            .map_err(|error| error.render(context.locale()))?
        {
            return Err(solstone_core_cli_copy::render_for(
                context.locale(),
                "journal.cli.think.phase.daily.prerequisites",
                &[],
            ));
        }
    }
    let observed_generation = stream_generation(context)?;
    let observed_fingerprint = read_raw_input_fingerprint(&context.journal, &context.day)
        .map_err(|error| error.to_string())?;
    // This snapshot describes the whole-day catchup: Sense may resolve an
    // existing blocker before repair begins, and that is still real daily
    // progress.  The repair phase takes its own snapshot after Sense below.
    let attempt = DailyProgress::for_dispatch(&context.journal, &context.day);
    let lifecycle_blockers = blocked_segments(context)?;
    let segment_workers = usize::try_from(
        args.segment_workers
            .unwrap_or(i64::try_from(default_segment_workers).expect("worker count fits i64")),
    )
    .expect("validated segment workers");
    let skip_talents = args
        .skip_talents
        .split(',')
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let force_all_repairs = force_all_repairs(args);
    let mut daily_result = ModeResult::default();
    let segment_outcome = std::cell::RefCell::new(SegmentPhaseOutcome::default());
    // Whether this run touched anything the whole-journal phases would find.
    // Sense and repair only work on blocked segments, and the daily phase only
    // writes when a unit ran; a run with none of that re-indexed and re-scanned
    // the whole journal for nothing (catch-up re-ran such days up to 13 times a
    // night).  Any doubt counts as work.
    let day_had_work = !lifecycle_blockers.is_empty() || force_all_repairs;
    let daily_did_work = std::cell::Cell::new(false);
    let report_ready = std::cell::OnceCell::new();
    let historical_stats = || {
        *report_ready.get_or_init(|| {
            if !args.batch_historical_stats || !args.daily_only {
                return None;
            }
            let now = Timestamp::now();
            let today = now
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(&context.journal))
                .date();
            let yesterday = solstone_core_time::day_key(today - jiff::Span::new().days(1));
            (context.day < yesterday).then(|| {
                solstone_core_journal_stats_cli::historical_refresh::usable_saved_report(
                    &context.journal,
                    now,
                )
            })
        })
    };
    let halted = std::cell::Cell::new(false);
    // A resumed rebuild sealed its segment phase in an earlier run.
    let rebuild_sealed = std::cell::Cell::new(args.daily_only);
    let PhaseOutcomes {
        mut total,
        mut day_scoped,
    } = run_required_phases(
        log,
        context,
        &REQUIRED_PHASES,
        |phase| match phase {
            "sense_batch" => Some(PhaseBudget::aggregate(SENSE_PHASE_TIMEOUT)),
            "segment_repair" => {
                timeout.map(|timeout| PhaseBudget::per_unit(timeout, "per_segment"))
            }
            "daily" => Some(PhaseBudget::per_unit(
                DEFAULT_THINK_TIMEOUT,
                "per_priority_group",
            )),
            "indexer" => Some(PhaseBudget::aggregate(INDEXER_PHASE_TIMEOUT)),
            "journal_stats" => Some(PhaseBudget::aggregate(STATS_PHASE_TIMEOUT)),
            _ => None,
        },
        |phase, phase_log| {
            if halted.get() {
                return failed_phase(phase, "thinking cancelled");
            }
            match phase {
                "sense_batch" if args.daily_only => ModeResult::default(),
                "segment_repair" if args.daily_only => {
                    // Recheck at the phase boundary; a newly arrived segment must
                    // not be processed as part of a lower-priority daily task.
                    match solstone_core_system_health::day_segments_ready_typed(
                        &context.journal,
                        &context.day,
                    ) {
                        Ok(true) => {
                            let now = jiff::Timestamp::from_millisecond(context.now_ms)
                                .unwrap_or_else(|_| jiff::Timestamp::now());
                            let today = solstone_core_system::daily_coverage::local_day(
                                &context.journal,
                                now,
                            );
                            let mut outcome = ModeResult::default();
                            if context.day < today
                                && let Err(error) = crate::segment::ensure_historical_day_activities(
                                    context,
                                    phase_log,
                                    args.jobs,
                                    args.no_activity_prompts,
                                )
                            {
                                crate::dispatch::record_followup_failure(
                                    &mut outcome,
                                    "activity replay",
                                    &error,
                                );
                            }
                            segment_outcome.replace(SegmentPhaseOutcome {
                                result: outcome.clone(),
                                blockers: Some(BTreeSet::new()),
                            });
                            outcome
                        }
                        Ok(false) => {
                            let result = phase_failure(
                                "segment_repair",
                                context.failure(|locale| {
                                    solstone_core_cli_copy::render_for(
                                        locale,
                                        "journal.cli.think.phase.segment.prerequisites",
                                        &[],
                                    )
                                }),
                            );
                            segment_outcome.replace(SegmentPhaseOutcome {
                                result: result.clone(),
                                blockers: None,
                            });
                            result
                        }
                        Err(error) => {
                            let result = phase_failure(
                                "segment_repair",
                                context.failure(|locale| error.render(locale)),
                            );
                            segment_outcome.replace(SegmentPhaseOutcome {
                                result: result.clone(),
                                blockers: None,
                            });
                            result
                        }
                    }
                }
                "sense_batch" => {
                    let request = solstone_core_sense::batch::BatchRequest {
                        day: context.day.clone(),
                        jobs: args.jobs,
                        reprocess: None,
                        segment: None,
                        stream: args.stream.clone(),
                        dry_run: false,
                        verbose: args.verbose,
                        debug: args.debug,
                    };
                    let ran = if let Some(executor) = &context.sense_executor {
                        solstone_core_sense::batch::run_batch_with_executor(
                            &context.journal,
                            &request,
                            sense_child_environment,
                            Some(SENSE_PHASE_TIMEOUT),
                            std::sync::Arc::clone(executor),
                            solstone_core_sense::dispatch::BatchMarkerPolicy::EnclosedWholeDay,
                        )
                    } else {
                        solstone_core_sense::batch::run_batch_in(
                            context.terminal_locale,
                            &context.journal,
                            &request,
                            sense_child_environment,
                            Some(SENSE_PHASE_TIMEOUT),
                            solstone_core_sense::dispatch::BatchMarkerPolicy::EnclosedWholeDay,
                        )
                    };
                    match ran {
                        Ok(()) => succeeded_phase("sense_batch"),
                        Err(solstone_core_sense::batch::BatchError::TimedOut { .. }) => {
                            timed_out_phase("sense_batch", None)
                        }
                        Err(error) => phase_failure(
                            "sense_batch",
                            context.failure(|locale| error.render(locale)),
                        ),
                    }
                }
                "segment_repair" => {
                    let refresh = force_all_repairs;
                    let jobs = args.jobs;
                    let repair_timeout = timeout;
                    let repair_skip_talents = skip_talents.clone();
                    // `run_repair_batch_with_activity` already honours the
                    // segment timeout and must finish its durable activity tail
                    // before the later daily/index/stats phases may observe it.
                    segment_outcome.replace(run_segment_repair_phase(
                        context,
                        phase_log,
                        refresh,
                        jobs,
                        segment_workers,
                        repair_timeout,
                        repair_skip_talents,
                        args.no_activity_prompts,
                        refresh,
                    ));
                    if let Some(lease) = &context.rebuild {
                        let outcome = segment_outcome.borrow();
                        if outcome.result.failed == 0
                            && !outcome.result.timed_out
                            && outcome.blockers.as_ref().is_some_and(BTreeSet::is_empty)
                        {
                            drop(outcome);
                            let sealed = (|| {
                                if stream_generation(context)? != observed_generation
                                    || read_raw_input_fingerprint(&context.journal, &context.day)
                                        .map_err(|e| e.to_string())?
                                        != observed_fingerprint
                                {
                                    return Err(
                                        "requested day input changed during segment work".into()
                                    );
                                }
                                let intent =
                                    solstone_core_system::work_intent::read(&context.journal)?
                                        .remove(&lease.day)
                                        .ok_or("requested day disappeared")?;
                                let progress =
                                    intent.rebuild.ok_or("requested day lost its provenance")?;
                                for day in progress.activity_days {
                                    let mut activity_context = context.clone();
                                    activity_context.day = day.clone();
                                    activity_context.day_dir =
                                        context.journal.join("chronicle").join(day);
                                    activity_context.retry = None;
                                    crate::activity_work::reconcile_retained(
                                        &activity_context,
                                        phase_log,
                                        jobs,
                                    )?;
                                }
                                if stream_generation(context)? != observed_generation
                                    || read_raw_input_fingerprint(&context.journal, &context.day)
                                        .map_err(|e| e.to_string())?
                                        != observed_fingerprint
                                {
                                    return Err(
                                        "requested day input changed during segment work".into()
                                    );
                                }
                                let receipts_digest =
                                    rebuild_segment_receipts(context, prior_uses.as_ref())?;
                                solstone_core_system::work_intent::update_rebuild(
                                    &context.journal,
                                    &context.day,
                                    &lease.id,
                                    &|| context.checkpoint(),
                                    |p| {
                                        if p.segments.is_some() {
                                            return Err("segment phase already sealed".into());
                                        }
                                        p.segments =
                                            Some(solstone_core_system::work_intent::SegmentSeal {
                                                generation: observed_generation,
                                                raw_fingerprint: observed_fingerprint.clone(),
                                                receipts_digest,
                                            });
                                        Ok(())
                                    },
                                )
                            })();
                            if let Err(error) = sealed {
                                let result = failed_phase("rebuild_segment_seal", error);
                                segment_outcome.replace(SegmentPhaseOutcome {
                                    result: result.clone(),
                                    blockers: None,
                                });
                                return result;
                            }
                            rebuild_sealed.set(true);
                        }
                    }
                    segment_outcome.borrow().result.clone()
                }
                "daily" => {
                    let command = journal_command(INDEXER_INPUTS_ARGS);
                    let _ = run_process_phase(
                        phase_process,
                        "indexer_inputs",
                        command,
                        context,
                        Duration::from_secs(610),
                    );
                    match solstone_core_indexer_store::todo::inspect(&context.journal) {
                        Ok(status) if !status.keys.is_empty() => {
                            phase_log.log("index.inputs_pending", context.event_now_ms(), serde_json::Map::from_iter([
                                ("paths".to_owned(), serde_json::json!(status.keys)),
                                ("detail".to_owned(), serde_json::json!("search updates are still queued; daily thinking continues")),
                            ]));
                        }
                        Err(error) => log::warn!(
                            "{}",
                            solstone_core_cli_copy::display_for(
                                context.locale(),
                                "journal.cli.think.log.daily.search",
                                [("error", &error)]
                            )
                        ),
                        _ => {}
                    }
                    daily_result = match daily::run(
                        context,
                        phase_log,
                        args.stream.as_deref(),
                        args.from_scratch,
                        args.jobs,
                    ) {
                        Ok(mut result) => {
                            if let Err(error) = refresh_daily_terminal_fold(context, &mut result) {
                                merge_mode_result(
                                    &mut result,
                                    failed_phase("daily_completion_input", error),
                                );
                            }
                            result
                        }
                        Err(error) => failed_phase("daily", error),
                    };
                    daily_did_work.set(daily_result.success != 0 || daily_result.failed != 0);
                    daily_result.clone()
                }
                "indexer" => {
                    if context.checkpoint().is_err() {
                        halted.set(true);
                        return failed_phase("indexer", "thinking cancelled");
                    }
                    let command = journal_command(INDEXER_ARGS);
                    let result = run_process_phase(
                        phase_process,
                        "indexer",
                        command,
                        context,
                        INDEXER_PHASE_TIMEOUT,
                    );
                    if context.checkpoint().is_err() {
                        halted.set(true);
                    }
                    result
                }
                "journal_stats" => {
                    if context.checkpoint().is_err() {
                        halted.set(true);
                        return failed_phase("journal_stats", "thinking cancelled");
                    }
                    if historical_stats() == Some(true) {
                        let pending = solstone_core_journal_stats_cli::historical_refresh::record_pending_refresh(
                            &context.journal, Timestamp::now(), &|| context.checkpoint(),
                        );
                        match pending {
                            Ok(()) => return skipped_phase("journal_stats", "refresh_scheduled"),
                            Err(error) => log::warn!("could not queue statistics refresh: {error}"),
                        }
                    }
                    let command = journal_command(&["journal-stats", "--daily-report"]);
                    let result = run_process_phase(
                        phase_process,
                        "journal_stats",
                        command,
                        context,
                        STATS_PHASE_TIMEOUT,
                    );
                    if context.checkpoint().is_err() {
                        halted.set(true);
                    }
                    result
                }
                _ => unreachable!("required phase registry is closed"),
            }
        },
        |phase| match phase {
            "daily" => daily_dependency_skip(
                &segment_outcome.borrow(),
                context.rebuild.is_some() && !rebuild_sealed.get(),
            ),
            // The journal's first usable observation still needs a real scan,
            // including a scheduled historical day with nothing new to write.
            "journal_stats" if historical_stats() == Some(false) => None,
            "indexer" | "journal_stats" if !day_had_work && !daily_did_work.get() => {
                Some(SKIP_NOTHING_CHANGED)
            }
            _ => None,
        },
    );

    let segment_outcome = segment_outcome.into_inner();
    let no_blockers = BTreeSet::new();
    let post_repair_blocked = segment_outcome.blockers.as_ref().unwrap_or(&no_blockers);
    let lifecycle_progress = segment_outcome
        .blockers
        .as_ref()
        .map(|blockers| blocker_progress(&lifecycle_blockers, blockers));

    if let Err(error) = refresh_daily_terminal_fold(context, &mut daily_result) {
        // Reading this day's own coverage is day-scoped work, and it is a
        // failure rather than a skip: it names itself.
        day_scoped.unfinished += 1;
        day_scoped.failed += 1;
        merge_mode_result(&mut total, failed_phase("daily_completion_input", error));
    }
    let day_completed = maybe_finalize_completion(
        context,
        log,
        CompletionScope {
            attempt,
            scoped_stream: args.stream.is_some(),
            observed_generation,
            observed_fingerprint,
        },
        &daily_result,
        post_repair_blocked,
        lifecycle_progress,
        day_scoped,
        &mut total,
        |journal, now_ms, fields| helpers::emit(journal, now_ms, "daily_complete", fields),
    );
    #[cfg(feature = "glow-dev")]
    maybe_refresh_glow_words_after_daily(context, day_completed);
    maybe_tend_words(context, args, day_completed);
    Ok(total)
}

fn maybe_tend_words(context: &ThinkContext, args: &ThinkArgs, completed: bool) {
    if !completed
        || args.from_scratch
        || args.work_intent.is_some()
        || args.retry_unit.is_some()
        || context.retry.is_some()
        || context.rebuild.is_some()
        || args.dry_run
        || (context.phase_runner.is_some() && context.generator.is_none())
    {
        return;
    }
    let acquire = |journal: &std::path::Path| {
        solstone_core_callosum::local_inference_refresh(journal).map(|refresh| {
            solstone_core_local::LocalInferenceAuthority::new(0, 0, String::new(), Some(refresh))
        })
    };
    solstone_core_talent_runtime::facet_description::after_daily(
        &context.journal,
        &context.day,
        context.event_clock.clone(),
        context.cancel_checkpoint.clone(),
        context.generator.as_deref(),
        acquire,
    );
    solstone_core_talent_runtime::entities::labels::after_daily(
        &context.journal,
        &context.day,
        context.event_clock.clone(),
        context.cancel_checkpoint.clone(),
        context.generator.as_deref(),
        acquire,
    );
}

#[cfg(feature = "glow-dev")]
fn maybe_refresh_glow_words_after_daily(context: &ThinkContext, day_completed: bool) {
    if !day_completed || context.rebuild.is_some() {
        return;
    }
    let now = jiff::Timestamp::from_millisecond(context.event_now_ms())
        .unwrap_or_else(|_| jiff::Timestamp::now());
    if crate::glow_words::refresh_after_daily(
        &context.journal,
        &context.day,
        now,
        std::sync::Arc::clone(&context.cancel_checkpoint),
        &|| context.checkpoint(),
    )
    .is_err()
    {
        log::warn!("daily glow words deferred");
    }
}

pub(crate) fn validate_rebuild(context: &ThinkContext) -> Result<(), String> {
    context.rebuild_admission_checkpoint()
}

/// The execution observed a successful forced phase; retain its real uses and
/// publication identities so an unrelated old-current phase cannot stand in for it.
pub(crate) fn rebuild_segment_receipts(
    context: &ThinkContext,
    prior: Option<&BTreeSet<String>>,
) -> Result<String, String> {
    context.checkpoint()?;
    let mut activity_proof = BTreeMap::new();
    if let Some(lease) = &context.rebuild {
        let intent = solstone_core_system::work_intent::read(&context.journal)?
            .remove(&lease.day)
            .ok_or("requested day disappeared")?;
        let progress = intent.rebuild.ok_or("requested day lost its provenance")?;
        for day in progress.activity_days {
            activity_proof.insert(
                day.clone(),
                crate::activity_work::rebuild_receipts(context, &day)?,
            );
        }
    } else {
        activity_proof.insert(
            context.day.clone(),
            crate::activity_work::rebuild_receipts(context, &context.day)?,
        );
    }
    if !solstone_core_system_health::day_segments_ready_typed(&context.journal, &context.day)
        .map_err(|error| error.render(context.locale()))?
    {
        return Err("segment publication is not current".into());
    }
    let progress = read_segment_progress(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .map_err(|e| e.to_string())?;
    if progress.malformed_line_count != 0 {
        return Err("unreadable segment receipts".into());
    }
    let mut proof = Vec::new();
    let (_, _, targets) = scan_day(
        &FilesystemSegmentSource,
        &context.journal,
        &context.day,
        Timestamp::now(),
    )
    .map_err(|e| e.to_string())?;
    for target in targets {
        if target.stream == "mcp.agent"
            || !solstone_core_system_health::segment_requires_processing(&target.clone().into())
        {
            continue;
        }
        let p = solstone_core_system_health::lookup_segment_progress(
            &progress.value,
            &target.stream,
            &target.key,
        )
        .ok_or("missing segment receipt")?;
        if !p.capped_by_skip.is_empty() || !p.dispatched.is_subset(&p.completed) {
            return Err("segment work has an unresolved disposition".into());
        }
        let segment = solstone_core_system_health::find_segment_dir(
            &context.journal,
            &context.day,
            &target.key,
            Some(&target.stream),
        )
        .ok_or("requested segment disappeared")?;
        let mut outputs = BTreeMap::new();
        rebuild_saved_outputs(&context.journal, &segment, &mut outputs)?;
        let mut uses = BTreeMap::new();
        for name in p
            .dispatched
            .iter()
            .filter(|name| name.as_str() != "facet_routing")
        {
            let id = p
                .completed_uses
                .get(name)
                .ok_or("segment completion lacks a use identity")?;
            if prior.is_some_and(|old| old.contains(id)) {
                return Err("forced segment target retained an earlier use".into());
            }
            let events =
                solstone_core_cortex_client::read_completed_use_events(&context.journal, name, id)
                    .map_err(|e| e.to_string())?;
            let written = events.last().is_some_and(|event| {
                event["event"] == "finish"
                    && event.get("skip_reason").is_none()
                    && event.get("output").is_some()
            });
            if !written
                && !rebuild_conditional_receipt(
                    context,
                    &target.stream,
                    &target.key,
                    &segment,
                    name,
                    id,
                    &events,
                    &outputs,
                )?
            {
                return Err("segment use has no accepted terminal outcome".into());
            }
            uses.insert(
                name,
                format!(
                    "{:x}",
                    Sha256::digest(serde_json::to_vec(&events).map_err(|e| e.to_string())?)
                ),
            );
        }
        let publication = segment
            .strip_prefix(&context.journal)
            .map_err(|e| e.to_string())?
            .join("talents")
            .join("publication.json");
        if !outputs.contains_key(
            publication
                .to_str()
                .ok_or("publication path is not UTF-8")?,
        ) {
            return Err("segment publication receipt disappeared".into());
        }
        proof.push(
            serde_json::json!({"stream":target.stream,"segment":target.key,
            "progress":format!("{p:?}"),"uses":uses,"outputs":outputs}),
        );
    }
    context.checkpoint()?;
    Ok(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(proof, activity_proof)).map_err(|e| e.to_string())?)
    ))
}

#[allow(clippy::too_many_arguments)]
fn rebuild_conditional_receipt(
    context: &ThinkContext,
    stream: &str,
    key: &str,
    segment: &std::path::Path,
    name: &str,
    id: &str,
    events: &[Value],
    outputs: &BTreeMap<String, String>,
) -> Result<bool, String> {
    // No-output must not certify a prior saved artifact as this use's result.
    // Keep those bytes intact for their existing owner to reconcile.
    let Some(request) = events.first().and_then(Value::as_object) else {
        return Ok(false);
    };
    let relative = segment
        .strip_prefix(&context.journal)
        .map_err(|e| e.to_string())?
        .join("talents");
    for path in outputs.keys() {
        let path = std::path::Path::new(path);
        if path.parent() == Some(relative.as_path())
            && path
                .file_name()
                .and_then(|v| v.to_str())
                .is_some_and(|file| {
                    solstone_core_talent_runtime::conditional_segment::is_prior_output(
                        request, name, file,
                    )
                })
        {
            return Ok(false);
        }
    }
    let paths = solstone_core_talent_runtime::prepare::RuntimePaths {
        talent_root: context.talent_root.clone(),
        apps_root: context.apps_root.clone(),
        templates_dir: context
            .talent_root
            .parent()
            .ok_or("talent root has no package parent")?
            .join("think/templates"),
    };
    solstone_core_talent_runtime::conditional_segment::receipt_is_applicable(
        events,
        id,
        name,
        &context.day,
        stream,
        key,
        &paths,
        &solstone_core_talent_runtime::ExecutionContext {
            journal: context.journal.clone(),
        },
    )
}

// Bind saved owner outputs even in the direct-under-day layout, whose legacy
// paths need not match the indexer's named-stream content patterns.
fn rebuild_saved_outputs(
    journal: &std::path::Path,
    segment: &std::path::Path,
    outputs: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let relative = segment
        .strip_prefix(journal)
        .map_err(|e| e.to_string())?
        .join("talents");
    let files = rebuild_files(journal, &relative)?.ok_or("saved outputs disappeared")?;
    for (path, bytes) in files {
        outputs.insert(
            path.to_str()
                .ok_or("saved output path is not UTF-8")?
                .into(),
            format!("{:x}", Sha256::digest(bytes)),
        );
    }
    Ok(())
}

#[cfg(test)]
type RebuildReadHook = Box<dyn FnMut(&std::path::Path, bool)>;
#[cfg(test)]
thread_local! {
    static REBUILD_READ_HOOK: std::cell::RefCell<Option<RebuildReadHook>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(test)]
fn rebuild_child_hook(path: &std::path::Path, after: bool) {
    REBUILD_READ_HOOK.with(|hook| {
        if let Some(callback) = hook.borrow_mut().as_mut() {
            callback(path, after);
        }
    });
}

/// Observe only the bounded recovery subtree through retained directory handles.
/// Absence is permitted for optional activity state; a changed inventory refuses.
pub(crate) fn rebuild_files(
    journal: &std::path::Path,
    relative: &std::path::Path,
) -> Result<Option<BTreeMap<std::path::PathBuf, Vec<u8>>>, String> {
    #[cfg(unix)]
    use solstone_core_journal_io::{
        FlatDirectory as Directory, list_flat_directory as list, open_flat_directory_bound as open,
        read_observed_file_bounded as read,
    };
    use solstone_core_journal_io::{JournalEntryKind, JournalRoot};
    #[cfg(windows)]
    use solstone_core_journal_io::{
        WindowsFlatDirectory as Directory, list_windows_flat_directory as list,
        open_windows_flat_directory_bound as open, read_windows_observed_file_bounded as read,
    };

    fn acquire(
        root: &JournalRoot,
        relative: &std::path::Path,
    ) -> Result<Option<Directory>, String> {
        root.revalidate().map_err(|e| e.to_string())?;
        let mut parent: Option<Directory> = None;
        let mut diagnostic = root.canonical_path().to_path_buf();
        for component in relative.components() {
            let std::path::Component::Normal(name) = component else {
                return Err("invalid saved-output directory".into());
            };
            let next = match &parent {
                Some(parent) => open(parent, name, &diagnostic),
                None => open(root, name, &diagnostic),
            }
            .map_err(|e| e.to_string())?;
            let Some(next) = next else {
                return Ok(None);
            };
            parent = Some(next);
            diagnostic.push(name);
        }
        if relative.as_os_str().is_empty() {
            return Err("saved-output directory is empty".into());
        }
        Ok(parent)
    }

    fn identity(directory: &Directory) -> solstone_core_journal_io::ObjectIdentity {
        #[cfg(unix)]
        {
            directory.identity()
        }
        #[cfg(windows)]
        {
            directory.object_identity()
        }
    }

    fn visit(
        root: &JournalRoot,
        directory: Directory,
        relative: &std::path::Path,
        depth: usize,
        entries_left: &mut usize,
        bytes_left: &mut usize,
        outputs: &mut BTreeMap<std::path::PathBuf, Vec<u8>>,
    ) -> Result<(), String> {
        if depth > 4 {
            return Err("saved outputs exceed recovery traversal depth".into());
        }
        let entries = list(&directory, *entries_left)
            .map_err(|e| e.to_string())?
            .ok_or("saved outputs exceed recovery entry budget")?;
        *entries_left -= entries.len();
        for entry in &entries {
            let path = relative.join(&entry.name);
            match entry.kind {
                JournalEntryKind::Directory => {
                    #[cfg(test)]
                    rebuild_child_hook(&path, false);
                    let child = open(
                        &directory,
                        &entry.name,
                        &root.canonical_path().join(relative),
                    )
                    .map_err(|e| e.to_string())?
                    .ok_or("saved-output directory disappeared")?;
                    if !child.matches_entry(entry) {
                        return Err(
                            "saved-output directory changed during recovery observation".into()
                        );
                    }
                    visit(
                        root,
                        child,
                        &path,
                        depth + 1,
                        entries_left,
                        bytes_left,
                        outputs,
                    )?;
                    #[cfg(test)]
                    rebuild_child_hook(&path, true);
                }
                JournalEntryKind::RegularFile => {
                    if !matches!(
                        path.extension().and_then(|e| e.to_str()),
                        Some("md" | "json" | "jsonl")
                    ) {
                        continue;
                    }
                    let observed =
                        read(&directory, &entry.name, (*bytes_left).min(4 * 1024 * 1024))
                            .map_err(|e| e.to_string())?
                            .ok_or("saved output disappeared")?;
                    if observed.entry != *entry {
                        return Err("saved output changed during recovery observation".into());
                    }
                    *bytes_left -= observed.bytes.len();
                    outputs.insert(path, observed.bytes);
                }
                _ => return Err("saved output contains a nonregular entry".into()),
            }
        }
        if list(&directory, 1024).map_err(|e| e.to_string())?.as_ref() != Some(&entries)
            || identity(&acquire(root, relative)?.ok_or("saved-output directory disappeared")?)
                != identity(&directory)
        {
            return Err("saved-output directory changed during recovery observation".into());
        }
        Ok(())
    }
    let root = JournalRoot::open(journal).map_err(|e| e.to_string())?;
    let Some(directory) = acquire(&root, relative)? else {
        root.revalidate().map_err(|e| e.to_string())?;
        return Ok(None);
    };
    let mut outputs = BTreeMap::new();
    visit(
        &root,
        directory,
        relative,
        0,
        &mut 1024,
        &mut (16 * 1024 * 1024),
        &mut outputs,
    )?;
    root.revalidate().map_err(|e| e.to_string())?;
    Ok(Some(outputs))
}

fn run_process_phase(
    runner: &dyn PhaseProcessRunner,
    phase: &'static str,
    command: Result<Vec<String>, String>,
    context: &ThinkContext,
    timeout: Duration,
) -> ModeResult {
    let command = match command {
        Ok(command) => command,
        Err(error) => return failed_phase(phase, error),
    };
    match runner.run(phase, command, &context.journal, &context.day, timeout) {
        PhaseProcessOutcome::Exited(0) => succeeded_phase(phase),
        PhaseProcessOutcome::Exited(code) => phase_failure(
            phase,
            context.failure(|locale| {
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.phase.exit",
                    [("code", &(code))],
                )
            }),
        ),
        PhaseProcessOutcome::TimedOut { cleanup_error } => {
            timed_out_phase(phase, cleanup_error.as_deref())
        }
        #[cfg(any(not(test), all(feature = "full-tests", unix)))]
        PhaseProcessOutcome::Failed(error) => failed_phase(phase, error),
    }
}

#[allow(clippy::too_many_arguments)] // Explicit lifecycle inputs keep the production/test seam narrow.
fn run_segment_repair_phase(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    refresh: bool,
    jobs: i64,
    segment_workers: usize,
    timeout: Option<Duration>,
    skip_talents: Vec<String>,
    no_activity_prompts: bool,
    force_all: bool,
) -> SegmentPhaseOutcome {
    // This is intentionally after Sense.  Segment-repair health only claims
    // blockers it saw when repair began; Sense's work belongs to the whole-day
    // progress snapshot captured by `run`.
    let pre_repair_blocked = match blocked_segments(context) {
        Ok(blocked) => blocked,
        Err(error) => {
            return SegmentPhaseOutcome {
                result: failed_phase("segment_repair_scan", error),
                blockers: None,
            };
        }
    };
    let repair_targets = match if force_all {
        all_segments(context)
    } else {
        Ok(pre_repair_blocked.clone())
    } {
        Ok(blocked) => blocked,
        Err(error) => {
            return SegmentPhaseOutcome {
                result: failed_phase("segment_repair_scan", error),
                blockers: None,
            };
        }
    };
    let repair_segments = repair_targets
        .iter()
        .map(|identity| (identity.segment.clone(), identity.stream.clone()))
        .collect::<Vec<_>>();
    let repair_attempted = !repair_segments.is_empty();
    if repair_attempted {
        record_segment_repair_attempt(&context.journal, &context.day, unix_seconds_f64());
    }
    let mut result = match segment::run_repair_batch_with_activity(
        context,
        log,
        repair_segments,
        refresh,
        jobs,
        segment_workers,
        timeout,
        skip_talents,
        no_activity_prompts,
        // Live thinking may already have thought a blocker since the scan.
        segment::CurrentSegment::Skip,
    ) {
        Ok(result) => result,
        Err(error) => failed_phase("segment_repair", error),
    };
    let post_repair_blocked = match blocked_segments(context) {
        Ok(blocked) => Some(blocked),
        Err(error) => {
            merge_mode_result(&mut result, failed_phase("segment_repair_scan", error));
            None
        }
    };
    if let Some(post_repair_blocked) = post_repair_blocked.as_ref() {
        let progress = blocker_progress(&pre_repair_blocked, post_repair_blocked);
        if repair_attempted {
            let (cleared, remaining) = progress;
            record_segment_repair_outcome(
                &context.journal,
                &context.day,
                SegmentRepairOutcome {
                    success: result.failed == 0 && remaining == 0,
                    timed_out: result.timed_out,
                    timeout_seconds: result
                        .timed_out
                        .then(|| timeout.map(|duration| duration.as_secs_f64()))
                        .flatten(),
                    ended_at: unix_seconds_f64(),
                    cleared: Some(cleared),
                    remaining: Some(remaining),
                },
            );
        }
    }
    SegmentPhaseOutcome {
        result,
        blockers: post_repair_blocked,
    }
}

/// Measure a phase against the exact blocker set it owned at admission.
fn blocker_progress(
    baseline: &BTreeSet<SegmentIdentity>,
    remaining: &BTreeSet<SegmentIdentity>,
) -> (usize, usize) {
    (baseline.difference(remaining).count(), remaining.len())
}

/// Whether the daily phase may run, decided by the day's readiness alone.
///
/// Daily thinking depends on the day's segments, so the post-repair readiness
/// scan is the dependency: a failure that leaves a segment unthought shows up
/// there as a blocker. A failure that leaves every segment ready (an activity
/// talent, a settle or replay follow-up) belongs to its own retry owner and is
/// not a dependency of the day's daily units -- the planner's `--daily-only`
/// path already decides the same way. The repair failure is still reported and
/// still withholds the day's completion marker.
///
/// `unsealed_rebuild` is the one exception: a fresh owner rebuild continues to
/// its daily targets only from a sealed segment phase, and the seal needs a
/// clean repair.
fn daily_dependency_skip(
    repair: &SegmentPhaseOutcome,
    unsealed_rebuild: bool,
) -> Option<&'static str> {
    match &repair.blockers {
        None => Some(SKIP_READINESS_UNAVAILABLE),
        Some(blockers) if !blockers.is_empty() => Some(SKIP_BLOCKED),
        Some(_) if unsealed_rebuild => Some(SKIP_SEGMENT_REPAIR_FAILED),
        Some(_) => None,
    }
}

fn skipped_phase(phase: &str, reason: &'static str) -> ModeResult {
    ModeResult {
        skipped: 1,
        skipped_names: vec![format!("{phase} ({reason})")],
        ..ModeResult::default()
    }
}

/// What the day's own phases did, separated from the run's overall result.
///
/// ⚠ Two counts, two different questions.  Collapsing them loses one of them:
/// a skipped phase blocks completion but explains nothing in `failed_names`,
/// and a corpus-scoped failure explains something but blocks nothing.
#[derive(Clone, Copy, Default)]
struct DayScopedOutcome {
    /// Day-scoped phases that did not finish -- failed **or** skipped.  This is
    /// the completion gate: a day cannot certify work it never attempted.
    /// Corpus-scoped outcomes are absent by construction, which is what keeps
    /// one damaged day elsewhere in the journal from withholding this marker.
    unfinished: usize,
    /// Day-scoped phases that failed.  This is the diagnostic guard: a failure
    /// has already named itself in `failed_names`, a skip has not.
    failed: usize,
}

/// The lifecycle's accumulated result, plus the half of it that is evidence
/// about this day.
struct PhaseOutcomes {
    /// Every phase's result, as reported by the run and its exit status.
    total: ModeResult,
    day_scoped: DayScopedOutcome,
}

fn run_required_phases(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    phases: &[(&str, PhaseScope)],
    phase_budget: impl Fn(&str) -> Option<PhaseBudget>,
    mut execute: impl FnMut(&str, &mut RunLogWriter) -> ModeResult,
    mut skip: impl FnMut(&str) -> Option<&'static str>,
) -> PhaseOutcomes {
    let mut total = ModeResult::default();
    let mut day_scoped = DayScopedOutcome::default();
    for (phase, scope) in phases {
        let started = Instant::now();
        log_phase_start(log, context, phase);
        let result = if let Some(reason) = skip(phase) {
            skipped_phase(phase, reason)
        } else {
            execute(phase, log)
        };
        log_phase_complete(
            log,
            context,
            phase,
            started.elapsed(),
            phase_budget(phase),
            &result,
        );
        if *scope == PhaseScope::Day {
            // Skips count toward `unfinished` too: a day cannot certify work it
            // never attempted, and `daily` is skipped whenever its prerequisites
            // did not clear.
            day_scoped.unfinished += result.failed + result.skipped;
            day_scoped.failed += result.failed;
        }
        merge_mode_result(&mut total, result);
    }
    PhaseOutcomes { total, day_scoped }
}

fn stream_generation(context: &ThinkContext) -> Result<u64, String> {
    match read_health_marker(&context.journal, &context.day, HealthMarkerKind::Stream).map_err(
        |error| {
            solstone_core_journal_io::cli_diagnostics::health_marker_detail(
                context.locale(),
                &error,
            )
        },
    )? {
        HealthMarkerState::Versioned { marker, .. } => Ok(marker.generation),
        HealthMarkerState::Absent | HealthMarkerState::LegacyEmpty { .. } => Ok(0),
        HealthMarkerState::MalformedNonEmpty { .. } => Err(solstone_core_cli_copy::render_for(
            context.locale(),
            "journal.cli.think.health.marker.stream",
            &[],
        )),
    }
}

fn force_all_repairs(args: &ThinkArgs) -> bool {
    args.refresh || args.from_scratch
}

fn blocked_segments(context: &ThinkContext) -> Result<BTreeSet<SegmentIdentity>, String> {
    Ok(blocked_segments_with_detail(context)?.into_keys().collect())
}

fn blocked_segments_with_detail(
    context: &ThinkContext,
) -> Result<BTreeMap<SegmentIdentity, String>, String> {
    let source = FilesystemSegmentSource;
    let (_, _, segments) = scan_day(&source, &context.journal, &context.day, Timestamp::now())
        .map_err(|error| error.render(context.locale()))?;
    let inputs = segments.into_iter().map(Into::into).collect::<Vec<_>>();
    let health = FilesystemHealthLogSource::new(&context.journal);
    let progress = read_segment_progress(&health, &context.day)
        .map_err(|error| error.render(context.locale()))?;
    Ok(blocked_segment_details(&inputs, &progress.value))
}

/// How many blocking segments an incomplete day names before counting the rest.
const NAMED_BLOCKERS: usize = 3;

/// Name the first few blocking segments with why each still blocks, as read now,
/// as a `: `-led suffix (empty when nothing blocks).
///
/// A blocker that no longer reads as blocked, or a day that cannot be read
/// again, is still named, just without a reason.
struct BlockerNames {
    names: Vec<String>,
    additional: usize,
}

impl BlockerNames {
    fn render(&self, locale: &str) -> String {
        if self.names.is_empty() {
            return String::new();
        }
        if self.additional == 0 {
            return format!(": {}", self.names.join(", "));
        }
        format!(
            ": {}",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.think.daily.blockers.more",
                [
                    ("names", &(self.names.join(", "))),
                    ("count", &(self.additional))
                ]
            )
        )
    }
}
fn describe_blockers(context: &ThinkContext, blockers: &BTreeSet<SegmentIdentity>) -> BlockerNames {
    if blockers.is_empty() {
        return BlockerNames {
            names: Vec::new(),
            additional: 0,
        };
    }
    let details = blocked_segments_with_detail(context).unwrap_or_default();
    let named = blockers
        .iter()
        .take(NAMED_BLOCKERS)
        .map(|identity| {
            let name = match &identity.stream {
                Some(stream) => format!("{stream}/{}", identity.segment),
                None => identity.segment.clone(),
            };
            match details.get(identity).filter(|detail| !detail.is_empty()) {
                Some(detail) => format!("{name} {detail}"),
                None => name,
            }
        })
        .collect::<Vec<_>>();
    BlockerNames {
        names: named,
        additional: blockers.len().saturating_sub(NAMED_BLOCKERS),
    }
}

fn all_segments(context: &ThinkContext) -> Result<BTreeSet<SegmentIdentity>, String> {
    let source = FilesystemSegmentSource;
    let (_, _, segments) = scan_day(&source, &context.journal, &context.day, Timestamp::now())
        .map_err(|error| error.render(context.locale()))?;
    Ok(segments
        .into_iter()
        .map(|segment| SegmentIdentity {
            stream: Some(segment.stream),
            segment: segment.key,
        })
        .collect())
}

fn refresh_daily_terminal_fold(
    context: &ThinkContext,
    result: &mut ModeResult,
) -> Result<(), String> {
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots_in(
        &context.journal,
        &context.day,
        &context.talent_root,
        &context.apps_root,
        context.locale(),
    )?;
    result.terminal_units.clear();
    result.capped_units.clear();
    for unit in coverage.units {
        let key = (unit.identity.name, unit.identity.facet);
        if !result.applicable_units.contains(&key) {
            continue;
        }
        if unit.state.is_current() {
            result.terminal_units.insert(key.clone());
        }
        if unit.state == solstone_core_system::daily_coverage::CoverageState::CurrentDegraded {
            let record = solstone_core_journal_io::load_daily_unit_record(
                &context.journal,
                &solstone_core_journal_io::DailyUnitIdentity::new(
                    &context.day,
                    &key.0,
                    key.1.clone(),
                ),
            )
            .map_err(|e| e.to_string())?;
            if record.is_some_and(|r| r.status == solstone_core_journal_io::DailyUnitStatus::Capped)
            {
                result.capped_units.insert(key);
            }
        }
    }
    Ok(())
}

fn succeeded_phase(phase: &str) -> ModeResult {
    ModeResult {
        success: 1,
        success_names: vec![phase.to_owned()],
        ..ModeResult::default()
    }
}

fn phase_failure(phase: &str, cause: crate::dispatch::RunFailure) -> ModeResult {
    ModeResult {
        failed: 1,
        failed_names: vec![cause.named(phase)],
        ..ModeResult::default()
    }
}

fn failed_phase(phase: &str, error: impl std::fmt::Display) -> ModeResult {
    ModeResult {
        failed: 1,
        failed_names: vec![format!("{phase} ({error})").into()],
        ..ModeResult::default()
    }
}

fn timed_out_phase(phase: &str, cleanup_error: Option<&str>) -> ModeResult {
    ModeResult {
        failed: 1,
        timed_out: true,
        failed_names: vec![
            cleanup_error
                .map_or_else(
                    || format!("{phase} (wall_clock_exceeded)"),
                    |error| format!("{phase} (wall_clock_exceeded; cleanup failed: {error})"),
                )
                .into(),
        ],
        ..ModeResult::default()
    }
}

#[allow(clippy::too_many_arguments)] // Completion folding keeps its admitted state and emit seam explicit.
fn maybe_finalize_completion(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    scope: CompletionScope,
    daily: &ModeResult,
    segment_blockers: &BTreeSet<SegmentIdentity>,
    progress: Option<(usize, usize)>,
    day_scoped: DayScopedOutcome,
    total: &mut ModeResult,
    emit: impl FnOnce(&std::path::Path, i64, Map<String, Value>) -> bool,
) -> bool {
    if scope.scoped_stream {
        log_completion_fold(log, context, false, true, daily, segment_blockers);
        return false;
    }
    // Corpus-scoped phase failures are deliberately absent from this gate: a
    // day whose own evidence was processed is complete even while a whole-
    // journal index or statistics scan is failing on some other day's bytes.
    let completion_candidate = day_scoped.unfinished == 0
        && daily.applicable_units.is_subset(&daily.terminal_units)
        && segment_blockers.is_empty();
    if let Some((cleared, remaining)) = progress {
        scope
            .attempt
            .clone()
            .record(&context.journal, &context.day, cleared, remaining);
    }
    if !completion_candidate {
        // ⚠ `failed`, not `unfinished`: a skipped phase blocks completion and
        // explains nothing, so the reason still has to be recorded.
        if day_scoped.failed == 0 {
            let nonterminal_daily = daily
                .applicable_units
                .difference(&daily.terminal_units)
                .count();
            let details = describe_blockers(context, segment_blockers);
            let source = {
                let details = details.render(solstone_core_cli_copy::ENGLISH);
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.think.daily.incomplete.record",
                    [
                        ("units", &(nonterminal_daily)),
                        ("blockers", &(segment_blockers.len())),
                        ("details", &(details)),
                    ],
                )
            };
            let terminal = context.terminal_locale.map(|locale| {
                let details = details.render(locale);
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.daily.incomplete",
                    &[
                        (
                            "units",
                            solstone_core_cli_copy::Value::Cardinal((nonterminal_daily) as i64),
                        ),
                        (
                            "blockers",
                            solstone_core_cli_copy::Value::Cardinal(
                                (segment_blockers.len()) as i64,
                            ),
                        ),
                        (
                            "details",
                            solstone_core_cli_copy::Value::String(&(details).to_string()),
                        ),
                    ],
                )
            });
            total.failed += 1;
            total
                .failed_names
                .push(crate::dispatch::RunFailure::projected(source, terminal));
        }
        log_completion_fold(log, context, false, false, daily, segment_blockers);
        return false;
    }
    let capped_units = match capped_unit_payload(context, daily) {
        Ok(units) => units,
        Err(error) => {
            merge_mode_result(total, failed_phase("daily_completion_input", error));
            log_completion_fold(log, context, false, false, daily, segment_blockers);
            return false;
        }
    };
    if let Err(error) = context.checkpoint() {
        merge_mode_result(total, failed_phase("daily_completion", error));
        log_completion_fold(log, context, false, false, daily, segment_blockers);
        return false;
    }
    match publish_daily_marker_if_current(
        &context.journal,
        &context.day,
        scope.observed_generation,
        &scope.observed_fingerprint,
        || {
            context.checkpoint()?;
            read_raw_input_fingerprint(&context.journal, &context.day)
                .map_err(|error| error.to_string())
        },
    ) {
        Ok(PublishOutcome::Published(generation)) => {
            log_completion_fold(log, context, true, false, daily, segment_blockers);
            let mut fields = Map::from_iter([
                ("day".to_owned(), Value::String(context.day.clone())),
                ("generation".to_owned(), Value::from(generation)),
                ("success".to_owned(), Value::from(daily.success)),
                ("failed".to_owned(), Value::from(daily.failed)),
            ]);
            if let Some((cleared, remaining)) = progress {
                fields.insert("cleared".to_owned(), Value::from(cleared));
                fields.insert("remaining".to_owned(), Value::from(remaining));
            }
            if !capped_units.is_empty() {
                fields.insert("capped_daily_units".to_owned(), Value::Array(capped_units));
            }
            let _ = emit(&context.journal, context.now_ms, fields);
            true
        }
        Ok(PublishOutcome::AlreadyCurrent(_)) => {
            log_completion_fold(log, context, false, false, daily, segment_blockers);
            true
        }
        Ok(PublishOutcome::Superseded(_)) => {
            log_completion_fold(log, context, false, false, daily, segment_blockers);
            false
        }
        Ok(PublishOutcome::InputChanged(_)) => {
            merge_mode_result(
                total,
                phase_failure(
                    "daily_input_changed",
                    crate::dispatch::RunFailure::message(
                        context.terminal_locale,
                        "journal.cli.think.daily.inputs.changed",
                    ),
                ),
            );
            log_completion_fold(log, context, false, false, daily, segment_blockers);
            false
        }
        Err(error) => {
            merge_mode_result(total, failed_phase("daily_marker", error));
            log_completion_fold(log, context, false, false, daily, segment_blockers);
            false
        }
    }
}

fn capped_unit_payload(context: &ThinkContext, daily: &ModeResult) -> Result<Vec<Value>, String> {
    if daily.capped_units.is_empty() {
        return Ok(Vec::new());
    }
    daily
        .capped_units
        .iter()
        .map(|(name, facet)| {
            let identity =
                solstone_core_journal_io::DailyUnitIdentity::new(&context.day, name, facet.clone());
            let record =
                solstone_core_journal_io::load_daily_unit_record(&context.journal, &identity)
                    .map_err(|e| e.to_string())?
                    .ok_or("capped daily record disappeared")?;
            Ok(
                serde_json::json!({"name": name, "facet": facet, "reason_code": record.reason_code,
            "count": record.failure_count, "evidence_revision": record.evidence_revision,
            "contract_digest": record.contract_digest}),
            )
        })
        .collect()
}

fn log_completion_fold(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    complete: bool,
    scoped_stream: bool,
    daily: &ModeResult,
    segment_blockers: &BTreeSet<SegmentIdentity>,
) {
    let capped_units = daily
        .capped_units
        .iter()
        .map(|(name, facet)| crate::dispatch::item_label(name, facet.as_deref()))
        .collect::<Vec<_>>();
    log.log(
        "daily.completion",
        context.now_ms,
        Map::from_iter([
            ("mode".to_owned(), Value::String("daily".to_owned())),
            ("day".to_owned(), Value::String(context.day.clone())),
            ("complete".to_owned(), Value::Bool(complete)),
            ("scoped_stream".to_owned(), Value::Bool(scoped_stream)),
            (
                "applicable_units".to_owned(),
                Value::from(daily.applicable_units.len()),
            ),
            (
                "terminal_units".to_owned(),
                Value::from(daily.terminal_units.len()),
            ),
            ("capped_units".to_owned(), Value::from(capped_units)),
            (
                "segment_blockers".to_owned(),
                Value::from(segment_blockers.len()),
            ),
        ]),
    );
}

fn log_phase_start(log: &mut RunLogWriter, context: &ThinkContext, phase: &str) {
    log.log(
        "phase.start",
        context.now_ms,
        Map::from_iter([
            ("mode".to_owned(), Value::String("daily".to_owned())),
            ("day".to_owned(), Value::String(context.day.clone())),
            ("phase".to_owned(), Value::String(phase.to_owned())),
        ]),
    );
}

fn skip_reason_code(result: &ModeResult) -> Option<&str> {
    result.skipped_names.first().and_then(|name| {
        name.rsplit_once(" (")
            .and_then(|(_, rest)| rest.strip_suffix(')'))
    })
}

fn log_phase_complete(
    log: &mut RunLogWriter,
    context: &ThinkContext,
    phase: &str,
    duration: Duration,
    budget: Option<PhaseBudget>,
    result: &ModeResult,
) {
    let skipped = result.skipped != 0;
    let success = result.failed == 0 && !result.timed_out && !skipped;
    let mut fields = Map::from_iter([
        ("mode".to_owned(), Value::String("daily".to_owned())),
        ("day".to_owned(), Value::String(context.day.clone())),
        ("phase".to_owned(), Value::String(phase.to_owned())),
        ("success".to_owned(), Value::Bool(success)),
        (
            "duration_ms".to_owned(),
            Value::from(u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)),
        ),
    ]);
    if skipped {
        fields.insert("skipped".to_owned(), Value::Bool(true));
    }
    if let Some(budget) = budget {
        fields.insert("bounded".to_owned(), Value::Bool(true));
        fields.insert(
            "timeout_seconds".to_owned(),
            Value::from(budget.timeout.as_secs_f64()),
        );
        fields.insert(
            "timeout_scope".to_owned(),
            Value::String(budget.scope.to_owned()),
        );
    } else {
        fields.insert("bounded".to_owned(), Value::Bool(false));
    }
    if result.timed_out {
        fields.insert(
            "reason_code".to_owned(),
            Value::String("wall_clock_exceeded".to_owned()),
        );
    } else if skipped {
        if let Some(reason) = skip_reason_code(result) {
            fields.insert("reason_code".to_owned(), Value::String(reason.to_owned()));
        }
    } else if result.failed != 0 {
        fields.insert("reason_code".to_owned(), Value::String("failed".to_owned()));
    }
    log.outcome(
        "phase.complete",
        context.now_ms,
        fields,
        &result.failed_names,
    );
}

fn unix_seconds_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, VecDeque};
    use std::fs;
    use std::io::{BufRead, BufReader, Seek, SeekFrom};
    use std::sync::Arc;
    use std::sync::Mutex;

    use solstone_core_cortex_client::{
        CortexRequest, UseCompletion, UseEndState, WaitForUsesReport,
    };
    use solstone_core_journal_io::{
        HealthMarkerKind, HealthMarkerState, JournalRoot, bump_stream_marker,
        operational_log::catalog_oplogs, read_health_marker,
    };
    use tempfile::tempdir;

    use super::*;

    const DAY: &str = "20260813";

    struct RecordingPhaseProcessRunner {
        outcomes: Mutex<VecDeque<PhaseProcessOutcome>>,
        calls: Mutex<Vec<(&'static str, Vec<String>)>>,
    }

    impl RecordingPhaseProcessRunner {
        fn new(outcomes: impl IntoIterator<Item = PhaseProcessOutcome>) -> Self {
            Self {
                outcomes: Mutex::new(outcomes.into_iter().collect()),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl PhaseProcessRunner for RecordingPhaseProcessRunner {
        fn run(
            &self,
            phase: &'static str,
            command: Vec<String>,
            _journal: &std::path::Path,
            _day: &str,
            _timeout: Duration,
        ) -> PhaseProcessOutcome {
            // The desktop runner spawns `command` as `solstone-core`; an argv it
            // cannot parse fails every daily run while this stub reports success.
            let argv = command[1..]
                .iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>();
            assert!(
                solstone_core_cli::evaluate_args(&argv).is_ok(),
                "{phase} spawns an argv solstone-core does not parse: {command:?}"
            );
            if phase == "indexer_inputs" {
                return PhaseProcessOutcome::Exited(0);
            }
            self.calls.lock().unwrap().push((phase, command));
            self.outcomes
                .lock()
                .unwrap()
                .pop_front()
                .expect("one injected outcome per phase process")
        }
    }

    struct TerminalCortex {
        end_state: UseEndState,
        dispatched: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl crate::context::CortexBoundary for TerminalCortex {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
        ) -> Result<String, crate::context::DispatchFailure> {
            self.dispatched
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(format!("use-{}", request.name))
        }

        fn dispatch_prepared(
            &self,
            runtime: &tokio::runtime::Runtime,
            request: &solstone_core_cortex_client::CortexRequest,
            _reserved: Option<&str>,
            prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, crate::context::DispatchFailure> {
            let use_id = self.dispatch(runtime, request)?;
            prepare(&use_id).map_err(|_| crate::context::DispatchFailure::Unavailable)?;
            Ok(use_id)
        }
        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            use_ids: &[String],
            _deadline: Option<Duration>,
        ) -> Result<WaitForUsesReport, String> {
            Ok(WaitForUsesReport {
                completed: use_ids
                    .iter()
                    .map(|use_id| {
                        (
                            use_id.clone(),
                            UseCompletion {
                                end_state: self.end_state,
                                finish_fields: Default::default(),
                            },
                        )
                    })
                    .collect(),
                timed_out: Vec::new(),
            })
        }
    }

    fn context(journal: &std::path::Path) -> ThinkContext {
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"openai","model":"test-model"}}}"#,
        )
        .unwrap();
        let day_dir = crate::day::create_day(journal, DAY).unwrap();
        let roots = tempdir().unwrap();
        let talent_root = roots.keep().join("talent");
        let apps_root = talent_root.parent().unwrap().join("apps");
        fs::create_dir_all(&talent_root).unwrap();
        fs::create_dir_all(&apps_root).unwrap();
        ThinkContext::new(journal, DAY.to_owned(), day_dir, 1_785_000_000_000)
            .unwrap()
            .with_talent_roots(talent_root, apps_root)
    }

    fn log(journal: &std::path::Path) -> RunLogWriter {
        RunLogWriter::open(journal, DAY, "daily")
    }

    fn health_log(journal: &std::path::Path) -> RunLogWriter {
        RunLogWriter::open(journal, DAY, "daily")
    }

    fn complete_daily() -> ModeResult {
        ModeResult::default()
    }

    fn completion_scope(journal: &std::path::Path, generation: u64) -> CompletionScope {
        CompletionScope {
            attempt: DailyProgress::observe(journal, DAY),
            scoped_stream: false,
            observed_generation: generation,
            observed_fingerprint: read_raw_input_fingerprint(journal, DAY).unwrap(),
        }
    }

    fn marker_generation(journal: &std::path::Path) -> Option<u64> {
        match read_health_marker(journal, DAY, HealthMarkerKind::Daily).unwrap() {
            HealthMarkerState::Versioned { marker, .. } => Some(marker.generation),
            _ => None,
        }
    }

    fn terminal_context(journal: &std::path::Path, end_state: UseEndState) -> ThinkContext {
        let context = context(journal);
        fs::write(
            context.talent_root.join("morning_briefing.md"),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"daily\", \"hook\": {\"pre\":\"morning_briefing\"}, \"priority\": 1, \"output\": \"md\"\n}\n",
        )
        .unwrap();
        context.with_boundary(Arc::new(TerminalCortex {
            end_state,
            dispatched: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        }))
    }

    fn blocker(key: &str) -> SegmentIdentity {
        SegmentIdentity {
            stream: Some("default".to_owned()),
            segment: key.to_owned(),
        }
    }

    #[test]
    fn repair_and_whole_day_progress_have_distinct_admission_baselines() {
        // `old` existed before Sense and Sense clears it. `new` is introduced
        // by Sense and repair clears it. The counts must be attributed to the
        // phase that actually owned the blocker at its admission point.
        let before_sense = BTreeSet::from([blocker("old")]);
        let before_repair = BTreeSet::from([blocker("new")]);
        let after_repair = BTreeSet::new();

        assert_eq!(blocker_progress(&before_sense, &after_repair), (1, 0));
        assert_eq!(blocker_progress(&before_repair, &after_repair), (1, 0));
        assert!(!before_repair.contains(&blocker("old")));
        assert!(before_repair.contains(&blocker("new")));
    }

    #[test]
    fn repair_progress_does_not_credit_a_blocker_sense_already_cleared() {
        let before_sense = BTreeSet::from([blocker("sense-cleared"), blocker("repair-cleared")]);
        let before_repair = BTreeSet::from([blocker("repair-cleared")]);
        let after_repair = BTreeSet::new();

        assert_eq!(blocker_progress(&before_sense, &after_repair), (2, 0));
        assert_eq!(blocker_progress(&before_repair, &after_repair), (1, 0));
    }

    #[test]
    fn phase_order_is_logged_for_an_empty_fixture_day() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let result = run(
            &context,
            &mut log,
            &ThinkArgs::default(),
            1,
            Some(Duration::from_secs(610)),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();
        assert_eq!(result.failed, 0);
        let rows = lifecycle_rows(journal.path(), "phase.start")
            .iter()
            .map(|row| row["phase"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                "sense_batch",
                "segment_repair",
                "daily",
                "indexer",
                "journal_stats"
            ]
        );
        let completions = lifecycle_rows(journal.path(), "phase.complete");
        assert_eq!(completions[0]["timeout_scope"], "aggregate");
        assert_eq!(completions[1]["timeout_scope"], "per_segment");
        assert_eq!(completions[2]["timeout_scope"], "per_priority_group");
        assert_eq!(completions[3]["timeout_scope"], "aggregate");
        assert_eq!(completions[4]["timeout_scope"], "aggregate");
    }

    #[test]
    fn cortex_finish_without_accepted_evidence_cannot_publish_daily_completion() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = terminal_context(journal.path(), UseEndState::Finish);
        let mut log = health_log(journal.path());

        let mut result = daily::run(&context, &mut log, None, false, 1).unwrap();
        refresh_daily_terminal_fold(&context, &mut result).unwrap();
        assert_eq!(result.success, 1, "Cortex finish remains execution history");
        assert!(
            result.terminal_units.is_empty(),
            "no committed analysis receipt exists"
        );
        let mut total = result.clone();
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &result,
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| panic!("unproven completion emitted"),
        );
        assert!(total.failed > 0);
        assert_eq!(marker_generation(journal.path()), None);
        let completed = solstone_core_system_health::read_completed_units(
            &FilesystemHealthLogSource::new(journal.path()),
            DAY,
        )
        .unwrap();
        assert_eq!(completed.malformed_line_count, 0);
        assert!(
            completed
                .value
                .contains(&solstone_core_system_health::CompletedUnit {
                    mode: "daily".to_owned(),
                    name: "morning_briefing".to_owned(),
                    facet: None,
                })
        );
    }

    #[test]
    fn newly_dispatched_daily_failure_is_durable_and_withholds_publication() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = terminal_context(journal.path(), UseEndState::Error);
        let mut log = health_log(journal.path());

        let result = run(
            &context,
            &mut log,
            &ThinkArgs::default(),
            1,
            Some(Duration::from_secs(610)),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        assert!(result.failed > 0);
        assert_eq!(marker_generation(journal.path()), None);
        let rows = lifecycle_rows(journal.path(), "talent.fail");
        assert!(rows.iter().any(|row| {
            row["event"] == "talent.fail"
                && row["mode"] == "daily"
                && row["name"] == "morning_briefing"
                && row["use_id"] == "use-morning_briefing"
                && row["state"] == "error"
        }));
    }

    #[test]
    fn malformed_daily_terminal_fold_withholds_publication() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = terminal_context(journal.path(), UseEndState::Finish);
        let identity =
            solstone_core_journal_io::DailyUnitIdentity::new(DAY, "morning_briefing", None);
        let malformed = solstone_core_journal_io::daily_unit_record_path(journal.path(), &identity);
        fs::create_dir_all(malformed.parent().unwrap()).unwrap();
        fs::write(malformed, b"{not json}\n").unwrap();
        let mut log = log(journal.path());

        let result = run(
            &context,
            &mut log,
            &ThinkArgs::default(),
            1,
            Some(Duration::from_secs(610)),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        assert!(result.failed > 0);
        assert_eq!(marker_generation(journal.path()), None);
    }

    #[test]
    fn successful_fold_publishes_observed_generation_and_emits_once() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let mut events = 0;
        let mut emitted = None;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            Some((2, 0)),
            DayScopedOutcome::default(),
            &mut total,
            |_, _, fields| {
                events += 1;
                emitted = Some(fields);
                true
            },
        );
        assert_eq!(marker_generation(journal.path()), Some(1));
        assert_eq!(events, 1);
        let completion = lifecycle_rows(journal.path(), "daily.completion")
            .into_iter()
            .next()
            .unwrap();
        assert_eq!(completion["complete"], true);
        let emitted = emitted.expect("completion payload");
        assert_eq!(emitted["day"], DAY);
        assert_eq!(emitted["generation"], 1);
        assert_eq!(emitted["success"], 0);
        assert_eq!(emitted["failed"], 0);
        assert_eq!(emitted["cleared"], 2);
        assert_eq!(emitted["remaining"], 0);
    }

    #[test]
    fn day_scoped_phase_failure_withholds_marker_and_event() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut total = failed_phase("daily", "failed");
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome {
                unfinished: 1,
                failed: 1,
            },
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );
        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(events, 0);
        assert_eq!(
            total.failed, 1,
            "existing phase failure is not double-counted"
        );
        assert_eq!(total.failed_names, ["daily (failed)"]);
    }

    /// A day certifies from its own evidence.  A whole-journal scan can fail on
    /// some other day's bytes, and when it does this day is still complete --
    /// the failure is still reported, it just no longer withholds the marker.
    #[test]
    fn corpus_scoped_phase_failure_reports_but_does_not_withhold_the_marker() {
        for phase in REQUIRED_PHASES
            .iter()
            .filter(|(_, scope)| *scope == PhaseScope::Corpus)
            .map(|(name, _)| *name)
        {
            let journal = tempdir().unwrap();
            bump_stream_marker(journal.path(), DAY).unwrap();
            let context = context(journal.path());
            let mut log = log(journal.path());
            let mut total = failed_phase(phase, "whole-journal scan failed");
            let mut events = 0;
            maybe_finalize_completion(
                &context,
                &mut log,
                completion_scope(journal.path(), 1),
                &complete_daily(),
                &BTreeSet::new(),
                None,
                DayScopedOutcome::default(),
                &mut total,
                |_, _, _| {
                    events += 1;
                    true
                },
            );
            assert_eq!(
                marker_generation(journal.path()),
                Some(1),
                "{phase} withheld the marker"
            );
            assert_eq!(events, 1, "{phase} suppressed the completion event");
            assert_eq!(
                total.failed, 1,
                "{phase} failure must still be reported by the run"
            );
        }
    }

    /// Pins which phases take the whole journal as input.  Moving a phase
    /// between these sets changes which days can complete, so it is a
    /// deliberate act, not an edit.
    #[test]
    fn phase_scopes_are_declared_as_expected() {
        assert_eq!(
            REQUIRED_PHASES,
            [
                ("sense_batch", PhaseScope::Day),
                ("segment_repair", PhaseScope::Day),
                ("daily", PhaseScope::Day),
                ("indexer", PhaseScope::Corpus),
                ("journal_stats", PhaseScope::Corpus),
            ]
        );
    }

    #[test]
    fn remaining_segment_blocker_withholds_marker_and_event() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let blockers = BTreeSet::from([SegmentIdentity {
            stream: Some("default".to_owned()),
            segment: "090000_300".to_owned(),
        }]);
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &blockers,
            Some((0, 1)),
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );
        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(events, 0);
        assert_eq!(total.failed, 1);
        assert!(total.failed_names[0].starts_with("daily_incomplete ("));
        assert!(total.failed_names[0].contains("default/090000_300"));
        assert_eq!(crate::mode_outcome(total).exit_code, 1);
    }

    #[test]
    fn daily_incomplete_names_blocking_segments_and_their_state() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut blockers = BTreeSet::new();
        for minute in 0..5 {
            let segment = format!("18{minute:02}00_300");
            let path = journal
                .path()
                .join("chronicle")
                .join(DAY)
                .join("import.chatgpt")
                .join(&segment);
            fs::create_dir_all(&path).unwrap();
            // A recording waiting on its transcript: the scan reads it as pending.
            fs::write(path.join("conversation_transcript.jsonl"), "{}\n").unwrap();
            fs::write(path.join("audio.flac"), "pending recording").unwrap();
            blockers.insert(SegmentIdentity {
                stream: Some("import.chatgpt".to_owned()),
                segment,
            });
        }
        let mut total = succeeded_phase("all");
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &blockers,
            Some((0, 5)),
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| panic!("blocked completion emitted"),
        );
        let detail = &total.failed_names[0];
        assert!(
            detail.contains("import.chatgpt/180000_300 audio=pending"),
            "{detail}"
        );
        assert!(detail.contains("import.chatgpt/180200_300"), "{detail}");
        // Bounded: only the first few are listed.
        assert_eq!(detail.matches("import.chatgpt/").count(), 3, "{detail}");
    }

    #[test]
    fn nonterminal_daily_unit_withholds_completion_and_returns_failure() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut daily = ModeResult::default();
        daily.applicable_units.insert(("pending".to_owned(), None));
        let mut total = succeeded_phase("all");
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &daily,
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );

        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(events, 0);
        assert_eq!(total.failed, 1);
        assert!(total.failed_names[0].starts_with("daily_incomplete ("));
        assert_eq!(crate::mode_outcome(total).exit_code, 1);
    }

    #[test]
    fn scoped_stream_suppresses_marker_publication_and_event() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            CompletionScope {
                attempt: DailyProgress::observe(journal.path(), DAY),
                scoped_stream: true,
                observed_generation: 1,
                observed_fingerprint: read_raw_input_fingerprint(journal.path(), DAY).unwrap(),
            },
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );
        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(events, 0);
    }

    #[test]
    fn scoped_stream_default_lifecycle_never_publishes_daily_marker() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let args = ThinkArgs {
            stream: Some("default".to_owned()),
            ..ThinkArgs::default()
        };
        let result = run(
            &context,
            &mut log,
            &args,
            1,
            Some(Duration::from_secs(610)),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();
        assert_eq!(result.failed, 0);
        assert_eq!(marker_generation(journal.path()), None);
    }

    #[test]
    fn already_current_marker_does_not_republish_or_reemit() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut first = succeeded_phase("all");
        let mut first_events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut first,
            |_, _, _| {
                first_events += 1;
                true
            },
        );
        let mut second = succeeded_phase("all");
        let mut second_events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut second,
            |_, _, _| {
                second_events += 1;
                true
            },
        );
        assert_eq!(marker_generation(journal.path()), Some(1));
        assert_eq!(first_events, 1);
        assert_eq!(second_events, 0);
    }

    #[test]
    fn changed_raw_input_advances_dirty_generation_and_withholds_publication() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let scope = completion_scope(journal.path(), 1);
        let segment = journal.path().join("chronicle").join(DAY).join("090000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("audio.json"), b"late raw input").unwrap();
        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let mut events = 0;

        maybe_finalize_completion(
            &context,
            &mut log,
            scope,
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );

        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(events, 0);
        assert_eq!(total.failed, 1);
        let completion = lifecycle_rows(journal.path(), "daily.completion")
            .into_iter()
            .next()
            .unwrap();
        assert_eq!(completion["complete"], false);
        assert!(matches!(
            read_health_marker(journal.path(), DAY, HealthMarkerKind::Stream).unwrap(),
            HealthMarkerState::Versioned {
                marker: solstone_core_journal_io::HealthMarker { generation: 2, .. },
                ..
            }
        ));
    }

    #[test]
    fn raw_mutation_before_admission_invalidates_an_old_same_generation_daily_marker() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let segment = journal.path().join("chronicle").join(DAY).join("090000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("audio.json"), b"before").unwrap();
        assert_eq!(bump_stream_marker(journal.path(), DAY).unwrap(), 1);
        let old_fingerprint = read_raw_input_fingerprint(journal.path(), DAY).unwrap();
        assert_eq!(
            publish_daily_marker_if_current(journal.path(), DAY, 1, &old_fingerprint, || Ok(
                old_fingerprint.clone()
            ),)
            .unwrap(),
            PublishOutcome::Published(1)
        );

        // Model a dirty writer crash after durable raw mutation but before its
        // required stream-generation bump. Admission sees the new raw bytes at
        // the old generation, while daily.updated still proves only the old
        // fingerprint.
        fs::write(segment.join("audio.json"), b"after").unwrap();
        let scope = completion_scope(journal.path(), 1);
        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            scope,
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );

        assert_eq!(events, 0);
        assert_eq!(total.failed, 1);
        assert!(matches!(
            read_health_marker(journal.path(), DAY, HealthMarkerKind::Stream).unwrap(),
            HealthMarkerState::Versioned {
                marker: solstone_core_journal_io::HealthMarker { generation: 2, .. },
                ..
            }
        ));
        assert_eq!(
            solstone_core_journal_io::day_marker_pair_status(journal.path(), DAY).unwrap(),
            solstone_core_journal_io::DayMarkerPairStatus::Dirty
        );
    }

    #[test]
    fn sense_media_projection_does_not_withhold_same_generation_completion() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let segment = journal.path().join("chronicle").join(DAY).join("090000_60");
        fs::create_dir_all(&segment).unwrap();
        let raw = b"raw audio bytes";
        fs::write(segment.join("audio.wav"), raw).unwrap();
        assert_eq!(bump_stream_marker(journal.path(), DAY).unwrap(), 1);
        let scope = completion_scope(journal.path(), 1);

        fs::write(
            segment.join("audio.jsonl"),
            format!(
                "{{\"raw\":\"audio.wav\",\"_solstone_processing\":{{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":{}}}}}\n{{\"start\":\"09:00:00\",\"text\":\"derived\"}}\n",
                raw.len()
            ),
        )
        .unwrap();

        let mut log = log(journal.path());
        let mut total = succeeded_phase("all");
        let mut events = 0;
        maybe_finalize_completion(
            &context,
            &mut log,
            scope,
            &complete_daily(),
            &BTreeSet::new(),
            None,
            DayScopedOutcome::default(),
            &mut total,
            |_, _, _| {
                events += 1;
                true
            },
        );

        assert_eq!(marker_generation(journal.path()), Some(1));
        assert_eq!(events, 1);
        assert_eq!(total.failed, 0);
    }

    fn lifecycle_rows(journal: &std::path::Path, event: &str) -> Vec<Value> {
        let day = solstone_core_time::parse_day(DAY).unwrap();
        catalog_oplogs(JournalRoot::open(journal).unwrap(), &[day])
            .unwrap()
            .into_catalogued_entries()
            .into_iter()
            .filter(|(entry, _)| {
                entry.name().source().display_slug() == "think"
                    && entry.name().run().display_slug() == "daily"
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
            .filter(|row| row["event"] == event)
            .collect()
    }

    fn policy_run(
        context: &ThinkContext,
        log: &mut RunLogWriter,
        repair: SegmentPhaseOutcome,
        mut execute: impl FnMut(&str) -> ModeResult,
    ) -> (ModeResult, DayScopedOutcome, Vec<String>) {
        let repair = std::cell::RefCell::new(repair);
        let invoked = std::cell::RefCell::new(Vec::new());
        let total = run_required_phases(
            log,
            context,
            &REQUIRED_PHASES,
            |_| None,
            |phase, _| {
                invoked.borrow_mut().push(phase.to_owned());
                if phase == "segment_repair" {
                    return repair.borrow().result.clone();
                }
                execute(phase)
            },
            |phase| {
                if phase == "daily" {
                    daily_dependency_skip(&repair.borrow(), false)
                } else {
                    None
                }
            },
        );
        (total.total, total.day_scoped, invoked.into_inner())
    }

    fn succeeded_repair() -> SegmentPhaseOutcome {
        SegmentPhaseOutcome {
            result: succeeded_phase("segment_repair"),
            blockers: Some(BTreeSet::new()),
        }
    }

    fn blocked_repair() -> SegmentPhaseOutcome {
        SegmentPhaseOutcome {
            result: succeeded_phase("segment_repair"),
            blockers: Some(BTreeSet::from([blocker("090000_300")])),
        }
    }

    fn failed_repair(timed_out: bool) -> SegmentPhaseOutcome {
        SegmentPhaseOutcome {
            result: if timed_out {
                timed_out_phase("segment_repair", None)
            } else {
                failed_phase("segment_repair", "injected")
            },
            blockers: Some(BTreeSet::new()),
        }
    }

    fn unread_repair(detail: &str) -> SegmentPhaseOutcome {
        SegmentPhaseOutcome {
            result: failed_phase("segment_repair_scan", detail),
            blockers: None,
        }
    }

    #[test]
    fn daily_dependency_skip_reasons_are_stable() {
        for unsealed_rebuild in [false, true] {
            assert_eq!(
                daily_dependency_skip(&blocked_repair(), unsealed_rebuild),
                Some(SKIP_BLOCKED)
            );
            for detail in ["missing", "malformed", "unreadable"] {
                assert_eq!(
                    daily_dependency_skip(&unread_repair(detail), unsealed_rebuild),
                    Some(SKIP_READINESS_UNAVAILABLE)
                );
            }
        }
        assert_eq!(daily_dependency_skip(&succeeded_repair(), false), None);
        // A failure that leaves every segment ready does not hold the day's
        // daily units; it holds only an owner rebuild's unsealed continuation.
        for timed_out in [false, true] {
            assert_eq!(
                daily_dependency_skip(&failed_repair(timed_out), false),
                None
            );
            assert_eq!(
                daily_dependency_skip(&failed_repair(timed_out), true),
                Some(SKIP_SEGMENT_REPAIR_FAILED)
            );
        }
    }

    #[test]
    fn all_green_zero_blockers_runs_every_phase_in_order() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut daily_calls = 0;
        let (total, _total_day_scoped, invoked) =
            policy_run(&context, &mut log, succeeded_repair(), |phase| {
                if phase == "daily" {
                    daily_calls += 1;
                }
                succeeded_phase(phase)
            });
        assert_eq!(invoked, REQUIRED_PHASES.map(|(name, _)| name.to_owned()));
        assert_eq!(daily_calls, 1);
        assert_eq!(total.failed, 0);
        assert_eq!(total.skipped, 0);
        assert_eq!(
            total.success_names,
            [
                "sense_batch",
                "segment_repair",
                "daily",
                "indexer",
                "journal_stats"
            ]
        );
        let starts = lifecycle_rows(journal.path(), "phase.start");
        let completions = lifecycle_rows(journal.path(), "phase.complete");
        assert_eq!(starts.len(), 5);
        assert_eq!(completions.len(), 5);
        assert!(completions.iter().all(|row| row["success"] == true));
        assert!(completions.iter().all(|row| row.get("skipped").is_none()));
    }

    #[test]
    fn sense_failure_or_timeout_still_runs_repair_and_skips_daily_when_blocked() {
        for sense in [
            failed_phase("sense_batch", "injected"),
            timed_out_phase("sense_batch", None),
        ] {
            let journal = tempdir().unwrap();
            bump_stream_marker(journal.path(), DAY).unwrap();
            let context = context(journal.path());
            let mut log = log(journal.path());
            let mut daily_calls = 0;
            let sense_result = sense.clone();
            let (mut total, _total_day_scoped, invoked) =
                policy_run(&context, &mut log, blocked_repair(), |phase| {
                    if phase == "daily" {
                        daily_calls += 1;
                    }
                    if phase == "sense_batch" {
                        return sense_result.clone();
                    }
                    succeeded_phase(phase)
                });
            assert_eq!(
                invoked,
                ["sense_batch", "segment_repair", "indexer", "journal_stats"]
            );
            assert_eq!(daily_calls, 0);
            assert_eq!(total.skipped_names, ["daily (blocked)"]);
            assert!(total.failed > 0);
            assert!(!total.success_names.iter().any(|name| name == "daily"));
            maybe_finalize_completion(
                &context,
                &mut log,
                completion_scope(journal.path(), 1),
                &complete_daily(),
                &BTreeSet::from([blocker("090000_300")]),
                Some((0, 1)),
                DayScopedOutcome::default(),
                &mut total,
                |_, _, _| true,
            );
            assert_eq!(marker_generation(journal.path()), None);
        }
    }

    #[test]
    fn sense_failure_with_clear_blockers_still_runs_daily_once() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let mut daily_calls = 0;
        let (mut total, total_day_scoped, invoked) =
            policy_run(&context, &mut log, succeeded_repair(), |phase| {
                if phase == "daily" {
                    daily_calls += 1;
                }
                if phase == "sense_batch" {
                    return failed_phase("sense_batch", "injected");
                }
                succeeded_phase(phase)
            });
        assert_eq!(invoked, REQUIRED_PHASES.map(|(name, _)| name.to_owned()));
        assert_eq!(daily_calls, 1);
        assert_eq!(total.failed, 1);
        assert_eq!(total.failed_names, ["sense_batch (injected)"]);
        assert_eq!(total.skipped, 0);
        maybe_finalize_completion(
            &context,
            &mut log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            Some((0, 0)),
            total_day_scoped,
            &mut total,
            |_, _, _| true,
        );
        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(total.failed, 1);
    }

    #[test]
    fn remaining_blockers_skip_daily_and_zero_blocker_twin_runs_daily() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let blocked_context = context(journal.path());
        let mut blocked_log = log(journal.path());
        let mut daily_calls = 0;
        let (mut blocked_total, blocked_total_day_scoped, blocked_invoked) = policy_run(
            &blocked_context,
            &mut blocked_log,
            blocked_repair(),
            |phase| {
                if phase == "daily" {
                    daily_calls += 1;
                }
                succeeded_phase(phase)
            },
        );
        assert_eq!(
            blocked_invoked,
            ["sense_batch", "segment_repair", "indexer", "journal_stats"]
        );
        assert_eq!(daily_calls, 0);
        assert_eq!(blocked_total.skipped_names, ["daily (blocked)"]);
        maybe_finalize_completion(
            &blocked_context,
            &mut blocked_log,
            completion_scope(journal.path(), 1),
            &complete_daily(),
            &BTreeSet::from([blocker("090000_300")]),
            Some((0, 1)),
            blocked_total_day_scoped,
            &mut blocked_total,
            |_, _, _| true,
        );
        assert_eq!(marker_generation(journal.path()), None);
        assert_eq!(blocked_total.failed, 1);

        let clear_journal = tempdir().unwrap();
        bump_stream_marker(clear_journal.path(), DAY).unwrap();
        let clear_context = context(clear_journal.path());
        let mut clear_log = log(clear_journal.path());
        daily_calls = 0;
        let (mut clear_total, clear_total_day_scoped, clear_invoked) = policy_run(
            &clear_context,
            &mut clear_log,
            succeeded_repair(),
            |phase| {
                if phase == "daily" {
                    daily_calls += 1;
                }
                succeeded_phase(phase)
            },
        );
        assert_eq!(
            clear_invoked,
            REQUIRED_PHASES.map(|(name, _)| name.to_owned())
        );
        assert_eq!(daily_calls, 1);
        maybe_finalize_completion(
            &clear_context,
            &mut clear_log,
            completion_scope(clear_journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            Some((1, 0)),
            clear_total_day_scoped,
            &mut clear_total,
            |_, _, _| true,
        );
        assert_eq!(marker_generation(clear_journal.path()), Some(1));
        assert_eq!(clear_total.failed, 0);
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn skipped_daily_and_rebuild_do_not_tend_glow_words_until_unblocked_completion() {
        use solstone_core_generate::{GenerateRequest, GenerateResponse, GeneratedResponse};
        use solstone_core_talent_runtime::glow_words::store::{
            WordsState, current_path, state_path,
        };
        use std::sync::atomic::{AtomicUsize, Ordering};

        let setup_day = |root: &std::path::Path| {
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("config/journal.json"),
                r#"{"providers":{"active":{"provider":"openai","model":"test-model"}},"identity":{"name":"Samantha Lee","timezone":"America/Denver"}}"#,
            )
            .unwrap();
            let facet = root.join("facets/personal");
            fs::create_dir_all(facet.join("experiences")).unwrap();
            fs::write(facet.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
            let exp = serde_json::json!({
                "id": "exp_day",
                "primary_facet": "personal",
                "anchor_day": DAY,
                "started_at": "2026-08-13T10:00:00-06:00",
                "ended_at": "2026-08-13T11:00:00-06:00",
                "title": "Morning coffee",
                "summary": "Shared cedar coffee with Maya."
            });
            fs::write(
                facet.join(format!("experiences/{DAY}.jsonl")),
                format!("{exp}\n"),
            )
            .unwrap();
        };

        let calls = Arc::new(AtomicUsize::new(0));
        let calls_ref = Arc::clone(&calls);
        let _guard =
            crate::glow_words::install_test_executor(Arc::new(move |_: &GenerateRequest| {
                calls_ref.fetch_add(1, Ordering::SeqCst);
                Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                    id: None,
                    text: serde_json::json!({
                        "words": [{"word": "maya", "importance": "high", "kind": "person"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                    model: "test-model".to_owned(),
                    usage: serde_json::json!({}),
                    finish_reason: "stop".to_owned(),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: Vec::new(),
                })))
            }));

        let next_day_ms: i64 = "2026-08-14T15:00:00Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_millisecond();

        // 1. Blocked daily (daily skipped with SKIP_BLOCKED, daily_result.failed == 0, day_scoped.unfinished > 0):
        //    0 glow_words calls, words-state.json untouched.
        let blocked_journal = tempdir().unwrap();
        let blocked_context =
            context(blocked_journal.path()).with_event_clock(Arc::new(move || next_day_ms));
        setup_day(blocked_journal.path());
        bump_stream_marker(blocked_journal.path(), DAY).unwrap();
        let mut blocked_log = log(blocked_journal.path());
        let (mut blocked_total, blocked_day_scoped, _) = policy_run(
            &blocked_context,
            &mut blocked_log,
            blocked_repair(),
            succeeded_phase,
        );
        let blocked_completed = maybe_finalize_completion(
            &blocked_context,
            &mut blocked_log,
            completion_scope(blocked_journal.path(), 1),
            &complete_daily(),
            &BTreeSet::from([blocker("090000_300")]),
            Some((0, 1)),
            blocked_day_scoped,
            &mut blocked_total,
            |_, _, _| true,
        );
        assert!(!blocked_completed);
        maybe_refresh_glow_words_after_daily(&blocked_context, blocked_completed);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!state_path(blocked_journal.path()).exists());

        // 2. Rebuild run even when day completes: 0 glow_words calls, words-state.json untouched.
        let rebuild_journal = tempdir().unwrap();
        let mut rebuild_context =
            context(rebuild_journal.path()).with_event_clock(Arc::new(move || next_day_ms));
        setup_day(rebuild_journal.path());
        bump_stream_marker(rebuild_journal.path(), DAY).unwrap();
        let request =
            solstone_core_system::work_intent::register(rebuild_journal.path(), DAY, true).unwrap();
        let root_id = JournalRoot::open(rebuild_journal.path()).unwrap();
        let lease = solstone_core_system::work_intent::begin_rebuild(
            rebuild_journal.path(),
            DAY,
            &request.id,
            &root_id.identity().observation_id(),
        )
        .unwrap();
        rebuild_context.rebuild = Some(Arc::new(lease));
        maybe_refresh_glow_words_after_daily(&rebuild_context, true);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!state_path(rebuild_journal.path()).exists());

        // 3. Unblocked completion on yesterday: uses event_now_ms (even when
        //    startup `context.now_ms` is earlier), tends glow_words once, and
        //    updates words-state.json.
        let clear_journal = tempdir().unwrap();
        let clear_context =
            context(clear_journal.path()).with_event_clock(Arc::new(move || next_day_ms));
        setup_day(clear_journal.path());
        bump_stream_marker(clear_journal.path(), DAY).unwrap();
        let mut clear_log = log(clear_journal.path());
        let (mut clear_total, clear_day_scoped, _) = policy_run(
            &clear_context,
            &mut clear_log,
            succeeded_repair(),
            succeeded_phase,
        );
        let clear_completed = maybe_finalize_completion(
            &clear_context,
            &mut clear_log,
            completion_scope(clear_journal.path(), 1),
            &complete_daily(),
            &BTreeSet::new(),
            Some((1, 0)),
            clear_day_scoped,
            &mut clear_total,
            |_, _, _| true,
        );
        assert!(clear_completed);
        maybe_refresh_glow_words_after_daily(&clear_context, clear_completed);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let state: WordsState =
            serde_json::from_slice(&fs::read(state_path(clear_journal.path())).unwrap()).unwrap();
        assert_eq!(state.last_tended_day.as_deref(), Some(DAY));
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(clear_journal.path())).unwrap()).unwrap();
        assert_eq!(words, vec!["maya"]);
    }

    #[test]
    fn unread_post_repair_readiness_skips_daily_for_each_fixture_shape() {
        for detail in ["missing", "malformed", "unreadable"] {
            let journal = tempdir().unwrap();
            bump_stream_marker(journal.path(), DAY).unwrap();
            let context = context(journal.path());
            let mut log = log(journal.path());
            let mut daily_calls = 0;
            let (mut total, total_day_scoped, invoked) =
                policy_run(&context, &mut log, unread_repair(detail), |phase| {
                    if phase == "daily" {
                        daily_calls += 1;
                    }
                    succeeded_phase(phase)
                });
            assert_eq!(
                invoked,
                ["sense_batch", "segment_repair", "indexer", "journal_stats"],
                "{detail}"
            );
            assert_eq!(daily_calls, 0, "{detail}");
            assert_eq!(
                total.skipped_names,
                ["daily (readiness_unavailable)"],
                "{detail}"
            );
            assert_eq!(total.failed, 1, "{detail}");
            assert_eq!(
                total.failed_names,
                [format!("segment_repair_scan ({detail})")],
                "{detail}"
            );
            maybe_finalize_completion(
                &context,
                &mut log,
                completion_scope(journal.path(), 1),
                &complete_daily(),
                &BTreeSet::new(),
                None,
                total_day_scoped,
                &mut total,
                |_, _, _| true,
            );
            assert_eq!(marker_generation(journal.path()), None, "{detail}");
            assert_eq!(total.failed, 1, "{detail}");
        }
    }

    #[test]
    fn later_maintenance_phases_run_after_every_upstream_failure() {
        let cases: [(&str, SegmentPhaseOutcome, ModeResult); 4] = [
            (
                "repair-failed",
                failed_repair(false),
                succeeded_phase("sense_batch"),
            ),
            (
                "repair-timeout",
                failed_repair(true),
                succeeded_phase("sense_batch"),
            ),
            (
                "daily-failed",
                succeeded_repair(),
                failed_phase("daily", "injected"),
            ),
            (
                "daily-timeout",
                succeeded_repair(),
                timed_out_phase("daily", None),
            ),
        ];
        for (label, repair, daily) in cases {
            let journal = tempdir().unwrap();
            let context = context(journal.path());
            let mut log = log(journal.path());
            let daily_result = daily.clone();
            let mut daily_calls = 0;
            let (total, _total_day_scoped, invoked) =
                policy_run(&context, &mut log, repair, |phase| {
                    if phase == "daily" {
                        daily_calls += 1;
                        return daily_result.clone();
                    }
                    succeeded_phase(phase)
                });
            assert!(
                invoked.ends_with(&["indexer".to_owned(), "journal_stats".to_owned()]),
                "{label}: {invoked:?}"
            );
            // Every case leaves the day's segments ready, so daily runs.
            assert_eq!(daily_calls, 1, "{label}");
            assert_eq!(total.failed, 1, "{label}");
            assert_eq!(
                total
                    .failed_names
                    .iter()
                    .filter(|name| name.source == total.failed_names[0].source)
                    .count(),
                1,
                "{label} retains each failure once"
            );
        }
    }

    #[test]
    fn daily_talents_wait_for_claims_and_admission_then_read_indexed_inputs() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        struct ReadyRunner {
            started: std::sync::mpsc::Sender<()>,
            dispatched: Arc<AtomicUsize>,
            key: String,
        }
        impl PhaseProcessRunner for ReadyRunner {
            fn run(
                &self,
                phase: &'static str,
                _command: Vec<String>,
                journal: &std::path::Path,
                _day: &str,
                _timeout: Duration,
            ) -> PhaseProcessOutcome {
                if phase != "indexer_inputs" {
                    return PhaseProcessOutcome::Exited(0);
                }
                assert_eq!(self.dispatched.load(Ordering::SeqCst), 0);
                self.started.send(()).unwrap();
                let report = solstone_core_indexer_store::todo::drain(
                    journal,
                    solstone_core_indexer_store::todo::DrainOptions {
                        force: true,
                        budget: Duration::from_secs(10),
                    },
                )
                .unwrap();
                assert!(!report.timed_out);
                assert_eq!(report.failed, 0);
                assert!(report.remaining.keys.is_empty());
                assert_eq!(self.dispatched.load(Ordering::SeqCst), 0);
                let reader = solstone_core_indexer_store::open_index_reader(journal).unwrap();
                let count: i64 = reader
                    .query_row(
                        "SELECT count(*) FROM chunks WHERE path=?1 AND chunks MATCH 'kestrel'",
                        [&self.key],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(count, 1);
                PhaseProcessOutcome::Exited(0)
            }
        }
        for active_claim in [false, true] {
            let journal = tempdir().unwrap();
            let dispatched = Arc::new(AtomicUsize::new(0));
            let context = terminal_context(journal.path(), UseEndState::Error).with_boundary(
                Arc::new(TerminalCortex {
                    end_state: UseEndState::Error,
                    dispatched: dispatched.clone(),
                }),
            );
            let key = format!("{DAY}/talents/input.md");
            let source = journal.path().join("chronicle").join(&key);
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            fs::write(&source, "kestrel planning input").unwrap();
            solstone_core_indexer_store::todo::enqueue_path(journal.path(), &source).unwrap();
            let claim = if active_claim {
                let entry = fs::read_dir(journal.path().join("indexer/todo"))
                    .unwrap()
                    .next()
                    .unwrap()
                    .unwrap()
                    .path();
                let claim = entry
                    .parent()
                    .unwrap()
                    .join("claimed")
                    .join(entry.file_name().unwrap());
                fs::create_dir_all(claim.parent().unwrap()).unwrap();
                fs::rename(entry, &claim).unwrap();
                Some(claim)
            } else {
                None
            };
            let held = solstone_core_journal_io::hold_lock(
                if active_claim {
                    journal.path().join("indexer/drain")
                } else {
                    solstone_core_indexer_store::db::db_path(journal.path())
                },
                Default::default(),
            )
            .unwrap();
            let (sent, received) = std::sync::mpsc::channel();
            let watched = dispatched.clone();
            let root = journal.path().to_owned();
            let holder = std::thread::spawn(move || {
                received.recv_timeout(Duration::from_secs(5)).unwrap();
                std::thread::sleep(Duration::from_millis(100));
                assert_eq!(
                    watched.load(Ordering::SeqCst),
                    0,
                    "daily talents started while inputs were held"
                );
                if let Some(claim) = claim {
                    solstone_core_indexer_store::scan::rescan_file(&root, &source).unwrap();
                    fs::remove_file(claim).unwrap();
                }
                drop(held);
            });
            let runner = ReadyRunner {
                started: sent,
                dispatched: dispatched.clone(),
                key,
            };
            let mut log = log(journal.path());
            run_with_phase_process(
                &context,
                &mut log,
                &ThinkArgs::default(),
                1,
                None,
                &runner,
                &Default::default(),
            )
            .unwrap();
            holder.join().unwrap();
            assert!(
                dispatched.load(Ordering::SeqCst) > 0,
                "daily talent must actually run"
            );
        }
    }

    #[test]
    fn daily_continues_after_waiting_for_active_claims_or_writer_admission() {
        struct WaitingRunner;
        impl PhaseProcessRunner for WaitingRunner {
            fn run(
                &self,
                phase: &'static str,
                command: Vec<String>,
                journal: &std::path::Path,
                _day: &str,
                timeout: Duration,
            ) -> PhaseProcessOutcome {
                assert_eq!(phase, "indexer_inputs");
                assert_eq!(timeout, Duration::from_secs(610));
                assert!(command.ends_with(&[
                    "drain".into(),
                    "--force".into(),
                    "--budget-seconds".into(),
                    "600".into()
                ]));
                let report = solstone_core_indexer_store::todo::drain(
                    journal,
                    solstone_core_indexer_store::todo::DrainOptions {
                        force: true,
                        budget: Duration::from_millis(100),
                    },
                )
                .unwrap();
                assert!(report.timed_out);
                assert_eq!(report.remaining.keys.len(), 1);
                PhaseProcessOutcome::TimedOut {
                    cleanup_error: None,
                }
            }
        }
        for active_claim in [false, true] {
            let journal = tempdir().unwrap();
            let context = context(journal.path());
            let key = "20260813/device/120000_60/talents/activity.md";
            solstone_core_indexer_store::todo::enqueue_path(
                journal.path(),
                std::path::Path::new(key),
            )
            .unwrap();
            let lock_path = if active_claim {
                let path = fs::read_dir(journal.path().join("indexer/todo"))
                    .unwrap()
                    .next()
                    .unwrap()
                    .unwrap()
                    .path();
                fs::create_dir(journal.path().join("indexer/todo/claimed")).unwrap();
                fs::rename(
                    &path,
                    path.parent()
                        .unwrap()
                        .join("claimed")
                        .join(path.file_name().unwrap()),
                )
                .unwrap();
                journal.path().join("indexer/drain")
            } else {
                solstone_core_indexer_store::db::db_path(journal.path())
            };
            let held = solstone_core_journal_io::locking::hold_lock(lock_path, Default::default())
                .unwrap();
            let mut log = log(journal.path());
            let result = run_with_phase_process(
                &context,
                &mut log,
                &ThinkArgs::default(),
                1,
                None,
                &WaitingRunner,
                &Default::default(),
            )
            .unwrap();
            assert_eq!(
                result.failed, 0,
                "the bounded input wait does not prevent daily work"
            );
            assert_eq!(marker_generation(journal.path()), Some(0));
            drop(log);
            let logs = lifecycle_rows(journal.path(), "index.inputs_pending")
                .iter()
                .map(serde_json::Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            assert!(logs.contains("index.inputs_pending"));
            assert!(logs.contains(key));
            drop(held);
        }
    }

    /// Catch-up re-ran days whose runs found nothing to do, and each re-run
    /// re-indexed and re-scanned the whole journal.  A run that changed
    /// nothing now skips both, and its day still completes.
    #[test]
    fn a_run_that_changed_nothing_skips_the_whole_journal_phases() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let runner = RecordingPhaseProcessRunner::new(Vec::<PhaseProcessOutcome>::new());

        let result = run_with_phase_process(
            &context,
            &mut log,
            &ThinkArgs::default(),
            1,
            Some(Duration::from_secs(610)),
            &runner,
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        assert!(runner.calls.lock().unwrap().is_empty());
        assert_eq!(result.failed, 0);
        assert_eq!(
            result.skipped_names,
            [
                "indexer (nothing_changed)",
                "journal_stats (nothing_changed)"
            ]
        );
        assert_eq!(marker_generation(journal.path()), Some(0));
    }

    #[test]
    fn historical_stats_lifecycle_selects_trailing_or_inline_from_real_daily_work() {
        for (label, yesterday, automatic, work, saved, expected, dirty) in [
            ("automatic work", false, true, true, true, 0, true),
            ("automatic unchanged", false, true, false, true, 0, false),
            ("manual work", false, false, true, true, 1, false),
            ("yesterday work", true, true, true, true, 1, false),
            ("first unchanged", false, true, false, false, 1, false),
        ] {
            let tmp = tempdir().unwrap();
            let root = tmp.path();
            let mut context = if work {
                terminal_context(root, UseEndState::Finish)
            } else {
                context(root)
            };
            let now = Timestamp::now();
            let today = now
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
                .date();
            context.day = solstone_core_time::day_key(
                today - jiff::Span::new().days(if yesterday { 1 } else { 3 }),
            );
            context.day_dir = crate::day::create_day(root, &context.day).unwrap();
            context.now_ms = now.as_millisecond();
            if saved {
                let report = serde_json::json!({
                    "schema_version": solstone_core_journal_stats_cli::SCHEMA_VERSION,
                    "generated_at": now.to_string(), "day_count": 0, "days": {}, "totals": {},
                    "tokens": {}, "talents": {}, "facets": {}, "heatmap": [], "backlog": {},
                    "evidence_unreadable_days": [], "segment_fold_failed_days": []
                });
                fs::write(root.join("stats.json"), report.to_string()).unwrap();
            }
            let runner = RecordingPhaseProcessRunner::new([
                PhaseProcessOutcome::Exited(0),
                PhaseProcessOutcome::Exited(0),
            ]);
            let mut log = RunLogWriter::open(root, &context.day, "daily");
            let result = run_with_phase_process(
                &context,
                &mut log,
                &ThinkArgs {
                    daily_only: true,
                    batch_historical_stats: automatic,
                    ..Default::default()
                },
                1,
                None,
                &runner,
                &Default::default(),
            )
            .unwrap();
            let calls = runner.calls.lock().unwrap();
            assert_eq!(
                calls.iter().filter(|(name, _)| *name == "indexer").count(),
                usize::from(work),
                "{label}"
            );
            assert_eq!(
                calls
                    .iter()
                    .filter(|(name, _)| *name == "journal_stats")
                    .count(),
                expected,
                "{label}"
            );
            assert_eq!(
                root.join("stats-refresh-work.json").exists(),
                dirty,
                "{label}"
            );
            if dirty {
                assert!(
                    result
                        .skipped_names
                        .iter()
                        .any(|s| s == "journal_stats (refresh_scheduled)"),
                    "{label}"
                );
            }
        }
    }

    #[test]
    #[cfg(unix)]
    fn rebuild_observation_refuses_a_child_swapped_back_before_parent_recheck() {
        struct ClearHook;
        impl Drop for ClearHook {
            fn drop(&mut self) {
                REBUILD_READ_HOOK.with(|hook| hook.borrow_mut().take());
            }
        }
        let journal = tempdir().unwrap();
        let relative = std::path::Path::new("proof");
        let child = journal.path().join(relative).join("facet");
        let parked = journal.path().join("parked");
        let replacement = journal.path().join("replacement");
        fs::create_dir_all(&child).unwrap();
        fs::create_dir(&replacement).unwrap();
        fs::write(child.join("receipt.json"), "original").unwrap();
        fs::write(replacement.join("receipt.json"), "replacement").unwrap();
        assert_eq!(
            rebuild_files(journal.path(), relative).unwrap().unwrap()
                [&relative.join("facet/receipt.json")],
            b"original"
        );
        let swapped = std::rc::Rc::new(std::cell::Cell::new(false));
        let flag = swapped.clone();
        let original = child.clone();
        let held = parked.clone();
        let other = replacement.clone();
        REBUILD_READ_HOOK.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move |path, after| {
                if path != std::path::Path::new("proof/facet") {
                    return;
                }
                if !after {
                    fs::rename(&original, &held).unwrap();
                    fs::rename(&other, &original).unwrap();
                    flag.set(true);
                } else {
                    // Without the child/listing identity comparison, this
                    // restores the parent's original inventory after reading D2.
                    fs::rename(&original, &other).unwrap();
                    fs::rename(&held, &original).unwrap();
                }
            }));
        });
        let clear = ClearHook;
        let result = rebuild_files(journal.path(), relative);
        drop(clear);
        if parked.exists() {
            fs::rename(&child, &replacement).unwrap();
            fs::rename(&parked, &child).unwrap();
        }
        assert!(
            swapped.get(),
            "the replacement must occur after parent listing"
        );
        assert!(result.is_err(), "a restored parent must not admit D2 bytes");
        assert_eq!(fs::read(child.join("receipt.json")).unwrap(), b"original");
    }

    #[test]
    #[cfg(unix)]
    fn rebuild_output_observation_refuses_aliases_and_over_budget_content() {
        use std::os::unix::fs::symlink;
        for case in [
            "root_alias",
            "child_alias",
            "file_alias",
            "depth",
            "bytes",
            "entries",
        ] {
            let journal = tempdir().unwrap();
            let outside = tempdir().unwrap();
            fs::write(outside.path().join("source.json"), "private outside bytes").unwrap();
            let segment = journal.path().join("chronicle/20260101/notes/090000_300");
            fs::create_dir_all(&segment).unwrap();
            let talents = segment.join("talents");
            if case == "root_alias" {
                symlink(outside.path(), &talents).unwrap();
            } else {
                fs::create_dir(&talents).unwrap();
                match case {
                    "child_alias" => symlink(outside.path(), talents.join("unregistered")).unwrap(),
                    "file_alias" => symlink(
                        outside.path().join("source.json"),
                        talents.join("sense.json"),
                    )
                    .unwrap(),
                    "depth" => fs::create_dir_all(talents.join("a/b/c/d/e")).unwrap(),
                    "bytes" => {
                        fs::write(talents.join("sense.json"), vec![b'x'; 4 * 1024 * 1024 + 1])
                            .unwrap()
                    }
                    "entries" => {
                        for n in 0..1025 {
                            fs::write(talents.join(format!("{n}.md")), "x").unwrap();
                        }
                    }
                    _ => unreachable!(),
                }
            }
            assert!(
                rebuild_saved_outputs(journal.path(), &segment, &mut BTreeMap::new()).is_err(),
                "{case}"
            );
            assert_eq!(
                fs::read(outside.path().join("source.json")).unwrap(),
                b"private outside bytes"
            );
        }
    }

    #[test]
    #[cfg(all(unix, feature = "full-tests"))]
    fn rebuild_seal_refuses_nonregular_or_oversized_publication_receipt() {
        for case in ["alias", "fifo", "oversized"] {
            let journal = tempdir().unwrap();
            let context = context(journal.path());
            let segment = context.day_dir.join("notes/090000_300");
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(
                segment.join("audio.jsonl"),
                "{\"start\":\"00:00:01\",\"text\":\"A garden meeting.\"}\n",
            )
            .unwrap();
            RunLogWriter::open(journal.path(), DAY, "segment").log(
                "sense.complete",
                Timestamp::now().as_millisecond() + 3_600_000,
                Map::from_iter([
                    ("mode".into(), Value::from("segment")),
                    ("stream".into(), Value::from("notes")),
                    ("segment".into(), Value::from("090000_300")),
                    ("density".into(), Value::from("idle")),
                ]),
            );
            segment::publish_saved_outputs(&context, &segment).unwrap();
            assert!(rebuild_segment_receipts(&context, None).is_ok());
            let publication = segment.join("talents/publication.json");
            fs::remove_file(&publication).unwrap();
            match case {
                "alias" => {
                    let other = journal.path().join("outside.json");
                    fs::write(&other, "{}").unwrap();
                    std::os::unix::fs::symlink(other, &publication).unwrap();
                }
                "fifo" => assert!(
                    std::process::Command::new("mkfifo")
                        .arg(&publication)
                        .status()
                        .unwrap()
                        .success()
                ),
                "oversized" => fs::write(publication, vec![b'x'; 4 * 1024 * 1024 + 1]).unwrap(),
                _ => unreachable!(),
            }
            assert!(rebuild_segment_receipts(&context, None).is_err(), "{case}");
        }
    }

    #[test]
    fn rebuild_seal_uses_supported_layout_and_nonprocessing_eligibility() {
        for stream in [None, Some("notes")] {
            let journal = tempdir().unwrap();
            let mut context = context(journal.path());
            let stream_name = stream.unwrap_or(solstone_core_journal_io::DEFAULT_STREAM);
            let day = context.day_dir.clone();
            let segment = stream
                .map(|s| day.join(s))
                .unwrap_or(day)
                .join("090000_300");
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(
                segment.join("audio.jsonl"),
                "{\"start\":\"00:00:01\",\"text\":\"A garden meeting.\"}\n",
            )
            .unwrap();
            fs::write(segment.join("talents/activity.md"), "A garden meeting.").unwrap();
            RunLogWriter::open(journal.path(), DAY, "segment").log(
                "sense.complete",
                Timestamp::now().as_millisecond() + 3_600_000,
                Map::from_iter([
                    ("mode".into(), Value::from("segment")),
                    ("stream".into(), Value::from(stream_name)),
                    ("segment".into(), Value::from("090000_300")),
                    ("density".into(), Value::from("idle")),
                ]),
            );
            segment::publish_saved_outputs(&context, &segment).unwrap();
            let sealed = rebuild_segment_receipts(&context, None).unwrap();
            let request =
                solstone_core_system::work_intent::register(journal.path(), DAY, true).unwrap();
            let lease = solstone_core_system::work_intent::begin_rebuild(
                journal.path(),
                DAY,
                &request.id,
                &solstone_core_journal_io::JournalRoot::open(journal.path())
                    .unwrap()
                    .identity()
                    .observation_id(),
            )
            .unwrap();
            solstone_core_system::work_intent::update_rebuild(
                journal.path(),
                DAY,
                &request.id,
                &|| Ok(()),
                |p| {
                    p.segments = Some(solstone_core_system::work_intent::SegmentSeal {
                        generation: stream_generation(&context)?,
                        raw_fingerprint: read_raw_input_fingerprint(journal.path(), DAY)
                            .map_err(|e| e.to_string())?,
                        receipts_digest: sealed.clone(),
                    });
                    Ok(())
                },
            )
            .unwrap();
            context.rebuild = Some(std::sync::Arc::new(lease));
            context.rebuild_admission_checkpoint().unwrap();
            fs::write(
                segment.join("talents/activity.md"),
                "changed after publication",
            )
            .unwrap();
            assert!(
                rebuild_segment_receipts(&context, None).map_or(true, |now| now != sealed),
                "{stream:?}"
            );
            assert!(
                context.rebuild_admission_checkpoint().is_err(),
                "{stream:?}"
            );
        }
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        for stream in ["mcp.agent", "empty"] {
            let segment = context.day_dir.join(stream).join("090000_1");
            fs::create_dir_all(&segment).unwrap();
            if stream == "mcp.agent" {
                fs::write(segment.join("memory.md"), "An agent memory.").unwrap();
            }
        }
        assert!(rebuild_segment_receipts(&context, None).is_ok());
    }

    fn conditional_segment_fixture(
        journal: &std::path::Path,
        stream: Option<&str>,
    ) -> (ThinkContext, std::path::PathBuf) {
        conditional_segment_fixture_with_detection(journal, stream, false)
    }

    fn conditional_segment_fixture_with_detection(
        journal: &std::path::Path,
        stream: Option<&str>,
        detection: bool,
    ) -> (ThinkContext, std::path::PathBuf) {
        use solstone_core_talent_runtime::{ExecutionContext, prepare::RuntimePaths};
        let context = context(journal);
        let stream_name = stream.unwrap_or(solstone_core_journal_io::DEFAULT_STREAM);
        let segment = stream
            .map(|s| context.day_dir.join(s))
            .unwrap_or(context.day_dir.clone())
            .join("090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"A sufficiently detailed synthetic meeting about the garden project.\"}\n").unwrap();
        // The recording's other sound file, which had no speech in it.
        fs::write(segment.join("sys_audio.wav"), b"synthetic media").unwrap();
        fs::write(segment.join("sys_audio.jsonl"), "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"empty\",\"handler\":\"transcribe\",\"input_size\":15}}\n").unwrap();
        fs::write(
            segment.join("talents/sense.json"),
            r#"{"density":"idle","content_type":"work","entities":[],"facets":[{"facet":"home"}]}"#,
        )
        .unwrap();
        let paths = RuntimePaths {
            talent_root: context.talent_root.clone(),
            apps_root: context.apps_root.clone(),
            templates_dir: context
                .talent_root
                .parent()
                .unwrap()
                .join("think/templates"),
        };
        fs::create_dir_all(&paths.templates_dir).unwrap();
        let mut log = RunLogWriter::open(journal, DAY, "segment");
        let now = Timestamp::now().as_millisecond() + 3_600_000;
        let coordinates =
            serde_json::json!({"mode":"segment", "stream":stream_name,"segment":"090000_300"})
                .as_object()
                .unwrap()
                .clone();
        let mut sensed = coordinates.clone();
        sensed.insert("density".into(), Value::from("idle"));
        log.log("sense.complete", now, sensed);
        for (ordinal, name) in ["documents", "screen"]
            .into_iter()
            .chain(detection.then_some("entities:detection"))
            .enumerate()
        {
            let extra = if name == "entities:detection" {
                r#", "hook":{"pre":"entities:detection"}, "load":{"transcripts":true,"percepts":false,"talents":false}"#
            } else if name == "documents" {
                r#", "hook":{"pre":"documents"}, "load":{"transcripts":true,"percepts":false,"talents":false}"#
            } else {
                r#", "load":{"transcripts":true,"percepts":"required","talents":false}"#
            };
            let talent_file = if name == "entities:detection" {
                paths.apps_root.join("entities/talent/detection.md")
            } else {
                paths.talent_root.join(format!("{name}.md"))
            };
            fs::create_dir_all(talent_file.parent().unwrap()).unwrap();
            fs::write(talent_file, format!("{{\n\"type\":\"generate\",\"schedule\":\"segment\",\"priority\":10,\"output\":\"json\",\"max_output_tokens\":1024{extra}\n}}\nSegment record")).unwrap();
            let id = format!("conditional-{}", name.replace(':', "-"));
            let output_name = if name == "entities:detection" {
                "_entities_detection"
            } else {
                name
            };
            let mut request = serde_json::json!({"name":name,"use_id":id,"day":DAY,"segment":"090000_300","output":"json","output_path":segment.join("talents").join(format!("{output_name}.json"))}).as_object().unwrap().clone();
            if let Some(stream) = stream {
                request.insert("stream".into(), Value::from(stream));
            }
            let mut bytes = serde_json::to_vec(&request).unwrap();
            bytes.push(b'\n');
            let outcome = solstone_core_talent_runtime::execute_request(
                request,
                &paths,
                &ExecutionContext {
                    journal: journal.into(),
                },
                &|_: &solstone_core_generate::GenerateRequest| -> Result<
                    solstone_core_generate::GenerateResponse,
                    solstone_core_generate::ClientError,
                > { panic!("an inapplicable talent must not Generate") },
                &mut bytes,
                &solstone_core_generate::Cancellation::never(),
            );
            assert!(
                matches!(
                    outcome,
                    solstone_core_talent_runtime::RuntimeOutcome::Skipped { .. }
                        | solstone_core_talent_runtime::RuntimeOutcome::PrepareSkipped { .. }
                ),
                "{outcome:?}"
            );
            solstone_core_talent_runtime::emit_outcome_for_test(&mut bytes, outcome);
            let uses = journal.join("talents").join(name.replace(':', "--"));
            fs::create_dir_all(&uses).unwrap();
            fs::write(uses.join(format!("{id}.jsonl")), bytes).unwrap();
            let mut fields = coordinates.clone();
            fields.insert("name".into(), Value::from(name));
            fields.insert("use_id".into(), Value::from(id));
            log.log(
                "talent.dispatch",
                now + ordinal as i64 * 2 + 1,
                fields.clone(),
            );
            fields.insert("state".into(), Value::from("finish"));
            log.log("talent.complete", now + ordinal as i64 * 2 + 2, fields);
        }
        segment::publish_saved_outputs(&context, &segment).unwrap();
        (context, segment)
    }

    #[test]
    fn rebuild_seals_empty_detection_but_rechecks_current_sense_and_raw_source() {
        for stream in [None, Some("notes")] {
            for change in [
                "sense",
                "same_empty_sense",
                "raw",
                "republished_raw",
                "prior_output",
            ] {
                let journal = tempdir().unwrap();
                let (context, segment) =
                    conditional_segment_fixture_with_detection(journal.path(), stream, true);
                rebuild_segment_receipts(&context, None).unwrap();
                assert!(
                    rebuild_segment_receipts(
                        &context,
                        Some(&BTreeSet::from(["conditional-entities-detection".into()]))
                    )
                    .is_err()
                );
                let output = segment.join("talents/detection_outcome.json");
                let old = b"prior owner output";
                match change {
                    "sense" => {
                        fs::write(segment.join("talents/sense.json"), r#"{"density":"idle","content_type":"work","entities":[{"name":"Candidate"}],"facets":[{"facet":"home"}]}"#).unwrap();
                        segment::publish_saved_outputs(&context, &segment).unwrap();
                    }
                    "same_empty_sense" => {
                        fs::write(segment.join("talents/sense.json"), r#"{"density":"idle","content_type":"changed","entities":[],"facets":[{"facet":"home"}]}"#).unwrap();
                        segment::publish_saved_outputs(&context, &segment).unwrap();
                    }
                    "raw" => fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"The original captured source has changed.\"}\n").unwrap(),
                    "republished_raw" => {
                        fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"Changed captured source with a new publication.\"}\n").unwrap();
                        segment::publish_saved_outputs(&context, &segment).unwrap();
                    }
                    "prior_output" => {
                        fs::write(&output, old).unwrap();
                        segment::publish_saved_outputs(&context, &segment).unwrap();
                    }
                    _ => unreachable!(),
                }
                assert!(
                    rebuild_segment_receipts(&context, None).is_err(),
                    "{change}"
                );
                if change == "prior_output" {
                    assert_eq!(fs::read(output).unwrap(), old);
                }
            }
        }
    }

    #[test]
    fn rebuild_seals_real_conditional_skips_and_rechecks_new_projection() {
        for stream in [None, Some("notes")] {
            let journal = tempdir().unwrap();
            let (mut context, segment) = conditional_segment_fixture(journal.path(), stream);
            let sealed = rebuild_segment_receipts(&context, None).unwrap();
            assert!(
                rebuild_segment_receipts(
                    &context,
                    Some(&BTreeSet::from(["conditional-screen".into()]))
                )
                .is_err()
            );
            let generation = stream_generation(&context).unwrap();
            let raw = read_raw_input_fingerprint(journal.path(), DAY).unwrap();
            let request =
                solstone_core_system::work_intent::register(journal.path(), DAY, true).unwrap();
            let root = solstone_core_journal_io::JournalRoot::open(journal.path()).unwrap();
            let lease = solstone_core_system::work_intent::begin_rebuild(
                journal.path(),
                DAY,
                &request.id,
                &root.identity().observation_id(),
            )
            .unwrap();
            solstone_core_system::work_intent::update_rebuild(
                journal.path(),
                DAY,
                &request.id,
                &|| Ok(()),
                |p| {
                    p.segments = Some(solstone_core_system::work_intent::SegmentSeal {
                        generation,
                        raw_fingerprint: raw.clone(),
                        receipts_digest: sealed.clone(),
                    });
                    Ok(())
                },
            )
            .unwrap();
            context.rebuild = Some(Arc::new(lease));
            context.rebuild_admission_checkpoint().unwrap();
            // A derived media projection can change without a new raw generation.
            fs::write(segment.join("sys_audio.jsonl"), "{\"_solstone_processing\":{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":15}}\n{\"start\":\"00:00:01\",\"text\":\"derived\"}\n").unwrap();
            assert_eq!(stream_generation(&context).unwrap(), generation);
            assert_eq!(
                read_raw_input_fingerprint(journal.path(), DAY).unwrap(),
                raw
            );
            assert!(context.rebuild_admission_checkpoint().is_err());
            assert!(rebuild_segment_receipts(&context, None).is_err());
        }
    }

    #[test]
    fn conditional_seal_holds_prior_output_without_changing_or_certifying_it() {
        for name in ["documents", "screen"] {
            let journal = tempdir().unwrap();
            let (context, segment) = conditional_segment_fixture(journal.path(), Some("notes"));
            assert!(rebuild_segment_receipts(&context, None).is_ok());
            let path = segment.join("talents").join(format!("{name}.json"));
            let prior = br#"{"summary":"prior real output, now inapplicable"}"#;
            fs::write(&path, prior).unwrap();
            // Existing publication may still include old bytes; that never
            // substitutes for this request's no-output disposition.
            segment::publish_saved_outputs(&context, &segment).unwrap();
            assert!(rebuild_segment_receipts(&context, None).is_err());
            assert_eq!(fs::read(path).unwrap(), prior);
        }
    }

    #[test]
    fn conditional_seal_keeps_a_pre_native_markdown_output_without_certifying_it() {
        for stream in [None, Some("notes")] {
            for name in ["documents", "screen"] {
                let journal = tempdir().unwrap();
                let (context, segment) = conditional_segment_fixture(journal.path(), stream);
                let path = segment.join("talents").join(format!("{name}.md"));
                let legacy = b"# Earlier record\n\nWritten before this talent wrote JSON.\n";
                fs::write(&path, legacy).unwrap();
                segment::publish_saved_outputs(&context, &segment).unwrap();
                assert!(rebuild_segment_receipts(&context, None).is_ok(), "{name}");
                assert_eq!(fs::read(path).unwrap(), legacy);
            }
        }
    }

    #[test]
    fn conditional_seal_refuses_malformed_or_unterminated_durable_receipts() {
        for kind in ["malformed", "unterminated", "wrong_request"] {
            let journal = tempdir().unwrap();
            let (context, _) = conditional_segment_fixture(journal.path(), Some("notes"));
            assert!(rebuild_segment_receipts(&context, None).is_ok());
            let path = journal
                .path()
                .join("talents/screen/conditional-screen.jsonl");
            let mut bytes = fs::read(&path).unwrap();
            match kind {
                "malformed" => bytes.extend_from_slice(b"unreadable interrupted row\n"),
                "unterminated" => {
                    bytes.pop();
                }
                "wrong_request" => {
                    bytes = String::from_utf8(bytes)
                        .unwrap()
                        .replace("conditional-screen", "different-use")
                        .into_bytes();
                }
                _ => unreachable!(),
            }
            fs::write(path, bytes).unwrap();
            assert!(rebuild_segment_receipts(&context, None).is_err(), "{kind}");
        }
    }

    struct ActualSegmentCortex {
        journal: std::path::PathBuf,
        paths: solstone_core_talent_runtime::prepare::RuntimePaths,
        completed: Mutex<BTreeMap<String, UseCompletion>>,
    }

    impl crate::context::CortexBoundary for ActualSegmentCortex {
        fn dispatch(
            &self,
            runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
        ) -> Result<String, crate::context::DispatchFailure> {
            self.dispatch_prepared(runtime, request, None, &mut |_| Ok(()))
        }
        fn dispatch_prepared(
            &self,
            _: &tokio::runtime::Runtime,
            request: &CortexRequest,
            reserved: Option<&str>,
            prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, crate::context::DispatchFailure> {
            let id = reserved.map(str::to_owned).unwrap_or_else(|| {
                solstone_core_journal_io::cortex_use::allocate_cortex_use_id(
                    &self.journal,
                    Timestamp::now().as_millisecond(),
                )
                .unwrap()
                .to_string()
            });
            prepare(&id).map_err(|_| crate::context::DispatchFailure::Unavailable)?;
            let mut config = request.config.clone();
            config.insert("name".into(), Value::from(request.name.clone()));
            config.insert("use_id".into(), Value::from(id.clone()));
            let mut bytes = serde_json::to_vec(&config).unwrap();
            bytes.push(b'\n');
            let generated = if request.name == "sense" {
                r#"{"density":"active","content_type":"work","activity_summary":"A new synthetic garden meeting.","facets":[],"recommend":{"screen_record":true}}"#
            } else {
                r#"{"summary":"A prior synthetic saved result."}"#
            };
            let generate = |_: &solstone_core_generate::GenerateRequest| {
                Ok(solstone_core_generate::GenerateResponse::Generated(
                    Box::new(solstone_core_generate::GeneratedResponse {
                        id: None,
                        text: generated.into(),
                        model: "test-model".into(),
                        finish_reason: "stop".into(),
                        usage: serde_json::json!({}),
                        thinking: None,
                        schema_validation: None,
                        input_budget: None,
                        request_budget: None,
                        inference: None,
                        hints_applied: vec![],
                    }),
                ))
            };
            let outcome = solstone_core_talent_runtime::execute_request(
                config,
                &self.paths,
                &solstone_core_talent_runtime::ExecutionContext {
                    journal: self.journal.clone(),
                },
                &generate,
                &mut bytes,
                &solstone_core_generate::Cancellation::never(),
            );
            let end_state = if matches!(
                outcome,
                solstone_core_talent_runtime::RuntimeOutcome::Finished { .. }
                    | solstone_core_talent_runtime::RuntimeOutcome::Skipped { .. }
                    | solstone_core_talent_runtime::RuntimeOutcome::PrepareSkipped { .. }
            ) {
                UseEndState::Finish
            } else {
                UseEndState::Error
            };
            solstone_core_talent_runtime::emit_outcome_for_test(&mut bytes, outcome);
            let last: Value = serde_json::from_slice(
                bytes
                    .split(|byte| *byte == b'\n')
                    .rfind(|row| !row.is_empty())
                    .unwrap(),
            )
            .unwrap();
            let dir = self.journal.join("talents").join(
                solstone_core_journal_io::cortex_use::talent_directory_name(&request.name),
            );
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{id}.jsonl")), bytes).unwrap();
            self.completed.lock().unwrap().insert(
                id.clone(),
                UseCompletion {
                    end_state,
                    finish_fields: solstone_core_cortex_client::FinishFields {
                        output_changed: last.get("output_changed").and_then(Value::as_bool),
                    },
                },
            );
            Ok(id)
        }
        fn wait(
            &self,
            _: &tokio::runtime::Runtime,
            ids: &[String],
            _: Option<Duration>,
        ) -> Result<WaitForUsesReport, String> {
            Ok(WaitForUsesReport {
                completed: ids
                    .iter()
                    .map(|id| (id.clone(), self.completed.lock().unwrap()[id]))
                    .collect(),
                timed_out: vec![],
            })
        }
    }

    #[test]
    fn forced_segment_refuses_stale_conditional_output_and_publishes_applicable_converse() {
        for (name, stale) in [
            ("documents", true),
            ("screen", true),
            ("documents", false),
            ("screen", false),
        ] {
            let journal = tempdir().unwrap();
            let mut context = context(journal.path())
                .with_event_clock(Arc::new(|| Timestamp::now().as_millisecond() + 3_600_000));
            let stream = if name == "documents" && !stale {
                "import.document"
            } else {
                "notes"
            };
            let segment = context.day_dir.join(stream).join("090000_300");
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(segment.join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"A sufficiently detailed synthetic garden meeting.\"}\n").unwrap();
            fs::write(
                segment.join("talents/sense.json"),
                r#"{"density":"idle","content_type":"work"}"#,
            )
            .unwrap();
            let old = br#"{"summary":"prior saved output"}"#;
            let output = segment.join("talents").join(format!("{name}.json"));
            if stale {
                fs::write(&output, old).unwrap();
            }
            if name == "screen" && !stale {
                fs::write(segment.join("x_desktop_activity.jsonl"), "{\"v\":1,\"t\":\"desktop_activity\",\"kind\":\"foreground\",\"method\":\"ax\",\"ts\":1000,\"end_ts\":2000,\"app\":\"Synthetic garden planning\"}\n").unwrap();
            }
            segment::publish_saved_outputs(&context, &segment).unwrap();
            let publication = fs::read(segment.join("talents/publication.json")).unwrap();
            for talent in ["sense", "documents", "screen"] {
                let extra = match talent {
                    "documents" => {
                        r#", "hook":{"pre":"documents"}, "load":{"transcripts":true,"percepts":false,"talents":false}"#
                    }
                    "screen" => {
                        r#", "load":{"transcripts":true,"percepts":"required","talents":false}"#
                    }
                    _ => r#", "load":{"transcripts":true,"percepts":false,"talents":false}"#,
                };
                let priority = if talent == "sense" { 1 } else { 10 };
                fs::write(context.talent_root.join(format!("{talent}.md")), format!("{{\n\"type\":\"generate\",\"schedule\":\"segment\",\"priority\":{priority},\"output\":\"json\",\"max_output_tokens\":1024{extra}\n}}\nSegment record")).unwrap();
            }
            let paths = solstone_core_talent_runtime::prepare::RuntimePaths {
                talent_root: context.talent_root.clone(),
                apps_root: context.apps_root.clone(),
                templates_dir: context
                    .talent_root
                    .parent()
                    .unwrap()
                    .join("think/templates"),
            };
            fs::create_dir_all(&paths.templates_dir).unwrap();
            context = context.with_boundary(Arc::new(ActualSegmentCortex {
                journal: journal.path().into(),
                paths,
                completed: Mutex::new(BTreeMap::new()),
            }));
            let result = segment::run(
                &context,
                &mut log(journal.path()),
                "090000_300",
                true,
                Some(stream),
                2,
                Some(Duration::from_secs(10)),
                false,
                &[],
            )
            .unwrap();
            if stale {
                assert!(result.failed > 0, "{name}: {result:?}");
                assert_eq!(fs::read(output).unwrap(), old);
                assert_eq!(
                    fs::read(segment.join("talents/publication.json")).unwrap(),
                    publication
                );
                assert!(
                    !solstone_core_system::segment_publication::is_current(
                        journal.path(),
                        &segment,
                        solstone_core_system_health::newest_segment_input_ms(&segment).unwrap()
                    )
                    .unwrap()
                );
            } else {
                assert_eq!(result.failed, 0, "{name}: {result:?}");
                assert!(output.is_file());
                rebuild_segment_receipts(&context, None)
                    .unwrap_or_else(|error| panic!("{name}: {error}"));
            }
        }
    }

    #[test]
    fn daily_only_work_publishes_thought_segments_instead_of_waiting() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let segment = journal
            .path()
            .join("chronicle")
            .join(DAY)
            .join("default/090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(
            segment.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
        fs::write(segment.join("talents/activity.md"), "A garden meeting.").unwrap();
        RunLogWriter::open(journal.path(), DAY, "segment").log(
            "sense.complete",
            Timestamp::now().as_millisecond() + 3_600_000,
            Map::from_iter([
                ("mode".to_owned(), Value::from("segment")),
                ("stream".to_owned(), Value::from("default")),
                ("segment".to_owned(), Value::from("090000_300")),
                ("density".to_owned(), Value::from("idle")),
            ]),
        );
        assert!(!solstone_core_system_health::day_segments_ready(journal.path(), DAY).unwrap());

        let result = run_with_phase_process(
            &context,
            &mut log(journal.path()),
            &ThinkArgs {
                day: Some(DAY.to_owned()),
                daily_only: true,
                ..ThinkArgs::default()
            },
            1,
            Some(Duration::from_secs(610)),
            &RecordingPhaseProcessRunner::new(Vec::<PhaseProcessOutcome>::new()),
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        assert_eq!(result.failed, 0, "{:?}", result.failed_names);
        assert!(solstone_core_system_health::day_segments_ready(journal.path(), DAY).unwrap());
        assert_eq!(
            fs::read_to_string(segment.join("talents/activity.md")).unwrap(),
            "A garden meeting."
        );
    }

    #[test]
    fn indexer_failure_still_runs_statistics() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let runner = RecordingPhaseProcessRunner::new([
            PhaseProcessOutcome::Exited(7),
            PhaseProcessOutcome::Exited(0),
        ]);

        let result = run_with_phase_process(
            &context,
            &mut log,
            // A forced repair is work, so the whole-journal phases run.
            &ThinkArgs {
                refresh: true,
                ..ThinkArgs::default()
            },
            1,
            Some(Duration::from_secs(610)),
            &runner,
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        assert_eq!(result.failed, 1);
        assert!(!result.timed_out);
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, "indexer");
        assert_eq!(
            calls[0]
                .1
                .iter()
                .rev()
                .take(INDEXER_ARGS.len())
                .rev()
                .cloned()
                .collect::<Vec<_>>(),
            INDEXER_ARGS
        );
        assert_eq!(calls[1].0, "journal_stats");
        assert!(
            calls[1]
                .1
                .ends_with(&["journal-stats".into(), "--daily-report".into()])
        );
        // ⚠ The marker IS published. `indexer --rescan` walks the whole journal,
        // so its failure is not evidence about this day.
        assert_eq!(marker_generation(journal.path()), Some(0));
    }

    #[test]
    fn statistics_failure_is_reported_without_withholding_completion() {
        let journal = tempdir().unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let runner = RecordingPhaseProcessRunner::new([
            PhaseProcessOutcome::Exited(0),
            PhaseProcessOutcome::TimedOut {
                cleanup_error: None,
            },
        ]);

        let result = run_with_phase_process(
            &context,
            &mut log,
            // A forced repair is work, so the whole-journal phases run.
            &ThinkArgs {
                refresh: true,
                ..ThinkArgs::default()
            },
            1,
            Some(Duration::from_secs(610)),
            &runner,
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();

        // The failure is still reported by the run and its exit status ...
        assert_eq!(result.failed, 1);
        assert!(result.timed_out);
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let indexer = INDEXER_ARGS
            .iter()
            .map(|arg| arg.to_string())
            .collect::<Vec<_>>();
        assert!(calls[0].1.ends_with(&indexer));
        assert_eq!(calls[1].0, "journal_stats");
        assert!(
            calls[1]
                .1
                .ends_with(&["journal-stats".into(), "--daily-report".into()])
        );
        // ... and the day still completes.  A whole-corpus statistics scan can
        // time out on some other day's bytes; that is not this day's evidence.
        assert_eq!(marker_generation(journal.path()), Some(1));
    }

    #[test]
    fn phase_account_logs_one_start_and_terminal_including_skips() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let sentinel = "SENTINEL_STDERR_/journal/path/raw";
        let (_total, _total_day_scoped, invoked) =
            policy_run(&context, &mut log, blocked_repair(), |phase| {
                if phase == "sense_batch" {
                    return failed_phase(
                        "sense_batch",
                        format!("command failed: {sentinel} exit 1"),
                    );
                }
                succeeded_phase(phase)
            });
        assert_eq!(
            invoked,
            ["sense_batch", "segment_repair", "indexer", "journal_stats"]
        );
        let starts = lifecycle_rows(journal.path(), "phase.start");
        let completions = lifecycle_rows(journal.path(), "phase.complete");
        assert_eq!(starts.len(), 5);
        assert_eq!(completions.len(), 5);
        let phases = completions
            .iter()
            .map(|row| row["phase"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(phases, REQUIRED_PHASES.map(|(name, _)| name.to_owned()));
        let daily = completions
            .iter()
            .find(|row| row["phase"] == "daily")
            .unwrap();
        assert_eq!(daily["success"], false);
        assert_eq!(daily["skipped"], true);
        assert_eq!(daily["reason_code"], SKIP_BLOCKED);
        assert!(daily.get("reason").is_none());
        let sense = completions
            .iter()
            .find(|row| row["phase"] == "sense_batch")
            .unwrap();
        assert_eq!(sense["success"], false);
        assert_eq!(sense["reason_code"], "failed");
        let rendered = serde_json::to_string(sense).unwrap();
        assert!(
            !rendered.contains(sentinel),
            "raw failure text leaked into {rendered}"
        );
        let repair = completions
            .iter()
            .find(|row| row["phase"] == "segment_repair")
            .unwrap();
        assert_eq!(repair["success"], true);
        assert_ne!(
            repair.get("reason_code").and_then(Value::as_str),
            Some("wall_clock_exceeded")
        );
    }

    #[test]
    fn mixed_outcome_counts_each_phase_once_and_does_not_count_skips_as_success() {
        let journal = tempdir().unwrap();
        let context = context(journal.path());
        let mut log = log(journal.path());
        let (total, _total_day_scoped, invoked) =
            policy_run(&context, &mut log, blocked_repair(), |phase| {
                if phase == "sense_batch" {
                    return failed_phase("sense_batch", "injected");
                }
                succeeded_phase(phase)
            });
        assert_eq!(
            invoked,
            ["sense_batch", "segment_repair", "indexer", "journal_stats"]
        );
        assert_eq!(total.failed, 1);
        assert_eq!(total.failed_names, ["sense_batch (injected)"]);
        assert_eq!(total.skipped, 1);
        assert_eq!(total.skipped_names, ["daily (blocked)"]);
        assert_eq!(
            total.success_names,
            ["segment_repair", "indexer", "journal_stats"]
        );
        assert!(!total.success_names.iter().any(|name| name == "daily"));
        assert_eq!(
            blocker_progress(
                &BTreeSet::from([blocker("090000_300")]),
                &BTreeSet::from([blocker("090000_300")])
            ),
            (0, 1)
        );
    }

    #[test]
    fn bounded_phase_timeout_is_a_terminal_failure() {
        let result = timed_out_phase("injected", None);

        assert!(result.timed_out);
        assert_eq!(result.failed, 1);
        assert_eq!(result.failed_names, ["injected (wall_clock_exceeded)"]);
    }

    #[test]
    fn facet_descriptions_and_labels_use_host_executor_only_for_ordinary_completed_days() {
        use solstone_core_generate::{GenerateRequest, GenerateResponse, GeneratedResponse};
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        let generated = |text: &str| {
            GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: text.into(),
                model: "test".into(),
                finish_reason: "stop".into(),
                usage: serde_json::json!({}),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: vec![],
            }))
        };
        for (cancel, midnight) in [(false, false), (true, false), (false, true)] {
            let dir = tempdir().unwrap();
            let root = dir.path();
            let base = context(root);
            let now = base.event_now_ms();
            let today = Timestamp::from_millisecond(now)
                .unwrap()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
                .date();
            let previous = |n| {
                solstone_core_time::day_key(today.checked_sub(jiff::Span::new().days(n)).unwrap())
            };
            for facet in ["a", "b"] {
                solstone_core_facets::create_facet(root, facet, facet, "", "blue", "", None)
                    .unwrap();
                let folder = root.join("facets").join(facet).join("activities");
                fs::create_dir_all(&folder).unwrap();
                for n in 1..=3 {
                    fs::write(
                        folder.join(format!("{}.jsonl", previous(n))),
                        r#"{"id":"a","segments":["s"],"description":"pottery class"}"#,
                    )
                    .unwrap();
                }
            }
            fs::create_dir_all(root.join("entities/mara")).unwrap();
            fs::write(
                root.join("entities/mara/entity.json"),
                r#"{"id":"mara","name":"Mara Quill","type":"Person"}"#,
            )
            .unwrap();
            fs::create_dir_all(root.join("facets/a/entities")).unwrap();
            fs::write(
                root.join(format!("facets/a/entities/{}.jsonl", previous(1))),
                r#"{"type":"Person","name":"Mara Quill","description":"Threw a pot"}"#,
            )
            .unwrap();
            let stopped = Arc::new(AtomicBool::new(false));
            let calls = Arc::new(AtomicUsize::new(0));
            let check = stopped.clone();
            let count = calls.clone();
            let clock = Arc::new(std::sync::atomic::AtomicI64::new(now));
            let ticks = clock.clone();
            let context = ThinkContext::hosted(
                root,
                previous(1),
                root.join("chronicle").join(previous(1)),
                now,
                base.talent_root,
                base.apps_root,
                base.cortex,
                base.index,
                Arc::new(move || ticks.load(Ordering::SeqCst)),
                None,
                Arc::new(move || check.load(Ordering::SeqCst)),
            )
            .with_generate_executor(Arc::new(move |req: &GenerateRequest, stop| {
                count.fetch_add(1, Ordering::SeqCst);
                if req.context == "entity_label" {
                    return Ok(generated(
                        r#"{"shown":"","relation_to":"none","label":"potter"}"#,
                    ));
                }
                assert_eq!(req.context, "facet_description");
                assert!(!stop());
                if midnight {
                    // A waiter must see the day roll before starting inference.
                    clock.fetch_add(86_400_000, Ordering::SeqCst);
                    assert!(stop());
                    return Ok(GenerateResponse::Cancelled);
                }
                stopped.store(cancel, Ordering::SeqCst);
                Ok(generated(r#"{"description":["pottery"]}"#))
            }));
            let ordinary = ThinkArgs::default();
            maybe_tend_words(&context, &ordinary, false);
            for args in [
                ThinkArgs {
                    from_scratch: true,
                    ..Default::default()
                },
                ThinkArgs {
                    work_intent: Some("resumed".into()),
                    daily_only: true,
                    ..Default::default()
                },
                ThinkArgs {
                    retry_unit: Some("retry".into()),
                    ..Default::default()
                },
            ] {
                maybe_tend_words(&context, &args, true);
            }
            assert_eq!(calls.load(Ordering::SeqCst), 0);
            maybe_tend_words(&context, &ordinary, true);
            assert_eq!(
                calls.load(Ordering::SeqCst),
                if cancel || midnight { 1 } else { 3 }
            );
            let potter = solstone_core_entity::read_entity_identity(root, "mara")
                .unwrap()
                .unwrap();
            assert_eq!(
                solstone_core_entity::entity_label(potter.value()).map(|label| label.text),
                (!cancel && !midnight).then(|| "potter".to_owned())
            );
            let read = solstone_core_facets::observe_facet_declaration(root, "a")
                .unwrap()
                .unwrap();
            assert_eq!(
                read.description,
                if cancel || midnight { "" } else { "pottery" }
            );
        }
    }

    #[test]
    fn from_scratch_and_refresh_both_force_the_full_segment_set() {
        assert!(force_all_repairs(&ThinkArgs {
            from_scratch: true,
            ..ThinkArgs::default()
        }));
        assert!(force_all_repairs(&ThinkArgs {
            refresh: true,
            ..ThinkArgs::default()
        }));
        assert!(!force_all_repairs(&ThinkArgs::default()));
    }

    struct ScriptedSegmentCortex {
        journal: std::path::PathBuf,
        day: String,
        segment: String,
        dispatch_count: Mutex<usize>,
        script: Mutex<Vec<(String, &'static str)>>,
        dispatched_uses: Mutex<Vec<(String, String)>>,
    }

    impl crate::context::CortexBoundary for ScriptedSegmentCortex {
        fn dispatch(
            &self,
            _runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
        ) -> Result<String, crate::context::DispatchFailure> {
            let mut count = self.dispatch_count.lock().unwrap();
            *count += 1;
            let use_id = solstone_core_journal_io::cortex_use::allocate_cortex_use_id(
                &self.journal,
                1_785_000_000_000 + i64::try_from(*count).unwrap(),
            )
            .unwrap()
            .to_string();
            self.dispatched_uses
                .lock()
                .unwrap()
                .push((request.name.clone(), use_id.clone()));
            Ok(use_id)
        }

        fn dispatch_prepared(
            &self,
            runtime: &tokio::runtime::Runtime,
            request: &CortexRequest,
            reserved: Option<&str>,
            prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
        ) -> Result<String, crate::context::DispatchFailure> {
            let use_id = if let Some(id) = reserved {
                self.dispatched_uses
                    .lock()
                    .unwrap()
                    .push((request.name.clone(), id.to_owned()));
                id.to_owned()
            } else {
                self.dispatch(runtime, request)?
            };
            prepare(&use_id).map_err(|_| crate::context::DispatchFailure::Unavailable)?;
            Ok(use_id)
        }

        fn wait(
            &self,
            _runtime: &tokio::runtime::Runtime,
            use_ids: &[String],
            _deadline: Option<Duration>,
        ) -> Result<WaitForUsesReport, String> {
            let mut report = WaitForUsesReport {
                completed: std::collections::BTreeMap::new(),
                timed_out: Vec::new(),
            };
            for use_id in use_ids {
                let name = self
                    .dispatched_uses
                    .lock()
                    .unwrap()
                    .iter()
                    .find(|(_, id)| id == use_id)
                    .unwrap()
                    .0
                    .clone();
                let idx = self
                    .script
                    .lock()
                    .unwrap()
                    .iter()
                    .position(|(t, _)| t == &name)
                    .unwrap_or_else(|| panic!("script entry for talent {name}"));
                let (talent_name, action) = self.script.lock().unwrap().remove(idx);
                let talent_dir = self.journal.join("talents").join(
                    solstone_core_journal_io::cortex_use::talent_directory_name(&talent_name),
                );
                fs::create_dir_all(&talent_dir).unwrap();
                let events_path = talent_dir.join(format!("{use_id}.jsonl"));

                match action {
                    "retryable_capacity_exhausted" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "error",
                                "terminal": true,
                                "reason_code": "local_capacity_exhausted",
                                "retryable": true,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "capacity_exhausted_no_retryable" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "error",
                                "terminal": true,
                                "reason_code": "local_capacity_exhausted",
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "capacity_exhausted_retryable_false" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "error",
                                "terminal": true,
                                "reason_code": "local_capacity_exhausted",
                                "retryable": false,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "non_terminal_error" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "error",
                                "terminal": false,
                                "reason_code": "local_capacity_exhausted",
                                "retryable": true,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "non_retryable_error" | "incomplete_json_length" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "error",
                                "terminal": true,
                                "reason_code": if action == "incomplete_json_length" { action } else { "provider_request_rejected" },
                                "retryable": action == "incomplete_json_length",
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Error,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "timeout" => {
                        report.timed_out.push(
                            solstone_core_cortex_client::TimedOutUse::GenuineTimeout {
                                use_id: use_id.clone(),
                            },
                        );
                    }
                    "sense_idle_success" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "finish",
                                "terminal": true,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        let day_dir = self.journal.join("chronicle").join(&self.day);
                        let p1 = solstone_core_talent_config::get_output_path(
                            &day_dir,
                            "sense",
                            Some(&self.segment),
                            Some("json"),
                            None,
                            Some("default"),
                        );
                        let p2 = solstone_core_talent_config::get_output_path(
                            &day_dir,
                            "sense",
                            Some(&self.segment),
                            Some("json"),
                            None,
                            None,
                        );
                        let content = serde_json::to_string(&serde_json::json!({
                            "density": "idle",
                            "content_type": "work"
                        }))
                        .unwrap();
                        for path in [p1, p2] {
                            fs::create_dir_all(path.parent().unwrap()).unwrap();
                            fs::write(&path, &content).unwrap();
                        }
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Finish,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "sense_active_success" => {
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "finish",
                                "terminal": true,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        let day_dir = self.journal.join("chronicle").join(&self.day);
                        let p1 = solstone_core_talent_config::get_output_path(
                            &day_dir,
                            "sense",
                            Some(&self.segment),
                            Some("json"),
                            None,
                            Some("default"),
                        );
                        let p2 = solstone_core_talent_config::get_output_path(
                            &day_dir,
                            "sense",
                            Some(&self.segment),
                            Some("json"),
                            None,
                            None,
                        );
                        let content = serde_json::to_string(&serde_json::json!({
                            "density": "active",
                            "content_type": "work",
                            "recommend": {
                                "screen_record": true
                            }
                        }))
                        .unwrap();
                        for path in [p1, p2] {
                            fs::create_dir_all(path.parent().unwrap()).unwrap();
                            fs::write(&path, &content).unwrap();
                        }
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Finish,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "success" => {
                        if talent_name == "screen" {
                            let path = solstone_core_talent_config::get_output_path(
                                &self.journal.join("chronicle").join(&self.day),
                                "screen",
                                Some(&self.segment),
                                Some("md"),
                                None,
                                Some("default"),
                            );
                            fs::create_dir_all(path.parent().unwrap()).unwrap();
                            fs::write(path, "Processed screen.\n").unwrap();
                        }
                        fs::write(
                            &events_path,
                            serde_json::to_string(&serde_json::json!({
                                "use_id": use_id,
                                "event": "finish",
                                "terminal": true,
                            }))
                            .unwrap()
                                + "\n",
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Finish,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    "daily_success" => {
                        let identity = solstone_core_journal_io::DailyUnitIdentity::new(
                            &self.day,
                            &talent_name,
                            None,
                        );
                        solstone_core_journal_io::with_locked_daily_unit_record(
                            &self.journal,
                            &identity,
                            |slot| {
                                let record =
                                    slot.as_mut().expect("daily admission reserved its record");
                                assert_eq!(record.use_id.as_deref(), Some(use_id.as_str()));
                                record.status =
                                    solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
                                record.accepted =
                                    Some(solstone_core_journal_io::AcceptedDailyResult {
                                        evidence_revision: record.evidence_revision.clone(),
                                        contract_digest: record.contract_digest.clone(),
                                        status: record.status,
                                        packet_digest: record.packet_digest.clone(),
                                        generated_result: Some(
                                            serde_json::json!({"response":"[]", "output":""}),
                                        ),
                                        receipts: Vec::new(),
                                        committed_at_ms: 1,
                                    });
                                Ok(())
                            },
                        )
                        .unwrap();
                        report.completed.insert(
                            use_id.clone(),
                            UseCompletion {
                                end_state: UseEndState::Finish,
                                finish_fields: Default::default(),
                            },
                        );
                    }
                    _ => unreachable!("unknown scripted action: {action}"),
                }
            }
            Ok(report)
        }
    }

    #[test]
    fn old_day_length_failure_recovers_and_runs_owed_daily_units() {
        let journal = tempdir().unwrap();
        let initial = context(journal.path());
        let now = jiff::civil::date(2026, 10, 10)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap()
            .timestamp()
            .as_millisecond();
        let mut ctx = ThinkContext::new(journal.path(), DAY.into(), initial.day_dir, now)
            .unwrap()
            .with_talent_roots(initial.talent_root, initial.apps_root);
        let segment = "090000_300";
        let dir = journal
            .path()
            .join(format!("chronicle/{DAY}/default/{segment}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("screen.jsonl"),
            "{\"timestamp\":0,\"content\":{\"text\":\"synthetic screen\"}}\n",
        )
        .unwrap();
        bump_stream_marker(journal.path(), DAY).unwrap();
        for (name, schedule, priority, output) in [
            ("sense", "segment", 1, "json"),
            ("screen", "segment", 2, "md"),
            ("entities:detection", "segment", 2, "json"),
            ("morning_briefing", "daily", 3, "json"),
        ] {
            let hook = if schedule == "daily" {
                ",\"hook\":{\"pre\":\"morning_briefing\"}"
            } else {
                ""
            };
            fs::write(crate::tests::fixture_talent_path(&ctx.talent_root, &ctx.apps_root, name), format!(
                "{{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"{schedule}\",\"priority\":{priority},\"output\":\"{output}\"{hook}\n}}\n"
            )).unwrap();
        }
        let cortex = Arc::new(ScriptedSegmentCortex {
            journal: journal.path().to_owned(),
            day: DAY.into(),
            segment: segment.into(),
            dispatch_count: Mutex::new(0),
            script: Mutex::new(vec![
                ("sense".into(), "sense_active_success"),
                ("entities:detection".into(), "success"),
                ("screen".into(), "incomplete_json_length"),
            ]),
            dispatched_uses: Mutex::new(Vec::new()),
        });
        ctx = ctx.with_boundary(cortex.clone());
        for recovered in [false, true] {
            if recovered {
                cortex.script.lock().unwrap().extend([
                    ("sense".into(), "sense_active_success"),
                    ("entities:detection".into(), "success"),
                    ("screen".into(), "success"),
                    ("morning_briefing".into(), "daily_success"),
                ]);
            }
            let mut run_log = log(journal.path());
            let runner = RecordingPhaseProcessRunner::new([
                PhaseProcessOutcome::Exited(0),
                PhaseProcessOutcome::Exited(0),
            ]);
            let result = run_with_phase_process(
                &ctx,
                &mut run_log,
                &ThinkArgs::default(),
                1,
                Some(Duration::from_secs(610)),
                &runner,
                &solstone_core_system::process::ChildLaunchContext::default(),
            )
            .unwrap();
            assert_eq!(result.failed == 0, recovered, "{result:?}");
            assert_eq!(blocked_segments(&ctx).unwrap().is_empty(), recovered);
            assert_eq!(marker_generation(journal.path()).is_some(), recovered);
            assert!(cortex.script.lock().unwrap().is_empty());
        }
        let names = cortex
            .dispatched_uses
            .lock()
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>();
        // Whole-day repair currently redispatches the failed segment's talents;
        // the worker-local length retry does not add another segment pass.
        assert_eq!(names.iter().filter(|name| *name == "sense").count(), 2);
        assert_eq!(
            names
                .iter()
                .filter(|name| *name == "entities:detection")
                .count(),
            2
        );
        assert_eq!(names.iter().filter(|name| *name == "screen").count(), 2);
        assert_eq!(names.last().map(String::as_str), Some("morning_briefing"));
        let mut run_log = log(journal.path());
        let runner = RecordingPhaseProcessRunner::new([]);
        let settled = run_with_phase_process(
            &ctx,
            &mut run_log,
            &ThinkArgs::default(),
            1,
            Some(Duration::from_secs(610)),
            &runner,
            &solstone_core_system::process::ChildLaunchContext::default(),
        )
        .unwrap();
        assert_eq!(settled.failed, 0);
        assert_eq!(cortex.dispatched_uses.lock().unwrap().len(), names.len());
    }

    #[test]
    fn whole_day_capacity_retry_reaches_daily_and_preserves_successful_sibling() {
        for (label, failures, reaches_daily) in [
            (
                "recovered",
                vec!["retryable_capacity_exhausted", "success"],
                true,
            ),
            (
                "persistent",
                vec![
                    "retryable_capacity_exhausted",
                    "retryable_capacity_exhausted",
                ],
                false,
            ),
            ("permanent", vec!["non_retryable_error"], false),
            (
                "missing_retryable",
                vec!["capacity_exhausted_no_retryable"],
                false,
            ),
            ("not_terminal", vec!["non_terminal_error"], false),
            ("timeout", vec!["timeout"], false),
        ] {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            let segment = "090000_300";
            let dir = journal
                .path()
                .join(format!("chronicle/{DAY}/default/{segment}"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("screen.jsonl"),
                "{\"timestamp\":\"2026-08-13T09:00:00Z\"}\n",
            )
            .unwrap();
            for (name, schedule, priority, output) in [
                ("sense", "segment", 1, "json"),
                ("screen", "segment", 2, "md"),
                ("entities:detection", "segment", 2, "json"),
                ("morning_briefing", "daily", 3, "json"),
            ] {
                let hook = if schedule == "daily" {
                    ",\"hook\":{\"pre\":\"morning_briefing\"}"
                } else {
                    ""
                };
                fs::write(crate::tests::fixture_talent_path(&ctx.talent_root, &ctx.apps_root, name), format!(
                    "{{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"{schedule}\",\"priority\":{priority},\"output\":\"{output}\"{hook}\n}}\n"
                )).unwrap();
            }
            let mut script = vec![
                ("sense".to_owned(), "sense_active_success"),
                ("entities:detection".to_owned(), "success"),
            ];
            script.extend(failures.iter().map(|action| ("screen".to_owned(), *action)));
            if reaches_daily {
                script.push(("morning_briefing".to_owned(), "daily_success"));
            }
            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_owned(),
                day: DAY.to_owned(),
                segment: segment.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(script),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());
            assert!(
                !blocked_segments(&ctx).unwrap().is_empty(),
                "{label}: fixture must need repair"
            );
            let mut run_log = log(journal.path());
            let runner = RecordingPhaseProcessRunner::new([
                PhaseProcessOutcome::Exited(0),
                PhaseProcessOutcome::Exited(0),
            ]);
            let result = run_with_phase_process(
                &ctx,
                &mut run_log,
                &ThinkArgs {
                    from_scratch: true,
                    ..ThinkArgs::default()
                },
                1,
                Some(Duration::from_secs(610)),
                &runner,
                &solstone_core_system::process::ChildLaunchContext::default(),
            )
            .unwrap();
            let dispatches = cortex.dispatched_uses.lock().unwrap();
            let screen_uses = dispatches
                .iter()
                .filter(|(name, _)| name == "screen")
                .collect::<Vec<_>>();
            assert_eq!(screen_uses.len(), failures.len(), "{label}");
            if screen_uses.len() == 2 {
                assert_ne!(screen_uses[0].1, screen_uses[1].1, "{label}");
            }
            assert_eq!(
                dispatches
                    .iter()
                    .filter(|(name, _)| name == "entities:detection")
                    .count(),
                1,
                "{label}: retain sibling"
            );
            assert_eq!(
                dispatches
                    .iter()
                    .any(|(name, _)| name == "morning_briefing"),
                reaches_daily,
                "{label}: actual daily dispatch; result={result:?}; phases={:?}; blockers={:?}",
                lifecycle_rows(journal.path(), "phase.complete"),
                blocked_segments(&ctx)
            );
            let daily = lifecycle_rows(journal.path(), "phase.complete")
                .into_iter()
                .find(|row| row["phase"] == "daily")
                .unwrap();
            if reaches_daily {
                assert_eq!(result.failed, 0, "{label}: {result:?}");
                assert!(
                    blocked_segments(&ctx).unwrap().is_empty(),
                    "real readiness scan must clear"
                );
                assert_ne!(daily.get("skipped"), Some(&Value::Bool(true)));
                assert_eq!(daily["success"], true);
            } else {
                assert!(result.failed != 0, "{label}: keep failure");
                assert!(
                    !blocked_segments(&ctx).unwrap().is_empty(),
                    "{label}: the failed screen talent leaves its segment unthought"
                );
                assert_eq!(daily["skipped"], true);
                assert_eq!(daily["reason_code"], SKIP_BLOCKED);
            }
            assert!(
                cortex.script.lock().unwrap().is_empty(),
                "{label}: consume exact script"
            );
        }
    }

    #[test]
    fn segment_composed_local_capacity_retry_and_skip_cases() {
        let seg_name = "090000_300";

        // Helper to set up segment dir and files
        let setup_segment = |journal: &std::path::Path| {
            for sub in [
                &format!("chronicle/{DAY}/{seg_name}"),
                &format!("chronicle/{DAY}/default/{seg_name}"),
            ] {
                let dir = journal.join(sub);
                fs::create_dir_all(&dir).unwrap();
                fs::write(
                    dir.join("screen.jsonl"),
                    "{\"timestamp\":\"2026-08-13T09:00:00Z\"}\n",
                )
                .unwrap();
            }
        };

        // Case 1: retryable local_capacity_exhausted then success (2 uses, failed == 0, skip None, both logs exist)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![
                    ("sense".into(), "retryable_capacity_exhausted"),
                    ("sense".into(), "sense_idle_success"),
                ]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 0);
            assert_eq!(result.success, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(dispatches.len(), 2);
            assert_eq!(dispatches[0].0, "sense");
            assert_eq!(dispatches[1].0, "sense");
            assert!(
                journal
                    .path()
                    .join("talents")
                    .join("sense")
                    .join(format!("{}.jsonl", dispatches[0].1))
                    .exists()
            );
            assert!(
                journal
                    .path()
                    .join("talents")
                    .join("sense")
                    .join(format!("{}.jsonl", dispatches[1].1))
                    .exists()
            );

            assert_eq!(result.failed, 0);
        }

        // Case 2: retry rejected / fails (no 3rd dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![
                    ("sense".into(), "retryable_capacity_exhausted"),
                    ("sense".into(), "retryable_capacity_exhausted"),
                ]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(dispatches.len(), 2, "must not attempt 3rd dispatch");

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 3: non-retryable reason (1 dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![("sense".into(), "non_retryable_error")]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(
                dispatches.len(),
                1,
                "non-retryable error must dispatch exactly once"
            );

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 4: local_capacity_exhausted with retryable absent (1 dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![("sense".into(), "capacity_exhausted_no_retryable")]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(
                dispatches.len(),
                1,
                "unspecified retryable must dispatch once"
            );

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 5: local_capacity_exhausted with retryable == false (1 dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![("sense".into(), "capacity_exhausted_retryable_false")]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(dispatches.len(), 1, "retryable: false must dispatch once");

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 6: timeout (1 dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![("sense".into(), "timeout")]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(dispatches.len(), 1, "timeout must dispatch once");

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 7: Non-terminal error event with UseEndState::Error (1 dispatch, skip Some)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![("sense".into(), "non_terminal_error")]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 1);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            assert_eq!(dispatches.len(), 1, "non-terminal error must dispatch once");

            // The failure stays reported; readiness, not this count, gates daily.
            assert_ne!(result.failed, 0);
        }

        // Case 8: sibling (screen retried and succeeds, entities:detection once, failed == 0)
        {
            let journal = tempdir().unwrap();
            let mut ctx = context(journal.path());
            setup_segment(journal.path());
            fs::write(
                ctx.talent_root.join("sense.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 1, \"output\": \"json\"\n}\n",
            )
            .unwrap();
            fs::write(
                ctx.talent_root.join("screen.md"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 2, \"output\": \"json\"\n}\n",
            )
            .unwrap();
            fs::write(
                crate::tests::fixture_talent_path(&ctx.talent_root, &ctx.apps_root, "entities:detection"),
                "{\n\"type\": \"generate\", \"max_output_tokens\": 1024, \"schedule\": \"segment\", \"priority\": 2, \"output\": \"json\"\n}\n",
            )
            .unwrap();

            let cortex = Arc::new(ScriptedSegmentCortex {
                journal: journal.path().to_path_buf(),
                day: DAY.to_owned(),
                segment: seg_name.to_owned(),
                dispatch_count: Mutex::new(0),
                script: Mutex::new(vec![
                    ("sense".into(), "sense_active_success"),
                    ("screen".into(), "retryable_capacity_exhausted"),
                    ("entities:detection".into(), "success"),
                    ("screen".into(), "success"),
                ]),
                dispatched_uses: Mutex::new(Vec::new()),
            });
            ctx = ctx.with_boundary(cortex.clone());

            let mut run_log = log(journal.path());
            let result = segment::run(
                &ctx,
                &mut run_log,
                seg_name,
                false,
                Some("default"),
                2,
                Some(Duration::from_secs(610)),
                false,
                &[],
            )
            .unwrap();

            assert_eq!(result.failed, 0);
            let dispatches = cortex.dispatched_uses.lock().unwrap().clone();
            let screen_dispatches = dispatches
                .iter()
                .filter(|(name, _)| name == "screen")
                .count();
            let entities_dispatches = dispatches
                .iter()
                .filter(|(name, _)| name == "entities:detection")
                .count();
            assert_eq!(screen_dispatches, 2, "screen must be retried once");
            assert_eq!(
                entities_dispatches, 1,
                "entities:detection must be dispatched once"
            );

            assert_eq!(result.failed, 0);
        }
    }
}

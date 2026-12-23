// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use jiff::civil::Date;
use jiff::{Span, Timestamp};
use serde_json::{Map, Value};
use solstone_core_cortex_client::{CortexRequest, TimedOutUse, UseEndState, read_use_events};
use solstone_core_format::segment::segment_start_and_end_seconds;
use solstone_core_journal_io::paths::{PathOrDay, read_day_segments};
use solstone_core_talent_config::{TalentConfig, get_output_path};

use crate::context::{DispatchFailure, ThinkContext};

/// Daily, weekly, and cadence all use the reference's 610-second batch deadline.
pub(crate) const DEFAULT_THINK_TIMEOUT: Duration = Duration::from_secs(610);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunFailure {
    pub(crate) source: String,
    pub(crate) terminal: Option<String>,
}

impl RunFailure {
    pub(crate) fn message(locale: Option<&str>, id: &'static str) -> Self {
        let render = |locale: &str| solstone_core_cli_copy::render_for(locale, id, &[]);
        Self::projected(
            render(solstone_core_cli_copy::ENGLISH),
            locale
                .filter(|&l| l != solstone_core_cli_copy::ENGLISH)
                .map(render),
        )
    }

    pub(crate) fn projected(source: String, terminal: Option<String>) -> Self {
        Self { source, terminal }
    }
    pub(crate) fn display(&self) -> &str {
        self.terminal.as_deref().unwrap_or(&self.source)
    }
}

#[cfg(test)]
impl std::ops::Deref for RunFailure {
    type Target = str;
    fn deref(&self) -> &str {
        &self.source
    }
}
#[cfg(test)]
impl std::fmt::Display for RunFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.source)
    }
}
impl From<String> for RunFailure {
    fn from(source: String) -> Self {
        Self {
            source,
            terminal: None,
        }
    }
}
impl From<&str> for RunFailure {
    fn from(source: &str) -> Self {
        Self::from(source.to_owned())
    }
}
impl AsRef<str> for RunFailure {
    fn as_ref(&self) -> &str {
        &self.source
    }
}
#[cfg(test)]
impl PartialEq<&str> for RunFailure {
    fn eq(&self, other: &&str) -> bool {
        self.source == *other
    }
}
#[cfg(test)]
impl PartialEq<String> for RunFailure {
    fn eq(&self, other: &String) -> bool {
        self.source == *other
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ModeResult {
    pub(crate) success: usize,
    pub(crate) failed: usize,
    pub(crate) timed_out: bool,
    pub(crate) failed_names: Vec<RunFailure>,
    /// Selected steps that failed without blocking the segment's completion.
    pub(crate) nonblocking_failed_names: Vec<String>,
    pub(crate) success_names: Vec<String>,
    pub(crate) skipped: usize,
    pub(crate) skipped_names: Vec<String>,
    pub(crate) applicable_units: BTreeSet<(String, Option<String>)>,
    /// Daily units that are terminal either from this invocation or a
    /// previously folded terminal record.
    pub(crate) terminal_units: BTreeSet<(String, Option<String>)>,
    /// Subset of [`Self::terminal_units`] whose deterministic failure cap
    /// made them terminal for daily-completion purposes.
    pub(crate) capped_units: BTreeSet<(String, Option<String>)>,
    /// A gating talent's provider refused with `blocking: true`: it is
    /// unusable for now, so a run going through many segments takes no more.
    pub(crate) provider_blocked: bool,
    /// Work deferred on local contention or dismissed as stale without testing
    /// a model provider: exits with `EXIT_EMPTY` (66 -> `"empty"`), which
    /// neither trips a closed `ThinkingRecovery` breaker nor resets an open one.
    pub(crate) deferred_exit: bool,
}

impl ModeResult {
    pub(crate) fn deferred_empty() -> Self {
        Self {
            deferred_exit: true,
            ..Self::default()
        }
    }
}

pub(crate) fn item_label(name: &str, facet: Option<&str>) -> String {
    facet.map_or_else(|| name.to_owned(), |facet| format!("{name}/{facet}"))
}

pub(crate) fn merge_mode_result(into: &mut ModeResult, from: ModeResult) {
    into.success += from.success;
    into.failed += from.failed;
    into.timed_out |= from.timed_out;
    into.failed_names.extend(from.failed_names);
    into.nonblocking_failed_names
        .extend(from.nonblocking_failed_names);
    into.success_names.extend(from.success_names);
    into.skipped += from.skipped;
    into.skipped_names.extend(from.skipped_names);
    into.applicable_units.extend(from.applicable_units);
    into.terminal_units.extend(from.terminal_units);
    into.capped_units.extend(from.capped_units);
    into.provider_blocked |= from.provider_blocked;
}

pub(crate) fn record_followup_failure(result: &mut ModeResult, label: &str, error: &str) {
    result.failed += 1;
    result
        .failed_names
        .push(format!("{label} ({error})").into());
}

/// The last terminal `"event":"error"` record in a durable use log, shared by
/// [`use_log_error`] and [`use_log_failure_detail`] so the two never disagree
/// about which event they are reading.
fn terminal_error_event(events: &[Value]) -> Option<&Value> {
    events.iter().rev().find(|event| {
        event.get("event").and_then(Value::as_str) == Some("error")
            && event
                .get("terminal")
                .and_then(Value::as_bool)
                .unwrap_or(true)
    })
}

fn use_log_error(journal: &Path, use_id: &str) -> Option<String> {
    let events = read_use_events(journal, use_id).ok()?;
    let event = terminal_error_event(&events)?;
    event
        .get("reason_code")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            event
                .get("error")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
}

/// Whether a use ended on a refusal its boundary marked `blocking`: the
/// provider is unusable, not merely failing on this input (`docs/GENERATE.md`).
pub(crate) fn use_log_blocking(journal: &Path, use_id: &str) -> bool {
    read_use_events(journal, use_id).is_ok_and(|events| {
        terminal_error_event(&events)
            .and_then(|event| event.get("blocking"))
            .and_then(Value::as_bool)
            == Some(true)
    })
}

/// The structured context a terminal use-log error carries beyond its
/// `reason_code`/`error` summary — e.g. `SchemaValidationFailed`'s per-field
/// jsonschema violations (`schema_validation`), or a refusal's `reason` /
/// `retryable` / `blocking` / `provider`. `use_log_error` above reduces the
/// same event to one canonical string for capping/attribution; this keeps
/// whatever else the worker recorded so a `talent.fail` row is explainable
/// without a session going and reading `~/journal/talents/<name>/<use_id>.jsonl`
/// by hand. Deliberately general — a new `RuntimeOutcome` field surfaces here
/// automatically, so this never needs a new per-failure-class extractor.
/// Measured 2026-09-21: `schema_validation` was captured at the source
/// (`solstone-core-talent-runtime`'s `emit_outcome`) and durably logged, but
/// nothing downstream ever read it back out, so `journal doctor`, the
/// chronicle `talent.fail` row and the day-index `error_message` all showed
/// only the generic string `"talent output failed schema validation"`.
pub(crate) fn use_log_failure_detail(journal: &Path, use_id: &str) -> Option<Value> {
    let events = read_use_events(journal, use_id).ok()?;
    let event = terminal_error_event(&events)?;
    let object = event.as_object()?;
    const SURFACED_ELSEWHERE: &[&str] = &[
        "event",
        "terminal",
        "name",
        "reason_code",
        "error",
        "ts",
        "use_id",
        "day",
    ];
    let mut detail = Map::new();
    for (key, value) in object {
        if !SURFACED_ELSEWHERE.contains(&key.as_str()) {
            detail.insert(key.clone(), value.clone());
        }
    }
    (!detail.is_empty()).then(|| Value::Object(detail))
}

pub(crate) fn timeout_cause(timeout: &TimedOutUse) -> &'static str {
    match timeout {
        TimedOutUse::LostAtDeadline { .. } => "lost",
        TimedOutUse::GenuineTimeout { .. } => "timeout",
    }
}

/// The durable use log is the authority on what a talent actually did.
///
/// A failed wait tells us nothing about any individual use, so attributing the
/// wait's failure to every pending one records work that already finished as
/// `wait_failed`. Measured on the owner's journal 2026-09-03: 17 of 327
/// `talent.fail` records were provably false, their outputs present on disk and
/// their own logs ending in `finish` — many a legitimate `no_input` skip.
fn use_log_terminal(journal: &Path, use_id: &str) -> Option<String> {
    let events = read_use_events(journal, use_id).ok()?;
    events.iter().rev().find_map(|event| {
        let name = event.get("event").and_then(Value::as_str)?;
        let terminal = event
            .get("terminal")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        (matches!(name, "finish" | "error") && terminal).then(|| name.to_owned())
    })
}

pub(crate) fn failure_cause(journal: &Path, use_id: &str, fallback: &str) -> String {
    if let Some(error) = use_log_error(journal, use_id) {
        return error;
    }
    fallback.to_owned()
}

pub(crate) fn wait_cause(journal: &Path, use_id: &str, fallback: &RunFailure) -> RunFailure {
    use_log_error(journal, use_id)
        .map(RunFailure::from)
        .unwrap_or_else(|| fallback.clone())
}

impl RunFailure {
    pub(crate) fn named(&self, label: &str) -> Self {
        Self::projected(
            named_failure(label, &self.source),
            self.terminal
                .as_ref()
                .map(|cause| named_failure(label, cause)),
        )
    }
}

pub(crate) fn named_failure(label: &str, cause: &str) -> String {
    format!("{label} ({cause})")
}

pub(crate) struct PendingUse {
    pub(crate) use_id: String,
    pub(crate) name: String,
    pub(crate) facet: Option<String>,
}

/// Mirrors `thinking.py:2058`: daily, weekly, and cadence use this persistence
/// shaping helper; segment, activity, and flush deliberately set output directly.
pub(crate) fn apply_output_persistence(
    config: &TalentConfig,
    request: &mut Map<String, Value>,
    force: bool,
) {
    if config.metadata.get("accumulate") == Some(&Value::Bool(true)) {
        return;
    }
    let declared_output = config.metadata.get("output").and_then(Value::as_str);
    let is_generate = config.metadata.get("type").and_then(Value::as_str) == Some("generate");
    if is_generate || declared_output.is_some() {
        request.insert(
            "output".to_owned(),
            Value::String(declared_output.unwrap_or("md").to_owned()),
        );
        if force {
            request.insert("refresh".to_owned(), Value::Bool(true));
        }
    }
}

pub(crate) fn grouped(configs: Vec<TalentConfig>) -> BTreeMap<i64, Vec<TalentConfig>> {
    let mut groups = BTreeMap::new();
    for config in configs {
        groups
            .entry(
                config
                    .metadata
                    .get("priority")
                    .and_then(Value::as_i64)
                    .unwrap_or(0),
            )
            .or_insert_with(Vec::new)
            .push(config);
    }
    for configs in groups.values_mut() {
        configs.sort_by(|left, right| left.key.cmp(&right.key));
    }
    groups
}

/// Python's `fnmatch.fnmatch` equivalent for `exclude_streams` metadata.
pub(crate) fn excluded(config: &TalentConfig, stream: Option<&str>) -> bool {
    let Some(stream) = stream else {
        return false;
    };
    config
        .metadata
        .get("exclude_streams")
        .and_then(Value::as_array)
        .is_some_and(|patterns| {
            patterns.iter().filter_map(Value::as_str).any(|pattern| {
                glob::Pattern::new(pattern).is_ok_and(|pattern| pattern.matches(stream))
            })
        })
}

pub(crate) fn runtime() -> Result<tokio::runtime::Runtime, String> {
    // Wait talks to Callosum over a Unix socket. Time-only is enough for the
    // claim poll, and then UnixStream::connect panics: "IO is disabled".
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| error.to_string())
}

pub(crate) fn dispatch(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    config: &TalentConfig,
    schedule: &str,
    facet: Option<&str>,
    force: bool,
    extra: Map<String, Value>,
) -> Result<PendingUse, DispatchFailure> {
    dispatch_prepared(
        context,
        runtime,
        config,
        DispatchSettings {
            schedule,
            facet,
            force,
            extra,
        },
        &mut |_| Ok(()),
    )
}

pub(crate) struct DispatchSettings<'a> {
    pub schedule: &'a str,
    pub facet: Option<&'a str>,
    pub force: bool,
    pub extra: Map<String, Value>,
}

/// The first day of the Sunday–Saturday week a weekly reflection covers: the
/// week ending on the last Saturday on or before the think day, unless that
/// Saturday has not ended when the run starts, in which case the week before.
///
/// The scheduled Sunday run thinks about yesterday, a Saturday that has ended,
/// so it covers the week that just ended. A run started on a Saturday for that
/// same Saturday takes the previous week, which the reflection runtime accepts
/// only once its last day is before today.
pub(crate) fn snap_weekly_reflection_start(context: &ThinkContext) -> String {
    let day = solstone_core_time::parse_day(&context.day).expect("validated day");
    let now = Timestamp::from_millisecond(context.now_ms).unwrap_or_else(|_| Timestamp::now());
    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(&context.journal))
        .date();
    solstone_core_time::day_key(weekly_reflection_start(day, today))
}

fn weekly_reflection_start(day: Date, today: Date) -> Date {
    let days_back = |date: Date, days: i64| {
        date.checked_sub(Span::new().days(days))
            .expect("a week start is a real date")
    };
    let days_since_saturday = (day.weekday().to_sunday_zero_offset() + 1) % 7;
    let mut end = days_back(day, i64::from(days_since_saturday));
    if end >= today {
        end = days_back(end, 7);
    }
    days_back(end, 6)
}

pub(crate) fn dispatch_prepared(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    config: &TalentConfig,
    settings: DispatchSettings<'_>,
    prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
) -> Result<PendingUse, DispatchFailure> {
    let DispatchSettings {
        schedule,
        facet,
        force,
        extra,
    } = settings;
    let mut request = extra;
    request
        .entry("day".to_owned())
        .or_insert_with(|| Value::String(context.day.clone()));
    request.insert("schedule".to_owned(), Value::String(schedule.to_owned()));
    let mut env = Map::from_iter([(
        "SOL_DAY".to_owned(),
        request
            .get("day")
            .cloned()
            .unwrap_or_else(|| Value::String(context.day.clone())),
    )]);
    if let Some(facet) = facet {
        request.insert("facet".to_owned(), Value::String(facet.to_owned()));
        env.insert("SOL_FACET".to_owned(), Value::String(facet.to_owned()));
    }
    request.insert("env".to_owned(), Value::Object(env));
    apply_output_persistence(config, &mut request, force);
    if schedule == "weekly" && config.key == "weekly_reflection" {
        let week_start = snap_weekly_reflection_start(context);
        request.insert("day".to_owned(), Value::String(week_start.clone()));
        request.insert("output".to_owned(), Value::String("md".to_owned()));
        request.insert(
            "output_path".to_owned(),
            Value::String(
                context
                    .journal
                    .join("reflections")
                    .join("weekly")
                    .join(format!("{week_start}.md"))
                    .display()
                    .to_string(),
            ),
        );
        if let Some(env) = request.get_mut("env").and_then(Value::as_object_mut) {
            env.insert("SOL_DAY".to_owned(), Value::String(week_start));
        }
    }
    if let Some(format) = request.get("output").and_then(Value::as_str)
        && !request.contains_key("output_path")
    {
        request.insert(
            "output_path".to_owned(),
            Value::String(
                get_output_path(
                    &context.day_dir,
                    &config.key,
                    None,
                    Some(format),
                    facet,
                    None,
                )
                .display()
                .to_string(),
            ),
        );
    }
    let prompt = if config.metadata.get("type").and_then(Value::as_str) == Some("generate") {
        String::new()
    } else if schedule == "cadence" {
        // Source-derived, not measured: thinking.py:3012-3025 gives cadence
        // untyped activity talents their own prompt form, without a day summary.
        format!(
            "Running cadence task for {}.",
            iso_day(&context.day).unwrap_or_else(|| context.day.clone())
        )
    } else if let Some(facet) = facet {
        // Source-derived, not measured: thinking.py:2134/2294 and
        // 2606/2728-2730 retain the facet context and input summary.
        format!(
            "Processing facet '{facet}' for {}: {}. Use get_facet('{facet}') to load context.",
            iso_day(&context.day).unwrap_or_else(|| context.day.clone()),
            day_input_summary(&context.day_dir),
        )
    } else {
        // Source-derived, not measured: thinking.py:2134/2425 and
        // 2606/2836 include the day's recording summary for scheduled work.
        format!(
            "Running scheduled task for {}: {}.",
            iso_day(&context.day).unwrap_or_else(|| context.day.clone()),
            day_input_summary(&context.day_dir),
        )
    };
    let request = CortexRequest::new(prompt, config.key.clone()).with_config(request);
    let reserved = request
        .config
        .get("daily_reserved_use_id")
        .and_then(Value::as_str);
    let use_id = context
        .cortex
        .dispatch_prepared(runtime, &request, reserved, prepare)?;
    Ok(PendingUse {
        use_id,
        name: config.key.clone(),
        facet: facet.map(ToOwned::to_owned),
    })
}

fn iso_day(day: &str) -> Option<String> {
    solstone_core_time::parse_day(day).map(|day| day.strftime("%Y-%m-%d").to_string())
}

fn day_input_summary(day_dir: &std::path::Path) -> String {
    let listed = read_day_segments(day_dir, PathOrDay::Directory(day_dir), |_| true);
    let listed = listed.unwrap_or_default();
    // A body window is a record of the body, not a recording: it adds no time
    // here, as it adds none to the day's other inputs. A recording the owner
    // deleted keeps its folder, with only a marker in it.
    let segments = (listed.segments.iter())
        .filter(|segment| {
            !solstone_core_segment::owner_deleted(segment.path()).unwrap_or(false)
                && !solstone_core_segment::is_body_only_segment(segment)
        })
        .map(|segment| segment.key())
        .collect::<Vec<_>>();
    // Count each segment only up to the end of its own day, so a long segment
    // never adds the next morning to this day's total.
    let total_seconds = segments
        .iter()
        .filter_map(|segment| segment_start_and_end_seconds(segment))
        .map(|(times, end)| {
            end.saturating_sub(
                u64::from(times.hour) * 3_600
                    + u64::from(times.minute) * 60
                    + u64::from(times.second),
            )
        })
        .sum::<u64>();
    let unread = if listed.unread.is_empty() {
        ""
    } else {
        ", and some recordings couldn't be read"
    };
    if segments.is_empty() {
        return if unread.is_empty() {
            "No recordings".to_owned()
        } else {
            "Some recordings couldn't be read".to_owned()
        };
    }
    let duration = if total_seconds < 60 {
        format!("~{total_seconds} seconds")
    } else if total_seconds < 3_600 {
        format!("~{} minutes", (total_seconds as f64 / 60.0).round() as u64)
    } else {
        format!("~{:.1} hours", total_seconds as f64 / 3_600.0)
    };
    let count = segments.len();
    if count < 5 || total_seconds < 1_800 {
        format!(
            "Light activity: {count} segment{}, {duration}{unread}",
            if count == 1 { "" } else { "s" }
        )
    } else {
        format!("{count} segments, {duration}{unread}")
    }
}

/// Segment, activity, and flush intentionally own their output fields.  The
/// reference's `thinking.py:2058` limits `apply_output_persistence` to daily,
/// weekly, and cadence, so these callers must not use it.
pub(crate) fn dispatch_direct(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    name: &str,
    prompt: String,
    config: Map<String, Value>,
    facet: Option<&str>,
) -> Result<PendingUse, DispatchFailure> {
    let request = CortexRequest::new(prompt, name.to_owned()).with_config(config);
    let use_id = context.cortex.dispatch(runtime, &request)?;
    Ok(PendingUse {
        use_id,
        name: name.to_owned(),
        facet: facet.map(ToOwned::to_owned),
    })
}

/// Per-use drain result visible to a mode-local observer. Fail carries the
/// canonical `state` string for a run-log terminal; accounting stays in the drain.
/// Per-use drain result visible to a mode-local observer.
///
/// `Fail` carries the canonical `state` string **and the cause that was already computed for
/// the operator-facing name**. The cause used to be re-read from the use log by each consumer,
/// which is a race: a failure recorded before that log's terminal event is flushed falls back
/// to the state word and writes `reason_code=error`, losing a reason the process already knew.
/// Observed on the owner's journal 2026-09-03 — the same failure on the same segment recorded
/// `error` at 23:19 and `context_window_exceeded` at 23:44 with identical use logs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DrainOutcome {
    Finish,
    Fail {
        state: &'static str,
        cause: Option<String>,
    },
}

impl DrainOutcome {
    pub(crate) fn fail(state: &'static str, cause: impl Into<String>) -> Self {
        Self::Fail {
            state,
            cause: Some(cause.into()),
        }
    }
}

/// Shared equivalent of `_drain_priority_batch` (`thinking.py:991-1042`).
/// The client policy is `think()` and its explicit outcome deadline is 610 seconds.
/// Every mode now supplies its own observer (`daily`/`segment`/`activity`/`cadence`/
/// `weekly` all log `talent.complete`/`talent.fail` per item as of 2026-09-21), so
/// there is no remaining no-op-observer wrapper here -- call this directly with
/// `&mut |_, _| {}` where a caller genuinely has nothing to log.
pub(crate) fn drain_with_deadline_observed(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    pending: Vec<PendingUse>,
    deadline: Option<Duration>,
    observer: &mut dyn FnMut(&PendingUse, DrainOutcome),
) -> ModeResult {
    drain_with_failure_policy(context, runtime, pending, deadline, observer, &|_| true)
}

/// Keep every terminal observation while letting the caller identify enrichment
/// failures that do not block its completion contract.
pub(crate) fn drain_with_failure_policy(
    context: &ThinkContext,
    runtime: &tokio::runtime::Runtime,
    pending: Vec<PendingUse>,
    deadline: Option<Duration>,
    observer: &mut dyn FnMut(&PendingUse, DrainOutcome),
    failure_blocks: &dyn Fn(&PendingUse) -> bool,
) -> ModeResult {
    let mut result = ModeResult::default();
    if pending.is_empty() {
        return result;
    }
    let use_ids = pending
        .iter()
        .map(|item| item.use_id.clone())
        .collect::<Vec<_>>();
    match context.cortex.wait_detail(runtime, &use_ids, deadline) {
        Ok(report) => {
            for item in pending {
                let label = item_label(&item.name, item.facet.as_deref());
                if let Some(timeout) = report
                    .timed_out
                    .iter()
                    .find(|timeout| timeout.use_id() == item.use_id)
                {
                    let cause =
                        failure_cause(&context.journal, &item.use_id, timeout_cause(timeout));
                    if failure_blocks(&item) {
                        result.failed += 1;
                        result.timed_out = true;
                        result
                            .failed_names
                            .push(named_failure(&label, &cause).into());
                    }
                    observer(&item, DrainOutcome::fail(timeout_cause(timeout), cause));
                    continue;
                }
                match report.completed.get(&item.use_id) {
                    Some(completion) if completion.end_state == UseEndState::Finish => {
                        result.success += 1;
                        result.success_names.push(label);
                        observer(&item, DrainOutcome::Finish);
                    }
                    Some(completion) => {
                        let cause = failure_cause(
                            &context.journal,
                            &item.use_id,
                            completion.end_state.as_str(),
                        );
                        if failure_blocks(&item) {
                            result.failed += 1;
                            result
                                .failed_names
                                .push(named_failure(&label, &cause).into());
                        }
                        observer(
                            &item,
                            DrainOutcome::fail(completion.end_state.as_str(), cause),
                        );
                    }
                    None => {
                        let cause = failure_cause(&context.journal, &item.use_id, "unknown");
                        if failure_blocks(&item) {
                            result.failed += 1;
                            result
                                .failed_names
                                .push(named_failure(&label, &cause).into());
                        }
                        observer(&item, DrainOutcome::fail("missing_completion", cause));
                    }
                }
            }
        }
        // The wait error was previously dropped on the floor and every pending use was
        // reported as `(unavailable)` — the literal fallback for "no reason known". That
        // renders "we don't know" as if it were a cause: an operator reading
        // `documents (unavailable)` cannot tell a blocked runtime from a dead socket from a
        // read failure, and nothing else records it. Keep the error and let `failure_cause`
        // consult the same sources the completion arms already use, falling back to the
        // wait error itself rather than a word that says nothing.
        Err(error) => {
            let wait_error = error.failure(context);
            for item in pending {
                let label = item_label(&item.name, item.facet.as_deref());
                // Ask each use's own log what happened rather than blaming the wait
                // on all of them. A use that already finished durably is a success
                // whatever the wait did afterwards.
                if use_log_terminal(&context.journal, &item.use_id).as_deref() == Some("finish") {
                    // Recording the truth is strictly better than the
                    // false failure it replaces, and regresses nothing.
                    result.success += 1;
                    result.success_names.push(label);
                    observer(&item, DrainOutcome::Finish);
                    continue;
                }
                let cause = wait_cause(&context.journal, &item.use_id, &wait_error);
                if failure_blocks(&item) {
                    result.failed += 1;
                    result.failed_names.push(cause.named(&label));
                }
                observer(&item, DrainOutcome::fail("wait_failed", cause.source));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::{
        day_input_summary, failure_cause, named_failure, use_log_failure_detail, use_log_terminal,
    };

    #[test]
    fn day_input_summary_counts_a_long_segment_only_to_the_end_of_its_day() {
        let day = tempfile::tempdir().expect("day directory");
        fs::create_dir_all(day.path().join("device_mobile-segment/201347_42324"))
            .expect("segment directory");
        assert_eq!(
            day_input_summary(day.path()),
            "Light activity: 1 segment, ~3.8 hours"
        );
    }

    #[test]
    fn day_input_summary_counts_no_time_for_body_windows() {
        let day = tempfile::tempdir().expect("day directory");
        fs::create_dir_all(day.path().join("default/090000_300")).expect("segment directory");
        for key in ["090000_3600", "000000_86400", "100000_300"] {
            let window = day.path().join("import.apple_health").join(key);
            fs::create_dir_all(&window).expect("window directory");
            fs::write(window.join("body.jsonl"), "{}\n").expect("body file");
        }
        assert_eq!(
            day_input_summary(day.path()),
            "Light activity: 1 segment, ~5 minutes"
        );
    }

    #[cfg(unix)]
    #[test]
    fn day_input_summary_says_when_some_recordings_couldnt_be_read() {
        use std::os::unix::fs::PermissionsExt;
        let day = tempfile::tempdir().expect("day directory");
        let phone = day.path().join("phone");
        fs::create_dir_all(phone.join("090000_300")).expect("segment directory");
        let shut = || {
            fs::set_permissions(&phone, fs::Permissions::from_mode(0o000)).expect("shut");
            assert!(fs::read_dir(&phone).is_err(), "run without root");
            let summary = day_input_summary(day.path());
            fs::set_permissions(&phone, fs::Permissions::from_mode(0o755)).expect("open");
            summary
        };
        assert_eq!(shut(), "Some recordings couldn't be read");
        fs::create_dir_all(day.path().join("desk/100000_300")).expect("segment directory");
        assert_eq!(
            shut(),
            "Light activity: 1 segment, ~5 minutes, and some recordings couldn't be read"
        );
        assert_eq!(
            day_input_summary(day.path()),
            "Light activity: 2 segments, ~10 minutes"
        );
    }

    #[test]
    fn day_input_summary_leaves_out_recordings_the_owner_deleted() {
        let day = tempfile::tempdir().expect("day directory");
        for key in ["090000_300", "100000_600", "110000_1200"] {
            fs::create_dir_all(day.path().join("default").join(key)).expect("segment directory");
        }
        fs::write(day.path().join("default/100000_600/tombstone.json"), "{}").expect("tombstone");
        fs::create_dir(day.path().join("default/.removing_110000_1200")).expect("staged removal");
        assert_eq!(
            day_input_summary(day.path()),
            "Light activity: 1 segment, ~5 minutes"
        );
    }

    fn write_blocked_local_runtime(journal: &std::path::Path) {
        let path = journal.join("health/providers/runtime/local.json");
        fs::create_dir_all(path.parent().expect("runtime directory")).expect("runtime directory");
        fs::write(
            path,
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "provider": "local",
                "revision": 1,
                "phase": "artifact-not-ready",
                "reason_code": "manifest-missing",
                "detail": {},
                "desired_fingerprint_sha256": null,
                "incarnation": null,
                "generation": 0,
                "attempt": 0,
                "process": null,
                "updated_at": null,
                "display_deadline_at": null,
                "owner": null
            }))
            .expect("runtime record"),
        )
        .expect("write runtime record");
    }

    fn write_use_start(journal: &std::path::Path, use_id: &str, provider: &str) {
        let use_log = journal
            .join("talents/timeline--segment_summary")
            .join(format!("{use_id}.jsonl"));
        fs::create_dir_all(use_log.parent().expect("use log directory"))
            .expect("use log directory");
        fs::write(
            use_log,
            format!(
                "{{\"event\":\"start\",\"use_id\":\"{use_id}\",\"provider\":\"{provider}\"}}\n"
            ),
        )
        .expect("write use log");
    }

    // AC: the use log is the authority on what a talent actually did, so a wait failure
    // cannot be attributed to a use whose own log already ended in `finish`. Measured on
    // the owner's journal 2026-09-03: 17 of 327 `talent.fail` records were provably false
    // this way, every output present on disk.
    #[test]
    fn use_log_terminal_reports_the_uses_own_outcome() {
        let journal = tempfile::tempdir().expect("journal");
        let dir = journal.path().join("talents/sense");
        fs::create_dir_all(&dir).expect("use log directory");

        // nothing written yet -- the wait failure is all we know
        assert_eq!(use_log_terminal(journal.path(), "use-none"), None);

        // a use that finished, including the legitimate skip shape that dominated the
        // false failures on the owner's journal
        fs::write(
            dir.join("use-finish.jsonl"),
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-finish\"}\n",
                "{\"event\":\"finish\",\"use_id\":\"use-finish\",\"skip_reason\":\"no_input\"}\n",
            ),
        )
        .expect("write use log");
        assert_eq!(
            use_log_terminal(journal.path(), "use-finish").as_deref(),
            Some("finish")
        );

        // a use that genuinely failed stays a failure
        fs::write(
            dir.join("use-error.jsonl"),
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-error\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-error\",\"error\":\"boom\"}\n",
            ),
        )
        .expect("write use log");
        assert_eq!(
            use_log_terminal(journal.path(), "use-error").as_deref(),
            Some("error")
        );

        // a start with no terminal event yields nothing to attribute
        fs::write(
            dir.join("use-open.jsonl"),
            "{\"event\":\"start\",\"use_id\":\"use-open\"}\n",
        )
        .expect("write use log");
        assert_eq!(use_log_terminal(journal.path(), "use-open"), None);
    }

    // AC: when nothing else knows why a use failed, the caller's fallback is reported --
    // not a generic word. The wait-failure arm of `drain_with_deadline_observed` relies on
    // this to surface the real cortex error instead of the literal "unavailable", which
    // rendered "we don't know" as though it were a cause.
    #[test]
    fn failure_cause_reports_the_callers_fallback_when_nothing_else_knows() {
        let journal = tempfile::tempdir().expect("journal");
        assert_eq!(
            failure_cause(
                journal.path(),
                "1788358659849",
                "wait failed: Dispatch(Closed)"
            ),
            "wait failed: Dispatch(Closed)"
        );
        assert_eq!(
            named_failure("documents", "wait failed: Dispatch(Closed)"),
            "documents (wait failed: Dispatch(Closed))"
        );
    }

    #[test]
    fn failed_use_reason_precedes_unrelated_blocked_local_runtime() {
        let journal = tempfile::tempdir().expect("journal");
        write_blocked_local_runtime(journal.path());
        let use_log = journal
            .path()
            .join("talents/timeline--segment_summary/use-1.jsonl");
        fs::create_dir_all(use_log.parent().expect("use log directory"))
            .expect("use log directory");
        fs::write(
            use_log,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-1\",\"provider\":\"google\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-1\",",
                "\"reason_code\":\"incomplete_json_length\",",
                "\"error\":\"generate hook failed\"}\n"
            ),
        )
        .expect("write use log");

        assert_eq!(
            failure_cause(journal.path(), "use-1", "error"),
            "incomplete_json_length"
        );
    }

    // AC: 2026-09-21, a real suze `morning_briefing` failure. reason_code alone
    // (`schema_validation_failed`) told an operator nothing about which field the model
    // got wrong; the jsonschema errors were captured at the source and durably logged,
    // but nothing downstream ever read them back out. `use_log_failure_detail` is the fix
    // — it must surface the structured `schema_validation` value, while `failure_cause`
    // keeps returning the bare reason_code unchanged (capping/canonicalization key on it).
    #[test]
    fn use_log_failure_detail_surfaces_schema_validation_errors() {
        let journal = tempfile::tempdir().expect("journal");
        let dir = journal.path().join("talents/morning_briefing");
        fs::create_dir_all(&dir).expect("use log directory");
        fs::write(
            dir.join("use-schema.jsonl"),
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-schema\",\"provider\":\"local\"}\n",
                "{\"event\":\"error\",\"terminal\":true,\"name\":\"morning_briefing\",",
                "\"error\":\"talent output failed schema validation\",",
                "\"schema_validation\":{\"valid\":false,\"errors\":[{\"path\":\"/your_day/5/time\",",
                "\"constraint\":\"pattern\",\"message\":\"bad time\"}]},",
                "\"reason_code\":\"schema_validation_failed\"}\n",
            ),
        )
        .expect("write use log");

        assert_eq!(
            failure_cause(journal.path(), "use-schema", "error"),
            "schema_validation_failed"
        );
        let detail = use_log_failure_detail(journal.path(), "use-schema")
            .expect("schema_validation detail must surface");
        assert_eq!(
            detail["schema_validation"]["errors"][0]["path"],
            "/your_day/5/time"
        );
        // Fields already surfaced through reason_code/error/name/etc. must not be
        // duplicated into detail.
        assert!(detail.get("reason_code").is_none());
        assert!(detail.get("error").is_none());
        assert!(detail.get("name").is_none());
    }

    // AC: a plain reason_code/error terminal (the common case) carries nothing beyond
    // what `failure_cause` already returns, so there is no empty `{}` detail blob to
    // write into every ordinary `talent.fail` row.
    #[test]
    fn use_log_failure_detail_is_none_when_the_terminal_carries_nothing_extra() {
        let journal = tempfile::tempdir().expect("journal");
        write_use_start(journal.path(), "use-plain", "local");
        let use_log = journal
            .path()
            .join("talents/timeline--segment_summary/use-plain.jsonl");
        let mut existing = fs::read_to_string(&use_log).expect("read use log");
        existing.push_str(
            "{\"event\":\"error\",\"terminal\":true,\"use_id\":\"use-plain\",\"error\":\"boom\",\"reason_code\":\"unknown\"}\n",
        );
        fs::write(&use_log, existing).expect("write use log");

        assert_eq!(use_log_failure_detail(journal.path(), "use-plain"), None);
    }

    #[test]
    fn use_log_failure_detail_is_none_with_no_use_log() {
        let journal = tempfile::tempdir().expect("journal");
        assert_eq!(use_log_failure_detail(journal.path(), "use-missing"), None);
    }

    #[test]
    fn blocked_local_runtime_does_not_relabel_byo_timeout_without_terminal_error() {
        let journal = tempfile::tempdir().expect("journal");
        write_blocked_local_runtime(journal.path());
        write_use_start(journal.path(), "use-google", "google");

        assert_eq!(
            failure_cause(journal.path(), "use-google", "timeout"),
            "timeout"
        );
    }

    #[test]
    fn blocked_local_runtime_does_not_replace_provider_neutral_local_timeout() {
        let journal = tempfile::tempdir().expect("journal");
        write_blocked_local_runtime(journal.path());
        write_use_start(journal.path(), "use-local", "local");

        assert_eq!(
            failure_cause(journal.path(), "use-local", "timeout"),
            "timeout"
        );
    }

    #[test]
    fn nonterminal_use_error_does_not_replace_timeout_cause() {
        let journal = tempfile::tempdir().expect("journal");
        let use_log = journal
            .path()
            .join("talents/timeline--segment_summary/use-transient.jsonl");
        fs::create_dir_all(use_log.parent().expect("use log directory"))
            .expect("use log directory");
        fs::write(
            use_log,
            concat!(
                "{\"event\":\"start\",\"use_id\":\"use-transient\"}\n",
                "{\"event\":\"error\",\"use_id\":\"use-transient\",",
                "\"terminal\":false,\"reason_code\":\"retryable_transport\"}\n"
            ),
        )
        .expect("write use log");

        assert_eq!(
            failure_cause(journal.path(), "use-transient", "timeout"),
            "timeout"
        );
    }
}

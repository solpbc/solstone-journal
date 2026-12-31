// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded cross-day backlog fold for thinking health.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use serde_json::Value;

use crate::progress::{fold_pending_facet_routing, fold_segment_progress};
use crate::read::read_day_records;
use crate::source::day_is_complete_with_routing;
use crate::terminal::fold_terminal_records_ref;
use crate::{
    BACKLOG_STATE_COMPLETE, BACKLOG_STATE_PENDING, BACKLOG_STATE_STUCK, BACKLOG_STATE_UNKNOWN,
    BacklogDay, BacklogError, BacklogUnit, BacklogView, CappedDailySummary, CappedDailyUnit,
    HealthError, HealthEvent, HealthLogSource, IndexerPhase, MODALITY_INPUT_AGED_MS,
    NO_SENSE_COMPLETE_AGED_MS, REASON_CATCHUP_BACKOFF, REASON_CORRUPT_RAW, REASON_FAILING_STEP,
    REASON_SEGMENT_REPAIR_DEGRADED, REASON_SEGMENT_REPAIR_PROGRESSING, REASON_SEGMENT_REPAIR_STUCK,
    REASON_SEGMENT_REPAIR_UNKNOWN, RunLogRecord, SEGMENT_REPAIR_STATUS_DEGRADED,
    SEGMENT_REPAIR_STATUS_PROGRESSING, SEGMENT_REPAIR_STATUS_STUCK, SEGMENT_REPAIR_STATUS_UNKNOWN,
    SENSED_TERMINAL_STATES, STUCK_FAIL_THRESHOLD, SegmentInput, SegmentProgress,
    SegmentRepairSummary, SegmentSource, TerminalEvent, TerminalState, TerminalUnit,
    UnfinishedActivities, WHY_CORRUPT_RAW, WHY_FAILED, WHY_NEVER_ATTEMPTED,
    WHY_NO_SENSE_COMPLETE_AGED, WHY_SENSED_NOT_THOUGHT, classify_segment_completion,
    lookup_segment_progress, read_backoff_summary, read_segment_repair_attempted,
    read_segment_repair_summary, scan_day, segment_fully_sensed, segment_fully_thought,
    segment_requires_processing,
};

/// Known limit: Indexer phase completion rows outside the inspected backlog window are invisible to this fold.
fn record_indexer_candidate(
    indexer_winner: &mut Option<((i64, String, usize), IndexerPhase)>,
    day: &str,
    index: usize,
    record: &RunLogRecord,
) {
    if let HealthEvent::PhaseComplete(payload) = &record.event
        && payload.phase.as_deref() == Some("indexer")
    {
        if payload.extensions.get("skipped") == Some(&Value::Bool(true)) {
            return;
        }
        if let Some(Value::Bool(success)) = payload.extensions.get("success") {
            let reason_code = payload.reason_code.clone().filter(|s| !s.is_empty());
            let candidate = IndexerPhase {
                success: *success,
                reason_code,
                run_started_at_ms: record.ts,
            };
            let key = (record.ts, day.to_owned(), index);
            match indexer_winner {
                Some((best_key, _)) if *best_key >= key => {}
                _ => *indexer_winner = Some((key, candidate)),
            }
        }
    }
}

/// Return a bounded, read-only cross-day processing backlog report.
///
/// Known limit: Indexer phase completion rows outside the inspected backlog window are invisible to this fold.
/// Known limit: An unfinished activity unit is cleared only by a later talent.complete for that same unit, even if the activity is later hidden or removed.
pub fn read_backlog_view<H: HealthLogSource, S: SegmentSource>(
    health_source: &H,
    segment_source: &S,
    journal: &Path,
    window: usize,
    now: Timestamp,
) -> Result<BacklogView, HealthError> {
    let pass = solstone_core_system::daily_coverage::DailyCoveragePass::load(journal);
    read_backlog_view_using(
        health_source,
        segment_source,
        journal,
        window,
        now,
        &|day| match &pass {
            Ok(pass) => pass.read_day(journal, day),
            Err(error) => Err(error.clone()),
        },
    )
}

/// Read coverage from the same packaged talents the calling runtime executes.
/// Embedded hosts cannot discover these beside the operating system executable.
pub fn read_backlog_view_with_roots<H: HealthLogSource, S: SegmentSource>(
    health_source: &H,
    segment_source: &S,
    journal: &Path,
    window: usize,
    now: Timestamp,
    talent_root: &Path,
    apps_root: &Path,
) -> Result<BacklogView, HealthError> {
    let pass = solstone_core_system::daily_coverage::DailyCoveragePass::load_with_roots(
        journal,
        talent_root,
        apps_root,
    );
    read_backlog_view_using(
        health_source,
        segment_source,
        journal,
        window,
        now,
        &|day| match &pass {
            Ok(pass) => pass.read_day(journal, day),
            Err(error) => Err(error.clone()),
        },
    )
}

fn read_backlog_view_using<H: HealthLogSource, S: SegmentSource>(
    health_source: &H,
    segment_source: &S,
    journal: &Path,
    window: usize,
    now: Timestamp,
    read_coverage: &dyn Fn(
        &str,
    )
        -> Result<solstone_core_system::daily_coverage::DailyCoverage, String>,
) -> Result<BacklogView, HealthError> {
    // A day holding only calendar notes or body records holds nothing the owner
    // did, so it is never pending. Sort descending first so only the newest
    // window is inspected instead of every historical day in the chronicle.
    let mut all_days = solstone_core_journal_io::day_dirs(journal)?
        .into_keys()
        .collect::<Vec<_>>();
    all_days.sort_by(|left, right| right.cmp(left));
    let days = all_days
        .into_iter()
        .filter(|day| !solstone_core_segment::day_holds_nothing_the_owner_did(journal, day))
        .take(window)
        .collect::<Vec<_>>();

    let mut backlog_days = Vec::new();
    let mut errors = Vec::new();
    let mut malformed_line_count = 0;
    // Known limit: Indexer phase completion rows outside the inspected backlog window are invisible to this fold.
    let mut indexer_winner: Option<((i64, String, usize), IndexerPhase)> = None;

    // Each day's coverage is computed once and reused by the classification
    // pass below.  Reading it twice per day was the whole of this view's cost.
    let mut coverage_by_day: BTreeMap<
        String,
        Result<solstone_core_system::daily_coverage::DailyCoverage, String>,
    > = BTreeMap::new();
    for day in days {
        let repair = read_segment_repair_summary(journal, &day);
        let repair_attempted = read_segment_repair_attempted(journal, &day);
        let coverage = read_coverage(&day);
        // Routing, terminal state and segment progress observe the same ordered
        // log rows. Only read routing when the markers and coverage admit it.
        let mut records = None;
        let completeness = day_is_complete_with_routing(journal, &day, coverage.as_ref(), || {
            if !health_source.is_journal_log(journal) {
                let routing = crate::read_pending_facet_routing(
                    &crate::FilesystemHealthLogSource::new(journal),
                    &day,
                )?;
                return Ok(routing.malformed_line_count == 0 && routing.value.is_empty());
            }
            let scanned = read_day_records(health_source, &day)?;
            let clear = scanned.malformed_line_count == 0
                && fold_pending_facet_routing(&scanned.value).is_empty();
            records = Some(scanned);
            Ok(clear)
        });
        let day_records = || {
            records
                .map(Ok)
                .unwrap_or_else(|| read_day_records(health_source, &day))
        };
        coverage_by_day.insert(day.clone(), coverage);
        match completeness {
            Ok(true) => {
                let (mut day_value, _) =
                    match complete_backlog_day(health_source, &day, repair.as_ref()) {
                        Ok(v) => v,
                        Err(error) => {
                            let failed = unknown_day(&day, "capped_daily", error);
                            errors.push(failed.error.clone().expect("unknown day has error"));
                            backlog_days.push(failed);
                            continue;
                        }
                    };
                match day_records() {
                    Ok(scanned) => {
                        malformed_line_count += scanned.malformed_line_count;
                        for (index, record) in scanned.value.iter().enumerate() {
                            record_indexer_candidate(&mut indexer_winner, &day, index, record);
                        }
                        // Known limit: An unfinished activity unit is cleared only by a later talent.complete for that same unit, even if the activity is later hidden or removed.
                        let terminals = fold_terminal_records_ref(
                            scanned.value.iter().map(|record| (day.as_str(), record)),
                            Some(&day),
                        );
                        let stream_updated_ms = stream_updated_ms(journal, &day);
                        let mut activity_units = terminals
                            .into_iter()
                            .filter(|(unit, state)| {
                                unit.segment.is_none()
                                    && unit.mode == "activity"
                                    && state.latest_event == TerminalEvent::Fail
                            })
                            .map(|(unit, state)| {
                                let mut backlog_u =
                                    failed_backlog_unit(&unit, &state, stream_updated_ms);
                                backlog_u.stuck = false;
                                backlog_u
                            })
                            .collect::<Vec<_>>();
                        activity_units.sort_by(|left, right| {
                            (
                                &left.mode,
                                &left.name,
                                left.facet.as_deref().unwrap_or(""),
                                left.activity.as_deref().unwrap_or(""),
                            )
                                .cmp(&(
                                    &right.mode,
                                    &right.name,
                                    right.facet.as_deref().unwrap_or(""),
                                    right.activity.as_deref().unwrap_or(""),
                                ))
                        });
                        let distinct_activities = activity_units
                            .iter()
                            .map(|u| {
                                (
                                    u.facet.as_deref().unwrap_or(""),
                                    u.activity.as_deref().unwrap_or(""),
                                )
                            })
                            .collect::<std::collections::BTreeSet<_>>()
                            .len();
                        if distinct_activities > 0 {
                            day_value.unfinished_activities = Some(UnfinishedActivities {
                                activities: distinct_activities,
                                units: activity_units,
                            });
                        }
                    }
                    Err(error) => {
                        errors.push(BacklogError {
                            day: day.clone(),
                            stage: "completed_day_terminals".to_owned(),
                            message: error.to_string(),
                        });
                    }
                }
                backlog_days.push(day_value);
            }
            Ok(false) => {
                let scanned_records = match day_records() {
                    Ok(value) => value,
                    Err(error) => {
                        let failed = unknown_day(&day, "terminal_states", error);
                        errors.push(failed.error.clone().expect("unknown day has error"));
                        backlog_days.push(failed);
                        continue;
                    }
                };
                malformed_line_count += scanned_records.malformed_line_count;
                for (index, record) in scanned_records.value.iter().enumerate() {
                    record_indexer_candidate(&mut indexer_winner, &day, index, record);
                }
                let terminals = fold_terminal_records_ref(
                    scanned_records
                        .value
                        .iter()
                        .map(|record| (day.as_str(), record)),
                    None,
                );
                let progress = fold_segment_progress(&scanned_records.value);
                // The historical backlog counts malformed rows in both the
                // terminal and progress folds. Keep that report compatible.
                malformed_line_count += scanned_records.malformed_line_count;
                let scanned = match scan_day(segment_source, journal, &day, now) {
                    Ok((_, _, segments)) => segments,
                    Err(error) => {
                        let failed = unknown_day(&day, "segment_completion", error);
                        errors.push(failed.error.clone().expect("unknown day has error"));
                        backlog_days.push(failed);
                        continue;
                    }
                };
                let inputs = scanned
                    .iter()
                    .cloned()
                    .map(SegmentInput::from)
                    .collect::<Vec<_>>();
                let completion = classify_segment_completion(&inputs, &progress);
                let not_sensed = aged_not_sensed_count(
                    &scanned,
                    &inputs,
                    now.as_millisecond(),
                    MODALITY_INPUT_AGED_MS,
                );
                let stream_updated_ms = stream_updated_ms(journal, &day);
                let mut why = segment_backlog_units(
                    journal,
                    &day,
                    &scanned,
                    &progress,
                    &terminals,
                    stream_updated_ms,
                    repair_attempted,
                    now.as_millisecond(),
                );
                why.extend(non_segment_failed_units(&terminals, stream_updated_ms));
                // The planner queues a whole-day catch-up only while the day
                // owes a daily output its automatic run can take on, and only
                // that catch-up's own success clears its backoff. Once nothing
                // is left for it (the outputs were made another way, or only
                // the owner can settle what is), no catch-up runs again, so
                // its backoff is history, not a wait. Coverage or a unit
                // record that can't be read keeps it.
                let backoff = read_backoff_summary(journal, &day).filter(|_| {
                    use solstone_core_system::daily_coverage::{automatic_run_owes, local_day};
                    let Some(Ok(coverage)) = coverage_by_day.get(&day) else {
                        return true;
                    };
                    automatic_run_owes(journal, coverage, &local_day(journal, now)).unwrap_or(true)
                });
                let segment_depth = not_sensed + completion.not_thought;
                let mut reason = if why
                    .iter()
                    .any(|unit| unit.why == WHY_CORRUPT_RAW && unit.stuck)
                {
                    Some(REASON_CORRUPT_RAW.to_owned())
                } else if why.iter().any(|unit| unit.stuck) {
                    Some(REASON_FAILING_STEP.to_owned())
                } else {
                    None
                };
                let representative = representative_reason_unit(&why);
                let mut reason_code = representative.and_then(|unit| unit.reason_code.clone());
                let mut representative_provider =
                    representative.and_then(|unit| unit.provider.clone());
                let mut representative_model = representative.and_then(|unit| unit.model.clone());
                let mut backoff_stuck_for_owner = false;
                if reason.is_none() && backoff.is_some() {
                    if let Some(unit) = owner_actionable_backoff_unit(&why) {
                        let code = unit
                            .reason_code
                            .as_deref()
                            .expect("owner-actionable unit has reason_code");
                        reason = Some(if code == "confidential_access_ended" {
                            "confidential_access_ended".to_owned()
                        } else {
                            REASON_FAILING_STEP.to_owned()
                        });
                        reason_code = Some(code.to_owned());
                        representative_provider = unit.provider.clone();
                        representative_model = unit.model.clone();
                        backoff_stuck_for_owner = true;
                    } else {
                        reason = Some(REASON_CATCHUP_BACKOFF.to_owned());
                        reason_code = Some(REASON_CATCHUP_BACKOFF.to_owned());
                        representative_provider = None;
                        representative_model = None;
                    }
                }
                let state = if why.iter().any(|unit| unit.stuck) || backoff_stuck_for_owner {
                    BACKLOG_STATE_STUCK
                } else if segment_depth > 0 || !why.is_empty() || backoff.is_some() {
                    BACKLOG_STATE_PENDING
                } else {
                    BACKLOG_STATE_COMPLETE
                };
                let (state, reason, reason_code, error) = escalate_for_repair(
                    state.to_owned(),
                    reason,
                    reason_code,
                    None,
                    &day,
                    repair.as_ref(),
                );
                backlog_days.push(BacklogDay {
                    daily_coverage: None,
                    day,
                    state,
                    segments: segment_depth,
                    units: why.len(),
                    not_sensed,
                    why,
                    reason,
                    reason_code,
                    provider: representative_provider,
                    model: representative_model,
                    error,
                    backoff,
                    segment_repair: repair,
                    capped_daily: None,
                    unfinished_activities: None,
                });
            }
            Err(error) => backlog_days.push(unknown_day(&day, "day_is_complete", error)),
        }
    }

    let today = solstone_core_system::daily_coverage::local_day(journal, now);
    for day in &mut backlog_days {
        match coverage_by_day
            .remove(&day.day)
            .unwrap_or_else(|| read_coverage(&day.day))
        {
            Ok(mut coverage) => {
                coverage.as_of_ms = now.as_millisecond();
                if coverage.state.is_owed() && day.state == BACKLOG_STATE_COMPLETE {
                    day.state = BACKLOG_STATE_PENDING.to_owned();
                }
                // Caps from another revision are history, never present degraded coverage.
                let capped = coverage
                    .units
                    .iter()
                    .filter(|unit| {
                        unit.state
                            == solstone_core_system::daily_coverage::CoverageState::CurrentDegraded
                            && solstone_core_journal_io::observe_daily_unit_record(
                                journal,
                                &unit.identity,
                            )
                            .ok()
                            .flatten()
                            .is_some_and(|record| {
                                record.status == solstone_core_journal_io::DailyUnitStatus::Capped
                            })
                    })
                    .collect::<Vec<_>>();
                day.capped_daily = capped.first().map(|unit| CappedDailySummary {
                    count: capped.len(),
                    unit: CappedDailyUnit {
                        name: unit.identity.name.clone(),
                        facet: unit.identity.facet.clone(),
                        reason_code: unit.reason_code.clone().unwrap_or_default(),
                        count: solstone_core_journal_io::observe_daily_unit_record(
                            journal,
                            &unit.identity,
                        )
                        .ok()
                        .flatten()
                        .map_or(0, |r| r.failure_count as usize),
                    },
                });
                let loop1_backoff_classified =
                    day.backoff.is_some() && !day.why.iter().any(|unit| unit.stuck);
                let mut loop2_stuck = false;
                for unit in &coverage.units {
                    if unit.state
                        != solstone_core_system::daily_coverage::CoverageState::Outstanding
                    {
                        continue;
                    }
                    let record = solstone_core_journal_io::observe_daily_unit_record(
                        journal,
                        &unit.identity,
                    )
                    .ok()
                    .flatten();
                    let ambiguous_started = record
                        .as_ref()
                        .is_some_and(|r| r.has_uncommitted_started_receipt());
                    let changed = record.as_ref().is_some_and(|r| {
                        r.resuming_publication()
                            || solstone_core_system::daily_coverage::observation_inputs_changed(
                                r,
                                &unit.evidence_revision,
                                &unit.contract_digest,
                            )
                    });
                    let conflicting = changed
                        || record.as_ref().is_some_and(|r| {
                            r.status == solstone_core_journal_io::DailyUnitStatus::Conflicting
                        });
                    // What the day's own run leaves isn't being caught up: it waits
                    // for its own retry, or for the owner. Where that can't be read,
                    // a write that may have landed or a conflict is taken to wait.
                    let left = solstone_core_system::daily_coverage::automatic_run_leaves(
                        journal, unit, &today,
                    )
                    .unwrap_or(ambiguous_started || conflicting);
                    if !left && unit.reason_code.is_none() {
                        continue;
                    }
                    let owner_conflict_kind =
                        record.as_ref().and_then(|r| r.owner_conflict_kind.clone());
                    let lifecycle_state = if ambiguous_started {
                        Some("ambiguous_started".to_owned())
                    } else if changed {
                        Some("exhausted".to_owned())
                    } else if conflicting {
                        if let Some(r) = record.as_ref() {
                            match solstone_core_system::daily_coverage::conflict_recovery(
                                r,
                                &today,
                                journal,
                            ) {
                                solstone_core_system::daily_coverage::ConflictRecovery::Exhausted => {
                                    Some("exhausted".to_owned())
                                }
                                solstone_core_system::daily_coverage::ConflictRecovery::StaleDeferred => {
                                    Some("stale_deferred".to_owned())
                                }
                                solstone_core_system::daily_coverage::ConflictRecovery::Open => {
                                    Some("retrying".to_owned())
                                }
                            }
                        } else {
                            Some("retrying".to_owned())
                        }
                    } else {
                        None
                    };

                    day.why.push(BacklogUnit {
                        mode: "daily".to_owned(),
                        name: unit.identity.name.clone(),
                        facet: unit.identity.facet.clone(),
                        stream: None,
                        segment: None,
                        activity: None,
                        why: WHY_FAILED.to_owned(),
                        reason_code: unit.reason_code.clone(),
                        provider: None,
                        model: None,
                        trailing_fail_count: record
                            .as_ref()
                            .map_or(0, |r| r.failure_count as usize),
                        last_fail_ts: record.as_ref().map(|r| r.updated_at_ms),
                        stuck: left,
                        owner_conflict_kind,
                        lifecycle_state,
                    });
                    if left {
                        loop2_stuck = true;
                        day.state = BACKLOG_STATE_STUCK.to_owned();
                        if day.reason.as_deref() == Some(REASON_CATCHUP_BACKOFF) {
                            day.reason = Some(REASON_FAILING_STEP.to_owned());
                        }
                        if let Some(reason) = unit.reason_code.as_ref() {
                            day.reason_code = Some(reason.clone());
                        } else if day.reason_code.as_deref() == Some(REASON_CATCHUP_BACKOFF) {
                            day.reason_code = None;
                        }
                    }
                }
                if loop1_backoff_classified
                    && day.state != BACKLOG_STATE_UNKNOWN
                    && let Some((code, provider, model)) = owner_actionable_backoff_unit(&day.why)
                        .map(|unit| {
                            (
                                unit.reason_code
                                    .clone()
                                    .expect("owner-actionable unit has reason_code"),
                                unit.provider.clone(),
                                unit.model.clone(),
                            )
                        })
                {
                    if !loop2_stuck {
                        day.state = BACKLOG_STATE_STUCK.to_owned();
                        day.reason = Some(if code == "confidential_access_ended" {
                            "confidential_access_ended".to_owned()
                        } else {
                            REASON_FAILING_STEP.to_owned()
                        });
                        day.reason_code = Some(code);
                        day.provider = provider;
                        day.model = model;
                    } else if code == "confidential_access_ended" {
                        day.reason = Some("confidential_access_ended".to_owned());
                        day.reason_code = Some(code);
                        day.provider = provider;
                        day.model = model;
                    } else if day.reason_code.is_none() {
                        day.reason_code = Some(code);
                        day.provider = provider;
                        day.model = model;
                    }
                }
                day.units = day.why.len();
                day.daily_coverage = Some(coverage);
            }
            Err(error) => {
                day.state = BACKLOG_STATE_UNKNOWN.to_owned();
                day.daily_coverage = Some(solstone_core_system::daily_coverage::DailyCoverage {
                    maintenance: None,
                    day: day.day.clone(),
                    as_of_ms: now.as_millisecond(),
                    state: solstone_core_system::daily_coverage::CoverageState::Unreadable,
                    units: Vec::new(),
                });
                day.error = Some(BacklogError {
                    day: day.day.clone(),
                    stage: "daily_coverage".to_owned(),
                    message: error,
                });
            }
        }
    }

    let pending_days = backlog_days
        .iter()
        .filter(|day| day.state == BACKLOG_STATE_PENDING)
        .count();
    let stuck_days = backlog_days
        .iter()
        .filter(|day| day.state == BACKLOG_STATE_STUCK)
        .count();
    let oldest_pending_day = backlog_days
        .iter()
        .filter(|day| {
            matches!(
                day.state.as_str(),
                BACKLOG_STATE_PENDING | BACKLOG_STATE_STUCK
            )
        })
        .map(|day| day.day.clone())
        .min();
    let degraded = !errors.is_empty()
        || backlog_days
            .iter()
            .any(|day| day.state == BACKLOG_STATE_UNKNOWN);
    Ok(BacklogView {
        window,
        days: backlog_days,
        pending_days,
        stuck_days,
        oldest_pending_day,
        errors,
        degraded,
        malformed_line_count,
        indexer_phase: indexer_winner.map(|(_, phase)| phase),
    })
}

fn complete_backlog_day<H: HealthLogSource>(
    _health_source: &H,
    day: &str,
    repair: Option<&SegmentRepairSummary>,
) -> Result<(BacklogDay, usize), HealthError> {
    let capped_daily = None;
    let (state, reason, reason_code, error) = escalate_for_repair(
        BACKLOG_STATE_COMPLETE.to_owned(),
        None,
        None,
        None,
        day,
        repair,
    );
    Ok((
        BacklogDay {
            daily_coverage: None,
            day: day.to_owned(),
            state,
            segments: 0,
            units: 0,
            not_sensed: 0,
            why: Vec::new(),
            reason,
            reason_code,
            provider: None,
            model: None,
            error,
            backoff: None,
            segment_repair: repair.cloned(),
            capped_daily,
            unfinished_activities: None,
        },
        0,
    ))
}

fn unknown_day(day: &str, stage: &str, error: HealthError) -> BacklogDay {
    BacklogDay {
        daily_coverage: None,
        day: day.to_owned(),
        state: BACKLOG_STATE_UNKNOWN.to_owned(),
        segments: 0,
        units: 0,
        not_sensed: 0,
        why: Vec::new(),
        reason: None,
        reason_code: None,
        provider: None,
        model: None,
        error: Some(BacklogError {
            day: day.to_owned(),
            stage: stage.to_owned(),
            message: error.to_string(),
        }),
        backoff: None,
        segment_repair: None,
        capped_daily: None,
        unfinished_activities: None,
    }
}

fn stream_updated_ms(journal: &Path, day: &str) -> Option<i64> {
    match solstone_core_journal_io::read_health_marker(
        journal,
        day,
        solstone_core_journal_io::HealthMarkerKind::Stream,
    )
    .ok()?
    {
        solstone_core_journal_io::HealthMarkerState::Absent => None,
        solstone_core_journal_io::HealthMarkerState::LegacyEmpty { modified }
        | solstone_core_journal_io::HealthMarkerState::MalformedNonEmpty { modified }
        | solstone_core_journal_io::HealthMarkerState::Versioned { modified, .. } => {
            Some(system_time_ms(modified))
        }
    }
}

fn system_time_ms(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(error) => -i64::try_from(error.duration().as_millis()).unwrap_or(i64::MAX),
    }
}

fn aged_not_sensed_count(
    scanned: &[crate::DaySegment],
    inputs: &[SegmentInput],
    now_ms: i64,
    threshold_ms: i64,
) -> usize {
    scanned
        .iter()
        .zip(inputs)
        .filter(|(segment, input)| {
            segment_requires_processing(input) && !segment_fully_sensed(&segment.data_state)
        })
        .filter(|(segment, _)| {
            segment.data_state.0.iter().any(|(modality, state)| {
                if SENSED_TERMINAL_STATES.contains(&state.as_str()) {
                    return false;
                }
                match segment
                    .modality_input_mtime_ms
                    .get(modality)
                    .copied()
                    .flatten()
                {
                    None => true,
                    Some(mtime_ms) => now_ms.saturating_sub(mtime_ms) >= threshold_ms,
                }
            })
        })
        .count()
}

#[allow(clippy::too_many_arguments)]
fn segment_backlog_units(
    journal: &Path,
    day: &str,
    segments: &[crate::DaySegment],
    progress: &BTreeMap<crate::SegmentIdentity, SegmentProgress>,
    terminal_states: &BTreeMap<TerminalUnit, TerminalState>,
    stream_updated_ms: Option<i64>,
    repair_attempted: bool,
    now_ms: i64,
) -> Vec<BacklogUnit> {
    let mut why = Vec::new();
    for segment in segments {
        if !segment_fully_sensed(&segment.data_state) {
            for (modality, state) in &segment.data_state.0 {
                if state != "failed" {
                    continue;
                }
                let Some((reason, failed_at_ms)) =
                    read_failed_marker(journal, day, &segment.stream, &segment.key, modality)
                else {
                    continue;
                };
                if reason != "marker_corrupt"
                    || stream_updated_ms.is_some_and(|updated| updated > failed_at_ms)
                {
                    continue;
                }
                why.push(BacklogUnit {
                    mode: "segment".to_owned(),
                    name: modality.clone(),
                    facet: None,
                    stream: Some(segment.stream.clone()),
                    segment: Some(segment.key.clone()),
                    activity: None,
                    why: WHY_CORRUPT_RAW.to_owned(),
                    reason_code: None,
                    provider: None,
                    model: None,
                    trailing_fail_count: 0,
                    last_fail_ts: Some(failed_at_ms),
                    stuck: true,
                    owner_conflict_kind: None,
                    lifecycle_state: None,
                });
            }
            continue;
        }
        let segment_progress = lookup_segment_progress(progress, &segment.stream, &segment.key);
        match segment_fully_thought(segment_progress) {
            crate::ThoughtVerdict::Complete => continue,
            crate::ThoughtVerdict::NoSenseComplete => {
                // A list or a record nothing thinks about owes no Sense.
                if !repair_attempted
                    && segment_requires_processing(&segment.clone().into())
                    && stream_updated_ms.is_some_and(|updated| {
                        now_ms.saturating_sub(updated) >= NO_SENSE_COMPLETE_AGED_MS
                    })
                {
                    why.push(pending_unit(
                        "sense",
                        &segment.stream,
                        &segment.key,
                        WHY_NO_SENSE_COMPLETE_AGED,
                        stream_updated_ms,
                    ));
                }
            }
            crate::ThoughtVerdict::Floor(name) => {
                let unit = terminal_unit_for_segment(day, &name, &segment.stream, &segment.key);
                if let Some(state) = terminal_states
                    .get(&unit)
                    .filter(|state| state.latest_event == TerminalEvent::Fail)
                {
                    why.push(failed_backlog_unit(&unit, state, stream_updated_ms));
                } else if segment_progress
                    .is_some_and(|progress| progress.dispatched.contains(&name))
                {
                    why.push(pending_unit(
                        &name,
                        &segment.stream,
                        &segment.key,
                        WHY_SENSED_NOT_THOUGHT,
                        None,
                    ));
                } else {
                    why.push(pending_unit(
                        &name,
                        &segment.stream,
                        &segment.key,
                        WHY_NEVER_ATTEMPTED,
                        None,
                    ));
                }
            }
            crate::ThoughtVerdict::Dispatched(name) => {
                let unit = terminal_unit_for_segment(day, &name, &segment.stream, &segment.key);
                if let Some(state) = terminal_states
                    .get(&unit)
                    .filter(|state| state.latest_event == TerminalEvent::Fail)
                {
                    why.push(failed_backlog_unit(&unit, state, stream_updated_ms));
                } else {
                    why.push(pending_unit(
                        &name,
                        &segment.stream,
                        &segment.key,
                        WHY_SENSED_NOT_THOUGHT,
                        None,
                    ));
                }
            }
        }
    }
    why
}

fn read_failed_marker(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    modality: &str,
) -> Option<(String, i64)> {
    let day_dir = journal.join("chronicle").join(day);
    let segment_dir = if stream == solstone_core_journal_io::DEFAULT_STREAM {
        day_dir.join(segment)
    } else {
        day_dir.join(stream).join(segment)
    };
    let marker = segment_dir.join(format!(".analyze_failed_{modality}"));
    let data = serde_json::from_slice::<Value>(&fs::read(marker).ok()?).ok()?;
    let object = data.as_object()?;
    let reason = object.get("reason")?.as_str()?.to_owned();
    let failed_at = object.get("failed_at")?.as_str()?;
    let failed_at_ms = solstone_core_time::parse_rfc3339(failed_at)
        .ok()?
        .timestamp()
        .as_millisecond();
    Some((reason, failed_at_ms))
}

fn terminal_unit_for_segment(day: &str, name: &str, stream: &str, segment: &str) -> TerminalUnit {
    TerminalUnit {
        day: day.to_owned(),
        mode: "segment".to_owned(),
        name: name.to_owned(),
        facet: None,
        stream: Some(stream.to_owned()),
        segment: Some(segment.to_owned()),
        activity: None,
    }
}

fn pending_unit(
    name: &str,
    stream: &str,
    segment: &str,
    why: &str,
    last_fail_ts: Option<i64>,
) -> BacklogUnit {
    BacklogUnit {
        mode: "segment".to_owned(),
        name: name.to_owned(),
        facet: None,
        stream: Some(stream.to_owned()),
        segment: Some(segment.to_owned()),
        activity: None,
        why: why.to_owned(),
        reason_code: None,
        provider: None,
        model: None,
        trailing_fail_count: 0,
        last_fail_ts,
        stuck: false,
        owner_conflict_kind: None,
        lifecycle_state: None,
    }
}

fn failed_backlog_unit(
    unit: &TerminalUnit,
    state: &TerminalState,
    stream_updated_ms: Option<i64>,
) -> BacklogUnit {
    BacklogUnit {
        mode: unit.mode.clone(),
        name: unit.name.clone(),
        facet: unit.facet.clone(),
        stream: unit.stream.clone(),
        segment: unit.segment.clone(),
        activity: unit.activity.clone(),
        why: WHY_FAILED.to_owned(),
        reason_code: state.reason_code.clone(),
        provider: state.provider.clone(),
        model: state.model.clone(),
        trailing_fail_count: state.trailing_fail_count,
        last_fail_ts: state.last_fail_ts,
        stuck: is_stuck(state, stream_updated_ms),
        owner_conflict_kind: None,
        lifecycle_state: None,
    }
}

fn is_stuck(state: &TerminalState, stream_updated_ms: Option<i64>) -> bool {
    state.latest_event == TerminalEvent::Fail
        && state.trailing_fail_count >= STUCK_FAIL_THRESHOLD
        && state.last_fail_ts.is_some()
        && stream_updated_ms
            .is_some_and(|updated| updated <= state.last_fail_ts.unwrap_or_default())
}

fn non_segment_failed_units(
    terminal_states: &BTreeMap<TerminalUnit, TerminalState>,
    stream_updated_ms: Option<i64>,
) -> Vec<BacklogUnit> {
    let mut states = terminal_states.iter().collect::<Vec<_>>();
    states.sort_by(|left, right| {
        let (left_unit, _) = left;
        let (right_unit, _) = right;
        (
            &left_unit.mode,
            &left_unit.name,
            left_unit.facet.as_deref().unwrap_or(""),
            left_unit.activity.as_deref().unwrap_or(""),
        )
            .cmp(&(
                &right_unit.mode,
                &right_unit.name,
                right_unit.facet.as_deref().unwrap_or(""),
                right_unit.activity.as_deref().unwrap_or(""),
            ))
    });
    states
        .into_iter()
        .filter(|(unit, state)| {
            unit.segment.is_none()
                && matches!(unit.mode.as_str(), "activity" | "flush")
                && state.latest_event == TerminalEvent::Fail
        })
        .map(|(unit, state)| failed_backlog_unit(unit, state, stream_updated_ms))
        .collect()
}

fn owner_actionable_backoff_unit(why: &[BacklogUnit]) -> Option<&BacklogUnit> {
    why.iter()
        .filter(|unit| {
            unit.why == WHY_FAILED
                && unit
                    .reason_code
                    .as_deref()
                    .is_some_and(crate::is_owner_actionable_backoff_reason)
        })
        .min_by(|left, right| {
            (
                left.reason_code.as_deref() != Some("confidential_access_ended"),
                &left.mode,
                &left.name,
                left.facet.as_deref().unwrap_or(""),
                left.stream.as_deref().unwrap_or(""),
                left.segment.as_deref().unwrap_or(""),
            )
                .cmp(&(
                    right.reason_code.as_deref() != Some("confidential_access_ended"),
                    &right.mode,
                    &right.name,
                    right.facet.as_deref().unwrap_or(""),
                    right.stream.as_deref().unwrap_or(""),
                    right.segment.as_deref().unwrap_or(""),
                ))
        })
}

fn representative_reason_unit(why: &[BacklogUnit]) -> Option<&BacklogUnit> {
    why.iter()
        .filter(|unit| unit.why == WHY_FAILED && unit.reason_code.is_some())
        .min_by(|left, right| {
            (
                &left.mode,
                &left.name,
                left.facet.as_deref().unwrap_or(""),
                left.stream.as_deref().unwrap_or(""),
                left.segment.as_deref().unwrap_or(""),
            )
                .cmp(&(
                    &right.mode,
                    &right.name,
                    right.facet.as_deref().unwrap_or(""),
                    right.stream.as_deref().unwrap_or(""),
                    right.segment.as_deref().unwrap_or(""),
                ))
        })
}

fn escalate_for_repair(
    mut state: String,
    mut reason: Option<String>,
    mut reason_code: Option<String>,
    mut error: Option<BacklogError>,
    day: &str,
    repair: Option<&SegmentRepairSummary>,
) -> (String, Option<String>, Option<String>, Option<BacklogError>) {
    let Some(repair) = repair else {
        return (state, reason, reason_code, error);
    };
    let (repair_state, repair_reason) = match repair.status.as_str() {
        SEGMENT_REPAIR_STATUS_DEGRADED => (BACKLOG_STATE_PENDING, REASON_SEGMENT_REPAIR_DEGRADED),
        SEGMENT_REPAIR_STATUS_PROGRESSING => {
            (BACKLOG_STATE_PENDING, REASON_SEGMENT_REPAIR_PROGRESSING)
        }
        SEGMENT_REPAIR_STATUS_STUCK => (BACKLOG_STATE_STUCK, REASON_SEGMENT_REPAIR_STUCK),
        SEGMENT_REPAIR_STATUS_UNKNOWN => (BACKLOG_STATE_UNKNOWN, REASON_SEGMENT_REPAIR_UNKNOWN),
        _ => unreachable!("catchup-state reader emitted an unknown repair status"),
    };
    if state_severity(repair_state) > state_severity(&state) {
        state = repair_state.to_owned();
    }
    if reason_code.is_none() {
        reason = Some(repair_reason.to_owned());
        reason_code = Some(repair_reason.to_owned());
    }
    if repair.status == SEGMENT_REPAIR_STATUS_UNKNOWN && error.is_none() {
        error = Some(BacklogError {
            day: day.to_owned(),
            stage: "segment_repair".to_owned(),
            message: "segment-repair state unreadable".to_owned(),
        });
    }
    (state, reason, reason_code, error)
}

fn state_severity(state: &str) -> usize {
    match state {
        BACKLOG_STATE_COMPLETE => 0,
        BACKLOG_STATE_PENDING => 1,
        BACKLOG_STATE_STUCK => 2,
        BACKLOG_STATE_UNKNOWN => 3,
        _ => 0,
    }
}

/// Return whether one daily deterministic failure reached its maintained cap.
///
/// Dispatch and completion folding share this predicate: the same cap that
/// stops automatic retries makes the unit terminal-degraded for the day.
pub fn daily_failure_capped(reason_code: &str, count: usize) -> bool {
    solstone_core_system::daily_coverage::daily_failure_capped(
        reason_code,
        u32::try_from(count).unwrap_or(u32::MAX),
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use jiff::Timestamp;
    use solstone_core_journal_io::SegmentLayout;
    use tempfile::tempdir;

    use super::{aged_not_sensed_count, is_stuck, segment_backlog_units};
    use crate::{
        DataStateMap, DaySegment, MODALITY_INPUT_AGED_MS, SegmentInput, SegmentProgress,
        TerminalEvent, TerminalState, WHY_CORRUPT_RAW,
    };

    fn failed_terminal_state() -> TerminalState {
        TerminalState {
            latest_event: TerminalEvent::Fail,
            latest_ts: 4_000,
            last_real_complete_ts: None,
            trailing_fail_count: 3,
            deterministic_fail_count: 0,
            last_fail_ts: Some(4_000),
            use_id: None,
            state: None,
            reason_code: None,
            provider: None,
            model: None,
            oldest_trailing_fail_ts: Some(2_000),
        }
    }

    /// A day's catch-up wait stays while its automatic run has a step to take
    /// on or one it can't judge, and goes once it would leave all that is owed.
    #[test]
    fn a_catch_up_wait_ends_only_when_the_run_would_leave_everything_owed() {
        use solstone_core_journal_io::{
            DailyUnitIdentity, DailyUnitRecord, DailyUnitStatus, daily_unit_record_path,
            save_daily_unit_record,
        };
        use solstone_core_system::daily_coverage::{CoverageState, DailyCoverage, UnitCoverage};
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let day = "20990101";
        for (path, text) in [
            (
                "chronicle/20990101/health/stream.updated",
                "stream\n".to_owned(),
            ),
            (
                "health/catchup-state.json",
                serde_json::json!({"version":1,"entries":{"20990101:daily-catchup":{
                    "entered_backoff_at":1,"attempts":9,"consecutive_non_completion":9,
                    "last_outcome":"error","reason_code":"daily_catchup_failed","next_retry_at":2
                }}})
                .to_string(),
            ),
        ] {
            fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
            fs::write(root.join(path), text).unwrap();
        }
        let unit = |facet: &str| UnitCoverage {
            identity: DailyUnitIdentity::new(day, "entities:entities_review", Some(facet.into())),
            evidence_revision: "E".into(),
            contract_digest: "C".into(),
            state: CoverageState::Outstanding,
            reason_code: None,
            earlier_version: None,
            owed_by: Some("conflict".into()),
        };
        let mut spent = DailyUnitRecord::new(unit("spent").identity, "E", "C");
        spent.status = DailyUnitStatus::Conflicting;
        spent.reason_code = Some("daily_owner_conflict".into());
        spent.owner_conflict_kind = Some("promotion_owner_state".into());
        spent.failure_count = 2;
        save_daily_unit_record(root, &spent).unwrap();
        // Another unit's record where this one's should be can't be judged.
        let damaged = daily_unit_record_path(root, &unit("damaged").identity);
        fs::write(&damaged, serde_json::to_vec(&spent).unwrap()).unwrap();
        for (facets, waits) in [
            (&["spent"][..], false),
            (&["spent", "unmade"], true),
            (&["spent", "damaged"], true),
        ] {
            let view = super::read_backlog_view_using(
                &crate::FilesystemHealthLogSource::new(root),
                &crate::FilesystemSegmentSource,
                root,
                1,
                Timestamp::from_millisecond(1_800_000_000_000).unwrap(),
                &|_| {
                    Ok(DailyCoverage {
                        maintenance: None,
                        day: day.into(),
                        as_of_ms: 0,
                        state: CoverageState::Outstanding,
                        units: facets.iter().map(|facet| unit(facet)).collect(),
                    })
                },
            )
            .unwrap();
            assert_eq!(view.days[0].backoff.is_some(), waits, "{facets:?}");
        }
    }

    #[test]
    fn absent_stream_marker_never_makes_a_failed_terminal_unit_stuck() {
        assert!(!is_stuck(&failed_terminal_state(), None));
    }

    #[test]
    fn corrupt_raw_marker_is_stuck_without_a_stream_marker() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let day = "20990101";
        let segment = "120000_60";
        let directory = root.join("chronicle").join(day).join(segment);
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join(".analyze_failed_screen"),
            r#"{"reason":"marker_corrupt","failed_at":"2026-01-01T00:00:00Z"}"#,
        )
        .unwrap();
        let segments = vec![DaySegment {
            key: segment.to_owned(),
            stream: "_default".to_owned(),
            stream_layout: SegmentLayout::Direct,
            start: "12:00".to_owned(),
            end: "12:01".to_owned(),
            types: vec!["screen".to_owned()],
            data_state: DataStateMap(BTreeMap::from([("screen".to_owned(), "failed".to_owned())])),
            modality_input_mtime_ms: BTreeMap::new(),
        }];
        let why = segment_backlog_units(
            root,
            day,
            &segments,
            &BTreeMap::<_, SegmentProgress>::new(),
            &BTreeMap::new(),
            None,
            false,
            Timestamp::from_millisecond(1_800_000_000_000)
                .unwrap()
                .as_millisecond(),
        );
        assert_eq!(why.len(), 1);
        assert_eq!(why[0].why, WHY_CORRUPT_RAW);
        assert!(why[0].stuck);
    }

    #[test]
    fn a_segment_nothing_thinks_about_never_owes_sense() {
        let journal = tempfile::tempdir().unwrap();
        let owed = |modality: &str| {
            segment_backlog_units(
                journal.path(),
                "20230105",
                &[DaySegment {
                    key: "120000_299".to_owned(),
                    stream: "import.linkedin".to_owned(),
                    stream_layout: SegmentLayout::Named,
                    start: "12:00".to_owned(),
                    end: "12:04".to_owned(),
                    types: vec![modality.to_owned()],
                    data_state: DataStateMap(BTreeMap::from([(
                        modality.to_owned(),
                        "analyzed".to_owned(),
                    )])),
                    modality_input_mtime_ms: BTreeMap::new(),
                }],
                &BTreeMap::<_, SegmentProgress>::new(),
                &BTreeMap::new(),
                Some(0),
                false,
                1_800_000_000_000,
            )
            .len()
        };
        assert_eq!((owed("markdown"), owed("audio")), (0, 1));
    }

    #[test]
    fn missing_input_mtime_counts_as_backlog() {
        let segments = vec![DaySegment {
            key: "120000_60".to_owned(),
            stream: "_default".to_owned(),
            stream_layout: SegmentLayout::Direct,
            start: "12:00".to_owned(),
            end: "12:01".to_owned(),
            types: vec!["audio".to_owned()],
            data_state: DataStateMap(BTreeMap::from([("audio".to_owned(), "pending".to_owned())])),
            modality_input_mtime_ms: BTreeMap::from([("audio".to_owned(), None)]),
        }];
        let inputs = segments
            .iter()
            .cloned()
            .map(SegmentInput::from)
            .collect::<Vec<_>>();
        let count = aged_not_sensed_count(
            &segments,
            &inputs,
            1_800_000_000_000,
            MODALITY_INPUT_AGED_MS,
        );
        assert_eq!(count, 1);
    }

    #[test]
    fn attestation_family_failures_set_trailing_fail_count_and_stuck_flag() {
        let temporary = tempdir().unwrap();
        let root = temporary.path();
        let day = "20260810";
        let dir = root.join("chronicle").join(day).join("health");
        fs::create_dir_all(&dir).unwrap();
        let lines = (0..3)
            .map(|i| {
                format!(
                    r#"{{"ts":{},"event":"talent.fail","mode":"segment","stream":"audio","segment":"120000_60","name":"documents","reason_code":"attestation_failed"}}"#,
                    1000 + i * 1000
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(dir.join("run.jsonl"), lines).unwrap();

        let source = crate::FilesystemHealthLogSource::new(root);
        let states = crate::terminal::read_terminal_states(&source, day, false).unwrap();
        let unit = crate::TerminalUnit {
            day: day.to_owned(),
            mode: "segment".to_owned(),
            name: "documents".to_owned(),
            facet: None,
            stream: Some("audio".to_owned()),
            segment: Some("120000_60".to_owned()),
            activity: None,
        };
        let state = states.value.get(&unit).expect("unit exists");
        assert_eq!(state.trailing_fail_count, 3);
        assert_eq!(state.latest_event, TerminalEvent::Fail);
        assert!(state.last_fail_ts.is_some());
        assert!(is_stuck(state, state.last_fail_ts));
    }
}

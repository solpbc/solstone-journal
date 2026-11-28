// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-day journal statistics scan and cache.

mod activities;
mod backlog;
mod cache;
mod cli;
mod document;
mod document_writer;
mod error;
mod fold;
mod health_observation;
pub mod historical_refresh;
mod home_day;
mod migrations;
mod model;
mod publication;
mod refresh;
mod run;
mod scan;
mod tokens;

#[cfg(test)]
#[path = "../tests/day_scan.rs"]
mod day_scan;

#[cfg(test)]
#[path = "../tests/journal_stats.rs"]
mod journal_stats;

use std::{collections::BTreeMap, path::Path};

use jiff::Timestamp;
use serde_json::{Map, Value};
use solstone_core_system_health::{HealthLogSource, SegmentSource};

pub use activities::estimate_duration_minutes;
pub use backlog::{BacklogViewReader, FilesystemBacklogViewReader};
pub use cache::{
    DayCacheWriter, FilesystemDayCacheWriter, bounded_input_mtime, load_fresh_day_cache,
};
pub use document::StatsDocument;
pub use document_writer::{DocumentWriter, FilesystemDocumentWriter};
pub use error::{JournalStatsError, StatsCause, display_saved_cause};
pub use health_observation::update_health_observation_checked;
pub use home_day::{HomeDayObservation, HomeDayRevision, read_home_day};
pub use migrations::{StatsTopicMigrationReport, migrate_stats_topic_keys};
pub use model::{
    ActivityTotals, CacheStatus, DayScan, DayStats, HeatmapData, SCHEMA_VERSION, ScanDayOutcome,
};
pub use refresh::historical_evidence_due;
pub use run::{CliRun, run_cli, run_cli_with_cache, run_cli_with_cache_checked};

/// Read token usage keyed by the token-file filename day without writing
/// its optional cache sidecar. A day is the local calendar day of the write.
pub fn scan_token_usage_by_day(
    journal_root: &Path,
    now: Timestamp,
) -> BTreeMap<String, BTreeMap<String, BTreeMap<String, i64>>> {
    let mut diagnostics = Vec::new();
    tokens::scan_tokens(journal_root, now, false, &mut diagnostics).by_day
}

/// Inputs for one cache-aware per-day journal statistics scan.
pub struct DayScanRequest<'a, S, H, W> {
    pub journal_root: &'a Path,
    pub day: &'a str,
    pub now: Timestamp,
    pub system_talent_root: &'a Path,
    pub apps_root: &'a Path,
    pub talent_overrides: Option<&'a Map<String, Value>>,
    pub segment_source: &'a S,
    pub health_source: &'a H,
    pub cache_writer: &'a W,
}

/// Scan one chronicle day, reusing a fresh cache when available.
pub fn scan_day<S, H, W>(
    request: DayScanRequest<'_, S, H, W>,
) -> Result<ScanDayOutcome, JournalStatsError>
where
    S: SegmentSource,
    H: HealthLogSource,
    W: DayCacheWriter,
{
    scan_day_with_cache(request, true)
}

pub(crate) fn scan_day_with_cache<S, H, W>(
    request: DayScanRequest<'_, S, H, W>,
    use_cache: bool,
) -> Result<ScanDayOutcome, JournalStatsError>
where
    S: SegmentSource,
    H: HealthLogSource,
    W: DayCacheWriter,
{
    let mut pass = refresh::SourcePass::load(
        request.journal_root,
        request.system_talent_root,
        request.apps_root,
        &solstone_core_system::daily_coverage::local_day(request.journal_root, request.now),
    )?;
    let day_dir = solstone_core_journal_io::day_path(request.journal_root, request.day, false)?;
    let cached = use_cache
        .then(|| cache::read_day_cache(&day_dir.join("stats.json")))
        .flatten();
    scan_day_with_checkpoint(request, use_cache, None, &mut pass, cached, false)
}

pub(crate) fn scan_day_with_checkpoint<S, H, W>(
    request: DayScanRequest<'_, S, H, W>,
    use_cache: bool,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
    pass: &mut refresh::SourcePass,
    cached: Option<DayScan>,
    recheck: bool,
) -> Result<ScanDayOutcome, JournalStatsError>
where
    S: SegmentSource,
    H: HealthLogSource,
    W: DayCacheWriter,
{
    if let Some(checkpoint) = checkpoint {
        checkpoint().map_err(JournalStatsError::Validation)?;
    }
    solstone_core_time::parse_day(request.day)
        .ok_or_else(|| JournalStatsError::InvalidDay(request.day.to_owned()))?;
    let day_dir = solstone_core_journal_io::day_path(request.journal_root, request.day, false)?;
    if !day_dir.is_dir() {
        return Ok(ScanDayOutcome {
            scan: DayScan::default(),
            cache_status: CacheStatus::NotSavedMissingDay,
        });
    }
    let (revision, home_revision) = use_cache
        .then(|| pass.revision(request.journal_root, request.day))
        .transpose()?
        .unzip();
    let missing = cached.is_none();
    let disk_sample = cached.as_ref().and_then(|s| {
        let observed = s.disk_measured_at?;
        // A copied cache must first bind to this root and this configuration.
        (s.input_revision?.root == revision?.root
            && (0..43_200).contains(&(request.now.as_second() - observed.as_second())))
        .then_some((observed, s.stats.day_bytes))
    });
    if !recheck
        && let Some(scan) = cached
        && scan.input_revision.is_some()
        && scan.input_revision == revision
        && scan
            .daily_coverage
            .as_ref()
            .is_some_and(|c| c.as_of_ms <= request.now.as_millisecond())
    {
        return Ok(ScanDayOutcome {
            scan,
            cache_status: CacheStatus::Hit,
        });
    }

    let recent_failure = use_cache
        && missing
        && cache::unreadable_checked_at(&day_dir).is_some_and(|observed| {
            (0..43_200).contains(&(request.now.as_second() - observed.as_second()))
        });
    let unreadable_inputs = if recent_failure {
        let fingerprint = cache::unreadable_inputs_fingerprint(request.journal_root, request.day)?;
        if !recheck
            && let Some(cause) = cache::load_unreadable_day(
                &day_dir,
                &format!(
                    "{}:{fingerprint}",
                    revision.map(|r| r.configuration).unwrap_or_default()
                ),
            )
        {
            return Err(cause);
        }
        Some(fingerprint)
    } else {
        None
    };
    let mut scan = match scan::compute_day(&request, &day_dir, &pass.coverage, disk_sample) {
        Ok(scan) => scan,
        Err(error) => {
            // Only a failure raised by the day's evidence read is remembered.
            // Its text can also carry a read error there, which then waits for
            // an input or the build to change; every other failure is retried.
            if use_cache && matches!(error, JournalStatsError::Validation(_)) {
                let fingerprint = match unreadable_inputs {
                    Some(fingerprint) => fingerprint,
                    None => {
                        cache::unreadable_inputs_fingerprint(request.journal_root, request.day)?
                    }
                };
                let fingerprint = format!(
                    "{}:{fingerprint}",
                    revision.map(|r| r.configuration).unwrap_or_default()
                );
                // Best effort: an unsaved failure is only scanned again next run.
                if let Some(checkpoint) = checkpoint {
                    let _ = cache::save_unreadable_day_checked(
                        &day_dir,
                        &fingerprint,
                        &error,
                        request.now,
                        checkpoint,
                    );
                } else {
                    let _ = cache::save_unreadable_day(&day_dir, &fingerprint, &error, request.now);
                }
            }
            return Err(error);
        }
    };
    if !use_cache {
        return Ok(ScanDayOutcome {
            scan,
            cache_status: CacheStatus::NotSavedNoCache,
        });
    }
    scan.input_revision = revision;
    scan.home_revision = home_revision;
    let cache_path = day_dir.join("stats.json");
    let saved = if let Some(checkpoint) = checkpoint {
        request
            .cache_writer
            .write_day_cache_checked(&cache_path, &scan, checkpoint)
    } else {
        cache::save_day_cache(request.cache_writer, &cache_path, &scan)
    };
    let cache_status = match saved {
        Ok(()) => CacheStatus::Saved,
        Err(error) => CacheStatus::SaveFailed {
            message: error.render(solstone_core_cli_copy::cli_locale()),
        },
    };
    Ok(ScanDayOutcome { scan, cache_status })
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The one search index health value: ok, behind, failing or building.
//!
//! Every surface that reports on the index (the health page, `solstone call health`,
//! doctor) reads this value; none derives its own. It measures the index against
//! the disk through the read-only status and never writes.

use solstone_core_window_catalog::{ENGLISH, text};

use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::sync::{Condvar, Mutex};
use std::time::Instant;
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use solstone_core_indexer_store::StoreError;
use solstone_core_indexer_store::db::IndexBuildLifecycle;
use solstone_core_indexer_store::status::{
    ClassificationProgress, IndexDatabase, IndexStatus, inspect_index,
};

use crate::render_count;

use crate::indexing_observation::{IndexingObservations, read_indexing_observations};
use crate::kept_reading::{KeptReadings, Reader, Reading};

const INDEX_TEXT_OK: &str = "journal.window.system.health.index.ok";
const INDEX_TEXT_BUILDING: &str = "journal.window.system.health.index.building";
const INDEX_TEXT_DAMAGE_CHECK: &str = "journal.window.system.health.index.damage.check";
const INDEX_TEXT_REPEATED_REBUILD: &str = "journal.window.system.health.index.repeated.rebuild";
const INDEX_TEXT_FAILED_FILES: &str = "journal.window.system.health.index.failed.files";
const INDEX_TEXT_UNREADABLE: &str = "journal.window.system.health.index.unreadable";
const INDEX_TEXT_NEWER_GENERATION: &str = "journal.window.system.health.index.newer.generation";
const INDEX_TEXT_REPAIR: &str = "journal.window.system.health.index.repair";
const INDEX_TEXT_CHECK_OVERDUE: &str = "journal.window.system.health.index.check.overdue";
const INDEX_TEXT_CLASSIFICATION_STALLED: &str =
    "journal.window.system.health.index.classification.stalled";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexHealthState {
    Checking,
    Ok,
    Behind,
    Failing,
    Building,
}

impl IndexHealthState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Checking => "checking",
            Self::Ok => "ok",
            Self::Behind => "behind",
            Self::Failing => "failing",
            Self::Building => "building",
        }
    }
}

/// Why the index is failing, when it is.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexFailure {
    /// The index file exists but cannot be read.
    Unreadable,
    /// A newer version wrote the index; this one refuses to write it.
    NewerGeneration,
    /// Classification memberships are missing; every write refuses until a reset.
    MembershipsMissing,
    /// Classification stopped at a path it cannot get past.
    ClassificationStalled,
    /// Recorded updates failed and those files are still not current.
    FailedFiles,
    /// The last scan stopped before finishing, or the journal could not be walked.
    ScanFailed,
    /// The index's generation stamp cannot be read; every write refuses.
    StampUnreadable,
    FailedDeletions,
    /// Queued whole-journal work (a full scan, reclassification, entity
    /// search) has failed three or more times and is waiting to retry.
    FailedWork,
    /// A read or write hit what looks like a damaged index, and search is
    /// checking the file. It rebuilds by itself if the damage is confirmed.
    DamageCheck,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IndexHealth {
    pub state: IndexHealthState,
    pub failure: Option<IndexFailure>,
    pub text: String,
    /// Changes on disk not yet in the index (stale + missing + orphaned).
    pub pending: usize,
    pub stale: usize,
    pub missing: usize,
    pub orphaned: usize,
    /// Rows for removed entries that only a full rescan removes.
    pub retained: usize,
    /// Files that failed to index (recorded updates, or the last scan) and are
    /// still not current.
    pub failed: usize,
    pub discovered: usize,
    pub indexed: usize,
    pub generation: Option<i64>,
    pub last_scan_at_ms: Option<i64>,
    #[serde(default)]
    pub queued: usize,
    #[serde(default)]
    pub failed_deletions: usize,
    #[serde(default)]
    pub last_finished_check_at_ms: Option<i64>,
    #[serde(default)]
    pub check_indexed: usize,
    #[serde(default)]
    pub check_removed: usize,
    /// How long the longest-waiting queued search entry has waited.
    #[serde(default)]
    pub oldest_queued_age_ms: Option<u64>,
    /// The daily search check has run since it last finished, more than two
    /// days ago, without finishing.
    #[serde(default)]
    pub check_overdue: bool,
    /// Whether the last light scan refused to auto-prune retained rows because
    /// too many previously indexed days appeared absent at once.
    #[serde(default)]
    pub retained_prune_guarded: bool,
    /// Number of previously indexed days absent during the last scan.
    #[serde(default)]
    pub gone_days: usize,
    /// Number of previously indexed days known during the last scan.
    #[serde(default)]
    pub indexed_days: usize,
    /// Whether the `@edges` connections refresh has failed three or more times.
    /// Does not change `state` because full-text search remains usable.
    #[serde(default)]
    pub edges_failed: bool,
    /// Recorded failure attempt count on `@edges` when `edges_failed` is true.
    #[serde(default)]
    pub edges_failed_attempts: u32,
    /// The journal could not be walked, so the counts above measure nothing.
    /// `failure` alone does not say so: a scan that stopped reads the same,
    /// and the work list can replace it. Not part of the reported value.
    #[serde(skip)]
    pub unmeasured: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refreshing_age_seconds: Option<u64>,
}

/// Measure the index and fold recent failed updates into one value.
pub fn evaluate_index_health(journal: &Path, now: Timestamp) -> IndexHealth {
    evaluate_index_health_with(journal, &read_indexing_observations(journal, now))
}

/// As [`evaluate_index_health`], for a caller that already read the outcomes.
pub fn evaluate_index_health_with(
    journal: &Path,
    observations: &IndexingObservations,
) -> IndexHealth {
    evaluate_index_health_with_in(journal, observations, ENGLISH)
}

pub fn evaluate_index_health_with_in(
    journal: &Path,
    observations: &IndexingObservations,
    locale: &str,
) -> IndexHealth {
    match inspect_index(journal) {
        Ok(status) => evaluate_index_health_of_in(journal, &status, observations, locale),
        Err(error) => {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.doctor.search.log.unavailable",
                    [("error", &(error))]
                )
            );
            with_work_list(journal, unmeasured(locale), locale)
        }
    }
}

/// Minimum discovered or indexed entries before a slow measurement is kept.
const MIN_KEPT_MEASUREMENT_ENTRIES: usize = 64;

/// An index that cannot be read keeps nothing, so each read measures it.
fn status_is_keepable(status: &IndexStatus) -> bool {
    !matches!(status.database, IndexDatabase::Unreadable(_))
        && (status.discovered >= MIN_KEPT_MEASUREMENT_ENTRIES
            || status.indexed >= MIN_KEPT_MEASUREMENT_ENTRIES)
}

/// A measurement, and whether something it found had waited long enough to tell
/// the owner about. That is settled when the journal is measured: a kept
/// measurement can be minutes old, and what it found is often indexed since.
struct Measured {
    started: Instant,
    finished: Instant,
    status: IndexStatus,
    change_waited: bool,
}

static MEASUREMENTS: LazyLock<KeptReadings<Measured>> = LazyLock::new(KeptReadings::default);

type Measurement = Result<Arc<Measured>, String>;

/// Keep a cold or refreshed result until a reader receives it, including a failed walk or
/// an unreadable database which would never enter the normal cache.
#[derive(Default)]
struct IndexCheck {
    generation: u64,
    result: Mutex<Option<Measurement>>,
    ready: Condvar,
}

impl IndexCheck {
    fn remove(self: &Arc<Self>, root: &Path) {
        let mut first = CHECKS.lock().unwrap();
        if first.get(root).is_some_and(|c| Arc::ptr_eq(c, self)) {
            first.remove(root);
        }
    }
}

static CHECKS: LazyLock<Mutex<HashMap<PathBuf, Arc<IndexCheck>>>> = LazyLock::new(Mutex::default);

fn recent_status(
    journal: &Path,
    reader: Reader,
    wait: Option<Duration>,
    inspect: impl FnOnce(&Path) -> Result<IndexStatus, StoreError> + Send + 'static,
) -> Option<Measurement> {
    let mut inspect = Some(inspect);
    loop {
        let generation = whole_journal_restore_generation(journal);
        let current = inspect.take();
        let result = check_status(
            journal,
            reader,
            wait,
            generation,
            move |path| match current {
                Some(first) => first(path),
                None => inspect_index(path),
            },
        );
        if whole_journal_restore_generation(journal) == generation {
            return result;
        }
        if wait.is_some() {
            return None;
        }
        // A restore overtook this read. Search and Home require a measurement.
    }
}

fn check_status(
    journal: &Path,
    reader: Reader,
    wait: Option<Duration>,
    generation: u64,
    inspect: impl FnOnce(&Path) -> Result<IndexStatus, StoreError> + Send + 'static,
) -> Option<Measurement> {
    let check = {
        let mut checks = CHECKS.lock().unwrap();
        let previous = match MEASUREMENTS.last(journal) {
            Some((value, true)) => return Some(Ok(value)),
            Some((value, false)) => Some(value),
            None => None,
        };
        let check = if let Some(check) = checks.get(journal).filter(|c| c.generation == generation)
        {
            Arc::clone(check)
        } else {
            let check = Arc::new(IndexCheck {
                generation,
                ..Default::default()
            });
            checks.insert(journal.to_owned(), Arc::clone(&check));
            let task = Arc::clone(&check);
            let root = journal.to_owned();
            std::thread::spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    MEASUREMENTS.read_and_keep(&root, |journal| {
                        let started = Instant::now();
                        let status = inspect(journal).map_err(|e| e.to_string())?;
                        Ok(Reading {
                            keepable: status_is_keepable(&status),
                            value: Measured {
                                started,
                                change_waited: change_waited(journal, &status, SystemTime::now()),
                                finished: Instant::now(),
                                status,
                            },
                        })
                    })
                }))
                .unwrap_or_else(|_| Err("index check panicked".into()));
                *task.result.lock().unwrap() = Some(result);
                task.ready.notify_all();
                if MEASUREMENTS.last(&root).is_some() {
                    task.remove(&root);
                }
            });
            check
        };
        if reader == Reader::Page
            && let Some(previous) = previous
        {
            return Some(Ok(previous));
        }
        check
    };
    let guard = check.result.lock().unwrap();
    let result = match wait {
        Some(limit) => {
            check
                .ready
                .wait_timeout_while(guard, limit, |r| r.is_none())
                .unwrap()
                .0
        }
        None => check.ready.wait_while(guard, |r| r.is_none()).unwrap(),
    }
    .clone()?;
    check.remove(journal);
    Some(result)
}

/// How long a change waits for search before a page says so. A journal that is
/// taking things in always has one or two on the way.
const WORTH_SAYING_AFTER: Duration = Duration::from_secs(600);

/// Whether something the index has yet to take in happened that long ago. The
/// next scan settles neither a row only a full rescan removes nor an unfinished
/// classification, so those always count.
fn change_waited(journal: &Path, status: &IndexStatus, now: SystemTime) -> bool {
    let arrivals = status.stale.iter().chain(&status.missing);
    !status.retained.is_empty()
        || status.classification == ClassificationProgress::Incomplete
        || arrivals
            .filter_map(|rel| arrived_at(journal, rel))
            .chain(
                status
                    .orphaned
                    .iter()
                    .filter_map(|rel| left_at(journal, rel)),
            )
            .any(|changed| {
                now.duration_since(changed)
                    .is_ok_and(|waited| waited >= WORTH_SAYING_AFTER)
            })
}

/// When a file the index names was last written here. A copy can keep the date
/// of its original, so one newer on this disk than its own date counts from then.
fn arrived_at(journal: &Path, rel: &str) -> Option<SystemTime> {
    let metadata = std::fs::metadata(journal.join("chronicle").join(rel))
        .or_else(|_| std::fs::metadata(journal.join(rel)))
        .ok()?;
    let modified = metadata.modified().ok()?;
    Some(
        metadata
            .created()
            .map_or(modified, |created| created.max(modified)),
    )
}

/// The latest a file the index still names can have gone away: when its folder,
/// or the nearest one left, last changed.
fn left_at(journal: &Path, rel: &str) -> Option<SystemTime> {
    let chronicle = journal.join("chronicle");
    let day = Path::new(rel).components().next()?;
    let base = if chronicle.join(day).exists() {
        chronicle
    } else {
        journal.to_path_buf()
    };
    base.join(rel)
        .ancestors()
        .skip(1)
        .find_map(|folder| std::fs::metadata(folder).ok()?.modified().ok())
}

/// A change still on its way isn't news on a page: search reads as up to date
/// until something has waited [`WORTH_SAYING_AFTER`]. The counts stay as measured.
fn without_routine_changes(
    mut health: IndexHealth,
    change_waited: bool,
    locale: &str,
) -> IndexHealth {
    let queue_waited = health
        .oldest_queued_age_ms
        .is_some_and(|age| Duration::from_millis(age) >= WORTH_SAYING_AFTER);
    if health.state == IndexHealthState::Behind
        && !(change_waited || queue_waited || health.check_overdue)
    {
        health.state = IndexHealthState::Ok;
        health.text = text(locale, INDEX_TEXT_OK);
    }
    health
}

/// A fresh search verdict. Only a failed publication on a still-outstanding
/// path can add an issue beyond the measured status and work list. Healthy
/// journals need no publication history for this check.
pub fn search_index_failing(journal: &Path, now: Timestamp) -> bool {
    let status = inspect_index(journal);
    search_problem(journal, now, ENGLISH, status.as_ref()).is_some()
}

/// The last search problem to show on the dashboard, in its requested locale,
/// for the navigation badge's background check. It shares the health page's
/// kept measurement, so the two surfaces walk an expensive journal once
/// between them, not once each.
pub fn dashboard_search_problem(journal: &Path, now: Timestamp, locale: &str) -> Option<String> {
    let measured = recent_status(journal, Reader::Worker, None, inspect_index)?;
    let status = measured.as_ref().map(|measured| &measured.status);
    search_problem(journal, now, locale, status)
}

fn search_problem(
    journal: &Path,
    now: Timestamp,
    locale: &str,
    status: Result<&IndexStatus, impl std::fmt::Display>,
) -> Option<String> {
    let status = match status {
        Ok(status) => status,
        Err(error) => {
            log::warn!("search index status unavailable: {error}");
            return Some(with_work_list(journal, unmeasured(locale), locale).text);
        }
    };
    let health = with_work_list(
        journal,
        index_health_from_outcomes(status, &[], locale),
        locale,
    );
    if health.state == IndexHealthState::Failing {
        return Some(health.text);
    }
    if status.missing.is_empty() && status.stale.is_empty() {
        return None;
    }
    let observations = read_indexing_observations(journal, now);
    let health = evaluate_index_health_of_in(journal, status, &observations, locale);
    (health.state == IndexHealthState::Failing).then_some(health.text)
}

/// Share the first walk and the kept reading across frequent callers.
/// Doctor and explicit index status checks still measure fresh.
pub fn evaluate_index_health_recent(
    journal: &Path,
    observations: &IndexingObservations,
) -> IndexHealth {
    evaluate_index_health_recent_in(journal, observations, ENGLISH)
}

pub fn evaluate_index_health_recent_in(
    journal: &Path,
    observations: &IndexingObservations,
    locale: &str,
) -> IndexHealth {
    recent_health(journal, observations, locale, None)
}

/// The status view can show a check in progress while the first walk runs.
pub fn index_health_for_report(
    journal: &Path,
    observations: &IndexingObservations,
    locale: &str,
) -> IndexHealth {
    recent_health(
        journal,
        observations,
        locale,
        Some(crate::kept_reading::EXPENSIVE_READING),
    )
}

fn recent_health(
    journal: &Path,
    observations: &IndexingObservations,
    locale: &str,
    wait: Option<Duration>,
) -> IndexHealth {
    match recent_status(journal, Reader::Page, wait, inspect_index) {
        None => with_work_list(
            journal,
            IndexHealth {
                state: IndexHealthState::Checking,
                failure: None,
                text: text(locale, "journal.window.system.health.index.checking"),
                ..unmeasured(locale)
            },
            locale,
        ),
        Some(Ok(measured)) => {
            let health = index_health_from(&measured.status, observations, locale);
            let health = with_queued_work(journal, health, locale);
            let health = without_routine_changes(health, measured.change_waited, locale);
            let mut health = with_repeated_rebuild(journal, health, locale);
            if measured.finished.elapsed() >= crate::kept_reading::REUSE_FOR {
                health.refreshing_age_seconds = Some(measured.started.elapsed().as_secs());
            }
            health
        }
        Some(Err(error)) => {
            log::warn!("search index status unavailable: {error}");
            with_work_list(journal, unmeasured(locale), locale)
        }
    }
}

/// The journal walk itself failed; the scan's walk fails the same way.
fn unmeasured(locale: &str) -> IndexHealth {
    IndexHealth {
        state: IndexHealthState::Failing,
        failure: Some(IndexFailure::ScanFailed),
        text: text(locale, INDEX_TEXT_FAILED_FILES),
        pending: 0,
        stale: 0,
        missing: 0,
        orphaned: 0,
        retained: 0,
        failed: 0,
        discovered: 0,
        indexed: 0,
        generation: None,
        last_scan_at_ms: None,
        queued: 0,
        failed_deletions: 0,
        last_finished_check_at_ms: None,
        check_indexed: 0,
        check_removed: 0,
        oldest_queued_age_ms: None,
        check_overdue: false,
        retained_prune_guarded: false,
        gone_days: 0,
        indexed_days: 0,
        edges_failed: false,
        edges_failed_attempts: 0,
        unmeasured: true,
        refreshing_age_seconds: None,
    }
}

/// As [`evaluate_index_health_with`], for a caller that already measured the
/// index: measuring walks the journal, so a caller that needs the status too
/// measures once.
#[must_use]
pub fn evaluate_index_health_of(
    journal: &Path,
    status: &IndexStatus,
    observations: &IndexingObservations,
) -> IndexHealth {
    evaluate_index_health_of_in(journal, status, observations, ENGLISH)
}

#[must_use]
pub fn evaluate_index_health_of_in(
    journal: &Path,
    status: &IndexStatus,
    observations: &IndexingObservations,
    locale: &str,
) -> IndexHealth {
    with_work_list(
        journal,
        index_health_from(status, observations, locale),
        locale,
    )
}

/// The part of the health value that the measured status and the recorded
/// update outcomes decide. Every surface also needs the work list.
fn index_health_from(
    status: &IndexStatus,
    observations: &IndexingObservations,
    locale: &str,
) -> IndexHealth {
    index_health_from_outcomes(status, &observations.outcomes, locale)
}

fn index_health_from_outcomes(
    status: &IndexStatus,
    outcomes: &[crate::IndexingAttemptObservation],
    locale: &str,
) -> IndexHealth {
    let behind = |path: &String| {
        status.stale.contains(path) || status.missing.contains(path) || status.failed.contains(path)
    };
    let failed = outcomes
        .iter()
        .filter(|o| matches!(o.outcome.as_str(), "failed" | "declined" | "ambiguous"))
        .map(|o| &o.identity)
        .filter(|identity| behind(identity))
        .chain(status.failed.iter())
        // A file whose modification time cannot be read is one the scan skips
        // and warns about every time.
        .chain(status.unreadable.iter())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        + status.unattributed_failures;
    let pending = status.pending();
    let retained = status.retained.len();
    let scan_stopped = status
        .last_scan
        .as_ref()
        .is_some_and(|scan| scan.error.is_some());

    let failure = if matches!(status.database, IndexDatabase::Unreadable(_)) {
        Some(IndexFailure::Unreadable)
    } else if status.stamp_error.is_some() {
        Some(IndexFailure::StampUnreadable)
    } else if !status.writable() {
        Some(IndexFailure::NewerGeneration)
    } else if status.memberships_missing {
        Some(IndexFailure::MembershipsMissing)
    } else if matches!(
        status.classification,
        ClassificationProgress::Stalled { .. }
    ) {
        Some(IndexFailure::ClassificationStalled)
    } else if scan_stopped {
        Some(IndexFailure::ScanFailed)
    } else if failed > 0 {
        Some(IndexFailure::FailedFiles)
    } else {
        None
    };

    let state = if failure.is_some() {
        IndexHealthState::Failing
    } else if building(status) {
        IndexHealthState::Building
    } else if pending > 0
        || retained > 0
        || status.classification == ClassificationProgress::Incomplete
    {
        IndexHealthState::Behind
    } else {
        IndexHealthState::Ok
    };

    let text = match (state, failure) {
        (_, Some(IndexFailure::Unreadable)) => text(locale, INDEX_TEXT_UNREADABLE),
        (_, Some(IndexFailure::NewerGeneration)) => text(locale, INDEX_TEXT_NEWER_GENERATION),
        (_, Some(IndexFailure::MembershipsMissing | IndexFailure::StampUnreadable)) => {
            text(locale, INDEX_TEXT_REPAIR)
        }
        (_, Some(IndexFailure::ClassificationStalled)) => {
            text(locale, INDEX_TEXT_CLASSIFICATION_STALLED)
        }
        (_, Some(IndexFailure::FailedFiles | IndexFailure::ScanFailed)) => {
            text(locale, INDEX_TEXT_FAILED_FILES)
        }
        (IndexHealthState::Building, None) => text(locale, INDEX_TEXT_BUILDING),
        // Nothing the next scan does removes retained rows, so their line makes
        // no catching-up promise.
        (IndexHealthState::Behind, None) if pending == 0 && retained > 0 => {
            retained_text_in(retained, locale)
        }
        (IndexHealthState::Behind, None) => behind_text_in(pending, locale),
        _ => text(locale, INDEX_TEXT_OK),
    };

    IndexHealth {
        state,
        failure,
        text,
        pending,
        stale: status.stale.len(),
        missing: status.missing.len(),
        orphaned: status.orphaned.len(),
        retained,
        failed,
        discovered: status.discovered,
        indexed: status.indexed,
        generation: status
            .stamp
            .as_ref()
            .map(solstone_core_indexer_store::generation::IndexStamp::effective_generation),
        last_scan_at_ms: status.last_scan.as_ref().map(|scan| scan.finished_at_ms),
        queued: 0,
        failed_deletions: 0,
        last_finished_check_at_ms: None,
        check_indexed: 0,
        check_removed: 0,
        oldest_queued_age_ms: None,
        check_overdue: false,
        retained_prune_guarded: status
            .last_scan
            .as_ref()
            .is_some_and(|scan| scan.retained_prune_guarded),
        gone_days: status.last_scan.as_ref().map_or(0, |scan| scan.gone_days),
        indexed_days: status
            .last_scan
            .as_ref()
            .map_or(0, |scan| scan.indexed_days),
        edges_failed: false,
        edges_failed_attempts: 0,
        unmeasured: false,
        refreshing_age_seconds: None,
    }
}

fn with_work_list(journal: &Path, health: IndexHealth, locale: &str) -> IndexHealth {
    with_repeated_rebuild(journal, with_queued_work(journal, health, locale), locale)
}

fn with_queued_work(journal: &Path, mut health: IndexHealth, locale: &str) -> IndexHealth {
    match solstone_core_indexer_store::todo::inspect(journal) {
        Ok(todo) => {
            // Queued connections refreshes are not search work: search can be
            // current while they run, a slice at a time, for a long while.
            let edges = solstone_core_indexer_store::todo::Token::Edges.key();
            health.queued = todo.keys.iter().filter(|key| *key != edges).count();
            health.oldest_queued_age_ms = todo.oldest_enqueued_ms.map(|enqueued| {
                solstone_core_indexer_store::todo::now_ms().saturating_sub(enqueued)
            });
            health.failed_deletions = todo.failed_deletions;
            health.edges_failed = todo.edges_failed;
            health.edges_failed_attempts = todo.edges_failed_attempts;
            health.pending = health.pending.max(health.queued);
            if health.failed_deletions > 0
                && health.failure.is_none_or(|failure| {
                    matches!(
                        failure,
                        IndexFailure::FailedFiles | IndexFailure::ScanFailed
                    )
                })
            {
                health.state = IndexHealthState::Failing;
                health.failure = Some(IndexFailure::FailedDeletions);
                health.text = text(
                    locale,
                    "journal.window.system.health.index.failed.deletions",
                );
            } else if todo.failed_tokens > 0
                && health.failure.is_none_or(|failure| {
                    matches!(
                        failure,
                        IndexFailure::FailedFiles | IndexFailure::ScanFailed
                    )
                })
            {
                health.state = IndexHealthState::Failing;
                health.failure = Some(IndexFailure::FailedWork);
                health.text = text(locale, INDEX_TEXT_FAILED_FILES);
            } else if health.queued > 0 && health.state == IndexHealthState::Ok {
                health.state = IndexHealthState::Behind;
                health.text = text(locale, "journal.window.system.health.index.catching.up");
            }
            // Ahead of whatever else the damage made it read as, because this one
            // says what's happening about it.
            if todo.index_check {
                health.state = IndexHealthState::Failing;
                health.failure = Some(IndexFailure::DamageCheck);
                health.text = text(locale, INDEX_TEXT_DAMAGE_CHECK);
            }
        }
        Err(error) => {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.doctor.search.log.work",
                    [("error", &(error))]
                )
            );
            health.state = IndexHealthState::Failing;
            health.failure = Some(IndexFailure::ScanFailed);
            health.text = text(
                locale,
                "journal.window.system.health.index.queued.unavailable",
            );
        }
    }
    if let Ok(conn) = solstone_core_indexer_store::open_index_reader(journal) {
        match solstone_core_indexer_store::generation::read_last_finished_check(&conn) {
            Ok(Some(check)) => {
                health.last_finished_check_at_ms = Some(check.finished_at_ms);
                health.check_indexed = check.indexed;
                health.check_removed = check.removed;
                health.check_overdue = check_overdue(
                    check.finished_at_ms,
                    last_catch_all_run_ms(journal),
                    solstone_core_indexer_store::todo::now_ms() as i64,
                );
            }
            Ok(None) => {}
            Err(error) => log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.doctor.search.log.finished",
                    [("error", &(error))]
                )
            ),
        }
    }
    if health.check_overdue
        && health.failure.is_none()
        && matches!(
            health.state,
            IndexHealthState::Ok | IndexHealthState::Behind
        )
    {
        health.state = IndexHealthState::Behind;
        health.text = text(locale, INDEX_TEXT_CHECK_OVERDUE);
    }
    health
}

fn with_repeated_rebuild(journal: &Path, mut health: IndexHealth, locale: &str) -> IndexHealth {
    if solstone_core_indexer_store::recovery::rebuilt_more_than_once_this_week(journal) {
        health.text = format!(
            "{} {}",
            health.text,
            text(locale, INDEX_TEXT_REPEATED_REBUILD)
        );
    }
    health
}

/// How old the last finished daily check may be before an unfinished run
/// after it reads as behind.
const CHECK_OVERDUE_AFTER_MS: i64 = 48 * 3_600_000;
/// A run that ends this long after the check it finished is a later run.
const LATER_RUN_MS: i64 = 3_600_000;
/// The schedule entry that runs the daily search check.
const CATCH_ALL_ENTRY: &str = "search-catch-all";

/// The daily check is overdue when the last one that finished is more than
/// two days old and the check has run since without finishing. A journal
/// that was not running (a laptop shut over a weekend, a phone app not
/// opened) has no later run, so it never reads overdue for being off; it runs
/// its check when it next starts.
fn check_overdue(finished_at_ms: i64, last_run_ms: Option<i64>, now_ms: i64) -> bool {
    now_ms.saturating_sub(finished_at_ms) > CHECK_OVERDUE_AFTER_MS
        && last_run_ms.is_some_and(|run| run > finished_at_ms.saturating_add(LATER_RUN_MS))
}

/// When the scheduler last ended a run of the daily search check, if it
/// recorded one.
fn last_catch_all_run_ms(journal: &Path) -> Option<i64> {
    let bytes = std::fs::read(journal.join("health/scheduler.json")).ok()?;
    let state: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let seconds = state.get(CATCH_ALL_ENTRY)?.get("last_run")?.as_f64()?;
    Some((seconds * 1000.0) as i64)
}

/// Building means the index holds less than half of what it should: nothing
/// at all yet, or a rebuild that has not passed the halfway mark. A finished
/// rebuild whose flag never cleared, with ordinary changes pending, is behind.
fn building(status: &IndexStatus) -> bool {
    let missing = status.missing.len();
    missing > 0
        && (status.current == 0
            || (status.build == Some(IndexBuildLifecycle::Building) && missing > status.current))
}

/// The line for rows of removed entries that only a full rescan removes.
#[must_use]
pub fn retained_text(retained: usize) -> String {
    retained_text_in(retained, ENGLISH)
}

fn retained_text_in(retained: usize, locale: &str) -> String {
    render_count(
        locale,
        "journal.window.system.health.index.retained.count",
        retained as u64,
    )
}

/// The behind line. A classification pass with nothing pending on disk reads
/// as catching up without a count.
#[must_use]
pub fn behind_text(pending: usize) -> String {
    behind_text_in(pending, ENGLISH)
}

fn behind_text_in(pending: usize, locale: &str) -> String {
    if pending == 0 {
        text(locale, "journal.window.system.health.index.catching.up")
    } else {
        render_count(
            locale,
            "journal.window.system.health.index.behind.count",
            pending as u64,
        )
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use solstone_core_indexer_store::generation::IndexStamp;

    use super::*;
    use crate::indexing_observation::{IndexingAttemptObservation, IndexingDiagnostics};

    #[test]
    fn restore_during_a_walk_only_allows_pending_for_bounded_readers() {
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
        };
        for wait in [None, Some(Duration::from_secs(5))] {
            let journal = tempfile::tempdir().unwrap();
            let reading = recent_status(journal.path(), Reader::Page, wait, |path| {
                let source = WholeJournalRestoreSource::Byo {
                    repository: "repo".into(),
                    backend: "s3".into(),
                };
                let record =
                    publish_whole_journal_restore(path, &source, &"a".repeat(64), "/journal")
                        .unwrap();
                clear_whole_journal_restore(path, &record).unwrap();
                Err(StoreError::MissingFile(path.to_owned()))
            });
            if wait.is_some() {
                assert!(reading.is_none());
            } else {
                assert!(reading.unwrap().is_ok());
            }
        }
    }

    #[test]
    fn a_failed_refresh_reaches_the_next_reader_before_retry() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let old = Instant::now() - crate::kept_reading::REUSE_FOR;
        MEASUREMENTS.keep(
            root,
            Measured {
                started: old,
                finished: old,
                status: inspect_index(root).unwrap(),
                change_waited: false,
            },
            crate::kept_reading::REUSE_FOR,
        );
        let (send, release) = std::sync::mpsc::channel();
        let last = recent_status(root, Reader::Page, Some(Duration::ZERO), move |path| {
            release.recv_timeout(Duration::from_secs(5)).unwrap();
            Err(StoreError::MissingFile(path.to_owned()))
        });
        assert_eq!(last.unwrap().unwrap().started, old);
        let check = Arc::clone(CHECKS.lock().unwrap().get(root).unwrap());
        send.send(()).unwrap();
        let (guard, _) = check
            .ready
            .wait_timeout_while(check.result.lock().unwrap(), Duration::from_secs(5), |r| {
                r.is_none()
            })
            .unwrap();
        assert!(guard.is_some());
        drop(guard);
        assert!(
            recent_status(root, Reader::Page, Some(Duration::ZERO), inspect_index)
                .unwrap()
                .is_err()
        );
        assert!(
            recent_status(root, Reader::Page, None, inspect_index)
                .unwrap()
                .is_ok()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cold_walk_outlives_the_request_and_delivers_even_an_error_or_small_result() {
        for fail in [false, true] {
            let journal = tempfile::tempdir().unwrap();
            let root = journal.path();
            let (send, release) = std::sync::mpsc::channel();
            assert!(
                recent_status(root, Reader::Page, Some(Duration::ZERO), move |p| {
                    release.recv_timeout(Duration::from_secs(10)).unwrap();
                    if fail {
                        return Err(StoreError::MissingFile(p.to_owned()));
                    }
                    inspect_index(p)
                })
                .is_none()
            );
            let observations = read_indexing_observations(root, Timestamp::now());
            let pending = index_health_for_report(root, &observations, ENGLISH);
            assert_eq!(pending.state, IndexHealthState::Checking);
            assert!(pending.unmeasured);
            send.send(()).unwrap();
            let next = recent_status(root, Reader::Page, Some(Duration::from_secs(5)), |_| {
                panic!("second walk")
            })
            .expect("lost the result");
            assert_eq!(next.is_err(), fail);
            assert!(
                recent_status(root, Reader::Page, None, inspect_index)
                    .unwrap()
                    .is_ok()
            );
        }
    }

    fn indexed_journal_with_damage() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        for index in 0..60 {
            let source = journal
                .path()
                .join(format!("imports/fixture{index}/summary.md"));
            std::fs::create_dir_all(source.parent().unwrap()).unwrap();
            std::fs::write(&source, format!("kestrel {index} {}", "word ".repeat(40))).unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
        let db = solstone_core_indexer_store::db::db_path(journal.path());
        rusqlite::Connection::open(&db)
            .unwrap()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .unwrap();
        std::fs::write(&db, [0x5a; 8192]).unwrap();
        journal
    }

    #[test]
    fn a_damaged_index_says_it_is_being_checked_ahead_of_unreadable() {
        let journal = indexed_journal_with_damage();
        let unreported = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(unreported.failure, Some(IndexFailure::Unreadable));
        solstone_core_indexer_store::recovery::report_index_damage(journal.path());
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.state, IndexHealthState::Failing);
        assert_eq!(health.failure, Some(IndexFailure::DamageCheck));
        assert_eq!(
            health.text,
            "search found a problem with its index and is checking it."
        );
        assert_eq!(health.queued, 0, "a check is not search work");
    }

    /// The second check's wait moved along by hand, since the clock seam is the store's.
    fn recover(journal: &std::path::Path) {
        use solstone_core_indexer_store::todo::{DrainOptions, drain};
        solstone_core_indexer_store::recovery::report_index_damage(journal);
        assert!(drain(journal, DrainOptions::default()).unwrap().timed_out);
        let due = std::fs::read_dir(journal.join("indexer/todo"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                std::fs::read_to_string(path).is_ok_and(|text| text.contains("@index-check"))
            })
            .unwrap();
        let mut entry: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&due).unwrap()).unwrap();
        entry["not_before_ms"] = serde_json::json!(0);
        std::fs::write(&due, serde_json::to_vec(&entry).unwrap()).unwrap();
        for _ in 0..5 {
            drain(journal, DrainOptions::default()).unwrap();
        }
    }

    #[test]
    fn health_reads_true_through_a_recovery_and_notes_a_second() {
        let journal = indexed_journal_with_damage();
        recover(journal.path());
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.failure, None, "{health:?}");
        assert_eq!(health.state, IndexHealthState::Ok);
        assert_eq!(health.text, "search is up to date with your journal.");

        let db = solstone_core_indexer_store::db::db_path(journal.path());
        rusqlite::Connection::open(&db)
            .unwrap()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .unwrap();
        std::fs::write(&db, [0x5a; 8192]).unwrap();
        recover(journal.path());
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.state, IndexHealthState::Ok);
        assert!(
            health.text.contains("search has had to rebuild itself more than once this week, which can mean the disk is failing."),
            "{health:?}"
        );
    }

    #[test]
    fn a_queued_connections_refresh_leaves_search_current() {
        let journal = tempfile::tempdir().unwrap();
        let source = journal.path().join("imports/fixture/summary.md");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, "kestrel").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
        let before = evaluate_index_health(journal.path(), Timestamp::now());
        solstone_core_indexer_store::todo::enqueue_token(
            journal.path(),
            solstone_core_indexer_store::todo::Token::Edges,
        )
        .unwrap();
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.queued, 0);
        assert_ne!(health.state, IndexHealthState::Behind);
        assert_eq!(health.state, before.state);
        assert_eq!(health.text, before.text);
    }

    #[test]
    fn a_dropped_present_failure_keeps_its_reason_until_the_file_indexes() {
        let journal = tempfile::tempdir().unwrap();
        let source = journal.path().join("imports/fixture/summary.md");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, "original kestrel").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        let original_mtime = std::fs::metadata(&source).unwrap().modified().unwrap();
        std::fs::write(&source, [0xff]).unwrap();
        // Setting a time needs a writable handle on Windows.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(original_mtime)
            .unwrap();
        solstone_core_indexer_store::todo::enqueue_path(journal.path(), &source).unwrap();
        for _ in 0..3 {
            let report = solstone_core_indexer_store::todo::drain(
                journal.path(),
                solstone_core_indexer_store::todo::DrainOptions {
                    force: true,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(report.failed, 1);
        }
        assert!(
            solstone_core_indexer_store::todo::inspect(journal.path())
                .unwrap()
                .keys
                .is_empty()
        );
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.failure, Some(IndexFailure::FailedFiles));
        assert!(health.failed > 0);
        let observations = read_indexing_observations(journal.path(), Timestamp::now());
        assert!(
            observations
                .outcomes
                .iter()
                .any(|entry| entry.path == "imports/fixture/summary.md"
                    && entry.outcome == "failed"
                    && entry.cause.is_some())
        );
        solstone_core_indexer_store::todo::drain(journal.path(), Default::default()).unwrap();
        assert!(evaluate_index_health(journal.path(), Timestamp::now()).failed > 0);
        std::fs::write(&source, "repaired kestrel").unwrap();
        // Setting a time needs a writable handle on Windows.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(original_mtime)
            .unwrap();
        let check = solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        assert_eq!((check.indexed, check.failed), (1, 0));
        assert_eq!(
            evaluate_index_health(journal.path(), Timestamp::now()).failed,
            0
        );
    }

    #[test]
    fn failed_deletions_stay_visible_after_an_empty_day_light_check() {
        let journal = tempfile::tempdir().unwrap();
        let key = "20260101/device/120000_60/talents/activity.md";
        solstone_core_indexer_store::todo::enqueue_path(journal.path(), Path::new(key)).unwrap();
        let path = std::fs::read_dir(journal.path().join("indexer/todo"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut entry: solstone_core_indexer_store::todo::Entry =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        entry.attempts = 3;
        entry.not_before_ms = u64::MAX;
        std::fs::write(path, serde_json::to_vec(&entry).unwrap()).unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        let health = evaluate_index_health_with(journal.path(), &observations(&[]));
        assert_eq!(health.failure, Some(IndexFailure::FailedDeletions));
        assert_eq!((health.queued, health.failed_deletions), (1, 1));
        assert!(health.last_finished_check_at_ms.is_some());
        assert_eq!(health.check_removed, 0);
        let mut unreadable = unmeasured(ENGLISH);
        unreadable.failure = Some(IndexFailure::Unreadable);
        assert_eq!(
            with_work_list(journal.path(), unreadable, ENGLISH).failure,
            Some(IndexFailure::Unreadable)
        );
    }

    /// A page is quiet about a change that has only just arrived, and says so once
    /// it has waited, by its own date or in the queue. Diagnostics report both.
    #[test]
    fn a_page_reports_a_change_only_once_it_has_waited() {
        let journal = tempfile::tempdir().unwrap();
        let talents = journal.path().join("chronicle/20260101/talents");
        std::fs::create_dir_all(&talents).unwrap();
        std::fs::write(talents.join("flow.md"), "# Flow\n\none").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
        std::fs::write(talents.join("plan.md"), "# Plan\n\ntwo").unwrap();

        let page = || evaluate_index_health_recent(journal.path(), &observations(&[]));
        assert_eq!((page().state, page().pending), (IndexHealthState::Ok, 1));
        assert_eq!(page().text, text(ENGLISH, INDEX_TEXT_OK));
        assert_eq!(
            evaluate_index_health(journal.path(), Timestamp::now()).state,
            IndexHealthState::Behind
        );

        // The rule is read at the time of the measurement, not of the page.
        let status = inspect_index(journal.path()).unwrap();
        let later = |by| change_waited(journal.path(), &status, SystemTime::now() + by);
        assert!(!later(WORTH_SAYING_AFTER / 2));
        assert!(later(WORTH_SAYING_AFTER * 2));

        // What only a full rescan settles isn't hidden by a file that just came.
        let mut kept = inspect_index(journal.path()).unwrap();
        kept.retained = set(&["20250101/talents/gone.md"]);
        assert!(change_waited(journal.path(), &kept, SystemTime::now()));

        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        std::fs::remove_file(talents.join("plan.md")).unwrap();
        assert_eq!((page().state, page().orphaned), (IndexHealthState::Ok, 1));
        let gone = inspect_index(journal.path()).unwrap();
        let later = |by| change_waited(journal.path(), &gone, SystemTime::now() + by);
        assert!(!later(WORTH_SAYING_AFTER / 2));
        assert!(later(WORTH_SAYING_AFTER * 2));

        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        solstone_core_indexer_store::todo::enqueue_path(journal.path(), &talents.join("flow.md"))
            .unwrap();
        assert_eq!((page().state, page().queued), (IndexHealthState::Ok, 1));
        let mut waited = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(waited.state, IndexHealthState::Behind);
        waited.oldest_queued_age_ms = Some(WORTH_SAYING_AFTER.as_millis() as u64);
        assert_eq!(
            without_routine_changes(waited, false, ENGLISH).state,
            IndexHealthState::Behind
        );
    }

    /// The scan counts a file rewritten at another length as changed, whatever
    /// its time. The status didn't, so a failed update to it went unreported.
    #[test]
    fn a_failed_update_shows_when_only_the_files_length_changed() {
        let journal = tempfile::tempdir().unwrap();
        let note = journal.path().join("chronicle/20260101/talents/flow.md");
        std::fs::create_dir_all(note.parent().unwrap()).unwrap();
        std::fs::write(&note, "# Flow\n\none").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
        let now = Timestamp::now();
        let logs = journal.path().join("chronicle/20260101/health");
        std::fs::create_dir_all(&logs).unwrap();
        let attempt = serde_json::json!({
            "ts": now.as_millisecond(),
            "event": "index.attempt",
            "path": "20260101/talents/flow.md",
            "outcome": "failed",
        });
        std::fs::write(logs.join("think.jsonl"), attempt.to_string() + "\n").unwrap();
        let failing = || {
            let observations = read_indexing_observations(journal.path(), now);
            assert_eq!(observations.outcomes.len(), 1);
            [
                evaluate_index_health(journal.path(), now).failure
                    == Some(IndexFailure::FailedFiles),
                evaluate_index_health_recent(journal.path(), &observations).failure
                    == Some(IndexFailure::FailedFiles),
                dashboard_search_problem(journal.path(), now, ENGLISH).is_some(),
                search_index_failing(journal.path(), now),
            ]
        };
        assert_eq!(failing(), [false; 4]);

        let modified = std::fs::metadata(&note).unwrap().modified().unwrap();
        std::fs::write(&note, "# Flow\n\none and more").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&note)
            .unwrap()
            .set_modified(modified)
            .unwrap();
        assert_eq!(failing(), [true; 4]);

        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        assert_eq!(failing(), [false; 4]);
    }

    /// A journal whose last finished daily check ended `age_ms` ago, and a
    /// scheduler that last ended a run of it `run_age_ms` ago, if at all.
    fn checked_journal(age_ms: i64, run_age_ms: Option<i64>) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let source = journal.path().join("imports/fixture/summary.md");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, "kestrel").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        let now = solstone_core_indexer_store::todo::now_ms() as i64;
        let conn =
            rusqlite::Connection::open(solstone_core_indexer_store::db::db_path(journal.path()))
                .unwrap();
        let value: String = conn
            .query_row(
                "SELECT value FROM index_meta WHERE key = 'last_finished_check'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&value).unwrap();
        value["finished_at_ms"] = serde_json::json!(now - age_ms);
        conn.execute(
            "REPLACE INTO index_meta(key, value) VALUES ('last_finished_check', ?)",
            [value.to_string()],
        )
        .unwrap();
        if let Some(run_age_ms) = run_age_ms {
            std::fs::create_dir_all(journal.path().join("health")).unwrap();
            std::fs::write(
                journal.path().join("health/scheduler.json"),
                serde_json::json!({"search-catch-all": {
                    "last_run": (now - run_age_ms) as f64 / 1000.0,
                    "last_status": "1",
                }})
                .to_string(),
            )
            .unwrap();
        }
        journal
    }

    const HOUR: i64 = 3_600_000;

    #[test]
    fn a_daily_check_that_runs_without_finishing_for_two_days_reads_behind() {
        let journal = checked_journal(72 * HOUR, Some(2 * HOUR));
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert!(health.check_overdue);
        assert_eq!(health.state, IndexHealthState::Behind);
        assert_eq!(
            health.text,
            "search's daily check hasn't finished in over two days, so some changes may be missing from search."
        );
    }

    #[test]
    fn a_journal_that_was_off_or_is_new_does_not_read_overdue() {
        // Off over a weekend: the last run is the one that finished the check.
        for run in [Some(72 * HOUR - 60_000), None] {
            let journal = checked_journal(72 * HOUR, run);
            let health = evaluate_index_health(journal.path(), Timestamp::now());
            assert!(!health.check_overdue, "{run:?}");
            assert_eq!(health.state, IndexHealthState::Ok, "{run:?}");
        }
        // A run that failed after a check under two days old is not yet overdue.
        let recent = checked_journal(30 * HOUR, Some(2 * HOUR));
        assert!(!evaluate_index_health(recent.path(), Timestamp::now()).check_overdue);
        // A new journal has no finished check to be late on.
        let fresh = tempfile::tempdir().unwrap();
        assert!(!evaluate_index_health(fresh.path(), Timestamp::now()).check_overdue);
    }

    #[test]
    fn queue_age_counts_search_work_only() {
        let journal = checked_journal(HOUR, None);
        let root = journal.path().join("indexer/todo");
        let write_entry = |key: &str, kind: &str, enqueued_ms: u64, attempts: u32| {
            let entry = solstone_core_indexer_store::todo::Entry {
                key: key.to_owned(),
                kind: kind.to_owned(),
                enqueued_ms,
                attempts,
                not_before_ms: u64::MAX,
            };
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(
                root.join(entry.filename()),
                serde_json::to_vec(&entry).unwrap(),
            )
            .unwrap();
        };
        let now = solstone_core_indexer_store::todo::now_ms();
        // A connections refresh queued a day ago, and a token that has failed
        // three times, are not lag.
        write_entry("@edges", "edges", now - 24 * HOUR as u64, 0);
        write_entry("@reclassify", "reclassify", now - 24 * HOUR as u64, 3);
        assert_eq!(
            evaluate_index_health(journal.path(), Timestamp::now()).oldest_queued_age_ms,
            None
        );
        write_entry("imports/fixture/summary.md", "path", now - 600_000, 0);
        let age = evaluate_index_health(journal.path(), Timestamp::now())
            .oldest_queued_age_ms
            .unwrap();
        assert!((600_000..3_600_000).contains(&age), "{age}");
    }

    #[test]
    fn queued_work_that_keeps_failing_reads_failing() {
        let journal = checked_journal(HOUR, None);
        let root = journal.path().join("indexer/todo");
        let write_entry = |key: &str, kind: &str, attempts: u32| {
            let entry = solstone_core_indexer_store::todo::Entry {
                key: key.to_owned(),
                kind: kind.to_owned(),
                enqueued_ms: solstone_core_indexer_store::todo::now_ms(),
                attempts,
                not_before_ms: u64::MAX,
            };
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(
                root.join(entry.filename()),
                serde_json::to_vec(&entry).unwrap(),
            )
            .unwrap();
        };
        // A connections refresh, and a token that has failed only twice, do not.
        write_entry("@edges", "edges", 3);
        write_entry("@scan-full", "scan-full", 2);
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_ne!(health.failure, Some(IndexFailure::FailedWork));
        assert_ne!(health.state, IndexHealthState::Failing);
        write_entry("@scan-full", "scan-full", 3);
        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.failure, Some(IndexFailure::FailedWork));
        assert_eq!(health.state, IndexHealthState::Failing);
        assert_eq!(
            health.text,
            "some journal updates couldn't be added to search."
        );
    }

    fn status() -> IndexStatus {
        IndexStatus {
            database: IndexDatabase::Present,
            stamp: Some(IndexStamp::default()),
            build: Some(IndexBuildLifecycle::Complete),
            last_scan: None,
            classification: ClassificationProgress::Complete,
            memberships_missing: false,
            path_lookup_ready: true,
            discovered: 10,
            indexed: 10,
            current: 10,
            stale: BTreeSet::new(),
            missing: BTreeSet::new(),
            orphaned: BTreeSet::new(),
            retained: BTreeSet::new(),
            failed: BTreeSet::new(),
            unattributed_failures: 0,
            stamp_error: None,
            ineligible_rows: 0,
            unreadable: BTreeSet::new(),
            ineligible: 0,
        }
    }

    fn observations(failed: &[&str]) -> IndexingObservations {
        IndexingObservations {
            outcomes: failed
                .iter()
                .map(|path| IndexingAttemptObservation {
                    path: (*path).to_owned(),
                    identity: (*path).to_owned(),
                    outcome: "failed".to_owned(),
                    ts: 0,
                    warnings: Vec::new(),
                    cause: None,
                })
                .collect(),
            diagnostics: IndexingDiagnostics {
                think_days: Vec::new(),
                window_start_ms: 0,
                window_end_ms: 0,
                partial: false,
                lines: Vec::new(),
            },
        }
    }

    fn set(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn a_failed_update_counts_only_while_its_file_is_still_behind() {
        let mut behind = status();
        behind.stale = set(&["20261005/a.md"]);
        behind.current = 9;

        // A failure the next scan repaired, or for a file now gone, is history.
        let repaired = index_health_from(&status(), &observations(&["20261005/a.md"]), ENGLISH);
        assert_eq!((repaired.state, repaired.failed), (IndexHealthState::Ok, 0));
        assert_eq!(repaired.text, "search is up to date with your journal.");

        let open = index_health_from(&behind, &observations(&["20261005/a.md"]), ENGLISH);
        assert_eq!(open.state, IndexHealthState::Failing);
        assert_eq!(open.failure, Some(IndexFailure::FailedFiles));
        assert_eq!(open.failed, 1);
        assert_eq!(
            open.text,
            "some journal updates couldn't be added to search."
        );
    }

    #[test]
    fn each_state_has_one_rule() {
        let mut pending = status();
        pending.missing = set(&["20261005/new.md"]);
        pending.orphaned = set(&["20261004/old.md"]);
        let behind = index_health_from(&pending, &observations(&[]), ENGLISH);
        assert_eq!(behind.state, IndexHealthState::Behind);
        assert_eq!(
            behind.text,
            "search is catching up with 2 changes in your journal."
        );

        let mut empty = status();
        empty.database = IndexDatabase::Absent;
        empty.stamp = None;
        empty.current = 0;
        empty.indexed = 0;
        empty.missing = set(&["20261005/a.md"]);
        assert_eq!(
            index_health_from(&empty, &observations(&[]), ENGLISH).state,
            IndexHealthState::Building
        );

        // A rebuild flag that never cleared does not make ordinary changes "building".
        let mut stuck_flag = pending.clone();
        stuck_flag.build = Some(IndexBuildLifecycle::Building);
        assert_eq!(
            index_health_from(&stuck_flag, &observations(&[]), ENGLISH).state,
            IndexHealthState::Behind
        );

        let mut newer = status();
        newer.stamp = Some(IndexStamp {
            user_version: 2,
            ..IndexStamp::default()
        });
        let refused = index_health_from(&newer, &observations(&[]), ENGLISH);
        assert_eq!(refused.failure, Some(IndexFailure::NewerGeneration));
        assert_eq!(
            refused.text,
            "a newer version of solstone last updated search, so this version won't add new changes to it."
        );

        // Rows for a removed day that only a full rescan removes: behind, with
        // a line that promises no catching up.
        let mut kept = status();
        kept.retained = set(&["20261001/talents/gone.md"]);
        let retained = index_health_from(&kept, &observations(&[]), ENGLISH);
        assert_eq!(retained.state, IndexHealthState::Behind);
        assert_eq!(
            retained.text,
            "search still shows 1 entry that is no longer in your journal."
        );

        // A file the last scan could not index, and a scan that stopped.
        let mut scan_failed = status();
        scan_failed.failed = set(&["20261005/bad.md"]);
        let failed = index_health_from(&scan_failed, &observations(&["20261005/bad.md"]), ENGLISH);
        assert_eq!(
            (failed.failure, failed.failed),
            (Some(IndexFailure::FailedFiles), 1)
        );
        let mut stopped = status();
        stopped.last_scan = Some(solstone_core_indexer_store::generation::ScanReceipt {
            error: Some("disk full".to_owned()),
            ..Default::default()
        });
        assert_eq!(
            index_health_from(&stopped, &observations(&[]), ENGLISH).failure,
            Some(IndexFailure::ScanFailed)
        );

        let mut hard_stop = status();
        hard_stop.memberships_missing = true;
        assert_eq!(
            index_health_from(&hard_stop, &observations(&[]), ENGLISH).failure,
            Some(IndexFailure::MembershipsMissing)
        );

        let mut guarded = status();
        guarded.retained = set(&["20261001/talents/gone.md"]);
        guarded.last_scan = Some(solstone_core_indexer_store::generation::ScanReceipt {
            retained_prune_guarded: true,
            gone_days: 3,
            indexed_days: 8,
            ..Default::default()
        });
        let guarded_health = index_health_from(&guarded, &observations(&[]), ENGLISH);
        assert!(guarded_health.retained_prune_guarded);
        assert_eq!(guarded_health.gone_days, 3);
        assert_eq!(guarded_health.indexed_days, 8);
    }

    #[test]
    fn failed_edges_surfaces_additively_without_failing_search_state() {
        let journal = tempfile::tempdir().unwrap();
        let source = journal.path().join("imports/fixture/summary.md");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, "kestrel").unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();

        solstone_core_indexer_store::todo::enqueue_token(
            journal.path(),
            solstone_core_indexer_store::todo::Token::Edges,
        )
        .unwrap();
        let path = std::fs::read_dir(journal.path().join("indexer/todo"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| std::fs::read_to_string(path).is_ok_and(|t| t.contains("@edges")))
            .unwrap();
        let mut entry: solstone_core_indexer_store::todo::Entry =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        entry.attempts = 4;
        entry.not_before_ms = u64::MAX;
        std::fs::write(&path, serde_json::to_vec(&entry).unwrap()).unwrap();

        let health = evaluate_index_health(journal.path(), Timestamp::now());
        assert_eq!(health.state, IndexHealthState::Ok);
        assert_eq!(health.failure, None);
        assert!(health.edges_failed);
        assert_eq!(health.edges_failed_attempts, 4);
    }

    #[test]
    fn status_is_keepable_requires_entries_and_readable_database() {
        let journal = tempfile::tempdir().unwrap();
        let base = inspect_index(journal.path()).unwrap();

        assert!(!status_is_keepable(&base));

        let mut below = base.clone();
        below.discovered = 63;
        below.indexed = 63;
        assert!(!status_is_keepable(&below));

        let mut discovered_floor = base.clone();
        discovered_floor.discovered = 64;
        assert!(status_is_keepable(&discovered_floor));

        let mut indexed_floor = base.clone();
        indexed_floor.indexed = 64;
        assert!(status_is_keepable(&indexed_floor));

        let mut unreadable = discovered_floor;
        unreadable.database = IndexDatabase::Unreadable("corrupt".to_owned());
        assert!(!status_is_keepable(&unreadable));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_slow_small_journal_measurement_is_never_kept_while_a_large_one_is() {
        use std::time::{Duration, Instant};

        use crate::kept_reading::{EXPENSIVE_READING, REUSE_FOR};

        let slow_sleep = EXPENSIVE_READING + Duration::from_millis(50);

        // Negative: a slow measurement on an empty journal is never kept, so a
        // corrupt database written into the same directory surfaces Failing
        // immediately through the cached public entry point.
        let empty = tempfile::tempdir().unwrap();
        let started = Instant::now();
        let _ = recent_status(empty.path(), Reader::Page, None, move |journal| {
            std::thread::sleep(slow_sleep);
            inspect_index(journal)
        })
        .unwrap();
        assert!(
            started.elapsed() >= EXPENSIVE_READING,
            "negative test must actually cross EXPENSIVE_READING"
        );
        assert!(MEASUREMENTS.kept(empty.path()).is_none());

        std::fs::create_dir_all(empty.path().join("indexer")).unwrap();
        std::fs::write(empty.path().join("indexer/journal.sqlite"), b"corrupt").unwrap();
        let empty_obs = IndexingObservations {
            outcomes: Vec::new(),
            diagnostics: crate::indexing_observation::IndexingDiagnostics {
                think_days: Vec::new(),
                window_start_ms: 0,
                window_end_ms: 0,
                partial: false,
                lines: Vec::new(),
            },
        };
        let health = evaluate_index_health_recent(empty.path(), &empty_obs);
        assert_eq!(health.state, IndexHealthState::Failing);
        assert!(MEASUREMENTS.kept(empty.path()).is_none());

        // Positive real-reader twin (64 indexable files): slow measurement IS kept.
        let large = tempfile::tempdir().unwrap();
        let talents_dir = large.path().join("chronicle/20261005/talents");
        std::fs::create_dir_all(&talents_dir).unwrap();
        for idx in 0..64 {
            std::fs::write(talents_dir.join(format!("note_{idx:02}.md")), "# Note\n").unwrap();
        }
        let started = Instant::now();
        let measured = recent_status(large.path(), Reader::Page, None, move |journal| {
            std::thread::sleep(slow_sleep);
            inspect_index(journal)
        })
        .unwrap()
        .unwrap();
        assert!(started.elapsed() >= EXPENSIVE_READING);
        assert!(
            measured.status.discovered >= 64,
            "fixture must exercise the real entry floor, got {}",
            measured.status.discovered
        );
        assert!(MEASUREMENTS.kept(large.path()).is_some());

        // Drop on shrink: a slow tiny refresh clears a previously kept measurement.
        let shrunk = tempfile::tempdir().unwrap();
        let mut status = inspect_index(shrunk.path()).unwrap();
        status.discovered = 70;
        let kept = Measured {
            started: Instant::now(),
            finished: Instant::now(),
            status,
            change_waited: false,
        };
        MEASUREMENTS.keep(shrunk.path(), kept, REUSE_FOR * 4);
        let crossed_threshold = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let crossed_in_refresh = Arc::clone(&crossed_threshold);
        let served = recent_status(shrunk.path(), Reader::Page, None, move |journal| {
            let t0 = Instant::now();
            std::thread::sleep(slow_sleep);
            crossed_in_refresh.store(
                t0.elapsed() >= EXPENSIVE_READING,
                std::sync::atomic::Ordering::Release,
            );
            let mut status = inspect_index(journal)?;
            status.discovered = 1;
            Ok(status)
        })
        .unwrap()
        .unwrap();
        assert_eq!(served.status.discovered, 70);
        let waiting = Instant::now();
        while MEASUREMENTS.kept(shrunk.path()).is_some() {
            assert!(
                waiting.elapsed() < Duration::from_secs(30),
                "the slow tiny refresh drops the kept measurement"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            crossed_threshold.load(std::sync::atomic::Ordering::Acquire),
            "refresh must have crossed EXPENSIVE_READING"
        );
    }
}

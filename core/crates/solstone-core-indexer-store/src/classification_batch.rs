// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Batch execution, status inspection, and drain loop for chunk classifications.

use std::path::Path;
#[cfg(feature = "test-hooks")]
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde_json::json;

use crate::StoreError;
use crate::chunk_sources::{
    CHUNK_SOURCES_LOOKUP_PATHS, CHUNK_SOURCES_LOOKUP_STREAM, chunk_path_lookup_ready,
    require_chunk_path_lookup,
};
use crate::classification::{FacetDeclarationSet, classify_source};
use crate::db::{
    CREATE_CHUNK_CLASSIFICATION, CREATE_CHUNK_CLASSIFICATION_BACKFILL,
    CREATE_CHUNK_CLASSIFICATION_FACETS, CREATE_CHUNK_CLASSIFICATION_FACETS_INDEX,
    ChunkClassificationBackfill, db_path, replace_chunk_classification, sqlite_table_exists,
    write_chunk_classification_backfill,
};
use crate::writer_admission::{IndexAdmission, check_test_seam};

/// Paths classified per batch, for explicit batches, drains and ordinary rescans.
pub const CHUNK_CLASSIFICATION_BACKFILL_STEP: i64 = 128;

/// How much of the status a batch counts. The `missing` count is a distinct-path
/// join over the whole source table and dominates a batch, so batches whose
/// status is not returned to a caller skip it unless it decides the outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Counts {
    /// Every field of the status is real. Used when the status is returned.
    Full,
    /// `missing` and `unclassified` are real only when the batch completes the
    /// backfill or stalls (the only outcomes that consult them); otherwise they
    /// are zero and the status must not be returned to an owner.
    Terminal,
}

#[cfg(feature = "test-hooks")]
static HELD_ONCE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassificationInitialization {
    Absent,
    Unready,
    Incomplete,
    Ready,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassificationStatus {
    pub initialization: ClassificationInitialization,
    pub cursor: String,
    pub completed: bool,
    pub stalled: bool,
    pub stalled_path: Option<String>,
    pub processed: usize,
    pub remaining: usize,
    pub missing: usize,
    pub unclassified: usize,
    pub coverage_mismatch: bool,
    pub repair: Option<String>,
    pub(crate) committed: bool,
    pub(crate) stalled_error: Option<String>,
}

impl ClassificationStatus {
    #[must_use]
    pub fn to_json_value(&self) -> serde_json::Value {
        let initialization = match self.initialization {
            ClassificationInitialization::Absent => "absent",
            ClassificationInitialization::Unready => "unready",
            ClassificationInitialization::Incomplete => "incomplete",
            ClassificationInitialization::Ready => "ready",
        };
        let counts_known = !matches!(
            self.initialization,
            ClassificationInitialization::Absent | ClassificationInitialization::Unready
        );
        json!({
            "initialization": initialization,
            "cursor": self.cursor,
            "completed": self.completed,
            "stalled": self.stalled,
            "stalled_path": self.stalled_path,
            "processed": self.processed,
            "remaining": counts_known.then_some(self.remaining),
            "missing": counts_known.then_some(self.missing),
            "unclassified": counts_known.then_some(self.unclassified),
            "coverage_mismatch": self.coverage_mismatch,
            "repair": self.repair,
        })
    }

    #[must_use]
    pub fn format_human(&self) -> String {
        self.format_human_in(solstone_core_cli_copy::ENGLISH)
    }

    #[must_use]
    pub fn format_human_in(&self, locale: &str) -> String {
        match self.initialization {
            ClassificationInitialization::Absent => format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.journal.indexer.classification.absent",
                    &[]
                )
            ),
            ClassificationInitialization::Unready => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.unready",
                    [("cursor", &(self.cursor))]
                )
            ),
            ClassificationInitialization::Incomplete => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.incomplete",
                    [
                        ("cursor", &(self.cursor)),
                        (
                            "repair",
                            &(self
                                .repair
                                .as_deref()
                                .unwrap_or("solstone-core indexer classifications --apply"))
                        )
                    ]
                )
            ),
            ClassificationInitialization::Ready if self.stalled => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.stalled",
                    [
                        (
                            "path",
                            &(self.stalled_path.as_deref().unwrap_or(&self.cursor))
                        ),
                        ("processed", &(self.processed)),
                        ("remaining", &(self.remaining)),
                        ("missing", &(self.missing)),
                        ("unclassified", &(self.unclassified))
                    ]
                )
            ),
            ClassificationInitialization::Ready if self.coverage_mismatch => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.mismatch",
                    [
                        ("cursor", &(self.cursor)),
                        ("processed", &(self.processed)),
                        ("remaining", &(self.remaining)),
                        ("missing", &(self.missing)),
                        ("unclassified", &(self.unclassified))
                    ]
                )
            ),
            ClassificationInitialization::Ready if self.completed => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.complete",
                    [
                        ("processed", &(self.processed)),
                        ("unclassified", &(self.unclassified))
                    ]
                )
            ),
            ClassificationInitialization::Ready => format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.indexer.classification.progress",
                    [
                        ("cursor", &(self.cursor)),
                        ("processed", &(self.processed)),
                        ("remaining", &(self.remaining)),
                        ("missing", &(self.missing)),
                        ("unclassified", &(self.unclassified))
                    ]
                )
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ResumeCount {
    Preserve,
    Set(i64),
}

#[cfg(all(test, feature = "full-tests"))]
#[derive(Default)]
struct TestSeamSlot {
    target_journal: Option<std::path::PathBuf>,
    sql_before_commit: bool,
    hold_before_commit: Option<std::sync::Arc<TestHoldSync>>,
}

#[cfg(all(test, feature = "full-tests"))]
struct TestHoldSync {
    recorded: std::sync::Mutex<Vec<Vec<String>>>,
    // A Condvar may only ever wait with one Mutex; macOS pthread condvars
    // panic on the second. Each guarded value gets its own.
    recorded_cvar: std::sync::Condvar,
    released_cvar: std::sync::Condvar,
    released_batches: std::sync::Mutex<usize>,
}

#[cfg(all(test, feature = "full-tests"))]
static TEST_SEAM: std::sync::Mutex<TestSeamSlot> = std::sync::Mutex::new(TestSeamSlot {
    target_journal: None,
    sql_before_commit: false,
    hold_before_commit: None,
});

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct TestSeamGuard {
    _owner: std::sync::MutexGuard<'static, ()>,
}

#[cfg(all(test, feature = "full-tests"))]
static TEST_SEAM_OWNER: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(all(test, feature = "full-tests"))]
impl Drop for TestSeamGuard {
    fn drop(&mut self) {
        let mut seam = TEST_SEAM.lock().expect("lock test seam on drop");
        seam.target_journal = None;
        seam.sql_before_commit = false;
        if let Some(hold) = seam.hold_before_commit.take() {
            *hold
                .released_batches
                .lock()
                .expect("release abandoned hold") = usize::MAX;
            hold.released_cvar.notify_all();
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn arm_sql_before_commit(journal: &Path) -> TestSeamGuard {
    let owner = TEST_SEAM_OWNER.lock().expect("own test seam");
    let mut seam = TEST_SEAM.lock().expect("lock test seam");
    seam.target_journal = Some(journal.to_path_buf());
    seam.sql_before_commit = true;
    seam.hold_before_commit = None;
    TestSeamGuard { _owner: owner }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct HoldController {
    sync: std::sync::Arc<TestHoldSync>,
    _guard: TestSeamGuard,
}

#[cfg(all(test, feature = "full-tests"))]
impl HoldController {
    pub fn wait_for_recorded_window(&self, batch_index: usize) -> Vec<String> {
        let rec = self.sync.recorded.lock().expect("lock recorded");
        let (rec, timeout) = self
            .sync
            .recorded_cvar
            .wait_timeout_while(rec, std::time::Duration::from_secs(10), |rec| {
                rec.len() <= batch_index
            })
            .expect("wait recorded window");
        assert!(!timeout.timed_out(), "batch did not reach recorded window");
        rec[batch_index].clone()
    }

    pub fn release_next(&self) {
        let mut rel = self
            .sync
            .released_batches
            .lock()
            .expect("lock released_batches");
        *rel += 1;
        self.sync.released_cvar.notify_all();
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn arm_hold_before_commit(journal: &Path) -> HoldController {
    let owner = TEST_SEAM_OWNER.lock().expect("own test seam");
    let sync = std::sync::Arc::new(TestHoldSync {
        recorded: std::sync::Mutex::new(Vec::new()),
        recorded_cvar: std::sync::Condvar::new(),
        released_cvar: std::sync::Condvar::new(),
        released_batches: std::sync::Mutex::new(0),
    });
    let mut seam = TEST_SEAM.lock().expect("lock test seam");
    seam.target_journal = Some(journal.to_path_buf());
    seam.sql_before_commit = false;
    seam.hold_before_commit = Some(sync.clone());
    HoldController {
        sync,
        _guard: TestSeamGuard { _owner: owner },
    }
}

// Remaining and missing count distinct, nonempty maintained source paths.
// Missing includes gaps at or before the saved cursor.
fn count_remaining(conn: &Connection, cursor: &str) -> Result<usize, StoreError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT path) FROM chunk_sources WHERE path IS NOT NULL AND path != '' AND path > ?",
        [cursor],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static MISSING_COUNT_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn count_missing_internal(
    conn: &Connection,
    has_classification_table: bool,
) -> Result<usize, StoreError> {
    #[cfg(all(test, feature = "full-tests"))]
    MISSING_COUNT_RUNS.with(|runs| runs.set(runs.get() + 1));
    if has_classification_table {
        let count: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT s.path) FROM chunk_sources s LEFT JOIN chunk_classification cc ON cc.path = s.path WHERE s.path IS NOT NULL AND s.path != '' AND cc.path IS NULL",
            [],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    } else {
        let count: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT path) FROM chunk_sources WHERE path IS NOT NULL AND path != ''",
            [],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }
}

// Unclassified counts all persisted classification rows, including rows without
// a current source; it is a classification outcome, not a coverage certificate.
fn count_unclassified(conn: &Connection) -> Result<usize, StoreError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM chunk_classification WHERE unclassified = 1",
        [],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}

pub fn inspect_classifications(journal: &Path) -> Result<ClassificationStatus, StoreError> {
    let path = db_path(journal);
    if !path.is_file() {
        return Ok(ClassificationStatus {
            initialization: ClassificationInitialization::Absent,
            cursor: String::new(),
            completed: false,
            stalled: false,
            stalled_path: None,
            processed: 0,
            remaining: 0,
            missing: 0,
            unclassified: 0,
            coverage_mismatch: false,
            repair: None,
            committed: false,
            stalled_error: None,
        });
    }

    let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;

    let has_classification_table = sqlite_table_exists(&conn, "chunk_classification")?;
    let memberships_missing = crate::db::classification_facets_missing(&conn)?;
    let has_backfill_table = sqlite_table_exists(&conn, "chunk_classification_backfill")?;
    let backfill = if has_backfill_table {
        conn.query_row(
            "SELECT cursor, completed, stalled, stalled_path, resume_count FROM chunk_classification_backfill WHERE id=1",
            [],
            |row| {
                Ok(ChunkClassificationBackfill {
                    cursor: row.get(0)?,
                    completed: row.get::<_, i64>(1)? != 0,
                    stalled: row.get::<_, i64>(2)? != 0,
                    stalled_path: row.get(3)?,
                    resume_count: row.get(4)?,
                })
            },
        ).optional()?
    } else {
        None
    };

    if !chunk_path_lookup_ready(&conn)? {
        return Ok(ClassificationStatus {
            initialization: ClassificationInitialization::Unready,
            cursor: backfill
                .as_ref()
                .map(|b| b.cursor.clone())
                .unwrap_or_default(),
            completed: backfill.as_ref().is_some_and(|b| b.completed),
            stalled: backfill.as_ref().is_some_and(|b| b.stalled),
            stalled_path: backfill.as_ref().and_then(|b| b.stalled_path.clone()),
            processed: 0,
            remaining: 0,
            missing: 0,
            unclassified: 0,
            coverage_mismatch: false,
            repair: Some("indexer path-lookup --apply".to_string()),
            committed: false,
            stalled_error: None,
        });
    }

    if memberships_missing || (backfill.is_some() && !has_classification_table) {
        let cursor = backfill
            .as_ref()
            .map(|b| b.cursor.clone())
            .unwrap_or_default();
        let stalled = backfill.as_ref().is_some_and(|b| b.stalled);
        let stalled_path = backfill.as_ref().and_then(|b| b.stalled_path.clone());
        let completed = backfill.as_ref().is_some_and(|b| b.completed);
        let remaining = count_remaining(&conn, &cursor)?;
        let missing = count_missing_internal(&conn, has_classification_table)?;
        let unclassified = if has_classification_table {
            count_unclassified(&conn)?
        } else {
            0
        };
        let coverage_mismatch =
            memberships_missing || ((completed || remaining == 0) && missing > 0);
        return Ok(ClassificationStatus {
            initialization: ClassificationInitialization::Incomplete,
            cursor,
            completed,
            stalled,
            stalled_path,
            processed: 0,
            remaining,
            missing,
            unclassified,
            coverage_mismatch,
            repair: Some("solstone-core indexer classifications --apply".to_owned()),
            committed: false,
            stalled_error: None,
        });
    }

    let cursor = backfill
        .as_ref()
        .map(|b| b.cursor.clone())
        .unwrap_or_default();
    let completed = backfill.as_ref().is_some_and(|b| b.completed);
    let stalled = backfill.as_ref().is_some_and(|b| b.stalled);
    let stalled_path = backfill.as_ref().and_then(|b| b.stalled_path.clone());
    let remaining = count_remaining(&conn, &cursor)?;
    let missing = count_missing_internal(&conn, has_classification_table)?;
    let unclassified = if has_classification_table {
        count_unclassified(&conn)?
    } else {
        0
    };
    let coverage_mismatch = (completed || remaining == 0) && missing > 0;

    Ok(ClassificationStatus {
        initialization: ClassificationInitialization::Ready,
        cursor,
        completed,
        stalled,
        stalled_path,
        processed: 0,
        remaining,
        missing,
        unclassified,
        coverage_mismatch,
        repair: None,
        committed: false,
        stalled_error: None,
    })
}

fn commit_classification(
    tx: rusqlite::Transaction<'_>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    if let Err(cause) = checkpoint() {
        drop(tx);
        return Err(StoreError::WriterAdmission {
            operation: "scan-journal",
            cause,
        });
    }
    tx.commit()?;
    Ok(())
}

pub(crate) fn classify_one_batch(
    conn: &mut Connection,
    journal: &Path,
    resume: ResumeCount,
    counts: Counts,
) -> Result<ClassificationStatus, StoreError> {
    classify_one_batch_checked(conn, journal, resume, counts, &|| Ok(()))
}

pub(crate) fn classify_one_batch_checked(
    conn: &mut Connection,
    journal: &Path,
    resume: ResumeCount,
    counts: Counts,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<ClassificationStatus, StoreError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    require_chunk_path_lookup(&tx)?;
    crate::db::repair_missing_classification_facets(&tx)?;

    let has_classification = sqlite_table_exists(&tx, "chunk_classification")?;
    let has_facets = sqlite_table_exists(&tx, "chunk_classification_facets")?;
    let has_backfill = sqlite_table_exists(&tx, "chunk_classification_backfill")?;
    let schema_needed = !has_classification || !has_facets || !has_backfill;

    if schema_needed {
        tx.execute(CREATE_CHUNK_CLASSIFICATION, [])?;
        tx.execute(CREATE_CHUNK_CLASSIFICATION_FACETS, [])?;
        tx.execute(CREATE_CHUNK_CLASSIFICATION_FACETS_INDEX, [])?;
        tx.execute(CREATE_CHUNK_CLASSIFICATION_BACKFILL, [])?;
    }

    let existing: Option<ChunkClassificationBackfill> = tx
        .query_row(
            "SELECT cursor, completed, stalled, stalled_path, resume_count FROM chunk_classification_backfill WHERE id=1",
            [],
            |row| {
                Ok(ChunkClassificationBackfill {
                    cursor: row.get(0)?,
                    completed: row.get::<_, i64>(1)? != 0,
                    stalled: row.get::<_, i64>(2)? != 0,
                    stalled_path: row.get(3)?,
                    resume_count: row.get(4)?,
                })
            },
        )
        .optional()?;

    let mut state = existing.clone().unwrap_or(ChunkClassificationBackfill {
        cursor: String::new(),
        completed: false,
        stalled: false,
        stalled_path: None,
        resume_count: 0,
    });

    match resume {
        ResumeCount::Preserve => {}
        ResumeCount::Set(n) => {
            state.resume_count = n;
        }
    }

    if state.completed {
        let healed = crate::reconcile::heal_missing_facet_owned_memberships_in_tx(&tx, journal)?;
        let remaining = count_remaining(&tx, &state.cursor)?;
        let missing = count_missing_internal(&tx, true)?;
        let unclassified = count_unclassified(&tx)?;
        let coverage_mismatch = missing > 0;
        let committed = if schema_needed || healed > 0 {
            commit_classification(tx, checkpoint)?;
            true
        } else {
            let _ = tx.rollback();
            false
        };
        return Ok(ClassificationStatus {
            initialization: ClassificationInitialization::Ready,
            cursor: state.cursor,
            completed: true,
            stalled: state.stalled,
            stalled_path: state.stalled_path,
            processed: healed,
            remaining,
            missing,
            unclassified,
            coverage_mismatch,
            repair: None,
            committed,
            stalled_error: None,
        });
    }

    let declarations = match FacetDeclarationSet::from_journal(journal) {
        Ok(declarations) => declarations,
        Err(error) => {
            let error_str = error.to_string();
            state.stalled = true;
            state.stalled_path = Some(state.cursor.clone());
            write_chunk_classification_backfill(&tx, &state)?;
            commit_classification(tx, checkpoint)?;
            let remaining = count_remaining(conn, &state.cursor)?;
            let missing = count_missing_internal(conn, true)?;
            let unclassified = count_unclassified(conn)?;
            return Ok(ClassificationStatus {
                initialization: ClassificationInitialization::Ready,
                cursor: state.cursor,
                completed: false,
                stalled: true,
                stalled_path: state.stalled_path,
                processed: 0,
                remaining,
                missing,
                unclassified,
                coverage_mismatch: false,
                repair: None,
                committed: true,
                stalled_error: Some(error_str),
            });
        }
    };

    let paths = {
        let mut statement = tx.prepare(CHUNK_SOURCES_LOOKUP_PATHS)?;
        statement
            .query_map(
                [
                    &state.cursor,
                    &CHUNK_CLASSIFICATION_BACKFILL_STEP.to_string(),
                ],
                |row| row.get::<_, String>(0),
            )?
            .collect::<Result<Vec<_>, _>>()?
    };

    #[cfg(all(test, feature = "full-tests"))]
    {
        let hold_opt = {
            let seam = TEST_SEAM.lock().expect("lock test seam");
            if seam.target_journal.as_deref() == Some(journal) {
                seam.hold_before_commit.clone()
            } else {
                None
            }
        };
        if let Some(hold) = hold_opt {
            let batch_index = {
                let mut rec = hold.recorded.lock().expect("lock recorded");
                let idx = rec.len();
                rec.push(paths.clone());
                hold.recorded_cvar.notify_all();
                idx
            };
            let rel = hold.released_batches.lock().expect("lock released_batches");
            let (_released, timeout) = hold
                .released_cvar
                .wait_timeout_while(rel, std::time::Duration::from_secs(10), |rel| {
                    *rel <= batch_index
                })
                .expect("wait release");
            assert!(!timeout.timed_out(), "batch hold was not released");
        }
    }

    let mut processed = 0;
    for path in &paths {
        let stream: Option<String> =
            tx.query_row(CHUNK_SOURCES_LOOKUP_STREAM, [path], |row| row.get(0))?;
        let classification = classify_source(journal, path, stream.as_deref(), &declarations);
        replace_chunk_classification(&tx, &classification)?;
        state.cursor = path.clone();
        state.stalled = false;
        state.stalled_path = None;
        processed += 1;
    }

    let remaining = count_remaining(&tx, &state.cursor)?;
    if remaining == 0 {
        state.completed = true;
        state.stalled = false;
        state.stalled_path = None;
    }

    write_chunk_classification_backfill(&tx, &state)?;
    let (missing, unclassified) = if counts == Counts::Full || state.completed {
        (count_missing_internal(&tx, true)?, count_unclassified(&tx)?)
    } else {
        (0, 0)
    };
    let coverage_mismatch = state.completed && missing > 0;

    #[cfg(all(test, feature = "full-tests"))]
    {
        let seam = TEST_SEAM.lock().expect("lock test seam");
        if seam.sql_before_commit && seam.target_journal.as_deref() == Some(journal) {
            tx.execute(
                "INSERT INTO non_existent_table_for_test_fault VALUES(1)",
                [],
            )?;
        }
    }

    commit_classification(tx, checkpoint)?;

    Ok(ClassificationStatus {
        initialization: ClassificationInitialization::Ready,
        cursor: state.cursor,
        completed: state.completed,
        stalled: state.stalled,
        stalled_path: state.stalled_path,
        processed,
        remaining,
        missing,
        unclassified,
        coverage_mismatch,
        repair: None,
        committed: true,
        stalled_error: None,
    })
}

pub fn apply_classification_batch(journal: &Path) -> Result<ClassificationStatus, StoreError> {
    apply_batch(journal, Counts::Full)
}

fn apply_batch(journal: &Path, counts: Counts) -> Result<ClassificationStatus, StoreError> {
    let admission = IndexAdmission::acquire(journal, "classification-batch")?;
    check_test_seam("before-cursor");
    let path = db_path(journal);
    if !path.is_file() {
        return Err(StoreError::MissingFile(path));
    }

    let ro_conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if !chunk_path_lookup_ready(&ro_conn)? {
        return Err(StoreError::PathLookupRequired { cause: None });
    }
    drop(ro_conn);

    let mut conn = Connection::open(&path)?;
    conn.execute_batch(
        "PRAGMA busy_timeout=5000; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;",
    )?;

    let status = classify_one_batch(&mut conn, journal, ResumeCount::Preserve, counts)?;
    drop(conn);
    drop(admission);

    check_test_seam("after-classification-release");

    if status.committed {
        log::info!(
            "classification batch processed={} remaining={} completed={} stalled={} coverage_mismatch={}",
            status.processed,
            status.remaining,
            status.completed,
            status.stalled,
            status.coverage_mismatch
        );

        if let Some(cause) = &status.stalled_error {
            log::warn!("classification batch stalled at {}: {cause}", status.cursor);
        }
        #[cfg(feature = "test-hooks")]
        test_pause_after_committed_batch();
    }

    Ok(status)
}

// Process fixtures observe a committed batch before allowing the next one.
// This control is absent from default production builds.
#[cfg(feature = "test-hooks")]
fn test_pause_after_committed_batch() {
    let Some(release) = std::env::var_os("SOLSTONE_TEST_CLASSIFICATION_BATCH_RELEASE") else {
        return;
    };
    if HELD_ONCE.swap(true, Ordering::SeqCst) {
        return;
    }
    let release = std::path::PathBuf::from(release);
    std::fs::write(release.with_extension("ready"), b"committed").expect("signal committed batch");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !release.is_file() {
        assert!(
            std::time::Instant::now() < deadline,
            "classification test barrier timed out"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Longer than a waiting writer's slowest lock poll, so one always gets a turn.
const FINISH_BATCH_PAUSE: std::time::Duration = std::time::Duration::from_millis(60);

/// Finish a walk that has begun and has neither finished nor stalled, taking the
/// lease per batch and pausing between them so saves keep their turn. A stalled
/// walk has a reason to read, so it is left to its repair.
pub(crate) fn finish_classifications(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), StoreError> {
    let conn = Connection::open_with_flags(db_path(journal), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let unfinished = crate::db::read_chunk_classification_backfill(&conn)?
        .is_some_and(|backfill| !backfill.completed && !backfill.stalled);
    drop(conn);
    if !unfinished {
        return Ok(());
    }
    loop {
        checkpoint().map_err(|cause| StoreError::WriterAdmission {
            operation: "classification-batch",
            cause,
        })?;
        let status = apply_batch(journal, Counts::Terminal)?;
        if status.stalled || status.coverage_mismatch || status.completed {
            return Ok(());
        }
        std::thread::sleep(FINISH_BATCH_PAUSE);
    }
}

pub fn drain_classifications(journal: &Path) -> Result<ClassificationStatus, StoreError> {
    let mut total_processed = 0;
    loop {
        // Interior batches skip the whole-table counts. The loop returns only on
        // completed, stalled or coverage-mismatch, and each of those carries real
        // counts, so no placeholder status leaves this function.
        let status = apply_batch(journal, Counts::Terminal)?;
        total_processed += status.processed;
        if status.stalled || status.coverage_mismatch || status.completed {
            let mut final_status = status;
            final_status.processed = total_processed;
            return Ok(final_status);
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;

    const STEP: usize = CHUNK_CLASSIFICATION_BACKFILL_STEP as usize;
    use crate::test_support::reserve_temp_path;
    use std::fs;
    use std::path::PathBuf;

    fn temp_root(name: &str) -> PathBuf {
        reserve_temp_path(&format!("solstone-core-indexer-store-{name}"))
    }

    #[test]
    fn classification_batch_inspect_missing_database_creates_no_files() {
        let root = temp_root("inspect-missing");
        let status = inspect_classifications(&root).expect("inspect missing");
        assert_eq!(status.initialization, ClassificationInitialization::Absent);
        assert!(!root.join("indexer").exists());
        assert!(!db_path(&root).exists());
    }

    #[test]
    fn classification_batch_inspect_ready_database_is_immutable() {
        let root = temp_root("inspect-ready");
        let conn = crate::db::open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('sample', 'sample.md')",
            [],
        )
        .expect("seed");
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        let status = inspect_classifications(&root).expect("inspect ready");
        assert_eq!(status.initialization, ClassificationInitialization::Ready);
        assert_eq!(status.remaining, 1);
        assert_eq!(status.missing, 1);
        assert!(!status.completed);
        assert_eq!(status.repair, None);

        let inspect_conn =
            Connection::open_with_flags(db_path(&root), OpenFlags::SQLITE_OPEN_READ_ONLY)
                .expect("open read only");
        let backfill =
            crate::db::read_chunk_classification_backfill(&inspect_conn).expect("read backfill");
        assert!(backfill.is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_unready_inspection_preserves_saved_progress() {
        let root = temp_root("inspect-unready-cursor");
        let conn = crate::db::open_index(&root).expect("open index");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('sample', 'sample.md')",
            [],
        )
        .unwrap();
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).unwrap();
        let completed = apply_classification_batch(&root).unwrap();
        let conn = Connection::open(db_path(&root)).unwrap();
        conn.execute("DELETE FROM chunk_source_readiness", [])
            .unwrap();
        drop(conn);
        let before = fs::read(db_path(&root)).unwrap();
        let status = inspect_classifications(&root).unwrap();
        assert_eq!(status.initialization, ClassificationInitialization::Unready);
        assert_eq!(status.cursor, completed.cursor);
        assert!(status.completed);
        let json = status.to_json_value();
        assert!(json["remaining"].is_null());
        assert!(json["missing"].is_null());
        assert!(json["unclassified"].is_null());
        assert_eq!(fs::read(db_path(&root)).unwrap(), before);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_saved_cursor_with_dropped_classification_table() {
        let root = temp_root("incomplete-sidecar");
        let conn = crate::db::open_index(&root).expect("open");
        for i in 0..STEP + 18 {
            conn.execute(
                "INSERT INTO chunks(content, path) VALUES ('text', ?1)",
                [format!("doc-{i:03}.md")],
            )
            .expect("seed");
        }
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // Run one batch (one step) to advance cursor to the last path of the first batch.
        let status1 = apply_classification_batch(&root).expect("apply batch 1");
        assert_eq!(status1.processed, STEP);
        assert_eq!(status1.cursor, format!("doc-{:03}.md", STEP - 1));
        let saved_cursor = status1.cursor.clone();

        // Drop chunk_classification table directly to create incomplete sidecar.
        let raw_conn = Connection::open(db_path(&root)).expect("open raw");
        raw_conn
            .execute("DROP TABLE chunk_classification", [])
            .expect("drop table");
        drop(raw_conn);

        // Inspect reports Incomplete.
        let inspect_status = inspect_classifications(&root).expect("inspect incomplete");
        assert_eq!(
            inspect_status.initialization,
            ClassificationInitialization::Incomplete
        );
        assert_eq!(inspect_status.cursor, saved_cursor);
        assert_eq!(
            inspect_status.repair,
            Some("solstone-core indexer classifications --apply".to_string())
        );

        // Apply recreates table and resumes from saved_cursor without resetting to ''.
        let apply_status = apply_classification_batch(&root).expect("apply resume");
        assert_eq!(apply_status.processed, 18);
        assert_eq!(apply_status.cursor, format!("doc-{:03}.md", STEP + 17));
        assert!(apply_status.cursor > saved_cursor);
        assert!(apply_status.completed);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_missing_facet_memberships_restarts_without_losing_search() {
        for complete in [false, true] {
            let root = temp_root("missing-facet-memberships");
            fs::create_dir_all(root.join("facets/Public/activities")).unwrap();
            fs::write(
                root.join("facets/Public/facet.json"),
                r#"{"id":"a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"}"#,
            )
            .unwrap();
            let conn = crate::db::open_index(&root).unwrap();
            for i in 0..STEP + 8 {
                let path = format!("facets/Public/activities/20260101-{i:03}.jsonl");
                fs::write(root.join(&path), "{\"title\":\"searchable fixture\"}\n").unwrap();
                conn.execute(
                    "INSERT INTO chunks(content, path) VALUES ('fixture', ?1)",
                    [&path],
                )
                .unwrap();
            }
            drop(conn);
            crate::chunk_sources::apply_path_lookup(&root).unwrap();
            let saved = if complete {
                drain_classifications(&root).unwrap()
            } else {
                apply_classification_batch(&root).unwrap()
            };
            assert_eq!(saved.completed, complete);
            let conn = Connection::open(db_path(&root)).unwrap();
            let memberships: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM chunk_classification_facets",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(memberships > 0, "fixture must have real facet memberships");
            conn.execute("DROP TABLE chunk_classification_facets", [])
                .unwrap();
            drop(conn);
            let before = fs::read(db_path(&root)).unwrap();
            let observed = inspect_classifications(&root).unwrap();
            assert_eq!(
                observed.initialization,
                ClassificationInitialization::Incomplete
            );
            assert_eq!(observed.cursor, saved.cursor);
            assert_eq!(observed.completed, saved.completed);
            assert!(observed.coverage_mismatch);
            assert_eq!(
                observed.repair.as_deref(),
                Some("solstone-core indexer classifications --apply")
            );
            assert!(
                observed
                    .format_human()
                    .contains("run 'solstone-core indexer classifications --apply'")
            );
            assert_eq!(fs::read(db_path(&root)).unwrap(), before);
            // The ordinary scan repairs a derived side table without resetting
            // searchable chunks or trusting the old completed cursor.
            let before_rows: i64 = Connection::open(db_path(&root))
                .unwrap()
                .query_row("SELECT count(*) FROM chunks", [], |r| r.get(0))
                .unwrap();
            if complete {
                let first = apply_classification_batch(&root).unwrap();
                assert_eq!(first.processed, STEP);
                assert!(!first.completed);
                assert_eq!(first.remaining, 8);
                drain_classifications(&root).unwrap();
            } else {
                crate::scan::scan_journal(&root, false).unwrap();
            }
            let after_rows: i64 = Connection::open(db_path(&root))
                .unwrap()
                .query_row("SELECT count(*) FROM chunks", [], |r| r.get(0))
                .unwrap();
            assert!(after_rows >= before_rows);
            let restored = inspect_classifications(&root).unwrap();
            assert_eq!(restored.initialization, ClassificationInitialization::Ready);
            assert!(!restored.coverage_mismatch);
            let conn =
                Connection::open_with_flags(db_path(&root), OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .unwrap();
            let repaired: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM chunk_classification_facets",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(repaired, (STEP + 8) as i64);
            drop(conn);
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn classification_batch_writes_at_most_one_step_of_paths_and_resolves_lowest_rowid_stream() {
        let root = temp_root("batch-limit-and-lowest-stream");
        let conn = crate::db::open_index(&root).expect("open");
        // Insert one step plus eight chunks
        for i in 0..STEP + 8 {
            conn.execute(
                "INSERT INTO chunks(content, path) VALUES ('text', ?1)",
                [format!("path-{i:03}.md")],
            )
            .expect("seed");
        }
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // For path-000.md, insert two chunk_sources rows: lowest rowid with stream 'mcp.agent', higher with 'transcripts'
        let raw_conn = Connection::open(db_path(&root)).expect("open raw");
        let max_rowid: i64 = raw_conn
            .query_row("SELECT MAX(rowid) FROM chunk_sources", [], |row| row.get(0))
            .unwrap_or(0);
        raw_conn
            .execute("DELETE FROM chunk_sources WHERE path = 'path-000.md'", [])
            .expect("delete");
        raw_conn
            .execute(
                "INSERT INTO chunk_sources(rowid, path, stream) VALUES (?1, 'path-000.md', 'mcp.agent')",
                [max_rowid + 1],
            )
            .expect("insert mcp");
        raw_conn
            .execute(
                "INSERT INTO chunk_sources(rowid, path, stream) VALUES (?1, 'path-000.md', 'transcripts')",
                [max_rowid + 2],
            )
            .expect("insert transcripts");
        drop(raw_conn);

        let status = apply_classification_batch(&root).expect("apply batch");
        assert_eq!(status.processed, STEP);
        assert!(!status.completed);
        assert_eq!(status.remaining, 8);

        // Check path-000.md classification row: mcp.agent stream leads to excluded (eligible=0, unclassified=0)
        let verify_conn = Connection::open(db_path(&root)).expect("open verify");
        let (eligible, unclassified): (i64, i64) = verify_conn
            .query_row(
                "SELECT eligible, unclassified FROM chunk_classification WHERE path = 'path-000.md'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("query path-00");
        assert_eq!(eligible, 0);
        assert_eq!(unclassified, 0);

        // Second batch processes the remaining 8 paths and sets completed.
        let status2 = apply_classification_batch(&root).expect("apply batch 2");
        assert_eq!(status2.processed, 8);
        assert!(status2.completed);
        assert_eq!(status2.remaining, 0);
        assert_eq!(status2.missing, 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_concurrent_hold_seam_preserves_cursor_ordering() {
        let root = temp_root("concurrent-hold");
        let conn = crate::db::open_index(&root).expect("open");
        for i in 0..STEP + 18 {
            conn.execute(
                "INSERT INTO chunks(content, path) VALUES ('text', ?1)",
                [format!("item-{i:03}.md")],
            )
            .expect("seed");
        }
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        let controller = arm_hold_before_commit(&root);
        let root_a = root.clone();
        let thread_a = std::thread::spawn(move || {
            apply_classification_batch(&root_a).expect("thread a batch")
        });

        // Wait for thread A's recorded window (one step)
        let window_a = controller.wait_for_recorded_window(0);
        assert_eq!(window_a.len(), STEP);
        let last_a = window_a.last().unwrap().clone();

        // Start thread B while thread A is held inside its transaction
        let root_b = root.clone();
        let thread_b = std::thread::spawn(move || {
            apply_classification_batch(&root_b).expect("thread b batch")
        });

        // Release thread A so it can commit and finish
        controller.release_next();
        let status_a = thread_a.join().expect("join thread a");
        assert_eq!(status_a.cursor, last_a);
        assert_eq!(status_a.processed, STEP);

        // Thread B should unblock and record its window (18 items)
        let window_b = controller.wait_for_recorded_window(1);
        assert_eq!(window_b.len(), 18);
        assert!(window_b.iter().all(|p| p > &last_a));

        // Release thread B so it can commit and finish
        controller.release_next();
        let status_b = thread_b.join().expect("join thread b");
        assert_eq!(status_b.processed, 18);
        assert!(status_b.cursor > last_a);
        assert!(status_b.completed);

        // Verify database state: cursor matches B's last path, 50 rows total
        let verify_conn = Connection::open(db_path(&root)).expect("open verify");
        let backfill = crate::db::read_chunk_classification_backfill(&verify_conn)
            .expect("read backfill")
            .expect("backfill exists");
        assert!(backfill.completed);
        assert_eq!(backfill.cursor, format!("item-{:03}.md", STEP + 17));
        let count: i64 = verify_conn
            .query_row("SELECT count(*) FROM chunk_classification", [], |row| {
                row.get(0)
            })
            .expect("count rows");
        assert_eq!(count, (STEP + 18) as i64);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_sql_fault_rolls_back_cursor_and_classifications() {
        let root = temp_root("sql-fault");
        let conn = crate::db::open_index(&root).expect("open");
        for i in 0..STEP + 18 {
            conn.execute(
                "INSERT INTO chunks(content, path) VALUES ('text', ?1)",
                [format!("doc-{i:03}.md")],
            )
            .expect("seed");
        }
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // First batch succeeds (one step)
        let status1 = apply_classification_batch(&root).expect("apply batch 1");
        assert_eq!(status1.processed, STEP);
        assert_eq!(status1.cursor, format!("doc-{:03}.md", STEP - 1));

        // Arm SQL fault for second batch
        {
            let _guard = arm_sql_before_commit(&root);
            let error = apply_classification_batch(&root).expect_err("injected SQL failure");
            assert!(
                error
                    .to_string()
                    .contains("non_existent_table_for_test_fault"),
                "{error}"
            );
        }

        // Verify DB cursor is still the last path of the first batch and row count is still one step
        let verify_conn = Connection::open(db_path(&root)).expect("open verify");
        let backfill = crate::db::read_chunk_classification_backfill(&verify_conn)
            .expect("read backfill")
            .expect("backfill exists");
        assert_eq!(backfill.cursor, format!("doc-{:03}.md", STEP - 1));
        let count: i64 = verify_conn
            .query_row("SELECT count(*) FROM chunk_classification", [], |row| {
                row.get(0)
            })
            .expect("count rows");
        assert_eq!(count, STEP as i64);
        drop(verify_conn);
        let retry = apply_classification_batch(&root).expect("retry committed cursor");
        assert_eq!(retry.processed, 18);
        assert_eq!(retry.cursor, format!("doc-{:03}.md", STEP + 17));
        assert!(retry.completed);
        assert_eq!(retry.missing, 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_facet_directory_stall_and_resume() {
        let root = temp_root("facet-stall");
        let conn = crate::db::open_index(&root).expect("open");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('text', 'sample.md')",
            [],
        )
        .expect("seed");
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // Write a file at facets path to cause directory error
        fs::write(root.join("facets"), "not a directory").expect("write facets file");

        let status = apply_classification_batch(&root).expect("apply stalled");
        assert!(status.stalled);
        assert_eq!(status.cursor, "");
        assert_eq!(status.stalled_path, Some(String::new()));

        // Remove file and make it a valid directory
        fs::remove_file(root.join("facets")).expect("remove facets file");
        fs::create_dir_all(root.join("facets")).expect("create facets dir");

        let status2 = apply_classification_batch(&root).expect("apply resumed");
        assert!(!status2.stalled);
        assert!(status2.completed);
        assert_eq!(status2.cursor, "sample.md");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_unreadable_facet_json_stores_unclassified() {
        let root = temp_root("unreadable-facet-json");
        let conn = crate::db::open_index(&root).expect("open");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('text', 'facets/Secret/activities/20260101.jsonl')",
            [],
        )
        .expect("seed secret");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('text', 'facets/Public/activities/20260101.jsonl')",
            [],
        )
        .expect("seed public");
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // Create Public facet with valid JSON
        fs::create_dir_all(root.join("facets/Public")).expect("create Public dir");
        fs::write(
            root.join("facets/Public/facet.json"),
            r#"{"id":"a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"}"#,
        )
        .expect("write Public json");

        // Create Secret facet with unreadable JSON
        fs::create_dir_all(root.join("facets/Secret")).expect("create Secret dir");
        let secret_json = root.join("facets/Secret/facet.json");
        // A directory cannot be read as JSON on any supported platform or privilege level.
        fs::create_dir(&secret_json).expect("make unreadable declaration");

        let status = apply_classification_batch(&root).expect("apply batch");
        assert!(status.completed);
        assert_eq!(status.processed, 2);
        assert_eq!(status.unclassified, 1);
        assert_eq!(status.missing, 0);
        assert!(!status.stalled);

        let conn = Connection::open_with_flags(db_path(&root), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("read classifications");
        for (path, expected) in [
            ("facets/Secret/activities/20260101.jsonl", 1_i64),
            ("facets/Public/activities/20260101.jsonl", 0_i64),
        ] {
            let actual: i64 = conn
                .query_row(
                    "SELECT unclassified FROM chunk_classification WHERE path=?1",
                    [path],
                    |row| row.get(0),
                )
                .expect("classification row");
            assert_eq!(actual, expected);
        }
        drop(conn);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_coverage_mismatch_on_completed_with_missing_gap() {
        let root = temp_root("coverage-mismatch");
        let conn = crate::db::open_index(&root).expect("open");
        conn.execute(
            "INSERT INTO chunks(content, path) VALUES ('text', 'a.md'), ('text', 'b.md')",
            [],
        )
        .expect("seed");
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        // Run drain to complete
        let status = drain_classifications(&root).expect("drain");
        assert!(status.completed);
        assert_eq!(status.missing, 0);
        assert!(!status.coverage_mismatch);

        // Delete classification for a.md while keeping backfill completed
        let verify_conn = Connection::open(db_path(&root)).expect("open verify");
        verify_conn
            .execute("DELETE FROM chunk_classification WHERE path = 'a.md'", [])
            .expect("delete row");
        drop(verify_conn);

        let inspect_status = inspect_classifications(&root).expect("inspect");
        assert!(inspect_status.completed);
        assert_eq!(inspect_status.missing, 1);
        assert!(inspect_status.coverage_mismatch);

        let apply_status = apply_classification_batch(&root).expect("apply");
        assert!(apply_status.completed);
        assert_eq!(apply_status.missing, 1);
        assert!(apply_status.coverage_mismatch);
        assert_eq!(apply_status.cursor, "b.md");
        assert_eq!(apply_status.cursor, inspect_status.cursor);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_empty_and_already_complete_truthful_zeros() {
        let root = temp_root("empty-population");
        let conn = crate::db::open_index(&root).expect("open");
        drop(conn);
        crate::chunk_sources::apply_path_lookup(&root).expect("apply path lookup");

        let status = apply_classification_batch(&root).expect("apply empty");
        assert_eq!(status.processed, 0);
        assert!(status.completed);
        assert_eq!(status.remaining, 0);
        assert_eq!(status.missing, 0);
        assert_eq!(status.unclassified, 0);

        let status2 = apply_classification_batch(&root).expect("apply again");
        assert_eq!(status2.processed, 0);
        assert!(status2.completed);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_batch_json_formatter_fields() {
        let status = ClassificationStatus {
            initialization: ClassificationInitialization::Ready,
            cursor: "test/path.md".to_string(),
            completed: true,
            stalled: false,
            stalled_path: None,
            processed: 15,
            remaining: 0,
            missing: 0,
            unclassified: 2,
            coverage_mismatch: false,
            repair: None,
            committed: false,
            stalled_error: None,
        };
        let value = status.to_json_value();
        assert_eq!(value["initialization"], "ready");
        assert_eq!(value["cursor"], "test/path.md");
        assert_eq!(value["completed"], true);
        assert_eq!(value["stalled"], false);
        assert_eq!(value["stalled_path"], serde_json::Value::Null);
        assert_eq!(value["processed"], 15);
        assert_eq!(value["remaining"], 0);
        assert_eq!(value["missing"], 0);
        assert_eq!(value["unclassified"], 2);
        assert_eq!(value["coverage_mismatch"], false);
        assert_eq!(value["repair"], serde_json::Value::Null);
    }
    fn seed_docs(root: &Path, count: usize) {
        let conn = crate::db::open_index(root).expect("open");
        for i in 0..count {
            conn.execute(
                "INSERT INTO chunks(content, path) VALUES ('text', ?1)",
                [format!("doc-{i:04}.md")],
            )
            .expect("seed");
        }
        drop(conn);
        crate::chunk_sources::apply_path_lookup(root).expect("apply path lookup");
    }

    fn raw_missing(root: &Path) -> i64 {
        Connection::open(db_path(root))
            .expect("open raw")
            .query_row(
                "SELECT COUNT(DISTINCT s.path) FROM chunk_sources s LEFT JOIN chunk_classification cc ON cc.path = s.path WHERE cc.path IS NULL",
                [],
                |row| row.get(0),
            )
            .expect("raw missing")
    }

    #[test]
    fn classification_drain_counts_missing_once_and_reports_real_counts() {
        let root = temp_root("drain-counts-once");
        seed_docs(&root, 2 * STEP + 5);

        MISSING_COUNT_RUNS.with(|runs| runs.set(0));
        let status = drain_classifications(&root).expect("drain");
        let runs = MISSING_COUNT_RUNS.with(|runs| runs.get());

        assert_eq!(status.processed, 2 * STEP + 5);
        assert!(status.completed && !status.coverage_mismatch);
        assert_eq!(status.remaining, 0);
        assert_eq!(status.missing as i64, raw_missing(&root));
        assert_eq!(status.missing, 0);
        assert_eq!(runs, 1, "interior batches must not run the missing count");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn classification_drain_across_batches_reports_a_gap_behind_the_cursor() {
        let root = temp_root("drain-gap");
        seed_docs(&root, 2 * STEP + 5);
        apply_classification_batch(&root).expect("first batch");
        let conn = Connection::open(db_path(&root)).expect("open raw");
        conn.execute(
            "DELETE FROM chunk_classification WHERE path = 'doc-0003.md'",
            [],
        )
        .expect("open a gap behind the cursor");
        drop(conn);

        MISSING_COUNT_RUNS.with(|runs| runs.set(0));
        let status = drain_classifications(&root).expect("drain");
        let runs = MISSING_COUNT_RUNS.with(|runs| runs.get());

        assert!(status.completed);
        assert!(status.coverage_mismatch);
        assert_eq!(status.missing, 1);
        assert_eq!(status.missing as i64, raw_missing(&root));
        assert_eq!(runs, 1);
        let _ = fs::remove_dir_all(root);
    }
}
